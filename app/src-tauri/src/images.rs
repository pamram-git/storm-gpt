//! Platform pictures (lot P10.107): shared with STORM Editor in `storm_app_common::images`
//! (lot P18.1); the commands stay here.

pub use storm_app_common::images::*;

/// Picture of the platform `key` ("dbs:aircraft:ka-29"), when the folder has one. What was
/// found is written once to the log, so that a missing folder can be seen there.
#[tauri::command(async)]
pub fn platform_image(key: String) -> Option<PlatformImage> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static TOLD: AtomicBool = AtomicBool::new(false);
    let root = root();
    if !TOLD.swap(true, Ordering::Relaxed) {
        let index = index(&root);
        let text = if index.is_empty() { format!("no picture folder: {} has no index.json (storm-tools dbs-images)", root.display()) }
                   else { format!("picture folder {} ({} platforms)", root.display(), index.len()) };
        crate::diag::log("images", &text);
    }
    let found = find(&root, &key);
    if found.is_none() { crate::diag::log("images", &format!("no picture for {key}")); }
    found
}

/// Credits of every picture of the folder (About box, lot P10.10), by platform key. Pictures
/// whose file is missing are left out, as on the unit card.
#[tauri::command(async)]
pub fn image_credits() -> Vec<(String, PlatformImage)> { credits(&root()) }

/// Opens the source page of a picture in the default browser (Wikimedia Commons pages only).
#[tauri::command]
pub fn open_source(url: String) -> Result<(), String> { open_commons(&url) }
