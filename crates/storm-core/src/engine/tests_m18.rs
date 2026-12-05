//! Lot M18: interface hooks and modelling fixes from the register of remaining points (engine side).

use super::sense::{Fit, SensorKind, SensorModel, Signature, SonarPhys, SUBSURFACE, SURFACE};
use super::*;
use crate::math::DEG;

fn sensor(kind: SensorKind, domains: u8, range: f64) -> SensorModel {
    SensorModel { name: format!("{kind:?}"), kind, domains, range_max: range, scan: 1.0, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: None, esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar: None }
}

fn still(id: u32, side: u8, lat: f64, alt: f64, motion: Motion) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt, hdg: 0.0, max_speed: 10.0, motion, spd: 0.0, fuel: 100_000.0, home: None }
}

// --- Point 26.2: air tactics set from the interface and read back by it ---

#[test]
fn air_tactics_set_by_the_player_are_read_back_by_side_and_by_unit() {
    use super::airtactics::{CRANK, EMCON, NOTCH, PROFILE};
    let mut e = Engine::new(18);
    e.spawn(still(1, 0, 55.0, 8000.0, Motion::Kinematic)).unwrap();
    e.spawn(still(2, 0, 55.1, 8000.0, Motion::Kinematic)).unwrap();
    e.spawn(still(3, 1, 56.0, 8000.0, Motion::Kinematic)).unwrap();
    // All on by default.
    assert!((0..4).all(|k| e.air_tactic_on(UnitId(1), k)));
    // The side switches the emission control off; one aircraft switches the crank off and the
    // emission control back on; another side's unit cannot be set by side 0.
    e.submit(Command::SetAirTactic { side: 0, unit: None, tactic: EMCON as u8, on: Some(false) });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: CRANK as u8, on: Some(false) });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: EMCON as u8, on: Some(true) });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(3)), tactic: NOTCH as u8, on: Some(false) });
    e.run_until(Tick(100));
    assert_eq!(e.air_tactics().sides.get(&0), Some(&[0, 0, 2, 0]));
    assert_eq!(e.air_tactics().units.get(&UnitId(1)), Some(&[2, 0, 1, 0]));
    assert!(!e.air_tactics().units.contains_key(&UnitId(3)));
    let on = |e: &Engine, u: u32| [CRANK, NOTCH, EMCON, PROFILE].map(|k| e.air_tactic_on(UnitId(u), k));
    assert_eq!(on(&e, 1), [false, true, true, true]);
    assert_eq!(on(&e, 2), [true, true, false, true]);
    assert_eq!(on(&e, 3), [true, true, true, true]);
    // Back to inherited: the unit's entry goes once all its settings are inherited again.
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: CRANK as u8, on: None });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: EMCON as u8, on: None });
    e.run_until(Tick(200));
    assert!(!e.air_tactics().units.contains_key(&UnitId(1)));
    assert_eq!(on(&e, 1), [true, true, false, true]);
}

// --- Point 1.6 bis: snorkelling and nuclear submarines radiate (sub-noise-v1) ---

struct Isovelocity;
impl crate::acoustic::OceanEnv for Isovelocity {
    fn profile(&self, _lat: f64, _lon: f64, _m: u32) -> Vec<(f64, f64)> { vec![(0.0, 1430.0), (50.0, 1430.5), (70.0, 1440.0), (100.0, 1448.0), (150.0, 1452.0)] }
}

/// A nuclear attack submarine of the tests: one reactor plant at any depth.
fn test_ssn() -> crate::naval::SeaModel {
    use crate::naval::{Plant, PlantBand, SeaModel, Store};
    const KT: f64 = 1852.0 / 3600.0;
    SeaModel { submarine: true, length: 110.0, fuel_max: 0.0, battery_max: 5000.0, aip_max: 0.0, max_depth: -450.0, snorkel: -20.0, lithium: false,
        plants: vec![Plant { store: Store::Unlimited, bands: vec![PlantBand { lo: -450.0, hi: 0.0, rows: vec![(5.0 * KT, 0.0), (30.0 * KT, 0.0)] }] }] }
}

/// Hits of a towed array (VLF and LF, 15 m) in two minutes on a submarine of model `sub`
/// (no radiated noise in its signature, as the reconstructed base) `km` away at `depth` (m,
/// negative) and `kn` knots.
fn heard(sub: crate::naval::SeaModel, km: f64, depth: f64, kn: f64) -> u32 {
    let mut e = Engine::new(8);
    e.set_ocean(std::sync::Arc::new(Isovelocity));
    // Point 26.14: the depth is held for the measurement (no depth reflex).
    e.submit(Command::SetSubReflex { side: 1, unit: None, on: Some(false) });
    let mut m = sensor(SensorKind::SonarPassive, SURFACE | SUBSURFACE, 40_000.0);
    m.sonar = Some(SonarPhys { di: 20.0, rd_passive: 0.0, rd_active: 10.0, sl_active: 0.0, bands: 0b0011, active_band: 1, depth: 15.0, self_noise: 45.0, hull: false });
    let sonar = e.add_sensor_model(m);
    let model = e.add_sea_model(sub);
    e.spawn(still(1, 0, 55.0, 0.0, Motion::Kinematic)).unwrap();
    let speed = kn * 1852.0 / 3600.0;
    let mut s = still(2, 1, 55.0 + km / 111.2, depth, Motion::Sea(model));
    s.spd = speed;
    e.spawn(s).unwrap();
    e.submit(Command::SetSpeed { unit: UnitId(2), speed });
    e.fit_sensors(UnitId(1), vec![Fit { model: sonar, on: true }]).unwrap();
    let sig = e.add_signature(Signature::default());
    e.set_signature(UnitId(2), sig).unwrap();
    e.run_until(Tick(100 * 120));
    e.picture(0).tracks.values().filter(|t| t.src == UnitId(2)).map(|t| t.hits).max().unwrap_or(0)
}

#[test]
fn sub_noise_floors_by_plant() {
    use super::sense::{submarine_battery_noise, submarine_noise, SUB_BATTERY_SL_1KHZ, SUB_DIESEL_SL_1KHZ, SUB_NUCLEAR_SL_1KHZ};
    let kt = 1852.0 / 3600.0;
    let at_1k = |n: [[f64; 4]; 4]| n[1][0] + 20.0 * crate::math::log10(3.0);
    // At rest: the machinery floors (battery 90, nuclear 99.5, diesels 110 dB at 1 kHz).
    assert!((at_1k(submarine_noise(SUB_DIESEL_SL_1KHZ, 0.0)) - 110.0).abs() < 1e-9);
    assert!((at_1k(submarine_noise(SUB_NUCLEAR_SL_1KHZ, 0.0)) - 99.5).abs() < 1e-9);
    // With the battery floor, the same law as sub-battery-noise-v1.
    for v in [0.0, 4.0, 8.0, 20.0] {
        assert!((at_1k(submarine_noise(SUB_BATTERY_SL_1KHZ, v * kt)) - at_1k(submarine_battery_noise(v * kt))).abs() < 1e-9);
    }
    // The flow noise rises above the nuclear floor at speed: about 5 dB louder at 12 kn, 18 dB at 20 kn.
    let dn = |v: f64| at_1k(submarine_noise(SUB_NUCLEAR_SL_1KHZ, v * kt)) - SUB_NUCLEAR_SL_1KHZ;
    assert!(dn(3.0) < 0.1 && dn(12.0) > 4.0 && dn(12.0) < 7.0 && dn(20.0) > 16.0, "{} {}", dn(12.0), dn(20.0));
}

#[test]
fn a_snorkelling_diesel_and_a_nuclear_submarine_are_heard_further_than_on_battery() {
    let kilo = crate::naval::test_kilo;
    // On battery at 3 kn, deep: barely heard at 8 km (sub-battery-noise-v1, unchanged).
    let battery = heard(kilo(), 8.0, -60.0, 3.0);
    // Snorkelling at 5 kn on its diesels: heard well at 8 km, still at 25 km.
    let snort = heard(kilo(), 8.0, -10.0, 5.0);
    let snort_far = heard(kilo(), 25.0, -10.0, 5.0);
    // A nuclear submarine at 5 kn, deep: louder than the battery boat, quieter than the diesels.
    let ssn = heard(test_ssn(), 8.0, -100.0, 5.0);
    assert!(battery < 10, "{battery}");
    assert!(snort > 80 && snort_far > 40, "{snort} {snort_far}");
    assert!(ssn > battery + 10 && ssn <= snort, "{ssn}");
    // Faster is louder for the nuclear boat too.
    assert!(heard(test_ssn(), 25.0, -100.0, 20.0) > heard(test_ssn(), 25.0, -100.0, 5.0));
}
