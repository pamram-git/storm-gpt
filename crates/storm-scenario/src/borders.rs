//! Country borders for the geopolitics (lot P12.1): Natural Earth 1:10m Admin 0 countries
//! (public domain, de facto view), compiled by `tools/geo/build_borders.py` and built into the
//! executables.

use std::collections::BTreeMap;
use std::sync::OnceLock;

static DATA: &[u8] = include_bytes!("../../../data/geo/borders-ne10m.bin");
const FORMAT: u32 = 1;
/// Units of the stored coordinates (degree).
const UNIT: f64 = 1e-4;

/// Rings of a country: longitudes and latitudes in degrees.
pub type Rings = Vec<Vec<[f64; 2]>>;

/// Every country by ISO 3166-1 alpha-2 code, decoded once.
pub fn countries() -> &'static BTreeMap<String, Rings> {
    static C: OnceLock<BTreeMap<String, Rings>> = OnceLock::new();
    C.get_or_init(|| decode(DATA).expect("built-in borders are valid"))
}

fn decode(b: &[u8]) -> Result<BTreeMap<String, Rings>, String> {
    if b.len() < 12 || &b[..8] != b"STORMBRD" { return Err("not a border file".into()); }
    let f = u32::from_le_bytes([b[8], b[9], b[10], b[11]]);
    if f != FORMAT { return Err(format!("border file format {f}, expected {FORMAT}")); }
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&b[12..]).map_err(|e| format!("borders: {e:?}"))?;
    let mut pos = 0usize;
    let u32_at = |pos: &mut usize| -> Result<u32, String> {
        let s = raw.get(*pos..*pos + 4).ok_or("borders: truncated")?;
        *pos += 4;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    };
    let varint = |pos: &mut usize| -> Result<i64, String> {
        let (mut n, mut shift) = (0u64, 0u32);
        loop {
            let byte = *raw.get(*pos).ok_or("borders: truncated")?;
            *pos += 1;
            n |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 { break; }
            shift += 7;
        }
        Ok((n >> 1) as i64 ^ -((n & 1) as i64))
    };
    let mut out = BTreeMap::new();
    for _ in 0..u32_at(&mut pos)? {
        let code = String::from_utf8(raw.get(pos..pos + 2).ok_or("borders: truncated")?.to_vec()).map_err(|e| e.to_string())?;
        pos += 2;
        let mut rings = Vec::new();
        for _ in 0..u32_at(&mut pos)? {
            let n = u32_at(&mut pos)?;
            let (mut x, mut y) = (0i64, 0i64);
            let mut ring = Vec::with_capacity(n as usize);
            for _ in 0..n {
                x += varint(&mut pos)?;
                y += varint(&mut pos)?;
                ring.push([x as f64 * UNIT, y as f64 * UNIT]);
            }
            rings.push(ring);
        }
        out.insert(code, rings);
    }
    Ok(out)
}

/// A ring clipped to a box (west, south, east, north, degrees), Sutherland–Hodgman: inside the
/// box, the clipped ring surrounds exactly the points the ring surrounds.
pub fn clip(ring: &[[f64; 2]], b: [f64; 4]) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = ring.to_vec();
    // Each edge of the box: inside test and intersection with the segment.
    for edge in 0..4 {
        if pts.is_empty() { break; }
        let inside = |p: [f64; 2]| match edge { 0 => p[0] >= b[0], 1 => p[1] >= b[1], 2 => p[0] <= b[2], _ => p[1] <= b[3] };
        let cut = |p: [f64; 2], q: [f64; 2]| -> [f64; 2] {
            match edge {
                0 | 2 => { let x = if edge == 0 { b[0] } else { b[2] }; [x, p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0])] }
                _ => { let y = if edge == 1 { b[1] } else { b[3] }; [p[0] + (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]), y] }
            }
        };
        let mut next = Vec::with_capacity(pts.len());
        let mut prev = *pts.last().expect("not empty");
        for &cur in &pts {
            match (inside(cur), inside(prev)) {
                (true, true) => next.push(cur),
                (true, false) => { next.push(cut(prev, cur)); next.push(cur); }
                (false, true) => next.push(cut(prev, cur)),
                (false, false) => {}
            }
            prev = cur;
        }
        pts = next;
    }
    if pts.len() < 3 { Vec::new() } else { pts }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(rings: &Rings, lon: f64, lat: f64) -> bool {
        rings.iter().filter(|r| {
            let mut c = false;
            let mut j = r.len() - 1;
            for i in 0..r.len() {
                let ([x1, y1], [x2, y2]) = (r[i], r[j]);
                if (y1 > lat) != (y2 > lat) && lon < (x2 - x1) * (lat - y1) / (y2 - y1) + x1 { c = !c; }
                j = i;
            }
            c
        }).count() % 2 == 1
    }

    #[test]
    fn built_in_borders_place_known_cities() {
        let c = countries();
        assert!(c.len() > 200);
        assert!(inside(&c["RU"], 20.51, 54.71), "Kaliningrad is Russian");
        assert!(inside(&c["PL"], 21.01, 52.23), "Warsaw is Polish");
        assert!(inside(&c["LT"], 25.28, 54.69), "Vilnius is Lithuanian");
        assert!(!inside(&c["PL"], 20.51, 54.71));
        assert!(!inside(&c["SE"], 19.0, 56.0), "open sea");
        assert!(inside(&c["SE"], 18.5, 57.5), "Gotland");
    }

    #[test]
    fn clipping_keeps_the_points_inside_the_box() {
        let c = countries();
        let b = [19.0, 53.0, 24.0, 56.0];
        let clipped: Rings = c["RU"].iter().map(|r| clip(r, b)).filter(|r| !r.is_empty()).collect();
        assert!(inside(&clipped, 20.51, 54.71));
        assert!(!inside(&clipped, 21.01, 53.5));
        assert!(clipped.iter().flatten().all(|p| p[0] >= b[0] - 1e-9 && p[0] <= b[2] + 1e-9 && p[1] >= b[1] - 1e-9 && p[1] <= b[3] + 1e-9));
    }
}
