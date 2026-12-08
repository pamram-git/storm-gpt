//! Lot V0d: electronic support missions (`MissionKind::EwSupport`): creation, racetrack over a
//! zone or along an axis, jammers on at a set time or with a linked mission, return at bingo
//! fuel, end at the stop time or with the linked missions. Fixed seeds.

use super::flightplan::{self as fp, WpKind};
use super::missions::{MissionKind, MissionLinks, MissionState, Zone};
use super::*;
use crate::math::DEG;

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }
fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }
fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }
fn min(m: f64) -> Tick { Tick((m * 6000.0) as u64) }

fn jet(id: u32, lat: f64, lon: f64, fuel: f64) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: lon * DEG, alt: 3000.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(0), spd: 220.0, fuel, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

/// A jamming aircraft (unit 1, radar jammer off) near its base, 55° N 18° E.
fn world(seed: u64, fuel: f64) -> Engine {
    let mut e = Engine::new(seed);
    e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 55.0, 18.0, fuel)).unwrap();
    e.fit_jammers(UnitId(1), vec![sense::Jammer { power: 100.0, gain_db: 10.0, bandwidth: 1e8, on: false }]).unwrap();
    e
}

fn jamming(e: &Engine, id: u32) -> bool { e.jammers(UnitId(id)).is_some_and(|v| v.iter().any(|j| j.on)) }

fn ews(zone: Zone, axis: Option<[(f64, f64); 2]>, start: Option<Tick>, stop: Option<Tick>) -> MissionKind {
    MissionKind::EwSupport { zone, alt: 8000.0, speed: 200.0, axis, start, stop }
}

#[test]
fn an_electronic_support_is_created_with_its_racetrack_and_flight_plan() {
    let mut e = world(1, 3_200.0);
    let (a, b) = ((55.5 * DEG, 17.8 * DEG), (55.5 * DEG, 18.4 * DEG));
    let z = missions::axis_zone(a, b);
    assert!(e.exec(Tick(0), Command::DefineMission { id: 7, side: 0, kind: ews(z, Some([a, b]), None, None) }));
    let m = &e.missions()[&7];
    assert_eq!((m.kind.label(), m.kind.code(), m.state), ("mk.ew_support", "EWS", MissionState::Active));
    // The zone of the axis holds it, with its margin beyond the ends.
    let half = motion::distance(a.0, a.1, b.0, b.1) / 2.0;
    assert!((z.radius - half - missions::EW_AXIS_MARGIN).abs() < 1.0 && z.dist(a.0, a.1) <= z.radius && z.dist(b.0, b.1) <= z.radius);
    // Its generated flight plan: the two ends of the axis as station points, at its altitude and speed.
    assert!(fp::standing(&m.kind) && fp::has_plan(&m.kind) && fp::editable(&m.kind));
    let p = fp::generate(&m.kind, None, None).unwrap();
    assert_eq!(p.wps.len(), 2);
    assert!(p.wps.iter().all(|w| w.kind == WpKind::Station && w.alt == Some(8000.0) && w.speed == 200.0));
    assert_eq!(((p.wps[0].lat, p.wps[0].lon), (p.wps[1].lat, p.wps[1].lon)), (a, b));
    // Over a zone, the racetrack of the standing missions.
    let k = ews(zone(56.0, 18.0, 20.0), None, None, None);
    let (c, d) = missions::ew_track(&k.zone().unwrap(), &None);
    assert_eq!((c, d), missions::racetrack(&k.zone().unwrap()));
}

#[test]
fn an_electronic_support_flies_its_axis_and_jams_on_station() {
    let mut e = world(2, 3_200.0);
    let (a, b) = ((55.4 * DEG, 17.7 * DEG), (55.4 * DEG, 18.3 * DEG));
    e.define_mission(7, 0, "EWS-7", ews(missions::axis_zone(a, b), Some([a, b]), None, None)).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 7 });
    run_s(&mut e, 60);
    assert!(!jamming(&e, 1), "in transit, the jammers stay off");
    assert!(e.ew_support_unit(UnitId(1)));
    // On station within the zone, then along the axis: both ends reached, the jammers on.
    let mut ends = [false, false];
    let mut on = false;
    for _ in 0..2400 {
        run_s(&mut e, 1);
        let u = e.unit(UnitId(1)).unwrap();
        if motion::distance(u.lat, u.lon, a.0, a.1) < 4000.0 { ends[0] = true; }
        if motion::distance(u.lat, u.lon, b.0, b.1) < 4000.0 { ends[1] = true; }
        on |= jamming(&e, 1);
        if ends[0] && ends[1] && on { break; }
    }
    assert!(ends[0] && ends[1] && on, "racetrack flown along the axis, jammers on: {ends:?} {on}");
    let u = e.unit(UnitId(1)).unwrap();
    assert!((u.alt - 8000.0).abs() < 300.0, "at the mission's altitude: {}", u.alt);
    assert!(e.missions()[&7].kind.zone().unwrap().dist(u.lat, u.lon) < e.missions()[&7].kind.zone().unwrap().radius + 10_000.0);
    assert!(said(&e, "@air.ews_jam_on|1|EWS-7"));
    // Cancelled: jammers off, home.
    assert!(e.cancel_mission(7));
    assert!(!jamming(&e, 1) && said(&e, "@air.ews_jam_off|1|EWS-7"));
    assert_eq!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
}

#[test]
fn the_jammers_go_on_when_a_linked_mission_is_under_way_and_the_mission_ends_with_it() {
    let mut e = world(3, 3_200.0);
    e.spawn(jet(2, 55.0, 18.1, 3_200.0)).unwrap();
    e.define_mission(7, 0, "EWS-7", ews(zone(55.4, 18.0, 15.0), None, None, None)).unwrap();
    e.define_mission(8, 0, "CAP-8", MissionKind::AirPatrol { zone: zone(55.8, 18.0, 15.0), alt: 6000.0 }).unwrap();
    let g = e.coord_group(0, "Raid");
    for id in [7, 8] { e.set_mission_links(id, MissionLinks { coord: Some(g), ..Default::default() }).unwrap(); }
    assert_eq!(e.ew_linked(7), vec![8]);
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 7 });
    // On station, but the linked mission has no aircraft under way: off.
    for _ in 0..900 {
        run_s(&mut e, 1);
        if e.missions()[&7].legs[&UnitId(1)].stage == 1 { break; }
    }
    assert_eq!(e.missions()[&7].legs[&UnitId(1)].stage, 1);
    run_s(&mut e, 30);
    assert!(!jamming(&e, 1), "no linked mission under way yet");
    // The patrol's aircraft reaches its station: the jammers go on.
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 8 });
    let mut at = None;
    for s in 0..1800u64 {
        run_s(&mut e, 1);
        if jamming(&e, 1) { at = Some(s); break; }
    }
    assert!(at.is_some(), "switched on with the linked mission");
    assert_eq!(e.missions()[&8].legs[&UnitId(2)].stage, 1);
    assert!(said(&e, "@air.ews_jam_on_link|1|EWS-7|CAP-8"));
    // The linked mission cancelled: the electronic support is done, jammers off, home.
    assert!(e.cancel_mission(8));
    run_s(&mut e, 2);
    assert_eq!(e.missions()[&7].state, MissionState::Done);
    assert!(!jamming(&e, 1) && said(&e, "@air.ews_done_links|EWS-7") && said(&e, "@air.ews_jam_off|1|EWS-7"));
    assert_eq!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
    assert!(!e.ew_support_unit(UnitId(1)));
}

#[test]
fn the_jammers_go_on_at_the_set_time_and_the_mission_ends_at_its_stop() {
    let mut e = world(4, 3_200.0);
    e.define_mission(7, 0, "EWS-7", ews(zone(55.3, 18.0, 15.0), None, Some(min(20.0)), Some(min(30.0)))).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 7 });
    e.run_until(min(19.5));
    assert_eq!(e.missions()[&7].legs[&UnitId(1)].stage, 1, "on station before the set time");
    assert!(!jamming(&e, 1));
    e.run_until(Tick(min(20.0).0 + 200));
    assert!(jamming(&e, 1) && said(&e, "@air.ews_jam_on_time|1|EWS-7"));
    e.run_until(Tick(min(30.0).0 + 200));
    assert_eq!(e.missions()[&7].state, MissionState::Done);
    assert!(!jamming(&e, 1) && said(&e, "@air.ews_done_time|EWS-7"));
    assert_eq!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
}

#[test]
fn an_electronic_support_aircraft_goes_home_at_bingo_fuel_and_stops_jamming() {
    // Little fuel: it reaches its station, jams, then turns home at its bingo fuel.
    let mut e = world(5, 900.0);
    e.define_mission(7, 0, "EWS-7", ews(zone(55.25, 18.0, 10.0), None, None, None)).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 7 });
    let (mut on, mut home) = (false, false);
    for _ in 0..7200 {
        run_s(&mut e, 1);
        on |= jamming(&e, 1);
        let u = e.unit(UnitId(1)).unwrap();
        if on && u.task == Task::ReturnToBase { home = true; break; }
    }
    assert!(on && home, "jammed on station, then home: {on} {home}");
    run_s(&mut e, 2);
    assert!(!jamming(&e, 1), "off on the way home");
    assert!(said(&e, "@air.ews_jam_off|1|EWS-7"));
    assert_eq!(e.missions()[&7].legs[&UnitId(1)].stage, 2);
    assert_eq!(e.missions()[&7].state, MissionState::Active, "a standing mission: it waits for its relief");
}

#[test]
fn a_save_keeps_an_electronic_support() {
    let mut e = world(6, 3_200.0);
    e.define_mission(7, 0, "EWS-7", ews(zone(55.3, 18.0, 15.0), None, Some(min(5.0)), None)).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 7 });
    run_s(&mut e, 30);
    let snap = e.snapshot();
    let bytes = snap.to_bytes();
    assert_eq!(u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]), save::SAVE_FORMAT);
    let back = save::Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(back, snap);
    assert!(matches!(back.plans.missions[&7].kind, MissionKind::EwSupport { start: Some(_), .. }));
}
