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
    raw.truncate(raw.len() - bincode::serialize(&s.sub_reflex).unwrap().len() - bincode::serialize(&s.air_logistics_ext).unwrap().len() - bincode::serialize(&s.mine_channels).unwrap().len() - bincode::serialize(&s.flight_plans).unwrap().len() - bincode::serialize(&s.sub_hold).unwrap().len() - bincode::serialize(&s.weapon_locating).unwrap().len() - bincode::serialize(&s.ai_scopes).unwrap().len() - bincode::serialize(&s.sensor_places).unwrap().len() - bincode::serialize(&s.objective_holds).unwrap().len() - bincode::serialize(&s.emplacement).unwrap().len() - bincode::serialize(&s.plan_ext).unwrap().len() - bincode::serialize(&s.link_loss).unwrap().len() - bincode::serialize(&s.roe_ext).unwrap().len() - bincode::serialize(&s.scenario_events).unwrap().len() - bincode::serialize(&s.nav_missions).unwrap().len() - bincode::serialize(&s.group_ops).unwrap().len() - bincode::serialize(&s.land_missions).unwrap().len() - bincode::serialize(&s.uuv_ops).unwrap().len() - bincode::serialize(&s.damage_control).unwrap().len());
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&42u32.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let back = save::Snapshot::from_bytes(&bytes).unwrap();
    assert!(back.sub_reflex.is_empty() && back.units == s.units);
}

// ---- Point 26.11: relief from the base, refuelling on the way home ------------------------------

use super::airlog as al;
use super::missions::{MissionKind, Zone};

/// An aircraft of the test fighter model of `platform` based at (55° N, 18° E).
fn jet(id: u32, platform: u32, lat: f64, alt: f64, fuel: f64, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform, lat: lat * DEG, lon: 18.0 * DEG, alt, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(model), spd: if alt > 0.0 { 220.0 } else { 0.0 }, fuel, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}
fn zone(lat: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: 18.0 * DEG, radius: km * 1000.0 } }
fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }
fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }

/// A continuous patrol of one fighter 110 km north; at its base an idle fighter of the same
/// platform (3) and one of another platform (4), both held on the ground.
fn lone_patrol(pool: bool) -> Engine {
    let mut e = Engine::new(91);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 1, 55.0, 0.0, 3_200.0, f)).unwrap();
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(150) });
    e.spawn(jet(4, 2, 55.0, 0.0, 3_200.0, f)).unwrap();
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(4), until: decks::AWAITING });
    e.spawn(jet(3, 1, 55.0, 0.0, 3_200.0, f)).unwrap();
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(3), until: decks::AWAITING });
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(56.0, 30.0), alt: 9_000.0 }).unwrap();
    e.submit(Command::SetAirLogistics { side: 0, mission: Some(1), option: al::RELIEF as u8, on: Some(true) });
    if pool { e.submit(Command::SetAirLogistics { side: 0, mission: None, option: al::POOL as u8, on: Some(true) }); }
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e
}

#[test]
fn a_patrol_with_no_reserve_borrows_an_aircraft_of_its_base() {
    let mut e = lone_patrol(true);
    let mut n = 0;
    while !said(&e, "@air.relief_pool|") && n < 6 * 360 { run_s(&mut e, 10); n += 1; }
    assert!(said(&e, "@air.relief_pool|3|1|CAP-1"), "{:?}", e.decisions());
    assert_eq!(e.mission_of(UnitId(3)), Some(1));
    assert_eq!(e.air_logistics().ext.borrowed.get(&UnitId(3)), Some(&1));
    assert_ne!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase, "relieved before it leaves");
    // Saved and read back with the borrowed aircraft.
    let snap = save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(r.air_logistics().ext.borrowed, e.air_logistics().ext.borrowed);
    // The relieved aircraft leaves the mission on its way home; the borrowed one stays.
    let mut n = 0;
    while !said(&e, "@air.relief_swap|") && n < 6 * 360 { run_s(&mut e, 10); n += 1; }
    assert!(said(&e, "@air.relief_swap|1|CAP-1|3"), "{:?}", e.decisions());
    assert_eq!((e.mission_of(UnitId(1)), e.mission_of(UnitId(3)), e.mission_of(UnitId(4))), (None, Some(1), None));
    assert!(e.air_logistics().ext.borrowed.is_empty());
    let t = e.tick();
    r.run_until(t);
    assert_eq!(r.fingerprint(), e.fingerprint());

    // Option off: no relief, the aircraft leaves its patrol.
    let mut e = lone_patrol(false);
    run_s(&mut e, 6 * 3600);
    assert!(!said(&e, "@air.relief_pool") && e.mission_of(UnitId(3)).is_none(), "{:?}", e.decisions());
}

/// A fighter going home 280 km out with `share` of its bingo fuel, no mission, and a tanker on
/// station half-way.
fn going_home(share: f64, aar: bool) -> Engine {
    let mut e = Engine::new(92);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 1, 57.5, 9_000.0, 3_000.0, f)).unwrap();
    e.spawn(jet(2, 1, 56.0, 8_000.0, 3_200.0, f)).unwrap();
    let u = e.unit(UnitId(1)).unwrap();
    let bingo = motion::bingo_fuel(&crate::flight::test_fighter(), &u);
    let ent = e.index[&UnitId(1)];
    e.world.get_mut::<Unit>(ent).unwrap().fuel = share * bingo;
    e.set_tanker(UnitId(2), 0.0);
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: zone(56.0, 20.0), alt: 8_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    e.submit(Command::ReturnToBase { unit: UnitId(1) });
    if !aar { e.submit(Command::SetAirLogistics { side: 0, mission: None, option: al::AAR as u8, on: Some(false) }); }
    e
}

#[test]
fn an_aircraft_short_of_fuel_on_its_way_home_refuels_then_goes_home() {
    let mut e = going_home(0.85, true);
    run_s(&mut e, 3);
    assert!(said(&e, "@air.aar_home|1|2"), "{:?}", e.decisions());
    assert!(e.air_logistics().refuelling(UnitId(1)));
    let before = e.unit(UnitId(1)).unwrap().fuel;
    let mut n = 0;
    while !said(&e, "@air.aar_done_home|1|2") && n < 360 { run_s(&mut e, 10); n += 1; }
    assert!(said(&e, "@air.aar_done_home|1|2"), "{:?}", e.decisions());
    assert_eq!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
    // Full, or all the tanker could give (the test tanker is a fighter with small tanks).
    let got: f64 = e.decisions().iter().find(|d| d.text.starts_with("@air.aar_done_home")).and_then(|d| d.text.split('|').nth(3)).and_then(|x| x.parse().ok()).unwrap_or(0.0);
    assert!(got > 300.0 && e.unit(UnitId(1)).unwrap().fuel > 0.0, "{before} {:?}", e.decisions());
    // With enough fuel to get home, or refuelling not allowed by its side: straight home.
    for (share, aar) in [(1.0, true), (0.85, false)] {
        let mut e = going_home(share, aar);
        run_s(&mut e, 30);
        assert!(!said(&e, "@air.aar_home") && e.unit(UnitId(1)).unwrap().task == Task::ReturnToBase, "{share} {aar}: {:?}", e.decisions());
    }
}

/// Lot M25 (point 7.9): a surface contact known only within tens of km (a passive fix) does not
/// move the boat; the same contact well located sends it below the layer.
#[test]
fn a_badly_located_contact_does_not_move_the_submarine() {
    let run = |error: f64| {
        let mut e = world(1, None, -50.0, 1.0);
        e.run_until(Tick(300));
        let tr = sense::Track { contact: 1, first: Tick(0), last: Tick(300), lat: 55.15 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, spd: 0.0, error,
            class: sense::Class::Classified, domain: sense::SURFACE, by: 0, hits: 10, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: Tick(0), solved: true,
            sensed: sense::SURFACE, bearings: vec![], src: UnitId(99) };
        e.world.resource_mut::<sense::Pictures>().0.entry(1).or_default().tracks.insert(1, tr);
        e.run_until(Tick(350));
        e
    };
    let far = run(50_000.0);
    assert!(!has(&far, "@ai.sub_layer_h") && !has(&far, "@ai.sub_deep"), "{}", log(&far));
    let near = run(1_000.0);
    assert!(has(&near, "@ai.sub_layer_h") || has(&near, "@ai.sub_deep"), "{}", log(&near));
}

/// Lot M25 (point 7.9): a surface contact that leaves the picture keeps the boat deep or below the layer
/// for `HOLD_S`, then it goes back to its patrol depth; the hold survives a save.
#[test]
fn a_contact_gone_for_a_moment_keeps_the_submarine_hidden() {
    let mut e = world(1, None, -50.0, 1.0);
    e.run_until(Tick(300));
    let tr = sense::Track { contact: 1, first: Tick(0), last: Tick(300), lat: 55.15 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, spd: 0.0, error: 500.0,
        class: sense::Class::Classified, domain: sense::SURFACE, by: 0, hits: 10, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: Tick(0), solved: true,
        sensed: sense::SURFACE, bearings: vec![], src: UnitId(99) };
    e.world.resource_mut::<sense::Pictures>().0.entry(1).or_default().tracks.insert(1, tr);
    e.run_until(Tick(350));
    assert!(has(&e, "@ai.sub_deep") || has(&e, "@ai.sub_layer_h"), "{}", log(&e));
    e.world.resource_mut::<sense::Pictures>().0.entry(1).or_default().tracks.clear();
    e.run_until(Tick(100 * 120));
    assert!(!e.decisions().iter().any(|d| d.tick.0 > 350 && d.text.starts_with("@ai.sub_patrol")), "held\n{}", log(&e));
    let mut e = Engine::from_snapshot(&save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert!(!e.world.resource::<sr::SubHold>().0.is_empty());
    e.run_until(Tick(100 * 400));
    assert!(e.decisions().iter().any(|d| d.tick.0 > 100 * 300 && d.text.starts_with("@ai.sub_patrol")), "back to patrol\n{}", log(&e));
}
