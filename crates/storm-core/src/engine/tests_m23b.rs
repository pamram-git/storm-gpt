//! Lot M23 (part b): join-up with the tanker (point 26.20 a), depth of the submarines of a strike
//! (26.20 b), replenishment at sea from a stopped ship (26.18). Fixed seeds.

use super::missions::{MissionKind, Zone};
use super::*;
use crate::math::DEG;

fn jet(id: u32, lat: f64, lon: f64, alt: f64, fuel: f64, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: lon * DEG, alt, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(model), spd: if alt > 0.0 { 220.0 } else { 0.0 }, fuel, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }
fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }
fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }

/// A fighter on patrol 280 km from its base, short of fuel, and a tanker on its racetrack
/// 167 km away (as `tests_air_logistics::refuel`), the tanker settled on its racetrack first.
fn join_world_at(seed: u64, lat: f64, lon: f64) -> Engine {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, lat, lon, 9_000.0, 3_200.0, f)).unwrap();
    e.spawn(jet(2, 56.0, 18.0, 8_000.0, 3_200.0, f)).unwrap();
    e.set_tanker(UnitId(2), 0.0);
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(lat, lon, 30.0), alt: 9_000.0 }).unwrap();
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: zone(56.0, 18.0, 20.0), alt: 8_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e
}

/// Seconds from the decision to refuel to the contact with the tanker.
fn join_time(seed: u64) -> f64 { join_time_at(seed, 57.5, 18.0) }

fn join_time_at(seed: u64, lat: f64, lon: f64) -> f64 {
    let mut e = join_world_at(seed, lat, lon);
    run_s(&mut e, 120);
    // Down to its refuelling threshold.
    let ent = e.index[&UnitId(1)];
    e.world.get_mut::<Unit>(ent).unwrap().fuel = 1_300.0;
    let mut go = None;
    for s in 0..3_600u64 {
        run_s(&mut e, 1);
        if go.is_none() && said(&e, "@air.aar_go|1|2") { go = Some(s); }
        if let Some(g) = go && e.air_logistics().refuel.get(&UnitId(1)).is_some_and(|r| r.contact) { return (s - g) as f64; }
    }
    panic!("no contact: {:?}", e.decisions());
}

#[test]
fn a_receiver_joins_its_tanker_on_an_intercept_course() {
    let mut worst = 0.0f64;
    for seed in [83, 84, 85] {
        let t = join_time(seed);
        eprintln!("seed {seed}: join-up {:.1} min", t / 60.0);
        worst = worst.max(t);
    }
    // 167 km at transit speed (250 m/s) is 11 min (12.3 min before point 26.20, 11.6 now).
    assert!(worst < 15.0 * 60.0, "join-up {:.1} min", worst / 60.0);
}

/// A fighter going home 280 km out with 85 % of its bingo fuel, no mission, and a tanker on its
/// racetrack half-way (as `tests_m22a::going_home`): seconds to the end of the refuelling.
fn home_refuel_time() -> u64 {
    let mut e = Engine::new(92);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 57.5, 18.0, 9_000.0, 3_000.0, f)).unwrap();
    e.spawn(jet(2, 56.0, 18.0, 8_000.0, 3_200.0, f)).unwrap();
    let u = e.unit(UnitId(1)).unwrap();
    let bingo = motion::bingo_fuel(&crate::flight::test_fighter(), &u);
    let ent = e.index[&UnitId(1)];
    e.world.get_mut::<Unit>(ent).unwrap().fuel = 0.85 * bingo;
    e.set_tanker(UnitId(2), 0.0);
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: zone(56.0, 18.0, 20.0), alt: 8_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    e.submit(Command::ReturnToBase { unit: UnitId(1) });
    for s in 0..3_600u64 {
        run_s(&mut e, 1);
        if said(&e, "@air.aar_done_home|1|2") { return s; }
    }
    panic!("not refuelled: {:?}", e.decisions());
}

/// Point 26.20 (a): the receiver flies an intercept course on the tanker's racetrack and keeps
/// its place once in contact. The aircraft going home took about 40 min (2 389 s) to refuel
/// before; 167 km at transit speed and the refuelling take some 13 min.
#[test]
fn a_receiver_going_home_refuels_quickly_from_a_tanker_on_a_short_racetrack() {
    let s = home_refuel_time();
    eprintln!("refuelled after {:.1} min", s as f64 / 60.0);
    assert!(s < 15 * 60, "refuelled after {:.1} min (40 min before point 26.20)", s as f64 / 60.0);
}

/// Point 26.20 (b): a strike gives its submarine the launch depth and its ship no altitude, not
/// the aircraft altitude of the mission (the reflex switched off here, to see the mission's order).
#[test]
fn a_strike_gives_its_submarine_a_depth_and_not_the_aircraft_altitude() {
    let mut e = Engine::new(21);
    let k = e.add_sea_model(crate::naval::test_kilo());
    let fr = e.add_sea_model(super::tests::test_frigate());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: -100.0, hdg: 0.0, max_speed: 8.0,
                       motion: Motion::Sea(k), spd: 3.0, fuel: 100_000.0, home: None }).unwrap();
    e.spawn(super::tests::ship(2, 0, 55.0, 18.1, fr, 400_000.0)).unwrap();
    e.submit(Command::SetSubReflex { side: 0, unit: None, on: Some(false) });
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(56.0, 18.0, 10.0), domains: sense::SURFACE, alt: 6_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 1 });
    run_s(&mut e, 5);
    let (s, f) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(2)).unwrap());
    assert_eq!(s.cmd_alt, subreflex::LAUNCH_DEPTH, "submarine at its launch depth");
    assert_eq!(f.cmd_alt, 0.0, "ship left at the surface");
    run_s(&mut e, 120);
    assert!(e.unit(UnitId(1)).unwrap().alt < -20.0, "still under water: {}", e.unit(UnitId(1)).unwrap().alt);
}

/// Point 26.18: a ship ahead of a stopped tanker (or abeam, on the wrong side) joins it and
/// replenishes (it used to stop short and wait for ever).
#[test]
fn a_ship_ahead_of_a_stopped_tanker_joins_it_and_replenishes() {
    for (lat, lon) in [(55.02, 18.0), (55.0, 17.98), (54.98, 18.0)] {
        let mut e = Engine::new(6);
        let fr = e.add_sea_model(super::tests::test_frigate());
        e.spawn(super::tests::ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
        e.spawn(super::tests::ship(2, 0, lat, lon, fr, 100_000.0)).unwrap();
        e.set_cargo(UnitId(1), 1_000_000.0).unwrap();
        e.submit(Command::Replenish { unit: UnitId(2), tanker: UnitId(1) });
        e.run_until(Tick(100 * 3 * 3600));
        let kg = e.engagements().iter().find_map(|ev| if let weapons::Event::Replenished { unit, kg, .. } = ev { (*unit == UnitId(2)).then_some(*kg) } else { None });
        let (a, b) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(2)).unwrap());
        assert!(kg.is_some_and(|k| k > 390_000.0), "from {lat} {lon}: {kg:?}, {:.0} m apart, {:?}", motion::distance(a.lat, a.lon, b.lat, b.lon), e.naval_ops().ras);
    }
}

