//! Road network and route finding for ground vehicles (lot P6.2, decision 6a).
//!
//! The network is a graph of junctions joined by road sections. Positions are kept in integer
//! microdegrees (about 0.1 m), so a network loads the same on every platform. Lengths are
//! computed once at load with the deterministic math of `crate::math`.
//!
//! A route goes off road from the start to the nearest road section, along the roads by the
//! fastest path (A*, ties broken by junction number), then off road to the goal. It is used only
//! when it saves time over driving straight across country. Destroyed bridges are skipped.

use crate::math::{self, PI};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

/// Road classes kept for the engine: OSM primary to tertiary roads, unclassified roads and tracks
/// (decision 6a), motorways and trunk roads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RoadClass { Motorway, Trunk, Primary, Secondary, Tertiary, Minor, Track }

impl RoadClass {
    /// Share of the vehicle's road speed kept on this class (tracked, wheeled). Military columns
    /// keep well under civilian limits; minor roads and tracks are narrow, winding or unpaved.
    pub fn factor(self, tracked: bool) -> f64 {
        match self {
            RoadClass::Motorway | RoadClass::Trunk | RoadClass::Primary | RoadClass::Secondary => 1.0,
            RoadClass::Tertiary => 0.9,
            RoadClass::Minor => 0.8,
            RoadClass::Track => if tracked { 0.6 } else { 0.5 },
        }
    }
    /// Estimated load limit (kg) of a bridge of this class (decision of P, 19/11/2026): the
    /// basemap has no bridge loads, so they follow the road. Main roads carry any vehicle;
    /// local roads 50 t, unclassified roads 40 t, tracks 30 t (heavy tanks are kept off).
    pub fn bridge_limit(self) -> Option<f64> {
        match self {
            RoadClass::Motorway | RoadClass::Trunk | RoadClass::Primary | RoadClass::Secondary => None,
            RoadClass::Tertiary => Some(50_000.0),
            RoadClass::Minor => Some(40_000.0),
            RoadClass::Track => Some(30_000.0),
        }
    }
    pub fn code(self) -> u8 { self as u8 }
    pub fn from_code(c: u8) -> Option<RoadClass> {
        use RoadClass::*;
        [Motorway, Trunk, Primary, Secondary, Tertiary, Minor, Track].get(c as usize).copied()
    }
}

/// A road section between two junctions; `pts` is the range of its intermediate points.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Section { pub a: u32, pub b: u32, pub class: RoadClass, pub bridge: bool, pub pts: (u32, u32) }

/// The network as stored on disk (microdegrees).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoadData {
    /// Junctions (lat, lon) in microdegrees.
    pub nodes: Vec<(i32, i32)>,
    /// Intermediate points of the sections, in order from `a` to `b`.
    pub points: Vec<(i32, i32)>,
    pub sections: Vec<Section>,
}

impl RoadData {
    /// Appends the network of another theatre (lot P10.114): its junctions, points and sections
    /// follow those already held, which keep their numbers.
    pub fn append(&mut self, other: RoadData) {
        let (n, p) = (self.nodes.len() as u32, self.points.len() as u32);
        self.nodes.extend(other.nodes);
        self.points.extend(other.points);
        self.sections.extend(other.sections.into_iter().map(|s| Section { a: s.a + n, b: s.b + n, pts: (s.pts.0 + p, s.pts.1 + p), ..s }));
    }
}

/// One point of a route: position (radians), how the leg that ends there is driven, and the
/// road section of that leg (`u32::MAX` off road).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waypoint { pub lat: f64, pub lon: f64, pub road: Option<RoadClass>, pub sec: u32 }

/// Off-road marker of `Waypoint::sec`.
pub const OFF_ROAD: u32 = u32::MAX;

/// Size of the cells of the section index (degrees).
const CELL: f64 = 0.02;
/// Components with fewer junctions are fragments, reached only when nothing else is near.
const MIN_COMPONENT: u32 = 200;
/// Farthest a vehicle drives off road to reach the network (m).
pub const ACCESS_MAX: f64 = 3000.0;
/// Planning factor of cross-country driving (share of road speed) when comparing a road route
/// with a straight one; the vehicle's real off-road speed is set by the terrain as it drives.
pub const OFFROAD_PLAN: f64 = 0.45;

fn rad(p: (i32, i32)) -> (f64, f64) { (f64::from(p.0) * 1e-6 * PI / 180.0, f64::from(p.1) * 1e-6 * PI / 180.0) }

/// Equirectangular distance (m): exact enough for road sections of a few hundred metres and for
/// access distances; deterministic and cheap.
fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    let k = math::cos(0.5 * (a.0 + b.0));
    let dy = b.0 - a.0;
    let dx = (b.1 - a.1) * k;
    6_371_000.0 * math::sqrt(dx * dx + dy * dy)
}

/// The network ready for route finding.
#[derive(Clone, Debug)]
pub struct RoadNet {
    pub data: RoadData,
    /// Length (m) of every section.
    pub len: Vec<f64>,
    /// Sections leaving each junction.
    adj: Vec<Vec<u32>>,
    /// Sections touching each index cell.
    cells: BTreeMap<(i32, i32), Vec<u32>>,
    /// Connected component of each junction and the number of junctions of each component.
    pub comp: Vec<u32>,
    pub comp_size: Vec<u32>,
}

/// A position on a section: section, point on it (rad),
/// distance (m) from `a` and to `b` along the section.
#[derive(Clone, Copy, Debug)]
struct OnRoad { s: u32, at: (f64, f64), from_a: f64, to_b: f64, off: f64, score: f64 }

#[derive(PartialEq)]
struct Item { cost: f64, node: u32 }
impl Eq for Item {}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        // Min-heap on cost, then on junction number: a fixed order whatever the platform.
        o.cost.total_cmp(&self.cost).then(o.node.cmp(&self.node))
    }
}
impl PartialOrd for Item { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }

impl RoadNet {
    pub fn new(data: RoadData) -> RoadNet {
        let mut adj = vec![Vec::new(); data.nodes.len()];
        let mut cells: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
        let mut len = Vec::with_capacity(data.sections.len());
        for (i, s) in data.sections.iter().enumerate() {
            adj[s.a as usize].push(i as u32);
            if s.b != s.a { adj[s.b as usize].push(i as u32); }
            let pts = Self::poly(&data, s);
            let mut l = 0.0;
            let mut seen = BTreeSet::new();
            for w in pts.windows(2) { l += dist(w[0], w[1]); }
            for p in &pts {
                let c = (((p.0 * 180.0 / PI) / CELL).floor() as i32, ((p.1 * 180.0 / PI) / CELL).floor() as i32);
                if seen.insert(c) { cells.entry(c).or_default().push(i as u32); }
            }
            len.push(l);
        }
        // Connected components (union-find, smallest junction number as representative).
        let n = data.nodes.len();
        let mut p: Vec<u32> = (0..n as u32).collect();
        fn find(p: &mut [u32], mut x: u32) -> u32 { while p[x as usize] != x { p[x as usize] = p[p[x as usize] as usize]; x = p[x as usize]; } x }
        for s in &data.sections {
            let (a, b) = (find(&mut p, s.a), find(&mut p, s.b));
            if a != b { p[a.max(b) as usize] = a.min(b); }
        }
        let mut id = vec![u32::MAX; n];
        let mut comp = vec![0u32; n];
        let mut comp_size: Vec<u32> = Vec::new();
        for (i, c) in comp.iter_mut().enumerate() {
            let r = find(&mut p, i as u32) as usize;
            if id[r] == u32::MAX { id[r] = comp_size.len() as u32; comp_size.push(0); }
            *c = id[r];
            comp_size[id[r] as usize] += 1;
        }
        RoadNet { data, len, adj, cells, comp, comp_size }
    }

    /// Junctions of the component of section `s`.
    fn reach(&self, s: u32) -> u32 { self.comp_size[self.comp[self.data.sections[s as usize].a as usize] as usize] }

    fn poly(d: &RoadData, s: &Section) -> Vec<(f64, f64)> {
        let mut v = Vec::with_capacity((s.pts.1 - s.pts.0) as usize + 2);
        v.push(rad(d.nodes[s.a as usize]));
        for p in &d.points[s.pts.0 as usize..s.pts.1 as usize] { v.push(rad(*p)); }
        v.push(rad(d.nodes[s.b as usize]));
        v
    }

    /// Points of a section in radians, from `a` to `b`.
    pub fn section_points(&self, s: u32) -> Vec<(f64, f64)> { Self::poly(&self.data, &self.data.sections[s as usize]) }

    pub fn is_empty(&self) -> bool { self.data.sections.is_empty() }

    /// Nearest point of the network within `ACCESS_MAX` of (lat, lon) in radians.
    fn nearest(&self, lat: f64, lon: f64, mass: f64, broken: &BTreeSet<u32>) -> Option<OnRoad> {
        let (cy, cx) = (((lat * 180.0 / PI) / CELL).floor() as i32, ((lon * 180.0 / PI) / CELL).floor() as i32);
        // 0.02° is about 2.2 km north-south and 1.3 km east-west at 55°N: 3 cells around cover 3 km.
        let mut best: Option<OnRoad> = None;
        let mut seen = BTreeSet::new();
        for dy in -2..=2 {
            for dx in -3..=3 {
                let Some(list) = self.cells.get(&(cy + dy, cx + dx)) else { continue };
                for &s in list {
                    if !seen.insert(s) || self.blocked(s, mass, broken) { continue; }
                    let pts = self.section_points(s);
                    let k = math::cos(lat);
                    let mut run = 0.0;
                    for w in pts.windows(2) {
                        // Projection on the segment in a local flat frame (metres).
                        let (ax, ay) = ((w[0].1 - lon) * k, w[0].0 - lat);
                        let (bx, by) = ((w[1].1 - lon) * k, w[1].0 - lat);
                        let (vx, vy) = (bx - ax, by - ay);
                        let l2 = vx * vx + vy * vy;
                        let t = if l2 > 0.0 { (-(ax * vx + ay * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                        let (px, py) = (ax + t * vx, ay + t * vy);
                        let off = 6_371_000.0 * math::sqrt(px * px + py * py);
                        let seg_len = dist(w[0], w[1]);
                        // A fragment cut off from the network (a farm track, a car park) is passed over
                        // for a section of the main network in reach.
                        let off_eff = if self.reach(s) < MIN_COMPONENT { off + ACCESS_MAX } else { off };
                        if off <= ACCESS_MAX && best.is_none_or(|b| off_eff < b.score || (off_eff == b.score && s < b.s)) {
                            let at = (w[0].0 + t * (w[1].0 - w[0].0), w[0].1 + t * (w[1].1 - w[0].1));
                            let from_a = run + t * seg_len;
                            best = Some(OnRoad { s, at, from_a, to_b: (self.len[s as usize] - from_a).max(0.0), off, score: off_eff });
                        }
                        run += seg_len;
                    }
                }
            }
        }
        best
    }

    /// Whether a vehicle of `mass` kg (0 = unknown) may not use section `s`: destroyed bridge,
    /// or a bridge too weak for it.
    pub fn blocked(&self, s: u32, mass: f64, broken: &BTreeSet<u32>) -> bool {
        if broken.contains(&s) { return true; }
        let sec = self.data.sections[s as usize];
        sec.bridge && mass > 0.0 && sec.class.bridge_limit().is_some_and(|l| mass > l)
    }

    /// Fastest route from `from` to `to` (radians) for a vehicle of road speed `v` (m/s) and
    /// combat mass `mass` (kg, 0 = unknown), or None when driving straight is as fast or no road
    /// is in reach. `broken`: destroyed bridges.
    pub fn route(&self, from: (f64, f64), to: (f64, f64), v: f64, tracked: bool, mass: f64, broken: &BTreeSet<u32>) -> Option<Vec<Waypoint>> {
        if self.is_empty() || v <= 0.0 { return None; }
        let a = self.nearest(from.0, from.1, mass, broken)?;
        let b = self.nearest(to.0, to.1, mass, broken)?;
        let off_speed = v * OFFROAD_PLAN;
        let speed = |c: RoadClass| v * c.factor(tracked);
        let direct = dist(from, to) / off_speed;
        let secs = &self.data.sections;
        let (sa, sb) = (secs[a.s as usize], secs[b.s as usize]);
        let mut best_cost = f64::INFINITY;
        // Junctions of the best route found so far (empty: along one section only).
        let mut best_path: Option<Vec<u32>> = None;
        if a.s == b.s {
            best_cost = a.off / off_speed + (a.from_a - b.from_a).abs() / speed(sa.class) + b.off / off_speed;
            best_path = Some(Vec::new());
        }
        // A* between junctions, sources: both ends of the start section; targets: both ends of the goal section.
        let ends = [rad(self.data.nodes[sb.a as usize]), rad(self.data.nodes[sb.b as usize])];
        // Admissible heuristic: straight distance to the nearer end of the goal section at full speed.
        let h = |n: u32| { let p = rad(self.data.nodes[n as usize]); dist(p, ends[0]).min(dist(p, ends[1])) / v };
        let mut g: BTreeMap<u32, f64> = BTreeMap::new();
        let mut prev: BTreeMap<u32, (u32, u32)> = BTreeMap::new(); // node -> (previous node, section)
        let mut heap = BinaryHeap::new();
        let start_cost = a.off / off_speed;
        for (n, d) in [(sa.a, a.from_a), (sa.b, a.to_b)] {
            let c = start_cost + d / speed(sa.class);
            if g.get(&n).is_none_or(|&x| c < x) { g.insert(n, c); heap.push(Item { cost: c + h(n), node: n }); }
        }
        let end_extra = |n: u32| -> Option<f64> {
            let d = if n == sb.a { b.from_a } else if n == sb.b { b.to_b } else { return None };
            Some(d / speed(sb.class) + b.off / off_speed)
        };
        let mut settled = BTreeSet::new();
        while let Some(Item { cost, node }) = heap.pop() {
            if cost >= best_cost || settled.len() > 2_000_000 { break; }
            if !settled.insert(node) { continue; }
            let gn = g[&node];
            if let Some(e) = end_extra(node) && gn + e < best_cost {
                best_cost = gn + e;
                let mut path = vec![node];
                let mut n = node;
                while let Some(&(p, _)) = prev.get(&n) { path.push(p); n = p; }
                path.reverse();
                best_path = Some(path);
            }
            for &s in &self.adj[node as usize] {
                if self.blocked(s, mass, broken) { continue; }
                let sec = secs[s as usize];
                let other = if sec.a == node { sec.b } else { sec.a };
                let c = gn + self.len[s as usize] / speed(sec.class);
                if g.get(&other).is_none_or(|&x| c < x) {
                    g.insert(other, c);
                    prev.insert(other, (node, s));
                    heap.push(Item { cost: c + h(other), node: other });
                }
            }
        }
        if best_cost >= direct { return None; }
        let path = best_path?;
        // Waypoints: access point, along the start section to the first junction, the sections
        // between junctions with their points, along the goal section, then the goal.
        let mut w = vec![Waypoint { lat: a.at.0, lon: a.at.1, road: None, sec: OFF_ROAD }];
        let mut add = |s: u32, d0: f64, d1: f64| {
            let class = Some(secs[s as usize].class);
            for p in self.between(s, d0, d1) { w.push(Waypoint { lat: p.0, lon: p.1, road: class, sec: s }); }
        };
        if path.is_empty() {
            add(a.s, a.from_a, b.from_a);
        } else {
            let end = |s: u32, n: u32| if secs[s as usize].a == n { 0.0 } else { self.len[s as usize] };
            add(a.s, a.from_a, end(a.s, path[0]));
            for k in 1..path.len() {
                let (p, s) = prev[&path[k]];
                add(s, end(s, p), end(s, path[k]));
            }
            let last = path[path.len() - 1];
            add(b.s, end(b.s, last), b.from_a);
        }
        w.push(Waypoint { lat: to.0, lon: to.1, road: None, sec: OFF_ROAD });
        // Drop repeated points (a junction ends one leg and starts the next).
        w.dedup_by(|x, y| x.lat == y.lat && x.lon == y.lon);
        Some(w)
    }

    /// Nearest road section within `radius` metres of (lat, lon) in radians, for display: the
    /// section, its class, whether it is a bridge, and the distance (m). Every section counts,
    /// destroyed bridges and cut-off fragments included.
    pub fn nearest_section(&self, lat: f64, lon: f64, radius: f64) -> Option<(u32, f64)> {
        let (cy, cx) = (((lat * 180.0 / PI) / CELL).floor() as i32, ((lon * 180.0 / PI) / CELL).floor() as i32);
        let r = (radius / 1000.0).ceil() as i32 + 1;
        let k = math::cos(lat);
        let mut best: Option<(u32, f64)> = None;
        let mut seen = BTreeSet::new();
        for dy in -r..=r { for dx in -2 * r..=2 * r {
            let Some(list) = self.cells.get(&(cy + dy, cx + dx)) else { continue };
            for &s in list {
                if !seen.insert(s) { continue; }
                let pts = self.section_points(s);
                for w in pts.windows(2) {
                    let (ax, ay) = ((w[0].1 - lon) * k, w[0].0 - lat);
                    let (bx, by) = ((w[1].1 - lon) * k, w[1].0 - lat);
                    let (vx, vy) = (bx - ax, by - ay);
                    let l2 = vx * vx + vy * vy;
                    let t = if l2 > 0.0 { (-(ax * vx + ay * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    let (px, py) = (ax + t * vx, ay + t * vy);
                    let d = 6_371_000.0 * math::sqrt(px * px + py * py);
                    if d <= radius && best.is_none_or(|b| d < b.1 || (d == b.1 && s < b.0)) { best = Some((s, d)); }
                }
            }
        } }
        best
    }

    /// Distance (m) from (lat, lon) in radians to the nearest point of section `s` (its segments).
    pub fn section_distance(&self, s: u32, lat: f64, lon: f64) -> f64 {
        let k = math::cos(lat);
        let pts = self.section_points(s);
        let mut best = f64::INFINITY;
        for w in pts.windows(2) {
            let (ax, ay) = ((w[0].1 - lon) * k, w[0].0 - lat);
            let (bx, by) = ((w[1].1 - lon) * k, w[1].0 - lat);
            let (vx, vy) = (bx - ax, by - ay);
            let l2 = vx * vx + vy * vy;
            let t = if l2 > 0.0 { (-(ax * vx + ay * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let (px, py) = (ax + t * vx, ay + t * vy);
            best = best.min(6_371_000.0 * math::sqrt(px * px + py * py));
        }
        if pts.len() == 1 { best = dist(pts[0], (lat, lon)); }
        best
    }

    /// Registry 26.35: the point of section `s` nearest to (lat, lon), in radians.
    pub fn nearest_point(&self, s: u32, lat: f64, lon: f64) -> (f64, f64) {
        let k = math::cos(lat);
        let pts = self.section_points(s);
        if pts.len() == 1 { return pts[0]; }
        let mut best = (f64::INFINITY, (lat, lon));
        for w in pts.windows(2) {
            let (ax, ay) = ((w[0].1 - lon) * k, w[0].0 - lat);
            let (bx, by) = ((w[1].1 - lon) * k, w[1].0 - lat);
            let (vx, vy) = (bx - ax, by - ay);
            let l2 = vx * vx + vy * vy;
            let t = if l2 > 0.0 { (-(ax * vx + ay * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let (px, py) = (ax + t * vx, ay + t * vy);
            let d = px * px + py * py;
            if d < best.0 { best = (d, (lat + py, lon + px / k)); }
        }
        best.1
    }

    /// Bridge sections within `radius` metres of (lat, lon) in radians, nearest first.
    pub fn bridges_near(&self, lat: f64, lon: f64, radius: f64) -> Vec<(u32, f64)> {
        let (cy, cx) = (((lat * 180.0 / PI) / CELL).floor() as i32, ((lon * 180.0 / PI) / CELL).floor() as i32);
        let r = (radius / 1000.0).ceil() as i32 + 1;
        let mut out: Vec<(u32, f64)> = Vec::new();
        let mut seen = BTreeSet::new();
        for dy in -r..=r { for dx in -2 * r..=2 * r {
            let Some(list) = self.cells.get(&(cy + dy, cx + dx)) else { continue };
            for &s in list {
                if !seen.insert(s) || !self.data.sections[s as usize].bridge { continue; }
                // Point 27.19: distance to the section's segments (a long bridge has its ends far
                // from its middle), as `nearest_section`.
                let d = self.section_distance(s, lat, lon);
                if d <= radius { out.push((s, d)); }
            }
        } }
        out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        out
    }

    /// Points of section `s` from distance `d0` to `d1` along it (either direction): the vertices
    /// strictly between, then the point at `d1`.
    fn between(&self, s: u32, d0: f64, d1: f64) -> Vec<(f64, f64)> {
        let pts = self.section_points(s);
        let mut cum = vec![0.0];
        for w in pts.windows(2) { cum.push(cum[cum.len() - 1] + dist(w[0], w[1])); }
        let at = |d: f64| {
            let i = cum.partition_point(|&c| c <= d).clamp(1, pts.len() - 1);
            let seg = cum[i] - cum[i - 1];
            let t = if seg > 0.0 { ((d - cum[i - 1]) / seg).clamp(0.0, 1.0) } else { 0.0 };
            (pts[i - 1].0 + t * (pts[i].0 - pts[i - 1].0), pts[i - 1].1 + t * (pts[i].1 - pts[i - 1].1))
        };
        let mut out = Vec::new();
        if d1 >= d0 {
            for (i, p) in pts.iter().enumerate() { if cum[i] > d0 && cum[i] < d1 { out.push(*p); } }
        } else {
            for (i, p) in pts.iter().enumerate().rev() { if cum[i] < d0 && cum[i] > d1 { out.push(*p); } }
        }
        out.push(at(d1));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ud(lat: f64, lon: f64) -> (i32, i32) { ((lat * 1e6).round() as i32, (lon * 1e6).round() as i32) }

    /// A square of roads 10 km wide around (54.0, 23.0), plus a track cutting the square.
    fn square() -> RoadNet {
        let nodes = vec![ud(54.0, 23.0), ud(54.0, 23.15), ud(54.09, 23.15), ud(54.09, 23.0)];
        let s = |a, b, class| Section { a, b, class, bridge: false, pts: (0, 0) };
        RoadNet::new(RoadData { nodes, points: vec![], sections: vec![
            s(0, 1, RoadClass::Primary), s(1, 2, RoadClass::Primary), s(2, 3, RoadClass::Primary), s(3, 0, RoadClass::Primary),
        ] })
    }

    fn r(lat: f64, lon: f64) -> (f64, f64) { (lat * PI / 180.0, lon * PI / 180.0) }

    #[test]
    fn route_follows_roads_when_faster() {
        let net = square();
        // From near the south-west corner to near the north-east corner: 2 roads (about 20 km)
        // at full speed beat 14 km across country at 45 %.
        let w = net.route(r(54.001, 23.001), r(54.089, 23.149), 15.0, true, 0.0, &BTreeSet::new()).expect("road route");
        assert!(w.len() >= 4);
        assert!(w.iter().any(|p| p.road == Some(RoadClass::Primary)));
        assert_eq!(w.last().map(|p| (p.lat, p.lon)), Some(r(54.089, 23.149)));
        // Short hop: driving straight is faster, no route.
        assert!(net.route(r(54.04, 23.07), r(54.045, 23.075), 15.0, true, 0.0, &BTreeSet::new()).is_none());
    }

    #[test]
    fn broken_bridge_forces_the_other_way() {
        let net = square();
        let from = r(54.0005, 23.06);
        let to = r(54.0005, 23.14);
        let w = net.route(from, to, 15.0, true, 0.0, &BTreeSet::new());
        // Along the south road: straight is shorter than 45 % speed? 5 km at 15 m/s vs 5 km at 6.75 m/s: road wins.
        let w = w.expect("route along the south road");
        assert!(w.iter().all(|p| p.lat < 54.0006 * PI / 180.0));
        // South road cut: the way round the square is longer than across country, so none.
        let broken: BTreeSet<u32> = [0].into_iter().collect();
        assert!(net.route(from, to, 15.0, true, 0.0, &broken).is_none());
    }

    #[test]
    fn weak_bridge_keeps_heavy_tanks_off() {
        // The south road is a track bridge (30 t): a 46 t tank cannot use it, a 19 t carrier can.
        let mut net = square();
        net.data.sections[0].class = RoadClass::Track;
        net.data.sections[0].bridge = true;
        let net = RoadNet::new(net.data);
        let (from, to) = (r(54.0005, 23.06), r(54.0005, 23.14));
        assert!(net.route(from, to, 15.0, true, 19_000.0, &BTreeSet::new()).is_some());
        assert!(net.route(from, to, 15.0, true, 46_000.0, &BTreeSet::new()).is_none());
        assert_eq!(RoadClass::Primary.bridge_limit(), None);
    }

    #[test]
    fn nearest_section_for_display() {
        let net = square();
        // 0.001° north of the south road (about 111 m), far from the others.
        let (lat, lon) = r(54.001, 23.07);
        let (s, d) = net.nearest_section(lat, lon, 500.0).expect("south road in reach");
        assert_eq!(s, 0);
        assert!((d - 111.2).abs() < 2.0, "{d}");
        // The middle of the square is more than 4 km from every road.
        let (lat, lon) = r(54.045, 23.075);
        assert!(net.nearest_section(lat, lon, 500.0).is_none());
    }

    #[test]
    fn deterministic() {
        let net = square();
        let a = net.route(r(54.001, 23.001), r(54.089, 23.149), 15.0, false, 0.0, &BTreeSet::new());
        let b = net.route(r(54.001, 23.001), r(54.089, 23.149), 15.0, false, 0.0, &BTreeSet::new());
        assert_eq!(a, b);
    }
}
