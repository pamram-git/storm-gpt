//! Platform pictures (lot P10.107): the folder written by `storm-tools dbs-images` (WebP files
//! and `index.json` with each picture's credit) is shipped beside the application, out of the
//! compiled base. The `stormimg://` protocol serves its files to the unit card; without the
//! folder the card simply shows no picture.
//!
//! Folder: environment variable `STORM_IMAGES`, else `images` next to the executable, else
//! `images` in the geographic data folder.

use std::path::{Path, PathBuf};
use tauri::http::{header, Request, Response, StatusCode};

pub fn root() -> PathBuf {
    if let Some(p) = std::env::var_os("STORM_IMAGES") { return PathBuf::from(p); }
    // Next to the executable, or in Contents/Resources of a macOS bundle.
    if let Some(dir) = crate::paths::resource_dirs().into_iter().map(|d| d.join("images")).find(|d| d.is_dir()) {
        return dir;
    }
    crate::geo::root().join("images")
}

/// Picture of a platform and its credit, as `index.json` gives it, plus the address to load it.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct PlatformImage {
    file: String,
    title: String,
    author: String,
    license: String,
    #[serde(default)]
    license_url: String,
    page: String,
    #[serde(default)]
    illustration: bool,
    /// General information of the platform by language (lot ML2), when written.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    description: std::collections::BTreeMap<String, String>,
}

fn index(root: &Path) -> std::collections::BTreeMap<String, PlatformImage> {
    std::fs::read_to_string(root.join("index.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// Picture of the platform `key` ("dbs:aircraft:ka-29"), when the folder has one. What was
/// found is written once to the log, so that a missing folder can be seen there.
#[tauri::command(async)]
pub fn platform_image(key: String) -> Option<PlatformImage> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static TOLD: AtomicBool = AtomicBool::new(false);
    let root = root();
    let mut index = index(&root);
    if !TOLD.swap(true, Ordering::Relaxed) {
        let text = if index.is_empty() { format!("no picture folder: {} has no index.json (storm-tools dbs-images)", root.display()) }
                   else { format!("picture folder {} ({} platforms)", root.display(), index.len()) };
        crate::diag::log("images", &text);
    }
    let found = index.remove(&key).filter(|i| safe(&i.file) && root.join(&i.file).is_file());
    if found.is_none() { crate::diag::log("images", &format!("no picture for {key}")); }
    found
}

/// Credits of every picture of the folder (About box, lot P10.10), by platform key. Pictures
/// whose file is missing are left out, as on the unit card.
#[tauri::command(async)]
pub fn image_credits() -> Vec<(String, PlatformImage)> {
    let root = root();
    index(&root).into_iter().filter(|(_, i)| safe(&i.file) && root.join(&i.file).is_file()).collect()
}

/// Opens the source page of a picture in the default browser. Only Wikimedia Commons pages are
/// opened: the address comes from the picture index, but a page could ask for anything.
#[tauri::command]
pub fn open_source(url: String) -> Result<(), String> {
    const PREFIX: &str = "https://commons.wikimedia.org/wiki/";
    if !url.starts_with(PREFIX) || url.chars().any(|c| c.is_whitespace() || c == '"' || c == '\\' || c.is_control()) {
        return Err(format!("not a Wikimedia Commons page: {url}"));
    }
    launch(&url)
}

/// Opens an address in the default browser (the caller checks it).
pub(crate) fn launch(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    let r = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

/// A relative path inside the folder: no parent step, no empty or absolute part.
fn safe(rel: &str) -> bool {
    !rel.is_empty() && !rel.contains('\\') && !rel.contains(':') && rel.split('/').all(|c| !c.is_empty() && c != "..")
}

/// Serves `<root>/<path>` for WebP pictures inside the folder only.
pub fn serve(root: &Path, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let rel = crate::geo::percent_decode(req.uri().path().trim_start_matches('/'));
    let reply = |status: StatusCode, ty: &str, body: Vec<u8>| Response::builder().status(status)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*").header(header::CONTENT_TYPE, ty)
        .header(header::CACHE_CONTROL, "max-age=86400").body(body).unwrap();
    if !rel.ends_with(".webp") || !safe(&rel) { return reply(StatusCode::FORBIDDEN, "text/plain", b"forbidden".to_vec()); }
    match std::fs::read(rel.split('/').fold(root.to_path_buf(), |p, c| p.join(c))) {
        Ok(b) => reply(StatusCode::OK, "image/webp", b),
        Err(_) => reply(StatusCode::NOT_FOUND, "text/plain", b"not found".to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::safe;

    #[test]
    fn only_relative_paths_inside_the_folder() {
        assert!(safe("air/ka-29.webp"));
        assert!(!safe("../secret.webp"));
        assert!(!safe("/etc/x.webp"));
        assert!(!safe("air//x.webp"));
        assert!(!safe("C:/x.webp"));
        assert!(!safe("air\\x.webp"));
    }
}
