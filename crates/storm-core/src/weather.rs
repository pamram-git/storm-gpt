//! Scenario weather (lot P3.6, decision 2 of P): the scenario defines weather zones, each with a
//! timeline of conditions; a zone may drift (a front crossing the theatre). Outside every zone the
//! theatre default applies. Values between two timeline points are interpolated linearly
//! (precipitation type switches at the later point). A historical weather replay (ERA5) comes
//! after the MVP.
//!
//! Lot P15 (continuous weather): a zone may have a soft edge (its conditions fade out over
//! `edge` metres across its outline), shower cells (a deterministic texture moving with the
//! zone, that makes precipitation and visibility vary from place to place) and may be a front
//! (a line with a band of weather behind and ahead of it, instead of a polygon). These shape
//! parameters are kept beside the zone (`Zone::shape`, saved in the image from format 34); a
//! zone without them is the uniform, hard-edged zone of P3.6, evaluated exactly as before.
//!
//! Units are SI: wind in m/s (direction the wind blows *from*, radians from north), heights in m
//! above sea level, visibility in m, temperature in °C at sea level, precipitation in mm/h.

use crate::math::{self, cos, exp, ln, pow, sin, sqrt, R_EARTH};
use crate::time::Tick;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Precip { None, Rain, Snow }

/// Conditions at one place and time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Conditions {
    /// Wind at 10 m: direction it blows from (rad from north) and speed (m/s).
    pub wind_from: f64,
    pub wind_speed: f64,
    /// Cloud layer: cover (0 clear to 1 overcast), base and top (m).
    pub cloud_cover: f64,
    pub cloud_base: f64,
    pub cloud_top: f64,
    pub precip: Precip,
    /// Precipitation rate (mm/h).
    pub precip_rate: f64,
    /// Horizontal visibility at the surface (m).
    pub visibility: f64,
    /// Sea-level air temperature (°C).
    pub temperature: f64,
}

impl Default for Conditions {
    /// Calm, clear, 10 km visibility, 15 °C (ISA).
    fn default() -> Conditions {
        Conditions { wind_from: 0.0, wind_speed: 0.0, cloud_cover: 0.0, cloud_base: 3000.0, cloud_top: 3000.0,
                     precip: Precip::None, precip_rate: 0.0, visibility: 10_000.0, temperature: 15.0 }
    }
}

impl Conditions {
    /// Wind vector (east, north, m/s) at altitude `h` (m): power law above 10 m (exponent 1/7),
    /// growing up to twice the surface wind at 1 000 m and constant above.
    pub fn wind_at(&self, h: f64) -> (f64, f64) {
        // Above 1 000 m the factor is constant: computed once, with the same arithmetic (lot P10.78).
        static HIGH: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
        let k = if h >= 1000.0 { *HIGH.get_or_init(|| pow(1000.0 / 10.0, 1.0 / 7.0).min(2.0)) } else { pow((h.clamp(10.0, 1000.0)) / 10.0, 1.0 / 7.0).min(2.0) };
        let v = self.wind_speed * k;
        // Blowing *from* `wind_from`: the air moves towards wind_from + π.
        (-v * sin(self.wind_from), -v * cos(self.wind_from))
    }

    /// Temperature (°C) at altitude `h`: sea-level value with the standard lapse rate up to 11 km.
    pub fn temperature_at(&self, h: f64) -> f64 { self.temperature - 0.0065 * h.clamp(0.0, 11_000.0) }

    /// True when the point (altitude `h`) is inside the cloud layer.
    pub fn in_cloud(&self, h: f64) -> bool { self.cloud_cover >= 0.5 && h >= self.cloud_base && h <= self.cloud_top }

    fn lerp(a: &Conditions, b: &Conditions, k: f64) -> Conditions {
        let l = |x: f64, y: f64| x + (y - x) * k;
        // Direction: shortest way round.
        let dir = math::wrap_tau(a.wind_from + k * math::wrap_pi(b.wind_from - a.wind_from));
        Conditions {
            wind_from: dir, wind_speed: l(a.wind_speed, b.wind_speed),
            cloud_cover: l(a.cloud_cover, b.cloud_cover), cloud_base: l(a.cloud_base, b.cloud_base), cloud_top: l(a.cloud_top, b.cloud_top),
            precip: if k < 1.0 { a.precip } else { b.precip }, precip_rate: l(a.precip_rate, b.precip_rate),
            visibility: l(a.visibility, b.visibility), temperature: l(a.temperature, b.temperature),
        }
    }
}

/// Conditions over time: (tick, conditions) sorted by tick; constant before the first and after
/// the last point.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Timeline(pub Vec<(Tick, Conditions)>);

impl Timeline {
    pub fn at(&self, t: Tick) -> Conditions {
        let v = &self.0;
        match v.iter().position(|(k, _)| *k > t) {
            None => v.last().map(|p| p.1).unwrap_or_default(),
            Some(0) => v[0].1,
            Some(i) => {
                let ((t0, a), (t1, b)) = (v[i - 1], v[i]);
                Conditions::lerp(&a, &b, (t.0 - t0.0) as f64 / (t1.0 - t0.0).max(1) as f64)
            }
        }
    }
}

/// Kind of front (drawing only: the band of weather is set by `behind` and `ahead`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrontKind { #[default] Cold, Warm, Occluded, Stationary }

/// A front: line (lat, lon in radians, at tick 0) and band of weather on each side, in metres.
/// "Ahead" is the side the front moves towards (drift bearing), or the right of the line when it
/// does not move.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Front { pub kind: FrontKind, pub line: Vec<(f64, f64)>, pub behind: f64, pub ahead: f64 }

/// Shape of a zone beyond its polygon (lot P15). The default is the hard-edged uniform zone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    /// Width (m) over which the zone fades out, centred on its outline; 0: hard edge.
    pub edge: f64,
    /// Shower cells: 0 uniform, 1 strongly cellular (precipitation from 0 to twice the zone rate).
    pub showers: f64,
    /// Size of the cells (m); 0 takes 25 km.
    pub cell: f64,
    /// The zone is a front band (its polygon is then unused).
    pub front: Option<Front>,
}

impl Shape {
    pub fn is_plain(&self) -> bool { self.edge <= 0.0 && self.showers <= 0.0 && self.front.is_none() }
}

/// A weather zone: polygon (lat, lon in radians), timeline, optional drift (bearing rad, speed m/s)
/// counted from tick 0, shape (lot P15, saved apart from the zone).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub name: String,
    pub polygon: Vec<(f64, f64)>,
    pub timeline: Timeline,
    pub drift: Option<(f64, f64)>,
    #[serde(skip)]
    pub shape: Shape,
}

/// Smooth step on [0, 1].
fn smooth(x: f64) -> f64 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

/// Weight of a soft edge: `out` is the signed distance (m) outside the area (negative inside).
fn fade(out: f64, edge: f64) -> f64 {
    if edge <= 0.0 { if out <= 0.0 { 1.0 } else { 0.0 } } else { smooth(0.5 - out / edge) }
}

impl Zone {
    /// Point moved backwards by the drift (the zone stays at its tick-0 place).
    fn back(&self, t: Tick, lat: f64, lon: f64) -> (f64, f64) {
        let (mut la, mut lo) = (lat, lon);
        if let Some((brg, v)) = self.drift {
            let d = v * crate::time::TICK_S * t.0 as f64;
            la -= d * cos(brg) / R_EARTH;
            lo -= d * sin(brg) / (R_EARTH * cos(lat)).max(1.0);
        }
        (la, lo)
    }

    /// A tick-0 point moved forwards by the drift (drawing).
    pub fn forward(&self, t: Tick, lat: f64, lon: f64) -> (f64, f64) {
        match self.drift {
            None => (lat, lon),
            Some((brg, v)) => {
                let d = v * crate::time::TICK_S * t.0 as f64;
                let la = lat + d * cos(brg) / R_EARTH;
                (la, lon + d * sin(brg) / (R_EARTH * cos(la)).max(1.0))
            }
        }
    }

    /// True if (lat, lon) is inside the zone polygon at tick `t` (even–odd rule on a local flat projection).
    pub fn contains(&self, t: Tick, lat: f64, lon: f64) -> bool {
        let (la, lo) = self.back(t, lat, lon);
        inside(&self.polygon, la, lo)
    }

    /// Weight of the zone at a point (0 outside, 1 fully inside) and intensity factor of its
    /// precipitation there (band profile of a front times shower cells; 1 for a plain zone).
    pub fn weight(&self, t: Tick, lat: f64, lon: f64) -> (f64, f64) {
        let sh = &self.shape;
        if sh.is_plain() { return if self.contains(t, lat, lon) { (1.0, 1.0) } else { (0.0, 0.0) }; }
        let (la, lo) = self.back(t, lat, lon);
        let (w, profile) = match &sh.front {
            Some(f) => self.band(t, f, la, lo),
            None => {
                let d = edge_distance(&self.polygon, la, lo);
                let out = if inside(&self.polygon, la, lo) { -d } else { d };
                // A soft outline also wavers, so that no straight side shows (P, 30/11/2026).
                let out = if sh.edge > 0.0 { out + 0.6 * sh.edge * (wobble(self, t, la, lo) - 0.5) } else { out };
                (fade(out, sh.edge), 1.0)
            }
        };
        if w <= 0.0 { return (0.0, 0.0); }
        let m = if sh.showers > 0.0 { let s = sh.showers.min(1.0); 1.0 - s + 2.0 * s * cells(self, t, la, lo) } else { 1.0 };
        (w, profile * m)
    }

    /// Weight and band profile of a front at a tick-0 point. The band narrows and weakens over
    /// the last quarter of the line at each end, and its outer limits waver (no straight side).
    fn band(&self, t: Tick, f: &Front, la: f64, lo: f64) -> (f64, f64) {
        if f.line.len() < 2 { return (0.0, 0.0); }
        let k = (R_EARTH * cos(la)).max(1.0);
        // Side of "ahead": drift bearing, else right of the line.
        let ahead_dir = self.drift.filter(|d| d.1 > 0.0).map(|(b, _)| (sin(b), cos(b)));
        let (mut best, mut s_best, mut over_best, mut at_best, mut total) = (f64::INFINITY, 0.0, 0.0, 0.0, 0.0);
        for w in f.line.windows(2) {
            let (ax, ay) = ((w[0].1 - lo) * k, (w[0].0 - la) * R_EARTH);
            let (bx, by) = ((w[1].1 - lo) * k, (w[1].0 - la) * R_EARTH);
            let (dx, dy) = (bx - ax, by - ay);
            let l2 = dx * dx + dy * dy;
            if l2 <= 0.0 { continue; }
            let l = sqrt(l2);
            let u = (-(ax * dx + ay * dy) / l2).clamp(0.0, 1.0);
            let (cx, cy) = (ax + u * dx, ay + u * dy);
            let dist = sqrt(cx * cx + cy * cy);
            if dist < best {
                best = dist;
                // Signed distance across the line: positive on the right of its direction.
                let (nx, ny) = (dy / l, -dx / l);
                let cross = -(ax * nx + ay * ny);
                let flip = ahead_dir.map(|(ex, ey)| if nx * ex + ny * ey < 0.0 { -1.0 } else { 1.0 }).unwrap_or(1.0);
                s_best = cross * flip;
                // Beyond the ends of the line: distance along it.
                let along = -(ax * dx + ay * dy) / l;
                over_best = if along < 0.0 { -along } else if along > l { along - l } else { 0.0 };
                at_best = total + along.clamp(0.0, l);
            }
            total += l;
        }
        if !best.is_finite() || total <= 0.0 { return (0.0, 0.0); }
        // Taper towards the ends of the line.
        let q = smooth((at_best.min(total - at_best)) / (0.25 * total));
        let narrow = 0.3 + 0.7 * q;
        let side = narrow * if s_best >= 0.0 { f.ahead } else { f.behind };
        let wob = (wobble(self, t, la, lo) - 0.5) * 0.5 * side;
        let out = s_best.abs() - side + wob;
        let edge = self.shape.edge;
        // Past the ends of the line the band fades out over twice the edge width.
        let w = fade(out, edge) * fade(over_best - edge, 2.0 * edge.max(1.0));
        // Heaviest along the line, 40 % at the back of each side of the band, weaker at the ends.
        let profile = (1.0 - 0.6 * (s_best.abs() / side.max(1.0)).min(1.0)) * (0.5 + 0.5 * q);
        (w, profile)
    }

    /// Current outline for drawing: the polygon, or the front line, moved by the drift.
    pub fn outline_at(&self, t: Tick) -> Vec<(f64, f64)> {
        let src = match &self.shape.front { Some(f) => &f.line, None => &self.polygon };
        src.iter().map(|&(la, lo)| self.forward(t, la, lo)).collect()
    }
}

/// Even–odd rule on a local flat projection.
fn inside(p: &[(f64, f64)], la: f64, lo: f64) -> bool {
    let mut inside = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let ((yi, xi), (yj, xj)) = (p[i], p[j]);
        if (yi > la) != (yj > la) && lo < (xj - xi) * (la - yi) / (yj - yi) + xi { inside = !inside; }
        j = i;
    }
    inside
}

/// Distance (m) from a point to the outline of a polygon, on a local flat projection.
fn edge_distance(p: &[(f64, f64)], la: f64, lo: f64) -> f64 {
    let k = (R_EARTH * cos(la)).max(1.0);
    let mut best = f64::INFINITY;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let (ax, ay) = ((p[j].1 - lo) * k, (p[j].0 - la) * R_EARTH);
        let (bx, by) = ((p[i].1 - lo) * k, (p[i].0 - la) * R_EARTH);
        let (dx, dy) = (bx - ax, by - ay);
        let l2 = dx * dx + dy * dy;
        let u = if l2 > 0.0 { (-(ax * dx + ay * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let (cx, cy) = (ax + u * dx, ay + u * dy);
        best = best.min(sqrt(cx * cx + cy * cy));
        j = i;
    }
    best
}

/// Value noise in [0, 1] on a grid of `size` metres, lattice values drawn from the weather stream.
fn lattice(key: u64, octave: u64, layer: u64, x: f64, y: f64) -> f64 {
    let (fx, fy) = (math_floor(x), math_floor(y));
    let (ix, iy) = (fx as i64, fy as i64);
    let (tx, ty) = (smooth(x - fx), smooth(y - fy));
    let v = |i: i64, j: i64| crate::rng::uniform(key, crate::rng::Stream::Weather, octave << 32 | layer, i as u64, j as u64);
    let a = v(ix, iy) + (v(ix + 1, iy) - v(ix, iy)) * tx;
    let b = v(ix, iy + 1) + (v(ix + 1, iy + 1) - v(ix, iy + 1)) * tx;
    a + (b - a) * ty
}

fn math_floor(x: f64) -> f64 { libm::floor(x) }

/// Shower cells of a zone at a tick-0 point: two octaves, evolving over an hour.
fn cells(z: &Zone, t: Tick, la: f64, lo: f64) -> f64 {
    let size = if z.shape.cell > 0.0 { z.shape.cell } else { 25_000.0 };
    let key = z.name.bytes().fold(0x5702_u64, |h, b| crate::rng::mix(h ^ u64::from(b)));
    let (x, y) = (lo * R_EARTH * cos(la) / size, la * R_EARTH / size);
    let hours = t.0 as f64 * crate::time::TICK_S / 3600.0;
    let h = math_floor(hours);
    let k = smooth(hours - h);
    let layer = h as u64;
    let n = |l: u64| 0.65 * lattice(key, 1, l, x, y) + 0.35 * lattice(key, 2, l, x * 3.0 + 0.37, y * 3.0 + 0.71);
    let n = n(layer) + (n(layer + 1) - n(layer)) * k;
    // Contrast: cells and clear gaps rather than a grey average.
    smooth((n - 0.5) * 1.8 + 0.5)
}

/// Slow, large-scale wavering of the limits of a zone, in [0, 1] (four cells wide).
fn wobble(z: &Zone, t: Tick, la: f64, lo: f64) -> f64 {
    let size = 4.0 * if z.shape.cell > 0.0 { z.shape.cell } else { 25_000.0 };
    let key = z.name.bytes().fold(0x5703_u64, |h, b| crate::rng::mix(h ^ u64::from(b)));
    let (x, y) = (lo * R_EARTH * cos(la) / size, la * R_EARTH / size);
    let hours = t.0 as f64 * crate::time::TICK_S / (3.0 * 3600.0);
    let h = math_floor(hours);
    let layer = h as u64;
    let a = lattice(key, 3, layer, x, y);
    a + (lattice(key, 3, layer + 1, x, y) - a) * smooth(hours - h)
}

/// Conditions `base` covered by a zone with weight `w` and precipitation factor `k`.
fn blend(base: &Conditions, z: &Conditions, w: f64, k: f64) -> Conditions {
    let l = |x: f64, y: f64| x + (y - x) * w;
    let dir = math::wrap_tau(base.wind_from + w * math::wrap_pi(z.wind_from - base.wind_from));
    let gust = 1.0 + 0.15 * w * (k / w.max(1e-9) - 1.0).clamp(-1.0, 1.0);
    let rate = base.precip_rate * (1.0 - w) + z.precip_rate * k;
    let precip = if z.precip != Precip::None {
        if z.precip_rate * k >= 0.1 || (z.precip_rate <= 0.0 && w >= 0.5) { z.precip } else if base.precip != Precip::None && w < 0.5 { base.precip } else { Precip::None }
    } else if w >= 0.5 { Precip::None } else { base.precip };
    let kv = if z.visibility < base.visibility { k.min(1.5) } else { w };
    let vis = exp(ln(base.visibility.max(1.0)) + (ln(z.visibility.max(1.0)) - ln(base.visibility.max(1.0))) * kv).max(100.0);
    let ck = (w * 0.7 + k * 0.3).min(1.0);
    Conditions {
        wind_from: dir, wind_speed: l(base.wind_speed, z.wind_speed) * gust,
        cloud_cover: (base.cloud_cover + (z.cloud_cover - base.cloud_cover) * ck).clamp(0.0, 1.0),
        cloud_base: l(base.cloud_base, z.cloud_base), cloud_top: l(base.cloud_top, z.cloud_top),
        precip, precip_rate: if precip == Precip::None { 0.0 } else { rate },
        visibility: vis, temperature: l(base.temperature, z.temperature),
    }
}

/// Weather of the theatre: default timeline and zones (the first zone containing a point wins).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Weather { pub default: Timeline, pub zones: Vec<Zone> }

impl Weather {
    /// Conditions at a point. Zones are laid from the last to the first (the first is on top); a
    /// plain zone (P3.6) replaces the conditions under it, a shaped one (P15) blends into them.
    pub fn at(&self, t: Tick, lat: f64, lon: f64) -> Conditions {
        if self.zones.iter().all(|z| z.shape.is_plain()) {
            return self.zones.iter().find(|z| z.contains(t, lat, lon)).map(|z| z.timeline.at(t)).unwrap_or_else(|| self.default.at(t));
        }
        let mut c = self.default.at(t);
        for z in self.zones.iter().rev() {
            let (w, k) = z.weight(t, lat, lon);
            if w <= 0.0 { continue; }
            let zc = z.timeline.at(t);
            c = if w >= 1.0 && k == 1.0 { zc } else { blend(&c, &zc, w, w * k) };
        }
        c
    }

    /// Shapes of the zones, in zone order (saved apart from the zones, format 34).
    pub fn shapes(&self) -> Vec<Shape> { self.zones.iter().map(|z| z.shape.clone()).collect() }

    /// Give the zones their saved shapes back.
    pub fn set_shapes(&mut self, s: &[Shape]) { for (z, s) in self.zones.iter_mut().zip(s) { z.shape = s.clone(); } }

    /// Uniform wind everywhere (tests, simple scenarios).
    pub fn uniform_wind(from: f64, speed: f64) -> Weather {
        Weather { default: Timeline(vec![(Tick(0), Conditions { wind_from: from, wind_speed: speed, ..Conditions::default() })]), zones: vec![] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::DEG;

    fn square(lat: f64, lon: f64, size: f64) -> Vec<(f64, f64)> {
        vec![(lat * DEG, lon * DEG), (lat * DEG, (lon + size) * DEG), ((lat + size) * DEG, (lon + size) * DEG), ((lat + size) * DEG, lon * DEG)]
    }

    #[test]
    fn timeline_interpolates_and_wind_turns_the_short_way() {
        let a = Conditions { wind_from: 350.0 * DEG, wind_speed: 5.0, visibility: 10_000.0, ..Default::default() };
        let b = Conditions { wind_from: 30.0 * DEG, wind_speed: 15.0, visibility: 2_000.0, precip: Precip::Rain, precip_rate: 4.0, ..Default::default() };
        let tl = Timeline(vec![(Tick(1000), a), (Tick(3000), b)]);
        let m = tl.at(Tick(2000));
        assert!((m.wind_speed - 10.0).abs() < 1e-9 && (m.visibility - 6000.0).abs() < 1e-9);
        assert!((m.wind_from / DEG - 10.0).abs() < 1e-6, "{}", m.wind_from / DEG);
        assert_eq!(m.precip, Precip::None);
        assert_eq!(tl.at(Tick(0)), a);
        assert_eq!(tl.at(Tick(9999)), b);
    }

    #[test]
    fn wind_vector_and_profile() {
        // A westerly (from 270°) blows towards the east.
        let c = Conditions { wind_from: 270.0 * DEG, wind_speed: 10.0, ..Default::default() };
        let (e, n) = c.wind_at(10.0);
        assert!((e - 10.0).abs() < 1e-9 && n.abs() < 1e-9);
        let (e, _) = c.wind_at(5000.0);
        assert!((e - 19.31).abs() < 0.01, "{e}");
        assert!((c.temperature_at(2000.0) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn zones_and_drifting_front() {
        let storm = Conditions { wind_speed: 20.0, ..Default::default() };
        let w = Weather {
            default: Timeline(vec![(Tick(0), Conditions::default())]),
            zones: vec![Zone { name: "front".into(), polygon: square(54.0, 18.0, 1.0), timeline: Timeline(vec![(Tick(0), storm)]),
                               drift: Some((90.0 * DEG, 10.0)), shape: Shape::default() }],
        };
        assert_eq!(w.at(Tick(0), 54.5 * DEG, 18.5 * DEG).wind_speed, 20.0);
        assert_eq!(w.at(Tick(0), 54.5 * DEG, 19.5 * DEG).wind_speed, 0.0);
        // Ten hours later the front has moved 360 km east: 19.5°E is behind it, 23.5°E inside.
        let t = Tick(10 * 3600 * 100);
        assert_eq!(w.at(t, 54.5 * DEG, 18.5 * DEG).wind_speed, 0.0);
        assert_eq!(w.at(t, 54.5 * DEG, 24.0 * DEG).wind_speed, 20.0);
    }

    fn zone(name: &str, poly: Vec<(f64, f64)>, c: Conditions, shape: Shape) -> Zone {
        Zone { name: name.into(), polygon: poly, timeline: Timeline(vec![(Tick(0), c)]), drift: None, shape }
    }

    #[test]
    fn soft_edge_fades_across_the_outline() {
        let rain = Conditions { precip: Precip::Rain, precip_rate: 4.0, visibility: 4_000.0, cloud_cover: 1.0, ..Default::default() };
        let w = Weather { default: Timeline(vec![(Tick(0), Conditions::default())]),
                          zones: vec![zone("r", square(54.0, 18.0, 2.0), rain, Shape { edge: 40_000.0, ..Default::default() })] };
        // Deep inside: the zone; far outside: the default; on the outline: halfway.
        assert_eq!(w.at(Tick(0), 55.0 * DEG, 19.0 * DEG), rain);
        assert_eq!(w.at(Tick(0), 55.0 * DEG, 22.0 * DEG), Conditions::default());
        // On the outline (which wavers a little): partly.
        let mid = w.at(Tick(0), 55.0 * DEG, 20.0 * DEG);
        assert!(mid.precip_rate > 0.5 && mid.precip_rate < 3.5, "{}", mid.precip_rate);
        assert!(mid.visibility > 4_000.0 && mid.visibility < 10_000.0, "{}", mid.visibility);
        // Decreasing across the edge, from inside to outside.
        let r: Vec<f64> = (0..9).map(|i| w.at(Tick(0), 55.0 * DEG, (19.4 + 0.15 * i as f64) * DEG).precip_rate).collect();
        assert!(r[0] > 3.5 && r[8] < 0.5, "{r:?}");
        // The outline wavers: along it the weight is not constant.
        let along: Vec<f64> = (0..20).map(|i| w.at(Tick(0), (54.1 + 0.09 * i as f64) * DEG, 20.0 * DEG).precip_rate).collect();
        let (lo, hi) = along.iter().fold((f64::MAX, 0.0f64), |(a, b), &x| (a.min(x), b.max(x)));
        assert!(hi - lo > 0.3, "{along:?}");
    }

    #[test]
    fn shower_cells_vary_but_keep_the_mean() {
        let rain = Conditions { precip: Precip::Rain, precip_rate: 4.0, visibility: 4_000.0, ..Default::default() };
        let w = Weather { default: Timeline(vec![(Tick(0), Conditions::default())]),
                          zones: vec![zone("cells", square(54.0, 14.0, 6.0), rain, Shape { showers: 1.0, cell: 20_000.0, ..Default::default() })] };
        let mut v = Vec::new();
        for i in 0..40 { for j in 0..40 { v.push(w.at(Tick(0), (55.0 + 0.1 * i as f64) * DEG, (15.0 + 0.1 * j as f64) * DEG).precip_rate); } }
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        let (lo, hi) = v.iter().fold((f64::MAX, 0.0f64), |(a, b), &x| (a.min(x), b.max(x)));
        assert!((mean - 4.0).abs() < 0.8, "mean {mean}");
        assert!(lo < 1.0 && hi > 6.5, "{lo} {hi}");
        // Pure function of place and time.
        let a = w.at(Tick(12_345), 56.2 * DEG, 16.7 * DEG);
        assert_eq!(a, w.at(Tick(12_345), 56.2 * DEG, 16.7 * DEG));
        // The cells change over the hours.
        let b = w.at(Tick(3 * 3600 * 100 + 12_345), 56.2 * DEG, 16.7 * DEG);
        assert_ne!(a.precip_rate.to_bits(), b.precip_rate.to_bits());
    }

    #[test]
    fn front_band_lies_behind_the_moving_line() {
        let rain = Conditions { precip: Precip::Rain, precip_rate: 6.0, ..Default::default() };
        let mut z = zone("cold", vec![], rain, Shape { edge: 20_000.0, front: Some(Front {
            kind: FrontKind::Cold, line: vec![(53.0 * DEG, 15.0 * DEG), (60.0 * DEG, 15.0 * DEG)], behind: 120_000.0, ahead: 20_000.0 }), ..Default::default() });
        z.drift = Some((90.0 * DEG, 10.0));
        let w = Weather { default: Timeline(vec![(Tick(0), Conditions::default())]), zones: vec![z] };
        // At tick 0 the line is at 15°E: rain just west of it (behind), none 100 km east (ahead).
        assert!(w.at(Tick(0), 56.0 * DEG, 14.8 * DEG).precip_rate > 4.0);
        assert_eq!(w.at(Tick(0), 56.0 * DEG, 16.6 * DEG).precip, Precip::None);
        // Heaviest near the line, lighter at the back of the band.
        assert!(w.at(Tick(0), 56.0 * DEG, 14.9 * DEG).precip_rate > w.at(Tick(0), 56.0 * DEG, 13.5 * DEG).precip_rate);
        // Ten hours later the line has moved 360 km east.
        let t = Tick(10 * 3600 * 100);
        assert!(w.at(t, 56.0 * DEG, 20.3 * DEG).precip_rate > 4.0);
        assert_eq!(w.at(t, 56.0 * DEG, 14.8 * DEG).precip, Precip::None);
        let o = w.zones[0].outline_at(t);
        // 360 km at 53°N is 5.4° of longitude.
        assert!((o[0].1 / DEG - 20.38).abs() < 0.05, "{}", o[0].1 / DEG);
    }

    #[test]
    fn plain_zones_are_unchanged_beside_shaped_ones() {
        let a = Conditions { wind_speed: 7.0, ..Default::default() };
        let b = Conditions { wind_speed: 3.0, precip: Precip::Snow, precip_rate: 1.0, ..Default::default() };
        let w = Weather { default: Timeline(vec![(Tick(0), Conditions::default())]),
                          zones: vec![zone("a", square(54.0, 18.0, 1.0), a, Shape::default()),
                                      zone("b", square(50.0, 10.0, 1.0), b, Shape { edge: 10_000.0, ..Default::default() })] };
        assert_eq!(w.at(Tick(0), 54.5 * DEG, 18.5 * DEG), a);
        assert_eq!(w.at(Tick(0), 50.5 * DEG, 10.5 * DEG), b);
    }
}
