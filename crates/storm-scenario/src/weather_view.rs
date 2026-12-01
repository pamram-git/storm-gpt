//! Weather field for the map (lot P15): the engine's continuous weather sampled over a box, rows
//! evenly spaced in Web Mercator like the map, wind barbs and fronts. Used by the application and
//! by `storm weather` (headless).
//!
//! The field comes in layers (P15.4, smooth motion): one for the theatre default and the zones
//! that do not move, then one per drift velocity, holding only the zones that move with it over
//! clear air. Between two fields the map slides each moving layer and its fronts at their velocity,
//! so that weather systems move continuously instead of jumping at each update.

use storm_core::math::{self, DEG};
use storm_core::time::Tick;
use storm_core::weather::{Conditions, FrontKind, Precip, Timeline, Weather};

#[derive(Debug, serde::Serialize)]
pub struct FrontView {
    pub name: String,
    /// cold, warm, occluded, stationary
    pub kind: &'static str,
    /// [lon, lat] points, oriented so that the side the front moves towards is on the left.
    pub line: Vec<[f64; 2]>,
    /// Movement: towards (degrees) and speed (kt); none for a stationary line.
    pub to: Option<f64>,
    pub kt: f64,
    /// Velocity (m/s east, north), to slide the line between two fields.
    pub east: f64,
    pub north: f64,
}

/// One layer of the field: the cells of the zones moving at one velocity (m/s east, north).
#[derive(Debug, serde::Serialize)]
pub struct Layer {
    pub east: f64,
    pub north: f64,
    /// Precipitation by cell, rows from north to south: intensity 0–127 (square-root scale,
    /// 16 mm/h at 127), +128 for snow.
    pub precip: Vec<u8>,
    /// Cloud cover 0–255.
    pub cloud: Vec<u8>,
    /// Reduced visibility: 0 at 10 km and more, 255 at 100 m and less (logarithmic).
    pub fog: Vec<u8>,
}

#[derive(Debug, serde::Serialize)]
pub struct WeatherField {
    pub tick: u64,
    pub nx: usize,
    pub ny: usize,
    /// The still layer first (theatre default and zones that do not move), then one per drift.
    pub layers: Vec<Layer>,
    /// Wind barbs: [lon, lat, from (degrees), speed (kt)].
    pub barbs: Vec<[f64; 4]>,
    pub fronts: Vec<FrontView>,
}

const KT_PER_MS: f64 = 1.943_844;

/// Sample `w` at tick `t` over `bbox` = [lon0, lat0, lon1, lat1] (degrees) with `cells` = (nx, ny)
/// and `barbs` = (bx, by).
pub fn field(w: &Weather, t: Tick, bbox: [f64; 4], cells: (usize, usize), barbs: (usize, usize)) -> WeatherField {
    let [lon0, lat0, lon1, lat1] = bbox;
    let (nx, ny) = (cells.0.clamp(2, 400), cells.1.clamp(2, 400));
    let (bx, by) = (barbs.0.min(60), barbs.1.min(60));
    let merc = |la: f64| math::ln(math::tan(std::f64::consts::FRAC_PI_4 + la.clamp(-85.0, 85.0) * DEG / 2.0));
    let unmerc = |y: f64| (2.0 * math::atan(math::exp(y)) - std::f64::consts::FRAC_PI_2) / DEG;
    let (y0, y1) = (merc(lat1), merc(lat0));
    let lat_of = |j: usize, n: usize| unmerc(y0 + (y1 - y0) * (j as f64 + 0.5) / n as f64);
    let lon_of = |i: usize, n: usize| lon0 + (lon1 - lon0) * (i as f64 + 0.5) / n as f64;
    // Group the zones by drift velocity; the still layer keeps the theatre default.
    let velocity = |z: &storm_core::weather::Zone| match z.drift {
        Some((b, v)) if v > 0.0 => (v * math::sin(b), v * math::cos(b)),
        _ => (0.0, 0.0),
    };
    let mut groups: Vec<((f64, f64), Vec<storm_core::weather::Zone>)> = vec![((0.0, 0.0), Vec::new())];
    for z in &w.zones {
        let v = velocity(z);
        match groups.iter_mut().find(|(g, _)| (g.0 - v.0).abs() < 1e-6 && (g.1 - v.1).abs() < 1e-6) {
            Some((_, list)) => list.push(z.clone()),
            None => groups.push((v, vec![z.clone()])),
        }
    }
    let clear = Timeline(vec![(Tick(0), Conditions::default())]);
    let layers = groups.into_iter().enumerate().map(|(n, ((east, north), zones))| {
        let sub = Weather { default: if n == 0 { w.default.clone() } else { clear.clone() }, zones };
        let (mut precip, mut cloud, mut fog) = (vec![0u8; nx * ny], vec![0u8; nx * ny], vec![0u8; nx * ny]);
        // Without zones the layer is uniform: one evaluation.
        let uniform = sub.zones.is_empty().then(|| sub.at(t, 0.0, 0.0));
        for j in 0..ny {
            let la = lat_of(j, ny) * DEG;
            for i in 0..nx {
                let c = uniform.unwrap_or_else(|| sub.at(t, la, lon_of(i, nx) * DEG));
                let k = j * nx + i;
                let p = if c.precip == Precip::None { 0.0 } else { math::sqrt(c.precip_rate.max(0.0) / 16.0).min(1.0) * 127.0 };
                let p = p.round() as u8;
                precip[k] = p + if c.precip == Precip::Snow && p > 0 { 128 } else { 0 };
                cloud[k] = (c.cloud_cover.clamp(0.0, 1.0) * 255.0).round() as u8;
                fog[k] = ((math::log10(10_000.0 / c.visibility.max(1.0)) / 2.0).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
        Layer { east, north, precip, cloud, fog }
    }).collect();
    let mut out = Vec::with_capacity(bx * by);
    for j in 0..by {
        let la = lat_of(j, by);
        for i in 0..bx {
            let lo = lon_of(i, bx);
            let c = w.at(t, la * DEG, lo * DEG);
            out.push([lo, la, (c.wind_from / DEG).rem_euclid(360.0), c.wind_speed * KT_PER_MS]);
        }
    }
    let fronts = w.zones.iter().filter_map(|z| {
        let f = z.shape.front.as_ref()?;
        let mut line: Vec<[f64; 2]> = z.outline_at(t).iter().map(|&(a, b)| [b / DEG, a / DEG]).collect();
        if line.len() < 2 { return None; }
        // Side it moves towards: the drift, else the right of the line as written.
        let (fx, fy) = (line[line.len() - 1][0] - line[0][0], line[line.len() - 1][1] - line[0][1]);
        let (ex, ey) = match z.drift { Some((b, v)) if v > 0.0 => (math::sin(b), math::cos(b)), _ => (fy, -fx) };
        if -fy * ex + fx * ey < 0.0 { line.reverse(); }
        let kind = match f.kind { FrontKind::Cold => "cold", FrontKind::Warm => "warm", FrontKind::Occluded => "occluded", FrontKind::Stationary => "stationary" };
        let (to, kt) = match z.drift { Some((b, v)) if v > 0.0 => (Some((b / DEG).rem_euclid(360.0)), v * KT_PER_MS), _ => (None, 0.0) };
        let (east, north) = velocity(z);
        Some(FrontView { name: z.name.clone(), kind, line, to, kt, east, north })
    }).collect();
    WeatherField { tick: t.0, nx, ny, layers, barbs: out, fronts }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storm_scenario_front_is_drawn_ahead_on_the_left() {
        let f: crate::file::ScenarioFile = toml::from_str(include_str!("../../../data/scenarios/tempete-baltique.toml")).unwrap();
        let w = crate::file::weather(f.weather.as_ref().unwrap()).unwrap();
        let v = field(&w, Tick(0), [10.0, 52.0, 25.0, 61.0], (60, 40), (6, 4));
        // A still layer (default) and the moving layer of the front, with its velocity.
        assert_eq!(v.layers.len(), 2);
        assert_eq!(v.layers[1].precip.len(), 2400);
        assert!(v.layers[0].precip.iter().all(|&p| p == 0), "no rain in the still layer");
        assert!(v.layers[1].precip.iter().any(|&p| p > 40), "rain behind the front");
        let l = &v.layers[1];
        let kt = (l.east * l.east + l.north * l.north).sqrt() * KT_PER_MS;
        assert!((kt - 20.0).abs() < 0.01 && l.east > 0.0, "{kt}");
        assert_eq!(v.barbs.len(), 24);
        let fr = &v.fronts[0];
        assert_eq!(fr.kind, "cold");
        // Moving east-north-east: written south to north, the east side is on the right, so the
        // line is reversed (north to south) to put it on the left.
        assert!(fr.line[0][1] > fr.line[fr.line.len() - 1][1]);
    }

    #[test]
    fn a_moving_layer_slid_matches_the_later_field() {
        // Sliding the moving layer by its velocity gives the field computed later (up to the slow
        // change of the shower cells): what the map shows between two updates is the engine's.
        let f: crate::file::ScenarioFile = toml::from_str(include_str!("../../../data/scenarios/tempete-baltique.toml")).unwrap();
        let w = crate::file::weather(f.weather.as_ref().unwrap()).unwrap();
        let (t0, t1) = (Tick(60 * 60 * 100), Tick(70 * 60 * 100));
        let a = field(&w, t0, [12.0, 54.0, 20.0, 58.0], (80, 60), (0, 0));
        let b = field(&w, t1, [12.0, 54.0, 20.0, 58.0], (80, 60), (0, 0));
        let l = &a.layers[1];
        // 600 s at the layer velocity, in cells (0.1° of longitude, about 0.067° of latitude).
        let (dx, dy) = (l.east * 600.0, l.north * 600.0);
        let lat = 56.0 * DEG;
        let ci = (dx / (storm_core::math::R_EARTH * math::cos(lat)) / DEG / 0.1).round() as i64;
        let cj = 0i64.max((dy / storm_core::math::R_EARTH / DEG / 0.0667).round() as i64);
        let (mut same, mut n) = (0, 0);
        for j in 10..50i64 {
            for i in 10..70i64 {
                let (si, sj) = (i - ci, j + cj);
                if !(0..80).contains(&si) || !(0..60).contains(&sj) { continue; }
                let p0 = l.precip[(sj * 80 + si) as usize] > 0;
                let p1 = b.layers[1].precip[(j * 80 + i) as usize] > 0;
                n += 1;
                if p0 == p1 { same += 1; }
            }
        }
        assert!(same as f64 / n as f64 > 0.9, "{same}/{n}");
    }
}
