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
fn heard(sub: crate::naval::SeaModel, km: f64, depth: f64, kn: f64) -> u32 { heard_gen(sub, 0, km, depth, kn) }

/// As `heard`, the sea model of acoustic generation `generation` (sub-noise-v2).
fn heard_gen(sub: crate::naval::SeaModel, generation: u8, km: f64, depth: f64, kn: f64) -> u32 {
    let mut e = Engine::new(8);
    e.set_ocean(std::sync::Arc::new(Isovelocity));
    // Point 26.14: the depth is held for the measurement (no depth reflex).
    e.submit(Command::SetSubReflex { side: 1, unit: None, on: Some(false) });
    let mut m = sensor(SensorKind::SonarPassive, SURFACE | SUBSURFACE, 40_000.0);
    m.sonar = Some(SonarPhys { di: 20.0, rd_passive: 0.0, rd_active: 10.0, sl_active: 0.0, bands: 0b0011, active_band: 1, depth: 15.0, self_noise: 45.0, hull: false });
    let sonar = e.add_sensor_model(m);
    let model = e.add_sea_model(sub);
    e.set_noise_generation(model, generation);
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

// --- Registry 26.5: nuclear generations, cavitation, unmanned vehicles (sub-noise-v2, uuv-noise-v1) ---


/// An unmanned underwater vehicle of the tests: `length` m, lithium-ion battery alone.
fn test_uuv(length: f64) -> crate::naval::SeaModel {
    use crate::naval::{Plant, PlantBand, SeaModel, Store};
    const KT: f64 = 1852.0 / 3600.0;
    SeaModel { submarine: true, length, fuel_max: 0.0, battery_max: 1.0e9, aip_max: 0.0, max_depth: -100.0, snorkel: 0.0, lithium: true,
        plants: vec![Plant { store: Store::Battery, bands: vec![PlantBand { lo: -100.0, hi: 0.0, rows: vec![(1.0 * KT, 50.0), (5.0 * KT, 400.0)] }] }] }
}

#[test]
fn sub_noise_v2_generations_and_cavitation() {
    use super::sense::{cavitation_db, cavitation_speed, nuclear_generation, nuclear_noise, SUB_NUCLEAR_SL_1KHZ};
    let kt = 1852.0 / 3600.0;
    let at_1k = |n: [[f64; 4]; 4]| n[1][0] + 20.0 * crate::math::log10(3.0);
    // Generation by the year of entry into service.
    assert_eq!([None, Some(1976), Some(1983), Some(1993), Some(1997), Some(2020)].map(nuclear_generation), [2, 1, 2, 2, 3, 3]);
    // At rest: the three floors; unspecified is intermediate, the floor of sub-noise-v1.
    assert!((at_1k(nuclear_noise(1, 0.0, 100.0)) - 109.5).abs() < 1e-9);
    assert!((at_1k(nuclear_noise(2, 0.0, 100.0)) - SUB_NUCLEAR_SL_1KHZ).abs() < 1e-9);
    assert!((at_1k(nuclear_noise(0, 0.0, 100.0)) - SUB_NUCLEAR_SL_1KHZ).abs() < 1e-9);
    assert!((at_1k(nuclear_noise(3, 0.0, 100.0)) - 89.5).abs() < 1e-9);
    // At 5 kn and 100 m, no cavitation: older 109.5, intermediate 99.7, recent 91.2 dB.
    let at5 = [1, 2, 3].map(|g| at_1k(nuclear_noise(g, 5.0 * kt, 100.0)));
    assert!((at5[0] - 109.52).abs() < 0.01 && (at5[1] - 99.71).abs() < 0.01 && (at5[2] - 91.23).abs() < 0.01, "{at5:?}");
    assert!([1, 2, 3].iter().all(|&g| cavitation_db(g, 5.0 * kt, 100.0) == 0.0));
    // Inception speed: v_c0 at the surface, × sqrt(1 + d / 10.3 m) at depth.
    assert!((cavitation_speed(2, 0.0) / kt - 6.0).abs() < 1e-9);
    assert!((cavitation_speed(2, 100.0) / kt - 6.0 * crate::math::sqrt(1.0 + 100.0 / 10.3)).abs() < 1e-9);
    // Crossing it at periscope depth (18 m, intermediate from 9.95 kn): nothing at 9.5 kn, +15 dB at 12 kn;
    // the same 12 kn at 100 m stays below inception (19.6 kn).
    assert_eq!(cavitation_db(2, 9.5 * kt, 18.0), 0.0);
    assert!((cavitation_db(2, 12.0 * kt, 18.0) - 15.0).abs() < 1e-9);
    assert_eq!(cavitation_db(2, 12.0 * kt, 100.0), 0.0);
    let jump = at_1k(nuclear_noise(2, 12.0 * kt, 18.0)) - at_1k(nuclear_noise(2, 12.0 * kt, 100.0));
    assert!((jump - 15.0).abs() < 1e-9, "{jump}");
    // Ramp: the older boat at the surface (4 kn) at 5 kn is two thirds in, +10 dB; the recent boat at
    // 100 m cavitates from 26.2 kn.
    assert!((cavitation_db(1, 5.0 * kt, 0.0) - 10.0).abs() < 1e-9);
    assert!((cavitation_speed(3, 100.0) / kt - 26.2).abs() < 0.05);
}

#[test]
fn uuv_noise_v1_by_size_and_speed() {
    use super::sense::{uuv_noise, UUV_SL_1KHZ};
    let kt = 1852.0 / 3600.0;
    let at_1k = |n: [[f64; 4]; 4]| n[1][0] + 20.0 * crate::math::log10(3.0);
    // Reference: 1 m at 3 kn, UUV_SL_1KHZ; 10 log L and 50 log v.
    assert!((at_1k(uuv_noise(1.0, 3.0 * kt).unwrap()) - UUV_SL_1KHZ).abs() < 1e-9);
    let big = at_1k(uuv_noise(2.0, 6.0 * kt).unwrap());
    assert!((big - (UUV_SL_1KHZ + 10.0 * crate::math::log10(2.0) + 50.0 * crate::math::log10(2.0))).abs() < 1e-9, "{big}");
    // Slow: held at the 1 kn level; at rest: silent.
    assert!((at_1k(uuv_noise(1.0, 0.3 * kt).unwrap()) - at_1k(uuv_noise(1.0, 1.0 * kt).unwrap())).abs() < 1e-6);
    assert!(uuv_noise(1.0, 0.0).is_none());
}

#[test]
fn nuclear_generations_and_uuvs_are_heard_at_their_ranges() {
    // At 5 kn and 100 m, 15 km off a towed array: the older boat is heard far better than the recent one.
    let older = heard_gen(test_ssn(), 1, 15.0, -100.0, 5.0);
    let recent = heard_gen(test_ssn(), 3, 15.0, -100.0, 5.0);
    assert!(older > recent + 20, "{older} {recent}");
    // Cavitating near the surface is louder than the same speed deep.
    assert!(heard_gen(test_ssn(), 3, 25.0, -18.0, 16.0) > heard_gen(test_ssn(), 3, 25.0, -100.0, 16.0));
    // A 1.6 m vehicle at 3 kn: heard at short range, not at 20 km; silent at rest.
    let near = heard(test_uuv(1.6), 1.0, -30.0, 3.0);
    assert!(near > 20, "{near}");
    assert!(heard(test_uuv(1.6), 20.0, -30.0, 3.0) < 5);
    assert_eq!(heard(test_uuv(1.6), 1.0, -30.0, 0.0), 0);
}

/// Measurement (registry 26.5): hits in two minutes against range for each generation at 5 kn,
/// 100 m, and for a 1.6 m vehicle at 3 kn. `cargo test --release -p storm-core ranges_26_5 -- --ignored --nocapture`.
#[test]
#[ignore]
fn ranges_26_5() {
    for km in [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 17.5, 20.0, 25.0, 30.0, 40.0] {
        let g = [1, 2, 3].map(|g| heard_gen(test_ssn(), g, km, -100.0, 5.0));
        let u = heard(test_uuv(1.6), km, -30.0, 3.0);
        println!("{km:5.1} km  older {:4}  intermediate {:4}  recent {:4}  uuv {:4}", g[0], g[1], g[2], u);
    }
}

#[test]
fn acoustic_generations_survive_a_save() {
    use super::save::Snapshot;
    let mut e = Engine::new(5);
    let k = e.add_sea_model(test_ssn());
    e.set_noise_generation(k, 3);
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.noise_generation(k), 3);
    assert_eq!(back.noise_generation(k + 1), 0);
}

// --- Registry 26.5: surface ship noise varies with speed (ship-noise-speed-v1) ---
#[test]
fn surface_noise_follows_speed_and_caps_small_craft() {
    use crate::engine::sense::{surface_noise, broadband_over_1khz, PASSIVE_SL_OFFSET, SMALL_CRAFT_MAX_DB};
    let kn = |k: f64| k * 1852.0 / 3600.0;
    // Signature as loaded: 1 kHz true level less the offset, −20 log f bands, all aspects.
    let sig = |sl1k: f64| crate::acoustic::BAND_HZ.map(|f| [sl1k - PASSIVE_SL_OFFSET - 20.0 * crate::math::log10(f / 1000.0); 4]);
    let at1k = |n: [[f64; 4]; 4]| n[0][0] + 20.0 * crate::math::log10(200.0 / 1000.0);
    // A frigate (110 dB at 10 kn): unchanged at 10 kn, +18 dB at 20 kn, held below 3 kn, heard at rest.
    let f = sig(110.0);
    assert!((at1k(surface_noise(&f, 130.0, kn(10.0))) - 110.0).abs() < 1e-9);
    assert!((at1k(surface_noise(&f, 130.0, kn(20.0))) - 128.06).abs() < 0.01);
    assert_eq!(surface_noise(&f, 130.0, 0.0), surface_noise(&f, 130.0, kn(3.0)));
    assert!(at1k(surface_noise(&f, 130.0, 0.0)) > 70.0);
    // A Magura V5 (94 dB at 10 kn, 5.5 m): silent at rest, capped at 165 dB broadband at 42 kn.
    let d = sig(94.0);
    assert!(surface_noise(&d, 5.5, 0.0).iter().flatten().all(|x| *x == 0.0));
    let top = at1k(surface_noise(&d, 5.5, kn(42.0))) + broadband_over_1khz();
    assert!((top - SMALL_CRAFT_MAX_DB).abs() < 1e-9, "{top}");
    assert!(at1k(surface_noise(&d, 5.5, kn(20.0))) + broadband_over_1khz() < SMALL_CRAFT_MAX_DB);
}
