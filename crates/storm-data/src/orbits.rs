//! Orbit files (lot diffusion 2): the public two-line elements of the satellites, kept out of the
//! compiled base and of the executable. The user downloads them from CelesTrak; without them every
//! satellite flies the reference orbit of its system (perigee, apogee, inclination, planes).
//!
//! # Format
//!
//! A plain text file of two-line element sets, as CelesTrak serves them (`FORMAT=tle`): for each
//! satellite its name on one line, then line 1 and line 2 of the set. Blank lines are ignored, and
//! a set may come without its name line (the catalogue number then names it). Lines starting with
//! `#` are comments; three of them are read:
//!
//! ```text
//! # date 2026-11-28                 date of the download (shown to the player)
//! # source CelesTrak GP             where the elements come from
//! # system dbs:satellite:gps        the sets that follow belong to this system of the base
//! GPS BIIR-2  (PRN 13)
//! 1 24876U 97035A   26332.12345678  .00000000  00000+0  00000+0 0  9990
//! 2 24876  55.6000 ...
//! ```
//!
//! The downloader of the application and `storm-tools dbs-orbits` group the sets under
//! `# system` headers, so each set goes to its system exactly as downloaded. A set before any
//! header (a plain CelesTrak file) is matched to a system by its query (`TleQuery`): by catalogue
//! number first (`catnr`), then by name (a `names` entry contained in the satellite's name, case
//! ignored, as CelesTrak's `NAME=` search). A system known only by its GP group (`group`: GPS,
//! GLONASS, Galileo) cannot be recognised in a plain file: its sets need a `# system` header,
//! otherwise the system flies its reference orbits.

use crate::{SatelliteSystem, Tle};
use std::path::{Path, PathBuf};

/// One element set of an orbit file, with the system given by its `# system` header, if any.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct OrbitSet { pub system: Option<String>, pub tle: Tle }

/// An orbit file: download date and source (from the `# date` and `# source` headers, empty when
/// absent) and the element sets in file order.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct OrbitFile { pub date: String, pub source: String, pub sets: Vec<OrbitSet> }

/// NORAD catalogue number of a set (columns 3 to 7 of line 1); `None` for an Alpha-5 number.
pub fn catnr(line1: &str) -> Option<u32> { line1.get(2..7).and_then(|s| s.trim().parse().ok()) }

fn is_line(l: &str, n: char) -> bool { l.len() >= 69 && l.starts_with(n) && l.as_bytes().get(1) == Some(&b' ') }

impl OrbitFile {
    /// Reads the text of an orbit file (format above). Error on a line 1 without its line 2 or a
    /// name line not followed by a set; the sets themselves are checked by the loader (SGP4).
    pub fn parse(text: &str) -> Result<OrbitFile, String> {
        let mut f = OrbitFile::default();
        let mut system: Option<String> = None;
        let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches(['\r', ' ', '\t'])).collect();
        let mut i = 0;
        while i < lines.len() {
            let l = lines[i];
            let t = l.trim_start();
            if t.is_empty() { i += 1; continue; }
            if let Some(c) = t.strip_prefix('#') {
                let c = c.trim();
                let (word, rest) = c.split_once(char::is_whitespace).map_or((c, ""), |(w, r)| (w, r.trim()));
                match word {
                    "date" => f.date = rest.to_string(),
                    "source" => f.source = rest.to_string(),
                    "system" => system = if rest.is_empty() || rest == "-" { None } else { Some(rest.to_string()) },
                    _ => {}
                }
                i += 1;
                continue;
            }
            // A set: optional name line ("0 NAME" in the three-line format), line 1, line 2.
            let (name, at) = if is_line(t, '1') && lines.get(i + 1).is_some_and(|n| is_line(n.trim_start(), '2')) { (None, i) } else {
                let n = t.strip_prefix("0 ").unwrap_or(t).trim().to_string();
                (Some(n), i + 1)
            };
            let l1 = lines.get(at).map(|x| x.trim()).unwrap_or("");
            let l2 = lines.get(at + 1).map(|x| x.trim()).unwrap_or("");
            if !is_line(l1, '1') || !is_line(l2, '2') {
                return Err(format!("orbit file, line {}: {:?} is not followed by the two lines of a set", i + 1, t));
            }
            let name = name.unwrap_or_else(|| catnr(l1).map_or_else(|| l1[2..7].trim().to_string(), |n| n.to_string()));
            f.sets.push(OrbitSet { system: system.clone(), tle: Tle { name, line1: l1.to_string(), line2: l2.to_string() } });
            i = at + 2;
        }
        Ok(f)
    }

    /// Reads an orbit file from disk.
    pub fn read(path: &Path) -> Result<OrbitFile, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        OrbitFile::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The text of the file (format above): headers, then the sets grouped under their `# system`
    /// header in file order (a header each time the system changes).
    pub fn to_text(&self) -> String {
        let mut o = String::from("# STORM orbit file: two-line element sets (CelesTrak format)\n");
        if !self.date.is_empty() { o += &format!("# date {}\n", self.date); }
        if !self.source.is_empty() { o += &format!("# source {}\n", self.source); }
        let mut current: Option<&str> = None;
        for (k, s) in self.sets.iter().enumerate() {
            if k == 0 || s.system.as_deref() != current {
                o += &format!("# system {}\n", s.system.as_deref().unwrap_or("-"));
                current = s.system.as_deref();
            }
            o += &format!("{}\n{}\n{}\n", s.tle.name, s.tle.line1, s.tle.line2);
        }
        o
    }

    /// The element sets of each system of `systems` (same order), each set given to one system at
    /// most, in file order: sets under a `# system` header to that system (none if the base does
    /// not have it), the others by catalogue number, then by name, to the first system whose query
    /// matches (see the module documentation).
    pub fn assign<'a>(&'a self, systems: &[SatelliteSystem]) -> Vec<Vec<&'a Tle>> {
        let mut out: Vec<Vec<&Tle>> = vec![Vec::new(); systems.len()];
        for s in &self.sets {
            let to = match &s.system {
                Some(k) => systems.iter().position(|y| &y.key == k),
                None => {
                    let n = catnr(&s.tle.line1);
                    let name = s.tle.name.to_uppercase();
                    systems.iter().position(|y| n.is_some_and(|n| y.query.catnr.contains(&n)))
                        .or_else(|| systems.iter().position(|y| y.query.names.iter().any(|q| !q.is_empty() && name.contains(&q.to_uppercase()))))
                }
            };
            if let Some(i) = to { out[i].push(&s.tle); }
        }
        out
    }
}

/// The newest orbit file of a folder: the last `gp-AAAA-MM-JJ.tle` by name (the downloader names
/// its files so), `None` if there is none or the folder cannot be read.
pub fn latest_orbit_file(dir: &Path) -> Option<PathBuf> {
    let mut v: Vec<(String, PathBuf)> = std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok()).filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let d = n.strip_prefix("gp-")?.strip_suffix(".tle")?;
        let ok = d.len() >= 10 && d.as_bytes()[..10].iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() });
        (ok && e.path().is_file()).then(|| (n.clone(), e.path()))
    }).collect();
    v.sort();
    v.pop().map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TleQuery;

    const L1: &str = "1 31598U 07023A   26332.51960058  .00000453  00000+0  43763-4 0  9996";
    const L2: &str = "2 31598  97.8758 165.8071 0001309  73.8614 286.2752 14.97722768 54387";
    const M1: &str = "1 48268U 21039A   26332.51960058  .00000453  00000+0  43763-4 0  9996";
    const M2: &str = "2 48268  97.8758 165.8071 0001309  73.8614 286.2752 14.97722768 54387";

    fn sys(key: &str, group: Option<&str>, names: &[&str], catnr: &[u32]) -> SatelliteSystem {
        SatelliteSystem { key: key.into(), query: TleQuery { group: group.map(str::to_string), names: names.iter().map(|s| s.to_string()).collect(), catnr: catnr.to_vec() }, ..Default::default() }
    }

    #[test]
    fn headers_round_trip_and_group_sets() {
        let text = format!("# date 2026-11-28\n# source CelesTrak GP\n# system dbs:satellite:gps\nGPS A\n{L1}\n{L2}\n\n# system dbs:satellite:csg\nCSG-2\n{M1}\n{M2}\n");
        let f = OrbitFile::parse(&text).unwrap();
        assert_eq!((f.date.as_str(), f.source.as_str(), f.sets.len()), ("2026-11-28", "CelesTrak GP", 2));
        assert_eq!(OrbitFile::parse(&f.to_text()).unwrap(), f);
        let systems = [sys("dbs:satellite:csg", None, &["CSG-"], &[]), sys("dbs:satellite:gps", Some("gps-ops"), &[], &[])];
        let a = f.assign(&systems);
        assert_eq!((a[0].len(), a[1].len()), (1, 1));
        assert_eq!(a[1][0].name, "GPS A");
    }

    #[test]
    fn plain_files_match_by_number_then_name() {
        let text = format!("0 COSMO-SKYMED 1\r\n{L1}\r\n{L2}\r\n{M1}\n{M2}\n");
        let f = OrbitFile::parse(&text).unwrap();
        assert_eq!(f.sets[0].tle.name, "COSMO-SKYMED 1");
        assert_eq!(f.sets[1].tle.name, "48268");
        let systems = [sys("dbs:satellite:gps", Some("gps-ops"), &[], &[]), sys("dbs:satellite:cosmo", None, &["cosmo-skymed"], &[]), sys("dbs:satellite:x", None, &[], &[48268])];
        let a = f.assign(&systems);
        assert_eq!((a[0].len(), a[1].len(), a[2].len()), (0, 1, 1));
        assert!(OrbitFile::parse(&format!("NAME\n{L1}\n")).is_err());
    }

    #[test]
    fn latest_file_by_name() {
        let d = std::env::temp_dir().join(format!("storm-orbits-test-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(latest_orbit_file(&d), None);
        for n in ["gp-2026-11-27.tle", "gp-2026-12-01.tle", "gp-latest.tle", "notes.txt"] { std::fs::write(d.join(n), "").unwrap(); }
        assert_eq!(latest_orbit_file(&d), Some(d.join("gp-2026-12-01.tle")));
        std::fs::remove_dir_all(&d).ok();
    }
}
