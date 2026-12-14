//! Local geographic data for the map (lot P2.6; shared by STORM and STORM Editor since lot P18.1): the `storm://` protocol serves the theatre's
//! PMTiles archives from the data folder with HTTP range requests, so MapLibre reads only the
//! tiles it shows. Nothing goes to the network.
//!
//! Data folder: environment variable `STORM_GEO`, else the folder chosen in the options, else
//! `geo` next to the executable, else the developer's folder, else `Documents\STORM\geo` (see
//! `paths`). Without it the map has no relief and the sonars no ocean. Expected layout:
//! `display/<theatre>-elevation.pmtiles`, `sources/vector/<theatre>-z14-<date>.pmtiles` per
//! theatre (`baltique`, `mer-noire` since lot P10.99) and, optionally,
//! `sources/vector/europe-z8-<date>.pmtiles` (coarse map beyond the theatre).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use http::{header, Request, Response, StatusCode};

pub fn root() -> PathBuf {
    crate::paths::geo()
}

#[derive(serde::Serialize, Clone)]
pub struct Theatre {
    /// Name used in the file names (`baltique`, `mer-noire`…).
    name: String,
    elevation: Option<String>,
    vector: Option<String>,
    /// Bounds of the vector extract [west, south, east, north] (degrees), from its header.
    vector_bounds: Option<[f64; 4]>,
    landcover: Option<String>,
}

impl Theatre {
    /// The theatre's vector extract, relative to the data folder (map place search).
    pub fn vector_path(&self) -> Option<String> { self.vector.clone() }
}

#[derive(serde::Serialize)]
pub struct GeoInfo {
    root: String,
    /// Paths relative to the root, `/`-separated, or null when missing: those of the theatre
    /// shown first (the Baltic when present).
    elevation: Option<String>,
    vector: Option<String>,
    /// Bounds of the theatre extract [west, south, east, north] (degrees), from its header.
    vector_bounds: Option<[f64; 4]>,
    /// Coarse map of all of Europe drawn under the theatre (`europe-z*-<date>.pmtiles`).
    overview: Option<String>,
    /// Land-cover display tiles (lot P3.5).
    landcover: Option<String>,
    /// Every theatre of the data folder (lot P10.99): the map switches to the one where the
    /// simulation takes place.
    theatres: Vec<Theatre>,
    /// Map theme forced by the environment variable `STORM_THEME` (tests, screenshots).
    theme: Option<String>,
    /// Symbology forced by `STORM_SYMBOLOGY` (`app6` or `ntds`; tests, screenshots).
    symbology: Option<String>,
    /// Started with `--packs` (by the installer): only the packs window, then quit.
    packs_mode: bool,
}

/// Theatres of the data folder: a vector extract `sources/vector/<name>-z14-<date>.pmtiles`,
/// with `display/<name>-elevation.pmtiles` and `display/<name>-landcover.pmtiles` when present.
/// The Baltic first, then by name.
pub fn theatres(root: &Path) -> Vec<Theatre> {
    let names: Vec<String> = std::fs::read_dir(root.join("sources").join("vector")).map(|it| {
        it.filter_map(|e| e.ok()?.file_name().into_string().ok()).collect()
    }).unwrap_or_default();
    let mut found: Vec<String> = names.iter()
        .filter(|n| n.ends_with(".pmtiles") && !n.starts_with("europe-z") && !n.starts_with("combat-z"))
        .filter_map(|n| n.split_once("-z1").map(|(t, _)| t.to_string()))
        .collect();
    found.sort_by_key(|t| (t != "baltique", t.clone()));
    found.dedup();
    found.into_iter().map(|name| {
        // Most recent extract (file names end with the build date).
        let prefix = format!("{name}-z14-");
        let mut v: Vec<&String> = names.iter().filter(|n| n.starts_with(&prefix) && n.ends_with(".pmtiles")).collect();
        v.sort();
        let vector = v.pop().map(|n| format!("sources/vector/{n}"));
        let vector_bounds = vector.as_ref().and_then(|v| pmtiles_bounds(&root.join(v)));
        let file = |kind: &str| Some(format!("display/{name}-{kind}.pmtiles")).filter(|p| root.join(p).is_file());
        Theatre { elevation: file("elevation"), landcover: file("landcover"), vector, vector_bounds, name }
    }).collect()
}

/// What the map can load from the data folder `root`.
pub fn info(root: &Path) -> GeoInfo {
    let root = root.to_path_buf();
    let theatres = theatres(&root);
    let first = theatres.first().cloned();
    let overview = overview(&root);
    let theme = std::env::var("STORM_THEME").ok();
    let symbology = std::env::var("STORM_SYMBOLOGY").ok();
    let (elevation, vector, vector_bounds, landcover) = match first {
        Some(t) => (t.elevation, t.vector, t.vector_bounds, t.landcover),
        None => (None, None, None, None),
    };
    // `--packs`: started by the installer only to choose the geographic packs (lot P13.3).
    let packs_mode = std::env::args().any(|a| a == "--packs");
    GeoInfo { root: root.display().to_string(), elevation, vector, vector_bounds, overview, landcover, theatres, theme, symbology, packs_mode }
}

/// The coarse map of Europe (`sources/vector/europe-z*-<date>.pmtiles`, the latest), if any.
pub fn overview(root: &Path) -> Option<String> {
    std::fs::read_dir(root.join("sources").join("vector")).ok().and_then(|it| {
        let mut names: Vec<String> = it
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.starts_with("europe-z") && n.ends_with(".pmtiles"))
            .collect();
        names.sort();
        names.pop().map(|n| format!("sources/vector/{n}"))
    })
}

/// Bounds stored in a PMTiles v3 header: four little-endian i32 at byte 102, in 1e-7 degrees.
fn pmtiles_bounds(path: &Path) -> Option<[f64; 4]> {
    let mut h = [0u8; 118];
    File::open(path).ok()?.read_exact(&mut h).ok()?;
    if &h[..7] != b"PMTiles" { return None; }
    let v = |i: usize| f64::from(i32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]])) / 1e7;
    Some([v(102), v(106), v(110), v(114)])
}

fn reply(status: StatusCode, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "Content-Range, Content-Length, ETag")
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(body)
        .unwrap()
}

/// `bytes=a-b` or `bytes=a-` → (start, inclusive end), clamped to the file length.
fn parse_range(v: &str, len: u64) -> Option<(u64, u64)> {
    let (a, b) = v.strip_prefix("bytes=")?.split_once('-')?;
    let start: u64 = a.trim().parse().ok()?;
    let end = if b.trim().is_empty() { len.checked_sub(1)? } else { b.trim().parse::<u64>().ok()?.min(len.checked_sub(1)?) };
    (start <= end).then_some((start, end))
}

/// Serves `<root>/<path>` for `.pmtiles` files inside the root only.
pub fn serve(root: &Path, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let raw = req.uri().path().trim_start_matches('/');
    let rel = percent_decode(raw);
    if !rel.ends_with(".pmtiles") || rel.split('/').any(|c| c == ".." || c.is_empty()) {
        return reply(StatusCode::FORBIDDEN, b"forbidden".to_vec());
    }
    let path = rel.split('/').fold(root.to_path_buf(), |p, c| p.join(c));
    let Ok(mut f) = File::open(&path) else { return reply(StatusCode::NOT_FOUND, b"not found".to_vec()) };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let range = req.headers().get(header::RANGE).and_then(|v| v.to_str().ok()).map(|v| parse_range(v, len));
    match range {
        Some(Some((start, end))) => {
            let mut buf = vec![0u8; (end - start + 1) as usize];
            if f.seek(SeekFrom::Start(start)).and_then(|_| f.read_exact(&mut buf)).is_err() {
                return reply(StatusCode::INTERNAL_SERVER_ERROR, b"read error".to_vec());
            }
            let mut r = reply(StatusCode::PARTIAL_CONTENT, buf);
            let h = r.headers_mut();
            h.insert(header::CONTENT_RANGE, format!("bytes {start}-{end}/{len}").parse().unwrap());
            h.insert(header::ACCEPT_RANGES, "bytes".parse().unwrap());
            r
        }
        Some(None) => reply(StatusCode::RANGE_NOT_SATISFIABLE, Vec::new()),
        // Whole-file reads are refused: the archives weigh gigabytes.
        None => reply(StatusCode::BAD_REQUEST, b"range required".to_vec()),
    }
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(parse_range("bytes=0-99", 1000), Some((0, 99)));
        assert_eq!(parse_range("bytes=900-", 1000), Some((900, 999)));
        assert_eq!(parse_range("bytes=900-5000", 1000), Some((900, 999)));
        assert_eq!(parse_range("bytes=5-2", 1000), None);
        assert_eq!(parse_range("items=0-1", 1000), None);
    }

    #[test]
    fn decoding() {
        assert_eq!(percent_decode("sources/vector/a%20b.pmtiles"), "sources/vector/a b.pmtiles");
        assert_eq!(percent_decode("x%2"), "x%2");
    }

    #[test]
    fn theatres_found_by_their_vector_extract() {
        let root = std::env::temp_dir().join(format!("storm-theatres-{}", std::process::id()));
        std::fs::create_dir_all(root.join("sources").join("vector")).unwrap();
        std::fs::create_dir_all(root.join("display")).unwrap();
        for n in ["mer-noire-z14-20261124.pmtiles", "baltique-z14-20261117.pmtiles", "baltique-z14-20261120.pmtiles",
                  "europe-z8-20261120.pmtiles", "combat-z15-20261117.pmtiles", "notes.txt"] {
            std::fs::write(root.join("sources").join("vector").join(n), b"x").unwrap();
        }
        std::fs::write(root.join("display").join("mer-noire-elevation.pmtiles"), b"x").unwrap();
        let t = theatres(&root);
        assert_eq!(t.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), vec!["baltique", "mer-noire"]);
        assert_eq!(t[0].vector.as_deref(), Some("sources/vector/baltique-z14-20261120.pmtiles"));
        assert_eq!(t[0].elevation, None);
        assert_eq!(t[1].elevation.as_deref(), Some("display/mer-noire-elevation.pmtiles"));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
