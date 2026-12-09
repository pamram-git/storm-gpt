//! Geographic data packs (lot P13.3, decisions of P of 30/11/2026): the player chooses on a world
//! map which packs (or the theatres they contain) to install, from archives placed next to the
//! installer or in a known folder. A pack is a zip archive (`tools/geo/storm-geo-pack.ps1 -Split
//! -Zip`) whose files all sit under `geo/`, with its manifest `geo/packs/<id>.json` (name, date,
//! size, list of files). Packs are unzipped into the `geo` folder next to the executable, which
//! the application then prefers to the developer's folder (see `paths`); a file shared by two packs is the same file.
//! Removing a pack deletes only the files that no other installed pack lists.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

/// Definition of the packs (zones, theatres), shared with the pack builder.
const PACKS_JSON: &str = include_str!("../../../tools/geo/packs.json");

/// Manifest of an installed pack (`geo/packs/<id>.json`, written by storm-geo-pack.ps1).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Manifest {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub max_zoom: u8,
    #[serde(default)]
    pub bytes: u64,
    #[serde(default)]
    pub files: Vec<String>,
}

/// An archive found on disk.
#[derive(Serialize, Clone)]
pub struct Archive {
    id: String,
    path: String,
    date: String,
    /// Size of the archive (bytes); the installed size is the manifest's.
    archive_bytes: u64,
    bytes: u64,
}

#[derive(Serialize)]
pub struct PacksView {
    /// Pack definitions (packs.json as is: ids, names, zones, theatres).
    definition: serde_json::Value,
    installed: BTreeMap<String, Manifest>,
    available: Vec<Archive>,
    /// Folder the packs are installed into (`geo` next to the executable).
    target: String,
    /// Folder the application reads now (may be another folder: STORM_GEO, options, developer's).
    root: String,
    /// The folder read now holds at least one theatre.
    root_found: bool,
    /// The folders searched for archives.
    searched: Vec<String>,
}

fn target_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("geo"))).unwrap_or_else(|| PathBuf::from("geo"))
}

/// Folders where archives are looked for: next to the executable (and its `packs` folder),
/// Downloads, Desktop, the developer's build output of storm-geo-pack.ps1, and the folders given by the
/// player (installer page or "Other folder…").
fn search_dirs(extra: &[String]) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        v.push(d.join("packs"));
        v.push(d);
    }
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from) {
        v.push(home.join("Downloads"));
        v.push(home.join("Desktop"));
    }
    // The developer's build output of storm-geo-pack.ps1 (untracked `.storm\paths.toml`).
    v.extend(crate::paths::pack_dir());
    v.extend(extra.iter().map(PathBuf::from));
    let mut seen = BTreeSet::new();
    v.into_iter().filter(|p| p.is_dir() && seen.insert(p.clone())).collect()
}

/// Folders remembered from the installer page and from "Other folder…".
fn extra_dirs() -> Vec<String> {
    let f = target_dir().with_file_name("packs-folders.txt");
    std::fs::read_to_string(f).map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()).unwrap_or_default()
}

fn read_manifest_in_zip(path: &Path) -> Result<Manifest, String> {
    let mut z = zip::ZipArchive::new(File::open(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let name = (0..z.len())
        .filter_map(|i| z.by_index_raw(i).ok().and_then(|f| f.name().ok().map(|n| n.to_string())))
        .find(|n| n.starts_with("geo/packs/") && n.ends_with(".json"))
        .ok_or("archive sans manifeste geo/packs/<id>.json")?;
    let mut s = String::new();
    z.by_name(&name).map_err(|e| e.to_string())?.read_to_string(&mut s).map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

fn installed() -> BTreeMap<String, Manifest> {
    let mut m = BTreeMap::new();
    if let Ok(it) = std::fs::read_dir(target_dir().join("packs")) {
        for e in it.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "json")
                && let Ok(s) = std::fs::read_to_string(&p)
                && let Ok(man) = serde_json::from_str::<Manifest>(&s)
            {
                m.insert(man.id.clone(), man);
            }
        }
    }
    m
}

#[tauri::command]
pub fn geo_packs(folder: Option<String>) -> PacksView {
    let mut extra = extra_dirs();
    if let Some(f) = folder.filter(|f| Path::new(f).is_dir() && !extra.contains(f)) {
        extra.push(f.clone());
        let _ = std::fs::create_dir_all(target_dir().parent().unwrap_or(Path::new(".")));
        let _ = std::fs::write(target_dir().with_file_name("packs-folders.txt"), extra.join("\n"));
    }
    let dirs = search_dirs(&extra);
    let mut available: Vec<Archive> = Vec::new();
    for d in &dirs {
        // The archives themselves, and one level down (packs\<id>\…zip).
        let mut files: Vec<PathBuf> = Vec::new();
        if let Ok(it) = std::fs::read_dir(d) {
            for e in it.flatten() {
                let p = e.path();
                if p.is_file() { files.push(p) }
            }
        }
        files.sort();
        for p in files {
            let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !(n.starts_with("storm-geo-") && n.ends_with(".zip")) { continue }
            if let Ok(man) = read_manifest_in_zip(&p) {
                let archive_bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                available.push(Archive { id: man.id, path: p.display().to_string(), date: man.date, archive_bytes, bytes: man.bytes });
            }
        }
    }
    // Most recent archive of each pack first.
    available.sort_by(|a, b| a.id.cmp(&b.id).then(b.date.cmp(&a.date)));
    PacksView {
        definition: serde_json::from_str(PACKS_JSON).unwrap_or(serde_json::Value::Null),
        installed: installed(),
        available,
        target: target_dir().display().to_string(),
        root: crate::geo::root().display().to_string(),
        root_found: !crate::geo::theatres(&crate::geo::root()).is_empty(),
        searched: dirs.iter().map(|d| d.display().to_string()).collect(),
    }
}

#[derive(Serialize, Clone)]
struct Progress {
    pack: String,
    done: u64,
    total: u64,
    file: String,
}

#[derive(Serialize, Clone)]
struct Done {
    ok: bool,
    message: String,
}

/// Unzips the given archives into the `geo` folder next to the executable, one after the other,
/// in a background thread; progress through the `geo_pack_progress` event, end through
/// `geo_pack_done`. Only entries under `geo/` are written, never outside the folder.
#[tauri::command]
pub fn geo_pack_install(app: AppHandle, paths: Vec<String>) -> Result<(), String> {
    std::thread::spawn(move || {
        let r = (|| -> Result<String, String> {
            let target = target_dir();
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            let mut names = Vec::new();
            for p in &paths {
                let man = read_manifest_in_zip(Path::new(p))?;
                let mut z = zip::ZipArchive::new(File::open(p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
                let total: u64 = (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|f| f.size())).sum();
                let mut done = 0u64;
                let mut last = 0u64;
                for i in 0..z.len() {
                    let mut f = z.by_index(i).map_err(|e| e.to_string())?;
                    let Some(rel) = f.enclosed_name() else { continue };
                    let Ok(rel) = rel.strip_prefix("geo") else { continue };
                    if rel.as_os_str().is_empty() { continue }
                    let out = target.join(rel);
                    if f.is_dir() { std::fs::create_dir_all(&out).map_err(|e| e.to_string())?; continue }
                    if let Some(parent) = out.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
                    // Written beside, then renamed: a pack stopped half-way leaves no broken file.
                    let tmp = out.with_extension("part");
                    {
                        let mut w = File::create(&tmp).map_err(|e| format!("{}: {e}", out.display()))?;
                        let mut buf = vec![0u8; 1 << 20];
                        loop {
                            let n = f.read(&mut buf).map_err(|e| e.to_string())?;
                            if n == 0 { break }
                            w.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                            done += n as u64;
                            if done - last > 32 << 20 {
                                last = done;
                                let _ = app.emit("geo_pack_progress", Progress { pack: man.id.clone(), done, total, file: rel.display().to_string() });
                            }
                        }
                    }
                    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
                }
                let _ = app.emit("geo_pack_progress", Progress { pack: man.id.clone(), done: total, total, file: String::new() });
                names.push(if man.name.is_empty() { man.id } else { man.name });
            }
            Ok(names.join(", "))
        })();
        let _ = app.emit("geo_pack_done", match r {
            Ok(n) => Done { ok: true, message: n },
            Err(e) => Done { ok: false, message: e },
        });
    });
    Ok(())
}

/// Removes an installed pack: the files it lists that no other installed pack lists, then its
/// manifest. A folder other than the `geo` folder next to the executable is never touched.
#[tauri::command]
pub fn geo_pack_remove(id: String) -> Result<u64, String> {
    let all = installed();
    let man = all.get(&id).ok_or_else(|| format!("pack not installed: {id}"))?;
    let keep: BTreeSet<&String> = all.iter().filter(|(k, _)| **k != id).flat_map(|(_, m)| m.files.iter()).collect();
    let target = target_dir();
    let mut removed = 0u64;
    for f in &man.files {
        if keep.contains(f) || f.contains("..") { continue }
        let p = target.join(f);
        if let Ok(md) = std::fs::metadata(&p) {
            removed += md.len();
            std::fs::remove_file(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    let _ = std::fs::remove_file(target.join("packs").join(format!("{id}.json")));
    remove_empty_dirs(&target);
    Ok(removed)
}

fn remove_empty_dirs(dir: &Path) {
    if let Ok(it) = std::fs::read_dir(dir) {
        for e in it.flatten() {
            let p = e.path();
            if p.is_dir() {
                remove_empty_dirs(&p);
                let _ = std::fs::remove_dir(&p); // only succeeds when empty
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn packs_definition_parses() {
        let v: serde_json::Value = serde_json::from_str(super::PACKS_JSON).unwrap();
        let ids: Vec<&str> = v["packs"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap()).collect();
        assert!(ids.contains(&"socle") && ids.contains(&"europe-nord") && ids.contains(&"ukraine-mer-noire"));
    }
}
