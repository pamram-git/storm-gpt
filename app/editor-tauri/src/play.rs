//! « Play in STORM » (lot P18.6): STORM is started on the scenario being edited (already saved by
//! the page), the editor waits for it to close and comes back to the front. STORM's executable is
//! `STORM_APP_EXE`, else the one beside the editor's (same installation), or on macOS the
//! STORM.app next to STORM Editor.app or in the Applications folders (lot P18.8).

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Emitter, Manager};

/// The STORM being played, if any (one at a time).
#[derive(Default)]
pub struct Playing(Mutex<Option<String>>);

fn storm_exe() -> PathBuf {
    if let Some(p) = std::env::var_os("STORM_APP_EXE").filter(|p| !p.is_empty()) { return PathBuf::from(p); }
    let me = std::env::current_exe().unwrap_or_default();
    storm_app_common::launch::storm_exe_for(&me, &storm_app_common::paths::home())
}

#[derive(serde::Serialize, Clone)]
struct Ended { scenario: String, code: Option<i32>, error: Option<String> }

/// Starts STORM on the scenario file `path`; returns at once. When STORM closes, the window is
/// brought back and the page told (`play_ended`).
#[tauri::command(async)]
pub fn editor_play(app: tauri::AppHandle, playing: tauri::State<'_, Playing>, path: String) -> Result<String, String> {
    // STORM starts in its own folder: the scenario is given by its absolute path.
    let scenario = std::path::absolute(&path).unwrap_or_else(|_| PathBuf::from(&path));
    if !scenario.is_file() { return Err(format!("{path}: save the scenario first")); }
    let exe = storm_exe();
    if !exe.is_file() { return Err(format!("STORM not found: {}", exe.display())); }
    {
        let mut g = playing.0.lock().map_err(|_| "lock")?;
        if let Some(p) = g.as_ref() { return Err(format!("STORM is already running on {p}")); }
        *g = Some(path.clone());
    }
    let child = std::process::Command::new(&exe).arg("--scenario").arg(&scenario)
        .current_dir(exe.parent().unwrap_or(std::path::Path::new(".")))
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => { if let Ok(mut g) = playing.0.lock() { *g = None; } return Err(format!("{}: {e}", exe.display())); }
    };
    let h = app.clone();
    std::thread::Builder::new().name("storm-play".into()).spawn(move || {
        let r = child.wait();
        if let Ok(mut g) = h.state::<Playing>().0.lock() { *g = None; }
        if let Some(w) = h.get_webview_window("main") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
        }
        let (code, error) = match r { Ok(s) => (s.code(), None), Err(e) => (None, Some(e.to_string())) };
        let _ = h.emit("play_ended", Ended { scenario: path, code, error });
    }).map_err(|e| e.to_string())?;
    Ok(exe.display().to_string())
}

/// The scenario STORM is playing, if it runs.
#[tauri::command]
pub fn editor_play_state(playing: tauri::State<'_, Playing>) -> Option<String> {
    playing.0.lock().ok().and_then(|g| g.clone())
}
