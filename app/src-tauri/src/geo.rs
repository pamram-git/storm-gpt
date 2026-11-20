//! Local geographic data for the map (lot P2.6): the `storm://` protocol serves the theatre's
//! PMTiles archives from the data folder with HTTP range requests, so MapLibre reads only the
//! tiles it shows. Nothing goes to the network.
//!
//! Data folder: environment variable `STORM_GEO`, else `geo` next to the executable, else
//! `D:\STORM-geo` (decision of P, 17/11/2026: outside pCloud). Expected layout:
//! `display/baltique-elevation.pmtiles`, `sources/vector/baltique-z14-<date>.pmtiles` and,
//! optionally, `sources/vector/europe-z8-<date>.pmtiles` (coarse map beyond the theatre).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use tauri::http::{header, Request, Response, StatusCode};

pub fn root() -> PathBuf {
    if let Some(p) = std::env::var_os("STORM_GEO") {
        return PathBuf::from(p);
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("geo")))
        && dir.is_dir()
    {
        return dir;
    }
    PathBuf::from(r"D:\STORM-geo")
}

#[derive(serde::Serialize)]
pub struct GeoInfo {
    root: String,
    /// Paths relative to the root, `/`-separated, or null when missing.
    elevation: Option<String>,
    vector: Option<String>,
    /// Bounds of the theatre extract [west, south, east, north] (degrees), from its header.
    vector_bounds: Option<[f64; 4]>,
    /// Coarse map of all of Europe drawn under the theatre (`europe-z*-<date>.pmtiles`).
    overview: Option<String>,
    /// Land-cover display tiles (lot P3.5).
    landcover: Option<String>,
    /// Map theme forced by the environment variable `STORM_THEME` (tests, screenshots).
    theme: Option<String>,
    /// Symbology forced by `STORM_SYMBOLOGY` (`app6` or `ntds`; tests, screenshots).
    symbology: Option<String>,
}

/// What the map can load from the data folder.
#[tauri::command]
pub fn geo_info() -> GeoInfo {
    let root = root();
    let elevation = Some("display/baltique-elevation.pmtiles".to_string()).filter(|p| root.join(p).is_file());
    let landcover = Some("display/baltique-landcover.pmtiles".to_string()).filter(|p| root.join(p).is_file());
    // Most recent Protomaps extracts (file names end with the build date).
    let latest = |prefix: &str| {
        std::fs::read_dir(root.join("sources").join("vector")).ok().and_then(|it| {
            let mut names: Vec<String> = it
                .filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter(|n| n.starts_with(prefix) && n.ends_with(".pmtiles"))
                .collect();
            names.sort();
            names.pop().map(|n| format!("sources/vector/{n}"))
        })
    };
    let vector = latest("baltique-z14-");
    let overview = latest("europe-z");
    let vector_bounds = vector.as_ref().and_then(|v| pmtiles_bounds(&root.join(v)));
    let theme = std::env::var("STORM_THEME").ok();
    let symbology = std::env::var("STORM_SYMBOLOGY").ok();
    GeoInfo { root: root.display().to_string(), elevation, vector, vector_bounds, overview, landcover, theme, symbology }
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

fn percent_decode(s: &str) -> String {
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
}
