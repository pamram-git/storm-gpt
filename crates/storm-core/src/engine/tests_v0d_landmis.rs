//! Requirement F-31 (lot V0d): screen and fire-support missions (`landmis`). Fixed seeds, flat land.

use super::landmis::{self, LandEventKind, LandMissions};
use super::missions::{MissionKind, MissionState, Zone};
use super::save::Snapshot;
use super::sense::{Fit, SensorKind, Signature, AIR, LAND, SURFACE};
use super::weapons::{Arsenal, Launcher, RoeLevel, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;

struct Flat;
impl crate::ground::Land for Flat {
    fn elevation(&self, _lat: f64, _lon: f64) -> f64 { 0.0 }
    fn cover(&self, _lat: f64, _lon: f64) -> crate::ground::Cover { crate::ground::Cover::Grass }
}

fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }
/// Point `km_n` north and `km_e` east of (55°N, 20°E), radians.
fn at(km_n: f64, km_e: f64) -> (f64, f64) { ((55.0 + km_n / 111.2) * DEG, (20.0 + km_e / (111.2 * crate::math::cos(55.0 * DEG))) * DEG) }

/// Flat land in summer daylight; ground units spawned with `units` (id, side, km north, km east),
/// each with a visual sensor (land vehicles seen at about 2 km here).
fn world(seed: u64, units: &[(u32, u8, f64, f64)]) -> Engine {
    use crate::weather::{Conditions, Timeline, Weather};
    let mut e = Engine::new(seed);
    e.set_land(std::sync::Arc::new(Flat));
    e.set_start(crate::astro::unix_time(2027, 6, 21, 11, 0, 0.0));
    e.set_weather(Weather { default: Timeline(vec![(Tick(0), Conditions { wind_speed: 0.0, visibility: 20_000.0, ..Conditions::default() })]), zones: vec![] });
    let tank = e.add_ground_model(crate::ground::test_tank());
    let eye = e.add_sensor_model(super::tests::test_sensor(SensorKind::Visual, AIR | SURFACE | LAND, 8_000.0, 1.0));
    let sig = e.add_signature(Signature { visual: [2400.0; 4], visual_class: [720.0; 4], ..Default::default() });
    for &(id, side, n, k) in units {
        let (lat, lon) = at(n, k);
        e.spawn(UnitSpec { id: UnitId(id), side, platform: 0, lat, lon, alt: 0.0, hdg: 0.0, max_speed: 15.0, motion: Motion::Ground(tank), spd: 0.0, fuel: 1000.0, home: None }).unwrap();
        e.fit_sensors(UnitId(id), vec![Fit { model: eye, on: true }]).unwrap();
        e.set_signature(UnitId(id), sig).unwrap();
    }
    e
}

/// A 155 mm howitzer (30 km) with 30 rounds on unit `id`.
fn howitzer(e: &mut Engine, id: u32) {
    let w = e.add_weapon_model(WeaponModel { name: "test howitzer".into(), kind: WeaponKind::Indirect, range_min: [0.0; 4],
        range_max: [0.0, 0.0, 30_000.0, 0.0], speed: 900.0, explosive: 10.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: super::weapons::lethal_radius(10.0), decoy: None, cep: [0.0, 0.0064], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.02 });
    let l = Launcher { weapon: w, ready: 6, capacity: 6, reserve: 24, cycle: 600, reload: 600, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None };
    e.fit_weapons(UnitId(id), Arsenal { launchers: vec![l], stores: vec![], channels: 0 }).unwrap();
}

/// Contact number of unit `id` in side 0's picture.
fn contact_of(e: &Engine, id: u32) -> Option<u32> { e.picture(0).tracks.values().find(|t| t.src == UnitId(id) && t.hits >= 3).map(|t| t.contact) }

fn screen(a: (f64, f64), b: (f64, f64), fallback: (f64, f64), ratio: f64) -> MissionKind { MissionKind::Screen { a, b, fallback, depth: 2_000.0, ratio } }

#[test]
fn posts_are_spread_along_the_line_and_distances_measured_to_the_segment() {
    let (a, b) = (at(0.0, -3.0), at(0.0, 3.0));
    let p = landmis::screen_posts(a, b, 3);
    let d = |x: (f64, f64), y: (f64, f64)| motion::distance(x.0, x.1, y.0, y.1);
    assert!((d(a, p[0]) - 1_000.0).abs() < 5.0 && (d(a, p[1]) - 3_000.0).abs() < 5.0 && (d(a, p[2]) - 5_000.0).abs() < 5.0, "{p:?}");
    // 2 km north of the middle, 2 km beyond an end.
    assert!((landmis::segment_distance(a, b, at(2.0, 0.0)) - 2_000.0).abs() < 10.0);
    assert!((landmis::segment_distance(a, b, at(0.0, 5.0)) - 2_000.0).abs() < 10.0);
}

#[test]
fn a_screen_takes_its_posts_reports_contacts_and_holds_against_a_weak_enemy() {
    // Three blue units 1 km south of a 6 km line, one red 1 km north of it.
    let mut e = world(41, &[(1, 0, -1.0, -1.0), (2, 0, -1.0, 0.0), (3, 0, -1.0, 1.0), (10, 1, 1.0, 0.0)]);
    let (a, b) = (at(0.0, -3.0), at(0.0, 3.0));
    e.define_mission(1, 0, "SCREEN-1", screen(a, b, at(-8.0, 0.0), 3.0)).unwrap();
    for id in 1..=3 { e.submit(Command::AssignMission { unit: UnitId(id), mission: 1 }); }
    run_s(&mut e, 600);
    let posts = e.screen_posts_of(1);
    assert_eq!(posts.len(), 3);
    for (id, p) in &posts {
        let u = e.unit(*id).unwrap();
        assert!(motion::distance(u.lat, u.lon, p.0, p.1) <= landmis::POST_TOLERANCE, "unit {} on its post", id.0);
    }
    assert!(e.missions()[&1].legs.values().all(|l| l.stage == 1));
    // The red unit is reported once, and one enemy for three does not make the screen fall back.
    let c = contact_of(&e, 10).expect("the red unit is seen");
    assert_eq!(e.screen_reports(1), vec![c]);
    let n = e.land_events().iter().filter(|ev| matches!(ev.kind, LandEventKind::Contact { contact, .. } if contact == c)).count();
    assert_eq!(n, 1);
    assert!(!e.land_events().iter().any(|ev| matches!(ev.kind, LandEventKind::FellBack { .. })));
    assert_eq!(e.missions()[&1].state, MissionState::Active);
}

#[test]
fn a_screen_falls_back_when_the_local_balance_turns_bad() {
    // Two blue units on the line, three reds 1 km north: 3 for 2 is beyond a ratio of 1.
    let fb = at(-8.0, 0.0);
    let mut e = world(42, &[(1, 0, 0.0, -1.5), (2, 0, 0.0, 1.5), (10, 1, 1.0, -1.0), (11, 1, 1.0, 0.0), (12, 1, 1.0, 1.0)]);
    e.define_mission(1, 0, "SCREEN-1", screen(at(0.0, -3.0), at(0.0, 3.0), fb, 1.0)).unwrap();
    for id in 1..=2 { e.submit(Command::AssignMission { unit: UnitId(id), mission: 1 }); }
    run_s(&mut e, 30);
    assert!(e.land_events().iter().any(|ev| ev.mission == 1 && ev.kind == LandEventKind::FellBack { enemy: 3, own: 2 }), "{:?}", e.land_events());
    assert!(e.missions()[&1].legs.values().all(|l| l.stage == 3));
    run_s(&mut e, 900);
    for id in 1..=2 {
        let u = e.unit(UnitId(id)).unwrap();
        assert!(motion::distance(u.lat, u.lon, fb.0, fb.1) < 500.0, "unit {id} at the fallback point");
    }
    // The same screen with a ratio of 3 holds.
    let mut f = world(42, &[(1, 0, 0.0, -1.5), (2, 0, 0.0, 1.5), (10, 1, 1.0, -1.0), (11, 1, 1.0, 0.0), (12, 1, 1.0, 1.0)]);
    f.define_mission(1, 0, "SCREEN-1", screen(at(0.0, -3.0), at(0.0, 3.0), fb, 3.0)).unwrap();
    for id in 1..=2 { f.submit(Command::AssignMission { unit: UnitId(id), mission: 1 }); }
    run_s(&mut f, 60);
    assert!(!f.land_events().iter().any(|ev| matches!(ev.kind, LandEventKind::FellBack { .. })));
    assert_eq!(f.screen_reports(1).len(), 3);
}

/// Blue: defender 1 (mission DEF-1, the one supported), defender 2 (no mission), howitzer 5, 10 km
/// south, nearer to 2 than to 1. Red: 10 one km north of 1, 11 one km north of 2.
fn support_world(seed: u64) -> Engine {
    let mut e = world(seed, &[(1, 0, 0.0, -6.0), (2, 0, 0.0, 2.0), (5, 0, -10.0, 2.0), (10, 1, 1.0, -6.0), (11, 1, 1.0, 2.0)]);
    howitzer(&mut e, 5);
    let (la, lo) = at(0.0, -6.0);
    e.define_mission(1, 0, "DEF-1", MissionKind::GroundDefend { zone: Zone { lat: la, lon: lo, radius: 1_000.0 } }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e
}

#[test]
fn a_support_mission_serves_the_calls_of_the_mission_it_supports_first() {
    let mut e = support_world(43);
    e.define_mission(2, 0, "SUPPORT-2", MissionKind::Support { mission: 1 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(5), mission: 2 });
    e.submit(Command::SetRoe { unit: UnitId(5), level: RoeLevel::Free });
    run_s(&mut e, 20);
    let c10 = contact_of(&e, 10).expect("red 10 seen");
    assert!(contact_of(&e, 11).is_some(), "red 11 seen");
    // The howitzer takes the enemy of the supported unit, though the other one is nearer to it.
    assert_eq!(e.attack_of(UnitId(5)), Some(c10));
    let fire: Vec<_> = e.land_events().iter().filter_map(|ev| match ev.kind { LandEventKind::Fire { gun, contact, friend, priority } => Some((gun, contact, friend, priority)), _ => None }).collect();
    assert_eq!(fire.first(), Some(&(UnitId(5), c10, UnitId(1), true)), "{fire:?}");
    // The supported mission cancelled, the support ends (done) and its unit is released.
    e.cancel_mission(1);
    run_s(&mut e, 2);
    assert_eq!(e.missions()[&2].state, MissionState::Done);
    assert_eq!(e.mission_of(UnitId(5)), None);
}

#[test]
fn without_a_support_mission_nothing_is_ordered_and_weapons_held_stop_the_support() {
    // No support mission: the howitzer gets no attack order from the engine.
    let mut e = support_world(44);
    e.submit(Command::SetRoe { unit: UnitId(5), level: RoeLevel::Free });
    run_s(&mut e, 20);
    assert_eq!(e.attack_of(UnitId(5)), None);
    assert!(e.world.resource::<LandMissions>().is_empty());
    // Weapons held: the support mission gives no fire order.
    let mut f = support_world(44);
    f.define_mission(2, 0, "SUPPORT-2", MissionKind::Support { mission: 1 }).unwrap();
    f.submit(Command::AssignMission { unit: UnitId(5), mission: 2 });
    f.submit(Command::SetRoe { unit: UnitId(5), level: RoeLevel::Hold });
    run_s(&mut f, 20);
    assert_eq!(f.attack_of(UnitId(5)), None);
    assert!(!f.land_events().iter().any(|ev| matches!(ev.kind, LandEventKind::Fire { .. })));
}

#[test]
fn bad_screens_and_supports_are_refused() {
    let mut e = support_world(45);
    let err = |e: &mut Engine, id: u32, side: u8, k: MissionKind| e.define_mission(id, side, "X", k).unwrap_err();
    assert!(err(&mut e, 2, 0, MissionKind::Support { mission: 2 }).contains("itself"));
    assert!(err(&mut e, 2, 0, MissionKind::Support { mission: 99 }).contains("no mission"));
    assert!(err(&mut e, 1 << 24 | 1, 1, MissionKind::Support { mission: 1 }).contains("other side"));
    e.define_mission(3, 0, "SUPPORT-3", MissionKind::Support { mission: 1 }).unwrap();
    assert!(err(&mut e, 4, 0, MissionKind::Support { mission: 3 }).contains("support mission itself"));
    assert!(err(&mut e, 4, 0, screen(at(0.0, 0.0), at(0.0, 0.1), at(-5.0, 0.0), 3.0)).contains("line"));
    assert!(err(&mut e, 4, 0, screen(at(0.0, 0.0), at(0.0, 5.0), at(-5.0, 0.0), 0.0)).contains("ratio"));
    assert!(err(&mut e, 4, 0, MissionKind::Screen { a: at(0.0, 0.0), b: at(0.0, 5.0), fallback: at(-5.0, 0.0), depth: -1.0, ratio: 3.0 }).contains("depth"));
}

#[test]
fn the_state_survives_a_save_and_a_format_53_save_reads_without_it() {
    let mut e = world(46, &[(1, 0, 0.0, -1.5), (2, 0, 0.0, 1.5), (10, 1, 1.0, 0.0)]);
    e.define_mission(1, 0, "SCREEN-1", screen(at(0.0, -3.0), at(0.0, 3.0), at(-8.0, 0.0), 3.0)).unwrap();
    for id in 1..=2 { e.submit(Command::AssignMission { unit: UnitId(id), mission: 1 }); }
    run_s(&mut e, 30);
    assert!(!e.world.resource::<LandMissions>().is_empty());
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.world.resource::<LandMissions>(), e.world.resource::<LandMissions>());
    assert_eq!(back.fingerprint(), e.fingerprint());
    // A format 53 image: the same without the trailing field.
    let mut f = world(46, &[(1, 0, 0.0, -1.5)]);
    run_s(&mut f, 2);
    let s = f.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    raw.truncate(raw.len() - bincode::serialize(&s.roe_ext).unwrap().len() - bincode::serialize(&s.scenario_events).unwrap().len() - bincode::serialize(&s.nav_missions).unwrap().len() - bincode::serialize(&s.group_ops).unwrap().len() - bincode::serialize(&s.land_missions).unwrap().len() - bincode::serialize(&s.uuv_ops).unwrap().len() - bincode::serialize(&s.damage_control).unwrap().len());
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&53u32.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let old = Snapshot::from_bytes(&bytes).unwrap();
    assert!(old.land_missions.is_empty());
    assert_eq!(Engine::from_snapshot(&old).unwrap().fingerprint(), f.fingerprint());
}


#[test]
fn serving_another_unit_is_said_once_per_change() {
    // Decision of P (08/12/2026): no enemy near the unit supported, one near another blue unit:
    // the howitzer serves it, said once however many fire missions follow.
    let mut e = world(47, &[(1, 0, 0.0, -6.0), (2, 0, 0.0, 2.0), (5, 0, -10.0, 2.0), (11, 1, 1.0, 2.0)]);
    howitzer(&mut e, 5);
    let (la, lo) = at(0.0, -6.0);
    e.define_mission(1, 0, "DEF-1", MissionKind::GroundDefend { zone: Zone { lat: la, lon: lo, radius: 1_000.0 } }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.define_mission(2, 0, "SUPPORT-2", MissionKind::Support { mission: 1 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(5), mission: 2 });
    e.submit(Command::SetRoe { unit: UnitId(5), level: RoeLevel::Free });
    run_s(&mut e, 1200);
    let c11 = contact_of(&e, 11);
    let serves: Vec<_> = e.land_events().iter().filter_map(|ev| match ev.kind { LandEventKind::ServesOther { gun, friend, contact } => Some((gun, friend, contact)), _ => None }).collect();
    assert_eq!(serves.len(), 1, "{serves:?}");
    assert_eq!((serves[0].0, serves[0].1), (UnitId(5), UnitId(2)));
    assert!(c11.is_none_or(|c| c == serves[0].2));
    assert!(!e.land_events().iter().any(|ev| matches!(ev.kind, LandEventKind::Fire { .. } | LandEventKind::OrderReplaced { .. })));
}

#[test]
fn an_attack_order_of_the_player_replaced_by_a_priority_call_is_said() {
    // A unit joining a mission drops its attack order (`end_attacks`): the case is the player's
    // order given to a unit of the support while a call of the mission supported is waiting.
    let mut e = support_world(48);
    e.define_mission(2, 0, "SUPPORT-2", MissionKind::Support { mission: 1 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(5), mission: 2 });
    e.submit(Command::SetRoe { unit: UnitId(5), level: RoeLevel::Free });
    run_s(&mut e, 20);
    let c11 = contact_of(&e, 11).expect("red 11 seen");
    let c10 = contact_of(&e, 10).expect("red 10 seen");
    assert_eq!(e.attack_of(UnitId(5)), Some(c10));
    assert!(!e.land_events().iter().any(|ev| matches!(ev.kind, LandEventKind::OrderReplaced { .. })), "the mission's own order is not the player's");
    // The player sends it on the enemy of the other unit: the mission takes it back, and says so.
    e.submit(Command::Attack { unit: UnitId(5), contact: c11 });
    run_s(&mut e, 3);
    assert_eq!(e.attack_of(UnitId(5)), Some(c10));
    let rep: Vec<_> = e.land_events().iter().filter(|ev| matches!(ev.kind, LandEventKind::OrderReplaced { .. })).map(|ev| ev.kind).collect();
    assert_eq!(rep, vec![LandEventKind::OrderReplaced { gun: UnitId(5), old: c11, contact: c10, friend: UnitId(1) }]);
}
