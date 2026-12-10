//! Licence texts of the About box (lot diffusion 3): STORM's licence, the third-party notices
//! (`storm-tools third-party-notices`) and the credits, installed beside the executable by the
//! installer (bundle resources) and written there by build.ps1 for a developer build.

use std::path::PathBuf;

/// File name of each text the interface may ask for; nothing else can be read.
fn file(name: &str) -> Option<&'static str> {
    match name {
        "license" => Some("LICENSE.txt"),
        "third-party" => Some("THIRD-PARTY-NOTICES.txt"),
        "credits" => Some("CREDITS.md"),
        _ => None,
    }
}

/// Folders searched: next to the executable, then the repository root of a developer build
/// (`target/release/storm-app` two levels below it), for the licence and the credits.
fn folders() -> Vec<PathBuf> {
    // Contents/Resources of a macOS bundle comes first, then the executable's folder.
    let mut out = crate::paths::resource_dirs();
    let exe = crate::paths::exe_dir();
    if let Some(root) = exe.as_ref().and_then(|d| d.parent()).and_then(|d| d.parent()) { out.push(root.to_path_buf()); }
    out
}

/// Text of a licence file (`license`, `third-party` or `credits`), without a byte order mark.
#[tauri::command]
pub fn legal_text(name: String) -> Result<String, String> {
    let f = file(&name).ok_or_else(|| format!("unknown text {name}"))?;
    let mut names = vec![f];
    if name == "license" { names.push("LICENSE"); }
    for dir in folders() {
        for n in &names {
            if let Ok(b) = std::fs::read(dir.join(n)) {
                return Ok(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string());
            }
        }
    }
    Err(format!("{f} not found next to the application"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_three_texts_can_be_read() {
        assert_eq!(super::file("third-party"), Some("THIRD-PARTY-NOTICES.txt"));
        assert!(super::file("../secret").is_none());
        assert!(super::legal_text("C:/Windows/win.ini".into()).is_err());
    }
}
