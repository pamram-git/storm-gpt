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
}

/// No ocean data: an isovelocity sea 100 m deep.
pub struct Isovelocity;
impl OceanEnv for Isovelocity {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (100.0, 1450.0)] }
}

/// Centre frequencies (Hz) of the four DB3K noise bands: VLF, LF, MF, HF.
pub const BAND_HZ: [f64; 4] = [200.0, 3_000.0, 7_500.0, 20_000.0];
/// Widths (Hz) of the bands, to turn a spectrum level into a band level.
pub const BAND_WIDTH: [f64; 4] = [1_000.0, 4_000.0, 5_000.0, 10_000.0];

/// Absorption (dB/km) at a frequency (Hz), Thorp's formula.
pub fn absorption(f: f64) -> f64 {
    let k = sq(f / 1000.0);
    0.11 * k / (1.0 + k) + 44.0 * k / (4100.0 + k) + 2.75e-4 * k + 0.003
}

/// Ambient noise spectrum level (dB re 1 µPa²/Hz) at a frequency (Hz): wind by sea state
/// (Knudsen–Wenz) and the heavy shipping of the Baltic below 1 kHz.
pub fn ambient_spectrum(f: f64, sea_state: f64) -> f64 {
    let fk = (f / 1000.0).max(0.05);
    let wind = 51.0 + 7.5 * sqrt(sea_state.max(0.0)) * 2.0 - 17.0 * math::log10(fk);
    let shipping = if f < 1000.0 { 75.0 - 20.0 * math::log10((f / 100.0).max(0.5)) } else { 0.0 };
    10.0 * math::log10(math::pow(10.0, wind / 10.0) + math::pow(10.0, shipping / 10.0))
}

/// Range step of the tables (m) and their extent.
pub const TL_STEP: f64 = 250.0;
pub const TL_MAX: f64 = 60_000.0;
/// Loss per bottom bounce above the critical angle (dB) and per surface bounce per sea state (dB, at 10° and above).
pub const BOTTOM_LOSS: f64 = 6.0;
pub const SURFACE_LOSS_PER_SS: f64 = 0.5;

/// Transmission loss (dB) from a source at depth `zs` to a receiver at depth `zr` (m), every
/// `TL_STEP` metres up to `TL_MAX`, in a profile (depth, speed) ending at the sea floor, at a
/// frequency `f` (Hz) and sea state `ss`.
pub fn transmission_loss(profile: &[(f64, f64)], zs: f64, zr: f64, f: f64, ss: f64) -> Vec<f32> {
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
                    // Below the critical angle (about 15° on Baltic sands and muds) little is lost.
                    let g = graze(floor);
                    loss_db += if g < 15.0 { 0.3 + 0.1 * g } else { BOTTOM_LOSS };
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
    let alpha = absorption(f) / 1000.0;
    for i in 1..n {
        let r = i as f64 * TL_STEP;
        out[i] = (-10.0 * math::log10(power[i].max(1e-30)) + alpha * r) as f32;
    }
    out[0] = 0.0;
    out
}

/// Transmission loss at a range (m), linear in the table.
pub fn tl_at(table: &[f32], r: f64) -> f64 {
    let x = r / TL_STEP;
    let i = x.floor() as usize;
    if i + 1 >= table.len() { return f64::from(table[table.len() - 1]) + 20.0 * math::log10(r / TL_MAX).max(0.0); }
    let k = x - i as f64;
    f64::from(table[i]) * (1.0 - k) + f64::from(table[i + 1]) * k
}

/// Month (1–12) of a Unix time (UTC).
pub fn month_of(unix_s: f64) -> u32 {
    let z = (unix_s / 86_400.0).floor() as i64 + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    (if mp < 10 { mp + 3 } else { mp - 9 }) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn absorption_and_noise_are_sane() {
        assert!(absorption(200.0) < 0.02 && (absorption(10_000.0) - 0.9).abs() < 0.4);
        assert!(ambient_spectrum(3000.0, 4.0) > ambient_spectrum(3000.0, 1.0));
        assert!(ambient_spectrum(200.0, 2.0) > ambient_spectrum(3000.0, 2.0));
        assert_eq!(month_of(1_802_703_600.0), 2);
    }
}
