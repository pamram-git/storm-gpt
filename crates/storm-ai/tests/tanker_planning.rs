//! Point 7.13: the AI plans its tankers from the fuel its patrols and strikes lack over their
//! whole mission (number, relief, place out of the air defences, protection) and logs why.

use storm_ai::doctrine::{params, DoctrineParams};
use storm_ai::{attach_with, Config, Doctrine, Intel};
use storm_core::engine::missions::{MissionKind, MissionRec, Objective, ObjectiveKind, Zone};
use storm_core::engine::sense::{AIR, LAND};
use storm_core::engine::weapons::{Arsenal, Launcher, WeaponKind, WeaponModel};
use storm_core::engine::{Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::time::Tick;

fn jet() -> storm_core::flight::AirModel {
    use storm_core::flight::{AirModel, BandInput, Wing};
    const KT: f64 = 1852.0 / 3600.0;
    let band = |lo: f64, hi: f64, s: [f64; 4], f: [f64; 4]| BandInput { lo, hi, has_flank: true, rows: (0..4).map(|i| (s[i] * KT, f[i] / 60.0)).collect() };
    AirModel::fit(Wing::Fixed, &[band(0.0, 6000.0, [340.0, 470.0, 570.0, 660.0], [33.0, 41.0, 52.0, 170.0]),
                                 band(6000.0, 14000.0, [340.0, 470.0, 540.0, 820.0], [22.0, 28.0, 35.0, 128.0])], Some(75_000.0), 9_000.0, 3_200.0, 8.0).unwrap()
}

fn weapon(range: [f64; 4]) -> WeaponModel {
    WeaponModel { name: "test weapon".into(), kind: WeaponKind::Missile, range_min: [500.0, 500.0, 500.0, 0.0], range_max: range, speed: 300.0, explosive: 50.0,
        pok: [0.7; 4], needs_channel: false, kin: None, profile: storm_core::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

/// Side 1 based at 51° N 20° E: `fighters` fighters, `strikers` strike aircraft and `tankers`
/// tankers, on the ground; an objective at `lat` (`kind` "hold" or "take").
fn world(lat: f64, take: bool, fighters: u32, strikers: u32, tankers: u32) -> Engine {
    let mut e = Engine::new(41);
    let m = e.add_air_model(jet());
    let aa = e.add_weapon_model(weapon([80_000.0, 0.0, 0.0, 0.0]));
    let ag = e.add_weapon_model(weapon([0.0, 60_000.0, 60_000.0, 0.0]));
    let home = Some((51.0 * DEG, 20.0 * DEG, 0.0));
    let mut id = 300;
    for (n, w, platform) in [(fighters, Some(aa), 71), (strikers, Some(ag), 70), (tankers, None, 72)] {
        for _ in 0..n {
            e.spawn(UnitSpec { id: UnitId(id), side: 1, platform, lat: 51.0 * DEG, lon: 20.0 * DEG, alt: 5000.0, hdg: 0.0,
                               max_speed: 300.0, motion: Motion::Air(m), spd: 200.0, fuel: 3200.0, home }).unwrap();
            match w {
                Some(w) => e.fit_weapons(UnitId(id), Arsenal { launchers: vec![Launcher { weapon: w, ready: 4, capacity: 4, reserve: 0, cycle: 200, reload: 0, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }],
                                                               stores: vec![], channels: 0 }).unwrap(),
                None => e.set_tanker(UnitId(id), 0.0),
            }
            id += 1;
        }
    }
    let zone = Zone { lat: lat * DEG, lon: 20.0 * DEG, radius: 20_000.0 };
    let kind = if take { ObjectiveKind::Take { zone } } else { ObjectiveKind::Hold { zone } };
    e.add_objective(Objective { id: 1, side: 1, name: "Nord".into(), kind, value: 10.0, phase: 1 }).unwrap();
    e
}

fn nato() -> Config { Config::parse("otan", "methodique", "expert").unwrap() }
fn log(e: &Engine) -> String { e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }
fn of_kind(e: &Engine, f: fn(&MissionKind) -> bool) -> Vec<MissionRec> { e.missions().values().filter(|m| m.side == 1 && f(&m.kind)).cloned().collect() }
fn tanker_missions(e: &Engine) -> Vec<MissionRec> { of_kind(e, |k| matches!(k, MissionKind::Tanker { .. })) }
fn line<'a>(e: &'a Engine, key: &str) -> Option<&'a str> { e.decisions().iter().map(|d| d.text.as_str()).find(|t| t.starts_with(key)) }

#[test]
fn a_far_patrol_gets_tankers_sized_by_its_need_with_their_relief() {
    // 500 km out: the patrol's fighters burn more than their tanks over two hours on station.
    let mut e = world(55.5, false, 2, 0, 3);
    attach_with(&mut e, 1, nato(), &[]);
    e.run_until(Tick(100 * 120));
    let t = tanker_missions(&e);
    assert_eq!(t.len(), 1, "{}", log(&e));
    // One tanker gives what the patrol lacks; NATO keeps it continuously: one more for the relief.
    assert_eq!(t[0].legs.len(), 2, "{}", log(&e));
    let text = line(&e, "@ai.aar_need|AAR-").unwrap_or_else(|| panic!("{}", log(&e)));
    let f: Vec<&str> = text.split('|').collect();
    assert_eq!((f[2], f[3], f[5], f[8], f[10]), ("1", "Nord", "2", "1", "2"), "{text}");
    let lack: f64 = f[4].parse().unwrap();
    let (burn, tanks): (f64, f64) = (f[6].parse().unwrap(), f[7].parse().unwrap());
    assert!(burn > tanks && lack >= 2.0 * (burn - tanks) - 2.0, "{text}");
    let z = t[0].kind.zone().unwrap();
    assert!(z.lat > 51.0 * DEG && z.lat < 55.5 * DEG, "between the bases and the patrol");
}

#[test]
fn a_patrol_its_fighters_can_fly_on_their_own_gets_no_tanker() {
    // 150 km out: the tanks hold the whole sortie.
    let mut e = world(52.35, false, 2, 0, 2);
    attach_with(&mut e, 1, nato(), &[]);
    e.run_until(Tick(100 * 120));
    assert!(tanker_missions(&e).is_empty(), "{}", log(&e));
    assert_eq!(of_kind(&e, |k| matches!(k, MissionKind::AirPatrol { .. })).len(), 1, "{}", log(&e));
}

#[test]
fn a_far_strike_shares_the_racetrack_of_its_patrol() {
    // Targets known 550 km out: the patrol and the strike (with its suppression) lack fuel, on the
    // same way: one racetrack for all, sized by their needs.
    let mut e = world(56.0, true, 2, 6, 4);
    let intel = [Intel { lat: 56.0 * DEG, lon: 20.0 * DEG, domain: LAND, count: 2, error: 1_000.0 }];
    attach_with(&mut e, 1, nato(), &intel);
    e.run_until(Tick(100 * 120));
    let t = tanker_missions(&e);
    assert_eq!(t.len(), 1, "{}", log(&e));
    let text = line(&e, "@ai.aar_need|AAR-").unwrap_or_else(|| panic!("{}", log(&e)));
    let f: Vec<&str> = text.split('|').collect();
    assert!(f[2].parse::<u32>().unwrap() >= 2, "patrol and strike: {text}");
    assert!(f[8].parse::<u32>().unwrap() >= 2, "more than one tanker on station: {text}");
    assert!(!t[0].legs.is_empty());
}

#[test]
fn a_threatened_racetrack_gets_a_patrol_and_keeps_out_of_an_air_defence() {
    // An enemy aircraft east of the racetrack (about 53.25° N) and an air defence on it.
    let mut e = world(55.5, false, 4, 0, 2);
    let intel = [Intel { lat: 53.25 * DEG, lon: 21.8 * DEG, domain: AIR, count: 1, error: 2_000.0 },
                 Intel { lat: 53.25 * DEG, lon: 20.0 * DEG, domain: LAND, count: 1, error: 500.0 }];
    attach_with(&mut e, 1, nato(), &intel);
    e.run_until(Tick(100 * 120));
    assert!(line(&e, "@ai.aar_pulled|AAR-").is_some(), "{}", log(&e));
    assert!(line(&e, "@ai.aar_protect|AAR-").is_some(), "{}", log(&e));
    assert!(line(&e, "@ai.aar_protect_cap|CAP-").is_some(), "{}", log(&e));
    let track = tanker_missions(&e)[0].kind.zone().unwrap();
    let caps = of_kind(&e, |k| matches!(k, MissionKind::AirPatrol { .. }));
    assert_eq!(caps.len(), 2, "{}", log(&e));
    assert!(caps.iter().any(|c| c.kind.zone().unwrap().dist(track.lat, track.lon) < 1_000.0 && !c.legs.is_empty()), "{}", log(&e));
    // Out of the air defence's assumed reach (8 km) plus its margin.
    assert!(track.dist(53.25 * DEG, 20.0 * DEG) >= storm_ai::tanker::SAM_MARGIN, "{}", log(&e));
}

#[test]
fn doctrines_plan_their_tankers_and_a_file_may_switch_it_off() {
    for d in [Doctrine::Nato, Doctrine::Russia] {
        let p = params(d);
        assert!(p.tanker_planning && p.tanker_protect && p.tanker_escort_size == 2);
    }
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/doctrines/otan.toml")).unwrap();
    let p: DoctrineParams = toml::from_str(&src.replace("tanker_planning = true", "tanker_planning = false")).unwrap();
    assert!(!p.tanker_planning);
    // The fuel of a patrol sortie 500 km out exceeds the tanks of the test fighter.
    let e = world(55.5, false, 1, 0, 1);
    let view = storm_core::engine::ai::SideView::new(&e, 1);
    let u = view.unit(UnitId(300)).unwrap();
    let (burn, tanks) = storm_ai::tanker::mission_fuel(&view, &u, &MissionKind::AirPatrol { zone: Zone { lat: 55.5 * DEG, lon: 20.0 * DEG, radius: 30_000.0 }, alt: 9_000.0 }).unwrap();
    assert!(burn > tanks && tanks == 3_200.0, "{burn} {tanks}");
}

#[test]
fn a_running_tanker_mission_replaces_a_lost_tanker() {
    // Registry 7.13: the patrol's racetrack has its tanker and its relief; one is lost, a free
    // tanker takes its place.
    let mut e = world(55.5, false, 2, 0, 3);
    attach_with(&mut e, 1, nato(), &[]);
    e.run_until(Tick(100 * 120));
    let t = tanker_missions(&e);
    assert_eq!(t.len(), 1, "{}", log(&e));
    assert_eq!(t[0].legs.len(), 2, "{}", log(&e));
    let lost = *t[0].legs.keys().next().unwrap();
    assert!(e.write_off(lost));
    e.run_until(Tick(100 * 600));
    let t2 = tanker_missions(&e);
    assert_eq!(t2.len(), 1, "same mission, not a new one: {}", log(&e));
    assert_eq!(t2[0].id, t[0].id);
    let alive: Vec<UnitId> = t2[0].legs.keys().copied().filter(|u| e.unit(*u).is_some_and(|x| x.alive)).collect();
    assert_eq!(alive.len(), 2, "{}", log(&e));
    assert!(!alive.contains(&lost));
    assert!(line(&e, "@ai.aar_resize_up|AAR-").is_some(), "{}", log(&e));
}

#[test]
fn a_running_tanker_mission_releases_tankers_when_receivers_are_gone() {
    // Registry 7.13: the patrol and the strike share a racetrack sized for both; the strike
    // aircraft are lost, the racetrack keeps only what the patrol needs.
    let mut e = world(56.0, true, 2, 6, 8);
    let intel = [Intel { lat: 56.0 * DEG, lon: 20.0 * DEG, domain: LAND, count: 2, error: 1_000.0 }];
    attach_with(&mut e, 1, nato(), &intel);
    e.run_until(Tick(100 * 120));
    let t = tanker_missions(&e);
    assert_eq!(t.len(), 1, "{}", log(&e));
    let before = t[0].legs.len();
    assert_eq!(before, 8, "{}", log(&e));
    for id in 302..308 { assert!(e.write_off(UnitId(id))); }
    e.run_until(Tick(100 * 600));
    let t2 = tanker_missions(&e);
    assert_eq!(t2.len(), 1, "{}", log(&e));
    assert_eq!(t2[0].id, t[0].id, "{}", log(&e));
    // What the patrol alone needs, with the relief; the others have left.
    let after = t2[0].legs.len();
    assert!(after < before && after >= 2 && after.is_multiple_of(2), "{after}\n{}", log(&e));
    let text = line(&e, "@ai.aar_resize_down|AAR-").unwrap_or_else(|| panic!("{}", log(&e)));
    assert!(text.ends_with(&format!("|8|{after}")), "{text}");
}
