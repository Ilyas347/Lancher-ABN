#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod auth;
mod content;
mod loader;
mod mc;
mod playit;
mod servers;
mod skins;
mod store;

use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use servers::Server;
use store::*;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::oneshot;

#[derive(Default)]
struct App {
    /// Instances being prepared or running; the sender stops them.
    running: Mutex<HashMap<String, Option<oneshot::Sender<()>>>>,
    logs: Mutex<HashMap<String, VecDeque<String>>>,
    login: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
    /// Instance asked for by a desktop shortcut.
    autolaunch: Mutex<Option<String>>,
}

fn is_running(app: &AppHandle, id: &str) -> bool { app.state::<App>().running.lock().unwrap().contains_key(id) || servers::is_live(app, id) }
fn forget_log(app: &AppHandle, id: &str) { app.state::<App>().logs.lock().unwrap().remove(id); }

fn public_accounts() -> Value {
    json!(accounts().iter().map(|a| json!({ "id": a.id, "name": a.name })).collect::<Vec<_>>())
}

const IMAGES: &[&str] = &["png", "jpg", "jpeg", "webp"];

fn icon_path(i: &Instance) -> Option<PathBuf> {
    if let Some(f) = i.icon.strip_prefix("file:") { return safe_name(f).ok().map(|f| data_dir().join("icons").join(f)).filter(|p| p.exists()); }
    // 0.1.0 kept the picture inside the instance.
    if i.icon.is_empty() { IMAGES.iter().map(|e| i.dir().join(format!("icon.{e}"))).find(|p| p.exists()) } else { None }
}

fn view(i: &Instance) -> Value {
    let mut v = json!(i);
    v["icon_path"] = json!(icon_path(i));
    v
}

fn background() -> Option<PathBuf> {
    std::fs::read_dir(data_dir().join("backgrounds")).ok()?.flatten().map(|e| e.path()).next()
}

/// Ask for a picture and copy it into `dir`, never replacing one that is there.
fn pick_image(app: &AppHandle, dir: &Path) -> Res<Option<String>> {
    let Some(f) = app.dialog().file().add_filter("Image", IMAGES).blocking_pick_file() else { return Ok(None) };
    let f = f.into_path().map_err(err)?;
    let part = |x: Option<&std::ffi::OsStr>| x.and_then(|e| e.to_str()).unwrap_or("").to_string();
    let (stem, ext) = (part(f.file_stem()), part(f.extension()).to_lowercase());
    if !IMAGES.contains(&ext.as_str()) { return Err("bad_image".into()); }
    std::fs::create_dir_all(dir).map_err(err)?;
    let name = (0..).map(|n| if n == 0 { format!("{stem}.{ext}") } else { format!("{stem}-{n}.{ext}") }).find(|n| !dir.join(n).exists()).unwrap_or_default();
    std::fs::copy(&f, dir.join(&name)).map_err(err)?;
    Ok(Some(name))
}

#[tauri::command]
fn state(handle: AppHandle, app: State<App>) -> Value {
    let ram = total_ram_mb();
    json!({
        "version": env!("CARGO_PKG_VERSION"), "settings": Settings::load(), "accounts": public_accounts(),
        "instances": Instance::all().iter().map(view).collect::<Vec<_>>(),
        "running": app.running.lock().unwrap().keys().cloned().collect::<Vec<_>>(),
        "ram": ram, "auto_memory": auto_memory(ram), "can_sign_in": !auth::client_id().is_empty(), "data_dir": data_dir(),
        "curseforge": content::cf_key().is_some(), "background": background(), "servers": Server::all().iter().map(servers::view).collect::<Vec<_>>(), "live": servers::live(&handle), "auto_server_memory": servers::auto_server_memory(), "autolaunch": app.autolaunch.lock().unwrap().take(),
    })
}

#[tauri::command]
fn save_settings(mut settings: Settings) -> Res<()> {
    if settings.memory_mb != 0 { settings.memory_mb = settings.memory_mb.clamp(1024, total_ram_mb().max(1024)); }
    settings.save()
}

#[tauri::command]
async fn versions() -> Res<Value> {
    let v = mc::versions().await?;
    Ok(json!(v["versions"].as_array().into_iter().flatten().map(|x| json!({ "id": x["id"], "type": x["type"] })).collect::<Vec<_>>()))
}

#[tauri::command]
async fn loader_versions(loader: String, mc: String) -> Res<Vec<String>> { loader::versions(&loader, &mc).await }

fn progress(app: &AppHandle, id: &str) -> impl Fn(&str, u64, u64) + Send + Sync {
    let (app, id) = (app.clone(), id.to_string());
    move |stage, done, total| { let _ = app.emit("progress", json!({ "id": id, "stage": stage, "done": done, "total": total })); }
}

#[tauri::command]
async fn create_instance(app: AppHandle, name: String, mc: String, loader: String, loader_version: String, preset: String) -> Res<Value> {
    let inst = Instance::create(&name, &mc, &loader, &loader_version, &preset)?;
    // A failed mod download leaves a working instance, so report it rather than failing the creation.
    let (missing, warning) = match mc::install_preset(&inst, &progress(&app, "create")).await {
        Ok(m) => (m, None), Err(e) => (vec![], Some(e)),
    };
    Ok(json!({ "instance": view(&inst), "missing": missing, "warning": warning }))
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Patch {
    name: Option<String>, group: Option<String>, notes: Option<String>, icon: Option<String>, favorite: Option<bool>,
    memory_mb: Option<u32>, mc: Option<String>, loader: Option<String>, loader_version: Option<String>,
}

#[tauri::command]
fn update_instance(app: AppHandle, id: String, patch: Patch) -> Res<Value> {
    let mut i = Instance::load(&id)?;
    if let Some(n) = patch.name.map(|n| n.trim().to_string()) {
        if n.is_empty() || n.chars().count() > 60 { return Err("bad_name".into()); }
        i.name = n;
    }
    if let Some(g) = patch.group { i.group = g.trim().chars().take(40).collect(); }
    if let Some(n) = patch.notes { i.notes = n.chars().take(20_000).collect(); }
    if let Some(k) = patch.icon {
        let name = k.strip_prefix("file:").or(k.strip_prefix("builtin:")).ok_or("bad_image")?;
        safe_name(name)?;
        i.icon = k;
    }
    if let Some(f) = patch.favorite { i.favorite = f; }
    if let Some(m) = patch.memory_mb { i.memory_mb = if m == 0 { 0 } else { m.clamp(1024, total_ram_mb().max(1024)) }; }
    if let (Some(mc), Some(loader)) = (patch.mc, patch.loader) {
        if is_running(&app, &id) { return Err("running".into()); }
        let modded = LOADERS.contains(&loader.as_str());
        if !modded && loader != "vanilla" { return Err("pack_loader".into()); }
        i.mc = safe_name(&mc)?.into();
        i.loader_version = if modded { safe_name(patch.loader_version.as_deref().unwrap_or(""))?.into() } else { String::new() };
        i.loader = loader;
    }
    i.save()?;
    Ok(view(&i))
}

fn copy_dir(from: &Path, to: &Path) -> Res<()> {
    std::fs::create_dir_all(to).map_err(err)?;
    for e in std::fs::read_dir(from).map_err(err)?.flatten() {
        let dest = to.join(e.file_name());
        if e.file_type().map_err(err)?.is_dir() { copy_dir(&e.path(), &dest)?; } else { std::fs::copy(e.path(), dest).map_err(err)?; }
    }
    Ok(())
}

#[tauri::command]
async fn copy_instance(app: AppHandle, id: String, name: String) -> Res<Value> {
    if is_running(&app, &id) { return Err("running".into()); }
    let old = Instance::load(&id)?;
    let new = Instance { playtime: 0, last_played: 0, favorite: false, id: String::new(), name: String::new(), ..old.clone() };
    let made = Instance::create(&name, &old.mc, &old.loader, &old.loader_version, &old.preset)?;
    if let Err(e) = copy_dir(&old.game(), &made.game()) { let _ = std::fs::remove_dir_all(made.dir()); return Err(e); }
    if old.icon.is_empty() { if let Some(p) = icon_path(&old) { let _ = std::fs::copy(&p, made.dir().join(p.file_name().unwrap_or_default())); } }
    let new = Instance { id: made.id, name: made.name, created: made.created, ..new };
    new.save()?;
    Ok(view(&new))
}

#[tauri::command]
async fn create_shortcut(id: String) -> Res<()> {
    let i = Instance::load(&id)?;
    let name: String = i.name.chars().filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control()).collect();
    // Values go through the environment, so a name can never become part of the script.
    let script = "$d=[Environment]::GetFolderPath('Desktop'); $s=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $d ($env:ABN_NAME+'.lnk'))); $s.TargetPath=$env:ABN_EXE; $s.Arguments='--launch '+$env:ABN_ID; $s.Save()";
    let mut c = tokio::process::Command::new("powershell.exe");
    c.args(["-NoProfile", "-NonInteractive", "-Command", script]).env("ABN_NAME", name.trim()).env("ABN_ID", &i.id).env("ABN_EXE", std::env::current_exe().map_err(err)?);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    let o = c.output().await.map_err(err)?;
    if o.status.success() && o.stderr.is_empty() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
}

#[tauri::command]
fn icons_list() -> Vec<Value> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(data_dir().join("icons")).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| IMAGES.contains(&e.to_lowercase().as_str()))).collect();
    v.sort();
    v.iter().map(|p| json!({ "file": p.file_name().unwrap_or_default().to_string_lossy(), "path": p })).collect()
}
#[tauri::command]
async fn icon_add(app: AppHandle) -> Res<Option<String>> { pick_image(&app, &data_dir().join("icons")) }
#[tauri::command]
async fn icon_remove(file: String) -> Res<()> { trash::delete(safe_join(&data_dir().join("icons"), safe_name(&file)?)?).map_err(err) }

#[tauri::command]
async fn background_pick(app: AppHandle) -> Res<bool> {
    let old = background();
    let picked = pick_image(&app, &data_dir().join("backgrounds"))?.is_some();
    if let (true, Some(o)) = (picked, old) { let _ = std::fs::remove_file(o); }
    Ok(picked)
}
#[tauri::command]
fn background_reset() -> Res<()> { background().map_or(Ok(()), |p| std::fs::remove_file(p).map_err(err)) }

/// Goes to the Recycle Bin, so worlds can be recovered.
#[tauri::command]
async fn delete_instance(app: AppHandle, id: String) -> Res<()> {
    if is_running(&app, &id) { return Err("running".into()); }
    trash::delete(Instance::load(&id)?.dir()).map_err(err)
}

// ---- content -------------------------------------------------------------

fn content_dir(id: &str, kind: &str, world: &str) -> Res<(PathBuf, &'static [&'static str])> {
    if let Some(k) = kind.strip_prefix("server-") {
        let f = Server::load(id)?.files();
        return Ok(match k { "mods" | "plugins" => (f.join(k), &["jar"]), "files" => (f, &[]), _ => return Err("unknown folder".into()) });
    }
    let g = Instance::load(id)?.game();
    Ok(match kind {
        "mods" => (g.join("mods"), &["jar"]),
        "resourcepacks" => (g.join("resourcepacks"), &["zip"]),
        "shaderpacks" => (g.join("shaderpacks"), &["zip"]),
        "datapacks" => (safe_join(&g.join("saves"), safe_name(world)?)?.join("datapacks"), &["zip"]),
        "saves" => (g.join("saves"), &[]),
        "screenshots" => (g.join("screenshots"), &["png"]),
        "" => (g, &[]),
        _ => return Err("unknown folder".into()),
    })
}

#[tauri::command]
async fn content_list(id: String, kind: String, world: String) -> Res<Vec<Value>> {
    let (dir, exts) = content_dir(&id, &kind, &world)?;
    let mut out = vec![];
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(m) = e.metadata() else { continue };
        let file = e.file_name().to_string_lossy().into_owned();
        let shown = file.strip_suffix(".disabled").unwrap_or(&file);
        let wanted = if m.is_dir() { kind != "mods" && !kind.starts_with("server-") } else { exts.iter().any(|x| shown.to_lowercase().ends_with(&format!(".{x}"))) };
        if !wanted { continue; }
        let t = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        out.push(json!({ "file": file, "name": shown, "enabled": shown == file, "dir": m.is_dir(), "size": m.len(), "modified": t }));
    }
    out.sort_by_key(|v| v["name"].as_str().unwrap_or("").to_lowercase());
    Ok(out)
}

fn content_file(id: &str, kind: &str, world: &str, file: &str) -> Res<PathBuf> {
    if kind.is_empty() { return Err("unknown folder".into()); }
    safe_join(&content_dir(id, kind, world)?.0, safe_name(file)?)
}

#[tauri::command]
async fn content_toggle(app: AppHandle, id: String, kind: String, world: String, file: String) -> Res<()> {
    if is_running(&app, &id) { return Err("running".into()); }
    let from = content_file(&id, &kind, &world, &file)?;
    let to = from.with_file_name(match file.strip_suffix(".disabled") { Some(n) => n.to_string(), None => format!("{file}.disabled") });
    if to.exists() { return Err("exists".into()); }
    std::fs::rename(from, to).map_err(err)
}

#[tauri::command]
async fn content_delete(app: AppHandle, id: String, kind: String, world: String, file: String) -> Res<()> {
    if is_running(&app, &id) { return Err("running".into()); }
    trash::delete(content_file(&id, &kind, &world, &file)?).map_err(err)
}

#[tauri::command]
async fn content_add(app: AppHandle, id: String, kind: String, world: String) -> Res<usize> {
    let (dir, exts) = content_dir(&id, &kind, &world)?;
    if exts.is_empty() { return Err("unknown folder".into()); }
    let files = app.dialog().file().add_filter(&kind, exts).blocking_pick_files().unwrap_or_default();
    std::fs::create_dir_all(&dir).map_err(err)?;
    let mut n = 0;
    for f in files {
        let f = f.into_path().map_err(err)?;
        std::fs::copy(&f, dir.join(f.file_name().ok_or("bad file")?)).map_err(err)?;
        n += 1;
    }
    Ok(n)
}

/// Names, authors and pictures for the files in a folder, by file name.
#[tauri::command]
async fn content_meta(id: String, kind: String, world: String) -> Res<HashMap<String, Value>> {
    content::identify(&content_dir(&id, &kind, &world)?.0).await
}

#[tauri::command]
async fn content_updates(id: String, kind: String, world: String) -> Res<HashMap<String, Value>> {
    let i = Instance::load(&id)?;
    content::updates(&i, &kind, &content_dir(&id, &kind, &world)?.0).await
}

#[tauri::command]
async fn content_update(app: AppHandle, id: String, kind: String, world: String, file: String, version: String) -> Res<()> {
    if is_running(&app, &id) { return Err("running".into()); }
    let old = content_file(&id, &kind, &world, &file)?;
    content::update(&old, &version, &progress(&app, "content")).await
}

#[tauri::command]
async fn search(source: String, kind: String, query: String, mc: String, loader: String, offset: u32) -> Res<Value> {
    content::search(&source, &kind, &query, &mc, &loader, offset).await
}

#[tauri::command]
async fn install(app: AppHandle, id: String, kind: String, world: String, source: String, project: String) -> Res<Value> {
    if is_running(&app, &id) { return Err("running".into()); }
    let i = Instance::load(&id)?;
    if kind == "mods" && i.loader == "vanilla" { return Err("needs_loader".into()); }
    let dir = content_dir(&id, &kind, &world)?.0;
    content::install(&i, &kind, &dir, &source, &project, &progress(&app, "content")).await
}

#[tauri::command]
async fn install_pack(app: AppHandle, project: String) -> Res<Value> {
    content::install_pack(&project, &progress(&app, "content")).await.map(|i| view(&i))
}

#[tauri::command]
async fn import_pack(app: AppHandle) -> Res<Option<Value>> {
    let Some(f) = app.dialog().file().add_filter("Modpack", &["mrpack"]).blocking_pick_file() else { return Ok(None) };
    content::import(&f.into_path().map_err(err)?, &progress(&app, "content")).await.map(|i| Some(view(&i)))
}

#[tauri::command]
async fn export_pack(app: AppHandle, id: String) -> Res<Option<Value>> {
    let i = Instance::load(&id)?;
    let Some(f) = app.dialog().file().add_filter("Modpack", &["mrpack"]).set_file_name(format!("{}.mrpack", i.name)).blocking_save_file() else { return Ok(None) };
    content::export(&i, &f.into_path().map_err(err)?).await.map(Some)
}

fn dir_size(p: &Path) -> u64 {
    std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| match e.metadata() {
        Ok(m) if m.is_dir() => dir_size(&e.path()), Ok(m) => m.len(), Err(_) => 0,
    }).sum()
}

#[tauri::command]
async fn instance_info(id: String) -> Res<Value> {
    let i = Instance::load(&id)?;
    let mods = std::fs::read_dir(i.game().join("mods")).map(|d| d.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".jar")).count()).unwrap_or(0);
    Ok(json!({ "size": dir_size(&i.dir()), "mods": mods }))
}

#[tauri::command]
async fn open_folder(id: Option<String>, kind: String, world: String) -> Res<()> {
    let dir = match id {
        Some(id) => content_dir(&id, &kind, &world)?.0,
        None => match kind.as_str() { k @ ("instances" | "icons" | "skins") => data_dir().join(k), _ => data_dir() },
    };
    std::fs::create_dir_all(&dir).map_err(err)?;
    open::that_detached(dir).map_err(err)
}

/// The page can only open these, never an address of its own.
#[tauri::command]
fn open_link(what: String) -> Res<()> {
    open::that_detached(match what.as_str() {
        "buy" => "https://www.minecraft.net/store/minecraft-java-bedrock-edition-pc",
        "device" => "https://www.microsoft.com/link",
        "fabric" => "https://fabricmc.net/",
        "forge" => "https://www.patreon.com/LexManos",
        "skinmotion" => "https://sketchfab.com/3d-models/minecraft-idle-and-walking-animation-a3f0270cc1ef42d59be153204d03b0f8",
        "curseforge" => "https://console.curseforge.com/",
        "modrinth" => "https://modrinth.com/",
        "eula" => "https://aka.ms/MinecraftEULA",
        "playit" => "https://playit.gg/account/tunnels",
        _ => return Err("unknown link".into()),
    }).map_err(err)
}

// ---- accounts ------------------------------------------------------------

fn put_account(a: Account) -> Res<()> {
    let mut all = accounts();
    match all.iter_mut().find(|x| x.id == a.id) { Some(x) => *x = a, None => all.push(a) }
    save_accounts(&all)
}

#[tauri::command]
async fn login_start(app: AppHandle) -> Res<Value> {
    let code = auth::start().await?;
    let shown = json!({ "code": code["user_code"], "expires": code["expires_in"] });
    let a = app.clone();
    let task = tauri::async_runtime::spawn(async move {
        let r = auth::finish(&code).await.and_then(|acc| {
            let mut s = Settings::load();
            s.active_account = Some(acc.id.clone());
            put_account(acc)?;
            s.save()
        });
        let _ = a.emit("login", json!({ "error": r.err() }));
    });
    if let Some(old) = app.state::<App>().login.lock().unwrap().replace(task) { old.abort(); }
    Ok(shown)
}

#[tauri::command]
fn login_cancel(app: State<App>) { if let Some(t) = app.login.lock().unwrap().take() { t.abort(); } }

#[tauri::command]
fn remove_account(id: String) -> Res<()> {
    save_accounts(&accounts().into_iter().filter(|a| a.id != id).collect())?;
    let mut s = Settings::load();
    if s.active_account.as_deref() == Some(&id) { s.active_account = accounts().first().map(|a| a.id.clone()); s.save()?; }
    Ok(())
}

// ---- play ----------------------------------------------------------------

/// The active account with a fresh token.
async fn signed_in() -> Res<(Account, bool)> {
    let active = Settings::load().active_account;
    let a = accounts().into_iter().find(|a| Some(&a.id) == active.as_ref()).ok_or("no_account")?;
    match auth::refresh(&a).await {
        auth::Refresh::Ok(n) => { if n.expires != a.expires { put_account(n.clone())?; } Ok((n, true)) }
        // The account proved it owns the game when it was added, so it may keep playing without internet.
        auth::Refresh::Offline => Ok((a, false)),
        auth::Refresh::Failed(e) => Err(e),
    }
}

#[tauri::command]
async fn skin_apply(file: String, slim: bool) -> Res<()> {
    let (a, online) = signed_in().await?;
    if !online { return Err("offline".into()); }
    skins::apply(&unseal(&a.token)?, &file, slim).await
}

#[tauri::command]
async fn skin_fetch() -> Res<String> {
    let (a, online) = signed_in().await?;
    if !online { return Err("offline".into()); }
    skins::fetch(&unseal(&a.token)?, &a.name).await
}

#[tauri::command]
async fn skin_add(app: AppHandle) -> Res<Option<String>> {
    let Some(f) = app.dialog().file().add_filter("Skin", &["png"]).blocking_pick_file() else { return Ok(None) };
    skins::add(&f.into_path().map_err(err)?).map(Some)
}

async fn player(demo: bool) -> Res<mc::Player> {
    if demo { return Ok(mc::Player { name: "Demo".into(), uuid: "0".repeat(32), token: "0".into(), demo: true }); }
    let (a, online) = signed_in().await?;
    Ok(mc::Player { token: if online { unseal(&a.token)? } else { "0".into() }, name: a.name, uuid: a.id, demo: false })
}

/// Newer versions log XML; show the readable part. Returns None for lines that only carry markup.
fn clean_log(line: &str, level: &mut String) -> Option<String> {
    let t = line.trim();
    if t.starts_with("<log4j:Event") {
        let attr = |k: &str| t.split(&format!("{k}=\"")).nth(1).and_then(|x| x.split('"').next()).unwrap_or("").to_string();
        *level = format!("[{}/{}] ", attr("thread"), attr("level"));
        return None;
    }
    if t == "</log4j:Event>" { return None; }
    if let Some(m) = t.strip_prefix("<log4j:Message><![CDATA[") {
        return Some(std::mem::take(level) + m.strip_suffix("]]></log4j:Message>").unwrap_or(m));
    }
    if let Some(m) = t.strip_prefix("<log4j:Throwable><![CDATA[") { return Some(m.replace("]]></log4j:Throwable>", "")); }
    Some(line.replace("]]></log4j:Message>", "").replace("]]></log4j:Throwable>", ""))
}

/// `keep` sees every line and decides whether it is shown.
async fn pump(app: AppHandle, id: String, secret: String, r: impl AsyncRead + Unpin, keep: impl Fn(&str) -> bool) {
    let mut r = BufReader::new(r);
    let (mut raw, mut level) = (vec![], String::new());
    let mut batch: Vec<String> = vec![];
    let mut tick = tokio::time::interval(std::time::Duration::from_millis(250));
    let flush = |batch: &mut Vec<String>| {
        if batch.is_empty() { return; }
        let app_state = app.state::<App>();
        let mut logs = app_state.logs.lock().unwrap();
        let l = logs.entry(id.clone()).or_default();
        l.extend(batch.iter().cloned());
        while l.len() > 2000 { l.pop_front(); }
        drop(logs);
        let _ = app.emit("log", json!({ "id": id, "lines": std::mem::take(batch) }));
    };
    loop {
        tokio::select! {
            n = r.read_until(b'\n', &mut raw) => {
                if !matches!(n, Ok(n) if n > 0) { break; }
                let mut line = String::from_utf8_lossy(&raw).trim_end().to_string();
                raw.clear();
                if secret.len() > 8 { line = line.replace(&secret, "***"); }
                batch.extend(clean_log(&line, &mut level).filter(|l| keep(l)));
            }
            _ = tick.tick() => flush(&mut batch),
        }
    }
    flush(&mut batch);
}

async fn play(app: &AppHandle, id: &str, demo: bool, mut stop: oneshot::Receiver<()>) -> Res<Option<i32>> {
    let inst = Instance::load(id)?;
    let settings = Settings::load();
    let memory = [inst.memory_mb, settings.memory_mb].into_iter().find(|m| *m > 0).unwrap_or_else(|| auto_memory(total_ram_mb()));
    let report = progress(app, id);
    let ready = async { let p = player(demo).await?; Ok::<_, String>((mc::prepare(&inst, &p, memory, &report).await?, p.token)) };
    let (l, secret) = tokio::select! { r = ready => r?, _ = &mut stop => return Ok(None) };
    let mut c = tokio::process::Command::new(&l.java);
    c.args(&l.args).current_dir(&l.cwd).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = c.spawn().map_err(err)?;
    let (o, e) = (child.stdout.take().ok_or("no output")?, child.stderr.take().ok_or("no output")?);
    let pumps = [tauri::async_runtime::spawn(pump(app.clone(), id.into(), secret.clone(), o, |_| true)), tauri::async_runtime::spawn(pump(app.clone(), id.into(), secret, e, |_| true))];
    let _ = app.emit("status", json!({ "id": id, "status": "running" }));
    if settings.minimize_on_launch { if let Some(w) = app.get_webview_window("main") { let _ = w.minimize(); } }
    let begin = now();
    let (code, stopped) = tokio::select! {
        r = child.wait() => (r.map_err(err)?.code(), false),
        _ = &mut stop => { child.kill().await.map_err(err)?; (None, true) }
    };
    for p in pumps { let _ = tokio::time::timeout(std::time::Duration::from_secs(2), p).await; }
    // Reload: the player may have renamed it while the game was open.
    if let Ok(mut i) = Instance::load(id) { i.last_played = now(); i.playtime += now() - begin; i.save()?; }
    Ok(if stopped { None } else { code })
}

#[tauri::command]
async fn launch(app: AppHandle, id: String, demo: bool) -> Res<()> {
    let (tx, rx) = oneshot::channel();
    {
        let st = app.state::<App>();
        let mut run = st.running.lock().unwrap();
        if run.contains_key(&id) { return Err("running".into()); }
        run.insert(id.clone(), Some(tx));
        st.logs.lock().unwrap().remove(&id);
    }
    let _ = app.emit("status", json!({ "id": id, "status": "preparing" }));
    let r = play(&app, &id, demo, rx).await;
    app.state::<App>().running.lock().unwrap().remove(&id);
    if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); }
    let _ = app.emit("status", json!({ "id": id, "status": "stopped", "code": r.as_ref().ok().copied().flatten() }));
    r.map(|_| ())
}

#[tauri::command]
fn stop(app: State<App>, id: String) {
    if let Some(tx) = app.running.lock().unwrap().get_mut(&id).and_then(Option::take) { let _ = tx.send(()); }
}

#[tauri::command]
fn get_log(app: State<App>, id: String) -> Vec<String> {
    app.logs.lock().unwrap().get(&id).map(|l| l.iter().cloned().collect()).unwrap_or_default()
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(App { autolaunch: Mutex::new(std::env::args().skip_while(|a| a != "--launch").nth(1)), ..Default::default() })
        .manage(servers::Servers::default()).manage(playit::Playit::default())
        .on_window_event(|w, e| if let tauri::WindowEvent::CloseRequested { api, .. } = e {
            // Closing now would cut the servers off without saving.
            if !servers::live(w.app_handle()).is_empty() { api.prevent_close(); let _ = w.emit("closing", ()); }
        })
        .setup(|app| {
            let dir = data_dir().join("instances");
            std::fs::create_dir_all(&dir)?;
            // Only pictures and instance folders are readable by the page.
            app.asset_protocol_scope().allow_directory(&dir, true)?;
            for d in ["icons", "backgrounds"] {
                std::fs::create_dir_all(data_dir().join(d))?;
                app.asset_protocol_scope().allow_directory(data_dir().join(d), false)?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![content::game_textures, state, save_settings, versions, loader_versions, create_instance, update_instance, delete_instance,
            copy_instance, create_shortcut, icons_list, icon_add, icon_remove, background_pick, background_reset,
            content_meta, content_updates, content_update, search, install, install_pack, import_pack, export_pack,
            skins::skins_list, skins::skin_remove, skin_add, skin_apply, skin_fetch, content_list, content_toggle, content_delete, content_add, instance_info, open_folder, open_link,
            servers::server_versions, servers::server_create, servers::server_eula, servers::server_import, servers::server_update, servers::server_copy, servers::server_delete,
            servers::server_start, servers::server_stop, servers::server_quit, servers::server_command, servers::server_stats, servers::server_disk, servers::server_props, servers::server_props_save,
            servers::server_players, servers::server_player, servers::local_ip, skins::player_skin, playit::playit_info, playit::playit_link, playit::playit_cancel, playit::playit_unlink, playit::server_tunnel,
            login_start, login_cancel, remove_account, launch, stop, get_log])
        .run(tauri::generate_context!())
        .expect("ABN Launcher could not start");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xml_logs_become_text() {
        let mut l = String::new();
        let src = ["<log4j:Event logger=\"a\" timestamp=\"1\" level=\"INFO\" thread=\"Render thread\">", "  <log4j:Message><![CDATA[Hello <b>]]></log4j:Message>", "</log4j:Event>", "plain"];
        let got: Vec<String> = src.iter().filter_map(|x| clean_log(x, &mut l)).collect();
        assert_eq!(got, ["[Render thread/INFO] Hello <b>", "plain"]);
    }
    #[test]
    fn every_preset_has_the_performance_mods() {
        for p in ["survival", "hardcore", "pvp"] { assert!(mc::preset_mods(p, "fabric").contains(&"sodium")); }
        assert!(mc::preset_mods("", "fabric").is_empty());
    }
}
