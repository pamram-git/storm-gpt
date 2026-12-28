//! Registry 48.15 and 48.17: game rules of the air tactics, off by default (`airtactics::RULES`).
//! - `RADAR_BATTERY`: a battery known by its radar alone is a known air defence for the attack
//!   profile (and the emission control) too, not only for the escort jamming.
//! - `PLAN_FIRST`: a custom flight plan is flown up to a strict release line, then the strict
//!   release applies.
//!
//! Fixed seeds.

use super::airtactics as at;
use super::flightplan::WpEdit;
use super::missions::{MissionKind, Zone};
use super::sense::{Emitter, Fit, RadarPhys, SensorKind, SensorModel, AIR, LAND, SURFACE};
use super::weapons::{Arsenal, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;
use crate::missile as msl;

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }
fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }
fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }

fn radar(range: f64) -> SensorModel {
    SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: AIR | SURFACE, range_max: range, scan: 1.0, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: Some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: crate::math::PI }),
        esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: Some(RadarPhys { r50_5m2: 0.8 * range, doppler: false, frequency: 9.5e9 }), sonar: None }
}

fn bomb() -> WeaponModel {
    WeaponModel { name: "bomb".into(), kind: WeaponKind::Bomb, range_min: [0.0; 4], range_max: [0.0, 10_000.0, 10_000.0, 0.0], speed: 250.0,
        explosive: 200.0, pok: [0.0; 4], needs_channel: false, kin: None, profile: msl::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None, seeker: None, lethal_radius: 20.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 50.0, rcs: 0.1 }
}

fn jet(id: u32, lat: f64, lon: f64, alt: f64, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: lon * DEG, alt, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(model), spd: 250.0, fuel: 4_500.0, home: Some((lat * DEG, lon * DEG, 0.0)) }
}

/// The identified radar of the battery (unit 900) in blue's picture, kept fresh.
fn radar_known(e: &mut Engine) {
    let now = e.tick();
    let mut pics = e.world.resource_mut::<sense::Pictures>();
    pics.0.entry(0).or_default().tracks.insert(7_000, sense::Track { contact: 7_000, first: now, last: now, lat: 55.6 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, spd: 0.0,
        error: 100.0, class: sense::Class::Identified, domain: sense::LAND, by: 0, hits: 9, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: now, solved: true,
        sensed: sense::LAND, bearings: Vec::new(), src: UnitId(900), covered: Default::default() });
}

/// A strike aircraft (unit 1) sent at a ship 156 km north (unit 4), past a battery (command radar
/// 900, no weapon; launcher 901 with a 40 km missile, never seen) of which blue knows the radar
/// only; a friendly radar balloon (unit 9) sees the ship.
fn battery_strike(seed: u64, rule: Option<bool>) -> Engine {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    let tank = e.add_ground_model(crate::ground::test_tank());
    let big = e.add_sensor_model(radar(250_000.0));
    let wb = e.add_weapon_model(WeaponModel { kind: WeaponKind::Rocket, ..bomb() });
    e.spawn(jet(1, 55.0, 18.0, 6_000.0, f)).unwrap();
    e.spawn(UnitSpec { id: UnitId(9), side: 0, platform: 11, lat: 55.0 * DEG, lon: 17.0 * DEG, alt: 3_000.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e.spawn(UnitSpec { id: UnitId(4), side: 1, platform: 6, lat: 56.4 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    let ground = |id: u32, platform: u32, lon: f64| UnitSpec { id: UnitId(id), side: 1, platform, lat: 55.6 * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: Motion::Ground(tank), spd: 0.0, fuel: 1000.0, home: None };
    e.spawn(ground(900, 92, 18.0)).unwrap();
    e.spawn(ground(901, 93, 18.08)).unwrap();
    let sam = e.add_weapon_model(WeaponModel { name: "test sam".into(), kind: WeaponKind::Missile, range_min: [0.0; 4],
        range_max: [40_000.0, 0.0, 0.0, 0.0], speed: 1000.0, explosive: 100.0, pok: [0.0; 4], needs_channel: true, kin: None,
        profile: msl::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: 10.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 100.0, rcs: 0.1 });
    e.fit_weapons(UnitId(901), Arsenal { launchers: vec![super::tests::launcher(sam, 4, 0, 2, 2)], stores: vec![], channels: 0 }).unwrap();
    e.add_battery(weapons::Battery { name: "SA".into(), cp: Some(UnitId(900)), members: vec![UnitId(900), UnitId(901)] }).unwrap();
    e.fit_sensors(UnitId(9), vec![Fit { model: big, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![super::tests::launcher(wb, 2, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    if let Some(on) = rule { e.submit(Command::SetAirTactic { side: 0, unit: None, tactic: at::RADAR_BATTERY as u8, on: Some(on) }); }
    e.define_mission(1, 0, "Frappe", MissionKind::Strike { zone: zone(56.4, 18.0, 10.0), domains: SURFACE, alt: 6_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e
}

/// Closest approach (m) of the strike aircraft to the battery's radar and its lowest altitude,
/// sampled every 5 s until it comes within 15 km of its target.
fn fly(e: &mut Engine, secs: u64) -> (f64, f64, bool) {
    let (mut closest, mut lowest, mut there) = (f64::INFINITY, f64::INFINITY, false);
    for _ in 0..secs / 5 {
        radar_known(e);
        run_s(e, 5);
        let (u, r, tg) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(900)).unwrap(), e.unit(UnitId(4)).unwrap());
        if !u.alive || u.task == Task::ReturnToBase { break; }
        closest = closest.min(motion::distance(u.lat, u.lon, r.lat, r.lon));
        if e.tick().0 > 100 * 60 { lowest = lowest.min(u.alt); }
        there |= motion::distance(u.lat, u.lon, tg.lat, tg.lon) < 15_000.0;
        if there { break; }
    }
    (closest, lowest, there)
}

#[test]
fn registry_48_15_a_strike_flies_low_around_a_battery_known_by_its_radar_alone_under_the_rule() {
    // Rule on: the radar stands for its battery (40 km reach): low, round it, on to the target.
    let mut e = battery_strike(91, Some(true));
    let (closest, lowest, there) = fly(&mut e, 1500);
    assert!(e.air_tactic_on(UnitId(1), at::RADAR_BATTERY));
    assert!(said(&e, "@air.profile_low|1|7000|"), "{:?}", e.decisions());
    assert!(said(&e, "@air.profile_detour|1|7000"), "{:?}", e.decisions());
    assert!(closest > 45_000.0, "kept out of the battery's reach: {closest:.0} m");
    assert!(lowest < 300.0, "terrain following at 100 m: {lowest:.0} m");
    assert!(there, "it reached its target");
    // Default (rule off) and rule set off: straight over the radar, as before (it goes low only
    // near its target, an unidentified ship with an assumed reach).
    for rule in [None, Some(false)] {
        let mut plain = battery_strike(91, rule);
        let (closest, _, _) = fly(&mut plain, 1500);
        assert!(!plain.air_tactic_on(UnitId(1), at::RADAR_BATTERY));
        assert!(closest < 15_000.0, "{rule:?}: {closest:.0} m");
        assert!(!said(&plain, "@air.profile_low|1|7000|") && !said(&plain, "@air.profile_detour"), "{rule:?}: {:?}", plain.decisions());
    }
    // The escort jamming's own use of the rule (TA-05) does not depend on it.
    let mut off = battery_strike(91, None);
    radar_known(&mut off);
    let north = (55.6 * DEG + 55_000.0 / 6_371_000.0, 18.0 * DEG);
    assert_eq!(off.known_air_defence(0, &[north]), Some(7_000));
}

/// A strike (unit 1 from 55° N 18° E) at a zone 222 km north with a strict release line at 60 km,
/// its initial point moved 100 km east by a custom plan. Rule `PLAN_FIRST` as given.
fn line_strike(seed: u64, rule: Option<bool>) -> (Engine, (f64, f64)) {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    let wb = e.add_weapon_model(bomb());
    e.spawn(UnitSpec { fuel: 3_200.0, alt: 3_000.0, spd: 220.0, ..jet(1, 55.0, 18.0, 3_000.0, f) }).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![super::tests::launcher(wb, 2, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    if let Some(on) = rule { assert!(e.exec(Tick(0), Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: at::PLAN_FIRST as u8, on: Some(on) })); }
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.0, 18.0, 10.0), domains: LAND, alt: 7000.0 }).unwrap();
    e.set_release_line(1, 60_000.0, Tick(0)).unwrap();
    assert!(e.exec(Tick(0), Command::AssignMission { unit: UnitId(1), mission: 1 }));
    let ip = e.generated_flight_plan(1).unwrap().wps[0];
    let moved = (ip.lat, ip.lon + 100_000.0 / (6_371_000.0 * crate::math::cos(ip.lat)));
    assert!(e.exec(Tick(0), Command::EditFlightPlan { id: 1, edit: WpEdit::Move { at: 1, lat: moved.0, lon: moved.1 } }));
    (e, moved)
}

/// Closest approach (m) to the moved initial point, closest approach to the zone's centre, the
/// stages the leg went through, sampled every 5 s for `secs`.
fn fly_line(e: &mut Engine, ip: (f64, f64), secs: u64) -> (f64, f64, Vec<u8>) {
    let (mut to_ip, mut to_c, mut stages) = (f64::INFINITY, f64::INFINITY, Vec::new());
    for _ in 0..secs / 5 {
        run_s(e, 5);
        let u = e.unit(UnitId(1)).unwrap();
        to_ip = to_ip.min(motion::distance(u.lat, u.lon, ip.0, ip.1));
        to_c = to_c.min(motion::distance(u.lat, u.lon, 57.0 * DEG, 18.0 * DEG));
        let s = e.missions()[&1].legs.get(&UnitId(1)).map_or(9, |l| l.stage);
        if stages.last() != Some(&s) { stages.push(s); }
        // Home: the leg ends (the mission over, its legs are gone: 9).
        if s == 2 || s == 9 { break; }
    }
    (to_ip, to_c, stages)
}

#[test]
fn registry_48_17_a_custom_plan_is_flown_up_to_a_strict_release_line_under_the_rule() {
    // Rule on: by the moved initial point, then held at the line, released, home.
    let (mut e, ip) = line_strike(92, Some(true));
    let (to_ip, to_c, stages) = fly_line(&mut e, ip, 2400);
    assert!(to_ip < 5_000.0, "flew its plan: {to_ip:.0} m from the initial point");
    assert!(to_c > 59_000.0, "held at the line: {to_c:.0} m");
    assert_eq!(stages[..3], [0, 1, strikes::RELEASING], "{:?}", e.decisions());
    assert!(said(&e, "@mis.line_ready|1|"));
    // Default (rule off) and rule set off: the strict line wins, straight at the zone, as before.
    for rule in [None, Some(false)] {
        let (mut plain, ip) = line_strike(92, rule);
        let (to_ip, to_c, stages) = fly_line(&mut plain, ip, 2400);
        assert!(to_ip > 50_000.0, "{rule:?}: straight way, {to_ip:.0} m from the initial point");
        assert!(to_c > 59_000.0, "{rule:?}: held at the line: {to_c:.0} m");
        assert_eq!(stages[..2], [1, strikes::RELEASING], "{rule:?}");
    }
    // The departure time along the plan counts the plan up to the line under the rule only.
    let (e, _) = line_strike(92, Some(true));
    let m = e.missions()[&1].clone();
    let u = e.unit(UnitId(1)).unwrap();
    assert!(e.plan_transit_s(&m, &u).is_some());
    let (plain, _) = line_strike(92, None);
    assert!(plain.plan_transit_s(&plain.missions()[&1].clone(), &plain.unit(UnitId(1)).unwrap()).is_none());
}
