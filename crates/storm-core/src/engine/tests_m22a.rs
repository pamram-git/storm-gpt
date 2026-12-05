//! Lot M22 (part a): depth reflex of the submarines (point 26.14) and air logistics (point 26.11).

use super::comms::{CommFit, CommModel, CommRole, OrderDelays};
use super::subreflex::{self as sr, choose, Inputs, Reason};
use super::*;
use crate::math::DEG;
use crate::naval::{Plant, PlantBand, SeaModel, Store};

/// A sea `floor` m deep with a sonic layer at 40 m.
struct Layered { floor: f64 }
impl crate::acoustic::OceanEnv for Layered {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> {
        vec![(0.0, 1480.0), (40.0, 1485.0), (self.floor.min(200.0) - 1.0, 1470.0), (self.floor, 1471.0)]
    }
    fn identity(&self) -> u64 { 4000 + self.floor as u64 }
}

/// Kilo-like diesel-electric boat (73 m, 240 m), battery of `battery` units.
fn kilo(battery: f64) -> SeaModel {
    const KT: f64 = 1852.0 / 3600.0;
    let rows = |v: &[(f64, f64)]| v.iter().map(|&(s, f)| (s * KT, f / 60.0)).collect::<Vec<_>>();
    SeaModel {
        submarine: true, length: 73.0,
        plants: vec![
            Plant { store: Store::Fuel, bands: vec![PlantBand { lo: -20.0, hi: 0.0, rows: rows(&[(5.0, 3.0), (7.0, 3.3), (11.0, 6.4)]) }] },
            Plant { store: Store::Battery, bands: vec![
                PlantBand { lo: -240.0, hi: -20.0, rows: rows(&[(3.0, 1.0), (5.0, 4.0), (12.0, 25.0), (20.0, 85.0)]) },
                PlantBand { lo: -20.0, hi: 0.0, rows: rows(&[(3.0, 1.0), (5.0, 4.0), (11.0, 25.0)]) }] },
        ],
        fuel_max: 200_000.0, battery_max: battery, aip_max: 0.0, max_depth: -240.0, snorkel: -20.0, lithium: false,
    }
}

/// A submarine of `side` at 55° N 18° E, at `depth` (scenario order at the start), heading north at
/// 6 m/s; `floor`: sea depth with ocean data (None: no ocean data); `charge`: battery share.
fn world(side: u8, floor: Option<f64>, depth: f64, charge: f64) -> Engine {
    let mut e = Engine::new(11);
    if let Some(f) = floor { e.set_ocean(std::sync::Arc::new(Layered { floor: f })); }
    let m = e.add_sea_model(kilo(8000.0));
    e.spawn(UnitSpec { id: UnitId(1), side, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: depth, hdg: 0.0, max_speed: 10.0,
                       motion: Motion::Sea(m), spd: 6.0, fuel: 100_000.0, home: None }).unwrap();
    set_battery(&mut e, UnitId(1), 8000.0 * charge);
    e.schedule(Tick(0), Command::SetAltitude { unit: UnitId(1), alt: depth });
    e.submit(Command::Goto { unit: UnitId(1), lat: 56.0 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    e
}

fn set_battery(e: &mut Engine, id: UnitId, b: f64) {
    let ent = e.index[&id];
    e.world.get_mut::<Unit>(ent).unwrap().battery = b;
}

fn log(e: &Engine) -> String { e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }
fn has(e: &Engine, text: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(text)) }

fn inputs() -> Inputs {
    Inputs { max_depth: -240.0, snorkel: -20.0, floor: None, ocean: true, layer: Some(40.0), battery: 1.0, diesel: true, snorkelling: false,
             launch: false, asw: 0, surface: false, comms: false, patrol: -100.0 }
}

#[test]
fn the_reasons_apply_in_their_order() {
    let i = inputs();
    assert_eq!(choose(&i), (-100.0, Reason::Patrol, false));
    assert_eq!(choose(&Inputs { comms: true, ..i }), (sr::COMMS_DEPTH, Reason::Comms, false));
    assert_eq!(choose(&Inputs { comms: true, surface: true, ..i }), (-70.0, Reason::Layer, false), "hidden before the window");
    assert_eq!(choose(&Inputs { surface: true, ocean: false, ..i }).1, Reason::LayerAssumed);
    assert_eq!(choose(&Inputs { surface: true, layer: None, ..i }), (-120.0, Reason::Hide, false));
    assert_eq!(choose(&Inputs { battery: 0.2, ..i }), (-15.0, Reason::Snorkel, false));
    assert_eq!(choose(&Inputs { battery: 0.2, surface: true, ..i }).1, Reason::Layer, "no snorkel near a surface ship above 10 %");
    assert_eq!(choose(&Inputs { battery: 0.05, surface: true, ..i }).1, Reason::Snorkel, "forced below 10 %");
    assert_eq!(choose(&Inputs { battery: 0.5, snorkelling: true, ..i }).1, Reason::Snorkel, "kept until 90 %");
    assert_eq!(choose(&Inputs { battery: 0.05, asw: 1, ..i }), (-192.0, Reason::Asw, false));
    assert_eq!(choose(&Inputs { asw: 1, launch: true, ..i }), (sr::LAUNCH_DEPTH, Reason::Launch, false));
    // The floor cuts any depth, the operating depth bounds the patrol.
    assert_eq!(choose(&Inputs { floor: Some(-60.0), asw: 2, ..i }), (-60.0, Reason::Asw, true));
    assert_eq!(choose(&Inputs { patrol: -300.0, ..i }), (-192.0, Reason::Patrol, false));
}

#[test]
fn a_player_submarine_keeps_its_scenario_depth_as_patrol_depth_within_the_floor() {
    let mut e = world(0, Some(300.0), -100.0, 1.0);
    e.run_until(Tick(100 * 60));
    assert!(has(&e, "@ai.sub_patrol|1|100"), "{}", log(&e));
    assert!(e.sub_reflex_on(UnitId(1)) && e.sub_reflex().units.is_empty(), "the scenario depth is no override");
    // A shallow sea: 60 m less 11 m of clearance.
    let mut e = world(1, Some(60.0), -100.0, 1.0);
    e.run_until(Tick(100 * 60));
    assert!(has(&e, "@ai.sub_patrol|1|49") && has(&e, "@ai.sub_floor|1|49|60"), "{}", log(&e));
    assert!((e.unit(UnitId(1)).unwrap().cmd_alt + 49.0).abs() < 1.0);
    // Shallow at the start: patrol depth 50 m.
    let mut e = world(0, None, -10.0, 1.0);
    e.run_until(Tick(100 * 60));
    assert!(has(&e, "@ai.sub_patrol|1|50"), "{}", log(&e));
}

#[test]
fn a_diesel_boat_snorkels_on_a_low_battery() {
    let mut e = world(0, Some(300.0), -100.0, 0.2);
    e.run_until(Tick(100 * 30));
    assert!(has(&e, "@ai.sub_snorkel|1|15|20"), "{}", log(&e));
    assert!((e.unit(UnitId(1)).unwrap().cmd_alt + 15.0).abs() < 0.5);
}

#[test]
fn a_depth_order_switches_the_reflex_off_until_it_is_switched_back_on() {
    let mut e = world(0, Some(300.0), -100.0, 1.0);
    e.run_until(Tick(100 * 30));
    e.submit(Command::SetAltitude { unit: UnitId(1), alt: -150.0 });
    e.run_until(Tick(100 * 90));
    assert!(has(&e, "@ai.sub_reflex_off|1|150"), "{}", log(&e));
    assert!(!e.sub_reflex_on(UnitId(1)) && e.sub_reflex().subs.is_empty());
    assert_eq!(e.unit(UnitId(1)).unwrap().cmd_alt, -150.0);
    // Back to the side's setting: the depth ordered last is the patrol depth.
    e.submit(Command::SetSubReflex { side: 0, unit: Some(UnitId(1)), on: None });
    e.run_until(Tick(100 * 120));
    assert!(e.sub_reflex_on(UnitId(1)) && has(&e, "@ai.sub_patrol|1|150"), "{}", log(&e));
    // Off for the side: nothing more is written, the depth stays.
    let n = e.decisions().len();
    e.submit(Command::SetSubReflex { side: 0, unit: None, on: Some(false) });
    e.submit(Command::SetSubReflex { side: 1, unit: Some(UnitId(1)), on: Some(true) }); // refused: not its side
    e.run_until(Tick(100 * 200));
    assert!(!e.sub_reflex_on(UnitId(1)) && e.decisions().len() == n);
}

#[test]
fn a_networked_submarine_comes_up_for_its_orders_and_gets_them() {
    let mut e = world(0, Some(300.0), -100.0, 1.0);
    let sat = e.add_comm_model(CommModel { name: "sat".into(), role: CommRole::Satcom, family: 2, range: 0.0, quality: 1, latency: 2, beyond_los: false,
                                           secure: true, jam_resistant: false, lpi: false, band: (3e7, 3e8), ground_wave: false });
    e.spawn(UnitSpec { id: UnitId(2), side: 0, platform: 0, lat: 54.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    for id in [1, 2] { e.fit_comms(UnitId(id), vec![CommFit { model: sat, relay: false }]).unwrap(); }
    e.set_command_post(0, UnitId(2));
    e.set_order_delays(OrderDelays::Simplified);
    e.run_until(Tick(100 * 60 * 10));
    // Deep, out of reach: the order waits.
    e.submit(Command::SetSpeed { unit: UnitId(1), speed: 3.0 });
    e.run_until(Tick(100 * 60 * 60));
    assert_eq!(e.held_orders(UnitId(1)), 1);
    // After 2 h it comes up to 18 m, hears the order, then goes back to its patrol depth.
    e.run_until(Tick(100 * 60 * 150));
    assert!(has(&e, "@ai.sub_comms|1|18"), "{}", log(&e));
    assert_eq!(e.held_orders(UnitId(1)), 0);
    assert_eq!(e.unit(UnitId(1)).unwrap().cmd_spd, 3.0);
    assert!(e.sub_reflex_on(UnitId(1)), "a speed order is no depth order");
    assert!((e.unit(UnitId(1)).unwrap().cmd_alt + 100.0).abs() < 0.5, "{}", log(&e));
}

#[test]
fn the_reflex_state_survives_a_save() {
    let mut e = world(0, Some(300.0), -100.0, 0.2);
    e.run_until(Tick(100 * 30));
    assert!(!e.sub_reflex().subs.is_empty());
    let snap = save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    assert_eq!(&snap.sub_reflex, e.sub_reflex());
    let mut r = Engine::from_snapshot(&snap).unwrap();
    e.run_until(Tick(100 * 600));
    r.run_until(Tick(100 * 600));
    assert_eq!(e.fingerprint(), r.fingerprint());
    // A format 42 save (no reflex) reads with none.
    let s = e.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    raw.truncate(raw.len() - bincode::serialize(&s.sub_reflex).unwrap().len());
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&42u32.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let back = save::Snapshot::from_bytes(&bytes).unwrap();
    assert!(back.sub_reflex.is_empty() && back.units == s.units);
}
