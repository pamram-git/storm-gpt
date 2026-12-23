//! Lot M31d: follow-ups of the flight plans (point 26.24: time on target kept by the speeds,
//! refuelling point, escort plan, turns of the tanker in the join-up) and escort jamming (point
//! 26.10). Fixed seeds.

use super::flightplan::{self as fp, WpEdit, WpKind};
use super::missions::{MissionKind, Zone};
use super::*;
use crate::math::{self, DEG};

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }
fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }
fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }

fn jet(id: u32, lat: f64, lon: f64, alt: f64, fuel: f64) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: lon * DEG, alt, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(0), spd: if alt > 0.0 { 220.0 } else { 0.0 }, fuel, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

fn world(seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 55.0, 18.0, 3000.0, 3_200.0)).unwrap();
    e
}

fn edit(e: &mut Engine, id: u32, ed: WpEdit) -> bool { e.exec(Tick(0), Command::EditFlightPlan { id, edit: ed }) }

#[test]
fn a_moved_point_keeps_the_time_on_target_within_the_aircraft_limits() {
    let mut e = world(1);
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.0, 18.0, 10.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 1);
    let origin = Some((55.0 * DEG, 18.0 * DEG));
    let gplan = e.generated_flight_plan(1).unwrap();
    let t0 = fp::time_to(&gplan, origin, gplan.goal().unwrap());
    // The initial point 30 km to the east: a longer way, flown faster, in the same time.
    let ip = gplan.wps[0];
    assert!(edit(&mut e, 1, WpEdit::Move { at: 1, lat: ip.lat, lon: ip.lon + 30_000.0 / (6_371_000.0 * math::cos(ip.lat)) }));
    let p = e.custom_flight_plan(1).unwrap().clone();
    let tm = e.plan_timing(1).unwrap();
    assert!((tm.reference - t0).abs() < 1e-6 && (tm.planned - t0).abs() <= 1.0, "{tm:?} {t0}");
    assert!(p.dep_speed > missions::AIR_TRANSIT && p.wps[0].speed > missions::AIR_TRANSIT, "{} {}", p.dep_speed, p.wps[0].speed);
    // Far to the east: beyond the aircraft's top speed, the plan is late and says so.
    assert!(edit(&mut e, 1, WpEdit::Move { at: 1, lat: ip.lat, lon: 25.0 * DEG }));
    let p = e.custom_flight_plan(1).unwrap().clone();
    let tm = e.plan_timing(1).unwrap();
    assert!(tm.planned > tm.reference + 60.0, "{tm:?}");
    let am = e.air_model(0).unwrap();
    let top = am.v_max(7000.0).min(600.0);
    assert!((p.dep_speed - top).abs() < 1e-6 && (p.wps[0].speed - top).abs() < 1e-6, "at the top speed {top}: {} {}", p.dep_speed, p.wps[0].speed);
    // A speed typed by the player sets the new time.
    assert!(edit(&mut e, 1, WpEdit::Leg { at: 0, alt: Some(7000.0), speed: 300.0 }));
    let tm = e.plan_timing(1).unwrap();
    assert!((tm.planned - tm.reference).abs() < 1e-6, "{tm:?}");
    // Back to the generated plan: no reference any more.
    assert!(edit(&mut e, 1, WpEdit::Reset));
    assert!(e.plan_timing(1).is_none() && e.world.resource::<fp::PlanExt>().ref_s.is_empty());
}

#[test]
fn a_chosen_time_on_target_holds_with_a_dogleg() {
    // On the ground, a time on target 40 min ahead and a dogleg: the departure follows from the
    // time of the plan, and the aircraft reaches the zone on time.
    let mut e = world(2);
    arm(&mut e, 1);
    let ent = e.index[&UnitId(1)];
    { let mut u = e.world.get_mut::<Unit>(ent).unwrap(); u.alt = 0.0; u.spd = 0.0; u.task = Task::Grounded { until: Tick(0) }; }
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(56.5, 18.0, 5.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
    let tot = Tick(100 * 40 * 60);
    e.set_strike_plan(1, strikes::StrikePlanning { tot: Some(tot), ..Default::default() }).unwrap();
    assert!(edit(&mut e, 1, WpEdit::Insert { at: 1, lat: 55.8 * DEG, lon: 19.5 * DEG }));
    // With a chosen time on target the speeds stay as they are (the departure absorbs the dogleg).
    assert_eq!(e.custom_flight_plan(1).unwrap().dep_speed, missions::AIR_TRANSIT);
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    let z = zone(56.5, 18.0, 5.0);
    let mut arrive = None;
    for s in 0..3600u64 {
        run_s(&mut e, 1);
        let u = e.unit(UnitId(1)).unwrap();
        if arrive.is_none() && z.dist(u.lat, u.lon) <= z.radius { arrive = Some(s + 1); }
        if arrive.is_some() { break; }
    }
    let a = arrive.expect("it reaches the zone") as f64;
    let late = a - tot.0 as f64 / 100.0;
    assert!(late.abs() < 150.0, "{late:+.0} s from the time on target");
}

/// A fighter and a tanker on station (as `tests_m23b::join_world_at`), a strike north of both.
fn refuel_world(seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 55.0, 18.0, 6000.0, 2_200.0)).unwrap();
    e.spawn(jet(2, 56.0, 18.0, 8_000.0, 3_200.0)).unwrap();
    e.set_tanker(UnitId(2), 0.0);
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: zone(56.0, 18.0, 20.0), alt: 8_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.5, 18.0, 5.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
    // Two land-attack rounds, so that the strike goes on to its target after refuelling.
    arm(&mut e, 1);
    e
}

/// Two land-attack rounds for an aircraft (a strike without rounds goes home at once).
fn arm(e: &mut Engine, id: u32) {
    let w = e.add_weapon_model(weapons::WeaponModel { name: "test bomb".into(), kind: weapons::WeaponKind::Missile, range_min: [0.0; 4],
        range_max: [0.0, 0.0, 20_000.0, 0.0], speed: 300.0, explosive: 100.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: 10.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 100.0, rcs: 0.1 });
    e.fit_weapons(UnitId(id), weapons::Arsenal { launchers: vec![super::tests::launcher(w, 2, 0, 2, 2)], stores: vec![], channels: 0 }).unwrap();
}

#[test]
fn a_refuelling_point_sends_the_aircraft_to_its_tanker_then_on_to_the_target() {
    let mut e = refuel_world(3);
    run_s(&mut e, 120);
    // The refuelling point at the tanker's racetrack, before the initial point.
    assert!(!edit(&mut e, 1, WpEdit::InsertRefuel { at: 1, lat: 56.0 * DEG, lon: 18.0 * DEG, tanker: 1 }), "not a tanker mission");
    assert!(edit(&mut e, 1, WpEdit::InsertRefuel { at: 1, lat: 56.0 * DEG, lon: 18.0 * DEG, tanker: 2 }));
    let p = e.custom_flight_plan(1).unwrap().clone();
    assert_eq!(p.wps[0].kind, WpKind::Refuel { tanker: 2 });
    assert!(p.valid(false));
    // The plan counts the stop: the reference is kept by faster legs, or flagged late.
    assert!(e.plan_timing(1).is_some());
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 2);
    // Planned in the chronology, on both missions.
    let pr = e.planned_refuels(1);
    assert_eq!(pr.len(), 1);
    assert!(pr[0].eta.is_some_and(|x| x > e.tick()), "{pr:?}");
    assert_eq!(e.planned_receivers(2).len(), 1);
    let fuel0 = e.unit(UnitId(1)).unwrap().fuel;
    let mut refuelled = false;
    let mut on_target = false;
    for _ in 0..3600 {
        run_s(&mut e, 1);
        if e.air_logistics().refuel.contains_key(&UnitId(1)) { refuelled = true; }
        if refuelled && e.missions()[&1].legs.get(&UnitId(1)).is_some_and(|l| l.stage >= 1) && !e.air_logistics().refuel.contains_key(&UnitId(1)) {
            let u = e.unit(UnitId(1)).unwrap();
            if zone(57.5, 18.0, 5.0).dist(u.lat, u.lon) < 30_000.0 { on_target = true; break; }
        }
    }
    assert!(refuelled && said(&e, "@air.aar_planned|1|2|"), "{:?}", e.decisions());
    assert!(said(&e, "@air.aar_done|1|2|"), "refuelled to full");
    assert!(e.unit(UnitId(1)).unwrap().fuel > fuel0, "more fuel than when it left");
    assert!(on_target, "then on to the target");
    // Saved with its refuelling point (format 50): the same plan.
    let back = Engine::from_snapshot(&save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.custom_flight_plan(1), e.custom_flight_plan(1));
    assert_eq!(back.fingerprint(), e.fingerprint());
}

#[test]
fn an_escort_has_its_package_route_offset_to_the_right_and_above() {
    let mut e = world(4);
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.0, 18.0, 10.0), domains: sense::LAND, alt: 7000.0 }).unwrap();
    e.define_mission(3, 0, "ESC-3", MissionKind::Escort { lead: 1 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    run_s(&mut e, 1);
    let (lead, _, _) = e.flight_plan(1).unwrap();
    let (esc, custom, _) = e.flight_plan(3).unwrap();
    assert!(!custom);
    assert_eq!(esc.wps.len(), lead.wps.len());
    for (a, b) in lead.wps.iter().zip(&esc.wps) {
        assert_eq!(a.kind, b.kind);
        let (d, brg) = motion::distance_bearing(a.lat, a.lon, b.lat, b.lon);
        // The route goes north: the escort is 5 km east of it.
        assert!((d - fp::ESCORT_OFFSET).abs() < 1.0 && (brg - math::PI / 2.0).abs() < 0.01, "{d} {brg}");
        assert_eq!(b.alt, a.alt.map(|x| x + fp::ESCORT_ABOVE));
    }
    // A custom plan of the package moves the escort's with it.
    assert!(edit(&mut e, 1, WpEdit::Insert { at: 1, lat: 56.0 * DEG, lon: 19.0 * DEG }));
    assert_eq!(e.flight_plan(3).unwrap().0.wps.len(), lead.wps.len() + 1);
}

#[test]
fn the_tanker_prediction_counts_its_turns() {
    // A tanker 2 km short of the end of its racetrack: 200 s ahead it is on its way back, nearer
    // the turning point than a turn-free prediction says (by the half circle of the turn).
    let mut e = Engine::new(5);
    e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(2, 56.0, 18.0, 8_000.0, 3_200.0)).unwrap();
    e.set_tanker(UnitId(2), 0.0);
    let z = zone(56.0, 18.0, 20.0);
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: z, alt: 8_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    run_s(&mut e, 600);
    let k = e.unit(UnitId(2)).unwrap();
    let wp = e.missions()[&2].legs[&UnitId(2)].wp.min(1);
    let (a, b) = missions::racetrack(&z);
    let to = if wp == 0 { a } else { b };
    let (d_to, _) = motion::distance_bearing(k.lat, k.lon, to.0, to.1);
    let v = k.spd.max(1.0);
    let n = crate::flight::N_NAV;
    let turn = math::PI * v * v / (crate::flight::G * math::sqrt(n * n - 1.0));
    // Once round the end of the racetrack and 5 km back (one turn only).
    let dt = (d_to + turn + 5_000.0) / v;
    let p = e.tanker_ahead(&k, dt);
    let back = v * dt - d_to;
    if back > turn {
        // Distance from the turning point along the way back: what is left after the turn.
        let d = motion::distance(to.0, to.1, p.0, p.1);
        assert!((d - (back - turn)).abs() < 50.0 && (d - 5_000.0).abs() < 50.0, "{d} {back} {turn}");
    } else {
        assert!(motion::distance(to.0, to.1, p.0, p.1) < 50.0 || back < 0.0);
    }
    assert!(turn > 1_000.0, "a navigation turn of a jet at 200 m/s is kilometres long: {turn}");
}

/// A strike aircraft heading north, its escort carrying a radar jammer, and a red ground contact
/// in blue's picture by the target, 105 km north of them (an air defence assumed 8 km, threat 28
/// km; covering the target, it is not flown round).
fn jam_world(seed: u64, jam: bool) -> Engine {
    let mut e = world(seed);
    arm(&mut e, 1);
    e.spawn(jet(5, 55.0, 18.05, 4000.0, 3_200.0)).unwrap();
    e.fit_jammers(UnitId(5), vec![sense::Jammer { power: 100.0, gain_db: 10.0, bandwidth: 1e8, on: false }]).unwrap();
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(56.0, 18.0, 5.0), domains: sense::LAND, alt: 3000.0 }).unwrap();
    e.define_mission(3, 0, "ESC-3", MissionKind::Escort { lead: 1 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::AssignMission { unit: UnitId(5), mission: 3 });
    if jam { assert!(e.exec(Tick(0), Command::SetEscortJam { id: 3, on: true })); }
    // The red vehicle the contact stands for (the picture keeps contacts of living objects only).
    let tank = e.add_ground_model(crate::ground::test_tank());
    e.spawn(UnitSpec { id: UnitId(999), side: 1, platform: 9, lat: 55.95 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 15.0,
        motion: Motion::Ground(tank), spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    defence(&mut e);
    e
}

/// The red ground contact in blue's picture, put back each second (no sensor holds it in the test).
fn defence(e: &mut Engine) {
    let now = e.tick();
    let mut pics = e.world.resource_mut::<sense::Pictures>();
    let pic = pics.0.entry(0).or_default();
    pic.tracks.insert(9_000, sense::Track { contact: 9_000, first: now, last: now, lat: 55.95 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, spd: 0.0,
        error: 100.0, class: sense::Class::Classified, domain: sense::LAND, by: 0, hits: 9, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: now, solved: true,
        sensed: sense::LAND, bearings: Vec::new(), src: UnitId(999), covered: Default::default() });
}

/// One second, the contact put back just before the escort jamming looks at it (phase 82).
fn second(e: &mut Engine) {
    let t = e.tick().0;
    e.run_until(Tick(t - t % 100 + 81));
    defence(e);
    e.run_until(Tick(t - t % 100 + 100));
}

fn jammer_on(e: &Engine) -> bool { e.world.resource::<sense::Jammers>().0[&UnitId(5)].iter().any(|j| j.on) }

#[test]
fn an_escort_jams_while_its_package_is_inside_a_known_air_defence() {
    let mut e = jam_world(6, true);
    assert!(e.escort_jam(3));
    for _ in 0..5 { second(&mut e); }
    assert!(!jammer_on(&e), "the package is still far from the defence");
    let mut on_at = None;
    for s in 0..600u64 {
        second(&mut e);
        if jammer_on(&e) { on_at = Some(s); break; }
    }
    let s = on_at.expect("switched on");
    let lead = e.unit(UnitId(1)).unwrap();
    let d = motion::distance(lead.lat, lead.lon, 55.95 * DEG, 18.0 * DEG);
    assert!(d <= 28_000.0 + 300.0 * 2.0, "the package within the threat when it came on: {d} m at {s} s");
    assert!(said(&e, "@ai.escort_jam_on|5|ESC-3|"));
    assert!(e.escort_jamming(UnitId(5)));
    // Option off: the escort switches it off.
    e.submit(Command::SetEscortJam { id: 3, on: false });
    for _ in 0..3 { second(&mut e); }
    assert!(!jammer_on(&e) && said(&e, "@ai.escort_jam_off|5|"));
    // Without the option the jammer stays off.
    let mut f = jam_world(6, false);
    for _ in 0..300 { second(&mut f); }
    assert!(!jammer_on(&f));
}

#[test]
fn ta05_escort_jams_until_the_last_round_of_the_package_arrives() {
    let mut e = jam_world(6, true);
    for _ in 0..600 {
        second(&mut e);
        let u = e.unit(UnitId(1)).unwrap();
        if motion::distance(u.lat, u.lon, 55.95 * DEG, 18.0 * DEG) < 15_000.0 { break; }
    }
    assert!(jammer_on(&e));
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: weapons::Aim::Unit(UnitId(999)), salvo: 2 });
    for _ in 0..10 { second(&mut e); }
    assert_eq!(e.missions()[&3].state, missions::MissionState::Done);
    assert!(!e.munitions().is_empty());
    assert!(jammer_on(&e), "the escort stopped when the aircraft turned home");
    run_s(&mut e, 80);
    assert!(e.munitions().is_empty());
    assert!(!jammer_on(&e));
}

/// An identified red contact of unit `src` in blue's picture.
fn identified(e: &mut Engine, contact: u32, src: u32, lat: f64, lon: f64) {
    let now = e.tick();
    let mut pics = e.world.resource_mut::<sense::Pictures>();
    pics.0.entry(0).or_default().tracks.insert(contact, sense::Track { contact, first: now, last: now, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, spd: 0.0,
        error: 100.0, class: sense::Class::Identified, domain: sense::LAND, by: 0, hits: 9, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: now, solved: true,
        sensed: sense::LAND, bearings: Vec::new(), src: UnitId(src), covered: Default::default() });
}

#[test]
fn ta05_a_battery_known_by_its_radar_alone_is_a_known_air_defence() {
    let mut e = world(7);
    let tank = e.add_ground_model(crate::ground::test_tank());
    let ground = |id: u32, platform: u32, lat: f64| UnitSpec { id: UnitId(id), side: 1, platform, lat: lat * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: Motion::Ground(tank), spd: 0.0, fuel: 1000.0, home: None };
    // A command radar (platform 92, no weapon) and a launcher 10 km south (platform 93, 40 km).
    e.spawn(ground(900, 92, 56.0)).unwrap();
    e.spawn(ground(901, 93, 56.0 - 10_000.0 / 111_195.0)).unwrap();
    let w = e.add_weapon_model(weapons::WeaponModel { name: "test sam".into(), kind: weapons::WeaponKind::Missile, range_min: [0.0; 4],
        range_max: [40_000.0, 0.0, 0.0, 0.0], speed: 1000.0, explosive: 100.0, pok: [0.0; 4], needs_channel: true, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: 10.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 100.0, rcs: 0.1 });
    e.fit_weapons(UnitId(901), weapons::Arsenal { launchers: vec![super::tests::launcher(w, 4, 0, 2, 2)], stores: vec![], channels: 0 }).unwrap();
    e.add_battery(weapons::Battery { name: "SA".into(), cp: Some(UnitId(900)), members: vec![UnitId(900), UnitId(901)] }).unwrap();
    // Points 55 km and 65 km north of the radar (threat: 40 km reach + 20 km margin).
    let north = |km: f64| (56.0 * DEG + km * 1000.0 / 6_371_000.0, 18.0 * DEG);
    identified(&mut e, 7_000, 900, 56.0, 18.0);
    assert_eq!(e.known_air_defence(0, &[north(55.0)]), Some(7_000), "the radar stands for its battery");
    assert_eq!(e.known_air_defence(0, &[north(65.0)]), None);
    // The launcher identified too: its own bubble only (65 km from the point).
    identified(&mut e, 7_001, 901, 56.0 - 10_000.0 / 111_195.0, 18.0);
    assert_eq!(e.known_air_defence(0, &[north(55.0)]), None);
    assert_eq!(e.known_air_defence(0, &[north(45.0)]), Some(7_001));
}
