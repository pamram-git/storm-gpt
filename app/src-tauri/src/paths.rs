//! Folders that depend on the computer (lot D2): the resolution itself is shared with STORM
//! Editor in `storm_app_common::paths` (lot P18.1); the options window's commands stay here.

use std::path::{Path, PathBuf};
pub use storm_app_common::paths::*;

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
