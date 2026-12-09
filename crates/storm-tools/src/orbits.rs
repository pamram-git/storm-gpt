//! `storm-tools dbs-orbits` (lot diffusion 2): the orbit file of the developer, written from the
//! downloads kept in storm-dbs (`orbits/AAAA-MM-JJ/<key>.tle`, one file per system), in the
//! format of `storm_data::orbits` (sets grouped under `# system` headers). It gives the loader
//! exactly the elements the base compiled before format 26, for the fingerprints of build.ps1
//! and the tests.

use std::path::Path;
use storm_data::orbits::{OrbitFile, OrbitSet};
use storm_data::Tle;

/// Writes the orbit file of download `date` (`latest`: the newest folder); returns the date, the
/// number of sets and of systems with sets.
pub fn write(dbs: &Path, date: &str, out: &Path) -> Result<(String, usize, usize), String> {
    let dir = dbs.join("orbits");
    let date = if date == "latest" {
        let mut d: Vec<String> = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        d.sort();
        d.pop().ok_or_else(|| format!("{}: no download", dir.display()))?
    } else { date.to_string() };
    let folder = dir.join(&date);
    if !folder.is_dir() { return Err(format!("{}: no such download", folder.display())); }
    // Systems of the base, in key order (the order of the compiled base).
    let space = dbs.join("platforms").join("space");
    let mut keys: Vec<String> = std::fs::read_dir(&space).map_err(|e| format!("{}: {e}", space.display()))?.filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".toml").map(str::to_string)).collect();
    keys.sort();
    let mut f = OrbitFile { date: date.clone(), source: "CelesTrak GP".into(), sets: Vec::new() };
    let mut systems = 0;
    for key in &keys {
        let path = folder.join(format!("{key}.tle"));
        let Ok(txt) = std::fs::read_to_string(&path) else { continue };
        let ls: Vec<&str> = txt.lines().map(str::trim_end).filter(|l| !l.is_empty()).collect();
        if !ls.len().is_multiple_of(3) { return Err(format!("{}: {} lines, not a multiple of 3", path.display(), ls.len())); }
        for c in ls.chunks(3) {
            if !c[1].starts_with("1 ") || !c[2].starts_with("2 ") { return Err(format!("{}: unreadable set ({})", path.display(), c[0])); }
            storm_core::sgp4::Satrec::from_tle(c[1], c[2]).map_err(|e| format!("{}: {} : {}", path.display(), c[0], e.0))?;
            f.sets.push(OrbitSet { system: Some(format!("dbs:satellite:{key}")), tle: Tle { name: c[0].trim().to_string(), line1: c[1].to_string(), line2: c[2].to_string() } });
        }
        if !ls.is_empty() { systems += 1; }
    }
    let text = f.to_text();
    // The file must read back as written.
    if OrbitFile::parse(&text)? != f { return Err("orbit file does not read back as written".into()); }
    if let Some(p) = out.parent().filter(|p| !p.as_os_str().is_empty()) { std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?; }
    std::fs::write(out, text).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok((date, f.sets.len(), systems))
}
