//! Road network of a theatre (lot P6.2): extraction from the Protomaps vector basemap and the
//! `roads.bin` file read by the engine.
//!
//! Extraction, run once on the PC that holds the basemap:
//! 1. every zoom-14 tile of the area is decoded; road lines of the kept classes
//!    (`storm_core::roads::RoadClass`) are clipped to the tile square, so that neighbouring
//!    tiles meet exactly on their common edge;
//! 2. vertices become nodes keyed by their world position (about 0.35 m at 55°N); nodes on a
//!    tile edge less than 2 m apart are merged (each tile rounds its own clip point);
//! 3. chains of nodes of degree 2 with the same class and bridge flag become one section,
//!    simplified (Douglas–Peucker, 5 m).
//!
//! File: magic `STRD`, format number, then the `RoadData` in bincode compressed by LZ4.

use crate::vector::{self, PmTiles, VectorError};
use std::collections::BTreeMap;
use std::path::Path;
use storm_core::roads::{RoadClass, RoadData, Section};

const MAGIC: &[u8; 4] = b"STRD";
const FORMAT: u32 = 1;
/// Zoom of the extraction: the finest zoom of the theatre basemap.
pub const ZOOM: u8 = 14;
/// Tolerance of the simplification, in world units of zoom 14 with 4096 per tile (0.35 m at 55°N).
const SIMPLIFY: f64 = 14.0;
/// Nodes on a tile edge merged when closer than this along the edge (world units, about 2 m).
const EDGE_SNAP: i64 = 6;

/// Class of a Protomaps road feature and its bridge flag, or None for a road not kept.
pub fn classify(tags: &BTreeMap<String, vector::Tag>) -> Option<(RoadClass, bool)> {
    let d = tags.get("kind_detail").and_then(|t| t.as_str())?;
    let c = match d {
        "motorway" | "motorway_link" => RoadClass::Motorway,
        "trunk" | "trunk_link" => RoadClass::Trunk,
        "primary" | "primary_link" => RoadClass::Primary,
        "secondary" | "secondary_link" => RoadClass::Secondary,
        "tertiary" | "tertiary_link" => RoadClass::Tertiary,
        "unclassified" => RoadClass::Minor,
        "track" => RoadClass::Track,
        _ => return None,
    };
    Some((c, tags.get("is_bridge").is_some_and(|t| t.truthy())))
}

/// Clip a polyline (world units) to the square [x0, x1] × [y0, y1]; returns the pieces inside.
fn clip(line: &[(f64, f64)], x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Vec<(f64, f64)>> {
    let mut out: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut cur: Vec<(f64, f64)> = Vec::new();
    for w in line.windows(2) {
        let (p, q) = (w[0], w[1]);
        // Liang–Barsky.
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        let mut inside = true;
        for (pp, qq) in [(-dx, p.0 - x0), (dx, x1 - p.0), (-dy, p.1 - y0), (dy, y1 - p.1)] {
            if pp == 0.0 { if qq < 0.0 { inside = false; break; } continue; }
            let r = qq / pp;
            if pp < 0.0 {
                if r > t1 { inside = false; break; }
                t0 = t0.max(r);
            } else {
                if r < t0 { inside = false; break; }
                t1 = t1.min(r);
            }
        }
        if !inside { if cur.len() >= 2 { out.push(std::mem::take(&mut cur)); } cur.clear(); continue; }
        let a = (p.0 + t0 * dx, p.1 + t0 * dy);
        let b = (p.0 + t1 * dx, p.1 + t1 * dy);
        if cur.last() != Some(&a) { if cur.len() >= 2 { out.push(std::mem::take(&mut cur)); } cur.clear(); cur.push(a); }
        cur.push(b);
        if t1 < 1.0 { if cur.len() >= 2 { out.push(std::mem::take(&mut cur)); } cur.clear(); }
    }
    if cur.len() >= 2 { out.push(cur); }
    out
}

fn find(p: &mut [u32], mut x: u32) -> u32 {
    while p[x as usize] != x { p[x as usize] = p[p[x as usize] as usize]; x = p[x as usize]; }
    x
}

/// Douglas–Peucker on world units; keeps the ends.
fn simplify(pts: &[(i64, i64)], tol: f64) -> Vec<(i64, i64)> {
    if pts.len() <= 2 { return pts.to_vec(); }
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    keep[pts.len() - 1] = true;
    let mut stack = vec![(0usize, pts.len() - 1)];
    while let Some((i, j)) = stack.pop() {
        if j <= i + 1 { continue; }
        let (a, b) = (pts[i], pts[j]);
        let (vx, vy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
        let l = storm_core::math::sqrt(vx * vx + vy * vy);
        let (mut best, mut k) = (-1.0, i);
        for (m, p) in pts.iter().enumerate().take(j).skip(i + 1) {
            let (wx, wy) = ((p.0 - a.0) as f64, (p.1 - a.1) as f64);
            let d = if l > 0.0 { (wx * vy - wy * vx).abs() / l } else { storm_core::math::sqrt(wx * wx + wy * wy) };
            if d > best { best = d; k = m; }
        }
        if best > tol { keep[k] = true; stack.push((i, k)); stack.push((k, j)); }
    }
    pts.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}

/// Edge between two world positions, with its class and bridge flag.
type RawEdge = ((i64, i64), (i64, i64), RoadClass, bool);

/// Extraction statistics.
#[derive(Debug, Default, Clone)]
pub struct Stats { pub tiles: usize, pub lines: usize, pub vertices: usize, pub merged: usize, pub nodes: usize, pub sections: usize, pub points: usize, pub bridges: usize, pub by_class: BTreeMap<RoadClass, (usize, f64)> }

/// Road network of the area (degrees) from a Protomaps archive. `progress` is called every row of tiles.
pub fn extract(pm: &mut PmTiles, lon0: f64, lat0: f64, lon1: f64, lat1: f64, mut progress: impl FnMut(u32, u32)) -> Result<(RoadData, Stats), VectorError> {
    let z = ZOOM.min(pm.max_zoom);
    let (xa, ya) = vector::tile_of(lon0, lat1, z);
    let (xb, yb) = vector::tile_of(lon1, lat0, z);
    let mut st = Stats::default();
    // Raw edges between world positions, with class and bridge.
    let mut raw: Vec<RawEdge> = Vec::new();
    let mut extent = 4096i64;
    for y in ya..=yb {
        progress(y - ya, yb - ya + 1);
        for x in xa..=xb {
            let Some(t) = pm.tile(z, x, y)? else { continue };
            st.tiles += 1;
            let (ls, e) = vector::lines(&t, "roads")?;
            extent = i64::from(e);
            let (ox, oy) = (f64::from(x) * f64::from(e), f64::from(y) * f64::from(e));
            for l in ls {
                let Some((class, bridge)) = classify(&l.tags) else { continue };
                st.lines += 1;
                for part in &l.parts {
                    let w: Vec<(f64, f64)> = part.iter().map(|&(px, py)| (ox + f64::from(px), oy + f64::from(py))).collect();
                    for piece in clip(&w, ox, oy, ox + f64::from(e), oy + f64::from(e)) {
                        let q: Vec<(i64, i64)> = piece.iter().map(|p| (p.0.round() as i64, p.1.round() as i64)).collect();
                        for s in q.windows(2) { if s[0] != s[1] { raw.push((s[0], s[1], class, bridge)); } }
                    }
                }
            }
        }
    }
    // Nodes: sorted unique positions.
    let mut keys: Vec<(i64, i64)> = raw.iter().flat_map(|r| [r.0, r.1]).collect();
    keys.sort_unstable();
    keys.dedup();
    st.vertices = keys.len();
    let id = |k: &(i64, i64)| keys.binary_search(k).unwrap_or(0) as u32;
    let mut parent: Vec<u32> = (0..keys.len() as u32).collect();
    // Merge nodes on tile edges: same edge line, close along it.
    let mut on_v: BTreeMap<i64, Vec<(i64, u32)>> = BTreeMap::new();
    let mut on_h: BTreeMap<i64, Vec<(i64, u32)>> = BTreeMap::new();
    for (i, k) in keys.iter().enumerate() {
        if k.0 % extent == 0 { on_v.entry(k.0).or_default().push((k.1, i as u32)); }
        if k.1 % extent == 0 { on_h.entry(k.1).or_default().push((k.0, i as u32)); }
    }
    for list in on_v.values_mut().chain(on_h.values_mut()) {
        list.sort_unstable();
        for w in list.windows(2) {
            if w[1].0 - w[0].0 <= EDGE_SNAP {
                let (a, b) = (find(&mut parent, w[0].1), find(&mut parent, w[1].1));
                if a != b { parent[a.max(b) as usize] = a.min(b); st.merged += 1; }
            }
        }
    }
    // Edges between merged nodes, without loops and duplicates.
    let mut edges: Vec<(u32, u32, RoadClass, bool)> = raw.iter().filter_map(|r| {
        let (a, b) = (find(&mut parent, id(&r.0)), find(&mut parent, id(&r.1)));
        (a != b).then(|| (a.min(b), a.max(b), r.2, r.3))
    }).collect();
    drop(raw);
    edges.sort_unstable();
    edges.dedup_by(|x, y| x.0 == y.0 && x.1 == y.1);
    // Adjacency.
    let n = keys.len();
    let mut deg = vec![0u32; n];
    for e in &edges { deg[e.0 as usize] += 1; deg[e.1 as usize] += 1; }
    let mut start = vec![0usize; n + 1];
    for i in 0..n { start[i + 1] = start[i] + deg[i] as usize; }
    let mut fill = start.clone();
    let mut adj = vec![0u32; start[n]];
    for (k, e) in edges.iter().enumerate() {
        adj[fill[e.0 as usize]] = k as u32; fill[e.0 as usize] += 1;
        adj[fill[e.1 as usize]] = k as u32; fill[e.1 as usize] += 1;
    }
    // Junctions: degree other than 2, or a change of class or bridge at the node.
    let junction = |i: usize| -> bool {
        if deg[i] != 2 { return deg[i] > 0; }
        let (a, b) = (edges[adj[start[i]] as usize], edges[adj[start[i] + 1] as usize]);
        a.2 != b.2 || a.3 != b.3
    };
    let mut jid: Vec<u32> = vec![u32::MAX; n];
    let mut data = RoadData::default();
    let to_ud = |k: (i64, i64)| {
        let (lon, lat) = vector::world_to_lonlat(k.0 as f64, k.1 as f64, z, extent as u32);
        ((lat * 1e6).round() as i32, (lon * 1e6).round() as i32)
    };
    let jnode = |i: usize, data: &mut RoadData, jid: &mut Vec<u32>| -> u32 {
        if jid[i] == u32::MAX { jid[i] = data.nodes.len() as u32; data.nodes.push(to_ud(keys[i])); }
        jid[i]
    };
    let mut used = vec![false; edges.len()];
    let walk = |s0: usize, e0: u32, data: &mut RoadData, jid: &mut Vec<u32>, used: &mut Vec<bool>, force_end: Option<usize>| {
        let (class, bridge) = (edges[e0 as usize].2, edges[e0 as usize].3);
        let mut chain = vec![keys[s0]];
        let (mut cur, mut e) = (s0, e0);
        loop {
            used[e as usize] = true;
            let ed = edges[e as usize];
            let next = if ed.0 as usize == cur { ed.1 as usize } else { ed.0 as usize };
            chain.push(keys[next]);
            cur = next;
            if junction(cur) || Some(cur) == force_end { break; }
            // Degree 2, same class: continue on the other edge.
            let (x, y) = (adj[start[cur]], adj[start[cur] + 1]);
            let ne = if x == e { y } else { x };
            if used[ne as usize] { break; }
            e = ne;
        }
        let a = jnode(s0, data, jid);
        let b = jnode(cur, data, jid);
        let simp = simplify(&chain, SIMPLIFY);
        let p0 = data.points.len() as u32;
        for k in &simp[1..simp.len() - 1] { data.points.push(to_ud(*k)); }
        data.sections.push(Section { a, b, class, bridge, pts: (p0, data.points.len() as u32) });
    };
    for i in 0..n {
        if !junction(i) { continue; }
        for &e in &adj[start[i]..start[i + 1]] {
            if !used[e as usize] { walk(i, e, &mut data, &mut jid, &mut used, None); }
        }
    }
    // Rings with no junction (a roundabout of one class): cut at their first node.
    for i in 0..n {
        if deg[i] == 2 && !used[adj[start[i]] as usize] { walk(i, adj[start[i]], &mut data, &mut jid, &mut used, Some(i)); }
    }
    st.nodes = data.nodes.len();
    st.sections = data.sections.len();
    st.points = data.points.len();
    let net = storm_core::roads::RoadNet::new(data);
    for (i, s) in net.data.sections.iter().enumerate() {
        let e = st.by_class.entry(s.class).or_default();
        e.0 += 1;
        e.1 += net.len[i];
        if s.bridge { st.bridges += 1; }
    }
    Ok((net.data, st))
}

#[derive(Debug)]
pub enum RoadsError { Io(std::io::Error), Format(String) }
impl std::fmt::Display for RoadsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { RoadsError::Io(e) => write!(f, "roads: {e}"), RoadsError::Format(s) => write!(f, "roads: {s}") }
    }
}
impl std::error::Error for RoadsError {}

pub fn save(d: &RoadData, path: impl AsRef<Path>) -> Result<(), RoadsError> {
    let raw = bincode::serialize(d).map_err(|e| RoadsError::Format(e.to_string()))?;
    let mut out = Vec::with_capacity(raw.len() / 3);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    std::fs::write(path, out).map_err(RoadsError::Io)
}

pub fn load(path: impl AsRef<Path>) -> Result<RoadData, RoadsError> {
    let b = std::fs::read(path).map_err(RoadsError::Io)?;
    if b.len() < 8 || &b[..4] != MAGIC { return Err(RoadsError::Format("not a STORM road file".into())); }
    let f = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
    if f != FORMAT { return Err(RoadsError::Format(format!("road file format {f}, expected {FORMAT}"))); }
    let raw = lz4_flex::decompress_size_prepended(&b[8..]).map_err(|e| RoadsError::Format(e.to_string()))?;
    bincode::deserialize(&raw).map_err(|e| RoadsError::Format(e.to_string()))
}

/// Road networks of a theatre folder (lot P10.114): `roads/roads.bin` first (the Baltic, whose
/// sections keep their numbers), then every other `roads/*.bin` in name order (one per theatre,
/// `mer-noire.bin` for the Black Sea), joined into one network. `None` when there is none.
pub fn load_dir(root: impl AsRef<Path>) -> Result<Option<RoadData>, RoadsError> {
    let dir = root.as_ref().join("roads");
    let Ok(rd) = std::fs::read_dir(&dir) else { return Ok(None) };
    let mut files: Vec<std::path::PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "bin")).collect();
    files.sort_by_key(|p| (p.file_name().is_none_or(|n| n != "roads.bin"), p.clone()));
    let mut all: Option<RoadData> = None;
    for f in &files {
        let d = load(f)?;
        match all.as_mut() { Some(a) => a.append(d), None => all = Some(d) }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theatre_networks_join_with_the_baltic_first() {
        let dir = std::env::temp_dir().join(format!("storm-roads-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("roads")).unwrap();
        let sec = |a, b, pts| storm_core::roads::Section { a, b, class: RoadClass::Primary, bridge: false, pts };
        let baltic = RoadData { nodes: vec![(55_000_000, 20_000_000), (55_100_000, 20_000_000)], points: vec![(55_050_000, 20_010_000)], sections: vec![sec(0, 1, (0, 1))] };
        let black = RoadData { nodes: vec![(46_000_000, 30_000_000), (46_100_000, 30_000_000)], points: vec![(46_050_000, 30_010_000)], sections: vec![sec(0, 1, (0, 1))] };
        save(&black, dir.join("roads").join("mer-noire.bin")).unwrap();
        save(&baltic, dir.join("roads").join("roads.bin")).unwrap();
        let all = load_dir(&dir).unwrap().unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(all.nodes.len(), 4);
        assert_eq!(all.sections[0], baltic.sections[0]);
        assert_eq!(all.sections[1], sec(2, 3, (1, 2)));
        assert_eq!(all.nodes[2], (46_000_000, 30_000_000));
    }

    #[test]
    fn clipping_splits_at_the_square() {
        let p = clip(&[(-10.0, 5.0), (5.0, 5.0), (5.0, 20.0)], 0.0, 0.0, 10.0, 10.0);
        assert_eq!(p, vec![vec![(0.0, 5.0), (5.0, 5.0), (5.0, 10.0)]]);
        let q = clip(&[(2.0, 2.0), (12.0, 2.0), (12.0, 8.0), (2.0, 8.0)], 0.0, 0.0, 10.0, 10.0);
        assert_eq!(q, vec![vec![(2.0, 2.0), (10.0, 2.0)], vec![(10.0, 8.0), (2.0, 8.0)]]);
    }

    #[test]
    fn simplification_keeps_corners() {
        let line = vec![(0, 0), (10, 1), (20, 0), (20, 100), (21, 200)];
        assert_eq!(simplify(&line, 14.0), vec![(0, 0), (20, 0), (21, 200)]);
    }

    #[test]
    fn file_round_trip() {
        let d = RoadData { nodes: vec![(54_000_000, 23_000_000), (54_010_000, 23_000_000)], points: vec![(54_005_000, 23_000_100)],
            sections: vec![Section { a: 0, b: 1, class: RoadClass::Track, bridge: true, pts: (0, 1) }] };
        let p = std::env::temp_dir().join("storm-roads-test.bin");
        save(&d, &p).unwrap();
        assert_eq!(load(&p).unwrap(), d);
        let _ = std::fs::remove_file(p);
    }
}
