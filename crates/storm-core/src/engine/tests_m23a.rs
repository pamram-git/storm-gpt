//! Flight plans of the air missions (point 7.12): generated plan, edits, aircraft flying a
//! custom plan (transit, racetrack, egress), save and journal. Fixed seeds: each run is
//! deterministic.

use super::flightplan::{self as fp, WpEdit, WpKind};
use super::missions::{MissionKind, Zone};
use super::save::Snapshot;
use super::*;
use crate::math::DEG;

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

/// A fighter of the test model on the ground or airborne at its base (55° N, 18° E).
fn jet(id: u32, alt: f64) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(0), spd: if alt > 0.0 { 220.0 } else { 0.0 }, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

fn world(seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 3000.0)).unwrap();
    e
}

fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }

fn dist_km(e: &Engine, id: u32, lat: f64, lon: f64) -> f64 {
    let u = e.unit(UnitId(id)).unwrap();
    motion::distance(u.lat, u.lon, lat * DEG, lon * DEG) / 1000.0
}

#[test]
fn the_generated_plan_is_what_the_mission_flies_today() {
    let mut e = world(1);
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.0, 18.0, 10.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
    e.define_mission(2, 0, "CAP-2", MissionKind::AirPatrol { zone: zone(56.0, 19.0, 30.0), alt: 9000.0 }).unwrap();
    e.define_mission(3, 0, "ESC-3", MissionKind::Escort { lead: 1 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 1);
    let (p, custom, origin) = e.flight_plan(1).unwrap();
    assert!(!custom);
    assert_eq!(origin, Some((55.0 * DEG, 18.0 * DEG)));
    assert_eq!(p.wps.iter().map(|w| w.kind).collect::<Vec<_>>(), vec![WpKind::Initial, WpKind::Target]);
    assert_eq!((p.dep_alt, p.dep_speed), (Some(7000.0), missions::AIR_TRANSIT));
    // The initial point lies on the way in, 40 km before the edge of the zone.
    let ip = p.wps[0];
    let d = motion::distance(ip.lat, ip.lon, 57.0 * DEG, 18.0 * DEG);
    assert!((d - 50_000.0).abs() < 1.0, "{d}");
    assert!((ip.lon - 18.0 * DEG).abs() < 1e-9);
    let (c, _, _) = e.flight_plan(2).unwrap();
    let rt = fp::racetrack(&zone(56.0, 19.0, 30.0));
    assert_eq!(c.wps.iter().map(|w| (w.lat, w.lon, w.kind)).collect::<Vec<_>>(), vec![(rt[0].0, rt[0].1, WpKind::Station), (rt[1].0, rt[1].1, WpKind::Station)]);
    assert_eq!(c.wps[0].speed, missions::AIR_PATROL);
    // The escort follows its lead: shown, not edited.
    assert!(e.flight_plan(3).is_some());
    assert!(!e.exec(Tick(0), Command::EditFlightPlan { id: 3, edit: WpEdit::Leg { at: 0, alt: Some(5000.0), speed: 200.0 } }));
}

#[test]
fn edits_keep_the_shape_of_the_plan_and_reset_goes_back() {
    let mut e = world(2);
    e.define_mission(2, 0, "CAP-2", MissionKind::AirPatrol { zone: zone(56.0, 19.0, 30.0), alt: 9000.0 }).unwrap();
    let ok = |e: &mut Engine, ed| e.exec(Tick(0), Command::EditFlightPlan { id: 2, edit: ed });
    // Full list: 0 departure, 1 and 2 station, 3 return.
    assert!(ok(&mut e, WpEdit::Insert { at: 1, lat: 55.5 * DEG, lon: 18.5 * DEG }));
    assert!(ok(&mut e, WpEdit::Insert { at: 3, lat: 56.0 * DEG, lon: 19.2 * DEG }));
    assert!(ok(&mut e, WpEdit::Insert { at: 5, lat: 55.6 * DEG, lon: 19.0 * DEG }));
    let p = e.custom_flight_plan(2).unwrap().clone();
    assert_eq!(p.wps.iter().map(|w| w.kind).collect::<Vec<_>>(), vec![WpKind::Transit, WpKind::Station, WpKind::Station, WpKind::Station, WpKind::Egress]);
    assert!(ok(&mut e, WpEdit::Leg { at: 1, alt: Some(4000.0), speed: 300.0 }));
    assert_eq!((e.custom_flight_plan(2).unwrap().wps[0].alt, e.custom_flight_plan(2).unwrap().wps[0].speed), (Some(4000.0), 300.0));
    assert!(ok(&mut e, WpEdit::Leg { at: 2, alt: Some(99_000.0), speed: 5.0 }));
    assert_eq!((e.custom_flight_plan(2).unwrap().wps[1].alt, e.custom_flight_plan(2).unwrap().wps[1].speed), (Some(fp::ALT_MAX), fp::SPEED_MIN));
    assert!(ok(&mut e, WpEdit::Move { at: 1, lat: 55.4 * DEG, lon: 18.4 * DEG }));
    assert!(!ok(&mut e, WpEdit::Move { at: 0, lat: 55.4 * DEG, lon: 18.4 * DEG }), "the departure stays");
    assert!(ok(&mut e, WpEdit::Delete { at: 2 }));
    assert!(ok(&mut e, WpEdit::Delete { at: 2 }));
    assert!(!ok(&mut e, WpEdit::Delete { at: 2 }), "the last station point stays");
    assert!(ok(&mut e, WpEdit::Reset));
    assert!(e.custom_flight_plan(2).is_none());
    assert!(!ok(&mut e, WpEdit::Reset), "nothing to reset");
    // A strike keeps its one target.
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.0, 18.0, 10.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
    let mut q = e.generated_flight_plan(1).unwrap();
    assert!(!fp::apply_edit(&mut q, false, WpEdit::Delete { at: 1 }), "the target stays");
    assert!(fp::apply_edit(&mut q, false, WpEdit::Insert { at: 2, lat: 57.1 * DEG, lon: 18.5 * DEG }));
    assert_eq!(q.wps.iter().map(|w| w.kind).collect::<Vec<_>>(), vec![WpKind::Target, WpKind::Egress]);
}

#[test]
fn a_strike_flies_its_dogleg_at_the_planned_altitude_then_its_egress_point() {
    let mut e = world(3);
    let stk = MissionKind::Strike { zone: zone(56.0, 18.0, 5.0), domains: sense::LAND, alt: 7000.0 };
    e.define_mission(1, 0, "STK-1", stk).unwrap();
    // Dogleg to the east at 2 000 m, then the target; egress point to the west.
    assert!(e.exec(Tick(0), Command::EditFlightPlan { id: 1, edit: WpEdit::Insert { at: 1, lat: 55.5 * DEG, lon: 19.0 * DEG } }));
    assert!(e.exec(Tick(0), Command::EditFlightPlan { id: 1, edit: WpEdit::Leg { at: 0, alt: Some(2000.0), speed: 250.0 } }));
    assert!(e.exec(Tick(0), Command::EditFlightPlan { id: 1, edit: WpEdit::Insert { at: 3, lat: 56.0 * DEG, lon: 17.0 * DEG } }));
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    let mut closest = f64::INFINITY;
    let mut alt_on_leg = 0.0;
    for _ in 0..600 {
        run_s(&mut e, 1);
        let d = dist_km(&e, 1, 55.5, 19.0);
        if d < closest { closest = d; alt_on_leg = e.unit(UnitId(1)).unwrap().alt; }
    }
    assert!(closest < 4.0, "the aircraft went by the dogleg ({closest:.1} km)");
    assert!((alt_on_leg - 2000.0).abs() < 400.0, "at the leg's altitude ({alt_on_leg:.0} m)");
    // No target in the zone: home after 5 min over it, by the egress point.
    let mut egress = f64::INFINITY;
    for _ in 0..1500 {
        run_s(&mut e, 1);
        egress = egress.min(dist_km(&e, 1, 56.0, 17.0));
        if e.missions()[&1].state != missions::MissionState::Active { break; }
    }
    assert!(egress < 4.0, "the aircraft went by its egress point ({egress:.1} km)");
    // Registry 27.4: back without a shot, the strike has failed.
    assert_eq!(e.missions()[&1].state, missions::MissionState::Failed);
    assert_eq!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
}

#[test]
fn a_patrol_flies_its_own_racetrack() {
    let mut e = world(4);
    e.define_mission(2, 0, "CAP-2", MissionKind::AirPatrol { zone: zone(55.6, 18.0, 30.0), alt: 6000.0 }).unwrap();
    // Racetrack moved: points (55.5, 18.6) and (55.7, 18.6).
    assert!(e.exec(Tick(0), Command::EditFlightPlan { id: 2, edit: WpEdit::Move { at: 1, lat: 55.5 * DEG, lon: 18.6 * DEG } }));
    assert!(e.exec(Tick(0), Command::EditFlightPlan { id: 2, edit: WpEdit::Move { at: 2, lat: 55.7 * DEG, lon: 18.6 * DEG } }));
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 2 });
    let (mut a, mut b, mut visits) = (f64::INFINITY, f64::INFINITY, 0);
    let mut near_a = false;
    for _ in 0..1200 {
        run_s(&mut e, 1);
        let da = dist_km(&e, 1, 55.5, 18.6);
        a = a.min(da);
        b = b.min(dist_km(&e, 1, 55.7, 18.6));
        if da < 4.0 && !near_a { visits += 1; }
        near_a = da < 4.0;
    }
    assert!(a < 4.0 && b < 4.0, "{a:.1} {b:.1}");
    assert!(visits >= 2, "loops on its racetrack ({visits})");
    assert_eq!(e.missions()[&2].legs[&UnitId(1)].stage, 1);
}

#[test]
fn custom_plans_are_saved_and_replayed() {
    let mut e = world(5);
    e.define_mission(2, 0, "CAP-2", MissionKind::AirPatrol { zone: zone(55.6, 18.0, 30.0), alt: 6000.0 }).unwrap();
    let before = e.fingerprint();
    e.submit(Command::EditFlightPlan { id: 2, edit: WpEdit::Insert { at: 1, lat: 55.3 * DEG, lon: 18.3 * DEG } });
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 2 });
    run_s(&mut e, 30);
    assert!(e.custom_flight_plan(2).is_some());
    assert_ne!(e.fingerprint(), before);
    let snap = e.snapshot();
    let back = Snapshot::from_bytes(&snap.to_bytes()).unwrap();
    assert_eq!(back.flight_plans, snap.flight_plans);
    let mut r = Engine::from_snapshot(&back).unwrap();
    assert_eq!(r.fingerprint(), e.fingerprint());
    run_s(&mut r, 60);
    run_s(&mut e, 60);
    assert_eq!(r.fingerprint(), e.fingerprint());
    // A format 43 save (no flight plans) is still read.
    let plain = world(6).snapshot();
    let bytes = plain.to_bytes();
    let mut raw = lz4_flex::decompress_size_prepended(&bytes[20..]).unwrap();
    // Registry 26.73: the whole end of the image from the flight plans on (format 44 and later).
    raw.truncate(raw.len() - super::save::tail_len(&plain, "flight_plans"));
    let mut old = b"STORMSAV".to_vec();
    old.extend_from_slice(&43u32.to_le_bytes());
    old.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    assert_eq!(Snapshot::from_bytes(&old).unwrap(), plain);
}

#[test]
fn a_mission_without_a_custom_plan_flies_as_before() {
    // Same run with and without a reset that leaves no custom plan: same fingerprint.
    let run = |reset: bool| {
        let mut e = world(7);
        e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(56.0, 18.0, 5.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
        if reset { assert!(!e.exec(Tick(0), Command::EditFlightPlan { id: 1, edit: WpEdit::Reset })); }
        e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
        run_s(&mut e, 400);
        e.fingerprint()
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn the_timeline_reads_the_tankers_racetrack_time() {
    let mut e = world(8);
    e.set_tanker(UnitId(1), 1000.0 / 60.0);
    e.define_mission(5, 0, "AAR-5", MissionKind::Tanker { zone: zone(55.3, 18.0, 20.0), alt: 7000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 5 });
    run_s(&mut e, 2);
    let s = e.tanker_schedule(5).unwrap();
    assert_eq!(s.tankers.len(), 1);
    let k = s.tankers[0];
    assert!(!k.on_station && k.from.is_some_and(|f| f > e.tick()), "{k:?}");
    run_s(&mut e, 600);
    let k = e.tanker_schedule(5).unwrap().tankers[0];
    assert!(k.on_station, "{k:?}");
    assert!(k.until.is_some_and(|u| u > e.tick()) && k.from.is_some_and(|f| f <= e.tick()), "{k:?}");
    assert!(e.tanker_schedule(1).is_none());
}

/// P, 21/12/2026 (TA-04): the 5 min without a shot of a strike count from the edge of its zone, not
/// from its departure; after a transit of more than 5 min, the aircraft went home in the second it
/// entered the zone, without reaching its targets.
#[test]
fn a_strike_after_a_long_transit_stays_5_min_in_its_zone() {
    let mut e = world(5);
    // Two land-attack rounds (a strike without rounds goes home at once), as in `tests_m31h`.
    let w = e.add_weapon_model(weapons::WeaponModel { name: "test bomb".into(), kind: weapons::WeaponKind::Missile, range_min: [0.0; 4],
        range_max: [0.0, 0.0, 20_000.0, 0.0], speed: 300.0, explosive: 100.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: 10.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 100.0, rcs: 0.1 });
    e.fit_weapons(UnitId(1), weapons::Arsenal { launchers: vec![super::tests::launcher(w, 2, 0, 2, 2)], stores: vec![], channels: 0 }).unwrap();
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.0, 18.0, 10.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    let mut entered = None;
    for s in 0..2000u64 {
        run_s(&mut e, 1);
        if dist_km(&e, 1, 57.0, 18.0) <= 10.0 { entered = Some(s); break; }
    }
    let entered = entered.unwrap_or_else(|| panic!("the aircraft reached its zone ({:.0} km, {:?})", dist_km(&e, 1, 57.0, 18.0), e.unit(UnitId(1)).unwrap().task));
    assert!(entered > 300, "a transit of more than 5 min ({entered} s)");
    run_s(&mut e, 60);
    assert_eq!(e.missions()[&1].state, missions::MissionState::Active, "still over its zone a minute after entering it");
    assert_ne!(e.unit(UnitId(1)).unwrap().task, Task::ReturnToBase);
    // No target: home about 5 min after entering the zone, the strike failed.
    for _ in 0..400 {
        run_s(&mut e, 1);
        if e.missions()[&1].state != missions::MissionState::Active { break; }
    }
    assert_eq!(e.missions()[&1].state, missions::MissionState::Failed);
}
