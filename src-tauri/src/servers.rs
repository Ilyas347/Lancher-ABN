//! Minecraft servers that run on this computer.
use crate::{copy_dir, dir_size, loader, mc::{self, download, get_json, s, Task}, playit, progress, pump, store::*};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use tokio::io::AsyncWriteExt;
use tokio::sync::{mpsc, oneshot};

const PAPER: &str = "https://fill.papermc.io/v3/projects/paper";
const FABRIC: &str = "https://meta.fabricmc.net/v2/versions";

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Server {
    pub id: String,
    pub name: String,
    /// "paper", "fabric", "vanilla", or for imported ones also "forge", "neoforge" and "custom".
    pub kind: String,
    pub mc: String,
    pub memory_mb: u32,
    pub created: u64,
    pub last_active: u64,
    pub icon: String,
    pub tunnel: bool,
    /// The public address from Playit.
    pub address: String,
}

impl Server {
    pub fn root(id: &str) -> Res<PathBuf> { Ok(data_dir().join("servers").join(safe_name(id)?)) }
    fn dir(&self) -> PathBuf { data_dir().join("servers").join(&self.id) }
    pub fn files(&self) -> PathBuf { self.dir().join("files") }
    pub fn load(id: &str) -> Res<Self> { read_json(&Self::root(id)?.join("server.json")) }
    pub fn save(&self) -> Res<()> { write_json(&self.dir().join("server.json"), self) }
    pub fn all() -> Vec<Self> {
        let mut v: Vec<Self> = std::fs::read_dir(data_dir().join("servers")).into_iter().flatten().flatten()
            .filter_map(|e| Self::load(&e.file_name().to_string_lossy()).ok()).collect();
        v.sort_by_key(|x| x.name.to_lowercase());
        v
    }
    fn new(name: &str, kind: &str, mc: &str, memory_mb: u32) -> Res<Self> {
        Ok(Self { id: new_id(name)?, name: good_name(name)?, kind: kind.into(), mc: mc.into(), memory_mb: good_memory(memory_mb), created: now(), ..Default::default() })
    }
    pub fn port(&self) -> u16 { prop(&props(&self.files()), "server-port").and_then(|p| p.parse().ok()).unwrap_or(25565) }
    fn memory(&self) -> u32 { if self.memory_mb > 0 { self.memory_mb } else { auto_server_memory() } }
}

fn good_name(n: &str) -> Res<String> {
    let n = n.trim();
    if n.is_empty() || n.chars().count() > 60 { Err("bad_name".into()) } else { Ok(n.into()) }
}
fn good_memory(m: u32) -> u32 { if m == 0 { 0 } else { m.clamp(1024, total_ram_mb().max(1024)) } }
/// The owner usually plays on the same computer, so the server gets a quarter of it.
pub fn auto_server_memory() -> u32 { (total_ram_mb() / 4).clamp(1024, 4096) }

pub fn view(x: &Server) -> Value {
    let (mut v, f) = (json!(x), x.files());
    let p = props(&f);
    v["port"] = json!(x.port());
    v["max_players"] = json!(prop(&p, "max-players").and_then(|n| n.parse::<u32>().ok()).unwrap_or(20));
    v["picture"] = json!(std::fs::read(f.join("server-icon.png")).ok().filter(|b| b.len() < 200_000).map(|b| format!("data:image/png;base64,{}", B64.encode(b))));
    v
}

// ---- server.properties ---------------------------------------------------

type Props = Vec<(String, String)>;

fn unescape(t: &str) -> String {
    let (mut out, mut c) = (String::new(), t.chars());
    let mut units: Vec<u16> = vec![];
    while let Some(ch) = c.next() {
        let next = if ch == '\\' { c.next() } else { None };
        if next == Some('u') {
            let hex: String = c.by_ref().take(4).collect();
            units.push(u16::from_str_radix(&hex, 16).unwrap_or(0xFFFD));
            continue;
        }
        out.push_str(&String::from_utf16_lossy(&std::mem::take(&mut units)));
        match next { Some('n') => out.push('\n'), Some('t') => out.push('\t'), Some('r') => {} Some(x) => out.push(x), None => out.push(ch) }
    }
    out + &String::from_utf16_lossy(&units)
}
/// Old versions read Latin-1 and new ones UTF-8; escapes work in both.
fn escape(t: &str, key: bool) -> String {
    let mut out = String::new();
    for (i, ch) in t.chars().enumerate() {
        match ch {
            '\\' => out.push_str("\\\\"), '\n' => out.push_str("\\n"), '\r' => {}
            '=' | ':' | '#' | '!' => { out.push('\\'); out.push(ch) }
            ' ' if key || i == 0 => out.push_str("\\ "),
            ' '..='~' => out.push(ch),
            _ => for u in ch.encode_utf16(&mut [0; 2]) { out.push_str(&format!("\\u{u:04X}")) },
        }
    }
    out
}
fn parse_props(t: &str) -> Props {
    t.lines().map(str::trim_start).filter(|l| !l.is_empty() && !l.starts_with(['#', '!'])).filter_map(|l| {
        let mut esc = false;
        let at = l.char_indices().find(|(_, c)| { let hit = !esc && (*c == '=' || *c == ':'); esc = !esc && *c == '\\'; hit })?.0;
        Some((unescape(l[..at].trim_end()), unescape(l[at + 1..].trim_start())))
    }).collect()
}
fn props(files: &Path) -> Props { std::fs::read(files.join("server.properties")).map(|b| parse_props(&String::from_utf8_lossy(&b))).unwrap_or_default() }
fn prop<'a>(p: &'a Props, k: &str) -> Option<&'a str> { p.iter().find(|x| x.0 == k).map(|x| x.1.as_str()) }
fn set_props(files: &Path, new: &[(String, String)]) -> Res<()> {
    let mut p = props(files);
    for (k, v) in new { match p.iter_mut().find(|x| &x.0 == k) { Some(x) => x.1 = v.clone(), None => p.push((k.clone(), v.clone())) } }
    let text: String = p.iter().map(|(k, v)| format!("{}={}\n", escape(k, true), escape(v, false))).collect();
    let tmp = files.join("server.properties.tmp");
    std::fs::write(&tmp, format!("#Minecraft server properties\n{text}")).map_err(err)?;
    std::fs::rename(tmp, files.join("server.properties")).map_err(err)
}

#[tauri::command]
pub fn server_props(id: String) -> Res<Props> { Ok(props(&Server::load(&id)?.files())) }
#[tauri::command]
pub fn server_props_save(id: String, values: Props) -> Res<()> {
    let bad = |k: &str, v: &str| match k {
        "server-port" => !matches!(v.parse::<u16>(), Ok(1024..)),
        "max-players" => !matches!(v.parse::<u32>(), Ok(1..=10_000)),
        "view-distance" | "simulation-distance" => !matches!(v.parse::<u32>(), Ok(2..=32)),
        _ => k.is_empty() || k.len() > 100 || v.len() > 4000,
    };
    if let Some((k, _)) = values.iter().find(|(k, v)| bad(k, v)) { return Err(format!("{k}: ?")); }
    set_props(&Server::load(&id)?.files(), &values)
}

// ---- making one ----------------------------------------------------------

#[tauri::command]
pub async fn server_versions(kind: String) -> Res<Vec<String>> {
    let mut v: Vec<String> = match kind.as_str() {
        "paper" => get_json(PAPER).await?["versions"].as_object().into_iter().flatten().flat_map(|(_, l)| l.as_array().into_iter().flatten()).filter_map(Value::as_str).filter(|v| !v.contains('-')).map(Into::into).collect(),
        "fabric" => get_json(&format!("{FABRIC}/game")).await?.as_array().into_iter().flatten().filter(|v| v["stable"] == true).map(|v| s(v, "/version").to_string()).collect(),
        "vanilla" => mc::versions().await?["versions"].as_array().into_iter().flatten().filter(|v| v["type"] == "release").map(|v| s(v, "/id").to_string()).collect(),
        _ => return Err("pack_loader".into()),
    };
    v.sort_by_key(|x| std::cmp::Reverse(numbers(x)));
    Ok(v)
}

/// The official server file for a version.
async fn jar(kind: &str, version: &str, path: PathBuf) -> Res<Task> {
    let version = safe_name(version)?;
    match kind {
        "paper" => {
            let b = get_json(&format!("{PAPER}/versions/{version}/builds/latest")).await?;
            let d = &b["downloads"]["server:default"];
            if !s(d, "/url").starts_with("https://") { return Err("no_version".into()); }
            Ok(Task { url: s(d, "/url").into(), path, hash: Some(s(d, "/checksums/sha256").into()), size: d["size"].as_u64() })
        }
        "fabric" => {
            let l = loader::versions("fabric", version).await?.into_iter().next().ok_or("no_version")?;
            let i = get_json(&format!("{FABRIC}/installer")).await?;
            let i = i.as_array().into_iter().flatten().find(|x| x["stable"] == true).map(|x| s(x, "/version")).ok_or("no_version")?.to_string();
            Ok(Task { url: format!("{FABRIC}/loader/{version}/{l}/{}/server/jar", safe_name(&i)?), path, hash: None, size: None })
        }
        "vanilla" => {
            let v = mc::version_json(version).await?;
            let d = v.pointer("/downloads/server").ok_or("no_version")?;
            Ok(Task { url: s(d, "/url").into(), path, hash: Some(s(d, "/sha1").into()), size: d["size"].as_u64() })
        }
        _ => Err("pack_loader".into()),
    }
}

fn free_port() -> u16 {
    let used: Vec<u16> = Server::all().iter().map(Server::port).collect();
    (25565..).find(|p| !used.contains(p)).unwrap_or(25565)
}

#[tauri::command]
pub async fn server_create(app: AppHandle, name: String, kind: String, mc: String, memory_mb: u32, eula: bool) -> Res<Value> {
    if !eula { return Err("eula".into()); }
    let x = Server::new(&name, &kind, &mc, memory_mb)?;
    let (f, port) = (x.files(), free_port());
    std::fs::create_dir_all(&f).map_err(err)?;
    let made = async {
        download("server", vec![jar(&kind, &mc, f.join("server.jar")).await?], &progress(&app, "create")).await?;
        std::fs::write(f.join("eula.txt"), "eula=true\n").map_err(err)?;
        set_props(&f, &[("motd", x.name.as_str()), ("server-port", &port.to_string()), ("max-players", "20")].map(|(k, v)| (k.into(), v.into())))?;
        x.save()
    }.await;
    if let Err(e) = made { let _ = std::fs::remove_dir_all(x.dir()); return Err(e); }
    Ok(view(&x))
}

#[tauri::command]
pub async fn server_eula(id: String) -> Res<()> { std::fs::write(Server::load(&id)?.files().join("eula.txt"), "eula=true\n").map_err(err) }

/// Forge and NeoForge start from a file of arguments instead of a jar.
fn forge_args(files: &Path) -> Option<(&'static str, PathBuf)> {
    [("neoforge", "libraries/net/neoforged/neoforge"), ("forge", "libraries/net/minecraftforge/forge")].into_iter().find_map(|(kind, base)| {
        std::fs::read_dir(files.join(base)).ok()?.flatten().map(|e| e.path().join("win_args.txt")).find(|p| p.exists()).map(|p| (kind, p))
    })
}
fn main_jar(files: &Path) -> Option<PathBuf> {
    let known = files.join("server.jar");
    if known.exists() { return Some(known); }
    std::fs::read_dir(files).ok()?.flatten().filter(|e| { let n = e.file_name().to_string_lossy().to_lowercase(); n.ends_with(".jar") && !n.contains("installer") })
        .max_by_key(|e| e.metadata().map_or(0, |m| m.len())).map(|e| e.path())
}

/// What a server folder made by another program contains: (kind, Minecraft version).
fn detect(files: &Path) -> (String, String) {
    if let Some((kind, p)) = forge_args(files) {
        let v = p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy().to_string();
        let mc = if kind == "forge" { v.split('-').next().unwrap_or("").to_string() } else {
            std::fs::read_to_string(&p).ok().and_then(|t| Some(t.split("--fml.mcVersion").nth(1)?.split_whitespace().next()?.to_string())).unwrap_or_default()
        };
        return (kind.into(), mc);
    }
    let mut z = main_jar(files).and_then(|p| zip::ZipArchive::new(std::fs::File::open(p).ok()?).ok());
    let mut text = |name: &str| { let mut t = String::new(); let _ = z.as_mut()?.by_name(name).ok()?.take(1 << 20).read_to_string(&mut t); Some(t) };
    if let Some(p) = text("install.properties").map(|t| parse_props(&t)) { if let Some(v) = prop(&p, "game-version") { return ("fabric".into(), v.into()); } }
    let v = text("version.json").and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| s(&v, "/id").to_string());
    let paper = text("META-INF/MANIFEST.MF").is_some_and(|t| t.contains("paperclip"));
    let old = text("patch.properties").and_then(|t| prop(&parse_props(&t), "version").map(Into::into));
    let v = v.filter(|v| !v.is_empty()).or(old).unwrap_or_default();
    (if paper { "paper" } else if v.is_empty() { "custom" } else { "vanilla" }.into(), v)
}

/// Copy a server made by another program. The original stays as it is.
#[tauri::command]
pub async fn server_import(app: AppHandle) -> Res<Option<Value>> {
    let mut d = app.dialog().file();
    if let Some(p) = std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("SquidServers")).filter(|p| p.exists()) { d = d.set_directory(p); }
    let Some(from) = d.blocking_pick_folder() else { return Ok(None) };
    let from = from.into_path().map_err(err)?;
    progress(&app, "content")("copy", 0, 0);
    import_folder(&from).map(Some)
}

/// Copies a server made elsewhere. The original is only read.
fn import_folder(from: &Path) -> Res<Value> {
    if !from.join("server.properties").exists() || main_jar(from).is_none() && forge_args(from).is_none() { return Err("not_server".into()); }
    if from.starts_with(data_dir()) || data_dir().starts_with(from) { return Err("not_server".into()); }
    room_for(from)?;
    let (kind, version) = detect(from);
    let x = Server::new(&from.file_name().unwrap_or_default().to_string_lossy().chars().take(60).collect::<String>(), &kind, &version, 0)?;
    let port = free_port();
    if let Err(e) = copy_dir(from, &x.files()) { let _ = std::fs::remove_dir_all(x.dir()); eprintln!("import: {e}"); return Err("import_busy".into()); }
    set_props(&x.files(), &[("server-port".into(), port.to_string())])?;
    x.save()?;
    Ok(view(&x))
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Patch { name: Option<String>, memory_mb: Option<u32>, icon: Option<String>, picture: Option<String> }

#[tauri::command]
pub fn server_update(id: String, patch: Patch) -> Res<Value> {
    let mut x = Server::load(&id)?;
    if let Some(n) = patch.name { x.name = good_name(&n)?; }
    if let Some(m) = patch.memory_mb { x.memory_mb = good_memory(m); }
    if let Some(k) = patch.icon { x.icon = k.chars().take(200).collect(); }
    if let Some(p) = patch.picture {
        let b = B64.decode(p.strip_prefix("data:image/png;base64,").ok_or("bad_image")?).map_err(|_| "bad_image")?;
        let side = |i: usize| b.get(i..i + 4) == Some(&[0, 0, 0, 64]);
        if !b.starts_with(b"\x89PNG\r\n\x1a\n") || !side(16) || !side(20) { return Err("bad_image".into()); }
        std::fs::write(x.files().join("server-icon.png"), b).map_err(err)?;
    }
    x.save()?;
    Ok(view(&x))
}

#[tauri::command]
pub async fn server_copy(app: AppHandle, id: String, name: String) -> Res<Value> {
    if is_live(&app, &id) { return Err("server_running".into()); }
    let old = Server::load(&id)?;
    let x = Server { icon: old.icon.clone(), ..Server::new(&name, &old.kind, &old.mc, old.memory_mb)? };
    room_for(&old.files())?;
    let port = free_port();
    if let Err(e) = copy_dir(&old.files(), &x.files()) { let _ = std::fs::remove_dir_all(x.dir()); return Err(e); }
    set_props(&x.files(), &[("server-port".into(), port.to_string())])?;
    x.save()?;
    Ok(view(&x))
}

/// Goes to the Recycle Bin, so the world can be recovered.
#[tauri::command]
pub async fn server_delete(app: AppHandle, id: String) -> Res<()> {
    if is_live(&app, &id) { return Err("server_running".into()); }
    trash::delete(Server::load(&id)?.dir()).map_err(err)
}

// ---- running -------------------------------------------------------------

struct Live {
    input: mpsc::UnboundedSender<String>,
    kill: Option<oneshot::Sender<()>>,
    status: &'static str,
    pid: u32,
    since: Instant,
    /// Name and address of everyone inside.
    players: BTreeMap<String, String>,
    tps: Option<f32>,
    asked: Option<Instant>,
    cpu: (u64, Instant),
}
#[derive(Default)]
pub struct Servers(Mutex<HashMap<String, Live>>);

pub fn is_live(app: &AppHandle, id: &str) -> bool { app.state::<Servers>().0.lock().unwrap().contains_key(id) }

pub fn live(app: &AppHandle) -> Vec<Value> { app.state::<Servers>().0.lock().unwrap().iter().map(|(id, l)| snapshot(id, l)).collect() }
fn snapshot(id: &str, l: &Live) -> Value { json!({ "id": id, "status": l.status, "players": l.players.keys().collect::<Vec<_>>() }) }

/// Change a running server's state and tell the page.
fn change(app: &AppHandle, id: &str, f: impl FnOnce(&mut Live)) {
    let v = { let st = app.state::<Servers>(); let mut m = st.0.lock().unwrap(); let Some(l) = m.get_mut(id) else { return }; f(l); snapshot(id, l) };
    let _ = app.emit("server", v);
}

fn valid_player(n: &str) -> bool { (1..=17).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') }

#[derive(Debug, PartialEq)]
enum Event<'a> { Ready, Join(&'a str, String), Leave(&'a str), Tps(f32), TpsNoise, Other }

/// Read one console line. Chat can not imitate these: a chat line starts with <name>, which is no valid name.
fn event(line: &str) -> Event<'_> {
    let m = line.split_once("]: ").map_or(line, |x| x.1);
    let number = |t: &str| t.trim_start_matches(['*', ' ']).split(|c: char| !c.is_ascii_digit() && c != '.').next().and_then(|n| n.parse::<f32>().ok());
    if m.starts_with("Done (") { return Event::Ready; }
    if let Some((who, _)) = m.split_once(" logged in with entity id ") {
        if let Some((name, ip)) = who.split_once("[/").filter(|x| valid_player(x.0)) {
            let ip = ip.trim_end_matches(']').rsplit_once(':').map_or("", |x| x.0).trim_matches(['[', ']']);
            return Event::Join(name, ip.into());
        }
    }
    if let Some((name, _)) = m.split_once(" lost connection: ").filter(|x| valid_player(x.0)) { return Event::Leave(name); }
    if let Some(t) = m.strip_prefix("TPS from last").and_then(|t| t.split_once(": ")) { return number(t.1).map_or(Event::Other, |n| Event::Tps(n.min(20.))); }
    if let Some(ms) = m.strip_prefix("Average time per tick: ").and_then(number) { return Event::Tps(if ms > 50. { 1000. / ms } else { 20. }); }
    if ["Target tick rate: ", "The game is running", "Percentiles: "].iter().any(|p| m.starts_with(p)) || m.starts_with("P50: ") { return Event::TpsNoise; }
    Event::Other
}

/// Returns whether the line belongs in the console.
fn on_line(app: &AppHandle, id: &str, line: &str) -> bool {
    let e = event(line);
    match e {
        Event::Ready => change(app, id, |l| if l.status == "starting" { l.status = "online" }),
        Event::Join(name, ref ip) => {
            change(app, id, |l| { l.players.insert(name.into(), ip.clone()); });
            if let Ok(f) = Server::root(id).map(|d| d.join("ips.json")) {
                let mut all: BTreeMap<String, String> = read_json(&f).unwrap_or_default();
                all.insert(name.to_lowercase(), ip.clone());
                let _ = write_json(&f, &all);
            }
        }
        Event::Leave(name) => change(app, id, |l| { l.players.remove(name); }),
        Event::Tps(_) | Event::TpsNoise => {
            let st = app.state::<Servers>();
            let mut m = st.0.lock().unwrap();
            let Some(l) = m.get_mut(id) else { return true };
            if let Event::Tps(n) = e { l.tps = Some(n); }
            // Only answers to our own question are left out.
            return !l.asked.is_some_and(|a| a.elapsed() < Duration::from_secs(3));
        }
        Event::Other => {}
    }
    true
}

async fn run(app: &AppHandle, id: &str, mut input: mpsc::UnboundedReceiver<String>, mut kill: oneshot::Receiver<()>) -> Res<Option<i32>> {
    let x = Server::load(id)?;
    let f = x.files();
    if !std::fs::read_to_string(f.join("eula.txt")).is_ok_and(|t| t.replace(' ', "").to_lowercase().contains("eula=true")) { return Err("eula".into()); }
    let port = x.port();
    if tokio::time::timeout(Duration::from_millis(400), tokio::net::TcpStream::connect(("127.0.0.1", port))).await.is_ok_and(|r| r.is_ok()) { return Err("port_busy".into()); }
    let report = progress(app, id);
    let java = async {
        let version = if x.mc.is_empty() { s(&mc::versions().await?, "/latest/release").to_string() } else { x.mc.clone() };
        let v = mc::version_json(&version).await?;
        let c = s(&v, "/javaVersion/component");
        mc::java(if c.is_empty() { "jre-legacy" } else { c }, &report).await
    };
    let java = tokio::select! { r = java => r?, _ = &mut kill => return Ok(None) }.with_file_name("java.exe");
    let mut c = tokio::process::Command::new(java);
    // Fixed language: numbers in the console must stay readable for us whatever Windows is set to.
    c.arg("-Xms512M").arg(format!("-Xmx{}M", x.memory())).args(["-Duser.language=en", "-Dfile.encoding=UTF-8", "-Dstdout.encoding=UTF-8", "-Dstdin.encoding=UTF-8", "-Dterminal.jline=false", "-Dterminal.ansi=false"]);
    match forge_args(&f) {
        Some((_, p)) => { if f.join("user_jvm_args.txt").exists() { c.arg("@user_jvm_args.txt"); } c.arg(format!("@{}", p.strip_prefix(&f).map_err(err)?.display())); }
        None => { c.arg("-jar").arg(main_jar(&f).ok_or("no_jar")?); }
    }
    c.arg("nogui").current_dir(&f).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    let mut child = c.spawn().map_err(err)?;
    let (o, e, mut i) = (child.stdout.take().ok_or("no output")?, child.stderr.take().ok_or("no output")?, child.stdin.take().ok_or("no input")?);
    let pid = child.id().unwrap_or(0);
    change(app, id, |l| { l.status = "starting"; l.pid = pid; l.since = Instant::now(); });
    let pumps = [tauri::async_runtime::spawn(watch(app.clone(), id.into(), o)), tauri::async_runtime::spawn(watch(app.clone(), id.into(), e))];
    tauri::async_runtime::spawn(async move {
        while let Some(l) = input.recv().await { if i.write_all(format!("{l}\n").as_bytes()).await.is_err() || i.flush().await.is_err() { break; } }
    });
    if x.tunnel { let a = app.clone(); tauri::async_runtime::spawn(async move { if let Err(e) = playit::sync(&a).await { let _ = a.emit("playit", json!({ "error": e })); } }); }
    let code = tokio::select! {
        r = child.wait() => r.map_err(err)?.code(),
        _ = &mut kill => { child.kill().await.map_err(err)?; None }
    };
    for p in pumps { let _ = tokio::time::timeout(Duration::from_secs(2), p).await; }
    if let Ok(mut x) = Server::load(id) { x.last_active = now(); x.save()?; }
    Ok(code)
}
async fn watch(app: AppHandle, id: String, r: impl tokio::io::AsyncRead + Unpin) {
    let (a, i) = (app.clone(), id.clone());
    pump(app, id, String::new(), r, move |l| on_line(&a, &i, l)).await
}

#[tauri::command]
pub async fn server_start(app: AppHandle, id: String) -> Res<()> {
    let ((tx, rx), (ktx, krx)) = (mpsc::unbounded_channel(), oneshot::channel());
    {
        let st = app.state::<Servers>();
        let mut m = st.0.lock().unwrap();
        if m.contains_key(&id) { return Err("server_running".into()); }
        m.insert(id.clone(), Live { input: tx, kill: Some(ktx), status: "preparing", pid: 0, since: Instant::now(), players: BTreeMap::new(), tps: None, asked: None, cpu: (0, Instant::now()) });
    }
    crate::forget_log(&app, &id);
    change(&app, &id, |_| {});
    let r = run(&app, &id, rx, krx).await;
    let last = app.state::<Servers>().0.lock().unwrap().remove(&id);
    // A server that was told to stop may still leave with an odd code.
    let asked = last.is_some_and(|l| l.status == "stopping");
    let _ = app.emit("server", json!({ "id": id, "status": "stopped", "code": if asked { None } else { r.as_ref().ok().copied().flatten() } }));
    let _ = playit::sync(&app).await;
    r.map(|_| ())
}

/// Ask for a clean stop, which saves the world; `force` ends the process.
#[tauri::command]
pub fn server_stop(app: AppHandle, id: String, force: bool) {
    change(&app, &id, |l| {
        if force || l.pid == 0 { if let Some(k) = l.kill.take() { let _ = k.send(()); } } else { let _ = l.input.send("stop".into()); }
        l.status = "stopping";
    });
}

/// Stop everything, wait for the worlds to be saved, then close the launcher.
#[tauri::command]
pub async fn server_quit(app: AppHandle) {
    let ids: Vec<String> = app.state::<Servers>().0.lock().unwrap().keys().cloned().collect();
    for id in ids { server_stop(app.clone(), id, false); }
    while !app.state::<Servers>().0.lock().unwrap().is_empty() { tokio::time::sleep(Duration::from_millis(200)).await; }
    app.exit(0);
}

fn send(app: &AppHandle, id: &str, line: &str) -> Res<()> {
    let line = line.trim();
    if line.is_empty() || line.len() > 2000 || line.contains(['\n', '\r']) { return Err("bad_command".into()); }
    app.state::<Servers>().0.lock().unwrap().get(id).filter(|l| l.pid != 0).ok_or("server_off")?.input.send(line.into()).map_err(err)
}
#[tauri::command]
pub fn server_command(app: AppHandle, id: String, line: String) -> Res<()> {
    let line = line.trim().trim_start_matches('/');
    if line == "stop" { server_stop(app, id, false); return Ok(()); }
    send(&app, &id, line)
}

/// CPU time in 100 ns steps and memory in bytes.
#[cfg(windows)]
fn process_use(pid: u32) -> Option<(u64, u64)> {
    use windows_sys::Win32::{Foundation::*, System::{ProcessStatus::*, Threading::*}};
    // SAFETY: the handle is checked and closed once; both structs are plain data owned by this frame.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() { return None; }
        let (mut a, mut b, mut k, mut u): (FILETIME, FILETIME, FILETIME, FILETIME) = std::mem::zeroed();
        let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        m.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        let ok = GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u) != 0 && K32GetProcessMemoryInfo(h, &mut m, m.cb) != 0;
        CloseHandle(h);
        let t = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        ok.then(|| (t(k) + t(u), m.WorkingSetSize as u64))
    }
}
#[cfg(not(windows))]
fn process_use(_: u32) -> Option<(u64, u64)> { None }

#[cfg(windows)]
fn disk_free(p: &Path) -> u64 {
    use std::os::windows::ffi::OsStrExt;
    let w: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    // SAFETY: `w` ends with a zero and outlives the call.
    unsafe { windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(w.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()); }
    free
}
#[cfg(not(windows))]
fn disk_free(_: &Path) -> u64 { 0 }

fn numbers(v: &str) -> Vec<u32> { v.split('.').filter_map(|p| p.parse().ok()).collect() }
/// A full disk would damage more than this copy, so 1 GB stays free.
fn room_for(from: &Path) -> Res<()> {
    let free = disk_free(&data_dir());
    if free > 0 && dir_size(from) + (1 << 30) > free { Err("no_space".into()) } else { Ok(()) }
}

fn has_tick_query(mc: &str) -> bool { numbers(mc) >= vec![1, 20, 3] }

#[tauri::command]
pub fn server_stats(app: AppHandle, id: String) -> Res<Value> {
    let x = Server::load(&id)?;
    let st = app.state::<Servers>();
    let mut m = st.0.lock().unwrap();
    let Some(l) = m.get_mut(&id).filter(|l| l.pid != 0) else { return Ok(json!({ "memory_max": x.memory() })) };
    let ask = match x.kind.as_str() { "paper" => Some("tps"), _ if has_tick_query(&x.mc) => Some("tick query"), _ => None };
    if let Some(q) = ask.filter(|_| l.status == "online" && l.asked.map_or(true, |a| a.elapsed() > Duration::from_secs(5))) {
        l.asked = Some(Instant::now());
        let _ = l.input.send(q.into());
    }
    let (time, ram) = process_use(l.pid).ok_or("server_off")?;
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
    let cpu = if l.cpu.0 == 0 { 0. } else { time.saturating_sub(l.cpu.0) as f64 / 1e7 / l.cpu.1.elapsed().as_secs_f64().max(0.05) / cores * 100. };
    l.cpu = (time, Instant::now());
    Ok(json!({ "cpu": cpu.min(100.), "ram": ram, "memory_max": x.memory(), "tps": l.tps, "uptime": l.since.elapsed().as_secs() }))
}

#[tauri::command]
pub async fn server_disk(id: String) -> Res<Value> {
    let d = Server::load(&id)?.files();
    Ok(json!({ "size": dir_size(&d), "free": disk_free(&d) }))
}

/// This computer's address in the home network. Nothing is sent: connecting a UDP socket only picks the route.
#[tauri::command]
pub fn local_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("1.1.1.1:53")?; s.local_addr() }).map_or("127.0.0.1".into(), |a| a.ip().to_string())
}

// ---- players -------------------------------------------------------------

fn list(files: &Path, name: &str) -> Vec<Value> { read_json(&files.join(name)).unwrap_or_default() }

#[tauri::command]
pub async fn server_players(app: AppHandle, id: String) -> Res<Value> {
    let x = Server::load(&id)?;
    let f = x.files();
    let online = app.state::<Servers>().0.lock().unwrap().get(&id).map(|l| l.players.clone()).unwrap_or_default();
    let mut ips: BTreeMap<String, String> = read_json(&Server::root(&id)?.join("ips.json")).unwrap_or_default();
    ips.extend(online.iter().map(|(n, ip)| (n.to_lowercase(), ip.clone())));
    let (ops, bans, ipbans) = (list(&f, "ops.json"), list(&f, "banned-players.json"), list(&f, "banned-ips.json"));
    let mut all: BTreeMap<String, Value> = BTreeMap::new();
    for p in list(&f, "usercache.json").iter().chain(&ops).chain(&bans) {
        let n = s(p, "/name");
        if valid_player(n) { all.entry(n.to_lowercase()).or_insert_with(|| json!({ "name": n, "uuid": s(p, "/uuid") })); }
    }
    for n in online.keys() { all.entry(n.to_lowercase()).or_insert_with(|| json!({ "name": n, "uuid": "" })); }
    let has = |l: &[Value], k: &str| l.iter().any(|p| s(p, "/name").eq_ignore_ascii_case(k));
    let mut out: Vec<Value> = all.into_iter().map(|(k, mut p)| {
        let ip = ips.get(&k).cloned().unwrap_or_default();
        p["online"] = json!(online.keys().any(|n| n.to_lowercase() == k));
        p["op"] = json!(has(&ops, &k));
        p["banned"] = json!(has(&bans, &k));
        p["ip_banned"] = json!(!ip.is_empty() && ipbans.iter().any(|b| s(b, "/ip") == ip));
        p["ip"] = json!(ip);
        p
    }).collect();
    out.sort_by_key(|p| p["online"] != true);
    Ok(json!({ "players": out, "banned_ips": ipbans.iter().map(|b| s(b, "/ip")).collect::<Vec<_>>() }))
}

/// The date format of Minecraft's own ban lists.
fn ban_date() -> String {
    let (days, t) = ((now() / 86400) as i64, now() % 86400);
    // Civil date from days since 1970.
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{}-{m:02}-{d:02} {:02}:{:02}:{:02} +0000", yoe + era * 400 + (m <= 2) as i64, t / 3600, t / 60 % 60, t % 60)
}

/// Works on a running server through its console, and on a stopped one through its files.
#[tauri::command]
pub async fn server_player(app: AppHandle, id: String, action: String, name: String) -> Res<()> {
    let x = Server::load(&id)?;
    let f = x.files();
    let by_ip = action == "ban-ip" || action == "pardon-ip";
    if by_ip {
        let ip: std::net::IpAddr = name.parse().map_err(|_| "no_ip")?;
        // This is how the owner's own game arrives; everyone else, Playit guests included, has another address.
        if action == "ban-ip" && (name == "127.0.0.1" || ip == std::net::IpAddr::V6(std::net::Ipv6Addr::LOCALHOST)) { return Err("own_ip".into()); }
    } else if !valid_player(&name) { return Err("bad_player".into()); }
    if !["op", "deop", "kick", "ban", "pardon", "ban-ip", "pardon-ip"].contains(&action.as_str()) { return Err("bad_command".into()); }
    if is_live(&app, &id) { return send(&app, &id, &format!("{action} {name}")); }
    let (file, key) = match action.as_str() { "op" | "deop" => ("ops.json", "name"), "ban" | "pardon" => ("banned-players.json", "name"), "ban-ip" | "pardon-ip" => ("banned-ips.json", "ip"), _ => return Err("server_off".into()) };
    let path = f.join(file);
    // An unreadable list must not be replaced by an almost empty one.
    let mut l: Vec<Value> = if path.exists() { read_json(&path)? } else { vec![] };
    l.retain(|p| !s(p, &format!("/{key}")).eq_ignore_ascii_case(&name));
    if ["op", "ban", "ban-ip"].contains(&action.as_str()) {
        let mut e = if action == "op" { json!({ "level": 4, "bypassesPlayerLimit": false }) } else { json!({ "created": ban_date(), "source": "Server", "expires": "forever", "reason": "Banned by an operator." }) };
        e[key] = json!(name);
        if !by_ip {
            let known = list(&f, "usercache.json").into_iter().chain(list(&f, "ops.json")).chain(list(&f, "banned-players.json")).find(|p| s(p, "/name").eq_ignore_ascii_case(&name)).ok_or("bad_player")?;
            e["uuid"] = known["uuid"].clone();
            e["name"] = known["name"].clone();
        }
        l.push(e);
    }
    write_json(&path, &l)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn properties_survive_a_round_trip() {
        let p = parse_props("#c\nmotd=\\u00A7bABN \\u0633\nlevel-type=minecraft\\:normal\nempty=\nresource-pack=https\\://a/b?c\\=d\n");
        assert_eq!(prop(&p, "motd"), Some("§bABN س"));
        assert_eq!(prop(&p, "level-type"), Some("minecraft:normal"));
        assert_eq!(prop(&p, "resource-pack"), Some("https://a/b?c=d"));
        assert_eq!(prop(&p, "empty"), Some(""));
        for v in ["§bسيرفر 🐝", " a=b:c\\d#!", "x\ny"] { assert_eq!(unescape(&escape(v, false)), v); }
        assert!(!escape("a\nmotd=x", false).contains('\n'));
    }
    #[test]
    fn console_lines_are_understood() {
        assert_eq!(event("[00:05:11] [Server thread/INFO]: Steve_1[/10.0.0.5:57919] logged in with entity id 17 at ([world]255.8, 76.0, -344.9)"), Event::Join("Steve_1", "10.0.0.5".into()));
        assert_eq!(event("[00:05:11 INFO]: Steve[/[0:0:0:0:0:0:0:1]:57919] logged in with entity id 17 at (1, 2, 3)"), Event::Join("Steve", "0:0:0:0:0:0:0:1".into()));
        assert_eq!(event("[00:05:37 INFO]: Steve lost connection: Disconnected"), Event::Leave("Steve"));
        assert_eq!(event("[00:05:37 INFO]: <Bob> Steve lost connection: Disconnected"), Event::Other);
        assert_eq!(event("[00:05:37 INFO]: <Bob> x]: Steve lost connection: hi"), Event::Other);
        assert_eq!(event("[00:00:01] [Server thread/INFO]: Done (5.1s)! For help, type \"help\""), Event::Ready);
        assert_eq!(event("[00:00:01 INFO]: TPS from last 1m, 5m, 15m: *20.0, 19.0, 20.0"), Event::Tps(20.));
        assert_eq!(event("[00:00:01] [Server thread/INFO]: Average time per tick: 100.0ms (Target: 50.0ms)"), Event::Tps(10.));
    }
    /// ABN_DATA_DIR=<empty folder> ABN_SERVER=<server folder> cargo test import -- --ignored --nocapture
    #[test]
    #[ignore]
    fn import_existing() {
        let from = PathBuf::from(std::env::var("ABN_SERVER").unwrap());
        let before = dir_size(&from);
        let v = import_folder(&from).unwrap();
        let x = Server::load(v["id"].as_str().unwrap()).unwrap();
        println!("{} {} {} port {} size {} of {before}", x.name, x.kind, x.mc, v["port"], dir_size(&x.files()));
        assert!(main_jar(&x.files()).is_some() && x.files().join("world/level.dat").exists());
        assert_eq!(dir_size(&from), before);
        assert_eq!(import_folder(&std::env::temp_dir()).unwrap_err(), "not_server");
    }
    /// Only reads. ABN_SERVERS=<folder with server folders> cargo test detect -- --ignored --nocapture
    #[test]
    #[ignore]
    fn detect_existing() {
        for e in std::fs::read_dir(std::env::var("ABN_SERVERS").unwrap()).unwrap().flatten().filter(|e| e.path().is_dir()) {
            let d = detect(&e.path());
            println!("{:?} {d:?} port {:?}", e.file_name(), prop(&props(&e.path()), "server-port"));
            assert!(!d.1.is_empty());
        }
    }
    #[test]
    fn versions_and_dates() {
        assert!(has_tick_query("1.20.3") && has_tick_query("26.4.1") && !has_tick_query("1.20.2") && !has_tick_query("1.8.8") && !has_tick_query(""));
        assert!(ban_date().starts_with("20") && ban_date().len() == 25);
    }
}
