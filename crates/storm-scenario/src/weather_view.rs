//! Weather field for the map (lot P15): the engine's continuous weather sampled over a box, rows
//! evenly spaced in Web Mercator like the map, wind barbs and fronts. Used by the application and
//! by `storm weather` (headless).

use storm_core::math::{self, DEG};
use storm_core::time::Tick;
use storm_core::weather::{FrontKind, Precip, Weather};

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
}

#[derive(Debug, serde::Serialize)]
pub struct WeatherField {
    pub tick: u64,
    pub nx: usize,
    pub ny: usize,
    /// Precipitation by cell, rows from north to south: intensity 0–127 (square-root scale,
    /// 16 mm/h at 127), +128 for snow.
    pub precip: Vec<u8>,
    /// Cloud cover 0–255.
    pub cloud: Vec<u8>,
    /// Reduced visibility: 0 at 10 km and more, 255 at 100 m and less (logarithmic).
    pub fog: Vec<u8>,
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
    let (mut precip, mut cloud, mut fog) = (vec![0u8; nx * ny], vec![0u8; nx * ny], vec![0u8; nx * ny]);
    for j in 0..ny {
        let la = lat_of(j, ny) * DEG;
        for i in 0..nx {
            let c = w.at(t, la, lon_of(i, nx) * DEG);
            let k = j * nx + i;
            let p = if c.precip == Precip::None { 0.0 } else { math::sqrt(c.precip_rate.max(0.0) / 16.0).min(1.0) * 127.0 };
            let p = p.round() as u8;
            precip[k] = p + if c.precip == Precip::Snow && p > 0 { 128 } else { 0 };
            cloud[k] = (c.cloud_cover.clamp(0.0, 1.0) * 255.0).round() as u8;
            fog[k] = ((math::log10(10_000.0 / c.visibility.max(1.0)) / 2.0).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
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
        Some(FrontView { name: z.name.clone(), kind, line, to, kt })
    }).collect();
    WeatherField { tick: t.0, nx, ny, precip, cloud, fog, barbs: out, fronts }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storm_scenario_front_is_drawn_ahead_on_the_left() {
        let f: crate::file::ScenarioFile = toml::from_str(include_str!("../../../data/scenarios/tempete-baltique.toml")).unwrap();
        let w = crate::file::weather(f.weather.as_ref().unwrap()).unwrap();
        let v = field(&w, Tick(0), [10.0, 52.0, 25.0, 61.0], (60, 40), (6, 4));
        assert_eq!(v.precip.len(), 2400);
        assert!(v.precip.iter().any(|&p| p > 40), "rain behind the front");
        assert_eq!(v.barbs.len(), 24);
        let fr = &v.fronts[0];
        assert_eq!(fr.kind, "cold");
        // Moving east-north-east: written south to north, the east side is on the right, so the
        // line is reversed (north to south) to put it on the left.
        assert!(fr.line[0][1] > fr.line[fr.line.len() - 1][1]);
    }
}
