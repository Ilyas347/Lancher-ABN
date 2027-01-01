//! Playit.gg: a public address for a server on this computer, without opening ports in the router.
//! The official agent does the tunnelling. It talks over stdin, so it always ends together with the launcher.
use crate::{mc::{download, http, s, Task}, servers::{self, Server}, store::*};
use serde_json::{json, Value};
use std::hash::{BuildHasher, Hasher};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

// Raise both together. The hash is the one GitHub shows for the signed file.
const AGENT: &str = "https://github.com/playit-cloud/playit-agent/releases/download/v2.1.1/playitd-windows-x86_64-signed.exe";
const AGENT_HASH: &str = "7b39d362b045b929e93c52a389172bfc0f323c4e0578255854391a9478d0b636";

#[derive(Default)]
pub struct Playit { agent: Mutex<Option<tokio::process::Child>>, claim: Mutex<Option<String>> }

fn dir() -> PathBuf { data_dir().join("playit") }
fn secret_file() -> PathBuf { dir().join("playit.toml") }
fn secret() -> Option<String> {
    let t = std::fs::read_to_string(secret_file()).ok()?;
    t.split('"').nth(1).filter(|k| k.len() > 20).map(Into::into)
}

/// Failures come back as a word such as "RequiresVerifiedAccount".
fn answer(v: &Value) -> Res<Value> {
    let d = &v["data"];
    match s(v, "/status") {
        "success" => Ok(d.clone()),
        "fail" => Err(match d.as_str().unwrap_or("") { "RequiresVerifiedAccount" => "playit_verify".into(), "RequiresPlayitPremium" => "playit_limit".into(), w => format!("Playit: {}", if w.is_empty() { d.to_string() } else { w.into() }) }),
        _ if s(d, "/type") == "auth" => Err("playit_key".into()),
        _ => Err(format!("Playit: {d}")),
    }
}

async fn api(path: &str, body: Value, key: Option<&str>) -> Res<Value> {
    let mut r = http().post(format!("https://api.playit.gg{path}")).json(&body);
    if let Some(k) = key { r = r.header("Authorization", format!("Agent-Key {k}")); }
    answer(&r.send().await.map_err(err)?.json().await.map_err(err)?)
}

fn field<'a>(t: &'a Value, name: &str) -> &'a str {
    t.pointer("/agent_config/fields").and_then(Value::as_array).into_iter().flatten().find(|f| f["name"] == name).map_or("", |f| s(f, "/value"))
}

async fn tunnels(key: &str) -> Res<Value> { api("/v1/agents/rundata", json!({}), Some(key)).await }

#[tauri::command]
pub async fn playit_info(p: State<'_, Playit>) -> Res<Value> {
    let running = p.agent.lock().unwrap().as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)));
    let mut out = json!({ "linked": false, "running": running, "claim": *p.claim.lock().unwrap(), "tunnels": [] });
    let Some(key) = secret() else { return Ok(out) };
    out["linked"] = json!(true);
    match tunnels(&key).await {
        Ok(d) => out["tunnels"] = json!(d["tunnels"].as_array().into_iter().flatten().map(|t| json!({ "id": t["id"], "address": t["display_address"], "port": field(t, "local_port"), "off": t["disabled_reason"] })).collect::<Vec<_>>()),
        Err(e) => out["error"] = json!(e),
    }
    Ok(out)
}

/// The user approves this computer on playit.gg; the key only comes back after that.
#[tauri::command]
pub async fn playit_link(app: AppHandle, p: State<'_, Playit>) -> Res<()> {
    // RandomState is seeded by the system, so the code cannot be guessed.
    let code = format!("{:010x}", std::hash::RandomState::new().build_hasher().finish() >> 24);
    let url = format!("https://playit.gg/claim/{code}");
    let body = json!({ "code": code, "agent_type": "self-managed", "version": concat!("abn-launcher ", env!("CARGO_PKG_VERSION")) });
    api("/claim/setup", body.clone(), None).await?;
    *p.claim.lock().unwrap() = Some(url.clone());
    let _ = app.emit("playit", ());
    let r = async {
        open::that_detached(&url).map_err(err)?;
        for _ in 0..300 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            if p.claim.lock().unwrap().as_ref() != Some(&url) { return Err("cancelled".to_string()); }
            // A short network drop must not throw away an approval that is under way.
            match api("/claim/setup", body.clone(), None).await.ok().as_ref().and_then(Value::as_str) {
                Some("UserAccepted") => {}
                Some("UserRejected") => return Err("playit_rejected".into()),
                _ => continue,
            }
            let Ok(k) = api("/claim/exchange", json!({ "code": code }), None).await else { continue };
            let key = s(&k, "/secret_key");
            if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric()) { return Err("playit_key".into()); }
            std::fs::create_dir_all(dir()).map_err(err)?;
            return std::fs::write(secret_file(), format!("secret_key = \"{key}\"\n")).map_err(err);
        }
        Err("playit_timeout".into())
    }.await;
    let mut c = p.claim.lock().unwrap();
    if c.as_ref() == Some(&url) { *c = None; }
    r
}

#[tauri::command]
pub fn playit_cancel(p: State<Playit>) { *p.claim.lock().unwrap() = None; }

#[tauri::command]
pub async fn playit_unlink(p: State<'_, Playit>) -> Res<()> {
    let old = p.agent.lock().unwrap().take();
    if let Some(mut c) = old { let _ = c.kill().await; }
    for mut x in Server::all() { if x.tunnel { x.tunnel = false; x.address.clear(); x.save()?; } }
    if secret_file().exists() { trash::delete(secret_file()).map_err(err)?; }
    Ok(())
}

async fn start_agent(app: &AppHandle) -> Res<()> {
    let p = app.state::<Playit>();
    if p.agent.lock().unwrap().as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None))) { return Ok(()); }
    let exe = dir().join("playitd-2.1.1.exe");
    download("playit", vec![Task { url: AGENT.into(), path: exe.clone(), hash: Some(AGENT_HASH.into()), size: Some(7_911_008) }], &crate::progress(app, "content")).await?;
    let mut c = tokio::process::Command::new(exe);
    c.args(["--ipc", "stdio", "--secret-path"]).arg(secret_file()).arg("--log-path").arg(dir().join("agent.log")).kill_on_drop(true)
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    let mut child = c.spawn().map_err(err)?;
    // Its events are not needed, but a full pipe would stop it.
    if let Some(mut o) = child.stdout.take() { tauri::async_runtime::spawn(async move { let _ = tokio::io::copy(&mut o, &mut tokio::io::sink()).await; }); }
    *p.agent.lock().unwrap() = Some(child);
    Ok(())
}

/// The agent runs only while a server that uses it is up.
pub async fn sync(app: &AppHandle) -> Res<()> {
    let wanted = secret().is_some() && Server::all().iter().any(|x| x.tunnel && servers::is_live(app, &x.id));
    if wanted { return start_agent(app).await; }
    let old = app.state::<Playit>().agent.lock().unwrap().take();
    if let Some(mut c) = old { let _ = c.kill().await; }
    Ok(())
}

/// Give a server a public address, or take it away.
#[tauri::command]
pub async fn server_tunnel(app: AppHandle, id: String, on: bool) -> Res<String> {
    let mut x = Server::load(&id)?;
    let key = secret().ok_or("playit_key")?;
    let port = x.port().to_string();
    let data = tunnels(&key).await?;
    let mine = data["tunnels"].as_array().into_iter().flatten().find(|t| field(t, "local_port") == port).cloned();
    if !on {
        if let Some(t) = mine { api("/tunnels/delete", json!({ "tunnel_id": t["id"] }), Some(&key)).await?; }
        x.tunnel = false; x.address.clear(); x.save()?;
        sync(&app).await?;
        return Ok(String::new());
    }
    // The agent has to have been online once before Playit lets it have tunnels.
    start_agent(&app).await?;
    if mine.is_none() {
        let fields = json!([{ "name": "local_ip", "value": "127.0.0.1" }, { "name": "local_port", "value": port }]);
        let body = json!({ "ports": { "type": "tunnel-type", "details": "minecraft-java" }, "enabled": true, "alloc": null, "firewall_id": null, "name": format!("abn-{port}"),
            "origin": { "type": "agent", "data": { "agent_id": data["agent_id"], "config": { "fields": fields } } } });
        let mut last = String::new();
        for i in 0..4 {
            if i > 0 { tokio::time::sleep(Duration::from_secs(3)).await; }
            match api("/v1/tunnels/create", body.clone(), Some(&key)).await {
                Ok(_) => { last.clear(); break; }
                Err(e) => { let wait = e.contains("AgentVersionTooOld"); last = e; if !wait { break; } }
            }
        }
        if !last.is_empty() { sync(&app).await?; return Err(last); }
    }
    // The address is handed out a few seconds after the tunnel is made.
    for _ in 0..20 {
        let d = tunnels(&key).await?;
        if let Some(a) = d["tunnels"].as_array().into_iter().flatten().find(|t| field(t, "local_port") == port).map(|t| s(t, "/display_address")).filter(|a| !a.is_empty()) {
            x = Server::load(&id)?;
            x.tunnel = true; x.address = a.into(); x.save()?;
            sync(&app).await?;
            return Ok(a.into());
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    Err("playit_slow".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn answers_are_understood() {
        assert_eq!(answer(&json!({ "status": "success", "data": "UserAccepted" })).unwrap(), "UserAccepted");
        assert_eq!(answer(&json!({ "status": "fail", "data": "RequiresVerifiedAccount" })).unwrap_err(), "playit_verify");
        assert_eq!(answer(&json!({ "status": "error", "data": { "type": "auth", "message": "InvalidAgentKey" } })).unwrap_err(), "playit_key");
        let t = json!({ "agent_config": { "fields": [{ "name": "local_ip", "value": "127.0.0.1" }, { "name": "local_port", "value": "25570" }] } });
        assert_eq!(field(&t, "local_port"), "25570");
    }
}
