//! Folders that depend on the computer (lot D2, before any public release): the geographic data
//! and the session logs. No folder of a particular computer is written in the code; each folder
//! is, in this order:
//!
//! 1. its environment variable (`STORM_GEO`, `STORM_LOGS`), as before;
//! 2. the folder chosen in the options (« Geographic data folder », « Logs folder »), kept in
//!    `Documents\STORM\options.toml` next to the saves and read once at start-up: a change
//!    applies at the next start;
//! 3. a portable default: for the geographic data, `geo` next to the executable (where the
//!    packs are installed), then the developer's folder (below), then `Documents\STORM\geo`; for
//!    the logs, the developer's folder, then `Documents\STORM\journaux`.
//!
//! Developer's folders: an untracked file `.storm\paths.toml` in the user's profile (keys
//! `geo_dir`, `log_dir`, `pack_dir`), written by `build.ps1` when the developer's folders exist,
//! so that the developer's computer works exactly as before without any path in the code.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The user's profile folder (`USERPROFILE` on Windows, `HOME` elsewhere).
pub fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default()
}

/// Folder of the running executable.
pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf))
}

/// The executable runs inside a macOS application bundle (`STORM.app/Contents/MacOS`): its
/// resources are in `Contents/Resources`, and nothing may be written inside the bundle (it
/// would break the code signature).
pub fn in_app_bundle() -> bool {
    cfg!(target_os = "macos")
        && exe_dir().is_some_and(|d| {
            d.file_name().is_some_and(|n| n == "MacOS")
                && d.parent().and_then(Path::file_name).is_some_and(|n| n == "Contents")
        })
}

/// Folders where the shipped files are read (pictures, licence texts, a base beside the
/// application): `Contents/Resources` of a macOS bundle, then the executable's folder.
pub fn resource_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = exe_dir() {
        if in_app_bundle() && let Some(c) = d.parent() { v.push(c.join("Resources")); }
        v.push(d);
    }
    v
}

/// Writable folder of the installed application, where geographic packs are installed: the
/// executable's folder (Windows installer per user, developer build), or on macOS, for an
/// application bundle, `~/Library/Application Support/eu.stormengine.storm`.
pub fn install_dir() -> PathBuf {
    if in_app_bundle() {
        return home().join("Library").join("Application Support").join("eu.stormengine.storm");
    }
    exe_dir().unwrap_or_default()
}

/// `Documents\STORM`: saves, scenarios, group templates, options.
pub fn documents() -> PathBuf {
    home().join("Documents").join("STORM")
}

/// The options file of the folders.
pub fn options_file() -> PathBuf {
    documents().join("options.toml")
}

/// The developer's untracked file.
fn dev_file() -> PathBuf {
    home().join(".storm").join("paths.toml")
}

fn read_table(path: &Path) -> toml::Table {
    std::fs::read_to_string(path).ok().and_then(|s| toml::from_str::<toml::Table>(&s).ok()).unwrap_or_default()
}

fn key(t: &toml::Table, k: &str) -> Option<PathBuf> {
    t.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from)
}

/// The options file as read at start-up (the folders in use do not change during a session).
fn options_at_start() -> &'static toml::Table {
    static T: OnceLock<toml::Table> = OnceLock::new();
    T.get_or_init(|| read_table(&options_file()))
}

fn dev() -> &'static toml::Table {
    static T: OnceLock<toml::Table> = OnceLock::new();
    T.get_or_init(|| read_table(&dev_file()))
}

/// Which folder: geographic data or logs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind { Geo, Logs }

impl Kind {
    fn parse(s: &str) -> Result<Kind, String> {
        match s { "geo" => Ok(Kind::Geo), "logs" => Ok(Kind::Logs), _ => Err(format!("unknown folder kind: {s}")) }
    }
    fn env(self) -> &'static str { match self { Kind::Geo => "STORM_GEO", Kind::Logs => "STORM_LOGS" } }
    fn key(self) -> &'static str { match self { Kind::Geo => "geo_dir", Kind::Logs => "log_dir" } }
}

/// `geo` in the installation folder (next to the executable; Application Support for a macOS
/// bundle), when it exists (installed packs, or a test link).
fn geo_next_to_exe() -> Option<PathBuf> {
    Some(install_dir().join("geo")).filter(|d| d.is_dir())
}

/// Portable default, without the environment variable nor the options' choice.
fn default_of(kind: Kind) -> PathBuf {
    match kind {
        Kind::Geo => geo_next_to_exe()
            .or_else(|| key(dev(), "geo_dir"))
            .unwrap_or_else(|| documents().join("geo")),
        Kind::Logs => key(dev(), "log_dir").unwrap_or_else(|| documents().join("journaux")),
    }
}

fn resolve(kind: Kind, options: &toml::Table) -> PathBuf {
    if let Some(p) = std::env::var_os(kind.env()).filter(|p| !p.is_empty()) { return PathBuf::from(p); }
    key(options, kind.key()).unwrap_or_else(|| default_of(kind))
}

/// Geographic data folder in use.
pub fn geo() -> PathBuf { resolve(Kind::Geo, options_at_start()) }

/// Log folder in use.
pub fn logs() -> PathBuf { resolve(Kind::Logs, options_at_start()) }

/// Extra folder where the geographic packs window looks for archives (developer's file).
pub fn pack_dir() -> Option<PathBuf> { key(dev(), "pack_dir") }

/// A geographic folder is « found » when it holds at least one theatre.
fn geo_found(p: &Path) -> bool { !crate::geo::theatres(p).is_empty() }

#[derive(serde::Serialize)]
pub struct Folder {
    /// Folder in use in this session.
    current: String,
    /// Folder chosen in the options (empty: none), as saved now.
    chosen: String,
    /// Folder the next start will use.
    next: String,
    /// Environment variable that overrides the options, when set.
    env: Option<String>,
    /// Folder used when nothing is chosen.
    default: String,
    /// Geographic data: the folder the next start will use holds at least one theatre.
    /// Logs: the folder exists or can be created.
    found: bool,
}

#[derive(serde::Serialize)]
pub struct PathsInfo { geo: Folder, logs: Folder, file: String }

fn folder(kind: Kind, saved: &toml::Table) -> Folder {
    let current = match kind { Kind::Geo => geo(), Kind::Logs => crate::diag::folder() };
    let next = resolve(kind, saved);
    let found = match kind { Kind::Geo => geo_found(&next), Kind::Logs => next.is_dir() || next.parent().is_some_and(Path::is_dir) };
    Folder {
        current: current.display().to_string(),
        chosen: key(saved, kind.key()).map(|p| p.display().to_string()).unwrap_or_default(),
        next: next.display().to_string(),
        env: std::env::var_os(kind.env()).filter(|p| !p.is_empty()).map(|_| kind.env().to_string()),
        default: default_of(kind).display().to_string(),
        found,
    }
}

/// The two folders for the options window.
#[tauri::command]
pub fn paths_info() -> PathsInfo {
    let saved = read_table(&options_file());
    PathsInfo { geo: folder(Kind::Geo, &saved), logs: folder(Kind::Logs, &saved), file: options_file().display().to_string() }
}

/// Saves the folder chosen in the options (an empty `path` goes back to the default); it
/// applies at the next start. Other keys of the options file are kept.
#[tauri::command]
pub fn paths_set(kind: String, path: String) -> Result<PathsInfo, String> {
    let kind = Kind::parse(&kind)?;
    let file = options_file();
    let mut t = read_table(&file);
    let path = path.trim();
    if path.is_empty() { t.remove(kind.key()); } else { t.insert(kind.key().into(), toml::Value::String(path.into())); }
    if let Some(dir) = file.parent() { std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?; }
    let text = toml::to_string(&t).map_err(|e| e.to_string())?;
    std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    crate::diag::log("options", &format!("{} = {:?} (next start)", kind.key(), path));
    Ok(paths_info())
}

/// Native folder picker, opened over the calling window; `None` when cancelled. The dialog is
/// built on the main thread (required on macOS) and awaited on another one.
#[tauri::command(async)]
pub fn paths_pick(app: tauri::AppHandle, window: tauri::WebviewWindow, start: Option<String>) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let title = crate::ui::t("opt.paths_pick", &[]);
    let start = start.map(PathBuf::from).filter(|p| p.is_dir());
    let posted = app.run_on_main_thread(move || {
        let mut d = rfd::AsyncFileDialog::new().set_title(title).set_parent(&window);
        if let Some(s) = start { d = d.set_directory(s); }
        let pick = d.pick_folder();
        std::thread::spawn(move || {
            let _ = tx.send(tauri::async_runtime::block_on(pick).map(|h| h.path().display().to_string()));
        });
    });
    if posted.is_err() { return None; }
    rx.recv().ok().flatten()
}
