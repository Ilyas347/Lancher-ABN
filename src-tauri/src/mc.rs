//! Resolve, download and start Minecraft.
use crate::{loader, store::*};
use futures_util::{stream, StreamExt, TryStreamExt};
use serde_json::Value;
use sha1::{Digest, Sha1};
use sha2::Sha256;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use tokio::io::AsyncWriteExt;

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const JAVA: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

pub fn http() -> &'static reqwest::Client {
    static C: OnceLock<reqwest::Client> = OnceLock::new();
    C.get_or_init(|| reqwest::Client::builder()
        .user_agent(concat!("ABNLauncher/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(15))
        .read_timeout(std::time::Duration::from_secs(30))
        .build().expect("http client"))
}

/// (stage, done bytes, total bytes)
pub type Progress<'a> = &'a (dyn Fn(&str, u64, u64) + Send + Sync);

/// `hash` is a SHA-1, or a SHA-256 when it is 64 characters long.
pub struct Task { pub url: String, pub path: PathBuf, pub hash: Option<String>, pub size: Option<u64> }

fn is_present(t: &Task) -> bool {
    // ponytail: trusts the size of files verified when downloaded; add a "repair" action that re-hashes if corruption shows up.
    std::fs::metadata(&t.path).map(|m| t.size.map_or(m.len() > 0, |s| s == m.len())).unwrap_or(false)
}

async fn fetch_once(t: &Task, done: &AtomicU64) -> Res<()> {
    let mut r = http().get(&t.url).send().await.and_then(|r| r.error_for_status()).map_err(err)?;
    if let Some(d) = t.path.parent() { tokio::fs::create_dir_all(d).await.map_err(err)?; }
    let mut name = t.path.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    let part = t.path.with_file_name(name);
    let mut f = tokio::fs::File::create(&part).await.map_err(err)?;
    let long = t.hash.as_ref().is_some_and(|h| h.len() == 64);
    let (mut one, mut two, mut got) = (Sha1::new(), Sha256::new(), 0u64);
    let res = async {
        while let Some(c) = r.chunk().await.map_err(err)? {
            if long { two.update(&c) } else { one.update(&c) }
            f.write_all(&c).await.map_err(err)?;
            got += c.len() as u64;
            done.fetch_add(c.len() as u64, Ordering::Relaxed);
        }
        f.flush().await.map_err(err)
    }.await;
    drop(f);
    let sum: String = if long { two.finalize().to_vec() } else { one.finalize().to_vec() }.iter().map(|b| format!("{b:02x}")).collect();
    let res = res.and_then(|_| match &t.hash {
        Some(s) if !s.eq_ignore_ascii_case(&sum) => Err(format!("checksum mismatch: {}", t.url)),
        _ => Ok(()),
    });
    if let Err(e) = res {
        done.fetch_sub(got, Ordering::Relaxed);
        let _ = tokio::fs::remove_file(&part).await;
        return Err(e);
    }
    tokio::fs::rename(&part, &t.path).await.map_err(err)
}

pub async fn download(stage: &str, tasks: Vec<Task>, progress: Progress<'_>) -> Res<()> {
    let mut seen = HashSet::new();
    let todo: Vec<Task> = tasks.into_iter().filter(|t| seen.insert(t.path.clone()) && !is_present(t)).collect();
    if todo.is_empty() { return Ok(()); }
    let total: u64 = todo.iter().filter_map(|t| t.size).sum();
    let done = AtomicU64::new(0);
    let done = &done;
    let work = stream::iter(todo).map(|t| async move {
        let mut last = String::new();
        for i in 0..4u64 {
            if i > 0 { tokio::time::sleep(std::time::Duration::from_millis(400 << i)).await; }
            match fetch_once(&t, done).await { Ok(()) => return Ok(()), Err(e) => last = e }
        }
        Err::<(), String>(format!("Download failed: {last}"))
    }).buffer_unordered(12).try_collect::<Vec<()>>();
    tokio::pin!(work);
    let mut tick = tokio::time::interval(std::time::Duration::from_millis(150));
    loop {
        tokio::select! {
            r = &mut work => { r?; progress(stage, total, total); return Ok(()); }
            _ = tick.tick() => progress(stage, done.load(Ordering::Relaxed).min(total), total),
        }
    }
}

pub async fn get_json(url: &str) -> Res<Value> {
    http().get(url).send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)
}

/// Fetch fresh metadata, falling back to the last copy when offline.
pub async fn cached_json(url: &str, file: &Path) -> Res<Value> {
    match get_json(url).await {
        Ok(v) => { write_json(file, &v)?; Ok(v) }
        Err(e) => read_json(file).map_err(|_| e),
    }
}

pub fn s<'a>(v: &'a Value, p: &str) -> &'a str { v.pointer(p).and_then(Value::as_str).unwrap_or("") }

pub async fn versions() -> Res<Value> { cached_json(MANIFEST, &data_dir().join("meta/manifest.json")).await }

pub async fn version_json(mc: &str) -> Res<Value> {
    let file = data_dir().join("meta/versions").join(format!("{}.json", safe_name(mc)?));
    // Released version files are immutable per hash; reuse the local one so play works offline.
    if let Ok(v) = read_json(&file) { return Ok(v); }
    let m = versions().await?;
    let e = m["versions"].as_array().into_iter().flatten().find(|v| v["id"] == mc).ok_or(format!("Unknown Minecraft version {mc}"))?;
    let t = Task { url: s(e, "/url").into(), path: file.clone(), hash: Some(s(e, "/sha1").into()), size: None };
    download("metadata", vec![t], &|_, _, _| {}).await?;
    read_json(&file)
}

/// Mojang rule lists: the last matching rule wins, no rules means allowed.
fn allowed(rules: Option<&Value>, demo: bool) -> bool {
    let Some(rules) = rules.and_then(Value::as_array) else { return true };
    let mut ok = false;
    for r in rules {
        let os = r.get("os").map_or(true, |o| {
            o.get("name").map_or(true, |n| n == "windows") && o.get("arch").map_or(true, |a| a != "x86")
        });
        let feat = r.get("features").and_then(Value::as_object).map_or(true, |f| {
            f.iter().all(|(k, v)| v.as_bool() == Some(k == "is_demo_user" && demo))
        });
        if os && feat { ok = r["action"] == "allow"; }
    }
    ok
}

/// group:artifact:version[:classifier] -> repository path
pub fn maven_path(name: &str) -> Option<String> {
    let p: Vec<&str> = name.split(':').collect();
    let (g, a, v) = (p.first()?, p.get(1)?, p.get(2)?);
    let c = p.get(3).map(|c| format!("-{c}")).unwrap_or_default();
    Some(format!("{}/{a}/{v}/{a}-{v}{c}.jar", g.replace('.', "/")))
}
fn lib_key(name: &str) -> String {
    let p: Vec<&str> = name.split(':').collect();
    format!("{}:{}:{}", p[0], p.get(1).unwrap_or(&""), p.get(3).unwrap_or(&""))
}

fn artifact(a: &Value, base: &Path) -> Res<Task> {
    Ok(Task { url: s(a, "/url").into(), path: safe_join(base, s(a, "/path"))?, hash: a["sha1"].as_str().map(Into::into), size: a["size"].as_u64() })
}

struct Libs { classpath: Vec<PathBuf>, natives: Vec<PathBuf>, tasks: Vec<Task> }

fn libraries(profiles: &[&Value], base: &Path) -> Res<Libs> {
    let mut out = Libs { classpath: vec![], natives: vec![], tasks: vec![] };
    // The loader profile comes first, so its versions win over the game's.
    let mut claimed: HashSet<String> = HashSet::new();
    for p in profiles {
        let mut here = vec![];
        for l in p["libraries"].as_array().into_iter().flatten().filter(|l| allowed(l.get("rules"), false) && l["clientreq"] != false) {
            let name = s(l, "/name");
            if claimed.contains(&lib_key(name)) { continue; }
            here.push(lib_key(name));
            if let Some(a) = l.pointer("/downloads/artifact") {
                let t = artifact(a, base)?;
                out.classpath.push(t.path.clone());
                out.tasks.push(t);
            } else if l.get("downloads").is_none() {
                let rel = maven_path(name).ok_or(format!("bad library {name}"))?;
                // Old Forge files name an address that moved.
                let url = l["url"].as_str().filter(|u| !u.is_empty()).unwrap_or("https://libraries.minecraft.net/").replace("http://files.minecraftforge.net/maven", loader::FORGE).replace("http://", "https://");
                let t = Task { url: format!("{}/{rel}", url.trim_end_matches('/')), path: safe_join(base, &rel)?, hash: l["sha1"].as_str().map(Into::into), size: l["size"].as_u64() };
                out.classpath.push(t.path.clone());
                out.tasks.push(t);
            }
            if let Some(c) = l.pointer("/natives/windows").and_then(Value::as_str) {
                if let Some(a) = l["downloads"]["classifiers"].get(c.replace("${arch}", "64")) {
                    let t = artifact(a, base)?;
                    out.natives.push(t.path.clone());
                    out.tasks.push(t);
                }
            }
        }
        claimed.extend(here);
    }
    let mut seen = HashSet::new();
    out.classpath.retain(|p| seen.insert(p.clone()));
    Ok(out)
}

fn extract_natives(jars: &[PathBuf], dir: &Path) -> Res<()> {
    std::fs::create_dir_all(dir).map_err(err)?;
    for j in jars {
        let mut z = zip::ZipArchive::new(std::fs::File::open(j).map_err(err)?).map_err(err)?;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(err)?;
            if f.is_dir() || !f.name().ends_with(".dll") { continue; }
            let out = safe_join(dir, f.name())?;
            if out.metadata().map(|m| m.len() == f.size()).unwrap_or(false) { continue; }
            if let Some(d) = out.parent() { std::fs::create_dir_all(d).map_err(err)?; }
            std::io::copy(&mut f, &mut std::fs::File::create(&out).map_err(err)?).map_err(err)?;
        }
    }
    Ok(())
}

pub async fn java(component: &str, progress: Progress<'_>) -> Res<PathBuf> {
    let dir = data_dir().join("java").join(safe_name(component)?);
    let (exe, ready) = (dir.join("bin/javaw.exe"), dir.join(".ready"));
    if ready.exists() && exe.exists() { return Ok(exe); }
    let all = get_json(JAVA).await?;
    let url = s(&all["windows-x64"][component], "/0/manifest/url").to_string();
    if url.is_empty() { return Err(format!("No Java runtime named {component}")); }
    let m = get_json(&url).await?;
    let mut tasks = vec![];
    for (p, f) in m["files"].as_object().into_iter().flatten().filter(|(_, f)| f["type"] == "file") {
        let r = &f["downloads"]["raw"];
        tasks.push(Task { url: s(r, "/url").into(), path: safe_join(&dir, p)?, hash: r["sha1"].as_str().map(Into::into), size: r["size"].as_u64() });
    }
    // Empty files are never "present" by size alone; that only costs a tiny re-download.
    download("java", tasks, progress).await?;
    std::fs::write(ready, "").map_err(err)?;
    Ok(exe)
}

async fn assets(v: &Value, game: &Path, progress: Progress<'_>) -> Res<PathBuf> {
    let root = data_dir().join("assets");
    let ix = &v["assetIndex"];
    let file = root.join("indexes").join(format!("{}.json", safe_name(s(ix, "/id"))?));
    let t = Task { url: s(ix, "/url").into(), path: file.clone(), hash: ix["sha1"].as_str().map(Into::into), size: ix["size"].as_u64() };
    download("assets", vec![t], progress).await?;
    let idx: Value = read_json(&file)?;
    let (mut tasks, mut copies) = (vec![], vec![]);
    let legacy = if idx["map_to_resources"] == true { Some(game.join("resources")) }
        else if idx["virtual"] == true { Some(root.join("virtual").join(s(ix, "/id"))) } else { None };
    for (name, o) in idx["objects"].as_object().into_iter().flatten() {
        let h = s(o, "/hash");
        if h.len() != 40 || !h.bytes().all(|b| b.is_ascii_hexdigit()) { return Err("bad asset index".into()); }
        let rel = format!("{}/{h}", &h[..2]);
        let path = root.join("objects").join(&rel);
        if let Some(d) = &legacy { copies.push((path.clone(), safe_join(d, name)?)); }
        tasks.push(Task { url: format!("https://resources.download.minecraft.net/{rel}"), path, hash: Some(h.into()), size: o["size"].as_u64() });
    }
    download("assets", tasks, progress).await?;
    for (from, to) in copies {
        if to.exists() { continue; }
        if let Some(d) = to.parent() { std::fs::create_dir_all(d).map_err(err)?; }
        std::fs::copy(from, to).map_err(err)?;
    }
    Ok(legacy.unwrap_or(root))
}

pub struct Player { pub name: String, pub uuid: String, pub token: String, pub demo: bool }

pub struct Launch { pub java: PathBuf, pub args: Vec<String>, pub cwd: PathBuf }

fn push_args(list: &Value, demo: bool, out: &mut Vec<String>) {
    for a in list.as_array().into_iter().flatten() {
        let val = if a.is_object() { if !allowed(a.get("rules"), demo) { continue; } &a["value"] } else { a };
        match val {
            Value::String(x) => out.push(x.clone()),
            Value::Array(xs) => out.extend(xs.iter().filter_map(|x| x.as_str().map(Into::into))),
            _ => {}
        }
    }
}

fn fill(arg: &str, vars: &HashMap<&str, String>) -> String {
    // One pass over the template, so text inside a value is never expanded again.
    let (mut out, mut rest) = (String::new(), arg);
    while let Some(i) = rest.find("${") {
        let Some(j) = rest[i..].find('}') else { break };
        out.push_str(&rest[..i]);
        match vars.get(&rest[i + 2..i + j]) { Some(v) => out.push_str(v), None => out.push_str(&rest[i..=i + j]) }
        rest = &rest[i + j + 1..];
    }
    out + rest
}

/// Download whatever is missing and build the command line.
pub async fn prepare(inst: &Instance, player: &Player, memory_mb: u32, progress: Progress<'_>) -> Res<Launch> {
    progress("metadata", 0, 0);
    let (root, game) = (data_dir(), inst.game());
    std::fs::create_dir_all(&game).map_err(err)?;
    let v = version_json(&inst.mc).await?;
    let component = v.pointer("/javaVersion/component").and_then(Value::as_str).unwrap_or("jre-legacy");
    let c = &v["downloads"]["client"];
    let jar = root.join("versions").join(format!("{}.jar", inst.mc));
    let client = || Task { url: s(c, "/url").into(), path: jar.clone(), hash: c["sha1"].as_str().map(Into::into), size: c["size"].as_u64() };
    let modded = if inst.loader == "vanilla" { None } else {
        let java = java(component, progress).await?;
        download("game", vec![client()], progress).await?;
        Some(loader::profile(inst, &java, &jar, progress).await?)
    };
    let profiles: Vec<&Value> = modded.iter().chain(std::iter::once(&v)).collect();

    let mut libs = libraries(&profiles, &root.join("libraries"))?;
    libs.tasks.push(client());
    libs.classpath.push(jar.clone());
    let log = v.pointer("/logging/client");
    let mut log_arg = None;
    if let Some(l) = log {
        let p = root.join("assets/log_configs").join(safe_name(s(l, "/file/id"))?);
        libs.tasks.push(Task { url: s(l, "/file/url").into(), path: p.clone(), hash: l["file"]["sha1"].as_str().map(Into::into), size: l["file"]["size"].as_u64() });
        log_arg = Some(s(l, "/argument").replace("${path}", &p.to_string_lossy()));
    }
    download("game", libs.tasks, progress).await?;
    let java = java(component, progress).await?;
    let asset_dir = assets(&v, &game, progress).await?;
    let natives = inst.dir().join("natives");
    extract_natives(&libs.natives, &natives)?;

    let p = |x: &Path| x.to_string_lossy().into_owned();
    let vars: HashMap<&str, String> = HashMap::from([
        ("auth_player_name", player.name.clone()), ("auth_uuid", player.uuid.clone()),
        ("auth_access_token", player.token.clone()), ("auth_session", format!("token:{}:{}", player.token, player.uuid)),
        ("auth_xuid", String::new()), ("clientid", String::new()), ("user_type", "msa".into()), ("user_properties", "{}".into()),
        ("version_name", inst.mc.clone()), ("version_type", s(&v, "/type").into()),
        ("game_directory", p(&game)), ("assets_root", p(&root.join("assets"))), ("game_assets", p(&asset_dir)),
        ("assets_index_name", s(&v, "/assetIndex/id").into()), ("natives_directory", p(&natives)),
        ("launcher_name", "ABNLauncher".into()), ("launcher_version", env!("CARGO_PKG_VERSION").into()),
        ("library_directory", p(&root.join("libraries"))), ("classpath_separator", ";".into()),
        ("classpath", libs.classpath.iter().map(|x| p(x)).collect::<Vec<_>>().join(";")),
    ]);

    // G1 with short pauses: smooth frames without the extra memory ZGC wants on weak machines.
    let mut args: Vec<String> = [&format!("-Xmx{memory_mb}M"), "-Xms512M", "-XX:+UnlockExperimentalVMOptions", "-XX:+UseG1GC",
        "-XX:G1NewSizePercent=20", "-XX:G1ReservePercent=20", "-XX:MaxGCPauseMillis=50", "-XX:G1HeapRegionSize=16M",
        "-Dlog4j2.formatMsgNoLookups=true"].iter().map(|x| x.to_string()).collect();
    args.extend(log_arg);
    if v["arguments"]["jvm"].is_array() { push_args(&v["arguments"]["jvm"], player.demo, &mut args); }
    else { args.extend(["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"].map(String::from)); }
    if let Some(f) = &modded { push_args(&f["arguments"]["jvm"], player.demo, &mut args); }
    args.push(s(profiles[0], "/mainClass").into());
    if let Some(old) = profiles.iter().find_map(|p| p["minecraftArguments"].as_str()) {
        args.extend(old.split(' ').map(String::from));
        if player.demo { args.push("--demo".into()); }
    } else { push_args(&v["arguments"]["game"], player.demo, &mut args); }
    if let Some(f) = &modded { push_args(&f["arguments"]["game"], player.demo, &mut args); }
    let args = args.iter().map(|a| fill(a, &vars)).collect();
    Ok(Launch { java, args, cwd: game })
}

pub fn preset_mods(preset: &str, loader: &str) -> Vec<&'static str> {
    let base: &[&str] = match loader {
        "forge" => &["embeddium", "ferrite-core", "entityculling", "immediatelyfast", "modernfix"],
        "neoforge" => &["sodium", "lithium", "ferrite-core", "entityculling", "immediatelyfast"],
        _ => &["fabric-api", "sodium", "lithium", "ferrite-core", "entityculling", "immediatelyfast"],
    };
    let extra: &[&str] = match preset {
        "survival" => &["appleskin", "mouse-tweaks"],
        "hardcore" => &["appleskin", "durability-tooltip"],
        "pvp" if ["forge", "neoforge"].contains(&loader) => &[],
        "pvp" => &["krypton", "zoomify"],
        _ => return vec![],
    };
    base.iter().chain(extra).copied().collect()
}

/// Install a play style's mods from Modrinth. Returns the ones with no build for this version.
pub async fn install_preset(inst: &Instance, progress: Progress<'_>) -> Res<Vec<String>> {
    let roots = preset_mods(&inst.preset, &inst.loader).into_iter().map(Into::into).collect();
    let dir = inst.game().join("mods");
    let (files, missing) = crate::content::resolve(roots, "mods", inst, HashSet::new()).await?;
    let tasks = files.iter().map(|v| crate::content::task(v, &dir)).collect::<Res<Vec<_>>>()?;
    download("mods", tasks, progress).await?;
    Ok(missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn rules() {
        assert!(allowed(None, false));
        assert!(!allowed(Some(&json!([{"action":"allow","os":{"name":"osx"}}])), false));
        assert!(!allowed(Some(&json!([{"action":"allow"},{"action":"disallow","os":{"name":"windows"}}])), false));
        let demo = json!([{"action":"allow","features":{"is_demo_user":true}}]);
        assert!(allowed(Some(&demo), true) && !allowed(Some(&demo), false));
        assert!(!allowed(Some(&json!([{"action":"allow","features":{"has_custom_resolution":true}}])), true));
    }
    #[test]
    fn loader_library_wins() {
        let f = json!({"libraries":[{"name":"org.ow2.asm:asm:9.9","url":"https://m/"}]});
        let v = json!({"libraries":[{"name":"org.ow2.asm:asm:9.6","downloads":{"artifact":{"path":"old.jar","url":"u"}}},
            {"name":"a:b:1:natives-windows","downloads":{"artifact":{"path":"n.jar","url":"u"}}}, {"name":"a:b:1","downloads":{"artifact":{"path":"b.jar","url":"u"}}}]});
        let l = libraries(&[&f, &v], Path::new("L")).unwrap();
        assert_eq!(l.classpath, ["org/ow2/asm/asm/9.9/asm-9.9.jar", "n.jar", "b.jar"].map(|x| Path::new("L").join(x)));
    }
    #[test]
    fn template_values_are_not_expanded_twice() {
        let v = HashMap::from([("a", "${b}".to_string()), ("b", "x".to_string())]);
        assert_eq!(fill("-D=${a}/${b}/${zz}", &v), "-D=${b}/x/${zz}");
    }

    /// Real download and start in Mojang's demo mode: `ABN_DATA_DIR=... ABN_TEST="fabric 1.21.11 pvp" cargo test live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn live_launch() {
        let spec = std::env::var("ABN_TEST").unwrap_or("vanilla 1.21.11".into());
        let p: Vec<&str> = spec.split(' ').collect();
        let lv = if p[0] != "vanilla" { loader::versions(p[0], p[1]).await.unwrap()[0].clone() } else { String::new() };
        println!("loader version: {lv}");
        let inst = Instance { id: format!("test-{}-{}", p[0], p[1]), mc: p[1].into(), loader: p[0].into(), loader_version: lv, preset: p.get(2).unwrap_or(&"").to_string(), ..Default::default() };
        let quiet = |_: &str, _: u64, _: u64| {};
        let missing = install_preset(&inst, &quiet).await.unwrap();
        println!("missing mods: {missing:?}");
        let player = Player { name: "Demo".into(), uuid: "0".repeat(32), token: "0".into(), demo: true };
        let l = prepare(&inst, &player, 2048, &quiet).await.unwrap();
        let mut c = tokio::process::Command::new(&l.java).args(&l.args).current_dir(&l.cwd)
            .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::inherit()).kill_on_drop(true).spawn().unwrap();
        use tokio::io::AsyncBufReadExt;
        let mut lines = tokio::io::BufReader::new(c.stdout.take().unwrap()).lines();
        let ok = tokio::time::timeout(std::time::Duration::from_secs(80), async {
            while let Ok(Some(x)) = lines.next_line().await {
                println!("{x}");
                if x.contains("Sound engine started") || x.contains("OpenAL initialized") { return true; }
            }
            false
        }).await.unwrap_or(false);
        let _ = c.kill().await;
        assert!(ok, "the game did not reach its title screen");
    }
}
