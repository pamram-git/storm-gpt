//! Place names for the map search (P, 14/12/2026), taken from the map packs already installed:
//! the OpenStreetMap names of the Protomaps vector tiles (`sources/vector/*.pmtiles`), layers
//! `places` (countries, regions, towns and villages) and `pois` (aerodromes, military and naval
//! bases, harbours). Nothing comes from the network.
//!
//! The index is built the first time it is needed, in the background, from the tiles of one zoom
//! level of each archive: the deepest level up to 12 (villages) whose tiles weigh at most
//! `BUDGET` bytes. Each place gets the country holding it (built-in Natural Earth borders). The
//! index is kept in `<geo folder>/index/places-v<VERSION>.bin` (zlib-compressed JSON) with the
//! names, sizes and dates of the archives it was built from, and rebuilt when they change.
//!
//! PMTiles v3 (directories and tiles gzip-compressed, as Protomaps writes them) and Mapbox Vector
//! Tile 2 are read here directly: a few hundred lines, no new dependency (miniz_oxide inflates).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// Format of the cached index: a new value rebuilds every cache.
pub const VERSION: u32 = 1;
/// Deepest zoom read (Protomaps puts villages from zoom 10 to 12).
const MAX_ZOOM: u8 = 12;
/// Most bytes of compressed tiles read from one archive; a shallower zoom when deeper is heavier.
const BUDGET: u64 = 1_500_000_000;
/// Kinds of the `pois` layer kept: airfields, bases and ports.
const POI_KINDS: [&str; 8] = ["aerodrome", "airfield", "airport", "naval_base", "military", "harbour", "port", "ferry_terminal"];
/// Kinds of the `places` layer kept.
const PLACE_KINDS: [&str; 3] = ["country", "region", "locality"];

/// One named place.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Place {
    /// Local name (OpenStreetMap `name`).
    pub name: String,
    /// `name:en` and `name:fr` when they differ from the local name (else empty).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub en: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fr: String,
    /// `country`, `region`, `locality` or a kind of the `pois` layer (`aerodrome`…).
    pub kind: String,
    /// Protomaps `kind_detail` (`city`, `town`, `village`, `hamlet`…), may be empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// Protomaps `population_rank` (the bigger, the more populated; 0 when absent).
    #[serde(default)]
    pub rank: u8,
    pub lat: f32,
    pub lon: f32,
    /// ISO 3166-1 alpha-2 code of the country holding the place, empty at sea or unknown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cc: String,
}

/// An archive the index was built from.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Source {
    /// Path relative to the geographic folder, `/`-separated.
    pub file: String,
    pub bytes: u64,
    /// Modification time (seconds since 1970), 0 when unknown.
    pub modified: u64,
    /// Zoom level read (set when built).
    #[serde(default)]
    pub zoom: u8,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Index {
    pub version: u32,
    pub sources: Vec<Source>,
    pub places: Vec<Place>,
}

// ---- Archives of the geographic folder --------------------------------------------------------

/// Vector archives to index: the latest extract of each theatre and the coarse map of Europe.
pub fn vector_sources(root: &Path) -> Vec<Source> {
    let mut rel: Vec<String> = crate::geo::theatres(root).into_iter().filter_map(|t| t.vector_path()).collect();
    if let Some(o) = crate::geo::overview(root) { rel.push(o); }
    rel.into_iter().filter_map(|file| {
        let m = std::fs::metadata(root.join(&file)).ok()?;
        let modified = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        Some(Source { file, bytes: m.len(), modified, zoom: 0 })
    }).collect()
}

fn same_sources(a: &[Source], b: &[Source]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.file == y.file && x.bytes == y.bytes && x.modified == y.modified)
}

/// Where the index of the folder `root` is kept.
pub fn cache_file(root: &Path) -> PathBuf {
    root.join("index").join(format!("places-v{VERSION}.bin"))
}

fn read_cache(path: &Path) -> Option<Index> {
    let b = std::fs::read(path).ok()?;
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&b).ok()?;
    let idx: Index = serde_json::from_slice(&raw).ok()?;
    (idx.version == VERSION).then_some(idx)
}

fn write_cache(path: &Path, idx: &Index) -> Result<(), String> {
    let json = serde_json::to_vec(idx).map_err(|e| e.to_string())?;
    let z = miniz_oxide::deflate::compress_to_vec_zlib(&json, 6);
    if let Some(d) = path.parent() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, z).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The index of `root`: from the cache when it matches the archives, else built (and cached).
pub fn load_or_build(root: &Path) -> Result<Index, String> {
    let sources = vector_sources(root);
    let cache = cache_file(root);
    if let Some(idx) = read_cache(&cache) && same_sources(&idx.sources, &sources) { return Ok(idx); }
    let idx = build(root, sources)?;
    // A folder that cannot be written (read-only share): the index lives in memory only.
    let _ = write_cache(&cache, &idx);
    Ok(idx)
}

/// Build the index from the archives `sources` of `root`.
pub fn build(root: &Path, mut sources: Vec<Source>) -> Result<Index, String> {
    let mut places = Vec::new();
    for s in &mut sources {
        let (zoom, mut p) = read_archive(&root.join(&s.file))?;
        s.zoom = zoom;
        places.append(&mut p);
    }
    let mut places = dedup(places);
    let loc = Locator::new(&places);
    for p in &mut places { p.cc = loc.country(f64::from(p.lon), f64::from(p.lat)).to_string(); }
    Ok(Index { version: VERSION, sources, places })
}

/// One place per name and spot: the same town read from two archives (theatre and Europe), or
/// from the buffer of two tiles, is kept once, with the richest names.
fn dedup(mut v: Vec<Place>) -> Vec<Place> {
    v.sort_by(|a, b| (&a.name, &a.kind).cmp(&(&b.name, &b.kind)).then(a.lat.total_cmp(&b.lat)).then(a.lon.total_cmp(&b.lon)));
    let mut out: Vec<Place> = Vec::with_capacity(v.len());
    let mut group_start = 0;
    for p in v {
        if out.last().is_none_or(|l| l.name != p.name || l.kind != p.kind) { group_start = out.len(); }
        let near = out[group_start..].iter_mut().find(|q| (q.lat - p.lat).abs() < 0.03 && (q.lon - p.lon).abs() < 0.05);
        match near {
            Some(q) => {
                if q.en.is_empty() { q.en = p.en; }
                if q.fr.is_empty() { q.fr = p.fr; }
                if q.detail.is_empty() { q.detail = p.detail; }
                q.rank = q.rank.max(p.rank);
            }
            None => out.push(p),
        }
    }
    out
}

// ---- Countries (Natural Earth borders built into storm-scenario) ------------------------------

/// Point-in-country test with the edges of each country sorted into bands of 0.1° of latitude.
struct Locator {
    countries: Vec<Country>,
}

/// ISO code, bounding box [west, south, east, north], edges by band of latitude.
type Country = (String, [f64; 4], BTreeMap<i32, Vec<[f64; 4]>>);

impl Locator {
    /// Only the countries around the places' extent.
    fn new(places: &[Place]) -> Locator {
        let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for p in places {
            let (x, y) = (f64::from(p.lon), f64::from(p.lat));
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        }
        let mut countries = Vec::new();
        if places.is_empty() { return Locator { countries }; }
        for (code, rings) in storm_scenario::borders::countries() {
            let mut bb = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for p in rings.iter().flatten() { bb = [bb[0].min(p[0]), bb[1].min(p[1]), bb[2].max(p[0]), bb[3].max(p[1])]; }
            if bb[2] < b[0] || bb[0] > b[2] || bb[3] < b[1] || bb[1] > b[3] { continue; }
            let mut bands: BTreeMap<i32, Vec<[f64; 4]>> = BTreeMap::new();
            for r in rings {
                for i in 0..r.len() {
                    let (p, q) = (r[i], r[(i + 1) % r.len()]);
                    let (lo, hi) = (band(p[1].min(q[1])), band(p[1].max(q[1])));
                    for k in lo..=hi { bands.entry(k).or_default().push([p[0], p[1], q[0], q[1]]); }
                }
            }
            countries.push((code.clone(), bb, bands));
        }
        Locator { countries }
    }

    fn country(&self, lon: f64, lat: f64) -> &str {
        for (code, bb, bands) in &self.countries {
            if lon < bb[0] || lon > bb[2] || lat < bb[1] || lat > bb[3] { continue; }
            let Some(edges) = bands.get(&band(lat)) else { continue };
            let crossings = edges.iter().filter(|e| {
                let [x1, y1, x2, y2] = **e;
                (y1 > lat) != (y2 > lat) && lon < (x2 - x1) * (lat - y1) / (y2 - y1) + x1
            }).count();
            if crossings % 2 == 1 { return code; }
        }
        ""
    }
}

fn band(lat: f64) -> i32 { (lat * 10.0).floor() as i32 }

// ---- PMTiles v3 ---------------------------------------------------------------------------------

struct Header {
    root: (u64, u64),
    leaves: u64,
    data: u64,
    internal_gzip: bool,
    tile_gzip: bool,
    max_zoom: u8,
}

fn u64_at(h: &[u8], i: usize) -> u64 { u64::from_le_bytes(h[i..i + 8].try_into().unwrap_or_default()) }

fn header(f: &mut File) -> Result<Header, String> {
    let mut h = [0u8; 127];
    f.read_exact(&mut h).map_err(|e| e.to_string())?;
    if &h[..7] != b"PMTiles" || h[7] != 3 { return Err("not a PMTiles v3 archive".into()); }
    let compression = |c: u8| match c { 1 => Ok(false), 2 => Ok(true), 0 => Ok(false), n => Err(format!("compression {n} not supported")) };
    if h[99] != 1 { return Err("not a vector (MVT) archive".into()); }
    Ok(Header { root: (u64_at(&h, 8), u64_at(&h, 16)), leaves: u64_at(&h, 40), data: u64_at(&h, 56),
        internal_gzip: compression(h[97])?, tile_gzip: compression(h[98])?, max_zoom: h[101] })
}

/// Inflate a gzip member (header skipped by hand, trailer ignored).
pub fn gunzip(b: &[u8]) -> Result<Vec<u8>, String> {
    if b.len() < 18 || b[0] != 0x1f || b[1] != 0x8b || b[2] != 8 { return Err("not gzip".into()); }
    let flags = b[3];
    let mut i = 10;
    if flags & 4 != 0 { i += 2 + usize::from(u16::from_le_bytes([b[i], b[i + 1]])); }
    for bit in [8u8, 16] {
        if flags & bit != 0 { while i < b.len() && b[i] != 0 { i += 1; } i += 1; }
    }
    if flags & 2 != 0 { i += 2; }
    miniz_oxide::inflate::decompress_to_vec(b.get(i..).ok_or("gzip: truncated")?).map_err(|e| format!("gzip: {e:?}"))
}

fn read_at(f: &mut File, off: u64, len: u64) -> Result<Vec<u8>, String> {
    let mut b = vec![0u8; len as usize];
    f.seek(SeekFrom::Start(off)).and_then(|_| f.read_exact(&mut b)).map_err(|e| e.to_string())?;
    Ok(b)
}

fn varint(b: &[u8], pos: &mut usize) -> Result<u64, String> {
    let (mut n, mut shift) = (0u64, 0u32);
    loop {
        let byte = *b.get(*pos).ok_or("varint: truncated")?;
        *pos += 1;
        n |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 { return Ok(n); }
        shift += 7;
        if shift > 63 { return Err("varint too long".into()); }
    }
}

#[derive(Clone, Copy, Debug)]
struct Entry { id: u64, offset: u64, length: u64, run: u64 }

fn directory(b: &[u8]) -> Result<Vec<Entry>, String> {
    let mut pos = 0;
    let n = varint(b, &mut pos)? as usize;
    if n > b.len() { return Err("directory: bad length".into()); }
    let mut e = vec![Entry { id: 0, offset: 0, length: 0, run: 0 }; n];
    let mut id = 0;
    for x in e.iter_mut() { id += varint(b, &mut pos)?; x.id = id; }
    for x in e.iter_mut() { x.run = varint(b, &mut pos)?; }
    for x in e.iter_mut() { x.length = varint(b, &mut pos)?; }
    for i in 0..n {
        let v = varint(b, &mut pos)?;
        e[i].offset = if v == 0 && i > 0 { e[i - 1].offset + e[i - 1].length } else { v.saturating_sub(1) };
    }
    Ok(e)
}

/// First tile id of zoom `z`.
fn zoom_start(z: u8) -> u64 { ((1u64 << (2 * u32::from(z))) - 1) / 3 }

fn rotate(n: u64, x: &mut u64, y: &mut u64, rx: u64, ry: u64) {
    if ry == 0 {
        if rx == 1 { *x = n - 1 - *x; *y = n - 1 - *y; }
        std::mem::swap(x, y);
    }
}

/// Tile id → (z, x, y), Hilbert order of PMTiles.
pub fn tile_zxy(id: u64) -> (u8, u64, u64) {
    let mut z = 0u8;
    while zoom_start(z + 1) <= id { z += 1; }
    let n = 1u64 << z;
    let mut t = id - zoom_start(z);
    let (mut x, mut y, mut s) = (0u64, 0u64, 1u64);
    while s < n {
        let rx = 1 & (t / 2);
        let ry = 1 & (t ^ rx);
        rotate(s, &mut x, &mut y, rx, ry);
        x += s * rx;
        y += s * ry;
        t /= 4;
        s *= 2;
    }
    (z, x, y)
}

/// (z, x, y) → tile id.
pub fn tile_id(z: u8, x: u64, y: u64) -> u64 {
    let n = 1u64 << z;
    let (mut x, mut y, mut d) = (x, y, 0u64);
    let mut s = n / 2;
    while s > 0 {
        let rx = u64::from(x & s > 0);
        let ry = u64::from(y & s > 0);
        d += s * s * ((3 * rx) ^ ry);
        rotate(n, &mut x, &mut y, rx, ry);
        s /= 2;
    }
    zoom_start(z) + d
}

/// Tile entries (absolute offset, length, first id, run) with ids below `limit`.
fn tile_entries(f: &mut File, h: &Header, limit: u64) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let unpack = |b: Vec<u8>| if h.internal_gzip { gunzip(&b) } else { Ok(b) };
    let mut stack = vec![(h.root.0, h.root.1)];
    let mut guard = 0;
    while let Some((off, len)) = stack.pop() {
        guard += 1;
        if guard > 100_000 { return Err("too many directories".into()); }
        let d = directory(&unpack(read_at(f, off, len)?)?)?;
        for (i, e) in d.iter().enumerate() {
            if e.id >= limit { break; }
            if e.run == 0 {
                let _ = d.get(i + 1);
                stack.push((h.leaves + e.offset, e.length));
            } else {
                out.push(Entry { offset: h.data + e.offset, ..*e });
            }
        }
    }
    out.sort_by_key(|e| e.offset);
    Ok(out)
}

/// The places of one archive, and the zoom read.
fn read_archive(path: &Path) -> Result<(u8, Vec<Place>), String> {
    let ctx = |e: String| format!("{}: {e}", path.display());
    let mut f = File::open(path).map_err(|e| ctx(e.to_string()))?;
    let h = header(&mut f).map_err(ctx)?;
    let deepest = h.max_zoom.min(MAX_ZOOM);
    let entries = tile_entries(&mut f, &h, zoom_start(deepest + 1)).map_err(ctx)?;
    let mut bytes = [0u64; MAX_ZOOM as usize + 1];
    for e in &entries { bytes[usize::from(tile_zxy(e.id).0)] += e.length; }
    let zoom = (0..=deepest).rev().find(|&z| bytes[usize::from(z)] <= BUDGET).unwrap_or(0);
    let jobs: Vec<Entry> = entries.into_iter().filter(|e| tile_zxy(e.id).0 == zoom).collect();
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
    let chunk = jobs.len().div_ceil(workers).max(1);
    let results: Vec<Result<Vec<Place>, String>> = std::thread::scope(|s| {
        let handles: Vec<_> = jobs.chunks(chunk).map(|part| s.spawn(move || -> Result<Vec<Place>, String> {
            let mut f = File::open(path).map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for e in part {
                let raw = read_at(&mut f, e.offset, e.length)?;
                let tile = if h.tile_gzip { gunzip(&raw)? } else { raw };
                for k in 0..e.run {
                    let (z, x, y) = tile_zxy(e.id + k);
                    tile_places(&tile, z, x, y, &mut out)?;
                }
            }
            Ok(out)
        })).collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("worker panicked".into()))).collect()
    });
    let mut places = Vec::new();
    for r in results { places.append(&mut r.map_err(ctx)?); }
    Ok((zoom, places))
}

// ---- Mapbox Vector Tiles 2 ----------------------------------------------------------------------

/// Fields of one protobuf message: (field number, wire type, varint value or bytes).
fn fields(b: &[u8]) -> impl Iterator<Item = Result<(u32, u64, &[u8]), String>> {
    let mut pos = 0usize;
    std::iter::from_fn(move || {
        if pos >= b.len() { return None; }
        let step = (|| {
            let key = varint(b, &mut pos)?;
            let (field, wire) = ((key >> 3) as u32, key & 7);
            match wire {
                0 => Ok((field, varint(b, &mut pos)?, &b[0..0])),
                1 => { let s = b.get(pos..pos + 8).ok_or("pbf: truncated")?; pos += 8; Ok((field, 0, s)) }
                2 => {
                    let n = varint(b, &mut pos)? as usize;
                    let s = b.get(pos..pos + n).ok_or("pbf: truncated")?;
                    pos += n;
                    Ok((field, 0, s))
                }
                5 => { let s = b.get(pos..pos + 4).ok_or("pbf: truncated")?; pos += 4; Ok((field, 0, s)) }
                w => Err(format!("pbf: wire type {w}")),
            }
        })();
        if step.is_err() { pos = b.len(); }
        Some(step)
    })
}

#[derive(Clone, Debug)]
enum Value { Str(String), Num(f64) }

fn value(b: &[u8]) -> Result<Value, String> {
    let mut v = Value::Num(0.0);
    for f in fields(b) {
        let (n, x, s) = f?;
        v = match n {
            1 => Value::Str(String::from_utf8_lossy(s).into_owned()),
            2 => Value::Num(f64::from(f32::from_le_bytes(s.try_into().map_err(|_| "pbf: float")?))),
            3 => Value::Num(f64::from_le_bytes(s.try_into().map_err(|_| "pbf: double")?)),
            4 | 5 => Value::Num(x as i64 as f64),
            6 => Value::Num(((x >> 1) as i64 ^ -((x & 1) as i64)) as f64),
            7 => Value::Num(x as f64),
            _ => v,
        };
    }
    Ok(v)
}

fn packed(b: &[u8]) -> Result<Vec<u64>, String> {
    let mut pos = 0;
    let mut v = Vec::new();
    while pos < b.len() { v.push(varint(b, &mut pos)?); }
    Ok(v)
}

/// Named points of the layers `places` and `pois` of tile (z, x, y), inside the tile only (the
/// buffer around it belongs to the neighbouring tiles).
fn tile_places(tile: &[u8], z: u8, x: u64, y: u64, out: &mut Vec<Place>) -> Result<(), String> {
    for f in fields(tile) {
        let (n, _, layer) = f?;
        if n != 3 { continue; }
        let mut name = "";
        let mut feats = Vec::new();
        let mut keys: Vec<String> = Vec::new();
        let mut vals: Vec<&[u8]> = Vec::new();
        let mut extent = 4096u64;
        for g in fields(layer) {
            let (m, x, s) = g?;
            match m {
                1 => name = std::str::from_utf8(s).unwrap_or(""),
                2 => feats.push(s),
                3 => keys.push(String::from_utf8_lossy(s).into_owned()),
                4 => vals.push(s),
                5 => extent = x.max(1),
                _ => {}
            }
        }
        let pois = match name { "places" => false, "pois" => true, _ => continue };
        let mut decoded: BTreeMap<usize, Value> = BTreeMap::new();
        for feat in feats {
            let (mut tags, mut geom, mut kind) = (Vec::new(), Vec::new(), 0);
            for g in fields(feat) {
                let (m, x, s) = g?;
                match m { 2 => tags = packed(s)?, 3 => kind = x, 4 => geom = packed(s)?, _ => {} }
            }
            if kind != 1 || geom.len() < 3 || geom[0] & 7 != 1 { continue; }
            let zz = |v: u64| (v >> 1) as i64 ^ -((v & 1) as i64);
            let (px, py) = (zz(geom[1]), zz(geom[2]));
            if px < 0 || py < 0 || px as u64 >= extent || py as u64 >= extent { continue; }
            let mut p = Place { name: String::new(), en: String::new(), fr: String::new(), kind: String::new(), detail: String::new(), rank: 0, lat: 0.0, lon: 0.0, cc: String::new() };
            for t in tags.as_chunks::<2>().0 {
                let (k, vi) = (t[0] as usize, t[1] as usize);
                let Some(key) = keys.get(k) else { continue };
                if !matches!(key.as_str(), "name" | "name:en" | "name:fr" | "kind" | "kind_detail" | "population_rank" | "pmap:kind") { continue; }
                if let std::collections::btree_map::Entry::Vacant(slot) = decoded.entry(vi) {
                    let Some(raw) = vals.get(vi) else { continue };
                    slot.insert(value(raw)?);
                }
                match (key.as_str(), &decoded[&vi]) {
                    ("name", Value::Str(s)) => p.name = s.clone(),
                    ("name:en", Value::Str(s)) => p.en = s.clone(),
                    ("name:fr", Value::Str(s)) => p.fr = s.clone(),
                    ("kind" | "pmap:kind", Value::Str(s)) => p.kind = s.clone(),
                    ("kind_detail", Value::Str(s)) => p.detail = s.clone(),
                    ("population_rank", Value::Num(v)) => p.rank = v.clamp(0.0, 255.0) as u8,
                    _ => {}
                }
            }
            if p.name.is_empty() { continue; }
            let keep = if pois { POI_KINDS.contains(&p.kind.as_str()) } else { PLACE_KINDS.contains(&p.kind.as_str()) };
            if !keep { continue; }
            if p.en == p.name { p.en.clear(); }
            if p.fr == p.name { p.fr.clear(); }
            let n = (1u64 << z) as f64;
            let fx = (x as f64 + px as f64 / extent as f64) / n;
            let fy = (y as f64 + py as f64 / extent as f64) / n;
            p.lon = (fx * 360.0 - 180.0) as f32;
            p.lat = storm_core::math::atan(storm_core::math::sinh(std::f64::consts::PI * (1.0 - 2.0 * fy))).to_degrees() as f32;
            out.push(p);
        }
    }
    Ok(())
}

// ---- Shared state of an application -------------------------------------------------------------

/// The index prepared for searching, with the state of its build.
pub struct Service {
    state: Mutex<ServiceState>,
}

#[derive(Default)]
struct ServiceState {
    /// Archives the current or last build was started from.
    sources: Option<Vec<Source>>,
    root: Option<PathBuf>,
    building: bool,
    ready: Option<Arc<crate::mapsearch::Prepared>>,
    error: Option<String>,
}

/// Where the index stands, for the search box.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status { Ready, Building, #[serde(rename = "nopack")] NoPack, Failed }

/// The index of the application (one per process).
pub fn service() -> &'static Service {
    static S: OnceLock<Service> = OnceLock::new();
    S.get_or_init(|| Service { state: Mutex::new(ServiceState::default()) })
}

impl Service {
    /// The index for the folder `root` (the last one ready while a new one is built), and the
    /// state of the build. A build starts in the background when the archives changed.
    pub fn get(&'static self, root: &Path) -> (Status, Option<Arc<crate::mapsearch::Prepared>>) {
        let sources = vector_sources(root);
        let Ok(mut st) = self.state.lock() else { return (Status::Failed, None) };
        if sources.is_empty() { return (Status::NoPack, None); }
        let current = st.root.as_deref() == Some(root) && st.sources.as_ref().is_some_and(|s| same_sources(s, &sources));
        if !current && !st.building {
            st.building = true;
            st.error = None;
            st.sources = Some(sources);
            st.root = Some(root.to_path_buf());
            let root = root.to_path_buf();
            std::thread::spawn(move || {
                let r = load_or_build(&root);
                if let Ok(mut st) = self.state.lock() {
                    st.building = false;
                    match r {
                        Ok(idx) => st.ready = Some(Arc::new(crate::mapsearch::Prepared::new(idx.places))),
                        Err(e) => st.error = Some(e),
                    }
                }
            });
        }
        let status = if st.building { Status::Building } else if st.error.is_some() && st.ready.is_none() { Status::Failed } else { Status::Ready };
        (status, st.ready.clone())
    }

    /// The last build error, if any.
    pub fn error(&self) -> Option<String> { self.state.lock().ok().and_then(|s| s.error.clone()) }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn put_varint(mut n: u64, out: &mut Vec<u8>) {
        loop {
            let b = (n & 0x7f) as u8;
            n >>= 7;
            if n == 0 { out.push(b); break; }
            out.push(b | 0x80);
        }
    }
    fn field_bytes(n: u32, b: &[u8], out: &mut Vec<u8>) { put_varint(u64::from(n) << 3 | 2, out); put_varint(b.len() as u64, out); out.extend_from_slice(b); }
    fn field_varint(n: u32, v: u64, out: &mut Vec<u8>) { put_varint(u64::from(n) << 3, out); put_varint(v, out); }
    fn gzip(b: &[u8]) -> Vec<u8> {
        let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
        out.extend(miniz_oxide::deflate::compress_to_vec(b, 6));
        out.extend([0u8; 8]);
        out
    }

    /// A vector tile with one layer of named points: (layer, [(name, name:en, kind, rank, px, py)]).
    pub type Point<'a> = (&'a str, &'a str, &'a str, u64, u64, u64);
    pub fn mvt(layers: &[(&str, Vec<Point>)]) -> Vec<u8> {
        let mut tile = Vec::new();
        for (lname, feats) in layers {
            let mut layer = Vec::new();
            field_varint(15, 2, &mut layer);
            field_bytes(1, lname.as_bytes(), &mut layer);
            let keys = ["name", "name:en", "kind", "population_rank"];
            let mut vals: Vec<Vec<u8>> = Vec::new();
            for (i, (name, en, kind, rank, px, py)) in feats.iter().enumerate() {
                let base = vals.len() as u64;
                for s in [name, en, kind] { let mut v = Vec::new(); field_bytes(1, s.as_bytes(), &mut v); vals.push(v); }
                let mut v = Vec::new(); field_varint(5, *rank, &mut v); vals.push(v);
                let mut f = Vec::new();
                field_varint(1, i as u64 + 1, &mut f);
                let mut tags = Vec::new();
                for k in 0..4u64 { if k == 1 && en.is_empty() { continue; } put_varint(k, &mut tags); put_varint(base + k, &mut tags); }
                field_bytes(2, &tags, &mut f);
                field_varint(3, 1, &mut f);
                let mut g = Vec::new();
                for v in [9u64, px << 1, py << 1] { put_varint(v, &mut g); }
                field_bytes(4, &g, &mut f);
                field_bytes(2, &f, &mut layer);
            }
            for k in keys { field_bytes(3, k.as_bytes(), &mut layer); }
            for v in &vals { field_bytes(4, v, &mut layer); }
            field_varint(5, 4096, &mut layer);
            field_bytes(3, &layer, &mut tile);
        }
        tile
    }

    /// A PMTiles v3 archive (gzip) holding `tiles` [(z, x, y, mvt)], in a root directory.
    pub fn pmtiles(tiles: &[(u8, u64, u64, Vec<u8>)]) -> Vec<u8> {
        let mut t: Vec<(u64, Vec<u8>)> = tiles.iter().map(|(z, x, y, b)| (tile_id(*z, *x, *y), gzip(b))).collect();
        t.sort_by_key(|e| e.0);
        let mut dir = Vec::new();
        put_varint(t.len() as u64, &mut dir);
        let mut last = 0;
        for (id, _) in &t { put_varint(id - last, &mut dir); last = *id; }
        for _ in &t { put_varint(1, &mut dir); }
        for (_, b) in &t { put_varint(b.len() as u64, &mut dir); }
        let mut off = 0;
        for (_, b) in &t { put_varint(off + 1, &mut dir); off += b.len() as u64; }
        let dir = gzip(&dir);
        let mut h = vec![0u8; 127];
        h[..7].copy_from_slice(b"PMTiles");
        h[7] = 3;
        let data_off = 127 + dir.len() as u64;
        h[8..16].copy_from_slice(&127u64.to_le_bytes());
        h[16..24].copy_from_slice(&(dir.len() as u64).to_le_bytes());
        h[40..48].copy_from_slice(&data_off.to_le_bytes());
        h[56..64].copy_from_slice(&data_off.to_le_bytes());
        h[64..72].copy_from_slice(&off.to_le_bytes());
        h[97] = 2; h[98] = 2; h[99] = 1; h[100] = 0; h[101] = 14;
        let mut out = h;
        out.extend(dir);
        for (_, b) in t { out.extend(b); }
        out
    }

    /// Tile (z, x, y) and pixel holding a point (degrees), at extent 4096.
    pub fn locate(z: u8, lat: f64, lon: f64) -> (u64, u64, u64, u64) {
        let n = (1u64 << z) as f64;
        let fx = (lon + 180.0) / 360.0 * n;
        let r = lat.to_radians();
        let fy = (1.0 - storm_core::math::asinh(storm_core::math::tan(r)) / std::f64::consts::PI) / 2.0 * n;
        (fx as u64, fy as u64, (fx.fract() * 4096.0) as u64, (fy.fract() * 4096.0) as u64)
    }

    #[test]
    fn hilbert_ids_round_trip() {
        assert_eq!(tile_id(0, 0, 0), 0);
        assert_eq!(tile_id(1, 0, 0), 1);
        assert_eq!(tile_zxy(tile_id(1, 0, 1)), (1, 0, 1));
        for (z, x, y) in [(5u8, 3, 17), (12, 2210, 1290), (14, 9000, 5100)] { assert_eq!(tile_zxy(tile_id(z, x, y)), (z, x, y)); }
    }

    #[test]
    fn places_read_from_an_archive_with_their_country() {
        let dir = std::env::temp_dir().join(format!("storm-places-{}", std::process::id()));
        let vec = dir.join("sources").join("vector");
        std::fs::create_dir_all(&vec).unwrap();
        let (x, y, px, py) = locate(12, 54.036, 19.038);
        let (x2, y2, px2, py2) = locate(12, 54.352, 18.646);
        let a = mvt(&[("places", vec![("Malbork", "", "locality", 9, px, py)]), ("roads", vec![("A1", "", "highway", 0, 1, 1)])]);
        let b = mvt(&[("places", vec![("Gdańsk", "Gdansk", "locality", 12, px2, py2)]), ("pois", vec![("Port lotniczy", "", "aerodrome", 0, 10, 10), ("Lidl", "", "supermarket", 0, 20, 20)])]);
        std::fs::write(vec.join("baltique-z14-20261210.pmtiles"), pmtiles(&[(12, x, y, a), (12, x2, y2, b), (10, 5, 5, mvt(&[]))])).unwrap();
        let idx = load_or_build(&dir).unwrap();
        assert_eq!(idx.sources.len(), 1);
        assert_eq!(idx.sources[0].zoom, 12);
        let names: Vec<&str> = idx.places.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Gdańsk", "Malbork", "Port lotniczy"]);
        let m = &idx.places[1];
        assert!((m.lat - 54.036).abs() < 0.001 && (m.lon - 19.038).abs() < 0.001, "{m:?}");
        assert_eq!(m.cc, "PL");
        assert_eq!(m.rank, 9);
        assert_eq!(idx.places[0].en, "Gdansk");
        assert_eq!(idx.places[2].kind, "aerodrome");
        // Cached, then read back as it was.
        assert!(cache_file(&dir).is_file());
        assert_eq!(load_or_build(&dir).unwrap().places, idx.places);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn duplicates_merged() {
        let p = |name: &str, lat: f32, en: &str| Place { name: name.into(), en: en.into(), fr: String::new(), kind: "locality".into(), detail: String::new(), rank: 5, lat, lon: 19.0, cc: String::new() };
        let v = dedup(vec![p("Nowa Wieś", 54.0, ""), p("Nowa Wieś", 54.01, "New Village"), p("Nowa Wieś", 53.0, "")]);
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].en, "New Village");
    }
}
