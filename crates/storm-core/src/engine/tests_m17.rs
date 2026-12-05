//! Lot M17: modelling fixes from the register of remaining points (engine side).

use super::sense::{Fit, SensorKind, SensorModel, Signature, SonarPhys, AIR, SUBSURFACE, SURFACE};
use super::*;
use crate::math::DEG;

fn sensor(kind: SensorKind, domains: u8, range: f64) -> SensorModel {
    SensorModel { name: format!("{kind:?}"), kind, domains, range_max: range, scan: 1.0, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: None, esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar: None }
}

fn still(id: u32, side: u8, lat: f64, alt: f64, motion: Motion) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt, hdg: 0.0, max_speed: 10.0, motion, spd: 0.0, fuel: 100_000.0, home: None }
}

// --- Point 24.36 (a): the airframe is seen by thermal imagers, not by infrared seekers ---

/// A thermal imager at night against a target 1.2 km away at `alt` whose stored infrared range
/// (engine heat) is 100 m and whose visual range (airframe) is `visual`.
fn thermal_sees(alt: f64, visual: f64) -> bool {
    let mut e = Engine::new(17);
    e.set_start(crate::astro::unix_time(2027, 12, 21, 23, 0, 0.0));
    let flir = e.add_sensor_model(sensor(SensorKind::Infrared, AIR | SURFACE, 30_000.0));
    e.spawn(still(1, 0, 55.0, 0.0, Motion::Kinematic)).unwrap();
    e.spawn(still(2, 1, 55.0 + 1.2 / 111.2, alt, Motion::Kinematic)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: flir, on: true }]).unwrap();
    let sig = e.add_signature(Signature { visual: [visual; 4], visual_class: [visual / 4.0; 4], ir: [100.0; 4], ir_class: [65.0; 4], ..Default::default() });
    e.set_signature(UnitId(2), sig).unwrap();
    e.run_until(Tick(100 * 30));
    e.picture(0).tracks.values().any(|t| t.src == UnitId(2) && t.by & SensorKind::Infrared.bit() != 0 && t.last.0 + 300 > e.tick().0)
}

#[test]
fn a_thermal_imager_sees_a_cold_drone_by_its_airframe() {
    // A small electric drone at 300 m: its heat (100 m) is far too weak, its airframe (3 km by
    // eye) is seen by the thermal imager, at night too.
    assert!(thermal_sees(300.0, 3000.0));
    assert!(!thermal_sees(300.0, 0.0));
    // Not for a target on the surface: the airframe term is the aircraft's against the sky.
    assert!(!thermal_sees(0.0, 3000.0));
    // The term itself: the larger of heat and airframe, scaled alike.
    let sg = Signature { visual: [3000.0; 4], visual_class: [750.0; 4], ..Default::default() };
    assert_eq!(super::sense::thermal_airframe(&sg, 0.0, 0.0, 0.5, 100.0, 65.0), (1500.0, 375.0));
    assert_eq!(super::sense::thermal_airframe(&sg, 0.0, 0.0, 1.0, 5000.0, 900.0), (5000.0, 900.0));
}

// --- Point 1.6: a submarine on battery radiates (sub-battery-noise-v1) ---

#[test]
fn battery_noise_follows_the_machinery_floor_then_the_fifth_power_of_speed() {
    use super::sense::{submarine_battery_noise, SUB_BATTERY_SL_1KHZ};
    let kt = 1852.0 / 3600.0;
    let at_1k = |v: f64| submarine_battery_noise(v)[1][0] + 20.0 * crate::math::log10(3.0);
    // Quiet at patrol speeds: the machinery floor of 90 dB at 1 kHz.
    assert!((at_1k(0.0) - SUB_BATTERY_SL_1KHZ).abs() < 1e-9);
    assert!(at_1k(3.0 * kt) - SUB_BATTERY_SL_1KHZ < 0.2);
    // 7.5 dB louder at 8 kn (Miasnikov: 5 to 10 dB), about 27 dB at 20 kn.
    assert!((at_1k(8.0 * kt) - SUB_BATTERY_SL_1KHZ - 7.5).abs() < 0.1, "{}", at_1k(8.0 * kt));
    assert!((at_1k(20.0 * kt) - SUB_BATTERY_SL_1KHZ - 26.6).abs() < 0.3, "{}", at_1k(20.0 * kt));
    // −20 log f between the bands, same on every aspect.
    let n = submarine_battery_noise(2.0);
    assert!((n[0][0] - n[1][0] - 20.0 * crate::math::log10(15.0)).abs() < 1e-9);
    assert!(n.iter().all(|b| b.iter().all(|x| *x == b[0])));
}

struct Isovelocity;
impl crate::acoustic::OceanEnv for Isovelocity {
    fn profile(&self, _lat: f64, _lon: f64, _m: u32) -> Vec<(f64, f64)> { vec![(0.0, 1430.0), (50.0, 1430.5), (70.0, 1440.0), (100.0, 1448.0), (150.0, 1452.0)] }
}

/// Hits of a towed array (VLF and LF, 15 m) on a Kilo at 60 m, `km` away, in two minutes, with
/// the noise of its signature `noise` (none: the reconstructed base) at `kn` knots.
fn towed_array_hits(km: f64, noise: [f64; 4], kn: f64, snorkel: bool) -> u32 {
    let mut e = Engine::new(8);
    e.set_ocean(std::sync::Arc::new(Isovelocity));
    let mut m = sensor(SensorKind::SonarPassive, SURFACE | SUBSURFACE, 40_000.0);
    m.sonar = Some(SonarPhys { di: 20.0, rd_passive: 0.0, rd_active: 10.0, sl_active: 0.0, bands: 0b0011, active_band: 1, depth: 15.0, self_noise: 45.0, hull: false });
    let sonar = e.add_sensor_model(m);
    let kilo = e.add_sea_model(crate::naval::test_kilo());
    e.spawn(still(1, 0, 55.0, 0.0, Motion::Kinematic)).unwrap();
    let speed = kn * 1852.0 / 3600.0;
    let mut s = still(2, 1, 55.0 + km / 111.2, if snorkel { -10.0 } else { -60.0 }, Motion::Sea(kilo));
    s.spd = speed;
    e.spawn(s).unwrap();
    e.submit(Command::SetSpeed { unit: UnitId(2), speed });
    e.fit_sensors(UnitId(1), vec![Fit { model: sonar, on: true }]).unwrap();
    let sub = e.add_signature(Signature { noise: noise.map(|x| [x; 4]), ..Default::default() });
    e.set_signature(UnitId(2), sub).unwrap();
    e.run_until(Tick(100 * 120));
    e.picture(0).tracks.values().filter(|t| t.src == UnitId(2)).map(|t| t.hits).max().unwrap_or(0)
}

#[test]
fn a_submarine_on_battery_without_published_noise_is_heard_at_short_range() {
    // The reconstructed base gives no radiated noise for any submarine: on battery it now takes
    // sub-battery-noise-v1, heard by a towed array within a few kilometres, not at 30.
    let none = [0.0; 4];
    let near = towed_array_hits(2.0, none, 3.0, false);
    assert!(near > 40, "{near}");
    assert!(towed_array_hits(30.0, none, 3.0, false) < 8);
    // Faster is louder: heard further.
    assert!(towed_array_hits(12.0, none, 12.0, false) > towed_array_hits(12.0, none, 3.0, false));
    // A signature with its own noise keeps it (a silent one stays silent to the ear test below).
    let quiet = [40.0, 10.0, 5.0, 1.0];
    assert!(towed_array_hits(2.0, quiet, 3.0, false) < near);
    // Snorkelling on the diesels: sub-noise-v1 since lot M18 (point 1.6 bis), louder than on
    // battery (it was silent before). See tests_m18.
    assert!(towed_array_hits(2.0, none, 3.0, true) >= near);
}

