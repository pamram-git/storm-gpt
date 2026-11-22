//! Sun and Moon ephemerides, day/night and ground illumination (lot P3.7, level N4, no external
//! dependency).
//!
//! Positions follow P. Schlyter's method ("How to compute planetary positions"): Keplerian
//! elements with the main lunar perturbations, about 1′ for the Sun and 2′ for the Moon, which
//! keeps rise and set times within a minute at the latitudes of the theatre. Sidereal time from
//! Meeus (12.4). Times are UTC seconds since 1970 (Unix time); ΔT is taken as 69 s.
//! Rise/set use the standard altitudes: Sun −0°50′ (refraction and semi-diameter), Moon
//! 0.7275 × parallax − 0°34′ (geocentric altitude of the centre, Meeus ch. 15).

use crate::math::{asin, atan2, cos, sin, sqrt, DEG, PI};

/// ΔT = TT − UT (s), about 69 s in the 2020s.
pub const DELTA_T: f64 = 69.0;

/// Julian day (UT) of a Unix time.
pub fn julian_day(unix_s: f64) -> f64 { unix_s / 86_400.0 + 2_440_587.5 }

/// Unix time (UTC) of a calendar date and time.
pub fn unix_time(year: i32, month: u32, day: u32, hour: u32, min: u32, sec: f64) -> f64 {
    // Days from civil (H. Hinnant's algorithm).
    let (y, m) = if month <= 2 { (year - 1, month + 9) } else { (year, month - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe as u32 * 365 + yoe as u32 / 4 - yoe as u32 / 100 + doy;
    let days = era as i64 * 146_097 + doe as i64 - 719_468;
    days as f64 * 86_400.0 + f64::from(hour) * 3600.0 + f64::from(min) * 60.0 + sec
}

fn rev(x: f64) -> f64 { x - (x / 360.0).floor() * 360.0 }

/// Days since 2000 Jan 0.0 TT (Schlyter's d).
fn day_number(unix_s: f64) -> f64 { julian_day(unix_s + DELTA_T) - 2_451_543.5 }

fn obliquity(d: f64) -> f64 { (23.4393 - 3.563e-7 * d) * DEG }

/// Sun: ecliptic longitude (rad), distance (AU), mean anomaly and argument of perihelion (deg).
fn sun_ecliptic(d: f64) -> (f64, f64, f64, f64) {
    let w = 282.9404 + 4.70935e-5 * d;
    let e = 0.016709 - 1.151e-9 * d;
    let m = rev(356.0470 + 0.985_600_258_5 * d);
    let mr = m * DEG;
    let ea = mr + e * sin(mr) * (1.0 + e * cos(mr));
    let (xv, yv) = (cos(ea) - e, sqrt(1.0 - e * e) * sin(ea));
    let v = atan2(yv, xv);
    (v + w * DEG, sqrt(xv * xv + yv * yv), m, w)
}

fn to_equatorial(lon: f64, lat: f64, ecl: f64) -> (f64, f64) {
    let (x, y, z) = (cos(lat) * cos(lon), cos(lat) * sin(lon), sin(lat));
    let (ye, ze) = (y * cos(ecl) - z * sin(ecl), y * sin(ecl) + z * cos(ecl));
    (atan2(ye, x), atan2(ze, sqrt(x * x + ye * ye)))
}

/// Sun: right ascension, declination (rad), distance (AU).
pub fn sun(unix_s: f64) -> (f64, f64, f64) {
    let d = day_number(unix_s);
    let (lon, r, _, _) = sun_ecliptic(d);
    let (ra, dec) = to_equatorial(lon, 0.0, obliquity(d));
    (ra, dec, r)
}

/// Moon: right ascension, declination (rad), distance (Earth radii), ecliptic longitude (rad).
pub fn moon(unix_s: f64) -> (f64, f64, f64, f64) {
    let d = day_number(unix_s);
    let n = rev(125.1228 - 0.052_953_808_3 * d);
    let i = 5.1454;
    let w = rev(318.0634 + 0.164_357_322_3 * d);
    let a = 60.2666;
    let e = 0.054_900;
    let m = rev(115.3654 + 13.064_992_950_9 * d);
    let mr = m * DEG;
    let mut ea = mr + e * sin(mr) * (1.0 + e * cos(mr));
    for _ in 0..5 { ea -= (ea - e * sin(ea) - mr) / (1.0 - e * cos(ea)); }
    let (xv, yv) = (a * (cos(ea) - e), a * sqrt(1.0 - e * e) * sin(ea));
    let v = atan2(yv, xv);
    let mut r = sqrt(xv * xv + yv * yv);
    let (nr, ir, vw) = (n * DEG, i * DEG, v + w * DEG);
    let xh = r * (cos(nr) * cos(vw) - sin(nr) * sin(vw) * cos(ir));
    let yh = r * (sin(nr) * cos(vw) + cos(nr) * sin(vw) * cos(ir));
    let zh = r * sin(vw) * sin(ir);
    let mut lon = atan2(yh, xh) / DEG;
    let mut lat = atan2(zh, sqrt(xh * xh + yh * yh)) / DEG;
    // Main perturbations (degrees; distance in Earth radii).
    let (_, _, ms, ws) = sun_ecliptic(d);
    let ls = ms + ws;
    let lm = m + w + n;
    let dd = (lm - ls) * DEG;
    let f = (lm - n) * DEG;
    let (mm, msr) = (mr, ms * DEG);
    lon += -1.274 * sin(mm - 2.0 * dd) + 0.658 * sin(2.0 * dd) - 0.186 * sin(msr) - 0.059 * sin(2.0 * mm - 2.0 * dd)
        - 0.057 * sin(mm - 2.0 * dd + msr) + 0.053 * sin(mm + 2.0 * dd) + 0.046 * sin(2.0 * dd - msr)
        + 0.041 * sin(mm - msr) - 0.035 * sin(dd) - 0.031 * sin(mm + msr) - 0.015 * sin(2.0 * f - 2.0 * dd)
        + 0.011 * sin(mm - 4.0 * dd);
    lat += -0.173 * sin(f - 2.0 * dd) - 0.055 * sin(mm - f - 2.0 * dd) - 0.046 * sin(mm + f - 2.0 * dd)
        + 0.033 * sin(f + 2.0 * dd) + 0.017 * sin(2.0 * mm + f);
    r += -0.58 * cos(mm - 2.0 * dd) - 0.46 * cos(2.0 * dd);
    let (lon, lat) = (lon * DEG, lat * DEG);
    let (ra, dec) = to_equatorial(lon, lat, obliquity(d));
    (ra, dec, r, lon)
}

/// Illuminated fraction of the Moon's disc (0 new, 1 full).
pub fn moon_illumination(unix_s: f64) -> f64 {
    let d = day_number(unix_s);
    let (slon, _, _, _) = sun_ecliptic(d);
    let (ra, dec, _, _) = moon(unix_s);
    let (sra, sdec, _) = sun(unix_s);
    let _ = slon;
    // Elongation from the equatorial positions.
    let c = sin(dec) * sin(sdec) + cos(dec) * cos(sdec) * cos(ra - sra);
    (1.0 - c.clamp(-1.0, 1.0)) / 2.0
}

/// Greenwich mean sidereal time (rad), Meeus 12.4.
pub fn gmst(unix_s: f64) -> f64 {
    let jd = julian_day(unix_s);
    let t = (jd - 2_451_545.0) / 36_525.0;
    let deg = 280.460_618_37 + 360.985_647_366_29 * (jd - 2_451_545.0) + 0.000_387_933 * t * t - t * t * t / 38_710_000.0;
    rev(deg) * DEG
}

/// Altitude (rad) of a body at (ra, dec) seen from (lat, lon) in radians.
pub fn altitude(ra: f64, dec: f64, lat: f64, lon: f64, unix_s: f64) -> f64 {
    let ha = gmst(unix_s) + lon - ra;
    asin((sin(lat) * sin(dec) + cos(lat) * cos(dec) * cos(ha)).clamp(-1.0, 1.0))
}

/// Altitudes (rad) of the Sun and of the Moon's centre (geocentric), and the Moon's horizontal
/// parallax (rad).
pub fn sun_moon_altitudes(lat: f64, lon: f64, unix_s: f64) -> (f64, f64, f64) {
    Sky::at(unix_s).altitudes(lat, lon)
}

/// Positions of the Sun and the Moon at one instant, computed once and used for many places
/// (lot P10.78, performance): the same arithmetic as `sun_moon_altitudes`.
#[derive(Clone, Copy, Debug)]
pub struct Sky { t: f64, sra: f64, sdec: f64, mra: f64, mdec: f64, mr: f64 }
impl Sky {
    pub fn at(unix_s: f64) -> Sky {
        let (sra, sdec, _) = sun(unix_s);
        let (mra, mdec, mr, _) = moon(unix_s);
        Sky { t: unix_s, sra, sdec, mra, mdec, mr }
    }
    /// Sun and Moon altitudes (rad) and the Moon's horizontal parallax at a place.
    pub fn altitudes(&self, lat: f64, lon: f64) -> (f64, f64, f64) {
        (altitude(self.sra, self.sdec, lat, lon, self.t), altitude(self.mra, self.mdec, lat, lon, self.t), asin(1.0 / self.mr))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body { Sun, Moon }

/// Altitude above the standard rise/set altitude (rad): positive when the body is "up".
fn above_horizon(body: Body, lat: f64, lon: f64, t: f64) -> f64 {
    match body {
        Body::Sun => { let (ra, dec, _) = sun(t); altitude(ra, dec, lat, lon, t) + 50.0 / 60.0 * DEG }
        Body::Moon => {
            let (ra, dec, r, _) = moon(t);
            let h0 = 0.7275 * asin(1.0 / r) - 34.0 / 60.0 * DEG;
            altitude(ra, dec, lat, lon, t) - h0
        }
    }
}

/// Rise and set times (Unix s) within [t0, t0 + 1 day): (rises, sets), found every 10 minutes and
/// refined by bisection to the second.
pub fn rise_set(body: Body, lat: f64, lon: f64, t0: f64) -> (Vec<f64>, Vec<f64>) {
    let (mut rises, mut sets) = (vec![], vec![]);
    let step = 600.0;
    let mut a = above_horizon(body, lat, lon, t0);
    let mut t = t0;
    while t < t0 + 86_400.0 {
        let tn = t + step;
        let b = above_horizon(body, lat, lon, tn);
        if (a < 0.0) != (b < 0.0) {
            let (mut lo, mut hi) = (t, tn);
            while hi - lo > 0.5 {
                let mid = 0.5 * (lo + hi);
                if (above_horizon(body, lat, lon, mid) < 0.0) == (a < 0.0) { lo = mid } else { hi = mid }
            }
            if a < 0.0 { rises.push(0.5 * (lo + hi)) } else { sets.push(0.5 * (lo + hi)) }
        }
        a = b;
        t = tn;
    }
    (rises, sets)
}

/// Illuminance on the ground (lux) from the Sun, the Moon and the night sky, under a cloud cover
/// (0–1). Sun above the horizon: clear-sky curve E ≈ 128 000 × sin h × 0.85^(1/sin h) plus diffuse
/// light; twilight: log-linear from 400 lux at 0° through 3.4 lux at −6° and 0.008 lux at −12°
/// to the night sky; Moon: 0.27 lux at full moon high in the sky, scaled by its phase and height.
/// Clouds divide the light by up to ten (Kasten–Czeplak factor).
pub fn illuminance(sun_alt: f64, moon_alt: f64, moon_fraction: f64, cloud_cover: f64) -> f64 {
    let hs = sun_alt / DEG;
    let sun_lux = if hs > 0.0 {
        let s = sin(sun_alt).max(0.02);
        128_000.0 * s * crate::math::pow(0.85, 1.0 / s) + 400.0 + 15_000.0 * s
    } else if hs > -18.0 {
        // log10(E) through (0°, 2.6), (−6°, 0.53), (−12°, −2.1), (−18°, −3.3).
        let pts = [(0.0, 2.602), (-6.0, 0.531), (-12.0, -2.097), (-18.0, -3.3)];
        let k = pts.windows(2).find(|w| hs <= w[0].0 && hs >= w[1].0).expect("between 0 and −18");
        let f = (hs - k[0].0) / (k[1].0 - k[0].0);
        crate::math::pow(10.0, k[0].1 + f * (k[1].1 - k[0].1))
    } else { 0.0 };
    let moon_lux = if moon_alt > 0.0 { 0.27 * moon_fraction.clamp(0.0, 1.0) * crate::math::pow(sin(moon_alt), 0.6) } else { 0.0 };
    let night = 0.0005;
    let clouds = 1.0 - 0.9 * crate::math::pow(cloud_cover.clamp(0.0, 1.0), 3.4);
    (sun_lux + moon_lux + night) * clouds
}

/// Sub-solar point (lat, lon in radians) at a time: where the Sun is at the zenith.
pub fn subsolar(unix_s: f64) -> (f64, f64) {
    let (ra, dec, _) = sun(unix_s);
    (dec, crate::math::wrap_pi(ra - gmst(unix_s)))
}

const _: f64 = PI;

#[cfg(test)]
mod tests {
    use super::*;

    const KAL: (f64, f64) = (54.70649 * DEG, 20.51095 * DEG);

    /// Local (UTC+2) clock time in minutes of a Unix time.
    fn local_min(t: f64) -> f64 { ((t + 2.0 * 3600.0).rem_euclid(86_400.0)) / 60.0 }

    #[test]
    fn calendar_and_sidereal_time() {
        assert_eq!(unix_time(1970, 1, 1, 0, 0, 0.0), 0.0);
        assert_eq!(unix_time(2000, 1, 1, 12, 0, 0.0), 946_728_000.0);
        // Meeus example 12.a: 1987 April 10, 0h UT, GMST = 13h10m46.3668s.
        let g = gmst(unix_time(1987, 4, 10, 0, 0, 0.0)) / DEG / 15.0;
        assert!((g - (13.0 + 10.0 / 60.0 + 46.3668 / 3600.0)).abs() < 1e-6, "{g}");
    }

    fn hms(h: u32, m: u32, s: u32) -> f64 { f64::from(h * 60 + m) + f64::from(s) / 60.0 }

    /// Rise and set at Kaliningrad against PyEphem 4 (XEphem: VSOP87 Sun, ELP 2000 Moon), same
    /// conventions (horizon −34′, upper limb, no observer height): within 1 minute; the P3
    /// criterion is 2 minutes.
    #[test]
    fn rise_set_against_reference_ephemeris() {
        let sun = [((2026, 1, 1), (9, 0, 60), (16, 22, 12)), ((2026, 3, 20), (6, 40, 40), (18, 51, 17)),
                   ((2026, 6, 21), (4, 0, 37), (21, 18, 54)), ((2026, 9, 23), (6, 25, 5), (18, 34, 30)),
                   ((2026, 12, 21), (8, 59, 6), (16, 12, 53)), ((2027, 2, 15), (8, 0, 23), (17, 44, 36))];
        let moon = [((2026, 8, 1), (21, 27, 18), (7, 58, 25)), ((2026, 8, 30), (19, 52, 34), (8, 25, 49)),
                    ((2027, 1, 10), (10, 14, 9), (19, 28, 1)), ((2027, 2, 15), (10, 24, 58), (4, 6, 11)),
                    ((2027, 2, 20), (17, 25, 28), (7, 36, 2)), ((2027, 5, 5), (3, 53, 1), (19, 39, 15))];
        for (body, refs) in [(Body::Sun, sun), (Body::Moon, moon)] {
            for ((y, m, d), (rh, rm, rs), (sh, sm, ss)) in refs {
                let t0 = unix_time(y, m, d, 0, 0, 0.0) - 2.0 * 3600.0;
                let (r, s) = rise_set(body, KAL.0, KAL.1, t0);
                let (dr, ds) = (local_min(r[0]) - hms(rh, rm, rs), local_min(s[0]) - hms(sh, sm, ss));
                assert!(dr.abs() <= 1.0 && ds.abs() <= 1.0, "{body:?} {y}-{m}-{d}: rise {dr:+.2} min, set {ds:+.2} min");
            }
        }
        // Full Moon on 2026-07-29 (≈ 1), new Moon on 2026-08-12 (≈ 0).
        assert!(moon_illumination(unix_time(2026, 7, 29, 14, 0, 0.0)) > 0.99);
        assert!(moon_illumination(unix_time(2026, 8, 12, 17, 0, 0.0)) < 0.01);
    }

    /// Sunrise and sunset at Kaliningrad as published to the minute (sunrisesunsettime.org, 2026):
    /// within 3 minutes. That site's sunsets run 2 to 3 minutes later than the reference
    /// ephemeris in summer (its own conventions), hence the wider bound.
    #[test]
    fn sun_rise_set_published_tables() {
        let refs = [((2026, 1, 1), (9, 2), (16, 22)), ((2026, 2, 28), (7, 32), (18, 11)), ((2026, 3, 31), (6, 14), (19, 12)),
                    ((2026, 6, 1), (4, 10), (21, 4)), ((2026, 8, 31), (5, 43), (19, 35)), ((2026, 10, 31), (7, 39), (17, 6)),
                    ((2026, 12, 1), (8, 38), (16, 18))];
        for ((y, m, d), (rh, rm), (sh, sm)) in refs {
            let t0 = unix_time(y, m, d, 0, 0, 0.0) - 2.0 * 3600.0;
            let (r, s) = rise_set(Body::Sun, KAL.0, KAL.1, t0);
            let (dr, ds) = (local_min(r[0]) - hms(rh, rm, 0), local_min(s[0]) - hms(sh, sm, 0));
            assert!(dr.abs() <= 3.0 && ds.abs() <= 3.0, "{y}-{m}-{d}: rise {dr:+.1} min, set {ds:+.1} min");
        }
    }

    #[test]
    fn illuminance_levels() {
        let e = |h: f64| illuminance(h * DEG, -1.0, 0.0, 0.0);
        assert!(e(60.0) > 80_000.0 && e(60.0) < 120_000.0);
        assert!((e(-6.0) - 3.4).abs() < 0.1 && (e(-12.0) - 0.008).abs() < 0.001);
        assert!(e(-30.0) < 0.001);
        let full = illuminance(-30.0 * DEG, 60.0 * DEG, 1.0, 0.0);
        assert!(full > 0.2 && full < 0.3);
        assert!(illuminance(30.0 * DEG, -1.0, 0.0, 1.0) < 0.15 * e(30.0));
    }
}
