//! Background music (P, 20/12/2026): an audio file looped very low by the map window, never built
//! into the executable, so that a player can put the music of his choice in its place:
//!
//! 1. the player's folder `Documents/STORM/musique` (first audio file in name order);
//! 2. otherwise `musique` among the shipped files (beside the executable; `Contents/Resources` of
//!    a macOS bundle), where the installer puts `storm-ambiance.mp3`.
//!
//! The sound engine of the interface (`ui/src/sound.js`) decodes and loops it under its own
//! on/off switch and volume (Options, Sound).

use std::path::{Path, PathBuf};
use storm_app_common::paths;

/// Audio formats the webview decodes on Windows and macOS.
const AUDIO: [&str; 6] = ["mp3", "ogg", "wav", "flac", "m4a", "aac"];

/// Folder of the player's own music.
pub fn player_dir() -> PathBuf { paths::documents().join("musique") }

/// First audio file of a folder, in name order.
fn first_audio(dir: &Path) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()).is_some_and(|e| AUDIO.contains(&e.to_ascii_lowercase().as_str())))
        .collect();
    v.sort();
    v.into_iter().next()
}

/// The music to play: the player's, else the shipped one.
pub fn track() -> Option<PathBuf> {
    std::iter::once(player_dir())
        .chain(paths::resource_dirs().into_iter().map(|d| d.join("musique")))
        .find_map(|d| first_audio(&d))
}

/// What the Options window shows: the file played and the player's folder.
#[derive(serde::Serialize)]
pub struct AmbienceInfo { file: Option<String>, own: bool, folder: String }

#[tauri::command(async)]
pub fn ambience_info() -> AmbienceInfo {
    let dir = player_dir();
    let file = track();
    AmbienceInfo {
        own: file.as_ref().is_some_and(|f| f.starts_with(&dir)),
        file: file.and_then(|f| f.file_name().map(|n| n.to_string_lossy().into_owned())),
        folder: dir.display().to_string(),
    }
}

/// The bytes of the music (raw, not JSON), decoded by the interface.
#[tauri::command(async)]
pub fn ambience_track() -> Result<tauri::ipc::Response, String> {
    let Some(p) = track() else {
        crate::diag::log("sound", &format!("no background music: no audio file in {} nor in the shipped musique folder", player_dir().display()));
        return Err("no background music file".into());
    };
    let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    crate::diag::log("sound", &format!("background music {} ({} kB)", p.display(), bytes.len() / 1024));
    Ok(tauri::ipc::Response::new(bytes))
}
