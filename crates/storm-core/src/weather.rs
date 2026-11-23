//! Scenario weather (lot P3.6, decision 2 of P): the scenario defines weather zones, each with a
//! timeline of conditions; a zone may drift (a front crossing the theatre). Outside every zone the
//! theatre default applies. Values between two timeline points are interpolated linearly
//! (precipitation type switches at the later point). A historical weather replay (ERA5) comes
//! after the MVP.
//!
//! Units are SI: wind in m/s (direction the wind blows *from*, radians from north), heights in m
//! above sea level, visibility in m, temperature in °C at sea level, precipitation in mm/h.

use crate::math::{self, cos, pow, sin, R_EARTH};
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

/// A weather zone: polygon (lat, lon in radians), timeline, optional drift (bearing rad, speed m/s)
/// counted from tick 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub name: String,
    pub polygon: Vec<(f64, f64)>,
    pub timeline: Timeline,
    pub drift: Option<(f64, f64)>,
}

impl Zone {
    /// True if (lat, lon) is inside the zone at tick `t` (even–odd rule on a local flat projection).
    pub fn contains(&self, t: Tick, lat: f64, lon: f64) -> bool {
        let (mut la, mut lo) = (lat, lon);
        if let Some((brg, v)) = self.drift {
            // Move the point backwards instead of the polygon forwards.
            let d = v * crate::time::TICK_S * t.0 as f64;
            la -= d * cos(brg) / R_EARTH;
            lo -= d * sin(brg) / (R_EARTH * cos(lat)).max(1.0);
        }
        let p = &self.polygon;
        let mut inside = false;
        let mut j = p.len().wrapping_sub(1);
        for i in 0..p.len() {
            let ((yi, xi), (yj, xj)) = (p[i], p[j]);
            if (yi > la) != (yj > la) && lo < (xj - xi) * (la - yi) / (yj - yi) + xi { inside = !inside; }
            j = i;
        }
        inside
    }
}

/// Weather of the theatre: default timeline and zones (the first zone containing a point wins).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Weather { pub default: Timeline, pub zones: Vec<Zone> }

impl Weather {
    pub fn at(&self, t: Tick, lat: f64, lon: f64) -> Conditions {
        self.zones.iter().find(|z| z.contains(t, lat, lon)).map(|z| z.timeline.at(t)).unwrap_or_else(|| self.default.at(t))
    }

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
                               drift: Some((90.0 * DEG, 10.0)) }],
        };
        assert_eq!(w.at(Tick(0), 54.5 * DEG, 18.5 * DEG).wind_speed, 20.0);
        assert_eq!(w.at(Tick(0), 54.5 * DEG, 19.5 * DEG).wind_speed, 0.0);
        // Ten hours later the front has moved 360 km east: 19.5°E is behind it, 23.5°E inside.
        let t = Tick(10 * 3600 * 100);
        assert_eq!(w.at(t, 54.5 * DEG, 18.5 * DEG).wind_speed, 0.0);
        assert_eq!(w.at(t, 54.5 * DEG, 24.0 * DEG).wind_speed, 20.0);
    }
}
