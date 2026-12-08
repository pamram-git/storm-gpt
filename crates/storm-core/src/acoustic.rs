//! Underwater acoustics (lot P4.6): transmission loss by ray tracing on the sound-speed
//! profile, absorption, ambient noise. Pure functions of their inputs, so a memo of their
//! results never changes the outcome of a run.
//!
//! Method (decision 2 of lot P4): rays launched from the source in a fan of angles, traced in
//! range steps through the profile (Snell's law in layers), reflected at the surface (loss by
//! sea state) and at the bottom (fixed loss per bounce, typical of Baltic muds and sands).
//! The intensity at the receiver depth sums the rays passing near it, each spread over a
//! vertical width that grows with the path (incoherent Gaussian-beam sum). Absorption by
//! Thorp's formula. The profile of the midpoint stands for the whole path (range-independent).

use crate::math::{self, sq, sqrt};

/// Sound-speed climatology of the theatre (implemented by `storm_geo::ocean`).
pub trait OceanEnv: Send + Sync {
    /// (depth m, sound speed m/s) from the surface to the sea floor at (lat, lon) in radians,
    /// for a month (1–12); empty on land or off the grid.
    fn profile(&self, lat: f64, lon: f64, month: u32) -> Vec<(f64, f64)>;
    /// Identity of the data (content hash): a file of precomputed transmission-loss tables is
    /// only used with the climatology it was computed from. 0 = no stable identity.
    fn identity(&self) -> u64 { 0 }
}

/// FNV-1a 64-bit hash (content identity of data files; not cryptographic).
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes { h ^= u64::from(*b); h = h.wrapping_mul(0x0100_0000_01b3); }
    h
}

/// No ocean data: an isovelocity sea 100 m deep.
pub struct Isovelocity;
impl OceanEnv for Isovelocity {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (100.0, 1450.0)] }
    fn identity(&self) -> u64 { 1 }
}

/// Centre frequencies (Hz) of the four imported noise bands: VLF, LF, MF, HF.
pub const BAND_HZ: [f64; 4] = [200.0, 3_000.0, 7_500.0, 20_000.0];
/// Widths (Hz) of the bands, to turn a spectrum level into a band level.
pub const BAND_WIDTH: [f64; 4] = [1_000.0, 4_000.0, 5_000.0, 10_000.0];

/// Absorption (dB/km) at a frequency (Hz), Thorp's formula.
pub fn absorption(f: f64) -> f64 {
    let k = sq(f / 1000.0);
    0.11 * k / (1.0 + k) + 44.0 * k / (4100.0 + k) + 2.75e-4 * k + 0.003
}

/// Ambient noise spectrum level (dB re 1 µPa²/Hz) at a frequency (Hz): wind by sea state
/// (Knudsen's curves: 44.5 dB at 1 kHz in a calm sea, 64.5 in sea state 3, 70 in sea state 6,
/// falling 17 dB per decade above 1 kHz; Wenz: about flat below 500 Hz), and the shipping below
/// 1 kHz, `shipping_db` at 100 Hz (registry 27.6: by basin, `naval::Basin::shipping_db`).
pub fn ambient_spectrum(f: f64, sea_state: f64, shipping_db: f64) -> f64 {
    const KNUDSEN: [f64; 7] = [44.5, 55.0, 61.5, 64.5, 66.5, 68.5, 70.0];
    let ss = sea_state.clamp(0.0, 6.0);
    let i = (ss as usize).min(5);
    let at_1k = KNUDSEN[i] + (ss - i as f64) * (KNUDSEN[i + 1] - KNUDSEN[i]);
    let wind = at_1k - 17.0 * math::log10((f / 1000.0).max(0.5));
    let shipping = if f < 1000.0 { shipping_db - 20.0 * math::log10((f / 100.0).max(0.5)) } else { 0.0 };
    10.0 * math::log10(math::pow(10.0, wind / 10.0) + math::pow(10.0, shipping / 10.0))
}

/// Range step of the tables (m) and their extent.
pub const TL_STEP: f64 = 250.0;
pub const TL_MAX: f64 = 60_000.0;
/// Sea floor of the Baltic basins taken as a fluid half-space of silty sand (Hamilton's
/// tables): sound speed (m/s), density ratio to water, attenuation (dB per wavelength).
pub const BOTTOM: (f64, f64, f64) = (1600.0, 1.6, 0.5);
/// Loss per surface bounce per sea state (dB, at 10° grazing and above).
pub const SURFACE_LOSS_PER_SS: f64 = 0.5;

/// Transmission loss (dB) from a source at depth `zs` to a receiver at depth `zr` (m), every
/// `TL_STEP` metres up to `TL_MAX`, in a profile (depth, speed) ending at the sea floor, at a
/// frequency `f` (Hz) and sea state `ss`.
pub fn transmission_loss(profile: &[(f64, f64)], zs: f64, zr: f64, f: f64, ss: f64) -> Vec<f32> {
    let alpha = absorption(f) / 1000.0;
    let mut t = geometric_loss(profile, zs, zr, ss);
    for (i, v) in t.iter_mut().enumerate().skip(1) { *v = (f64::from(*v) + alpha * i as f64 * TL_STEP) as f32; }
    t
}

/// Transmission loss without absorption (dB): spreading, refraction and boundary losses, which do
/// not depend on frequency in this model; absorption is added at lookup (decision of P,
/// 22/11/2026: one table for the four bands).
pub fn geometric_loss(profile: &[(f64, f64)], zs: f64, zr: f64, ss: f64) -> Vec<f32> {
    let n = (TL_MAX / TL_STEP) as usize + 1;
    let mut out = vec![200.0f32; n];
    if profile.len() < 2 { return out; }
    let floor = profile[profile.len() - 1].0 + 0.5 * (profile[profile.len() - 1].0 - profile[profile.len() - 2].0).max(1.0);
    let zs = zs.clamp(0.5, floor - 0.5);
    let zr = zr.clamp(0.5, floor - 0.5);
    let c_lin = |z: f64| -> f64 {
        if z <= profile[0].0 { return profile[0].1; }
        for w in profile.windows(2) {
            if z <= w[1].0 { return w[0].1 + (z - w[0].0) / (w[1].0 - w[0].0).max(1e-6) * (w[1].1 - w[0].1); }
        }
        profile[profile.len() - 1].1
    };
    // Sound speed sampled every metre down to the floor: a lookup instead of a search.
    let grid: Vec<f64> = (0..=(floor.ceil() as usize + 1)).map(|i| c_lin(i as f64)).collect();
    let c_at = |z: f64| -> f64 {
        let x = z.clamp(0.0, (grid.len() - 1) as f64);
        let i = (x as usize).min(grid.len() - 2);
        grid[i] + (x - i as f64) * (grid[i + 1] - grid[i])
    };
    let cs = c_at(zs);
    // Fan of rays: ±60° in 121 rays (1°); each carries its share of the power at 1 m.
    const RAYS: usize = 121;
    let dth = (120.0 / (RAYS - 1) as f64) * math::DEG;
    let mut power = vec![0.0f64; n];
    let dr = 50.0;
    let sub = (TL_STEP / dr) as usize;
    // Depth and accumulated boundary loss of every ray at every range step (traced first, so
    // that the spread of each ray can be taken from its neighbours: ray-tube width).
    let mut zs_at = vec![vec![0.0f64; n]; RAYS];
    let mut loss_at = vec![vec![f64::INFINITY; n]; RAYS];
    for k in 0..RAYS {
        let th0 = -60.0 * math::DEG + k as f64 * dth;
        // Ray invariant (Snell): cos θ / c.
        let a = math::cos(th0) / cs;
        let (mut z, mut down) = (zs, th0 > 0.0);
        let mut loss_db = 0.0f64;
        zs_at[k][0] = z;
        loss_at[k][0] = 0.0;
        for i in 1..n {
            for _ in 0..sub {
                let c = c_at(z);
                let cosv = (a * c).min(0.999_999);
                let tanv = sqrt(1.0 - sq(cosv)) / cosv;
                let dz = tanv * dr * if down { 1.0 } else { -1.0 };
                z += dz;
                // Turning point: the ray cannot go where a·c ≥ 1.
                if a * c_at(z) >= 1.0 { z -= dz; down = !down; }
                // Grazing angle of the ray (deg) where it bounces.
                let graze = |zz: f64| math::acos((a * c_at(zz)).min(1.0)) / math::DEG;
                if z < 0.0 { z = -z; down = true; loss_db += SURFACE_LOSS_PER_SS * ss * (graze(0.0) / 10.0).min(1.0); }
                if z > floor {
                    z = 2.0 * floor - z;
                    down = false;
                    loss_db += bottom_loss(graze(floor) * math::DEG, c_at(floor));
                }
            }
            zs_at[k][i] = z;
            loss_at[k][i] = loss_db;
            if loss_db > 60.0 { break; }
        }
    }
    for i in 1..n {
        let r = i as f64 * TL_STEP;
        for k in 0..RAYS {
            if !loss_at[k][i].is_finite() { continue; }
            let th0 = -60.0 * math::DEG + k as f64 * dth;
            // Ray-tube width: half the distance between the neighbouring rays, bounded (a
            // caustic would make it vanish, a fold would make it huge).
            let nb = |j: usize| if loss_at[j][i].is_finite() { Some(zs_at[j][i]) } else { None };
            let (lo, hi) = (if k > 0 { nb(k - 1) } else { None }, if k + 1 < RAYS { nb(k + 1) } else { None });
            let w = match (lo, hi) { (Some(a), Some(b)) => 0.5 * (b - a).abs(), (Some(a), None) | (None, Some(a)) => (zs_at[k][i] - a).abs(), _ => r * dth };
            let w = w.clamp(2.0, (r * dth).clamp(2.0, 30.0));
            let g = math::exp(-0.5 * sq((zs_at[k][i] - zr) / w)) / (w * sqrt(math::TAU));
            power[i] += math::cos(th0) * dth * g * math::pow(10.0, -loss_at[k][i] / 10.0) / r;
        }
    }
    for i in 1..n {
        out[i] = (-10.0 * math::log10(power[i].max(1e-30))) as f32;
    }
    out[0] = 0.0;
    out
}

/// Loss (dB) of one bounce on the sea floor at a grazing angle (rad), water sound speed `cw`
/// at the floor: Rayleigh reflection on the fluid half-space `BOTTOM` (complex sound speed
/// for its attenuation). Almost nothing is lost below the critical angle (about 25°).
pub fn bottom_loss(graze: f64, cw: f64) -> f64 {
    let (cb, m, alpha) = BOTTOM;
    // δ = α / (40 π log₁₀ e)
    let delta = alpha / (40.0 * math::PI * std::f64::consts::LOG10_E);
    // n = cw / cb · (1 + iδ); s = sqrt(n² − cos²θ), complex.
    let (nr, ni) = (cw / cb, cw / cb * delta);
    let c2 = sq(math::cos(graze));
    let (ar, ai) = (nr * nr - ni * ni - c2, 2.0 * nr * ni);
    let mag = sqrt(sqrt(ar * ar + ai * ai));
    let ang = 0.5 * math::atan2(ai, ar);
    let (sr, si) = (mag * math::cos(ang), mag * math::sin(ang));
    let ms = m * math::sin(graze);
    // R = (ms − s) / (ms + s)
    let num = sq(ms - sr) + sq(si);
    let den = sq(ms + sr) + sq(si);
    -10.0 * math::log10((num / den.max(1e-30)).max(1e-12))
}

/// Transmission loss at a range (m), linear in the table.
pub fn tl_at(table: &[f32], r: f64) -> f64 {
    let x = r / TL_STEP;
    let i = x.floor() as usize;
    if i + 1 >= table.len() { return f64::from(table[table.len() - 1]) + 20.0 * math::log10(r / TL_MAX).max(0.0); }
    let k = x - i as f64;
    f64::from(table[i]) * (1.0 - k) + f64::from(table[i + 1]) * k
}

/// Quantisation of the stored tables (decision of P, 22/11/2026): one byte per value, 0.5 dB
/// steps from 40 dB (the loss at 100 m); 167.5 dB and more is stored as 167.5 (no sonar hears
/// through that). The value at 0 m is not stored.
pub const TLQ_BASE: f64 = 40.0;
pub const TLQ_STEP: f64 = 0.5;

/// Ranges kept in a stored table (decision of P, 22/11/2026), as indices into the 250 m table:
/// every 250 m to 5 km, every 500 m to 20 km, every kilometre to 60 km (90 values).
pub fn tl_grid() -> &'static [usize] {
    static GRID: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    GRID.get_or_init(|| {
        let n = (TL_MAX / TL_STEP) as usize;
        let mut g: Vec<usize> = (1..=20).collect();
        g.extend((22..=80).step_by(2));
        g.extend((84..=n).step_by(4));
        g
    })
}

/// Stored form of a full table: the values at `tl_grid`, quantised.
pub fn quantise(table: &[f32]) -> Vec<u8> {
    tl_grid().iter().map(|&i| ((f64::from(table[i.min(table.len() - 1)]) - TLQ_BASE) / TLQ_STEP).round().clamp(0.0, 255.0) as u8).collect()
}

/// Loss (dB) at a range (m) in a stored table, linear between the kept ranges (0 dB at 0 m).
pub fn tlq_at(q: &[u8], r: f64) -> f64 {
    let g = tl_grid();
    let val = |k: usize| TLQ_BASE + TLQ_STEP * f64::from(q[k]);
    let x = r / TL_STEP;
    let last = g.len().min(q.len()) - 1;
    if x >= g[last] as f64 { return val(last) + 20.0 * math::log10(r / TL_MAX).max(0.0); }
    // First kept range at or beyond x.
    let k = g.partition_point(|&i| (i as f64) < x);
    let (x0, v0) = if k == 0 { (0.0, 0.0) } else { (g[k - 1] as f64, val(k - 1)) };
    let (x1, v1) = (g[k] as f64, val(k));
    v0 + (v1 - v0) * (x - x0) / (x1 - x0)
}

/// Lossless coding of a stored table for the file: first value, then the difference to the
/// previous one (wrapping); the differences are mostly 0 or 1 and compress well.
pub fn delta_encode(q: &[u8]) -> Vec<u8> {
    let mut prev = 0u8;
    q.iter().map(|&v| { let d = v.wrapping_sub(prev); prev = v; d }).collect()
}
pub fn delta_decode(d: &[u8]) -> Vec<u8> {
    let mut prev = 0u8;
    d.iter().map(|&x| { prev = prev.wrapping_add(x); prev }).collect()
}

/// Profile of a cell as used for its tables (decision of P, 22/11/2026): sound speeds rounded to
/// `PROFILE_DC` so that cells of the same water share one set of tables; its content hash names
/// those tables.
pub const PROFILE_DC: f64 = 0.5;
pub fn canonical_profile(profile: &[(f64, f64)]) -> (u64, Vec<(f64, f64)>) {
    let p: Vec<(f64, f64)> = profile.iter().map(|&(z, c)| (z, (c / PROFILE_DC).round() * PROFILE_DC)).collect();
    let mut bytes = Vec::with_capacity(p.len() * 16);
    for (z, c) in &p { bytes.extend_from_slice(&z.to_le_bytes()); bytes.extend_from_slice(&c.to_le_bytes()); }
    (fnv1a(&bytes), p)
}

/// Season of a month and the month whose climatology stands for it (decision of P, 22/11/2026):
/// winter (December to February, January), spring (April), summer (July), autumn (October).
pub fn season_of(month: u32) -> u8 { ((month % 12) / 3) as u8 }
pub const SEASON_MONTH: [u32; 4] = [1, 4, 7, 10];
/// Lot M30a (point 27.14): month of the climatology the sonars use for a month (its season's),
/// also used for the sonic layer the submarines hide under, so both see the same water.
pub fn propagation_month(month: u32) -> u32 { SEASON_MONTH[season_of(month) as usize % 4] }
/// Sea states of the stored tables; others are interpolated between them, in dB.
pub const TL_SEA_STATES: [f64; 3] = [0.0, 3.0, 6.0];

/// Month (1–12) of a Unix time (UTC).
pub fn month_of(unix_s: f64) -> u32 {
    let z = (unix_s / 86_400.0).floor() as i64 + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    (if mp < 10 { mp + 3 } else { mp - 9 }) as u32
}

/// Sonic layer depth (m) of a profile (point 26.3): depth of the near-surface maximum of the
/// sound speed, looked for in the top 400 m. Below it sound bends down and away from a hull
/// sonar above (shadow zone). `None` when the speed is greatest at the surface (no layer) or the
/// layer reaches the sea floor (mixed down to the bottom: nowhere to hide below it).
pub fn sonic_layer_depth(profile: &[(f64, f64)]) -> Option<f64> {
    let mut best: Option<(f64, f64)> = None;
    for &(z, c) in profile.iter().filter(|p| p.0 <= 400.0) {
        if best.is_none_or(|b| c > b.1) { best = Some((z, c)); }
    }
    let (z, _) = best?;
    let floor = profile.last().map_or(0.0, |p| p.0);
    (z >= 5.0 && z < floor).then_some(z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sonic_layer_is_the_near_surface_speed_maximum() {
        assert_eq!(sonic_layer_depth(&[(0.0, 1480.0), (40.0, 1485.0), (200.0, 1470.0), (300.0, 1475.0)]), Some(40.0));
        // Speed decreasing from the surface, isovelocity, or mixed down to the bottom: no layer.
        assert_eq!(sonic_layer_depth(&[(0.0, 1490.0), (50.0, 1480.0), (300.0, 1470.0)]), None);
        assert_eq!(sonic_layer_depth(&[(0.0, 1450.0), (100.0, 1450.0)]), None);
        assert_eq!(sonic_layer_depth(&[(0.0, 1450.0), (30.0, 1451.0)]), None);
    }

    #[test]
    fn isovelocity_shallow_water_spreads_between_spherical_and_cylindrical() {
        let p = vec![(0.0, 1450.0), (100.0, 1450.0)];
        let t = transmission_loss(&p, 30.0, 30.0, 3000.0, 2.0);
        let at = |r: f64| tl_at(&t, r);
        // 1 km: about spherical (60 dB); 20 km: well below spherical (86 dB), above cylindrical-ish.
        assert!((at(1000.0) - 60.0).abs() < 8.0, "{}", at(1000.0));
        assert!(at(20_000.0) < 86.0 && at(20_000.0) > 60.0, "{}", at(20_000.0));
        assert!(at(5_000.0) < at(20_000.0));
    }

    #[test]
    fn a_surface_duct_traps_sound_above_the_layer() {
        // Summer-like: warm, fast surface water over a cold layer: sound bends down, the shallow
        // receiver hears less far than a receiver below the layer from a deep source.
        let summer = vec![(0.0, 1485.0), (20.0, 1484.0), (40.0, 1440.0), (60.0, 1438.0), (90.0, 1450.0), (150.0, 1455.0)];
        let deep = transmission_loss(&summer, 60.0, 60.0, 3000.0, 2.0);
        let across = transmission_loss(&summer, 60.0, 5.0, 3000.0, 2.0);
        assert!(tl_at(&across, 15_000.0) > tl_at(&deep, 15_000.0) + 5.0, "{} {}", tl_at(&across, 15_000.0), tl_at(&deep, 15_000.0));
    }

    #[test]
    fn bottom_reflects_below_the_critical_angle() {
        let deg = math::DEG;
        assert!(bottom_loss(5.0 * deg, 1440.0) < 1.0, "{}", bottom_loss(5.0 * deg, 1440.0));
        assert!(bottom_loss(45.0 * deg, 1440.0) > 8.0, "{}", bottom_loss(45.0 * deg, 1440.0));
    }

    #[test]
    fn absorption_and_noise_are_sane() {
        assert!(absorption(200.0) < 0.02 && (absorption(10_000.0) - 0.9).abs() < 0.4);
        let ship = crate::naval::BALTIC_SHIPPING_DB;
        assert!(ambient_spectrum(3000.0, 4.0, ship) > ambient_spectrum(3000.0, 1.0, ship));
        assert!(ambient_spectrum(200.0, 2.0, ship) > ambient_spectrum(3000.0, 2.0, ship));
        // Knudsen, sea state 3 at 1 kHz.
        assert!((ambient_spectrum(1000.0, 3.0, ship) - 64.5).abs() < 0.5, "{}", ambient_spectrum(1000.0, 3.0, ship));
        assert_eq!(month_of(1_802_703_600.0), 2);
    }
}
