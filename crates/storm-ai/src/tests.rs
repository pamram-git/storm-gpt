use super::*;
use storm_core::engine::{Engine, Motion, UnitId, UnitSpec};
use storm_core::time::Tick;
use storm_core::math::DEG;

fn small_world() -> Engine {
    let mut e = Engine::new(5);
    for i in 0..6u32 {
        e.spawn(UnitSpec { id: UnitId(1 + i), side: (i % 2) as u8, platform: 0, lat: (54.0 + 0.1 * f64::from(i)) * DEG, lon: 20.0 * DEG, alt: 0.0,
                           hdg: 0.0, max_speed: 10.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    }
    e
}

#[test]
fn config_words() {
    let c = Config::parse("russie", "prudent", "veteran").unwrap();
    assert_eq!(c, Config { doctrine: Doctrine::Russia, profile: Profile::Cautious, difficulty: Difficulty::Veteran });
    assert!(Config::parse("otan", "fou", "expert").is_err());
    assert_eq!(c.describe(), ["~ai.doctrine.russia", "~ai.profile.cautious", "~ai.difficulty.veteran"]);
}

#[test]
fn takes_command_and_survives_a_save() {
    let mut e = small_world();
    attach(&mut e, 1, Config::parse("russie", "agressif", "expert").unwrap());
    e.run_until(Tick(100 * 30));
    assert_eq!(e.decisions().len(), 1);
    assert_eq!(e.decisions()[0].text, "@ai.take_command|3|~ai.doctrine.russia|~ai.profile.aggressive|~ai.difficulty.expert");
    let snap = storm_core::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(r.ai_sides(), vec![1]);
    e.run_until(Tick(100 * 60));
    r.run_until(Tick(100 * 60));
    assert_eq!(e.fingerprint(), r.fingerprint());
}

use storm_core::engine::sense::{Emitter, Fit, SensorKind, SensorModel, AIR, SURFACE};

fn radar() -> SensorModel {
    SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: AIR | SURFACE, range_max: 100_000.0, scan: 1.0, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: Some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: storm_core::math::PI }),
        esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar: None }
}

fn ship(id: u32, side: u8, lat: f64, lon: f64, platform: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 10.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }
}

/// A red ship with a radar, a blue ship in its range; `hidden`: a third ship, blue, far out of
/// sight, of a type of its own.
fn seen_world(hidden: bool) -> Engine {
    let mut e = Engine::new(9);
    let r = e.add_sensor_model(radar());
    e.spawn(ship(1, 1, 55.0, 18.0, 0)).unwrap();
    e.spawn(ship(2, 0, 55.2, 18.0, 1)).unwrap();
    if hidden { e.spawn(ship(3, 0, 58.0, 22.0, 7)).unwrap(); }
    let sig = e.add_signature(storm_core::engine::sense::Signature { rcs: [1000.0; 4], ..Default::default() });
    e.set_signature(UnitId(2), sig).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    attach(&mut e, 1, Config::parse("russie", "prudent", "veteran").unwrap());
    e
}

#[test]
fn the_situation_map_knows_only_what_the_side_saw() {
    use storm_core::engine::ai::SideView;
    let mut a = seen_world(false);
    let mut b = seen_world(true);
    a.run_until(Tick(100 * 60));
    b.run_until(Tick(100 * 60));
    let mem = |e: &Engine| { let mut m = situation::Memory::default(); m.update(&SideView::new(e, 1)); m };
    let (ma, mb) = (mem(&a), mem(&b));
    assert_eq!(ma, mb);
    assert_eq!(ma.enemies.len(), 1);
    let s = situation::Situation::build(&SideView::new(&a, 1), &ma);
    // A radar classifies, it does not identify: a ship is assumed to reach 150 km against ships.
    assert!(ma.enemies[&1].platform.is_none());
    assert_eq!(s.threat(55.0 * DEG, 18.0 * DEG, SURFACE), 1);
    assert_eq!(s.threat(57.0 * DEG, 18.0 * DEG, SURFACE), 0);
    // Identified, its type's weapons count: this type carries none.
    let mut m2 = ma.clone();
    m2.enemies.get_mut(&1).unwrap().platform = Some(1);
    let s2 = situation::Situation::build(&SideView::new(&a, 1), &m2);
    assert_eq!(s2.threat(55.0 * DEG, 18.0 * DEG, SURFACE), 0);
    let z = storm_core::engine::missions::Zone { lat: 55.2 * DEG, lon: 18.0 * DEG, radius: 10_000.0 };
    assert_eq!(s.forces(&z), (0.0, 3.5));
    assert!(s.covered(55.3 * DEG, 18.0 * DEG) && !s.covered(57.0 * DEG, 18.0 * DEG));
    // The commander's own state (memory included) is the same in both worlds.
    assert_eq!(a.snapshot().ai.states, b.snapshot().ai.states);
}

#[test]
fn intelligence_is_remembered_until_a_contact_replaces_it() {
    use storm_core::engine::ai::SideView;
    let mut e = Engine::new(9);
    let r = e.add_sensor_model(radar());
    e.spawn(ship(1, 1, 55.0, 18.0, 0)).unwrap();
    e.spawn(ship(2, 0, 55.2, 18.0, 1)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    let intel = [Intel { lat: 55.21 * DEG, lon: 18.0 * DEG, domain: SURFACE, count: 1, error: 5_000.0 },
                 Intel { lat: 56.0 * DEG, lon: 19.0 * DEG, domain: SURFACE, count: 2, error: 20_000.0 }];
    attach_with(&mut e, 1, Config::parse("russie", "prudent", "veteran").unwrap(), &intel);
    let mut m = Brain::new(1, Config::parse("russie", "prudent", "veteran").unwrap()).with_intel(&intel).memory;
    assert_eq!(m.enemies.len(), 3);
    e.run_until(Tick(100 * 60));
    m.update(&SideView::new(&e, 1));
    // The ship seen replaces the first estimate; the two others are still remembered.
    assert_eq!(m.enemies.len(), 3);
    assert_eq!(m.enemies.keys().filter(|k| **k >= INTEL_CONTACTS).count(), 2);
    let s = situation::Situation::build(&SideView::new(&e, 1), &m);
    let z = storm_core::engine::missions::Zone { lat: 56.0 * DEG, lon: 19.0 * DEG, radius: 10_000.0 };
    assert_eq!(s.forces(&z).1, 7.0);
}

// ---- Adaptation (critère R4, lots P8.5 et P8.6) ----

use storm_core::engine::missions::{Objective, ObjectiveKind, Zone};

fn tank_model() -> storm_core::ground::GroundModel {
    storm_core::ground::GroundModel { tracked: true, road_speed: 60.0 / 3.6, fuel_max: 1100.0, rows: vec![(2.6, 0.012), (12.3, 0.058)] }
}

fn tank(e: &mut Engine, id: u32, side: u8, lat: f64, lon: f64, m: u32) -> UnitId {
    e.spawn(UnitSpec { id: UnitId(id), side, platform: 50, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 60.0 / 3.6,
                       motion: Motion::Ground(m), spd: 0.0, fuel: 1100.0, home: None }).unwrap();
    UnitId(id)
}

/// Red (AI) holds a northern and a southern zone 44 km apart, a garrison in each and two
/// formations in reserve between them, an A-50-like radar aircraft overhead. Blue (scripted)
/// drives at the north, then at `switch_min` turns to the south.
fn axis_world(profile: &str, switch_min: u64) -> Engine {
    let mut e = Engine::new(21);
    let m = e.add_ground_model(tank_model());
    let sig = e.add_signature(storm_core::engine::sense::Signature { rcs: [10.0; 4], ..Default::default() });
    let f = |e: &mut Engine, name: &str, first: u32, side: u8, lat: f64, lon: f64| {
        let ids: Vec<UnitId> = (0..3).map(|k| tank(e, first + k, side, lat + 0.002 * f64::from(k), lon, m)).collect();
        for id in &ids { e.set_signature(*id, sig).unwrap(); }
        e.add_formation(name, ids)
    };
    f(&mut e, "Garnison nord", 10, 1, 54.6, 20.0);
    f(&mut e, "Garnison sud", 20, 1, 54.2, 20.0);
    f(&mut e, "Réserve 1", 30, 1, 54.4, 20.05);
    f(&mut e, "Réserve 2", 40, 1, 54.4, 20.1);
    let blue = f(&mut e, "Groupement bleu", 100, 0, 54.6, 19.45);
    let r = e.add_sensor_model(SensorModel { domains: storm_core::engine::sense::LAND | SURFACE, range_max: 150_000.0, ..radar() });
    e.spawn(UnitSpec { id: UnitId(1), side: 1, platform: 60, lat: 54.4 * DEG, lon: 20.4 * DEG, alt: 8000.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    let z = |lat: f64| Zone { lat: lat * DEG, lon: 20.0 * DEG, radius: 5_000.0 };
    e.add_objective(Objective { id: 1, side: 1, name: "Tenir le nord".into(), kind: ObjectiveKind::Hold { zone: z(54.6) }, value: 10.0, phase: 1 }).unwrap();
    e.add_objective(Objective { id: 2, side: 1, name: "Tenir le sud".into(), kind: ObjectiveKind::Hold { zone: z(54.2) }, value: 10.0, phase: 1 }).unwrap();
    attach(&mut e, 1, Config::parse("russie", profile, "veteran").unwrap());
    e.submit(storm_core::engine::Command::FormationGoto { formation: blue, lat: 54.6 * DEG, lon: 19.95 * DEG, speed: 60.0 / 3.6 });
    e.schedule(Tick(100 * 60 * switch_min), storm_core::engine::Command::FormationGoto { formation: blue, lat: 54.2 * DEG, lon: 19.93 * DEG, speed: 60.0 / 3.6 });
    e
}

fn centre(e: &Engine, first: u32) -> (f64, f64) {
    let us: Vec<_> = (0..3).filter_map(|k| e.unit(UnitId(first + k))).collect();
    (us.iter().map(|u| u.lat).sum::<f64>() / 3.0 / DEG, us.iter().map(|u| u.lon).sum::<f64>() / 3.0 / DEG)
}

#[test]
fn the_reserve_follows_the_enemy_effort_without_a_script() {
    let mut e = axis_world("prudent", 25);
    e.run_until(Tick(100 * 60 * 25));
    let log = |e: &Engine| e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 6000, d.text)).collect::<Vec<_>>().join("\n");
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.effort_main|Tenir le nord|")), "{}", log(&e));
    // A reserve formation goes north while the blue group comes on there.
    let north = |e: &Engine| [30u32, 40].iter().filter(|f| { let (la, _) = centre(e, **f); la > 54.5 }).count();
    e.run_until(Tick(100 * 60 * 60));
    assert!(north(&e) >= 1, "{}\n{:?} {:?}", log(&e), centre(&e, 30), centre(&e, 40));
    // Blue turns south at 25 min: within 2 h the effort moves and the reserve with it.
    e.run_until(Tick(100 * 60 * (25 + 120)));
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.effort_change|Tenir le nord|Tenir le sud|") || d.text.starts_with("@ai.effort_change_surprise|Tenir le nord|Tenir le sud|")), "{}", log(&e));
    let t_change = e.decisions().iter().find(|d| d.text.starts_with("@ai.effort_change")).unwrap().tick;
    assert!(t_change.0 <= 100 * 60 * (25 + 120));
    e.run_until(Tick(100 * 60 * (25 + 180)));
    let south = [30u32, 40].iter().filter(|f| { let (la, _) = centre(&e, **f); la < 54.3 }).count();
    assert!(south >= 1, "{}\n{:?} {:?}", log(&e), centre(&e, 30), centre(&e, 40));
    eprintln!("{}", log(&e));
}

#[test]
fn profiles_differ_and_the_same_seed_gives_the_same_decisions() {
    let run = |p: &str| { let mut e = axis_world(p, 25); e.run_until(Tick(100 * 60 * 50)); e };
    let (a, b) = (run("prudent"), run("prudent"));
    assert_eq!(a.decisions(), b.decisions());
    assert_eq!(a.fingerprint(), b.fingerprint());
    // A cautious commander keeps a formation in reserve, an aggressive one sends both north.
    let north = |e: &Engine| [30u32, 40].iter().filter(|f| centre(e, **f).0 > 54.5).count();
    let bold = run("agressif");
    assert_eq!((north(&a), north(&bold)), (1, 2));
    assert_ne!(a.decisions(), bold.decisions());
}

#[test]
fn doctrine_files_parse_and_differ() {
    let (n, r) = (doctrine::params(Doctrine::Nato), doctrine::params(Doctrine::Russia));
    assert_eq!((n.name.as_str(), r.name.as_str()), ("OTAN", "Russie"));
    assert!(r.reserve > n.reserve && r.attack_ratio > n.attack_ratio && r.delay_ahead_km > n.delay_ahead_km);
    let t = |p: &str, d: &str| doctrine::tuning(&Config::parse("otan", p, d).unwrap());
    assert!(t("agressif", "veteran").reserve < t("prudent", "veteran").reserve);
    assert!(t("prudent", "expert").theatre_s < t("prudent", "recrue").theatre_s);
}

#[test]
fn a_planning_commander_resumes_and_replays_bit_for_bit() {
    let end = Tick(100 * 60 * 90);
    let initial = axis_world("prudent", 25).snapshot();
    let mut a = axis_world("prudent", 25);
    a.run_until(end);
    let mut b = axis_world("prudent", 25);
    b.run_until(Tick(100 * 60 * 40 + 17));
    let snap = storm_core::engine::save::Snapshot::from_bytes(&b.snapshot().to_bytes()).unwrap();
    let mut b = Engine::from_snapshot(&snap).unwrap();
    b.run_until(end);
    let c = Engine::replay(&initial, a.journal(), end, &a.land(), None).unwrap();
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.decisions(), c.decisions());
}
