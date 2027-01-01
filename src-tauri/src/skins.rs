//! Skin library and Mojang's skin service.
use crate::{mc::{http, s}, store::*};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const PROFILE: &str = "https://api.minecraftservices.com/minecraft/profile";
fn dir() -> PathBuf { data_dir().join("skins") }

/// A skin is a small PNG of 64x64, or 64x32 for the oldest ones.
fn is_skin(b: &[u8]) -> bool {
    let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]));
    b.len() < 200_000 && b.starts_with(b"\x89PNG\r\n\x1a\n") && n(16) == Some(64) && matches!(n(20), Some(64 | 32))
}

#[tauri::command]
pub fn skins_list() -> Vec<Value> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir()).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v.iter().filter_map(|p| {
        let b = std::fs::read(p).ok().filter(|b| is_skin(b))?;
        Some(json!({ "file": p.file_name()?.to_string_lossy(), "name": p.file_stem()?.to_string_lossy(), "url": format!("data:image/png;base64,{}", B64.encode(b)) }))
    }).collect()
}

#[tauri::command]
pub async fn skin_remove(file: String) -> Res<()> { trash::delete(safe_join(&dir(), safe_name(&file)?)?).map_err(err) }

fn save(stem: &str, b: &[u8]) -> Res<String> {
    if !is_skin(b) { return Err("bad_skin".into()); }
    std::fs::create_dir_all(dir()).map_err(err)?;
    let name = (0..).map(|n| if n == 0 { format!("{stem}.png") } else { format!("{stem}-{n}.png") })
        .find(|n| std::fs::read(dir().join(n)).map_or(true, |old| old == b)).unwrap_or_default();
    std::fs::write(safe_join(&dir(), &name)?, b).map_err(err)?;
    Ok(name)
}

pub fn add(p: &Path) -> Res<String> {
    if p.metadata().map_err(err)?.len() > 200_000 { return Err("bad_skin".into()); }
    save(&p.file_stem().unwrap_or_default().to_string_lossy(), &std::fs::read(p).map_err(err)?)
}

pub async fn apply(token: &str, file: &str, slim: bool) -> Res<()> {
    let b = std::fs::read(safe_join(&dir(), safe_name(file)?)?).map_err(err)?;
    if !is_skin(&b) { return Err("bad_skin".into()); }
    let part = reqwest::multipart::Part::bytes(b).file_name("skin.png").mime_str("image/png").map_err(err)?;
    let form = reqwest::multipart::Form::new().text("variant", if slim { "slim" } else { "classic" }).part("file", part);
    http().post(format!("{PROFILE}/skins")).bearer_auth(token).multipart(form).send().await.and_then(|r| r.error_for_status()).map_err(err)?;
    Ok(())
}

pub async fn fetch(token: &str, name: &str) -> Res<String> {
    let p: Value = http().get(PROFILE).bearer_auth(token).send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)?;
    let skin = p["skins"].as_array().into_iter().flatten().find(|x| x["state"] == "ACTIVE").ok_or("bad_skin")?;
    let url = s(skin, "/url").replacen("http://", "https://", 1);
    if !url.starts_with("https://textures.minecraft.net/") { return Err("bad_skin".into()); }
    let b = http().get(url).send().await.and_then(|r| r.error_for_status()).map_err(err)?.bytes().await.map_err(err)?;
    save(name, &b)
}

/// The skin a player wears, as a data address. Players without an account have none.
#[tauri::command]
pub async fn player_skin(uuid: String) -> Res<Option<String>> {
    let id = uuid.replace('-', "");
    // Version 4 marks a Minecraft account; servers without account check make version 3 from the name.
    if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) || id.as_bytes()[12] != b'4' { return Ok(None); }
    let r = http().get(format!("https://sessionserver.mojang.com/session/minecraft/profile/{id}")).send().await.and_then(|r| r.error_for_status()).map_err(err)?;
    if r.status() == 204 { return Ok(None); }
    let p: Value = r.json().await.map_err(err)?;
    let t: Value = serde_json::from_slice(&B64.decode(s(&p, "/properties/0/value")).map_err(err)?).map_err(err)?;
    let url = s(&t, "/textures/SKIN/url").replacen("http://", "https://", 1);
    if !url.starts_with("https://textures.minecraft.net/") { return Ok(None); }
    let b = http().get(url).send().await.and_then(|r| r.error_for_status()).map_err(err)?.bytes().await.map_err(err)?;
    Ok(is_skin(&b).then(|| format!("data:image/png;base64,{}", B64.encode(b))))
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_skin_sized_pngs() {
        let png = |w: u32, h: u32| [b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".as_slice(), &w.to_be_bytes(), &h.to_be_bytes()].concat();
        assert!(super::is_skin(&png(64, 64)) && super::is_skin(&png(64, 32)));
        assert!(!super::is_skin(&png(128, 64)) && !super::is_skin(b"GIF89a") && !super::is_skin(b""));
    }
}
