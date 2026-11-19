//! Reader of the Protomaps vector basemap (lot P6.2): PMTiles v3 archive and Mapbox Vector Tiles.
//!
//! Only what the road extraction needs: tile lookup by (z, x, y) through the Hilbert tile id and
//! the directories, gzip decompression, and the line features of one layer with their tags.
//! The archive is read with plain file reads (no memory mapping), directory by directory.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug)]
pub enum VectorError { Io(std::io::Error), Format(String) }
impl std::fmt::Display for VectorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { VectorError::Io(e) => write!(f, "vector tiles: {e}"), VectorError::Format(s) => write!(f, "vector tiles: {s}") }
    }
}
impl std::error::Error for VectorError {}
impl From<std::io::Error> for VectorError { fn from(e: std::io::Error) -> Self { VectorError::Io(e) } }

fn bad(s: &str) -> VectorError { VectorError::Format(s.into()) }

/// gzip (or no compression) payload.
fn decompress(b: &[u8], comp: u8) -> Result<Vec<u8>, VectorError> {
    match comp {
        1 => Ok(b.to_vec()),
        2 => {
            if b.len() < 18 || b[0] != 0x1f || b[1] != 0x8b || b[2] != 8 { return Err(bad("not gzip")); }
            let flags = b[3];
            let mut i = 10;
            if flags & 4 != 0 { let n = u16::from_le_bytes([b[i], b[i + 1]]) as usize; i += 2 + n; }
            if flags & 8 != 0 { while i < b.len() && b[i] != 0 { i += 1; } i += 1; }
            if flags & 16 != 0 { while i < b.len() && b[i] != 0 { i += 1; } i += 1; }
            if flags & 2 != 0 { i += 2; }
            if i >= b.len() { return Err(bad("truncated gzip")); }
            miniz_oxide::inflate::decompress_to_vec(&b[i..]).map_err(|e| VectorError::Format(format!("inflate: {e:?}")))
        }
        c => Err(VectorError::Format(format!("compression {c} not supported"))),
    }
}

fn varint(b: &[u8], i: &mut usize) -> Result<u64, VectorError> {
    let (mut r, mut s) = (0u64, 0u32);
    loop {
        let c = *b.get(*i).ok_or_else(|| bad("truncated varint"))?;
        *i += 1;
        r |= u64::from(c & 0x7f) << s;
        if c < 0x80 { return Ok(r); }
        s += 7;
        if s > 63 { return Err(bad("varint too long")); }
    }
}

/// Hilbert tile id of PMTiles v3.
pub fn tile_id(z: u8, x: u32, y: u32) -> u64 {
    let mut acc: u64 = 0;
    for i in 0..z { acc += 1u64 << (2 * i); }
    let n: u64 = 1 << z;
    let (mut x, mut y) = (u64::from(x), u64::from(y));
    let mut d: u64 = 0;
    let mut s = n / 2;
    while s > 0 {
        let rx = u64::from(x & s > 0);
        let ry = u64::from(y & s > 0);
        d += s * s * ((3 * rx) ^ ry);
        if ry == 0 {
            if rx == 1 { x = s - 1 - x; y = s - 1 - y; }
            std::mem::swap(&mut x, &mut y);
        }
        s /= 2;
    }
    acc + d
}

/// Directory entry: first tile id, run length (0 = leaf directory), length, offset.
type Entry = (u64, u64, u64, u64);

/// An open PMTiles v3 archive.
pub struct PmTiles {
    f: File,
    root: (u64, u64),
    leaf_off: u64,
    data_off: u64,
    icomp: u8,
    tcomp: u8,
    pub min_zoom: u8,
    pub max_zoom: u8,
    dirs: BTreeMap<(u64, u64), Vec<Entry>>,
}

impl PmTiles {
    pub fn open(p: impl AsRef<Path>) -> Result<PmTiles, VectorError> {
        let mut f = File::open(p.as_ref())?;
        let mut h = [0u8; 127];
        f.read_exact(&mut h)?;
        if &h[..7] != b"PMTiles" || h[7] != 3 { return Err(bad("not a PMTiles v3 archive")); }
        let q = |i: usize| u64::from_le_bytes(h[i..i + 8].try_into().unwrap_or([0; 8]));
        if h[99] != 1 { return Err(bad("tiles are not vector tiles")); }
        Ok(PmTiles { root: (q(8), q(16)), leaf_off: q(40), data_off: q(56), icomp: h[97], tcomp: h[98], min_zoom: h[100], max_zoom: h[101], f, dirs: BTreeMap::new() })
    }

    fn read(&mut self, off: u64, n: u64) -> Result<Vec<u8>, VectorError> {
        self.f.seek(SeekFrom::Start(off))?;
        let mut v = vec![0u8; n as usize];
        self.f.read_exact(&mut v)?;
        Ok(v)
    }

    fn directory(&mut self, off: u64, n: u64) -> Result<Vec<Entry>, VectorError> {
        if let Some(d) = self.dirs.get(&(off, n)) { return Ok(d.clone()); }
        let b = decompress(&self.read(off, n)?, self.icomp)?;
        let mut i = 0;
        let cnt = varint(&b, &mut i)? as usize;
        let mut e: Vec<Entry> = vec![(0, 0, 0, 0); cnt];
        let mut last = 0;
        for x in e.iter_mut() { last += varint(&b, &mut i)?; x.0 = last; }
        for x in e.iter_mut() { x.1 = varint(&b, &mut i)?; }
        for x in e.iter_mut() { x.2 = varint(&b, &mut i)?; }
        for j in 0..cnt {
            let v = varint(&b, &mut i)?;
            e[j].3 = if v == 0 && j > 0 { e[j - 1].3 + e[j - 1].2 } else { v.wrapping_sub(1) };
        }
        // Keep the cache bounded: leaf directories are many on a large archive.
        if self.dirs.len() > 4096 { self.dirs.clear(); }
        self.dirs.insert((off, n), e.clone());
        Ok(e)
    }

    /// Decompressed tile, or None when the archive has no such tile.
    pub fn tile(&mut self, z: u8, x: u32, y: u32) -> Result<Option<Vec<u8>>, VectorError> {
        let id = tile_id(z, x, y);
        let (mut off, mut n) = self.root;
        for _ in 0..4 {
            let d = self.directory(off, n)?;
            let k = d.partition_point(|e| e.0 <= id);
            if k == 0 { return Ok(None); }
            let e = d[k - 1];
            if e.1 > 0 {
                if id < e.0 + e.1 { return Ok(Some(decompress(&self.read(self.data_off + e.3, e.2)?, self.tcomp)?)); }
                return Ok(None);
            }
            off = self.leaf_off + e.3;
            n = e.2;
        }
        Ok(None)
    }
}

/// A tag value of a vector tile.
#[derive(Clone, Debug, PartialEq)]
pub enum Tag { Str(String), Num(f64), Bool(bool) }

impl Tag {
    pub fn as_str(&self) -> Option<&str> { if let Tag::Str(s) = self { Some(s) } else { None } }
    pub fn truthy(&self) -> bool { matches!(self, Tag::Bool(true)) || matches!(self, Tag::Num(v) if *v != 0.0) }
}

/// A line feature: tags and polylines in tile coordinates (0..extent).
#[derive(Clone, Debug)]
pub struct Line { pub tags: BTreeMap<String, Tag>, pub parts: Vec<Vec<(i32, i32)>> }

/// One protocol buffer field: number, varint value (or wire type), bytes.
type Field<'a> = (u32, u64, &'a [u8]);

/// Protocol buffer fields of a message.
fn fields(b: &[u8]) -> Result<Vec<Field<'_>>, VectorError> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let k = varint(b, &mut i)?;
        let (f, t) = ((k >> 3) as u32, k & 7);
        match t {
            0 => { let v = varint(b, &mut i)?; out.push((f, v, &b[0..0])); }
            1 => { if i + 8 > b.len() { return Err(bad("truncated")); } out.push((f, 1, &b[i..i + 8])); i += 8; }
            2 => {
                let n = varint(b, &mut i)? as usize;
                if i + n > b.len() { return Err(bad("truncated")); }
                out.push((f, 2, &b[i..i + n]));
                i += n;
            }
            5 => { if i + 4 > b.len() { return Err(bad("truncated")); } out.push((f, 5, &b[i..i + 4])); i += 4; }
            _ => return Err(bad("unknown wire type")),
        }
    }
    Ok(out)
}

fn tag_value(b: &[u8]) -> Result<Tag, VectorError> {
    for (f, v, bytes) in fields(b)? {
        return Ok(match f {
            1 => Tag::Str(String::from_utf8_lossy(bytes).into_owned()),
            2 => Tag::Num(f64::from(f32::from_le_bytes(bytes.try_into().map_err(|_| bad("float"))?))),
            3 => Tag::Num(f64::from_le_bytes(bytes.try_into().map_err(|_| bad("double"))?)),
            4 | 5 => Tag::Num(v as f64),
            6 => Tag::Num(((v >> 1) as i64 ^ -((v & 1) as i64)) as f64),
            7 => Tag::Bool(v != 0),
            _ => continue,
        });
    }
    Ok(Tag::Str(String::new()))
}

fn packed(b: &[u8]) -> Result<Vec<u64>, VectorError> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() { out.push(varint(b, &mut i)?); }
    Ok(out)
}

fn zigzag(v: u64) -> i32 { ((v >> 1) as i64 ^ -((v & 1) as i64)) as i32 }

/// Line features of layer `name` of a decoded tile, and the layer extent.
pub fn lines(tile: &[u8], name: &str) -> Result<(Vec<Line>, u32), VectorError> {
    for (f, _, layer) in fields(tile)? {
        if f != 3 { continue; }
        let lf = fields(layer)?;
        if !lf.iter().any(|(f, _, b)| *f == 1 && *b == name.as_bytes()) { continue; }
        let mut keys = Vec::new();
        let mut vals = Vec::new();
        let mut extent = 4096u32;
        for (f, v, b) in &lf {
            match f {
                3 => keys.push(String::from_utf8_lossy(b).into_owned()),
                4 => vals.push(tag_value(b)?),
                5 => extent = *v as u32,
                _ => {}
            }
        }
        let mut out = Vec::new();
        for (f, _, feat) in &lf {
            if *f != 2 { continue; }
            let (mut tags, mut gtype, mut geom) = (BTreeMap::new(), 0u64, Vec::new());
            for (g, v, b) in fields(feat)? {
                match g {
                    2 => {
                        let p = packed(b)?;
                        for kv in p.chunks(2) {
                            if let (Some(k), Some(val)) = (keys.get(kv[0] as usize), kv.get(1).and_then(|j| vals.get(*j as usize))) {
                                tags.insert(k.clone(), val.clone());
                            }
                        }
                    }
                    3 => gtype = v,
                    4 => geom = packed(b)?,
                    _ => {}
                }
            }
            if gtype != 2 { continue; }
            let (mut parts, mut x, mut y, mut i) = (Vec::<Vec<(i32, i32)>>::new(), 0i32, 0i32, 0usize);
            while i < geom.len() {
                let (cmd, cnt) = (geom[i] & 7, geom[i] >> 3);
                i += 1;
                for _ in 0..cnt {
                    if cmd == 1 || cmd == 2 {
                        if i + 1 >= geom.len() { break; }
                        x += zigzag(geom[i]);
                        y += zigzag(geom[i + 1]);
                        i += 2;
                        if cmd == 1 { parts.push(vec![(x, y)]); } else if let Some(p) = parts.last_mut() { p.push((x, y)); }
                    }
                }
            }
            out.push(Line { tags, parts });
        }
        return Ok((out, extent));
    }
    Ok((Vec::new(), 4096))
}

/// Tile containing (lon, lat) in degrees at zoom z (Web Mercator).
pub fn tile_of(lon: f64, lat: f64, z: u8) -> (u32, u32) {
    let n = f64::from(1u32 << z);
    let x = ((lon + 180.0) / 360.0 * n).floor();
    let lr = lat.to_radians();
    let y = ((1.0 - storm_core::math::asinh(storm_core::math::tan(lr)) / storm_core::math::PI) / 2.0 * n).floor();
    (x.clamp(0.0, n - 1.0) as u32, y.clamp(0.0, n - 1.0) as u32)
}

/// (lon, lat) in degrees of a point given in world pixel units at zoom z with `extent` per tile.
pub fn world_to_lonlat(wx: f64, wy: f64, z: u8, extent: u32) -> (f64, f64) {
    let n = f64::from(1u32 << z) * f64::from(extent);
    let lon = wx / n * 360.0 - 180.0;
    let lat = storm_core::math::atan(storm_core::math::sinh(storm_core::math::PI * (1.0 - 2.0 * wy / n))) * 180.0 / storm_core::math::PI;
    (lon, lat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hilbert_ids() {
        assert_eq!(tile_id(0, 0, 0), 0);
        assert_eq!(tile_id(1, 0, 0), 1);
        assert_eq!(tile_id(1, 0, 1), 2);
        assert_eq!(tile_id(1, 1, 1), 3);
        assert_eq!(tile_id(1, 1, 0), 4);
        assert_eq!(tile_id(2, 0, 0), 5);
    }

    #[test]
    fn tile_round_trip() {
        let (x, y) = tile_of(22.93, 54.10, 14);
        assert_eq!((x, y), (9235, 5252));
        let (lon, lat) = world_to_lonlat((f64::from(x) + 0.5) * 4096.0, (f64::from(y) + 0.5) * 4096.0, 14, 4096);
        assert!((lon - 22.93).abs() < 0.03 && (lat - 54.10).abs() < 0.02);
    }

    #[test]
    fn decode_handmade_tile() {
        // One layer "roads", extent 4096, one line feature kind=track from (1,1) to (3,2).
        fn v(n: u64, out: &mut Vec<u8>) { let mut n = n; loop { let b = (n & 0x7f) as u8; n >>= 7; if n == 0 { out.push(b); break; } out.push(b | 0x80); } }
        fn ld(f: u32, b: &[u8], out: &mut Vec<u8>) { v(u64::from(f << 3 | 2), out); v(b.len() as u64, out); out.extend_from_slice(b); }
        let mut val = Vec::new(); ld(1, b"track", &mut val);
        let mut feat = Vec::new();
        ld(2, &[0, 0], &mut feat);
        v(3 << 3, &mut feat); v(2, &mut feat);
        let mut g = Vec::new(); for x in [9u64, 2, 2, 10, 4, 2] { v(x, &mut g); }
        ld(4, &g, &mut feat);
        let mut layer = Vec::new();
        ld(1, b"roads", &mut layer); ld(2, &feat, &mut layer); ld(3, b"kind_detail", &mut layer); ld(4, &val, &mut layer);
        v(5 << 3, &mut layer); v(4096, &mut layer);
        let mut tile = Vec::new(); ld(3, &layer, &mut tile);
        let (ls, ext) = lines(&tile, "roads").unwrap();
        assert_eq!(ext, 4096);
        assert_eq!(ls.len(), 1);
        assert_eq!(ls[0].tags["kind_detail"].as_str(), Some("track"));
        assert_eq!(ls[0].parts, vec![vec![(1, 1), (3, 2)]]);
    }
}
