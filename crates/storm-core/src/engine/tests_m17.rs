//! Lot M17: modelling fixes from the register of remaining points (engine side).

use super::sense::{Fit, SensorKind, SensorModel, Signature, AIR, SURFACE};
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
