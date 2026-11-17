//! Line of sight over real terrain (lot P2.4, study E5 §11, E12 T5).
//!
//! Model: the path follows the great circle between the two points; it is sampled every
//! `step` metres. The obstacle at each sample is the visible surface — terrain on land, the
//! water surface (0 m) at sea — raised by the Earth's bulge relative to the chord,
//! `s (D - s) / (2 k R)`, with `k` the effective Earth radius factor (4/3 for radar).
//! A target is visible when the straight line between the two altitudes clears every sample.
//!
//! The Copernicus DEM is a *surface* model: it includes forest canopy and buildings. Forests
//! therefore mask, as they should; but a unit is assumed to stand in its own clearing, on its
//! road or at its mast, so the samples closer than `near` metres to either end are ignored.
//!
//! All inputs and outputs: degrees for positions, metres above mean sea level for heights.
//! Results are pure functions of the terrain files (deterministic, ADR-04).

use crate::terrain::Terrain;
use storm_core::engine::motion::{destination, distance_bearing};
use storm_core::math::{DEG, R_EARTH};

/// Standard radar refraction (effective Earth radius 4/3).
pub const K_RADAR: f64 = 4.0 / 3.0;
/// Standard optical refraction (refraction coefficient 0.13, effective radius about 7/6).
pub const K_OPTICAL: f64 = 7.0 / 6.0;
/// Geometric line, no refraction.
pub const K_GEOMETRIC: f64 = 1.0;

#[derive(Clone, Copy, Debug)]
pub struct LosParams {
    /// Effective Earth radius factor.
    pub k: f64,
    /// Sampling step along the path (m). 30 m matches the finest grid of the combat zone.
    pub step: f64,
    /// Samples closer than this to either end are ignored (m): the observer's and the
    /// target's own surroundings (canopy, buildings of the surface model).
    pub near: f64,
}

impl Default for LosParams {
    fn default() -> Self {
        LosParams { k: K_RADAR, step: 30.0, near: 150.0 }
    }
}

/// A point: latitude and longitude (degrees), altitude above mean sea level (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
}

/// The sample that limits the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    /// Distance from the observer (m).
    pub distance: f64,
    pub lat: f64,
    pub lon: f64,
    /// Visible surface there (m above sea level), before the curvature correction.
    pub surface: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Los {
    pub visible: bool,
    /// Smallest margin between the line and the obstacles (m); negative when masked.
    pub clearance: f64,
    /// Sample with the smallest margin (None for paths shorter than one step).
    pub obstacle: Option<Obstacle>,
    /// Ground distance between the two points (m).
    pub distance: f64,
}

/// Visible surface (m): terrain on land, the water surface at sea.
pub fn surface(t: &Terrain, lat: f64, lon: f64) -> f64 {
    t.height(lat, lon).max(0.0)
}

/// Point at `agl` metres above the visible surface.
pub fn above_surface(t: &Terrain, lat: f64, lon: f64, agl: f64) -> Point {
    Point { lat, lon, alt: surface(t, lat, lon) + agl }
}

/// Samples strictly between the two ends: (distance from a, lat, lon, raised obstacle height).
fn profile<'a>(t: &'a Terrain, a: (f64, f64), b: (f64, f64), p: LosParams) -> (f64, impl Iterator<Item = (f64, f64, f64, f64, f64)> + 'a) {
    let (la, oa, lb, ob) = (a.0 * DEG, a.1 * DEG, b.0 * DEG, b.1 * DEG);
    let (d, brg) = distance_bearing(la, oa, lb, ob);
    let n = (d / p.step).ceil().max(1.0) as u32;
    let two_kr = 2.0 * p.k * R_EARTH;
    let near = p.near;
    let it = (1..n).map(move |i| d * f64::from(i) / f64::from(n)).filter(move |s| *s >= near && d - s >= near).map(move |s| {
        let (lat, lon) = destination(la, oa, brg, s);
        let (lat, lon) = (lat / DEG, lon / DEG);
        let surf = surface(t, lat, lon);
        (s, lat, lon, surf, surf + s * (d - s) / two_kr)
    });
    (d, it)
}

/// Line of sight between two points.
pub fn line_of_sight(t: &Terrain, a: Point, b: Point, p: LosParams) -> Los {
    let (d, samples) = profile(t, (a.lat, a.lon), (b.lat, b.lon), p);
    let mut best: Option<(f64, Obstacle)> = None;
    for (s, lat, lon, surf, raised) in samples {
        let line = a.alt + (b.alt - a.alt) * s / d;
        let margin = line - raised;
        if best.is_none_or(|(m, _)| margin < m) {
            best = Some((margin, Obstacle { distance: s, lat, lon, surface: surf }));
        }
    }
    match best {
        Some((m, o)) => Los { visible: m > 0.0, clearance: m, obstacle: Some(o), distance: d },
        None => Los { visible: true, clearance: f64::INFINITY, obstacle: None, distance: d },
    }
}

/// Lowest altitude (m above sea level) at which a target over (lat, lon) is seen from `a`;
/// never below the visible surface there. This is the radar coverage height at that point.
pub fn lowest_visible_altitude(t: &Terrain, a: Point, lat: f64, lon: f64, p: LosParams) -> f64 {
    let (d, samples) = profile(t, (a.lat, a.lon), (lat, lon), p);
    let mut need = surface(t, lat, lon);
    for (s, _, _, _, raised) in samples {
        // The line from a to (d, h) clears this sample iff h > a.alt + (raised - a.alt) * d / s.
        need = need.max(a.alt + (raised - a.alt) * d / s);
    }
    need
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{cell_name, write_cell, PER_DEGREE};
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("storm-los-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("L2")).unwrap();
        d
    }

    /// 2 x 2 degrees of 450 m cells around 55°N 20°E; `f(lat, lon)` gives the height.
    fn world(name: &str, f: impl Fn(f64, f64) -> i16) -> (PathBuf, Terrain) {
        let d = tmp(name);
        let per = PER_DEGREE[2] as usize;
        for (lat, lon) in [(54, 19), (54, 20), (55, 19), (55, 20)] {
            let mut v = vec![0i16; per * per];
            for r in 0..per {
                for c in 0..per {
                    let y = f64::from(lat) + 1.0 - (r as f64 + 0.5) / per as f64;
                    let x = f64::from(lon) + (c as f64 + 0.5) / per as f64;
                    v[r * per + c] = f(y, x);
                }
            }
            write_cell(&d.join("L2").join(cell_name(lat, lon)), 2, lat, lon, &v).unwrap();
        }
        let t = Terrain::open(&d, 64).unwrap();
        (d, t)
    }

    #[test]
    fn reference_case_over_sea() {
        // E5 §11 / E12 T5: 20 m antenna, 0.5 m target, k = 4/3 → horizon ≈ 21.35 km.
        let (dir, t) = world("sea", |_, _| -50);
        let a = Point { lat: 55.0, lon: 20.0, alt: 20.0 };
        let horizon = crate::horizon(20.0, 0.5);
        let p = LosParams { step: 10.0, ..Default::default() };
        let (lat, lon) = destination(55.0 * DEG, 20.0 * DEG, 90.0 * DEG, horizon);
        let h = lowest_visible_altitude(&t, a, lat / DEG, lon / DEG, p);
        assert!((h - 0.5).abs() < 0.02, "lowest visible altitude at the horizon {h}");
        // 5 % short of the horizon the 0.5 m target is seen, 5 % beyond it is not.
        for (f, seen) in [(0.95, true), (1.05, false)] {
            let (lat, lon) = destination(55.0 * DEG, 20.0 * DEG, 90.0 * DEG, f * horizon);
            let los = line_of_sight(&t, a, Point { lat: lat / DEG, lon: lon / DEG, alt: 0.5 }, p);
            assert_eq!(los.visible, seen, "{f}: {los:?}");
        }
        // Without refraction the horizon is shorter (sqrt(3/4) of the radar one).
        let (lat, lon) = destination(55.0 * DEG, 20.0 * DEG, 90.0 * DEG, 0.9 * horizon);
        let geo = LosParams { k: K_GEOMETRIC, ..p };
        assert!(!line_of_sight(&t, a, Point { lat: lat / DEG, lon: lon / DEG, alt: 0.5 }, geo).visible);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hill_masks_and_is_reported() {
        // A 200 m round hill centred on 55°N 20°E, 3 km radius, on a 10 m plain.
        let hill = |y: f64, x: f64| {
            let (dy, dx) = ((y - 55.0) * 111_195.0, (x - 20.0) * 111_195.0 * 0.5736);
            let r = (dy * dy + dx * dx).sqrt();
            if r < 3000.0 { (10.0 + 200.0 * (1.0 - r / 3000.0)) as i16 } else { 10 }
        };
        let (dir, t) = world("hill", hill);
        let west = above_surface(&t, 55.0, 19.85, 2.0);
        let east = above_surface(&t, 55.0, 20.15, 2.0);
        let p = LosParams::default();
        let los = line_of_sight(&t, west, east, p);
        assert!(!los.visible && los.clearance < -150.0, "{los:?}");
        let o = los.obstacle.unwrap();
        assert!((o.lon - 20.0).abs() < 0.01 && o.surface > 190.0, "{o:?}");
        // Symmetric: same verdict and same margin from the other side.
        let back = line_of_sight(&t, east, west, p);
        assert!(!back.visible && (back.clearance - los.clearance).abs() < 1.0);
        // An aircraft above the hill top is seen; the lowest visible altitude is above the hill.
        let need = lowest_visible_altitude(&t, west, 55.0, 20.15, p);
        assert!(need > 300.0, "{need}");
        assert!(line_of_sight(&t, west, Point { alt: need + 1.0, ..east }, p).visible);
        assert!(!line_of_sight(&t, west, Point { alt: need - 1.0, ..east }, p).visible);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
