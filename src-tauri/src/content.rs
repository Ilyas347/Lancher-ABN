//! Mods, packs and shaders: who made them, where to get them, and modpack files.
use crate::{mc::{download, get_json, http, s, Progress, Task}, store::*};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MODRINTH: &str = "https://api.modrinth.com/v2";
const CURSE: &str = "https://api.curseforge.com/v1";

/// CurseForge keys are personal and must not be committed: given at build time, or in the data folder.
pub fn cf_key() -> Option<String> {
    std::fs::read_to_string(data_dir().join("curseforge_key.txt")).ok().or(option_env!("ABN_CURSEFORGE_KEY").map(Into::into))
        .map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
}

async fn curse(path: &str, query: &[(&str, String)]) -> Res<Value> {
    let key = cf_key().ok_or("no_cf_key")?;
    http().get(format!("{CURSE}{path}")).header("x-api-key", key).query(query).send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)
}

async fn post(path: &str, body: Value) -> Res<Value> {
    http().post(format!("{MODRINTH}{path}")).json(&body).send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)
}

fn loaders(kind: &str, loader: &str) -> Vec<String> {
    match kind {
        // Quilt also runs Fabric mods.
        "mods" if loader == "quilt" => vec!["quilt".into(), "fabric".into()],
        "mods" => vec![loader.into()], "resourcepacks" => vec!["minecraft".into()], "datapacks" => vec!["datapack".into()], _ => vec!["iris".into(), "optifine".into()] }
}

fn primary(v: &Value) -> Option<&Value> {
    let f = v["files"].as_array()?;
    f.iter().find(|f| f["primary"] == true).or(f.first())
}

fn curse_loader(loader: &str) -> &'static str { match loader { "forge" => "1", "quilt" => "5", "neoforge" => "6", _ => "4" } }

pub fn task(version: &Value, dir: &Path) -> Res<Task> {
    let f = primary(version).ok_or("this version has no file")?;
    Ok(Task { url: s(f, "/url").into(), path: safe_join(dir, safe_name(s(f, "/filename"))?)?, hash: f.pointer("/hashes/sha1").and_then(Value::as_str).map(Into::into), size: f["size"].as_u64() })
}

/// Pick the best Modrinth version of each project and of everything it requires. `seen` holds projects already installed.
pub async fn resolve(roots: Vec<String>, kind: &str, inst: &Instance, mut seen: HashSet<String>) -> Res<(Vec<Value>, Vec<String>)> {
    let (mut queue, mut found, mut missing) = (roots, vec![], vec![]);
    while let Some(slug) = queue.pop() {
        let q = [("loaders", json!(loaders(kind, &inst.loader)).to_string()), ("game_versions", json!([inst.mc]).to_string())];
        let list: Vec<Value> = http().get(format!("{MODRINTH}/project/{}/version", safe_name(&slug)?)).query(&q)
            .send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)?;
        let Some(best) = list.iter().find(|v| v["version_type"] == "release").or(list.first()) else { missing.push(slug); continue };
        // Slugs and ids both reach here; the project id is what identifies a mod.
        if !seen.insert(s(best, "/project_id").into()) { continue; }
        for d in best["dependencies"].as_array().into_iter().flatten().filter(|d| d["dependency_type"] == "required") {
            if let Some(id) = d["project_id"].as_str() { if !seen.contains(id) { queue.push(id.into()); } }
        }
        found.push(best.clone());
    }
    Ok((found, missing))
}

// ---- what is this file? ---------------------------------------------------

fn sha1_of(p: &Path) -> Res<String> {
    let (mut h, mut f) = (Sha1::new(), std::fs::File::open(p).map_err(err)?);
    std::io::copy(&mut f, &mut h).map_err(err)?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Pictures from the newest Minecraft copy on this PC that has them all, or else the most. `want` lists the places of each one, by game version.
#[tauri::command(async)]
pub fn game_textures(want: HashMap<String, Vec<String>>) -> HashMap<String, String> {
    let jars = |d: PathBuf| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path());
    let mut own: Vec<PathBuf> = jars(data_dir().join("versions")).filter(|p| p.extension().is_some_and(|e| e == "jar")).collect();
    let mut other: Vec<PathBuf> = std::env::var_os("APPDATA").into_iter().flat_map(|a| jars(PathBuf::from(a).join(".minecraft/versions"))).filter_map(|d| Some(d.join(format!("{}.jar", d.file_name()?.to_str()?)))).filter(|p| p.is_file()).collect();
    for l in [&mut own, &mut other] { l.sort_by_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok())); }
    let mut best = HashMap::new();
    // ponytail: looks into 8 copies at most, so a PC full of old versions still starts fast
    for p in own.into_iter().chain(other).take(8) {
        let Some(mut z) = std::fs::File::open(p).ok().and_then(|f| zip::ZipArchive::new(std::io::BufReader::new(f)).ok()) else { continue };
        let got: HashMap<_, _> = want.iter().filter_map(|(k, paths)| paths.iter().find_map(|n| {
            let mut b = vec![];
            z.by_name(&format!("assets/minecraft/textures/{n}.png")).ok()?.take(300_000).read_to_end(&mut b).ok()?;
            Some((k.clone(), B64.encode(b)))
        })).collect();
        if got.len() > best.len() { best = got; }
        if best.len() == want.len() { break; }
    }
    best
}

/// Name, version and picture from inside the file, for ones Modrinth does not know.
fn inside(p: &Path) -> Value {
    let Some(mut z) = std::fs::File::open(p).ok().and_then(|f| zip::ZipArchive::new(f).ok()) else { return json!({}) };
    let mut read = |n: &str, max: u64| -> Option<Vec<u8>> {
        let mut b = vec![];
        z.by_name(n).ok().filter(|f| f.size() <= max)?.take(max).read_to_end(&mut b).ok()?;
        Some(b)
    };
    let m: Value = read("fabric.mod.json", 500_000).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let toml = read("META-INF/mods.toml", 300_000).or_else(|| read("META-INF/neoforge.mods.toml", 300_000)).map(|b| String::from_utf8_lossy(&b).into_owned());
    if let Some(t) = toml {
        let get = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k)?.trim_start().strip_prefix('=')?.trim().strip_prefix('"')?.split('"').next().map(String::from)).filter(|v| !v.contains("${"));
        let icon = get("logoFile").and_then(|f| read(f.trim_start_matches('/'), 150_000)).map(|b| format!("data:image/png;base64,{}", B64.encode(b)));
        return json!({ "title": get("displayName"), "version": get("version"), "author": get("authors"), "icon": icon });
    }
    let icon = m["icon"].as_str().or_else(|| m["icon"].as_object().and_then(|o| o.values().next_back()).and_then(Value::as_str)).unwrap_or("pack.png");
    let icon = read(icon.trim_start_matches("./"), 150_000).map(|b| format!("data:image/png;base64,{}", B64.encode(b)));
    let a = &m["authors"][0];
    json!({ "title": m["name"], "version": m["version"], "author": a.as_str().or(a["name"].as_str()), "icon": icon })
}

fn files(dir: &Path) -> Vec<(String, PathBuf, String)> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let m = e.metadata().ok().filter(|m| m.is_file())?;
        let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
        let name = e.file_name().to_string_lossy().into_owned();
        Some((name.clone(), e.path(), format!("{}|{}|{t}", name.trim_end_matches(".disabled"), m.len())))
    }).collect()
}

/// Describe every file in a folder. Known answers are cached, so opening the page again needs no internet.
pub async fn identify(dir: &Path) -> Res<HashMap<String, Value>> {
    let cache_file = data_dir().join("meta/content.json");
    let mut cache: BTreeMap<String, Value> = read_json(&cache_file).unwrap_or_default();
    let all = files(dir);
    let new: Vec<_> = all.iter().filter(|f| !cache.contains_key(&f.2)).cloned().collect();
    let mut fresh: HashMap<String, Value> = HashMap::new();
    if !new.is_empty() {
        let read = tokio::task::spawn_blocking(move || new.into_iter().filter_map(|(_, p, key)| Some((key, sha1_of(&p).ok()?, inside(&p)))).collect::<Vec<_>>()).await.map_err(err)?;
        let hashes: Vec<&String> = read.iter().map(|r| &r.1).collect();
        let online = lookup(&hashes).await;
        for (key, sha, local) in &read {
            let mut v = online.as_ref().ok().and_then(|o| o.get(sha)).cloned().unwrap_or_else(|| local.clone());
            v["sha1"] = json!(sha);
            // Offline answers are shown but asked again next time.
            if online.is_ok() { cache.insert(key.clone(), v.clone()); }
            fresh.insert(key.clone(), v);
        }
        if online.is_ok() { write_json(&cache_file, &cache)?; }
    }
    Ok(all.into_iter().filter_map(|(name, _, key)| Some((name, fresh.get(&key).or(cache.get(&key))?.clone()))).collect())
}

async fn lookup(hashes: &[&String]) -> Res<HashMap<String, Value>> {
    let found = post("/version_files", json!({ "hashes": hashes, "algorithm": "sha1" })).await?;
    let found = found.as_object().cloned().unwrap_or_default();
    let ids: HashSet<&str> = found.values().map(|v| s(v, "/project_id")).collect();
    if ids.is_empty() { return Ok(HashMap::new()); }
    let list = |v: Vec<&str>| json!(v).to_string();
    let get = |path: &'static str, ids: String| async move {
        http().get(format!("{MODRINTH}{path}")).query(&[("ids", ids)]).send().await.and_then(|r| r.error_for_status()).map_err(err)?.json::<Vec<Value>>().await.map_err(err)
    };
    let projects = get("/projects", list(ids.into_iter().collect())).await?;
    let teams = get("/teams", list(projects.iter().map(|p| s(p, "/team")).collect())).await.unwrap_or_default();
    let mut owner: HashMap<&str, &str> = HashMap::new();
    for m in teams.iter().filter_map(Value::as_array).flatten() {
        if m["role"] == "Owner" || !owner.contains_key(s(m, "/team_id")) { owner.insert(s(m, "/team_id"), s(m, "/user/username")); }
    }
    let by_id: HashMap<&str, &Value> = projects.iter().map(|p| (s(p, "/id"), p)).collect();
    Ok(found.iter().filter_map(|(h, v)| {
        let p = by_id.get(s(v, "/project_id"))?;
        Some((h.clone(), json!({ "title": p["title"], "author": owner.get(s(p, "/team")), "icon": p["icon_url"], "version": v["version_number"], "version_id": v["id"], "project": p["id"], "source": "modrinth" })))
    }).collect())
}

pub async fn updates(inst: &Instance, kind: &str, dir: &Path) -> Res<HashMap<String, Value>> {
    let known = identify(dir).await?;
    let hashes: Vec<&Value> = known.values().filter(|v| v["source"] == "modrinth").map(|v| &v["sha1"]).collect();
    if hashes.is_empty() { return Ok(HashMap::new()); }
    let new = post("/version_files/update", json!({ "hashes": hashes, "algorithm": "sha1", "loaders": loaders(kind, &inst.loader), "game_versions": [inst.mc] })).await?;
    Ok(known.iter().filter_map(|(f, v)| {
        let n = new.get(s(v, "/sha1"))?;
        // A stable build is never offered an alpha or beta.
        (n["id"] != v["version_id"] && n["version_type"] == "release").then(|| (f.clone(), json!({ "id": n["id"], "version": n["version_number"] })))
    }).collect())
}

pub async fn update(old: &Path, version: &str, progress: Progress<'_>) -> Res<()> {
    let v = get_json(&format!("{MODRINTH}/version/{}", safe_name(version)?)).await?;
    // Download aside first: if that fails, the old file is still in place.
    let tmp = data_dir().join("cache/update");
    let t = task(&v, &tmp)?;
    let from = t.path.clone();
    let mut name = from.file_name().unwrap_or_default().to_os_string();
    if old.to_string_lossy().ends_with(".disabled") { name.push(".disabled"); }
    download("content", vec![t], progress).await?;
    trash::delete(old).map_err(err)?;
    std::fs::copy(&from, old.with_file_name(name)).map_err(err)?;
    let _ = std::fs::remove_file(from);
    Ok(())
}

// ---- find and install -----------------------------------------------------

pub async fn search(source: &str, kind: &str, query: &str, mc: &str, loader: &str, offset: u32) -> Res<Value> {
    if source == "curseforge" {
        let class = match kind { "mods" => 6, "resourcepacks" => 12, "shaderpacks" => 6552, "datapacks" => 6945, _ => return Err("cf_packs".into()) };
        let mut q = vec![("gameId", "432".into()), ("classId", class.to_string()), ("searchFilter", query.into()), ("sortField", "2".into()), ("sortOrder", "desc".into()), ("index", offset.to_string()), ("pageSize", "20".into())];
        if !mc.is_empty() { q.push(("gameVersion", mc.into())); }
        if kind == "mods" && LOADERS.contains(&loader) { q.push(("modLoaderType", curse_loader(loader).into())); }
        let r = curse("/mods/search", &q).await?;
        let hits: Vec<Value> = r["data"].as_array().into_iter().flatten().map(|m| json!({ "id": m["id"].to_string(), "title": m["name"], "author": m["authors"][0]["name"], "text": m["summary"], "icon": m["logo"]["thumbnailUrl"], "downloads": m["downloadCount"] })).collect();
        return Ok(json!({ "hits": hits, "total": r["pagination"]["totalCount"] }));
    }
    let ty = match kind { "mods" => "mod", "resourcepacks" => "resourcepack", "shaderpacks" => "shader", "datapacks" => "datapack", "modpacks" => "modpack", _ => return Err("unknown folder".into()) };
    let mut facets = vec![vec![format!("project_type:{ty}")]];
    if !mc.is_empty() { facets.push(vec![format!("versions:{mc}")]); }
    if ["mods", "modpacks"].contains(&kind) {
        let l = if LOADERS.contains(&loader) { loaders("mods", loader) } else { LOADERS.map(String::from).to_vec() };
        facets.push(l.iter().map(|l| format!("categories:{l}")).collect());
    }
    let r: Value = http().get(format!("{MODRINTH}/search")).query(&[("query", query), ("limit", "20"), ("offset", &offset.to_string()), ("index", if query.is_empty() { "downloads" } else { "relevance" }), ("facets", &json!(facets).to_string())])
        .send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)?;
    let hits: Vec<Value> = r["hits"].as_array().into_iter().flatten().map(|m| json!({ "id": m["project_id"], "title": m["title"], "author": m["author"], "text": m["description"], "icon": m["icon_url"], "downloads": m["downloads"] })).collect();
    Ok(json!({ "hits": hits, "total": r["total_hits"] }))
}

pub async fn install(inst: &Instance, kind: &str, dir: &Path, source: &str, project: &str, progress: Progress<'_>) -> Res<Value> {
    if source == "curseforge" { return install_curse(inst, kind, dir, project, progress).await; }
    let have = |m: HashMap<String, Value>| -> HashSet<String> { m.values().filter_map(|v| v["project"].as_str().map(Into::into)).collect() };
    let installed = have(identify(dir).await?);
    if installed.contains(project) { return Err("installed".into()); }
    let (mut found, missing) = resolve(vec![project.into()], kind, inst, installed).await?;
    if found.is_empty() { return Err("no_version".into()); }
    let mut tasks = found.iter().map(|v| task(v, dir)).collect::<Res<Vec<_>>>()?;
    // Shaders do nothing without a shader mod.
    if kind == "shaderpacks" && inst.loader != "vanilla" {
        let mods = inst.game().join("mods");
        let (iris, _) = resolve(vec![if inst.loader == "forge" { "oculus" } else { "iris" }.into()], "mods", inst, have(identify(&mods).await?)).await?;
        for v in &iris { tasks.push(task(v, &mods)?); }
        found.extend(iris);
    }
    let names: Vec<String> = tasks.iter().map(|t| t.path.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect();
    download("content", tasks, progress).await?;
    Ok(json!({ "files": names, "missing": missing }))
}

async fn install_curse(inst: &Instance, kind: &str, dir: &Path, project: &str, progress: Progress<'_>) -> Res<Value> {
    let (mut queue, mut seen, mut tasks) = (vec![project.to_string()], HashSet::new(), vec![]);
    while let Some(id) = queue.pop() {
        if !id.bytes().all(|b| b.is_ascii_digit()) { return Err("no_version".into()); }
        if !seen.insert(id.clone()) { continue; }
        let mut q = vec![("gameVersion", inst.mc.clone()), ("pageSize", "50".into())];
        if kind == "mods" { q.push(("modLoaderType", curse_loader(&inst.loader).into())); }
        let r = curse(&format!("/mods/{id}/files"), &q).await?;
        let f = r["data"].as_array().into_iter().flatten().max_by_key(|f| (f["releaseType"] == 1, s(f, "/fileDate").to_string())).ok_or("no_version")?;
        // Some authors only allow downloads from the CurseForge site.
        let url = f["downloadUrl"].as_str().ok_or("cf_blocked")?;
        let sha1 = f["hashes"].as_array().into_iter().flatten().find(|h| h["algo"] == 1).map(|h| s(h, "/value").to_string());
        tasks.push(Task { url: url.into(), path: safe_join(dir, safe_name(s(f, "/fileName"))?)?, hash: sha1, size: f["fileLength"].as_u64() });
        queue.extend(f["dependencies"].as_array().into_iter().flatten().filter(|d| d["relationType"] == 3).map(|d| d["modId"].to_string()));
    }
    let names: Vec<String> = tasks.iter().map(|t| t.path.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect();
    download("content", tasks, progress).await?;
    Ok(json!({ "files": names, "missing": [] }))
}

// ---- modpacks (.mrpack) ---------------------------------------------------

pub async fn install_pack(project: &str, progress: Progress<'_>) -> Res<Instance> {
    let list: Vec<Value> = http().get(format!("{MODRINTH}/project/{}/version", safe_name(project)?)).query(&[("loaders", json!(LOADERS).to_string())])
        .send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)?;
    let v = list.iter().find(|v| v["version_type"] == "release").or(list.first()).ok_or("no_version")?;
    let t = task(v, &data_dir().join("cache"))?;
    let file = t.path.clone();
    download("content", vec![t], progress).await?;
    let r = import(&file, progress).await;
    let _ = std::fs::remove_file(file);
    r
}

/// Hosts the .mrpack format allows; anything else in a shared pack is refused.
fn trusted(url: &str) -> bool {
    ["https://cdn.modrinth.com/", "https://github.com/", "https://raw.githubusercontent.com/", "https://gitlab.com/"].iter().any(|h| url.starts_with(h))
}

fn pack_index(file: &Path) -> Res<Value> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(file).map_err(err)?).map_err(|_| "bad_pack")?;
    let mut b = vec![];
    z.by_name("modrinth.index.json").map_err(|_| "bad_pack")?.take(20_000_000).read_to_end(&mut b).map_err(err)?;
    serde_json::from_slice(&b).map_err(|_| "bad_pack".into())
}

fn pack_tasks(ix: &Value, game: &Path) -> Res<Vec<Task>> {
    ix["files"].as_array().into_iter().flatten().filter(|f| f["env"]["client"] != "unsupported").map(|f| {
        let url = f["downloads"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|u| trusted(u)).ok_or("pack_host")?;
        let sha1 = f.pointer("/hashes/sha1").and_then(Value::as_str).ok_or("bad_pack")?;
        Ok(Task { url: url.into(), path: safe_join(game, s(f, "/path"))?, hash: Some(sha1.into()), size: f["fileSize"].as_u64() })
    }).collect()
}

fn pack_key(loader: &str) -> &str { match loader { "fabric" => "fabric-loader", "quilt" => "quilt-loader", l => l } }

pub async fn import(file: &Path, progress: Progress<'_>) -> Res<Instance> {
    let ix = pack_index(file)?;
    let d = ix["dependencies"].as_object().ok_or("bad_pack")?;
    let mut found = ("vanilla", "");
    for (k, v) in d.iter().filter(|(k, _)| *k != "minecraft") {
        let l = LOADERS.into_iter().find(|l| pack_key(l) == k).ok_or("pack_loader")?;
        found = (l, v.as_str().ok_or("bad_pack")?);
    }
    let name: String = Some(s(&ix, "/name")).filter(|n| !n.trim().is_empty()).unwrap_or("Modpack").chars().take(60).collect();
    let inst = Instance::create(&name, s(&ix, "/dependencies/minecraft"), found.0, found.1, "")?;
    let r = async {
        download("content", pack_tasks(&ix, &inst.game())?, progress).await?;
        unpack(file, &inst.game())
    }.await;
    if let Err(e) = r { let _ = std::fs::remove_dir_all(inst.dir()); return Err(e); }
    Ok(inst)
}

fn unpack(file: &Path, game: &Path) -> Res<()> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(file).map_err(err)?).map_err(err)?;
    let mut left: u64 = 8 << 30; // stops a file that unpacks without end
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(err)?;
        let name = f.name().to_string();
        let Some(rel) = name.strip_prefix("overrides/").or(name.strip_prefix("client-overrides/")).filter(|r| !r.is_empty()) else { continue };
        let out = safe_join(game, rel)?;
        if f.is_dir() { std::fs::create_dir_all(out).map_err(err)?; continue; }
        if let Some(d) = out.parent() { std::fs::create_dir_all(d).map_err(err)?; }
        let n = std::io::copy(&mut (&mut f).take(left), &mut std::fs::File::create(out).map_err(err)?).map_err(err)?;
        left -= n;
        if left == 0 { return Err("bad_pack".into()); }
    }
    Ok(())
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let r = format!("{rel}/{}", e.file_name().to_string_lossy());
        if e.path().is_dir() { walk(&e.path(), &r, out) } else { out.push((r, e.path())) }
    }
}

/// Files Modrinth has are linked, the rest are packed. Worlds, server lists and accounts stay out.
pub async fn export(inst: &Instance, to: &Path) -> Res<Value> {
    let game = inst.game();
    let mut all = vec![];
    for d in ["mods", "resourcepacks", "shaderpacks", "config"] { walk(&game.join(d), d, &mut all); }
    if game.join("options.txt").exists() { all.push(("options.txt".into(), game.join("options.txt"))); }
    all.retain(|f| !f.0.ends_with(".disabled") && !f.0.ends_with(".part"));
    let (hash, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|f| !f.0.starts_with("config/") && (f.0.ends_with(".jar") || f.0.ends_with(".zip")));
    let hash: Vec<(String, PathBuf, String)> = hash.into_iter().map(|(r, p)| sha1_of(&p).map(|h| (r, p, h))).collect::<Res<_>>()?;
    let found = if hash.is_empty() { json!({}) } else { post("/version_files", json!({ "hashes": hash.iter().map(|h| &h.2).collect::<Vec<_>>(), "algorithm": "sha1" })).await? };
    let (mut linked, mut packed) = (vec![], rest);
    for (rel, path, sha) in hash {
        match found[&sha]["files"].as_array().into_iter().flatten().find(|f| s(f, "/hashes/sha1") == sha) {
            Some(f) => linked.push(json!({ "path": rel, "hashes": f["hashes"], "downloads": [f["url"]], "fileSize": f["size"] })),
            None => packed.push((rel, path)),
        }
    }
    let mut deps = json!({ "minecraft": inst.mc });
    if inst.loader != "vanilla" {
        // Old Forge builds repeat the game version at the end; packs do not.
        deps[pack_key(&inst.loader)] = json!(inst.loader_version.trim_end_matches(&format!("-{}", inst.mc)));
    }
    let ix = json!({ "formatVersion": 1, "game": "minecraft", "versionId": "1.0.0", "name": inst.name, "files": linked, "dependencies": deps });
    let tmp = to.with_extension("mrpack.part");
    let write = || -> Res<()> {
        let mut z = zip::ZipWriter::new(std::fs::File::create(&tmp).map_err(err)?);
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("modrinth.index.json", o).map_err(err)?;
        z.write_all(&serde_json::to_vec_pretty(&ix).map_err(err)?).map_err(err)?;
        for (rel, p) in &packed {
            z.start_file(format!("overrides/{rel}"), o).map_err(err)?;
            std::io::copy(&mut std::fs::File::open(p).map_err(err)?, &mut z).map_err(err)?;
        }
        z.finish().map_err(err)?;
        std::fs::rename(&tmp, to).map_err(err)
    };
    write().inspect_err(|_| { let _ = std::fs::remove_file(&tmp); })?;
    Ok(json!({ "linked": linked.len(), "packed": packed.len() }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_packs_cannot_reach_outside() {
        let f = |path: &str, url: &str| json!({ "files": [{ "path": path, "downloads": [url], "hashes": { "sha1": "a" } }] });
        let ok = "https://cdn.modrinth.com/a.jar";
        assert!(pack_tasks(&f("mods/a.jar", ok), Path::new("g")).is_ok());
        assert!(pack_tasks(&f("../../a.exe", ok), Path::new("g")).is_err());
        assert!(pack_tasks(&f("mods/a.jar", "https://cdn.modrinth.com.evil.com/a.jar"), Path::new("g")).is_err());
        assert!(pack_tasks(&json!({ "files": [{ "path": "mods/a.jar", "downloads": [ok], "hashes": {} }] }), Path::new("g")).is_err());
    }

    /// Exports a small pack and imports it again, against the real Modrinth: `ABN_DATA_DIR=... cargo test round_trip -- --ignored`
    #[tokio::test]
    #[ignore]
    async fn pack_round_trip() {
        let quiet = |_: &str, _: u64, _: u64| {};
        let i = Instance::create("Pack", "1.21.11", "fabric", "0.20.1", "").unwrap();
        let mods = i.game().join("mods");
        install(&i, "mods", &mods, "modrinth", "AANobbMI", &quiet).await.unwrap();
        install(&i, "mods", &mods, "modrinth", "appleskin", &quiet).await.unwrap();
        std::fs::write(mods.join("mine.jar"), "private").unwrap();
        std::fs::create_dir_all(i.game().join("saves/World")).unwrap();
        std::fs::write(i.game().join("saves/World/level.dat"), "x").unwrap();
        let to = data_dir().join("p.mrpack");
        let r = export(&i, &to).await.unwrap();
        assert!(r["linked"].as_u64().unwrap() >= 3 && r["packed"] == 1, "{r}");
        let n = import(&to, &quiet).await.unwrap();
        let names = |x: &Instance| { let mut v: Vec<_> = files(&x.game().join("mods")).into_iter().map(|f| f.0).collect(); v.sort(); v };
        assert_eq!(names(&i), names(&n));
        assert!(!n.game().join("saves").exists());
        let m = identify(&mods).await.unwrap();
        println!("{m:#?}");
        assert!(m.values().any(|v| v["title"] == "Sodium" && v["icon"].is_string() && v["author"].is_string()));
    }
}
