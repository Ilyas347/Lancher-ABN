//! Data on disk: settings, instances, accounts.
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub type Res<T> = Result<T, String>;
pub fn err<E: std::fmt::Display>(e: E) -> String { e.to_string() }

pub fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

/// `ABN_DATA_DIR` overrides the default, for portable installs and tests.
pub fn data_dir() -> PathBuf {
    std::env::var_os("ABN_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_else(|| ".".into())).join("ABNLauncher")
    })
}

/// Join a path that came from a download index, an archive or the UI, refusing anything that escapes `base`.
pub fn safe_join(base: &Path, rel: &str) -> Res<PathBuf> {
    let ok = !rel.is_empty() && !rel.contains(':') && Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)));
    if ok { Ok(base.join(rel)) } else { Err(format!("unsafe path: {rel}")) }
}

pub fn safe_name(name: &str) -> Res<&str> {
    if name.contains(['/', '\\']) { return Err(format!("unsafe name: {name}")); }
    safe_join(Path::new(""), name).map(|_| name)
}

pub fn read_json<T: DeserializeOwned>(p: &Path) -> Res<T> {
    serde_json::from_slice(&std::fs::read(p).map_err(err)?).map_err(|e| format!("{}: {e}", p.display()))
}

/// Write beside the target and rename, so a crash never leaves half a file.
pub fn write_json<T: Serialize>(p: &Path, v: &T) -> Res<()> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(err)?; }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v).map_err(err)?).map_err(err)?;
    std::fs::rename(&tmp, p).map_err(err)
}

/// A missing file means defaults; an unreadable one is kept as `.bad` instead of being overwritten.
fn load_or_default<T: DeserializeOwned + Default>(p: &Path) -> T {
    if !p.exists() { return T::default(); }
    read_json(p).unwrap_or_else(|_| {
        let _ = std::fs::rename(p, p.with_extension("json.bad"));
        T::default()
    })
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub lang: String,
    /// 0 = choose from the installed RAM.
    pub memory_mb: u32,
    pub reduce_effects: bool,
    pub minimize_on_launch: bool,
    pub active_account: Option<String>,
}
impl Default for Settings {
    fn default() -> Self { Self { lang: "en".into(), memory_mb: 0, reduce_effects: false, minimize_on_launch: true, active_account: None } }
}
impl Settings {
    pub fn load() -> Self { load_or_default(&data_dir().join("settings.json")) }
    pub fn save(&self) -> Res<()> { write_json(&data_dir().join("settings.json"), self) }
}

pub fn new_id(name: &str) -> Res<String> {
    let slug: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).take(24).collect();
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_nanos();
    Ok(format!("{}-{nanos:x}", slug.trim_matches('-')).trim_start_matches('-').into())
}

pub const LOADERS: [&str; 4] = ["fabric", "forge", "neoforge", "quilt"];

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub mc: String,
    /// "vanilla" or one of `LOADERS`.
    pub loader: String,
    pub loader_version: String,
    pub preset: String,
    pub group: String,
    pub favorite: bool,
    pub memory_mb: u32,
    pub created: u64,
    pub last_played: u64,
    pub playtime: u64,
    pub notes: String,
    /// "builtin:<name>", "file:<name in the icon library>" or empty.
    pub icon: String,
}
impl Instance {
    pub fn create(name: &str, mc: &str, loader: &str, loader_version: &str, preset: &str) -> Res<Self> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 60 { return Err("bad_name".into()); }
        safe_name(mc)?;
        let modded = LOADERS.contains(&loader);
        if !modded && loader != "vanilla" { return Err("pack_loader".into()); }
        let i = Self {
            id: new_id(name)?, name: name.into(), mc: mc.into(), loader: loader.into(), created: now(),
            loader_version: if modded { safe_name(loader_version)?.into() } else { String::new() },
            preset: if modded { preset.into() } else { String::new() }, ..Default::default()
        };
        std::fs::create_dir_all(i.game()).map_err(err)?;
        i.save()?;
        Ok(i)
    }
    pub fn root(id: &str) -> Res<PathBuf> { Ok(data_dir().join("instances").join(safe_name(id)?)) }
    pub fn dir(&self) -> PathBuf { data_dir().join("instances").join(&self.id) }
    pub fn game(&self) -> PathBuf { self.dir().join("minecraft") }
    pub fn load(id: &str) -> Res<Self> { read_json(&Self::root(id)?.join("instance.json")) }
    pub fn save(&self) -> Res<()> { write_json(&self.dir().join("instance.json"), self) }
    pub fn all() -> Vec<Self> {
        let mut v: Vec<Self> = std::fs::read_dir(data_dir().join("instances")).into_iter().flatten().flatten()
            .filter_map(|e| Self::load(&e.file_name().to_string_lossy()).ok()).collect();
        v.sort_by_key(|i| i.name.to_lowercase());
        v
    }
}

/// Tokens are stored encrypted for the current Windows user.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Account { pub id: String, pub name: String, pub refresh: String, pub token: String, pub expires: u64 }

pub fn accounts() -> Vec<Account> { load_or_default(&data_dir().join("accounts.json")) }
pub fn save_accounts(a: &Vec<Account>) -> Res<()> { write_json(&data_dir().join("accounts.json"), a) }

#[cfg(windows)]
fn dpapi(data: &[u8], protect: bool) -> Res<Vec<u8>> {
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    // SAFETY: `input` outlives the call; Windows allocates `out`, which is copied and then freed once.
    unsafe {
        let ok = if protect {
            CryptProtectData(&input, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        } else {
            CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        if ok == 0 { return Err("Windows could not protect the account data".into()); }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Ok(v)
    }
}
#[cfg(not(windows))]
fn dpapi(_: &[u8], _: bool) -> Res<Vec<u8>> { Err("accounts are only supported on Windows for now".into()) }

pub fn seal(s: &str) -> Res<String> { Ok(B64.encode(dpapi(s.as_bytes(), true)?)) }
pub fn unseal(s: &str) -> Res<String> { String::from_utf8(dpapi(&B64.decode(s).map_err(err)?, false)?).map_err(err) }

pub fn total_ram_mb() -> u32 {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::*;
        // SAFETY: the struct is plain data and dwLength is set as the API requires.
        unsafe {
            let mut m: MEMORYSTATUSEX = std::mem::zeroed();
            m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut m) != 0 { return (m.ullTotalPhys / 1_048_576) as u32; }
        }
    }
    8192
}

/// Enough for the game while leaving room for Windows on weak machines.
pub fn auto_memory(total_mb: u32) -> u32 {
    match total_mb { 0..=4500 => 1536, 4501..=6500 => 2048, 6501..=9000 => 3072, 9001..=17000 => 4096, _ => 6144 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_cannot_escape() {
        let b = Path::new("base");
        for bad in ["", "../x", "a/../../x", "/etc", "C:/x", "a:stream", "\\x"] { assert!(safe_join(b, bad).is_err(), "{bad}"); }
        assert!(safe_join(b, "com/mojang/a.jar").is_ok());
        assert!(safe_name("a/b").is_err() && safe_name("..").is_err() && safe_name("my mod.jar").is_ok());
    }
    #[test]
    fn memory_fits_machine() {
        for t in [2048, 4096, 8192, 16384, 65536] { assert!(auto_memory(t) < t); }
    }
    #[cfg(windows)]
    #[test]
    fn tokens_round_trip_and_are_not_plain() {
        let s = seal("secret-token").unwrap();
        assert!(!s.contains("secret") && unseal(&s).unwrap() == "secret-token");
    }
}
