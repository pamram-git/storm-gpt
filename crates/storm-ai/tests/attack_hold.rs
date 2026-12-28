//! Lot M25 (point 7.9, campaign IA against IA): an attack launched on a first estimate is not
//! called off at the next one while the force ratio stays above the doctrine's hold threshold.

use storm_ai::{attach, Config, Difficulty, Doctrine, Profile};
use storm_core::engine::missions::{Objective, ObjectiveKind, Zone};
use storm_core::engine::sense::{Emitter, Fit, SensorKind, SensorModel, Signature, LAND};
use storm_core::engine::{Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::time::Tick;

struct Flat;
impl storm_core::ground::Land for Flat {
    fn elevation(&self, _lat: f64, _lon: f64) -> f64 { 0.0 }
    fn cover(&self, _lat: f64, _lon: f64) -> storm_core::ground::Cover { storm_core::ground::Cover::Grass }
}

fn tracked() -> storm_core::ground::GroundModel {
    const KT: f64 = 1852.0 / 3600.0;
    storm_core::ground::GroundModel { tracked: true, road_speed: 60.0 / 3.6, fuel_max: 1100.0,
        rows: vec![(5.0 * KT, 0.74 / 60.0), (15.0 * KT, 0.92 / 60.0), (24.0 * KT, 1.75 / 60.0), (32.0 * KT, 3.47 / 60.0)] }
}

/// Side 1 (AI, Russian, aggressive) must take a zone 11 km north of its three tanks, where `foes`
/// enemy tanks stand, unseen until an airborne radar is switched on after 2 min.
fn run(foes: u32) -> Engine {
    let mut e = Engine::new(7);
    e.set_land(std::sync::Arc::new(Flat));
    e.set_start(storm_core::astro::unix_time(2027, 6, 21, 11, 0, 0.0));
    let g = e.add_ground_model(tracked());
    let sig = e.add_signature(Signature { rcs: [10.0; 4], visual: [6000.0; 4], visual_class: [4000.0; 4], ..Default::default() });
    let spawn = |e: &mut Engine, id: u32, side: u8, lat: f64, lon: f64| {
        e.spawn(UnitSpec { id: UnitId(id), side, platform: 30, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 15.0,
            motion: Motion::Ground(g), spd: 0.0, fuel: 1000.0, home: None }).unwrap();
        e.set_signature(UnitId(id), sig).unwrap();
        UnitId(id)
    };
    let ours: Vec<UnitId> = (0..3).map(|k| spawn(&mut e, 20 + k, 1, 55.20, 20.0 + 0.01 * f64::from(k))).collect();
    e.add_formation("Assaut", ours);
    // Registry 26.37: the enemy counted is the one in the 3 km zone of the objective, so the
    // enemy tanks stand inside it (190 m apart, 2.5 km for fourteen).
    for k in 0..foes { spawn(&mut e, 50 + k, 0, 55.30, 20.0 + 0.003 * f64::from(k)); }
    e.add_objective(Objective { id: 1, side: 1, name: "Prendre la crete".into(), kind: ObjectiveKind::Take { zone: Zone { lat: 55.30 * DEG, lon: 20.0 * DEG, radius: 3_000.0 } }, value: 10.0, phase: 1 }).unwrap();
    e.spawn(UnitSpec { id: UnitId(1), side: 1, platform: 60, lat: 55.25 * DEG, lon: 20.3 * DEG, alt: 8000.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    attach(&mut e, 1, Config { doctrine: Doctrine::Russia, profile: Profile::Aggressive, difficulty: Difficulty::Expert });
    e.run_until(Tick(120 * 100));
    let r = e.add_sensor_model(SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: LAND, range_max: 150_000.0, scan: 1.0, accuracy_range: 50.0,
        accuracy_angle: 0.001, emitter: Some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: storm_core::math::PI }),
        esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: None, sonar: None });
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    e.run_until(Tick(30 * 60 * 100));
    e
}

fn has(e: &Engine, text: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(text)) }
fn log(e: &Engine) -> String { e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }

#[test]
fn an_attack_under_way_holds_above_the_threshold_and_stops_below() {
    // Launched on an empty picture; then estimated at 2.0: under the 2.1 needed to launch (the
    // attack was called off before lot M25), above the 0.63 that keeps it (point 26.30: 0.3 of the ratio).
    let held = run(3);
    assert!(!has(&held, "@ai.attack_aborted") && !has(&held, "@ai.mission_cancelled"), "{}", log(&held));
    // 3 against 14: called off. P45 (28/12/2026): 14 rather than 12. Twelve tanks gave a ratio of
    // 0.62 for 0.63 only because the picture opened a duplicate contact the commander counted as a
    // thirteenth enemy; with one contact per tank, twelve give about 0.67 and the attack holds.
    let off = run(14);
    assert!(has(&off, "@ai.attack_aborted|"), "{}", log(&off));
}


/// Lot M25: once in the zone of its attack, the formation holds it instead of being given a new
/// attack at every cycle.
#[test]
fn a_formation_in_the_zone_of_its_attack_holds_it() {
    let e = run(0);
    let attacks = e.decisions().iter().filter(|d| d.text.starts_with("@ai.mission_new_for|ATK")).count();
    assert_eq!(attacks, 1, "{}", log(&e));
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.mission_new_for|DEF")), "{}", log(&e));
}

/// Registry 26.37 (decision of P of 13/12/2026): an attack called off is resumed when the force
/// ratio comes back above the hold threshold (with its margin), without waiting for the ratio
/// required to launch a new one.
#[test]
fn an_attack_called_off_resumes_when_the_ratio_rises_again() {
    let mut e = run(14);
    assert!(has(&e, "@ai.attack_aborted|"), "{}", log(&e));
    assert!(!has(&e, "@ai.attack_resumed|"), "{}", log(&e));
    // Twelve of the fourteen enemy tanks leave the zone (40 km south-east, beyond the airborne radar
    // and the memory of the commander): 3 against 2.
    for k in 0..12 { e.submit(storm_core::engine::Command::Goto { unit: UnitId(50 + k), lat: 54.95 * DEG, lon: 20.6 * DEG, speed: 15.0 }); }
    e.run_until(Tick(4 * 3600 * 100));
    assert!(has(&e, "@ai.attack_resumed|Prendre la crete|"), "{}", log(&e));
}
