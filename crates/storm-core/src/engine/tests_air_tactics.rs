//! Air tactics (point 7.2, task IA2.2 of lot P14): crank, notch, emission control by threat,
//! attack profiles, and the physics behind them (support of a missile by its shooter's radar,
//! Doppler notch of the radar seekers). Fixed seeds: each run is deterministic.

use super::airtactics::{self as at, AirTactics};
use super::missions::{MissionKind, Zone};
use super::save::Snapshot;
use super::sense::{Emitter, Fit, RadarPhys, SensorKind, SensorModel, AIR, SURFACE};
use super::weapons::{Aim, Arsenal, Event, Launcher, Munition, Seeker, SeekerKind, WeaponKind, WeaponModel};
use super::*;
use crate::math::{wrap_pi, DEG};
use crate::missile::{self as msl, Band, Motor, Reference, Spec};

const KT: f64 = 1852.0 / 3600.0;

fn radar(range: f64, doppler: bool) -> SensorModel {
    SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: AIR | SURFACE, range_max: range, scan: 1.0, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: Some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: crate::math::PI }),
        esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: Some(RadarPhys { r50_5m2: 0.8 * range, doppler, frequency: 9.5e9 }), sonar: None }
}

/// An aircraft flying the test fighter model.
fn jet(id: u32, side: u8, lat: f64, lon: f64, alt: f64, hdg_deg: f64, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 1, lat: lat * DEG, lon: lon * DEG, alt, hdg: hdg_deg * DEG, max_speed: 600.0,
        motion: Motion::Air(model), spd: 250.0, fuel: 4_500.0, home: Some((lat * DEG, lon * DEG, 0.0)) }
}

/// A unit moved by plain kinematics.
fn mover(id: u32, side: u8, lat: f64, lon: f64, alt: f64, hdg_deg: f64, spd: f64) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 2 + id, lat: lat * DEG, lon: lon * DEG, alt, hdg: hdg_deg * DEG,
        max_speed: spd.max(1.0), motion: Motion::Kinematic, spd, fuel: 0.0, home: None }
}

/// An AMRAAM-class missile (120 km head-on at 10 km) with a seeker.
fn missile(seeker: Option<Seeker>) -> WeaponModel {
    let band = |v: [f64; 4]| vec![Band { alt_min: 0.0, alt_max: 3657.6, speed: v[0] * KT }, Band { alt_min: 3657.6, alt_max: 7315.2, speed: v[1] * KT },
        Band { alt_min: 7315.2, alt_max: 10972.8, speed: v[2] * KT }, Band { alt_min: 10972.8, alt_max: 30000.0, speed: v[3] * KT }];
    let none = msl::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    let spec = Spec { mass0: 161.5, diameter: 0.178, motor: Motor::Rocket, burn: Some(7.75), table: band([1620.0, 1770.0, 2180.0, 2500.0]),
        target_range: 120_000.0, reference: Reference { h_launch: 10_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 10_000.0, v_target: 250.0 }, profile: none };
    let c = msl::calibrate(&spec);
    WeaponModel { name: "AAM".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [180_000.0, 0.0, 0.0, 0.0], speed: 0.0, explosive: 20.0,
        pok: [0.9; 4], needs_channel: false, kin: Some(c.params), profile: none, stage: None, seeker, lethal_radius: 10.0, decoy: None, cep: [0.0; 2],
        rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

const ACTIVE: Seeker = Seeker { kind: SeekerKind::ActiveRadar, range: 18_000.0, half_fov: 45.0 * DEG };
const SEMI: Seeker = Seeker { kind: SeekerKind::SemiActive, range: 30_000.0, half_fov: 45.0 * DEG };

fn launcher(weapon: u32, ready: u32) -> Launcher {
    Launcher { weapon, ready, capacity: ready, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }
}

fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }

fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }

/// Off the bearing from `a` to `b`, the heading of `a` (rad, signed).
fn off_bearing(e: &Engine, a: u32, b: u32) -> f64 {
    let (ua, ub) = (e.unit(UnitId(a)).unwrap(), e.unit(UnitId(b)).unwrap());
    let (_, brg) = motion::distance_bearing(ua.lat, ua.lon, ub.lat, ub.lon);
    wrap_pi(ua.hdg - brg)
}

/// A fighter (side 0, unit 1) 50 km south of a target flying at it (side 1, unit 2), one missile
/// fired at the target at the start.
fn duel(seed: u64, seeker: Seeker, target_air: bool, km: f64) -> Engine {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    let r = e.add_sensor_model(radar(150_000.0, true));
    let w = e.add_weapon_model(missile(Some(seeker)));
    e.spawn(jet(1, 0, 55.0, 18.0, 9_000.0, 0.0, f)).unwrap();
    let lat = 55.0 + km / 111.2;
    if target_air { e.spawn(jet(2, 1, lat, 18.0, 9_000.0, 180.0, f)).unwrap(); } else { e.spawn(mover(2, 1, lat, 18.0, 9_000.0, 180.0, 220.0)).unwrap(); }
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: 57.0 * DEG, lon: 18.0 * DEG, speed: 250.0 });
    e.submit(Command::Goto { unit: UnitId(2), lat: 53.0 * DEG, lon: 18.0 * DEG, speed: 250.0 });
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e
}

#[test]
fn a_shooter_cranks_while_its_missile_needs_it_then_takes_its_route_again() {
    let mut e = duel(71, ACTIVE, false, 50.0);
    run_s(&mut e, 12);
    let c = e.air_tactics().cranks.get(&UnitId(1)).copied().expect("cranking");
    assert_eq!(c.munition, 0);
    assert!(said(&e, "@air.crank|1|0|50"), "{:?}", e.decisions());
    let off = off_bearing(&e, 1, 2).abs();
    assert!((off - at::CRANK_ANGLE).abs() < 8.0 * DEG, "target held at the edge of the radar: {:.1}°", off / DEG);
    // Its seeker locks: the missile is autonomous, the crank ends and the route is taken up again.
    run_s(&mut e, 60);
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Lock { target: UnitId(2), .. })), "{:?}", e.engagements());
    assert!(said(&e, "@air.crank_end|1|0|~air.why.autonomous"), "{:?}", e.decisions());
    assert!(!e.air_tactics().cranks.contains_key(&UnitId(1)));
    // Without the crank (side option), the shooter flies straight at the target.
    let mut plain = duel(71, ACTIVE, false, 50.0);
    plain.submit(Command::SetAirTactic { side: 0, unit: None, tactic: at::CRANK as u8, on: Some(false) });
    run_s(&mut plain, 12);
    assert!(plain.air_tactics().cranks.is_empty());
    assert!(off_bearing(&plain, 1, 2).abs() < 5.0 * DEG);
    assert!(!said(&plain, "@air.crank"));
}

/// Registry 27.2: the side's reflexes switched off leave the air tactics as they are set.
#[test]
fn reflexes_off_do_not_switch_the_air_tactics_off() {
    let mut e = duel(71, ACTIVE, false, 50.0);
    e.set_reflexes(0, false);
    run_s(&mut e, 12);
    assert!(e.air_tactics().cranks.contains_key(&UnitId(1)), "still cranking: {:?}", e.decisions());
}

#[test]
fn a_semi_active_missile_needs_its_shooter_to_hold_the_target() {
    // The crank holds the target within the radar's limit: the seeker sees the illuminated target.
    // (The target crosses towards the east: a missile left on the old aim point misses it.)
    let cross = |e: &mut Engine| e.submit(Command::Goto { unit: UnitId(2), lat: 55.2 * DEG, lon: 20.5 * DEG, speed: 220.0 });
    let mut e = duel(72, SEMI, false, 40.0);
    cross(&mut e);
    run_s(&mut e, 90);
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Lock { target: UnitId(2), .. })), "{:?}", e.engagements());
    // A shooter that turns its back (crank off) no longer illuminates: no lock, no arrival on it.
    let mut away = duel(72, SEMI, false, 40.0);
    cross(&mut away);
    away.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: at::CRANK as u8, on: Some(false) });
    run_s(&mut away, 1);
    away.submit(Command::SetHeading { unit: UnitId(1), hdg: 180.0 * DEG });
    run_s(&mut away, 90);
    let ev = away.engagements();
    assert!(!ev.iter().any(|x| matches!(x, Event::Lock { target: UnitId(2), .. }) || matches!(x, Event::Arrival { target: UnitId(2), .. })), "{ev:?}");
}

#[test]
fn an_aircraft_beams_the_radar_guiding_a_missile_until_the_evasion_takes_over() {
    let mut e = duel(73, SEMI, true, 70.0);
    run_s(&mut e, 3);
    let n = e.air_tactics().notches.get(&UnitId(2)).copied().expect("notching");
    // The shooter is due south of the target: its beam is east or west.
    assert!((wrap_pi(n.hdg - 90.0 * DEG).abs() < 3.0 * DEG) || (wrap_pi(n.hdg - 270.0 * DEG).abs() < 3.0 * DEG), "{:.1}°", n.hdg / DEG);
    assert!(said(&e, "@air.notch|2|0|"), "{:?}", e.decisions());
    run_s(&mut e, 10);
    let u = e.unit(UnitId(2)).unwrap();
    assert!(wrap_pi(u.hdg - n.hdg).abs() < 10.0 * DEG, "on the beam: {:.1}°", u.hdg / DEG);
    // Within 25 km the last-ditch evasion of lot P8.4 takes over.
    run_s(&mut e, 60);
    assert!(said(&e, "@air.notch_end|2|0|"), "{:?}", e.decisions());
    // Notch off for the target's side: it flies on.
    let mut plain = duel(73, SEMI, true, 70.0);
    plain.submit(Command::SetAirTactic { side: 1, unit: None, tactic: at::NOTCH as u8, on: Some(false) });
    run_s(&mut plain, 13);
    assert!(plain.air_tactics().notches.is_empty());
    assert!(wrap_pi(plain.unit(UnitId(2)).unwrap().hdg - crate::math::PI).abs() < 5.0 * DEG);
}

#[test]
fn the_radar_supports_within_its_limits_and_seekers_lose_a_target_in_the_notch() {
    let mut e = Engine::new(74);
    let f = e.add_air_model(crate::flight::test_fighter());
    let r = e.add_sensor_model(radar(150_000.0, true));
    e.spawn(jet(1, 0, 55.0, 18.0, 9_000.0, 0.0, f)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    let s = e.unit(UnitId(1)).unwrap();
    let (fits, models) = (e.world.resource::<sense::Fits>().clone(), e.world.resource::<sense::SensorModels>().clone());
    let at_brg = |deg: f64| motion::destination(s.lat, s.lon, deg * DEG, 40_000.0);
    let (la, lo) = at_brg(0.0);
    assert!(at::supported_by(&s, &fits, &models, la, lo, 9_000.0, Some((250.0, crate::math::PI))));
    let (la2, lo2) = at_brg(50.0);
    assert!(at::supported_by(&s, &fits, &models, la2, lo2, 9_000.0, Some((250.0, 0.0))), "50° is within the 60° limit");
    let (la3, lo3) = at_brg(70.0);
    assert!(!at::supported_by(&s, &fits, &models, la3, lo3, 9_000.0, Some((250.0, 0.0))), "70° is outside");
    // Looking down at a target on the beam (its radial speed is nil): lost in the clutter notch.
    assert!(!at::supported_by(&s, &fits, &models, la, lo, 3_000.0, Some((250.0, 90.0 * DEG))));
    assert!(at::supported_by(&s, &fits, &models, la, lo, 3_000.0, Some((250.0, crate::math::PI))), "coming head-on it is seen");
    // Radar off: no support.
    e.submit(Command::SetEmcon { unit: UnitId(1), level: sense::Emcon::Silent });
    e.run_until(Tick(2));
    let fits_off = e.world.resource::<sense::Fits>().clone();
    assert!(!at::supported_by(&s, &fits_off, &models, la, lo, 9_000.0, Some((250.0, crate::math::PI))));
    // A seeker 5 km above a beaming target sees it in its notch; level, or head-on, it does not.
    let tg = Unit { alt: 3_000.0, hdg: 90.0 * DEG, spd: 250.0, lat: la, lon: lo, ..s };
    let m = Munition { id: 0, weapon: 0, shooter: UnitId(1), side: 0, aim: Aim::Unit(UnitId(2)), domain: 0, lat: s.lat, lon: s.lon, alt: 8_000.0, hdg: 0.0, spd: 900.0,
        launched: Tick(0), range_left: 50_000.0, channel: false, aim_point: (la, lo, 3_000.0), gamma: 0.0, t_flight: 0.0, impulse: 0.0, los: None, cruise: 0.0,
        lock: None, miss: None, decoy: None };
    assert!(at::seeker_notched(&m, &tg));
    assert!(!at::seeker_notched(&Munition { alt: 3_000.0, ..m }, &tg));
    assert!(!at::seeker_notched(&m, &Unit { hdg: crate::math::PI, ..tg }));
}

/// A fighter (unit 1, side 0) flying north past an enemy ship (unit 3) 44 km away, seen by a
/// friendly radar balloon (unit 9); an enemy fighter (unit 4) 200 km north flying at it.
fn emcon_world(seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    let r = e.add_sensor_model(radar(150_000.0, true));
    let big = e.add_sensor_model(radar(240_000.0, false));
    let mut w = missile(Some(ACTIVE));
    w.range_max = [60_000.0, 0.0, 0.0, 0.0];
    let wi = e.add_weapon_model(w);
    e.spawn(jet(1, 0, 55.0, 18.0, 6_000.0, 0.0, f)).unwrap();
    e.spawn(mover(9, 0, 55.0, 17.0, 3_000.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 1, 55.4, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(4, 1, 56.8, 18.0, 9_000.0, 180.0, 300.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    e.fit_sensors(UnitId(9), vec![Fit { model: big, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 2)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: 57.0 * DEG, lon: 18.0 * DEG, speed: 250.0 });
    e.submit(Command::SetSideRoe { side: 0, level: super::weapons::RoeLevel::Free });
    e
}

#[test]
fn radars_go_silent_in_a_known_threat_and_light_up_to_fire() {
    let mut e = emcon_world(75);
    run_s(&mut e, 30);
    assert!(said(&e, "@air.emcon_off|1|~air.why.air_defence|"), "{:?}", e.decisions());
    assert_eq!(e.emcon(UnitId(1)), sense::Emcon::Silent);
    assert_eq!(e.emcon(UnitId(9)), sense::Emcon::Radars, "the balloon is no aircraft");
    // The enemy fighter comes within reach of its missiles: the radar comes on to fire.
    let mut lit = None;
    for s in 0..400 {
        run_s(&mut e, 1);
        if said(&e, "@air.emcon_fire|1|") { lit = Some(s); break; }
    }
    assert!(lit.is_some(), "{:?}", e.decisions());
    assert_ne!(e.emcon(UnitId(1)), sense::Emcon::Silent);
    // Switched off for the unit: its posture is given back.
    let mut off = emcon_world(75);
    run_s(&mut off, 30);
    off.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: at::EMCON as u8, on: Some(false) });
    run_s(&mut off, 2);
    assert!(said(&off, "@air.emcon_restore|1|~air.why.switched_off"), "{:?}", off.decisions());
    assert_eq!(off.emcon(UnitId(1)), sense::Emcon::Radars);
    // Never silenced when switched off for the side from the start.
    let mut never = emcon_world(75);
    never.submit(Command::SetAirTactic { side: 0, unit: None, tactic: at::EMCON as u8, on: Some(false) });
    run_s(&mut never, 30);
    assert!(!said(&never, "@air.emcon"));
}

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

/// A strike aircraft (unit 1) sent at a ship 156 km north (unit 4), past an air defence ship
/// (unit 3, not identified: 40 km assumed) on the way; a friendly radar balloon sees both.
fn strike_world(seed: u64, profile: bool) -> Engine {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    let big = e.add_sensor_model(radar(250_000.0, false));
    let rocket = WeaponModel { name: "test rocket".into(), kind: WeaponKind::Rocket, range_min: [0.0; 4], range_max: [0.0, 10_000.0, 10_000.0, 0.0], speed: 250.0,
        explosive: 200.0, pok: [0.0; 4], needs_channel: false, kin: None, profile: msl::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None, seeker: None, lethal_radius: 20.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 50.0, rcs: 0.1 };
    let w = e.add_weapon_model(rocket);
    e.spawn(jet(1, 0, 55.0, 18.0, 6_000.0, 0.0, f)).unwrap();
    e.spawn(mover(9, 0, 55.0, 17.0, 3_000.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 1, 55.6, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(4, 1, 56.4, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(9), vec![Fit { model: big, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2)], stores: vec![], channels: 0 }).unwrap();
    if !profile { e.submit(Command::SetAirTactic { side: 0, unit: None, tactic: at::PROFILE as u8, on: Some(false) }); }
    e.define_mission(1, 0, "Frappe", MissionKind::Strike { zone: zone(56.4, 18.0, 10.0), domains: SURFACE, alt: 6_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e
}

/// Closest approach (m) of the strike aircraft to the air defence ship, its lowest altitude, and
/// whether it came within 15 km of its target, sampled every 5 s for `secs`.
fn fly_strike(e: &mut Engine, secs: u64) -> (f64, f64, bool) {
    let (mut closest, mut lowest, mut there) = (f64::INFINITY, f64::INFINITY, false);
    for _ in 0..secs / 5 {
        run_s(e, 5);
        let (u, sam, tg) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(3)).unwrap(), e.unit(UnitId(4)).unwrap());
        if !u.alive || u.task == Task::ReturnToBase { break; }
        closest = closest.min(motion::distance(u.lat, u.lon, sam.lat, sam.lon));
        if e.tick().0 > 100 * 60 { lowest = lowest.min(u.alt); }
        there |= motion::distance(u.lat, u.lon, tg.lat, tg.lon) < 15_000.0;
        if there { break; }
    }
    (closest, lowest, there)
}

#[test]
fn a_strike_with_non_bomb_stores_flies_low_around_a_known_air_defence() {
    let mut e = strike_world(76, true);
    let (closest, lowest, there) = fly_strike(&mut e, 1500);
    assert!(said(&e, "@air.profile_low|1|"), "{:?}", e.decisions());
    assert!(said(&e, "@air.profile_detour|1|"), "{:?}", e.decisions());
    assert!(closest > 45_000.0, "kept out of the bubble: {:.0} m", closest);
    assert!(lowest < 300.0, "terrain following at 100 m: {lowest:.0} m");
    assert!(there, "it reached its target");
    // Without the profile: straight over the air defence, at the mission altitude.
    let mut plain = strike_world(76, false);
    let (closest, lowest, _) = fly_strike(&mut plain, 1500);
    assert!(closest < 15_000.0, "{closest:.0} m");
    assert!(lowest > 5_000.0, "{lowest:.0} m");
    assert!(!said(&plain, "@air.profile"));
}

#[test]
fn air_tactics_survive_a_save_and_a_format_40_save_is_read_without_them() {
    let mut e = duel(77, ACTIVE, true, 50.0);
    e.submit(Command::SetAirTactic { side: 1, unit: Some(UnitId(2)), tactic: at::PROFILE as u8, on: Some(false) });
    run_s(&mut e, 5);
    assert!(!e.air_tactics().cranks.is_empty() && !e.air_tactics().units.is_empty());
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.air_tactics(), e.air_tactics());
    assert_eq!(back.fingerprint(), e.fingerprint());
    assert!(!back.air_tactic_on(UnitId(2), at::PROFILE) && back.air_tactic_on(UnitId(2), at::CRANK));
    let s = e.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    // Format 42 (point 7.4) appended the air logistics after the air tactics.
    raw.truncate(raw.len() - super::save::tail_len(&s, "air_tactics"));
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&40u32.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let old = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(old.air_tactics, AirTactics::default());
    assert_eq!(old.units, s.units);
    // Options: unit over side over default; back to inherited.
    let mut a = AirTactics::default();
    assert!(a.enabled(0, UnitId(1), at::NOTCH));
    a.sides.insert(0, [0, 2, 0, 0]);
    assert!(!a.enabled(0, UnitId(1), at::NOTCH));
    a.units.insert(UnitId(1), [0, 1, 0, 0]);
    assert!(a.enabled(0, UnitId(1), at::NOTCH) && !a.enabled(0, UnitId(5), at::NOTCH));
    // A replay gives the same run.
    let r1 = { let mut x = duel(78, SEMI, true, 60.0); run_s(&mut x, 40); x.fingerprint() };
    let r2 = { let mut x = duel(78, SEMI, true, 60.0); run_s(&mut x, 40); x.fingerprint() };
    assert_eq!(r1, r2);
}


/// Abstract mission and test payload, with no sensors, threats or real equipment.
fn bomb_release_world() -> (Engine, Command) {
    let mut e = Engine::new(44);
    let aircraft = e.add_air_model(crate::flight::test_fighter());
    let bomb = e.add_weapon_model(WeaponModel {
        name: "test payload".into(),
        kind: WeaponKind::Bomb,
        range_min: [0.0; 4],
        range_max: [0.0, 10_000.0, 0.0, 0.0],
        speed: 250.0,
        explosive: 0.0,
        pok: [0.0; 4],
        needs_channel: false,
        kin: None,
        profile: msl::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None,
        seeker: None,
        lethal_radius: 0.0,
        decoy: None,
        cep: [0.0; 2],
        rounds: 1,
        torpedo: None,
        wire: false,
        damage: 0.0,
        rcs: 0.0,
    });
    e.spawn(jet(1, 0, 0.0, 0.0, 500.0, 0.0, aircraft)).unwrap();
    e.spawn(mover(2, 1, 0.025, 0.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(bomb, 1)], stores: vec![], channels: 0 }).unwrap();
    e.define_mission(1, 0, "Test", MissionKind::Strike { zone: zone(0.025, 0.0, 2.0), domains: SURFACE, alt: 1_000.0 }).unwrap();
    assert!(e.assign(UnitId(1), Some(1)));
    (e, Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 })
}

#[test]
fn bomb_release_waits_for_mission_altitude_on_a_direct_order() {
    let (mut e, fire) = bomb_release_world();
    e.submit(fire);
    run_s(&mut e, 2);
    assert!(!e.engagements().iter().any(|ev| matches!(ev, Event::Launch { .. })));
    assert_eq!(e.decisions().iter().filter(|d| d.text == "@air.release_wait|1").count(), 1);
    let entity = e.index[&UnitId(1)];
    e.world.get_mut::<Unit>(entity).unwrap().alt = 950.0;
    run_s(&mut e, 1);
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::Launch { shooter: UnitId(1), .. })));
}

#[test]
fn bomb_release_checks_automatic_salvos_and_leaves_unassigned_aircraft_alone() {
    let (mut e, fire) = bomb_release_world();
    // Stage an automatic salvo without introducing a sensor or a combat scenario.
    assert!(e.exec(e.tick(), fire));
    e.world.resource_mut::<super::weapons::Arsenals>().0.get_mut(&UnitId(1)).unwrap().launchers[0].salvo.as_mut().unwrap().auto = true;
    run_s(&mut e, 2);
    assert!(!e.engagements().iter().any(|ev| matches!(ev, Event::Launch { .. })));
    assert!(!said(&e, "@air.release_wait|"));
    assert!(e.assign(UnitId(1), None));
    run_s(&mut e, 1);
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::Launch { shooter: UnitId(1), .. })));
}

#[test]
fn bomb_release_profile_holds_the_mission_altitude_from_the_start() {
    let (mut e, _) = bomb_release_world();
    e.set_mission_area(1, 0, Some((0.5 * DEG, 0.0)), None, None).unwrap();
    let entity = e.index[&UnitId(1)];
    e.world.get_mut::<Unit>(entity).unwrap().alt = 1_000.0;
    run_s(&mut e, 5);
    let aircraft = e.unit(UnitId(1)).unwrap();
    assert!(aircraft.alt >= 900.0);
    assert!(e.air_tactics().profiles[&aircraft.id].popup);
    assert_eq!(e.decisions().iter().filter(|d| d.text == "@air.profile_release|1").count(), 1);
}

#[test]
fn bomb_release_profile_resumes_the_ordered_altitude_when_the_loadout_changes() {
    let (mut e, _) = bomb_release_world();
    e.set_mission_area(1, 0, Some((0.5 * DEG, 0.0)), None, None).unwrap();
    let id = UnitId(1);
    let mut rocket = e.world.resource::<super::weapons::WeaponModels>().0[0].clone();
    rocket.kind = WeaponKind::Rocket;
    let rocket = e.add_weapon_model(rocket);
    e.world.resource_mut::<super::weapons::Arsenals>().0.get_mut(&id).unwrap().launchers.push(launcher(rocket, 1));
    run_s(&mut e, 2);
    assert!(!said(&e, "@air.profile_release|"));

    // Start from an already active low-altitude override without introducing a threat or a sensor.
    e.world.resource_mut::<AirTactics>().profiles.insert(id, at::Profile {
        low: true, popup: false, hdg: None, detour: None,
    });
    e.world.resource_mut::<super::weapons::Arsenals>().0.get_mut(&id).unwrap().launchers[1].ready = 0;
    let low = e.unit(id).unwrap().alt;
    run_s(&mut e, 5);

    assert!(e.air_tactics().profiles[&id].popup, "the release profile starts far from the zone");
    let aircraft = e.unit(id).unwrap();
    assert!(aircraft.alt > low, "the aircraft follows its ordered altitude again");
    assert_eq!(aircraft.cmd_alt, 1_000.0);
}
