//! Air tutorials TA-02 to TA-10 (P, 28/12/2026): not built into the executables but shipped in a
//! `tutorials` folder (`data/tutorials` of the repository; beside the executable on Windows,
//! `Contents/Resources` of a macOS bundle) and copied at start-up into the player's scenarios
//! folder, with their English texts (`i18n/`) and their illustrated guides (`.html`).
//!
//! A file is copied when it is absent. When it exists and differs from the shipped one, it is
//! replaced only if the player has not changed it since STORM last installed it: a manifest
//! `.storm-tutorials.toml` in the scenarios folder keeps, for each file, the FNV-1a 64 hash of
//! the content last installed. A file the player modified is kept. Nothing is ever deleted.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Name of the manifest in the destination folder.
pub const MANIFEST: &str = ".storm-tutorials.toml";

/// Name of the shipped folder among the resource folders.
pub const FOLDER: &str = "tutorials";

/// What an installation did, as paths relative to the destination (`i18n/…` for the texts).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// Absent, copied.
    pub installed: Vec<String>,
    /// Unchanged by the player since the last installation, replaced by the new version.
    pub updated: Vec<String>,
    /// Changed by the player (or not installed by STORM): left as it is.
    pub kept: Vec<String>,
}

impl Report {
    pub fn summary(&self) -> String {
        format!("{} installed, {} updated, {} kept (modified by the player)", self.installed.len(), self.updated.len(), self.kept.len())
    }
}

/// FNV-1a 64 bits of a content.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The shipped tutorials folder: the first `tutorials` among the resource folders.
pub fn shipped_dir() -> Option<PathBuf> {
    crate::paths::resource_dirs().into_iter().map(|d| d.join(FOLDER)).find(|d| d.is_dir())
}

/// The shipped files of a folder: `.toml` and `.html` files at the top, `.toml` files of `i18n/`,
/// as relative names, in name order.
fn shipped_files(src: &Path) -> Vec<String> {
    fn list(dir: &Path, exts: &[&str]) -> Vec<String> {
        let Ok(it) = std::fs::read_dir(dir) else { return Vec::new() };
        let mut v: Vec<String> = it.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()).is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x))))
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_owned))
            .filter(|n| !n.starts_with('.'))
            .collect();
        v.sort();
        v
    }
    let mut out = list(src, &["toml", "html"]);
    out.extend(list(&src.join("i18n"), &["toml"]).into_iter().map(|n| format!("i18n/{n}")));
    out
}

fn read_manifest(path: &Path) -> BTreeMap<String, u64> {
    let t = crate::paths::read_table(path);
    let Some(files) = t.get("files").and_then(|v| v.as_table()) else { return BTreeMap::new() };
    files.iter().filter_map(|(k, v)| v.as_str().and_then(|s| u64::from_str_radix(s, 16).ok()).map(|h| (k.clone(), h))).collect()
}

fn write_manifest(path: &Path, m: &BTreeMap<String, u64>) -> Result<(), String> {
    let mut s = String::from("# Tutorials installed by STORM: file -> FNV-1a 64 of the content last installed.\n# A file whose content no longer matches was modified by the player and is not replaced.\n\n[files]\n");
    for (k, h) in m {
        s.push_str(&format!("{k:?} = \"{h:016x}\"\n"));
    }
    std::fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

/// Copies the shipped tutorials of `src` into `dest` (the player's scenarios folder) and
/// `dest/i18n`, by the rules of the module. Errors on one file are reported and the others go on;
/// only an unreadable source or an unwritable destination folder is an error.
pub fn install(src: &Path, dest: &Path) -> Result<Report, String> {
    let files = shipped_files(src);
    let mut report = Report::default();
    if files.is_empty() { return Ok(report); }
    std::fs::create_dir_all(dest.join("i18n")).map_err(|e| format!("{}: {e}", dest.display()))?;
    let manifest_path = dest.join(MANIFEST);
    let mut manifest = read_manifest(&manifest_path);
    let mut errors = Vec::new();
    for name in files {
        let from = src.join(&name);
        let to = dest.join(&name);
        let new = match std::fs::read(&from) { Ok(b) => b, Err(e) => { errors.push(format!("{}: {e}", from.display())); continue } };
        let new_hash = fnv1a(&new);
        match std::fs::read(&to) {
            Err(_) if !to.exists() => {
                match std::fs::write(&to, &new) {
                    Ok(()) => { manifest.insert(name.clone(), new_hash); report.installed.push(name); }
                    Err(e) => errors.push(format!("{}: {e}", to.display())),
                }
            }
            Err(e) => errors.push(format!("{}: {e}", to.display())),
            Ok(cur) => {
                let cur_hash = fnv1a(&cur);
                if cur == new {
                    // Same content (already installed, or the player's copy matches): record it.
                    manifest.insert(name, new_hash);
                } else if manifest.get(&name) == Some(&cur_hash) {
                    match std::fs::write(&to, &new) {
                        Ok(()) => { manifest.insert(name.clone(), new_hash); report.updated.push(name); }
                        Err(e) => errors.push(format!("{}: {e}", to.display())),
                    }
                } else {
                    report.kept.push(name);
                }
            }
        }
    }
    write_manifest(&manifest_path, &manifest)?;
    if errors.is_empty() { Ok(report) } else { Err(format!("{}; {}", report.summary(), errors.join("; "))) }
}

/// Start-up of STORM: installs the shipped tutorials into the player's scenarios folder.
/// `Ok(None)` when no shipped folder is found.
pub fn install_shipped() -> Result<Option<(PathBuf, Report)>, String> {
    let Some(src) = shipped_dir() else { return Ok(None) };
    let dest = crate::paths::scenarios_dir();
    install(&src, &dest).map(|r| Some((dest, r)))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);
    impl Tmp {
        fn new(tag: &str) -> Tmp {
            let p = std::env::temp_dir().join(format!("storm-tutorials-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    fn ship(src: &Path, version: &str) {
        std::fs::create_dir_all(src.join("i18n")).unwrap();
        std::fs::write(src.join("tuto-a.toml"), format!("a {version}")).unwrap();
        std::fs::write(src.join("tuto-a.html"), format!("<p>a {version}</p>")).unwrap();
        std::fs::write(src.join("i18n/tuto-a.toml"), format!("en a {version}")).unwrap();
        std::fs::write(src.join("notes.txt"), "not shipped").unwrap();
    }

    #[test]
    fn tutorials_install_update_keep() {
        let t = Tmp::new("cases");
        let (src, dest) = (t.0.join("src"), t.0.join("dest"));
        ship(&src, "v1");
        // Absent: installed.
        let r = install(&src, &dest).unwrap();
        assert_eq!(r.installed, vec!["tuto-a.html", "tuto-a.toml", "i18n/tuto-a.toml"]);
        assert!(r.updated.is_empty() && r.kept.is_empty());
        assert_eq!(std::fs::read_to_string(dest.join("i18n/tuto-a.toml")).unwrap(), "en a v1");
        assert!(!dest.join("notes.txt").exists());
        // Again, nothing to do.
        assert_eq!(install(&src, &dest).unwrap(), Report::default());
        // The player modifies one file; a new version is shipped.
        std::fs::write(dest.join("tuto-a.toml"), "a mine").unwrap();
        std::fs::write(dest.join("mine.toml"), "player's own").unwrap();
        ship(&src, "v2");
        let r = install(&src, &dest).unwrap();
        assert_eq!(r.updated, vec!["tuto-a.html", "i18n/tuto-a.toml"]);
        assert_eq!(r.kept, vec!["tuto-a.toml"]);
        assert!(r.installed.is_empty());
        assert_eq!(std::fs::read_to_string(dest.join("tuto-a.toml")).unwrap(), "a mine");
        assert_eq!(std::fs::read_to_string(dest.join("tuto-a.html")).unwrap(), "<p>a v2</p>");
        assert_eq!(std::fs::read_to_string(dest.join("mine.toml")).unwrap(), "player's own");
        // Still kept at the next start; deleted by the player: installed again.
        assert_eq!(install(&src, &dest).unwrap().kept, vec!["tuto-a.toml"]);
        std::fs::remove_file(dest.join("tuto-a.toml")).unwrap();
        assert_eq!(install(&src, &dest).unwrap().installed, vec!["tuto-a.toml"]);
        assert_eq!(std::fs::read_to_string(dest.join("tuto-a.toml")).unwrap(), "a v2");
    }

    #[test]
    fn tutorials_file_not_installed_by_storm_is_kept() {
        let t = Tmp::new("foreign");
        let (src, dest) = (t.0.join("src"), t.0.join("dest"));
        ship(&src, "v1");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("tuto-a.toml"), "same name, player's file").unwrap();
        let r = install(&src, &dest).unwrap();
        assert_eq!(r.kept, vec!["tuto-a.toml"]);
        assert_eq!(std::fs::read_to_string(dest.join("tuto-a.toml")).unwrap(), "same name, player's file");
    }

    #[test]
    fn tutorials_manifest_is_sorted_and_stable() {
        let t = Tmp::new("manifest");
        let (src, dest) = (t.0.join("src"), t.0.join("dest"));
        ship(&src, "v1");
        install(&src, &dest).unwrap();
        let m = std::fs::read_to_string(dest.join(MANIFEST)).unwrap();
        let keys: Vec<&str> = m.lines().filter(|l| l.contains(" = ")).map(|l| l.split(" = ").next().unwrap()).collect();
        assert_eq!(keys, vec!["\"i18n/tuto-a.toml\"", "\"tuto-a.html\"", "\"tuto-a.toml\""]);
        assert_eq!(read_manifest(&dest.join(MANIFEST)).get("tuto-a.toml"), Some(&fnv1a(b"a v1")));
    }

    #[test]
    fn tutorials_shipped_set_parses() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/tutorials");
        let files = shipped_files(&root);
        let tomls: Vec<&String> = files.iter().filter(|n| !n.starts_with("i18n/") && n.ends_with(".toml")).collect();
        assert_eq!(tomls.len(), 17, "{files:?}");
        for n in tomls {
            let text = std::fs::read_to_string(root.join(n)).unwrap();
            storm_scenario::file::summary(&text).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(files.contains(&format!("i18n/{n}")), "{n}: no English texts");
        }
    }
}
