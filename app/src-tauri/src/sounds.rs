//! Alert sounds (lot P21 bis, decisions of P of 24-25/12/2026): recorded files, never built into
//! the executable, kept in the player's folder `Documents/STORM/sons/<domain>/<event>.mp3` so
//! that a player may replace any of them with a sound of his choice.
//!
//! - The shipped set is `sons` among the shipped files (beside the executable; `Contents/Resources`
//!   of a macOS bundle). At the first launch, and whenever a file is missing, it is copied into the
//!   player's folder; a file the player put in place is never overwritten, except by « Sons
//!   d'origine » (Options, Sons) which puts the whole shipped set back.
//! - The interface (`ui/src/sound.js`) asks for each sound by its identifier `<domain>/<event>`;
//!   the player's file comes first (any audio format the webview decodes), else the shipped one,
//!   else the interface plays its synthesized fallback.

use std::path::{Path, PathBuf};
use storm_app_common::paths;

/// Audio formats the webview decodes on Windows and macOS, in order of preference.
const AUDIO: [&str; 6] = ["mp3", "ogg", "wav", "flac", "m4a", "aac"];

/// Folder of the player's sounds.
pub fn player_dir() -> PathBuf { paths::documents().join("sons") }

/// Folder of the shipped sounds, if any.
fn shipped_dir() -> Option<PathBuf> {
    paths::resource_dirs().into_iter().map(|d| d.join("sons")).find(|d| d.is_dir())
}

/// An identifier `<domain>/<event>`: two parts of lower-case letters, digits and hyphens.
fn valid_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('/').collect();
    parts.len() == 2 && parts.iter().all(|p| !p.is_empty() && p.len() <= 48 && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
}

/// The audio file of an identifier in a folder, whatever its format.
fn audio_in(root: &Path, id: &str) -> Option<PathBuf> {
    AUDIO.iter().map(|e| root.join(format!("{id}.{e}"))).find(|p| p.is_file())
}

/// Every audio file under a folder, as `(identifier, path)`, in name order.
fn list(root: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let Ok(domains) = std::fs::read_dir(root) else { return out };
    let mut domains: Vec<PathBuf> = domains.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_dir()).collect();
    domains.sort();
    for d in domains {
        let Some(dn) = d.file_name().map(|n| n.to_string_lossy().into_owned()) else { continue };
        let Ok(files) = std::fs::read_dir(&d) else { continue };
        let mut files: Vec<PathBuf> = files.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_file()).collect();
        files.sort();
        for f in files {
            let ok = f.extension().and_then(|e| e.to_str()).is_some_and(|e| AUDIO.contains(&e.to_ascii_lowercase().as_str()));
            let Some(stem) = f.file_stem().map(|s| s.to_string_lossy().into_owned()) else { continue };
            let id = format!("{dn}/{stem}");
            if ok && valid_id(&id) { out.push((id, f)); }
        }
    }
    out
}

/// Copies the shipped sounds into the player's folder: the missing ones, or all of them when
/// `force`. Returns the number of files copied.
pub fn install(force: bool) -> Result<usize, String> {
    let Some(src) = shipped_dir() else { return Ok(0) };
    let dst = player_dir();
    let mut n = 0;
    for (id, from) in list(&src) {
        let ext = from.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_else(|| "mp3".into());
        let to = dst.join(format!("{id}.{ext}"));
        if !force && audio_in(&dst, &id).is_some() { continue; }
        if let Some(dir) = to.parent() { std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?; }
        if force && let Some(old) = audio_in(&dst, &id) && old != to { let _ = std::fs::remove_file(&old); }
        std::fs::copy(&from, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        n += 1;
    }
    if n > 0 { crate::diag::log("sound", &format!("{n} alert sounds copied into {}", dst.display())); }
    Ok(n)
}

/// What the Sons window shows: the player's folder, the sounds found there, those the player
/// replaced (different from the shipped file), and whether a shipped set exists.
#[derive(serde::Serialize)]
pub struct SoundsInfo { folder: String, files: Vec<String>, custom: Vec<String>, shipped: bool }

fn info() -> SoundsInfo {
    let dir = player_dir();
    let src = shipped_dir();
    let mine = list(&dir);
    let custom = mine.iter().filter(|(id, p)| {
        let Some(s) = src.as_ref().and_then(|s| audio_in(s, id)) else { return true };
        let (a, b) = (std::fs::metadata(p).map(|m| m.len()).ok(), std::fs::metadata(&s).map(|m| m.len()).ok());
        a != b || std::fs::read(p).ok() != std::fs::read(&s).ok()
    }).map(|(id, _)| id.clone()).collect();
    SoundsInfo { folder: dir.display().to_string(), files: mine.into_iter().map(|(id, _)| id).collect(), custom, shipped: src.is_some() }
}

/// Installs the missing sounds (first launch) and tells the interface what is there.
#[tauri::command(async)]
pub fn sounds_info() -> SoundsInfo {
    if let Err(e) = install(false) { crate::diag::log("sound", &format!("alert sounds not installed: {e}")); }
    info()
}

/// « Sons d'origine »: puts the whole shipped set back in the player's folder.
#[tauri::command(async)]
pub fn sounds_restore() -> Result<SoundsInfo, String> {
    install(true)?;
    Ok(info())
}

/// Opens the player's sound folder in the file manager.
#[tauri::command(async)]
pub fn sounds_open() -> Result<(), String> {
    let dir = player_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    storm_app_common::images::launch(&dir.to_string_lossy())
}

/// The bytes of a sound (raw, not JSON): the player's file, else the shipped one.
#[tauri::command(async)]
pub fn sound_file(id: String) -> Result<tauri::ipc::Response, String> {
    if !valid_id(&id) { return Err(format!("bad sound identifier: {id}")); }
    let p = audio_in(&player_dir(), &id).or_else(|| shipped_dir().and_then(|d| audio_in(&d, &id))).ok_or_else(|| format!("no sound file for {id}"))?;
    let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        assert!(valid_id("air/decollage-chasseur"));
        assert!(valid_id("ge-cyber/gnss-perdu"));
        assert!(!valid_id("air/../secret"));
        assert!(!valid_id("../air"));
        assert!(!valid_id("air/x/y"));
        assert!(!valid_id("Air/X"));
        assert!(!valid_id("air/"));
        assert!(!valid_id("air\\x"));
    }

    #[test]
    fn listing_and_lookup() {
        let root = std::env::temp_dir().join(format!("storm-sounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("air")).unwrap();
        std::fs::create_dir_all(root.join("mer")).unwrap();
        std::fs::write(root.join("air/b.mp3"), b"1").unwrap();
        std::fs::write(root.join("air/a.wav"), b"2").unwrap();
        std::fs::write(root.join("air/notes.txt"), b"3").unwrap();
        std::fs::write(root.join("mer/c.ogg"), b"4").unwrap();
        let ids: Vec<String> = list(&root).into_iter().map(|x| x.0).collect();
        assert_eq!(ids, ["air/a", "air/b", "mer/c"]);
        assert_eq!(audio_in(&root, "mer/c").unwrap(), root.join("mer/c.ogg"));
        assert!(audio_in(&root, "air/notes").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn shipped_set_is_complete() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sons");
        let ids = list(&root);
        assert_eq!(ids.len(), 68, "shipped alert sounds");
        assert!(ids.iter().all(|(id, _)| valid_id(id)));
    }
}
