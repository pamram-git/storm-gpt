//! Player's line-of-sight tool: line between two points with its terrain profile, and the
//! viewshed (area seen) around a point.
//!
//! Same ground model as the engine between two ground units (`storm_core::engine::sense::
//! ground_masked`): bare earth (sea level at least) plus the typical obstacle height of the land
//! cover, the Earth's bulge with the 4/3 effective radius, the stretch near each end left out, and
//! woodland seen into over `GROUND_WOOD_SEE` before it blocks. The path is sampled every 30 m (the
//! land-cover pixel) without the engine's cap on the number of samples, so the tool is a little
//! finer than the engine's own test on long paths.
//!
//! Pure functions of the land data: nothing here reads or writes the simulation state.
//! Positions in degrees, heights in metres above mean sea level unless stated.

use storm_core::engine::motion::{destination, distance_bearing};
use storm_core::engine::sense::GROUND_WOOD_SEE;
use storm_core::ground::{Cover, Land};
use storm_core::math::{DEG, R_EARTH};

/// Settings of the tool.
#[derive(Clone, Copy, Debug)]
pub struct SightParams {
    /// Observer's eye above its ground (m).
    pub eye: f64,
    /// Target point above its ground (m).
    pub target: f64,
    /// Sampling step along the path (m).
    pub step: f64,
    /// Stretch near each end left out (m): the observer and the target see out of their own cover.
    pub end: f64,
    /// Effective Earth radius factor.
    pub k: f64,
}

impl Default for SightParams {
    fn default() -> Self { SightParams { eye: 2.0, target: 2.0, step: 30.0, end: 40.0, k: 4.0 / 3.0 } }
}

/// Most samples along one line (the step grows beyond).
pub const MAX_SAMPLES: usize = 4000;

/// One sample of the profile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Distance from the observer (m).
    pub d: f64,
    /// Bare earth, sea level at least (m).
    pub ground: f64,
    /// Ground plus the obstacle height of the cover (m).
    pub top: f64,
    /// Drop of the curved Earth below the chord between the two ends (m): add it to the
    /// ground to draw the profile against the straight line.
    pub bulge: f64,
    /// Altitude of the straight line from the eye to the target point (m).
    pub line: f64,
}

/// What stops the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstruction {
    pub d: f64,
    pub lat: f64,
    pub lon: f64,
    /// Height that stops the line (m above sea level, before the bulge).
    pub height: f64,
    /// True when the ground itself stops the line, false for the cover (trees, buildings).
    pub terrain: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SightLine {
    pub visible: bool,
    /// Ground distance between the two points (m).
    pub distance: f64,
    /// Eye and target altitudes (m above sea level).
    pub eye_alt: f64,
    pub target_alt: f64,
    /// First point that stops the view, if any.
    pub obstruction: Option<Obstruction>,
    /// Profile, from the observer to the target (both ends included).
    pub samples: Vec<Sample>,
}

fn rad(lat: f64, lon: f64) -> (f64, f64) { (lat * DEG, lon * DEG) }

/// Line of sight from (lat1, lon1) to (lat2, lon2), degrees.
pub fn sight_line(land: &dyn Land, lat1: f64, lon1: f64, lat2: f64, lon2: f64, p: SightParams) -> SightLine {
    let (la, oa) = rad(lat1, lon1);
    let (lb, ob) = rad(lat2, lon2);
    let (r, brg) = distance_bearing(la, oa, lb, ob);
    let h1 = land.elevation(la, oa).max(0.0) + p.eye;
    let h2 = land.elevation(lb, ob).max(0.0) + p.target;
    let n = ((r / p.step.max(1.0)).ceil() as usize).clamp(1, MAX_SAMPLES);
    let re = R_EARTH * p.k;
    let mut samples = Vec::with_capacity(n + 1);
    let mut obstruction = None;
    let mut wood = 0.0;
    for i in 0..=n {
        let f = i as f64 / n as f64;
        let d = f * r;
        let (lat, lon) = if i == 0 { (la, oa) } else { destination(la, oa, brg, d) };
        let ground = land.elevation(lat, lon).max(0.0);
        let cover = land.cover(lat, lon);
        let top = ground + cover.obstacle_height();
        let bulge = d * (r - d) / (2.0 * re);
        let line = h1 + f * (h2 - h1);
        samples.push(Sample { d, ground, top, bulge, line });
        if obstruction.is_some() || i == 0 || i == n || d < p.end || r - d < p.end { continue; }
        let clear = line - bulge;
        if ground > clear {
            obstruction = Some(Obstruction { d, lat: lat / DEG, lon: lon / DEG, height: ground, terrain: true });
        } else if top > clear {
            let blocks = if cover == Cover::Tree { wood += r / n as f64; wood > GROUND_WOOD_SEE } else { true };
            if blocks { obstruction = Some(Obstruction { d, lat: lat / DEG, lon: lon / DEG, height: top, terrain: false }); }
        }
    }
    SightLine { visible: obstruction.is_none(), distance: r, eye_alt: h1, target_alt: h2, obstruction, samples }
}

/// Area seen around a point.
#[derive(Clone, Debug, PartialEq)]
pub struct Viewshed {
    /// Eye altitude (m above sea level).
    pub eye_alt: f64,
    pub radius: f64,
    /// Number of rays (equal angular steps, the first towards the north).
    pub rays: usize,
    /// Step along each ray (m).
    pub step: f64,
    /// Seen stretches of each ray: (from, to) in metres from the observer.
    pub seen: Vec<Vec<(f64, f64)>>,
    /// The same stretches as quadrilaterals (corners [lon, lat] in degrees), ready to draw.
    pub cells: Vec<[[f64; 2]; 4]>,
    /// Share of the sampled points that are seen (0 to 1).
    pub seen_share: f64,
}

/// Most samples along one ray of the viewshed (the step grows beyond).
pub const MAX_RAY_SAMPLES: usize = 500;

/// Viewshed around (lat, lon), degrees, out to `radius` metres, over `rays` rays.
///
/// A point at distance s on a ray is seen when the line from the eye to `p.target` above its
/// ground clears every sample before it, with the same rules as `sight_line`: with g(d) the
/// height of a sample and h1, h2 the two end altitudes, the line clears it when
/// (h2 - h1) / s - s / 2kR ≥ (g(d) - h1) / d - d / 2kR, so one running maximum per ray decides
/// all its points. Woodland stops the view from `GROUND_WOOD_SEE` deep into a wood along the ray
/// (an approximation of the line test, which counts only the trees the line passes through).
pub fn viewshed(land: &dyn Land, lat: f64, lon: f64, radius: f64, rays: usize, p: SightParams) -> Viewshed {
    let rays = rays.clamp(8, 1440);
    let (la, oa) = rad(lat, lon);
    let h1 = land.elevation(la, oa).max(0.0) + p.eye;
    let step = p.step.max(radius / MAX_RAY_SAMPLES as f64).max(1.0);
    let n = (radius / step).ceil().max(1.0) as usize;
    let two_re = 2.0 * R_EARTH * p.k;
    // Samples of the ends left out: those within `p.end` of the target.
    let lag = (p.end / step).ceil() as usize;
    let dth = 2.0 * storm_core::math::PI / rays as f64;
    let mut seen = Vec::with_capacity(rays);
    let mut cells = Vec::new();
    let (mut total, mut count) = (0usize, 0usize);
    let corner = |brg: f64, d: f64| { let (y, x) = destination(la, oa, brg, d); [x / DEG, y / DEG] };
    for k in 0..rays {
        let brg = k as f64 * dth;
        // a[i]: obstacle term of sample i (NEG_INFINITY when left out); prefix maximum in `best`.
        let mut best = Vec::with_capacity(n + 1);
        let mut run: Vec<(f64, f64)> = Vec::new();
        let mut wood = 0.0;
        let mut acc = f64::NEG_INFINITY;
        let mut open: Option<f64> = None;
        for i in 1..=n {
            let d = (i as f64 * step).min(radius);
            let (y, x) = destination(la, oa, brg, d);
            let ground = land.elevation(y, x).max(0.0);
            let cover = land.cover(y, x);
            let top = if cover == Cover::Tree {
                wood += step;
                if wood > GROUND_WOOD_SEE { ground + cover.obstacle_height() } else { ground }
            } else {
                wood = 0.0;
                ground + cover.obstacle_height()
            };
            // Visibility of the target point here, against the samples at least `end` before it.
            let limit = if i > lag { best.get(i - lag - 1).copied().unwrap_or(f64::NEG_INFINITY) } else { f64::NEG_INFINITY };
            let target_term = (ground + p.target - h1) / d - d / two_re;
            let vis = target_term >= limit;
            total += 1;
            if vis { count += 1; }
            match (vis, open) {
                (true, None) => open = Some((d - step * 0.5).max(0.0)),
                (false, Some(s)) => { run.push((s, d - step * 0.5)); open = None; }
                _ => {}
            }
            // This sample as an obstacle for the points beyond (not within `end` of the eye).
            if d >= p.end { acc = acc.max((top - h1) / d - d / two_re); }
            best.push(acc);
        }
        if let Some(s) = open { run.push((s, radius)); }
        for &(s0, s1) in &run {
            let (b0, b1) = (brg - 0.5 * dth, brg + 0.5 * dth);
            cells.push([corner(b0, s0), corner(b1, s0), corner(b1, s1), corner(b0, s1)]);
        }
        seen.push(run);
    }
    Viewshed { eye_alt: h1, radius, rays, step, seen, cells, seen_share: if total > 0 { count as f64 / total as f64 } else { 0.0 } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use storm_core::math::{cos, sqrt};

    /// Synthetic land around 55°N 20°E: a plain at 10 m with a 200 m round hill of 3 km radius
    /// centred on 55°N 20.1°E, and a wood (trees) from 20.2°E to 20.21°E east of it.
    struct Hill { wood: bool }
    fn metres(lat: f64, lon: f64, lat0: f64, lon0: f64) -> f64 {
        let dy = (lat - lat0 * DEG) * R_EARTH;
        let dx = (lon - lon0 * DEG) * R_EARTH * cos(55.0 * DEG);
        sqrt(dx * dx + dy * dy)
    }
    impl Land for Hill {
        fn elevation(&self, lat: f64, lon: f64) -> f64 {
            let r = metres(lat, lon, 55.0, 20.1);
            if r < 3000.0 { 10.0 + 200.0 * (1.0 - r / 3000.0) } else { 10.0 }
        }
        fn cover(&self, lat: f64, lon: f64) -> Cover {
            let _ = lat;
            let x = lon / DEG;
            if self.wood && (20.2..20.21).contains(&x) { Cover::Tree } else { Cover::Grass }
        }
    }

    #[test]
    fn hill_masks_and_is_reported() {
        let land = Hill { wood: false };
        let p = SightParams::default();
        // About 9 km across the hill (under the 11.7 km horizon of a 2 m eye and a 2 m target).
        let l = sight_line(&land, 55.0, 20.03, 55.0, 20.17, p);
        assert!(!l.visible);
        let o = l.obstruction.unwrap();
        assert!(o.terrain && o.lon > 20.05 && o.lon < 20.1 && o.height > 10.0, "{o:?}");
        assert_eq!(l.samples.first().unwrap().d, 0.0);
        assert!((l.samples.last().unwrap().d - l.distance).abs() < 1e-6);
        assert!((l.eye_alt - 12.0).abs() < 1e-9 && (l.target_alt - 12.0).abs() < 1e-9);
        // North of the hill, over the plain: seen.
        assert!(sight_line(&land, 55.1, 20.03, 55.1, 20.17, p).visible);
        // From the top of the hill the plain is seen on both sides.
        assert!(sight_line(&land, 55.0, 20.1, 55.0, 20.2, p).visible);
        // Curvature: 2 m eye and target, 4/3 earth, horizon about 11.7 km; 15 km is out of sight.
        assert!(!sight_line(&storm_core::ground::Flat, 55.0, 19.0, 55.0, 19.0 + 15_000.0 / (R_EARTH * DEG * cos(55.0 * DEG)), p).visible);
        assert!(sight_line(&storm_core::ground::Flat, 55.0, 19.0, 55.0, 19.0 + 10_000.0 / (R_EARTH * DEG * cos(55.0 * DEG)), p).visible);
    }

    #[test]
    fn wood_is_seen_into_then_blocks() {
        let land = Hill { wood: true };
        let p = SightParams::default();
        // The wood is about 640 m deep along the parallel: the line beyond it is blocked by the trees.
        let l = sight_line(&land, 55.0, 20.15, 55.0, 20.25, p);
        let o = l.obstruction.expect("blocked by the wood");
        assert!(!o.terrain && o.lon > 20.2 && o.lon < 20.21, "{o:?}");
        // A target 50 m inside the wood edge is seen.
        let edge = 20.2 + 50.0 / (R_EARTH * DEG * cos(55.0 * DEG));
        assert!(sight_line(&land, 55.0, 20.15, 55.0, edge, p).visible);
    }

    #[test]
    fn viewshed_agrees_with_the_line() {
        let land = Hill { wood: true };
        let p = SightParams::default();
        let v = viewshed(&land, 55.0, 19.98, 15_000.0, 72, p);
        assert_eq!(v.seen.len(), 72);
        assert!(v.seen_share > 0.2 && v.seen_share < 1.0, "{}", v.seen_share);
        assert!(!v.cells.is_empty());
        // Ray 18 points east (90°): seen up to the hill's far slope, not behind it.
        let east = &v.seen[18];
        let seen_at = |d: f64| east.iter().any(|&(a, b)| d >= a && d <= b);
        assert!(seen_at(2000.0), "{east:?}");
        let behind = metres(55.0 * DEG, 20.15 * DEG, 55.0, 19.98);
        assert!(!seen_at(behind), "{east:?}");
        // Ray 0 (north) runs over the plain: seen up to the horizon (about 11.7 km), not beyond.
        let north = &v.seen[0];
        assert!(north.iter().any(|&(a, b)| a <= 5000.0 && b >= 11_000.0), "{north:?}");
        assert!(north.iter().all(|&(_, b)| b < 12_500.0), "{north:?}");
        // Spot check against the line test along several rays and distances.
        for (k, d) in [(0usize, 8000.0), (9, 6000.0), (18, 9000.0), (27, 4000.0), (36, 7000.0), (54, 10_000.0)] {
            let brg = k as f64 * 5.0 * DEG;
            let (y, x) = destination(55.0 * DEG, 19.98 * DEG, brg, d);
            let line = sight_line(&land, 55.0, 19.98, y / DEG, x / DEG, p).visible;
            let fan = v.seen[k].iter().any(|&(a, b)| d >= a && d <= b);
            assert_eq!(line, fan, "ray {k} at {d} m");
        }
    }
}
