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
    // Point 7.4: the doctrine's continuous patrols, off in the engine by default, switched on,
    // and (point 26.11) the relief from the base.
    assert_eq!(e.decisions().len(), 3, "{:?}", e.decisions());
    assert_eq!(e.decisions()[0].text, "@ai.take_command|3|~ai.doctrine.russia|~ai.profile.aggressive|~ai.difficulty.expert");
    assert_eq!(e.decisions()[1].text, "@ai.air_logistics_on|~air.log.relief");
    assert_eq!(e.decisions()[2].text, "@ai.air_logistics_on|~air.log.relief_pool");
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
fn axis_world(profile: &str, switch_min: u64) -> Engine { axis_world_with("russie", profile, switch_min) }

fn axis_world_with(doctrine: &str, profile: &str, switch_min: u64) -> Engine { axis_world_tuned(doctrine, profile, switch_min, None) }

/// Lot M27: the doctrine without its ground manoeuvre (the reserve held forward changes the scores
/// of the defended sectors, which this world was built to measure without it).
fn no_maneuver(t: &mut doctrine::Tuning) { t.d.maneuver_outflank = false; t.d.maneuver_reserve = false; t.d.maneuver_phases = false; t.d.maneuver_withdraw_ratio = 0.0; }

fn axis_world_tuned(doctrine: &str, profile: &str, switch_min: u64, tune: Option<fn(&mut doctrine::Tuning)>) -> Engine {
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
    match tune { Some(f) => attach_tuned(&mut e, 1, Config::parse(doctrine, profile, "veteran").unwrap(), f), None => attach(&mut e, 1, Config::parse(doctrine, profile, "veteran").unwrap()) }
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
    let mut e = axis_world_tuned("russie", "prudent", 25, Some(no_maneuver));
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
    // Point 27.25: no `name` key (never read, now refused); the four air tactics written in both
    // files; the names of the scenario's sections accepted for the doctrine's.
    let otan = include_str!("../../../data/doctrines/otan.toml");
    assert!(toml::from_str::<doctrine::DoctrineParams>(&format!("name = \"OTAN\"\n{otan}")).is_err());
    for k in ["crank", "notch", "emcon_threat", "attack_profile"] {
        for f in [otan, include_str!("../../../data/doctrines/russie.toml")] { assert!(f.lines().any(|l| l.starts_with(&format!("{k} = "))), "{k}"); }
    }
    let renamed = otan.replace("emcon_threat = true", "emcon = false").replace("continuous_cap = true", "relief = false").replace("air_refuel = true", "aar = false");
    let x: doctrine::DoctrineParams = toml::from_str(&renamed).unwrap();
    assert!(!x.emcon_threat && !x.continuous_cap && !x.air_refuel && n.emcon_threat && n.continuous_cap && n.air_refuel);
    assert!(r.reserve > n.reserve && r.attack_ratio > n.attack_ratio && r.delay_ahead_km > n.delay_ahead_km);
    // Lot M23: artillery, all three behaviours in both; longer preparation and support distance in the Russian.
    assert!(n.artillery_support && n.artillery_preparation && n.artillery_counter_battery);
    assert!(r.artillery_support && r.artillery_preparation && r.artillery_counter_battery);
    assert!(r.artillery_prep_min > n.artillery_prep_min && r.artillery_support_km > n.artillery_support_km);
    // Lot M31d: shoot and scoot in the NATO doctrine only.
    assert!(n.artillery_shoot_scoot && !r.artillery_shoot_scoot);
    // Lot M27: the manoeuvre on in both; NATO falls back sooner, Russia outflanks wider.
    assert!(n.maneuver_outflank && n.maneuver_reserve && n.maneuver_phases && r.maneuver_outflank && r.maneuver_reserve && r.maneuver_phases);
    assert!(n.maneuver_withdraw_ratio > r.maneuver_withdraw_ratio && r.maneuver_withdraw_ratio > 0.0 && r.maneuver_flank_km > n.maneuver_flank_km);
    assert!(n.maneuver_withdraw_ratio < n.attack_ratio * n.attack_hold_share && r.maneuver_withdraw_ratio < r.attack_ratio * r.attack_hold_share);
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

// ---- Mission links (point 7.4): the AI reads and creates them ----

use storm_core::engine::missions::{LinkOn, MissionKind, MissionLinks, MissionState, ChainLink};
use storm_core::engine::weapons::{Arsenal, Launcher, WeaponKind, WeaponModel};

fn jet() -> storm_core::flight::AirModel {
    use storm_core::flight::{AirModel, BandInput, Wing};
    const KT: f64 = 1852.0 / 3600.0;
    let band = |lo: f64, hi: f64, s: [f64; 4], f: [f64; 4]| BandInput { lo, hi, has_flank: true, rows: (0..4).map(|i| (s[i] * KT, f[i] / 60.0)).collect() };
    AirModel::fit(Wing::Fixed, &[band(0.0, 6000.0, [340.0, 470.0, 570.0, 660.0], [33.0, 41.0, 52.0, 170.0]),
                                 band(6000.0, 14000.0, [340.0, 470.0, 540.0, 820.0], [22.0, 28.0, 35.0, 128.0])], Some(75_000.0), 9_000.0, 3_200.0, 8.0).unwrap()
}

/// A weapon reaching the domains of `range` (air, surface, land, subsurface).
fn weapon(range: [f64; 4]) -> WeaponModel {
    WeaponModel { name: "test weapon".into(), kind: WeaponKind::Missile, range_min: [500.0, 500.0, 500.0, 0.0], range_max: range, speed: 300.0, explosive: 50.0,
        pok: [0.7; 4], needs_channel: false, kin: None, profile: storm_core::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

/// Side 1 (AI) at 54.0° N 20.0° E: `strikers` strike aircraft and `fighters` fighters in the
/// air (no home base), an objective of side 1 to take 150 km north. Returns the engine.
fn air_world(seed: u64, strikers: u32, fighters: u32, objective: ObjectiveKind) -> Engine {
    let mut e = Engine::new(seed);
    let m = e.add_air_model(jet());
    let ag = e.add_weapon_model(weapon([0.0, 60_000.0, 60_000.0, 0.0]));
    let aa = e.add_weapon_model(weapon([80_000.0, 0.0, 0.0, 0.0]));
    for k in 0..strikers + fighters {
        let id = UnitId(200 + k);
        let striker = k < strikers;
        e.spawn(UnitSpec { id, side: 1, platform: if striker { 70 } else { 71 }, lat: (54.0 + 0.01 * f64::from(k)) * DEG, lon: 20.0 * DEG, alt: 5000.0, hdg: 0.0,
                           max_speed: 300.0, motion: Motion::Air(m), spd: 200.0, fuel: 3200.0, home: None }).unwrap();
        let w = if striker { ag } else { aa };
        e.fit_weapons(id, Arsenal { launchers: vec![Launcher { weapon: w, ready: 4, capacity: 4, reserve: 0, cycle: 200, reload: 0, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }],
                                    stores: vec![], channels: 0 }).unwrap();
    }
    e.add_objective(Objective { id: 1, side: 1, name: "Nord".into(), kind: objective, value: 10.0, phase: 1 }).unwrap();
    e
}

fn log(e: &Engine) -> String { e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }

fn of_kind(e: &Engine, side: u8, f: fn(&MissionKind) -> bool) -> Vec<storm_core::engine::missions::MissionRec> {
    e.missions().values().filter(|m| m.side == side && f(&m.kind)).cloned().collect()
}

#[test]
fn nato_chains_its_strike_after_the_suppression_and_holds_it_while_it_waits() {
    // Methodical NATO commander: an enemy air defence and enemy aircraft known near the objective.
    let z = Zone { lat: 55.35 * DEG, lon: 20.0 * DEG, radius: 5_000.0 };
    let mut e = air_world(31, 6, 4, ObjectiveKind::Take { zone: z });
    let intel = [Intel { lat: 55.35 * DEG, lon: 20.0 * DEG, domain: storm_core::engine::sense::LAND, count: 2, error: 1_000.0 },
                 Intel { lat: 55.6 * DEG, lon: 20.5 * DEG, domain: AIR, count: 1, error: 5_000.0 }];
    attach_with(&mut e, 1, Config::parse("otan", "methodique", "veteran").unwrap(), &intel);
    e.run_until(Tick(100 * 5));
    let sead = of_kind(&e, 1, |k| matches!(k, MissionKind::Sead { .. }));
    let strike = of_kind(&e, 1, |k| matches!(k, MissionKind::Strike { .. }));
    let escort = of_kind(&e, 1, |k| matches!(k, MissionKind::Escort { .. }));
    assert_eq!((sead.len(), strike.len(), escort.len()), (1, 1, 1), "{}", log(&e));
    let (s, k, x) = (&sead[0], &strike[0], &escort[0]);
    // Strike after the SEAD has ended, 5 min later (doctrine), cancelled with it.
    let want = MissionLinks { after: Some(ChainLink { mission: s.id, on: LinkOn::Ended, delay: Tick(5 * 60 * 100), take_units: false }), cancel_with: Some(s.id), coord: None };
    assert_eq!(k.links, want);
    assert_eq!((s.state, k.state), (MissionState::Active, MissionState::Waiting));
    // The escort waits with its lead and is cancelled with it.
    assert_eq!(x.kind, MissionKind::Escort { lead: k.id });
    assert_eq!((x.state, x.links.after, x.links.cancel_with), (MissionState::Waiting, want.after, Some(k.id)));
    assert!(e.decisions().iter().any(|d| d.text == format!("@ai.link_after_sead|{}|{}|5", k.name, s.name)), "{}", log(&e));
    assert!(e.decisions().iter().any(|d| d.text == format!("@ai.link_escort|{}|{}", x.name, k.name)), "{}", log(&e));
    // Several operational cycles later the waiting strike is neither replaced nor cancelled,
    // and its aircraft are not taken for another mission.
    e.run_until(Tick(100 * 60 * 6));
    let strike2 = of_kind(&e, 1, |k| matches!(k, MissionKind::Strike { .. }));
    assert_eq!(strike2.len(), 1, "{}", log(&e));
    assert_eq!(strike2[0].state, MissionState::Waiting, "{}", log(&e));
    assert!(!strike2[0].legs.is_empty());
    for u in strike2[0].legs.keys() { assert_eq!(e.mission_of(*u), Some(k.id)); }
    assert!(!e.decisions().iter().any(|d| d.text.starts_with("@ai.link_dead") || d.text.starts_with("@ai.mission_cancelled")), "{}", log(&e));
    // The SEAD cancelled: the strike and its escort go with it (linked cancellation).
    e.cancel_mission(s.id);
    e.run_until(Tick(100 * 60 * 6 + 200));
    assert_eq!(e.missions()[&k.id].state, MissionState::Cancelled);
    assert_eq!(e.missions()[&x.id].state, MissionState::Cancelled);
    // At its next cycle the commander repairs the package, as for a failed mission.
    e.run_until(Tick(100 * 60 * 8));
    assert!(e.decisions().iter().any(|d| d.text == format!("@ai.link_cancelled|{}|{}", k.name, s.name)), "{}", log(&e));
    assert_eq!(of_kind(&e, 1, |k| matches!(k, MissionKind::Strike { .. })).iter().filter(|m| m.state == MissionState::Waiting).count(), 1, "{}", log(&e));
}

#[test]
fn the_ai_respects_a_waiting_scenario_mission() {
    let z = Zone { lat: 55.35 * DEG, lon: 20.0 * DEG, radius: 5_000.0 };
    let mut e = air_world(32, 6, 4, ObjectiveKind::Take { zone: z });
    // Scenario: patrol A with two aircraft (it runs until cancelled), strike B (two aircraft)
    // waiting for A to be done.
    let (a, b) = (1u32 << 24 | 1, 1u32 << 24 | 2);
    e.define_mission(a, 1, "A", MissionKind::AirPatrol { zone: Zone { radius: 30_000.0, ..z }, alt: 9000.0 }).unwrap();
    e.define_mission(b, 1, "B", MissionKind::Strike { zone: z, domains: storm_core::engine::sense::LAND, alt: 6000.0 }).unwrap();
    e.set_mission_links(b, MissionLinks { after: Some(ChainLink { mission: a, on: LinkOn::Done, delay: Tick(0), take_units: false }), cancel_with: None, coord: None }).unwrap();
    for (u, m) in [(200, a), (201, a), (202, b), (203, b)] { e.submit(storm_core::engine::Command::AssignMission { unit: UnitId(u), mission: m }); }
    let intel = [Intel { lat: 55.35 * DEG, lon: 20.0 * DEG, domain: storm_core::engine::sense::LAND, count: 2, error: 1_000.0 }];
    attach_with(&mut e, 1, Config::parse("otan", "agressif", "expert").unwrap(), &intel);
    e.run_until(Tick(100 * 60 * 10));
    assert!(e.link_can_fire(b));
    assert_eq!(e.missions()[&b].state, MissionState::Waiting, "{}", log(&e));
    for u in [202, 203] { assert_eq!(e.mission_of(UnitId(u)), Some(b), "{}", log(&e)); }
    assert!(!e.decisions().iter().any(|d| d.text.contains("|B") || d.text.ends_with("|B")), "{}", log(&e));
}

#[test]
fn two_strikes_of_one_sector_share_a_coordination_group() {
    // Opportunist Russian commander (no SEAD), an enemy ship seen in the zone to destroy: the
    // strike of the sector and the opportunity strike on the ship leave together.
    let z = Zone { lat: 54.6 * DEG, lon: 20.0 * DEG, radius: 10_000.0 };
    let mut e = air_world(33, 8, 0, ObjectiveKind::Destroy { zone: z, platforms: vec![] });
    let r = e.add_sensor_model(radar());
    e.spawn(ship(300, 1, 54.45, 20.0, 80)).unwrap();
    e.fit_sensors(UnitId(300), vec![Fit { model: r, on: true }]).unwrap();
    e.spawn(ship(301, 0, 54.6, 20.0, 81)).unwrap();
    let sig = e.add_signature(storm_core::engine::sense::Signature { rcs: [1000.0; 4], ..Default::default() });
    e.set_signature(UnitId(301), sig).unwrap();
    attach(&mut e, 1, Config::parse("russie", "opportuniste", "veteran").unwrap());
    e.run_until(Tick(100 * 60 * 4));
    let strikes: Vec<_> = of_kind(&e, 1, |k| matches!(k, MissionKind::Strike { .. }));
    assert_eq!(strikes.len(), 2, "{}", log(&e));
    let g = strikes[0].links.coord.expect("coordinated");
    assert_eq!(strikes[1].links.coord, Some(g));
    assert_eq!(e.coord_group_name(g), Some("ia:Nord"));
    assert!(strikes.iter().all(|m| m.links.after.is_none() && m.state == MissionState::Active));
    assert!(e.decisions().iter().any(|d| d.text == format!("@ai.link_coord|ia:Nord|{}, {}", strikes[0].name, strikes[1].name)), "{}", log(&e));
}

/// Point 7.4 (IA2.4): a patrol far from the bases gets a tanker racetrack on the way, flown by the
/// side's tanker; the tanker is kept out of the other missions.
#[test]
fn a_far_patrol_gets_a_tanker_racetrack() {
    let mut e = Engine::new(31);
    let m = e.add_air_model(jet());
    let aa = e.add_weapon_model(weapon([80_000.0, 0.0, 0.0, 0.0]));
    let home = Some((51.0 * DEG, 20.0 * DEG, 0.0));
    for k in 0..3u32 {
        let id = UnitId(300 + k);
        e.spawn(UnitSpec { id, side: 1, platform: 71 + k / 2, lat: (51.0 + 0.01 * f64::from(k)) * DEG, lon: 20.0 * DEG, alt: 5000.0, hdg: 0.0,
                           max_speed: 300.0, motion: Motion::Air(m), spd: 200.0, fuel: 3200.0, home }).unwrap();
        if k < 2 {
            e.fit_weapons(id, Arsenal { launchers: vec![Launcher { weapon: aa, ready: 4, capacity: 4, reserve: 0, cycle: 200, reload: 0, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }],
                                        stores: vec![], channels: 0 }).unwrap();
        }
    }
    e.set_tanker(UnitId(302), 0.0);
    e.add_objective(Objective { id: 1, side: 1, name: "Nord".into(), kind: ObjectiveKind::Hold { zone: Zone { lat: 55.5 * DEG, lon: 20.0 * DEG, radius: 20_000.0 } }, value: 10.0, phase: 1 }).unwrap();
    attach(&mut e, 1, Config::parse("otan", "methodique", "expert").unwrap());
    e.run_until(Tick(100 * 120));
    let tankers = of_kind(&e, 1, |k| matches!(k, MissionKind::Tanker { .. }));
    assert_eq!(tankers.len(), 1, "{}", log(&e));
    assert!(tankers[0].legs.contains_key(&UnitId(302)), "{}", log(&e));
    let z = tankers[0].kind.zone().unwrap();
    assert!(z.lat > 51.0 * DEG && z.lat < 55.5 * DEG, "between the bases and the patrol");
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.aar_need|AAR-")), "{}", log(&e));
    // The tanker flies no patrol.
    for cap in of_kind(&e, 1, |k| matches!(k, MissionKind::AirPatrol { .. })) { assert!(!cap.legs.contains_key(&UnitId(302))); }
}

/// Lot M25 (point 7.9): the main effort is kept at least the doctrine's dwell time after it was
/// chosen (NATO: 45 min, longer than the 30 min cycle of the theatre plan), then it moves.
#[test]
fn the_main_effort_dwells_before_it_moves() {
    let dwell = crate::doctrine::params(crate::Doctrine::Nato).effort_dwell_min;
    assert!(dwell > 30.0);
    let mut e = axis_world_with("otan", "agressif", 3);
    e.run_until(Tick(100 * 60 * 180));
    let log = |e: &Engine| e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 6000, d.text)).collect::<Vec<_>>().join("\n");
    let t_change = e.decisions().iter().find(|d| d.text.starts_with("@ai.effort_change")).map(|d| d.tick).unwrap_or_else(|| panic!("{}", log(&e)));
    assert!(t_change.0 as f64 >= 100.0 * 60.0 * dwell, "{}", log(&e));
}

/// Lot M27: the commander's saved state keeps the bytes of earlier lots while the manoeuvre's
/// state is empty, and every combination of the trailing naval and manoeuvre states reads back.
#[test]
fn the_manoeuvre_state_keeps_older_saves_readable() {
    #[derive(serde::Serialize)]
    struct V5<'a> { side: u8, cfg: Config, calls: u64, memory: &'a situation::Memory, staff: &'a plan::Staff, space: &'a space::SpaceAi, geo: &'a geo::GeoAi, noticed: &'a std::collections::BTreeMap<u32, Tick>, subs: &'a subdepth::SubAi }
    #[derive(serde::Serialize)]
    struct V6<'a> { side: u8, cfg: Config, calls: u64, memory: &'a situation::Memory, staff: &'a plan::Staff, space: &'a space::SpaceAi, geo: &'a geo::GeoAi, noticed: &'a std::collections::BTreeMap<u32, Tick>, subs: &'a subdepth::SubAi, naval: &'a naval::NavalAi }
    let b = Brain::new(1, Config::parse("otan", "prudent", "veteran").unwrap());
    let v5 = |b: &Brain| bincode::serialize(&V5 { side: b.side, cfg: b.cfg, calls: b.calls, memory: &b.memory, staff: &b.staff, space: &b.space, geo: &b.geo, noticed: &b.noticed, subs: &b.subs }).unwrap();
    let v6 = |b: &Brain| bincode::serialize(&V6 { side: b.side, cfg: b.cfg, calls: b.calls, memory: &b.memory, staff: &b.staff, space: &b.space, geo: &b.geo, noticed: &b.noticed, subs: &b.subs, naval: &b.naval }).unwrap();
    assert_eq!(storm_core::engine::ai::Commander::save(&b), v5(&b));
    let mut n = b.clone();
    n.naval.capped.insert(3);
    assert_eq!(storm_core::engine::ai::Commander::save(&n), v6(&n));
    let back = |b: &Brain| { let s = storm_core::engine::ai::Commander::save(b); assert_eq!(rebuild(1, &s).unwrap().save(), s); };
    back(&b);
    back(&n);
    // Manoeuvre state with and without naval tasks.
    let mut m = b.clone();
    m.maneuver.home = Some((0.9, 0.3));
    m.maneuver.withdrawn.insert(2, maneuver::Withdrawal { since: Tick(5), lat: 0.9, lon: 0.31 });
    back(&m);
    let mut mn = n.clone();
    mn.maneuver = m.maneuver.clone();
    back(&mn);
    // A V6 state (naval tasks, before lot M27) reads with an empty manoeuvre.
    let r = rebuild(1, &v6(&n)).unwrap();
    assert_eq!(r.save(), v6(&n));
}

// ---- Lot M30b (registry 27.18, 27.23 to 27.25) ----

#[test]
fn a_lost_enemy_found_again_under_a_new_number_counts_once() {
    use storm_core::engine::ai::SideView;
    let mut a = seen_world(false);
    a.run_until(Tick(100 * 60));
    let view = SideView::new(&a, 1);
    let c = view.contacts()[0];
    let old = |k: u32, lat: f64| situation::Estimate { contact: k, lat: lat * DEG, lon: 18.0 * DEG, domain: c.domain, platform: None, seen: Tick(100 * 30), error: 500.0, live: false };
    let mut m = situation::Memory::default();
    // Lost 30 s ago some 500 m from the ship seen now: the same ship. Another 150 km away stays.
    m.enemies.insert(900, old(900, 55.205));
    m.enemies.insert(901, old(901, 56.5));
    assert_eq!(m.update(&view), vec![(900, c.contact)]);
    assert!(m.enemies.contains_key(&901) && !m.enemies.contains_key(&900) && m.enemies.contains_key(&c.contact));
}

#[test]
fn the_suppression_needs_an_air_defence_not_the_memory_of_a_fighter() {
    use storm_core::engine::ai::SideView;
    let e = small_world();
    let est = |k: u32, domain: u8| situation::Estimate { contact: k, lat: 55.0 * DEG, lon: 20.0 * DEG, domain, platform: None, seen: Tick(0), error: 1_000.0, live: false };
    let mut m = situation::Memory::default();
    m.enemies.insert(1, est(1, AIR));
    let s = situation::Situation::build(&SideView::new(&e, 1), &m);
    assert_eq!(s.threat(55.0 * DEG, 20.0 * DEG, AIR), 1);
    assert_eq!(s.air_defences(55.0 * DEG, 20.0 * DEG, plan::SEAD_MIN_REACH), 0);
    m.enemies.insert(2, est(2, storm_core::engine::sense::LAND));
    let s = situation::Situation::build(&SideView::new(&e, 1), &m);
    assert_eq!(s.air_defences(55.0 * DEG, 20.0 * DEG, plan::SEAD_MIN_REACH), 1);
}

#[test]
fn a_recruit_keeps_the_initial_intelligence() {
    let est = situation::Estimate { contact: INTEL_CONTACTS, lat: 0.0, lon: 0.0, domain: SURFACE, platform: None, seen: Tick(0), error: 1_000.0, live: false };
    let recruit = doctrine::tuning(&Config::parse("otan", "methodique", "recrue").unwrap()).memory_s;
    let late = Tick((recruit as u64 + 600) * 100);
    assert!(in_estimates(INTEL_CONTACTS, &est, late, recruit));
    assert!(!in_estimates(5, &situation::Estimate { contact: 5, ..est.clone() }, late, recruit));
}

#[test]
fn a_protected_aircraft_is_an_air_sector_and_a_scenario_mission_to_come_holds_its_units() {
    use storm_core::engine::ai::SideView;
    let e = air_world(3, 1, 1, ObjectiveKind::Protect { units: vec![UnitId(200)] });
    let s = plan::sectors(&SideView::new(&e, 1));
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].domains, AIR, "no sea patrol nor ground defence for an aircraft");
    let mut e = small_world();
    assert_eq!(SideView::new(&e, 1).mission_of(UnitId(2)), None);
    e.schedule(Tick(100 * 600), storm_core::engine::Command::AssignMission { unit: UnitId(2), mission: 77 });
    assert_eq!(SideView::new(&e, 1).mission_of(UnitId(2)), Some(77));
}

#[test]
fn a_scenario_setting_of_the_side_wins_over_the_doctrine() {
    use storm_core::engine::airlog as al;
    let mut e = small_world();
    e.schedule(Tick(0), storm_core::engine::Command::SetAirLogistics { side: 1, mission: None, option: al::RELIEF as u8, on: Some(false) });
    attach(&mut e, 1, Config::parse("russie", "agressif", "expert").unwrap());
    e.run_until(Tick(100 * 30));
    assert_eq!(e.air_logistics().codes(1, None)[al::RELIEF], 2, "{:?}", e.decisions());
    assert!(e.decisions().iter().any(|d| d.text == "@ai.scenario_setting|~air.log.relief"));
    // The doctrine's other choice still applies.
    assert!(e.decisions().iter().any(|d| d.text == "@ai.air_logistics_on|~air.log.relief_pool"));
}
