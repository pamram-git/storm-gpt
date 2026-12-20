//! Air logistics of the missions (point 7.4, task IA2.4 of lot P14): choice of the loadout at
//! rearming, continuous patrols, air-to-air refuelling, airborne early warning. Fixed seeds:
//! each run is deterministic.

use super::airlog::{self as al, LoadoutDef};
use super::missions::{MissionKind, Zone};
use super::save::Snapshot;
use super::weapons::{Arsenal, Launcher, Seeker, SeekerKind, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;

fn weapon(name: &str, range: [f64; 4], seeker: Option<Seeker>) -> WeaponModel {
    let none = crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    WeaponModel { name: name.into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: range, speed: 300.0, explosive: 20.0,
        pok: [0.9; 4], needs_channel: false, kin: None, profile: none, stage: None, seeker, lethal_radius: 10.0, decoy: None, cep: [0.0; 2],
        rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

fn launcher(weapon: u32, n: u32) -> Launcher {
    Launcher { weapon, ready: n, capacity: n, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }
}

/// An aircraft of the test fighter model based at (55° N, 18° E).
fn jet(id: u32, lat: f64, lon: f64, alt: f64, fuel: f64, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: lon * DEG, alt, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(model), spd: if alt > 0.0 { 220.0 } else { 0.0 }, fuel, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }

fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }

/// A fighter on the ground at a base with a stock of 10 air-to-air missiles and 10 bombs, carrying
/// 4 bombs; its platform has two published configurations: 0 "strike" (4 bombs), 1 "cap" (4 AAM).
fn armed_base(seed: u64) -> (Engine, u32, u32) {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    let aam = e.add_weapon_model(weapon("AAM", [120_000.0, 0.0, 0.0, 0.0], None));
    let bomb = e.add_weapon_model(weapon("BOMB", [0.0, 8_000.0, 8_000.0, 0.0], None));
    e.spawn(jet(1, 55.0, 18.0, 0.0, 3_200.0, f)).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(bomb, 4)], stores: vec![], channels: 0 }).unwrap();
    e.set_base_stock("B", 55.0 * DEG, 18.0 * DEG, [(aam, 10), (bomb, 10)].into());
    e.set_loadout_catalog(1, vec![
        LoadoutDef { key: "strike".into(), name: "strike".into(), launchers: vec![launcher(bomb, 4)] },
        LoadoutDef { key: "cap".into(), name: "cap".into(), launchers: vec![launcher(aam, 4)] },
    ]);
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(3_000) });
    (e, aam, bomb)
}

fn load_of(e: &Engine, id: u32) -> Vec<(u32, u32)> { e.arsenal(UnitId(id)).unwrap().launchers.iter().map(|l| (l.weapon, l.ready)).collect() }

#[test]
fn an_aircraft_takes_the_configuration_of_its_mission_from_the_stock_of_its_base() {
    let (mut e, aam, bomb) = armed_base(81);
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(56.0, 18.0, 30.0), alt: 9_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 3);
    assert_eq!(load_of(&e, 1), vec![(aam, 4)], "{:?}", e.decisions());
    let stock = &e.world.resource::<damage::Airbases>().stocks[0].items;
    assert_eq!((stock[&aam], stock[&bomb]), (6, 14), "the bombs went back to the stock");
    assert!(said(&e, "@air.loadout|1|cap|CAP-1|~air.why_loadout.better|4|0"), "{:?}", e.decisions());
    assert_eq!(e.air_logistics().fitted.get(&UnitId(1)), Some(&1));
    // On the ground at least the time to change it.
    match e.unit(UnitId(1)).unwrap().task { Task::Grounded { until } => assert!(until.0 as f64 * crate::time::TICK_S >= al::RECONFIG_S), t => panic!("{t:?}") }
    // Decided once: no other change.
    let n = e.decisions().len();
    run_s(&mut e, 5);
    assert_eq!(e.decisions().len(), n);

    // Option off for the side: it keeps its bombs.
    let (mut e, _, bomb) = armed_base(81);
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(56.0, 18.0, 30.0), alt: 9_000.0 }).unwrap();
    e.submit(Command::SetAirLogistics { side: 0, mission: None, option: al::LOADOUT as u8, on: Some(false) });
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 3);
    assert_eq!(load_of(&e, 1), vec![(bomb, 4)]);
    assert!(!said(&e, "@air.loadout"));

    // A strike keeps what suits it; a configuration imposed by the player is taken.
    let (mut e, aam, bomb) = armed_base(81);
    e.define_mission(1, 0, "STRIKE-1", MissionKind::Strike { zone: zone(56.0, 18.0, 10.0), domains: sense::LAND, alt: 3_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 3);
    assert_eq!(load_of(&e, 1), vec![(bomb, 4)]);
    assert!(e.exec(e.tick(), Command::SetMissionLoadout { id: 1, platform: 1, loadout: Some(1) }));
    assert!(!e.exec(e.tick(), Command::SetMissionLoadout { id: 1, platform: 1, loadout: Some(7) }), "no such configuration");
    run_s(&mut e, 2);
    assert_eq!(load_of(&e, 1), vec![(aam, 4)]);
    assert!(said(&e, "@air.loadout|1|cap|STRIKE-1|~air.why_loadout.imposed"), "{:?}", e.decisions());
}

#[test]
fn configurations_are_scored_for_the_mission() {
    let arm = Seeker { kind: SeekerKind::AntiRadiation, range: 50_000.0, half_fov: 0.5 };
    let models = vec![weapon("AAM", [100_000.0, 0.0, 0.0, 0.0], None), weapon("BOMB", [0.0, 8_000.0, 8_000.0, 0.0], None), weapon("ARM", [0.0, 100_000.0, 100_000.0, 0.0], Some(arm))];
    let sead = MissionKind::Sead { zone: zone(56.0, 18.0, 10.0), alt: 6_000.0 };
    assert!(al::score(&sead, &models, &[(2, 2), (0, 2)]) > al::score(&sead, &models, &[(1, 6), (0, 2)]), "anti-radiation first");
    let cap = MissionKind::AirPatrol { zone: zone(56.0, 18.0, 10.0), alt: 6_000.0 };
    assert!(al::score(&cap, &models, &[(0, 4)]) > al::score(&cap, &models, &[(0, 2), (1, 4)]));
    let strike = MissionKind::Strike { zone: zone(56.0, 18.0, 10.0), domains: sense::LAND, alt: 6_000.0 };
    assert!(al::score(&strike, &models, &[(1, 4), (0, 2)]) > al::score(&strike, &models, &[(1, 4)]), "self-defence second");
    assert_eq!(al::score(&MissionKind::Recon { zone: zone(56.0, 18.0, 10.0) }, &models, &[(0, 4)]), None);
    assert_eq!(al::station_size(1), 1);
    assert_eq!(al::station_size(2), 1);
    assert_eq!(al::station_size(5), 3);
}

/// Two fighters on the ground at their base for a patrol 110 km north, continuous or not.
fn patrol(seed: u64, relief: bool) -> Engine {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    for id in [1, 2] {
        e.spawn(jet(id, 55.0, 18.0, 0.0, 3_200.0, f)).unwrap();
        e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(id), until: Tick(150) });
    }
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(56.0, 18.0, 30.0), alt: 9_000.0 }).unwrap();
    if relief { e.submit(Command::SetAirLogistics { side: 0, mission: Some(1), option: al::RELIEF as u8, on: Some(true) }); }
    for id in [1, 2] { e.submit(Command::AssignMission { unit: UnitId(id), mission: 1 }); }
    e
}

fn stage(e: &Engine, id: u32) -> Option<u8> { e.missions().get(&1).and_then(|m| m.legs.get(&UnitId(id))).map(|l| l.stage) }

#[test]
fn a_continuous_patrol_is_relieved_before_its_bingo() {
    let mut e = patrol(82, true);
    run_s(&mut e, 5);
    assert!(said(&e, "@air.relief_reserve|2|CAP-1|1|1"), "{:?}", e.decisions());
    assert_eq!(e.unit(UnitId(2)).unwrap().task, Task::Grounded { until: decks::AWAITING });
    assert!(!matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }), "the first one is up");
    // Until the relief takes off.
    let mut n = 0;
    while !said(&e, "@air.relief|2|1|CAP-1") && n < 6 * 360 { run_s(&mut e, 10); n += 1; }
    assert!(said(&e, "@air.relief|2|1|CAP-1"), "{:?}", e.decisions());
    assert_ne!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase, "relieved before it leaves");
    // The relief is on station before the first one leaves it.
    let mut n = 0;
    while stage(&e, 2) != Some(1) && n < 2 * 360 {
        run_s(&mut e, 5);
        n += 1;
        if stage(&e, 2) != Some(1) { assert!(!matches!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase | Task::Grounded { .. }), "gap in the patrol"); }
    }
    assert_eq!(stage(&e, 2), Some(1));
    // The first one goes home, then waits in reserve at the end of its turnaround.
    let mut n = 0;
    while !said(&e, "@air.relief_reserve|1|CAP-1") && n < 6 * 360 { run_s(&mut e, 10); n += 1; }
    assert!(said(&e, "@air.relief_reserve|1|CAP-1|1|1"), "{:?}", e.decisions());

    // Without the option, both fly.
    let mut e = patrol(82, false);
    run_s(&mut e, 5);
    assert!(e.units().iter().all(|u| !matches!(u.task, Task::Grounded { .. })));
    assert!(e.air_logistics().reserve.is_empty());
}

/// A fighter on patrol 280 km from its base, short of fuel, and a tanker on station half-way.
fn refuel(seed: u64, aar: bool) -> Engine {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 57.5, 18.0, 9_000.0, 1_300.0, f)).unwrap();
    e.spawn(jet(2, 56.0, 18.0, 8_000.0, 3_200.0, f)).unwrap();
    e.set_tanker(UnitId(2), 0.0);
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(57.5, 18.0, 30.0), alt: 9_000.0 }).unwrap();
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: zone(56.0, 18.0, 20.0), alt: 8_000.0 }).unwrap();
    if !aar { e.submit(Command::SetAirLogistics { side: 0, mission: Some(1), option: al::AAR as u8, on: Some(false) }); }
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    e
}

#[test]
fn an_aircraft_short_of_fuel_refuels_from_a_tanker_on_station_then_resumes() {
    let mut e = refuel(83, true);
    run_s(&mut e, 3);
    assert!(said(&e, "@air.aar_go|1|2|CAP-1"), "{:?}", e.decisions());
    assert!(e.air_logistics().refuelling(UnitId(1)));
    let tanker_before = e.unit(UnitId(2)).unwrap().fuel;
    let mut n = 0;
    while !said(&e, "@air.aar_done|1|2") && n < 360 {
        run_s(&mut e, 10);
        n += 1;
        assert_ne!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase, "{:?}", e.decisions());
    }
    assert!(said(&e, "@air.aar_done|1|2"), "{:?}", e.decisions());
    let (u, k) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(2)).unwrap());
    // Full, or all the tanker could give (the test tanker is a fighter).
    assert!(u.fuel > 2_000.0, "refuelled: {}", u.fuel);
    assert!(k.fuel < tanker_before - 1_000.0, "the tanker gave it: {}", k.fuel);
    assert!(!e.air_logistics().refuelling(UnitId(1)));
    // It goes back to its patrol.
    run_s(&mut e, 900);
    assert_eq!(stage(&e, 1), Some(1));
    assert_ne!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);

    // Not allowed by its mission: it goes home at its bingo.
    let mut e = refuel(83, false);
    run_s(&mut e, 1_800);
    assert!(!said(&e, "@air.aar_go"));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase | Task::Grounded { .. }));
}

#[test]
fn a_refuelling_without_tanker_ends_and_the_aircraft_takes_its_mission_up_again() {
    let mut e = refuel(84, true);
    run_s(&mut e, 3);
    assert!(e.air_logistics().refuelling(UnitId(1)));
    // The tanker is lost.
    let ent = e.index[&UnitId(2)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    run_s(&mut e, 2);
    assert!(said(&e, "@air.aar_abort|1|2|~air.why_aar.tanker_lost"), "{:?}", e.decisions());
    assert!(!e.air_logistics().refuelling(UnitId(1)));
    // Still above its bingo: back to its patrol, then home at its bingo.
    assert_ne!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
    run_s(&mut e, 1_800);
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase | Task::Grounded { .. }));
}

#[test]
fn an_early_warning_aircraft_flies_its_racetrack() {
    let mut e = Engine::new(85);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 55.0, 18.0, 6_000.0, 3_200.0, f)).unwrap();
    e.define_mission(1, 0, "AEW-1", MissionKind::Aew { zone: zone(56.0, 18.0, 30.0), alt: 9_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 1_200);
    let u = e.unit(UnitId(1)).unwrap();
    assert_eq!(stage(&e, 1), Some(1));
    assert!(zone(56.0, 18.0, 30.0).contains(u.lat, u.lon), "on its racetrack");
    assert!((u.alt - 9_000.0).abs() < 500.0);
    assert_eq!(MissionKind::Aew { zone: zone(56.0, 18.0, 30.0), alt: 0.0 }.code(), "AEW");
    assert_eq!(MissionKind::Tanker { zone: zone(56.0, 18.0, 30.0), alt: 0.0 }.label(), "mk.tanker");
}

#[test]
fn air_logistics_survive_a_save_and_a_format_41_save_is_read_without_them() {
    let mut e = refuel(86, true);
    e.submit(Command::SetAirLogistics { side: 0, mission: None, option: al::RELIEF as u8, on: Some(true) });
    run_s(&mut e, 30);
    assert!(!e.air_logistics().refuel.is_empty() && !e.air_logistics().sides.is_empty());
    let mut back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.air_logistics(), e.air_logistics());
    assert_eq!(back.fingerprint(), e.fingerprint());
    run_s(&mut e, 120);
    run_s(&mut back, 120);
    assert_eq!(back.fingerprint(), e.fingerprint(), "the same future");
    let s = e.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    raw.truncate(raw.len() - super::save::tail_len(&s, "air_logistics"));
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&41u32.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let old = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(old.air_logistics, al::AirLogistics::default());
    assert_eq!(old.units, s.units);
    // Options: mission over side over default.
    let mut a = al::AirLogistics::default();
    assert!(a.enabled(0, 1, al::LOADOUT) && !a.enabled(0, 1, al::RELIEF) && a.enabled(0, 1, al::AAR));
    a.sides.insert(0, [0, 1, 0]);
    assert!(a.enabled(0, 1, al::RELIEF));
    a.missions.insert(1, [0, 2, 0]);
    assert!(!a.enabled(0, 1, al::RELIEF) && a.enabled(0, 2, al::RELIEF));
}

#[test]
fn a_tanker_refuels_two_receivers_at_a_time() {
    // Three fighters of the same patrol short of fuel, one tanker (decision of P of 05/12/2026:
    // two receivers at a time, one on each wing pod).
    let mut e = Engine::new(87);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 57.5, 18.0, 9_000.0, 1_300.0, f)).unwrap();
    e.spawn(jet(3, 57.5, 18.05, 9_000.0, 1_300.0, f)).unwrap();
    e.spawn(jet(4, 57.5, 17.95, 9_000.0, 1_300.0, f)).unwrap();
    e.spawn(jet(2, 56.0, 18.0, 8_000.0, 3_200.0, f)).unwrap();
    e.set_tanker(UnitId(2), 0.0);
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(57.5, 18.0, 30.0), alt: 9_000.0 }).unwrap();
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: zone(56.0, 18.0, 20.0), alt: 8_000.0 }).unwrap();
    for u in [1, 3, 4] { e.submit(Command::AssignMission { unit: UnitId(u), mission: 1 }); }
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    let (mut most, mut n) = (0, 0);
    while n < 360 {
        run_s(&mut e, 5);
        n += 1;
        let c = e.air_logistics().refuel.values().filter(|r| r.contact && r.tanker == UnitId(2)).count();
        assert!(c <= super::airlog::AAR_POINTS, "{c} receivers in contact");
        most = most.max(c);
        if most == 2 { break; }
    }
    assert_eq!(most, 2, "two receivers in contact at once: {:?}", e.decisions());
}

/// P, 20/12/2026 (TA-02): an aircraft cannot be put on a ground defence, delay or screen; it can
/// still join an air mission.
#[test]
fn an_aircraft_is_refused_a_ground_holding_mission() {
    let mut e = Engine::new(5);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 55.0, 18.0, 6_000.0, 3_000.0, f)).unwrap();
    e.define_mission(1, 0, "DEF-1", MissionKind::GroundDefend { zone: zone(55.0, 18.0, 15.0) }).unwrap();
    e.define_mission(2, 0, "CAP-2", MissionKind::AirPatrol { zone: zone(55.0, 18.0, 30.0), alt: 6_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 2);
    assert_eq!(e.mission_of(UnitId(1)), None);
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 2 });
    run_s(&mut e, 2);
    assert_eq!(e.mission_of(UnitId(1)), Some(2));
}

/// P, 20/12/2026 (TA-02): only a tanker flies a tanker mission (an E-3 had been given one).
#[test]
fn only_a_tanker_joins_a_tanker_mission() {
    let mut e = Engine::new(6);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 55.0, 18.0, 8_000.0, 3_000.0, f)).unwrap();
    e.spawn(jet(2, 55.1, 18.0, 8_000.0, 3_000.0, f)).unwrap();
    e.set_tanker(UnitId(2), 0.0);
    e.define_mission(1, 0, "AAR-1", MissionKind::Tanker { zone: zone(55.0, 18.0, 20.0), alt: 8_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 1 });
    run_s(&mut e, 2);
    assert_eq!(e.mission_of(UnitId(1)), None);
    assert_eq!(e.mission_of(UnitId(2)), Some(1));
}
