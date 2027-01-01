//! Mod loaders: which versions exist, and the launch profile each one needs.
use crate::{mc::{cached_json, download, get_json, http, maven_path, s, Progress, Task}, store::*};
use serde_json::Value;
use std::io::Read;
use std::path::Path;

const FABRIC: &str = "https://meta.fabricmc.net/v2/versions/loader";
const QUILT: &str = "https://meta.quiltmc.org/v3/versions/loader";
pub const FORGE: &str = "https://maven.minecraftforge.net";
const NEOFORGE: &str = "https://maven.neoforged.net/releases";

/// NeoForge numbers follow the game's: 1.21.1 -> 21.1.x, 26.4 -> 26.4.0.x
fn neo_prefix(mc: &str) -> String {
    let (v, want) = match mc.strip_prefix("1.") { Some(r) => (r, 2), None => (mc, 3) };
    let n = v.split('.').count();
    v.to_string() + &".0".repeat(want.max(n) - n) + "."
}

fn numbers(v: &str) -> Vec<u64> { v.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect() }
fn preview(v: &str) -> bool { ["beta", "alpha", "pre", "rc"].iter().any(|k| v.contains(k)) }

/// Best choice first.
pub async fn versions(loader: &str, mc: &str) -> Res<Vec<String>> {
    let mc = safe_name(mc)?;
    let mut v: Vec<String> = match loader {
        "fabric" | "quilt" => {
            let r = get_json(&format!("{}/{mc}", if loader == "fabric" { FABRIC } else { QUILT })).await?;
            r.as_array().into_iter().flatten().map(|x| s(x, "/loader/version").to_string()).filter(|x| !x.is_empty()).collect()
        }
        "forge" => {
            // Builds before 1.7.10 need files that are no longer hosted.
            if mc.starts_with("1.") && numbers(mc) < vec![1, 7, 10] { return Ok(vec![]); }
            let xml = http().get(format!("{FORGE}/net/minecraftforge/forge/maven-metadata.xml")).send().await.and_then(|r| r.error_for_status()).map_err(err)?.text().await.map_err(err)?;
            xml.split("<version>").skip(1).filter_map(|x| x.split('<').next()?.strip_prefix(mc)?.strip_prefix('-').map(Into::into)).collect()
        }
        "neoforge" => {
            let r = get_json("https://maven.neoforged.net/api/maven/versions/releases/net/neoforged/neoforge").await?;
            let p = neo_prefix(mc);
            r["versions"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x| x.starts_with(&p)).map(Into::into).collect()
        }
        _ => return Err("pack_loader".into()),
    };
    v.sort_by_key(|x| (preview(x), std::cmp::Reverse(numbers(x))));
    if loader == "forge" {
        let promo = get_json("https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json").await.unwrap_or_default();
        let best = s(&promo["promos"], &format!("/{mc}-recommended")).to_string();
        if let Some(i) = v.iter().position(|x| !best.is_empty() && x.split('-').next() == Some(&best)) { let b = v.remove(i); v.insert(0, b); }
    }
    Ok(v)
}

/// The profile that is laid over the game's own version file.
pub async fn profile(inst: &Instance, java: &Path, client: &Path, progress: Progress<'_>) -> Res<Value> {
    let (root, lv, mc) = (data_dir(), safe_name(&inst.loader_version)?, safe_name(&inst.mc)?);
    let file = root.join("meta").join(safe_name(&inst.loader)?).join(format!("{mc}-{lv}.json"));
    let have = read_json::<Value>(&file).ok();
    if ["fabric", "quilt"].contains(&inst.loader.as_str()) {
        let base = if inst.loader == "fabric" { FABRIC } else { QUILT };
        return match have { Some(p) => Ok(p), None => cached_json(&format!("{base}/{mc}/{lv}/profile/json"), &file).await };
    }
    if let Some(p) = have.filter(|p| built(p, &root)) { return Ok(p); }
    // One at a time: installers share the folder they write to.
    static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _one = ONE.lock().await;
    progress("loader", 0, 0);
    let url = if inst.loader == "forge" {
        // Packs name old builds without the game version that ends their file name.
        let all = versions("forge", mc).await?;
        let full = all.iter().find(|v| *v == lv).or(all.iter().find(|v| v.split('-').next() == Some(lv))).ok_or("no_version")?;
        format!("{FORGE}/net/minecraftforge/forge/{mc}-{full}/forge-{mc}-{full}-installer.jar")
    } else { format!("{NEOFORGE}/net/neoforged/neoforge/{lv}/neoforge-{lv}-installer.jar") };
    let sha = http().get(format!("{url}.sha1")).send().await.and_then(|r| r.error_for_status()).map_err(err)?.text().await.map_err(err)?;
    let jar = root.join("cache").join(format!("{}-{mc}-{lv}.jar", inst.loader));
    download("loader", vec![Task { url, path: jar.clone(), hash: Some(sha.trim().into()), size: None }], progress).await?;
    progress("loader", 0, 0);
    let r = install(&jar, &root, mc, java, client).await;
    let _ = std::fs::remove_file(&jar);
    let p = r?;
    if !built(&p, &root) { return Err("The mod loader's installer did not create its files".into()); }
    write_json(&file, &p)?;
    Ok(p)
}

/// Files the installer makes on this PC have no address to download them from.
fn built(p: &Value, root: &Path) -> bool {
    p["libraries"].as_array().into_iter().flatten().filter_map(|l| l.pointer("/downloads/artifact"))
        .filter(|a| s(a, "/url").is_empty()).all(|a| safe_join(&root.join("libraries"), s(a, "/path")).is_ok_and(|f| f.exists()))
}

async fn install(jar: &Path, root: &Path, mc: &str, java: &Path, client: &Path) -> Res<Value> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(jar).map_err(err)?).map_err(err)?;
    let mut read = |n: &str| -> Res<Vec<u8>> { let mut b = vec![]; z.by_name(n).map_err(err)?.take(50 << 20).read_to_end(&mut b).map_err(err)?; Ok(b) };
    let ip: Value = serde_json::from_slice(&read("install_profile.json")?).map_err(err)?;
    if ip["versionInfo"].is_object() {
        // Up to about 1.12: one jar to put in place, nothing to build.
        let to = safe_join(&root.join("libraries"), &maven_path(s(&ip, "/install/path")).ok_or("bad installer")?)?;
        if let Some(d) = to.parent() { std::fs::create_dir_all(d).map_err(err)?; }
        std::fs::write(to, read(s(&ip, "/install/filePath"))?).map_err(err)?;
        return Ok(ip["versionInfo"].clone());
    }
    let v: Value = serde_json::from_slice(&read("version.json")?).map_err(err)?;
    drop(z);
    // Newer ones patch the game themselves, so run the official installer quietly in our folder.
    let (id, vdir, marker) = (safe_name(s(&v, "/id"))?, root.join("versions"), root.join("launcher_profiles.json"));
    let copy = vdir.join(mc).join(format!("{mc}.jar"));
    std::fs::create_dir_all(vdir.join(mc)).map_err(err)?;
    if !copy.exists() { std::fs::hard_link(client, &copy).or_else(|_| std::fs::copy(client, &copy).map(|_| ())).map_err(err)?; }
    std::fs::write(&marker, r#"{"profiles":{}}"#).map_err(err)?;
    let mut c = tokio::process::Command::new(java.with_file_name("java.exe"));
    c.args(["-Djava.awt.headless=true", "-jar"]).arg(jar).arg("--installClient").arg(root).current_dir(root.join("cache"))
        .stdin(std::process::Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    let out = c.output().await;
    let _ = std::fs::remove_file(marker);
    for d in [mc, id] { let _ = std::fs::remove_dir_all(vdir.join(d)); }
    let _ = std::fs::remove_file(jar.with_extension("jar.log"));
    let out = out.map_err(err)?;
    if out.status.success() { return Ok(v); }
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let tail: Vec<&str> = text.lines().rev().filter(|l| !l.trim().is_empty()).take(4).collect();
    Err(format!("The mod loader could not be installed: {}", tail.into_iter().rev().collect::<Vec<_>>().join(" | ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_numbers() {
        assert_eq!(["1.21.1", "1.21", "26.4", "26.4.1"].map(neo_prefix), ["21.1.", "21.0.", "26.4.0.", "26.4.1."]);
        assert!(numbers("47.4.10") > numbers("47.4.9") && preview("21.1.0-beta") && !preview("47.4.0"));
    }
}
