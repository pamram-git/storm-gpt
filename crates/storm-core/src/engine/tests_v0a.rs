//! Lot V0b: behaviour corrections found while writing the user manual (registry 26.46, 27.2 to
//! 27.5).

use super::damage::FUEL_ITEM;
use super::save::Snapshot;
use super::*;
use crate::math::DEG;

fn resume(e: &Engine, land: bool) -> Engine {
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    if land {
        r.set_land(super::tests::test_land());
        r.set_roads(super::tests::test_roads());
    }
    r
}

/// Registry 26.46: ground vehicles saved while they drive, on the road and across country,
/// resume bit for bit, wherever the save falls within the second.
#[test]
fn ground_vehicles_driving_resume_bit_for_bit() {
    let start = || {
        let mut e = super::tests::road_world();
        e.spawn(UnitSpec { id: UnitId(2), side: 0, platform: 0, lat: 54.099 * DEG, lon: 14.003 * DEG, alt: 0.0, hdg: 0.0,
            max_speed: 60.0 / 3.6, motion: Motion::Ground(0), spd: 0.0, fuel: 1100.0, home: None }).unwrap();
        // On the road, then off it to a goal east of its end; the other across country, through the forest.
        e.submit(Command::Goto { unit: UnitId(1), lat: 54.402 * DEG, lon: 14.02 * DEG, speed: f64::INFINITY });
        e.submit(Command::SetRoads { unit: UnitId(2), roads: false });
        e.submit(Command::Goto { unit: UnitId(2), lat: 54.30 * DEG, lon: 14.03 * DEG, speed: 40.0 / 3.6 });
        e
    };
    let mut a = start();
    assert!(a.unit(UnitId(1)).is_some());
    for at in [6_000u64, 6_037, 6_099, 6_100, 60_050, 150_099, 200_001] {
        a.run_until(Tick(at));
        let mut r = resume(&a, true);
        let mut c = start();
        c.run_until(Tick(at));
        let end = Tick(at + 60 * 100 * 10);
        r.run_until(end);
        c.run_until(end);
        for id in [UnitId(1), UnitId(2)] { assert_eq!(c.unit(id), r.unit(id), "save at {at}"); }
        assert_eq!(c.fingerprint(), r.fingerprint(), "save at {at}");
    }
    // The vehicles did drive and burn fuel.
    let u = a.unit(UnitId(1)).unwrap();
    assert!(u.fuel < 1100.0 && motion::distance(u.lat, u.lon, 54.099 * DEG, 14.001 * DEG) > 10_000.0, "{u:?}");
}

/// Registry 26.46: an aircraft waiting at a base whose fuel stock is dry stays on the ground after
/// a load too (the bases with a stock were not restored until the next second: it took off at
/// once with full tanks).
#[test]
fn an_aircraft_held_by_a_dry_stock_stays_grounded_after_a_load() {
    let mut e = Engine::new(31);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(f), spd: 0.0, fuel: 300.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    e.set_base_stock("B", 55.0 * DEG, 18.0 * DEG, [(0, 1), (FUEL_ITEM, 600)].into());
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(3_000) });
    // Told to take off (registry 27.3: without an order it would stay on the ground anyway).
    e.exec(Tick(0), Command::TakeOff { unit: UnitId(1) });
    // Just after the second of tick 4 050.
    e.run_until(Tick(4_051));
    let mut r = resume(&e, false);
    e.run_until(Tick(5_000));
    r.run_until(Tick(5_000));
    assert!(matches!(r.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }), "{:?}", r.unit(UnitId(1)));
    assert_eq!(e.unit(UnitId(1)), r.unit(UnitId(1)));
    assert_eq!(e.fingerprint(), r.fingerprint());
}

// ---- Registry 27.4 ---------------------------------------------------------------------------

fn weapon(name: &str, range: [f64; 4], decoy: Option<weapons::DecoyKind>) -> weapons::WeaponModel {
    let none = crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    weapons::WeaponModel { name: name.into(), kind: weapons::WeaponKind::Missile, range_min: [0.0; 4], range_max: range, speed: 300.0, explosive: 20.0,
        pok: [0.9; 4], needs_channel: false, kin: None, profile: none, stage: None, seeker: None, lethal_radius: 10.0, decoy, cep: [0.0; 2],
        rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

fn launcher(weapon: u32, ready: u32, capacity: u32) -> weapons::Launcher {
    weapons::Launcher { weapon, ready, capacity, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }
}

/// Fighters 1 and 2 at a base with no declared stock, carrying `bombs` of 4 bombs and `flares` of
/// 30 flares, on the ground until 30 s.
fn bare_base(bombs: u32, flares: u32) -> (Engine, u32, u32) {
    let mut e = Engine::new(27);
    let f = e.add_air_model(crate::flight::test_fighter());
    let bomb = e.add_weapon_model(weapon("BOMB", [0.0, 8_000.0, 8_000.0, 0.0], None));
    let flare = e.add_weapon_model(weapon("FLARE", [0.0; 4], Some(weapons::DecoyKind::Flare)));
    for id in [1, 2] {
        e.spawn(UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 600.0,
            motion: Motion::Air(f), spd: 0.0, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
        e.fit_weapons(UnitId(id), weapons::Arsenal { launchers: vec![launcher(bomb, bombs, 4), launcher(flare, flares, 30)], stores: vec![], channels: 0 }).unwrap();
        e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(id), until: Tick(3_000) });
    }
    (e, bomb, flare)
}

fn ready(e: &Engine, id: u32) -> Vec<u32> { e.arsenal(UnitId(id)).unwrap().launchers.iter().map(|l| l.ready).collect() }

#[test]
fn a_base_without_a_declared_stock_rearms_from_three_loads_per_aircraft() {
    let (mut e, bomb, flare) = bare_base(1, 0);
    e.run_until(Tick(200));
    // Both rearmed: bombs from the stock opened for the base, flares made up without stock.
    assert_eq!(ready(&e, 1), vec![4, 30]);
    assert_eq!(ready(&e, 2), vec![4, 30]);
    let ab = e.airbases();
    assert_eq!(ab.stocks.len(), 1);
    assert!(ab.stocks[0].is_default());
    // Three loads of each of the two aircraft (24 bombs), less the 3 + 3 taken; no flares, no fuel.
    assert_eq!(ab.stocks[0].items.get(&bomb), Some(&18));
    assert!(!ab.stocks[0].items.contains_key(&flare) && !ab.stocks[0].items.contains_key(&FUEL_ITEM));
    // Fuel stays free at take-off (no fuel stock opened).
    assert!(e.world.resource::<damage::Closures>().1.is_empty());
    // Once per turnaround.
    e.run_until(Tick(2_000));
    assert_eq!(e.airbases().stocks[0].items.get(&bomb), Some(&18));
}

#[test]
fn flares_are_made_up_at_a_stocked_base_too() {
    let (mut e, bomb, _) = bare_base(4, 2);
    e.set_base_stock("B", 55.0 * DEG, 18.0 * DEG, [(bomb, 5)].into());
    e.run_until(Tick(200));
    assert_eq!(ready(&e, 1), vec![4, 30]);
    let ab = e.airbases();
    assert_eq!(ab.stocks.len(), 1);
    assert_eq!(ab.stocks[0].name, "B");
    assert_eq!(ab.stocks[0].items.get(&bomb), Some(&5));
}

/// A fighter with bombs on a strike over an empty zone: it comes home without a shot.
fn strike(seed: u64) -> Engine {
    let (mut e, _, _) = bare_base(4, 30);
    e.world.resource_mut::<Clock>().seed = seed;
    let z = missions::Zone { lat: 55.5 * DEG, lon: 18.0 * DEG, radius: 10_000.0 };
    e.define_mission(1, 0, "STRIKE-1", missions::MissionKind::Strike { zone: z, domains: sense::LAND, alt: 3_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e
}

#[test]
fn a_strike_back_without_a_shot_has_failed() {
    let mut e = strike(1);
    let mut t = 0;
    while e.missions()[&1].state == missions::MissionState::Active && t < 3 * 3600 { t += 30; e.run_until(Tick(t * 100)); }
    assert_eq!(e.missions()[&1].state, missions::MissionState::Failed, "after {t} s");

    // The same with a bomb released on the way: done.
    // (Registry 46.7: released over the zone, reached at about 4 min; the aircraft no longer circles
    // it for minutes before turning home.)
    let mut e = strike(1);
    e.run_until(Tick(100 * 240));
    let t = e.tick();
    e.world.resource_mut::<weapons::EngageLog>().push(weapons::Event::Launch { t, munition: 999, shooter: UnitId(1), weapon: 0,
        aim: weapons::Aim::Point { lat: 55.5 * DEG, lon: 18.0 * DEG, alt: 0.0 } });
    let mut s = 240;
    while e.missions()[&1].state == missions::MissionState::Active && s < 3 * 3600 { s += 30; e.run_until(Tick(s * 100)); }
    assert_eq!(e.missions()[&1].state, missions::MissionState::Done, "after {s} s");
}

// ---- Registry 27.3 ---------------------------------------------------------------------------

/// A fighter on the ground at a land base with a runway (unit 50), its turnaround ending at 30 s.
fn land_base() -> Engine {
    let mut e = Engine::new(273);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(f), spd: 0.0, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    e.spawn(UnitSpec { id: UnitId(50), side: 0, platform: 2, lat: 55.0 * DEG, lon: 18.005 * DEG, alt: 0.0, hdg: 0.0, max_speed: 0.0,
        motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e.set_structure(UnitId(50), damage::Rule { function: damage::Function::Runway, threshold: 0.5, repair: 3600.0, radius: 500.0 }).unwrap();
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(3_000) });
    e
}

fn grounded(e: &Engine) -> bool { matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }) }

#[test]
fn an_aircraft_without_a_mission_stays_on_the_ground() {
    let mut e = land_base();
    e.run_until(Tick(100 * 3600));
    assert!(grounded(&e), "{:?}", e.unit(UnitId(1)));
    // Take off: it leaves and circles over its base, then stays on the ground once back.
    e.submit(Command::TakeOff { unit: UnitId(1) });
    e.run_until(Tick(e.tick().0 + 100 * 60));
    let u = e.unit(UnitId(1)).unwrap();
    assert!(!grounded(&e) && u.alt > 0.0, "{u:?}");
    e.run_until(Tick(e.tick().0 + 100 * 600));
    let u = e.unit(UnitId(1)).unwrap();
    assert!(motion::distance(u.lat, u.lon, 55.0 * DEG, 18.0 * DEG) < 15_000.0, "over its base: {u:?}");
    // Stay on the ground: home, then on the ground for good.
    e.submit(Command::StayOnGround { unit: UnitId(1) });
    e.run_until(Tick(e.tick().0 + 100 * 3600 * 2));
    assert!(grounded(&e), "{:?}", e.unit(UnitId(1)));
}

#[test]
fn a_transit_ordered_on_the_ground_waits_for_the_turnaround_and_a_runway() {
    let mut e = land_base();
    e.submit(Command::Goto { unit: UnitId(1), lat: 55.5 * DEG, lon: 18.0 * DEG, speed: 250.0 });
    e.run_until(Tick(2_900));
    assert!(grounded(&e), "not before the end of the turnaround: {:?}", e.unit(UnitId(1)));
    e.run_until(Tick(3_200));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Goto { .. }), "{:?}", e.unit(UnitId(1)));

    // Runway destroyed: the order is kept, the aircraft stays on the ground.
    let mut e = land_base();
    let ent = e.index[&UnitId(50)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    e.submit(Command::Goto { unit: UnitId(1), lat: 55.5 * DEG, lon: 18.0 * DEG, speed: 250.0 });
    e.run_until(Tick(100 * 600));
    assert!(grounded(&e), "{:?}", e.unit(UnitId(1)));
    assert!(matches!(e.unit(UnitId(1)).unwrap().mission, Mission::Transit { .. }));
}

#[test]
fn a_patrol_aircraft_told_to_stay_on_the_ground_comes_home_and_stays() {
    let mut e = land_base();
    let r = e.add_route(vec![(55.3 * DEG, 18.0 * DEG), (55.3 * DEG, 18.5 * DEG)]);
    e.submit(Command::Patrol { unit: UnitId(1), route: r, speed: 220.0, alt: 6000.0 });
    e.run_until(Tick(100 * 600));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Patrol { .. }), "{:?}", e.unit(UnitId(1)));
    e.submit(Command::StayOnGround { unit: UnitId(1) });
    e.run_until(Tick(100 * 3600 * 3));
    assert!(grounded(&e), "{:?}", e.unit(UnitId(1)));
    assert_eq!(e.unit(UnitId(1)).unwrap().mission, Mission::None);
}

// ---- Registry 27.5 ---------------------------------------------------------------------------

fn airborne(e: &mut Engine, id: u32, lat: f64, lon: f64) {
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: lon * DEG, alt: 6_000.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(f), spd: 220.0, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
}

#[test]
fn an_early_warning_aircraft_radiates_and_flies_its_racetrack_at_cruise_speed() {
    let mut e = Engine::new(275);
    airborne(&mut e, 1, 55.0, 18.0);
    let r = e.add_sensor_model(super::tests::test_sensor(sense::SensorKind::Radar, sense::AIR, 300_000.0, 10.0));
    e.fit_sensors(UnitId(1), vec![sense::Fit { model: r, on: false }]).unwrap();
    let z = missions::Zone { lat: 55.3 * DEG, lon: 18.0 * DEG, radius: 30_000.0 };
    e.define_mission(1, 0, "AEW-1", missions::MissionKind::Aew { zone: z, alt: 9_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.run_until(Tick(100 * 60));
    assert!(e.fits(UnitId(1))[0].on, "radar on from the first order");
    e.run_until(Tick(100 * 1200));
    let u = e.unit(UnitId(1)).unwrap();
    let cruise = crate::flight::test_fighter().v_cruise(9_000.0).min(600.0);
    assert!((cruise - missions::AIR_TRANSIT).abs() > 1.0 && (cruise - 220.0).abs() > 1.0, "a cruise speed of its own: {cruise}");
    match u.task { Task::Goto { speed, .. } => assert!((speed - cruise).abs() < 1e-9, "{speed} against {cruise}"), t => panic!("{t:?}") }
    assert!(e.fits(UnitId(1))[0].on);
}

#[test]
fn a_sead_aircraft_fires_at_the_radar_first() {
    let mut e = Engine::new(2755);
    airborne(&mut e, 1, 55.0, 18.0);
    let arm = e.add_weapon_model(weapon("ARM", [0.0, 100_000.0, 100_000.0, 0.0], None));
    e.fit_weapons(UnitId(1), weapons::Arsenal { launchers: vec![launcher(arm, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    let r = e.add_sensor_model(super::tests::test_sensor(sense::SensorKind::Radar, sense::AIR, 100_000.0, 10.0));
    for id in [10, 11] {
        e.spawn(UnitSpec { id: UnitId(id), side: 1, platform: 3, lat: 55.4 * DEG, lon: (18.0 + 0.01 * f64::from(id - 10)) * DEG, alt: 0.0, hdg: 0.0,
            max_speed: 0.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    }
    e.fit_sensors(UnitId(11), vec![sense::Fit { model: r, on: true }]).unwrap();
    // The truck is contact 1, the radar contact 2.
    let truck = e.add_planned_target(0, UnitId(10)).unwrap();
    let radar = e.add_planned_target(0, UnitId(11)).unwrap();
    assert!(truck < radar);
    let z = missions::Zone { lat: 55.4 * DEG, lon: 18.0 * DEG, radius: 10_000.0 };
    e.define_mission(1, 0, "SEAD-1", missions::MissionKind::Sead { zone: z, alt: 6_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.run_until(Tick(100 * 600));
    let first = e.engagements().iter().find_map(|x| match x { weapons::Event::Launch { shooter: UnitId(1), aim, .. } => Some(*aim), _ => None });
    assert_eq!(first, Some(weapons::Aim::Contact(radar)), "{:?}", e.engagements());
}


/// Two aircraft, one guided round each. Contacts are planned in the order supplied.
fn ta05_flight(kind: missions::MissionKind, seeker: weapons::SeekerKind, land: bool, sites: &[(u32, f64, f64)]) -> Engine {
    let mut e = Engine::new(2755);
    let mut w = super::tests::amraam_with(Some(weapons::Seeker { kind: seeker, range: 60_000.0, half_fov: 45.0 * DEG }));
    w.range_max = [0.0, 100_000.0, 100_000.0, 0.0];
    let weapon = e.add_weapon_model(w);
    e.define_mission(1, 0, "TA-05", kind).unwrap();
    for id in 1..=2 {
        airborne(&mut e, id, 55.0, 18.0);
        e.fit_weapons(UnitId(id), weapons::Arsenal { launchers: vec![launcher(weapon, 1, 1)], stores: vec![], channels: 0 }).unwrap();
        e.submit(Command::AssignMission { unit: UnitId(id), mission: 1 });
    }
    let motion = if land { Motion::Ground(e.add_ground_model(crate::ground::test_tank())) } else { Motion::Kinematic };
    for &(id, lat, range) in sites {
        e.spawn(UnitSpec { id: UnitId(id), side: 1, platform: 3, lat: lat * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0,
            max_speed: 0.0, motion, spd: 0.0, fuel: 0.0, home: None }).unwrap();
        let r = e.add_sensor_model(super::tests::test_sensor(sense::SensorKind::Radar, sense::AIR, range, 10.0));
        e.fit_sensors(UnitId(id), vec![sense::Fit { model: r, on: true }]).unwrap();
        e.add_planned_target(0, UnitId(id)).unwrap();
    }
    e
}

#[test]
fn ta05_arms_share_area_radars_in_zone_and_ignore_emitters_on_the_way() {
    let zone = missions::Zone { lat: 55.115 * DEG, lon: 18.0 * DEG, radius: 3_500.0 };
    // Outside, point defence, then three area radars in reverse range order.
    let mut e = ta05_flight(missions::MissionKind::Sead { zone, alt: 6_000.0 }, weapons::SeekerKind::AntiRadiation, false,
        &[(10, 55.06, 150_000.0), (11, 55.09, 30_000.0), (12, 55.14, 120_000.0), (13, 55.13, 120_000.0), (14, 55.12, 120_000.0)]);
    e.run_until(Tick(100 * 100));
    let mut locks: Vec<_> = e.engagements().iter().filter_map(|ev| match ev {
        weapons::Event::Lock { munition, target, .. } => Some((*munition, target.0)), _ => None,
    }).collect();
    locks.sort_unstable();
    assert_eq!(locks, [(0, 14), (1, 13)], "{:?}", e.engagements());
}

#[test]
fn ta05_arm_disables_a_radiating_radar_inside_its_effect_radius() {
    let zone = missions::Zone { lat: 55.12 * DEG, lon: 18.0 * DEG, radius: 5_000.0 };
    let mut e = ta05_flight(missions::MissionKind::Sead { zone, alt: 6_000.0 }, weapons::SeekerKind::AntiRadiation, false,
        &[(11, 55.10, 120_000.0), (10, 55.12, 120_000.0)]);
    // The second round bursts outside the generic surface hit radius.
    e.world.resource_mut::<weapons::WeaponModels>().0[0].lethal_radius = 20.0;
    e.run_until(Tick(100 * 60));
    assert!(e.engagements().iter().any(|ev| matches!(ev, weapons::Event::Effect { target: UnitId(10), miss, .. }
        if *miss > weapons::HIT_RADIUS_SURFACE && *miss <= 20.0)), "{:?}", e.engagements());
    assert_eq!(e.hull(UnitId(10)).and_then(|h| h.state_of(damage::SysKind::Sensor(0))), Some(damage::SysState::Destroyed));
    assert!(!e.fits(UnitId(10))[0].on);
}

#[test]
fn ta05_arm_neutralises_a_ground_radar_but_only_inside_its_effect_radius() {
    let zone = missions::Zone { lat: 55.12 * DEG, lon: 18.0 * DEG, radius: 5_000.0 };
    for (radius, alive) in [(1.0, true), (20.0, false)] {
        let mut e = ta05_flight(missions::MissionKind::Sead { zone, alt: 6_000.0 }, weapons::SeekerKind::AntiRadiation, true,
            &[(11, 55.10, 120_000.0), (10, 55.12, 120_000.0)]);
        e.world.resource_mut::<weapons::WeaponModels>().0[0].lethal_radius = radius;
        e.run_until(Tick(100 * 60));
        assert_eq!(e.unit(UnitId(10)).unwrap().alive, alive, "{:?}", e.engagements());
    }
}

#[test]
fn ta05_strike_prefers_the_plan_and_never_locks_outside_its_zone() {
    let zone = missions::Zone { lat: 55.12 * DEG, lon: 18.0 * DEG, radius: 2_000.0 };
    let mut e = ta05_flight(missions::MissionKind::Strike { zone, domains: sense::LAND, alt: 6_000.0 },
        weapons::SeekerKind::Optical, true, &[(10, 55.06, 0.0), (11, 55.11, 0.0), (12, 55.12, 0.0)]);
    for id in 1..=2 { e.submit(Command::SetRoe { unit: UnitId(id), level: weapons::RoeLevel::Free }); }
    // The first planned site is outside. The nearer site inside is a routine live contact.
    e.world.resource_mut::<sense::Pictures>().0.get_mut(&0).unwrap().tracks.get_mut(&2).unwrap().hits = 10;
    e.run_until(Tick(100 * 60));
    let mut locks: Vec<_> = e.engagements().iter().filter_map(|ev| match ev {
        weapons::Event::Lock { munition, target, .. } => Some((*munition, target.0)), _ => None,
    }).collect();
    locks.sort_unstable();
    assert_eq!(locks, [(0, 12), (1, 11)], "{:?}", e.engagements());
}

#[test]
fn standoff_holds_fire_until_the_line_then_turns_home_even_without_a_target() {
    let zone = missions::Zone { lat: 55.12 * DEG, lon: 18.0 * DEG, radius: 2_000.0 };
    for sites in [&[(10, 55.12, 0.0)][..], &[]] {
        let mut e = ta05_flight(missions::MissionKind::Strike { zone, domains: sense::LAND, alt: 6_000.0 },
            weapons::SeekerKind::Optical, true, sites);
        e.set_release_line(1, 7_000.0, Tick(0)).unwrap();
        // TA-09 (v0.0.216): at its strict line an aircraft keeps firing for RELEASE_WINDOW_S while it
        // has rounds, then turns back.
        for _ in 0..(55 + missions::RELEASE_WINDOW_S as u64) {
            e.run_until(Tick(e.tick().0 + 100));
            let u = e.unit(UnitId(1)).unwrap();
            let d = zone.dist(u.lat, u.lon);
            assert!(d >= 7_000.0, "crossed the line at {d}");
            if u.task == Task::ReturnToBase { break; }
            if d > 7_500.0 { assert!(e.munitions().is_empty(), "released early at {d}"); }
        }
        assert_eq!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
        assert_eq!(e.engagements().iter().any(|ev| matches!(ev, weapons::Event::Launch { .. })), !sites.is_empty());
    }
}

#[test]
fn p26_release_line_is_set_and_cleared_by_a_journaled_command() {
    use super::strikes::ReleaseLine;
    let zone = missions::Zone { lat: 55.12 * DEG, lon: 18.0 * DEG, radius: 2_000.0 };
    let mut e = ta05_flight(missions::MissionKind::Strike { zone, domains: sense::LAND, alt: 6_000.0 },
        weapons::SeekerKind::Optical, true, &[(10, 55.12, 0.0)]);
    let line = ReleaseLine { radius_m: 7_000.0, transit: Tick(6_000) };
    // Refused: bad distances, unknown mission.
    for r in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(!e.exec(e.tick(), Command::SetReleaseLine { id: 1, line: Some(ReleaseLine { radius_m: r, transit: Tick(0) }) }), "{r}");
    }
    assert!(!e.exec(e.tick(), Command::SetReleaseLine { id: 99, line: Some(line) }));
    assert_eq!(e.release_line(1), None);
    // Through the journal, as the player's order.
    e.submit(Command::SetReleaseLine { id: 1, line: Some(line) });
    e.run_until(Tick(e.tick().0 + 10));
    assert_eq!(e.release_line(1), Some(line));
    assert!(e.journal().iter().any(|j| matches!(j.command, Command::SetReleaseLine { id: 1, line: Some(_) })));
    e.submit(Command::SetReleaseLine { id: 1, line: None });
    e.run_until(Tick(e.tick().0 + 10));
    assert_eq!(e.release_line(1), None);
    e.submit(Command::SetReleaseLine { id: 1, line: Some(line) });
    for _ in 0..55 {
        e.run_until(Tick(e.tick().0 + 100));
        let u = e.unit(UnitId(1)).unwrap();
        assert!(zone.dist(u.lat, u.lon) >= 7_000.0);
        if u.task == Task::ReturnToBase { break; }
    }
    assert_eq!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
    // Not on another kind of mission.
    let mut s = ta05_flight(missions::MissionKind::Sead { zone, alt: 6_000.0 }, weapons::SeekerKind::AntiRadiation, true, &[(10, 55.12, 0.0)]);
    assert!(!s.exec(s.tick(), Command::SetReleaseLine { id: 1, line: Some(line) }));
    assert!(!s.exec(s.tick(), Command::SetReleaseLine { id: 1, line: None }));
}
