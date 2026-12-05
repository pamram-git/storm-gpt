//! Point 7.8: the difficulty governs the commander's reaction delay and the coordination of its
//! packages (E10 §6: quality of decisions only, never means nor information).

use storm_ai::doctrine::{reaction_delay, tuning, REACT_S};
use storm_ai::{attach, attach_with, Config, Difficulty, Doctrine, Intel, Profile};
use storm_core::engine::missions::{MissionKind, Objective, ObjectiveKind, Zone};
use storm_core::engine::sense::{Emitter, Fit, SensorKind, SensorModel, Signature, AIR, LAND, SURFACE};
use storm_core::engine::weapons::{Arsenal, Launcher, WeaponKind, WeaponModel};
use storm_core::engine::{Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::time::Tick;

fn radar() -> SensorModel {
    SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: AIR | SURFACE, range_max: 100_000.0, scan: 1.0, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: Some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: storm_core::math::PI }),
        esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar: None }
}

fn ship(id: u32, side: u8, lat: f64, lon: f64, platform: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 10.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }
}

fn log(e: &Engine) -> String { e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }

fn cfg(difficulty: Difficulty) -> Config { Config { doctrine: Doctrine::Russia, profile: Profile::Cautious, difficulty } }

#[test]
fn reaction_delays_are_drawn_around_the_level_and_repeat() {
    for (k, d) in [Difficulty::Recruit, Difficulty::Veteran, Difficulty::Expert].into_iter().enumerate() {
        let tu = tuning(&cfg(d));
        assert_eq!(tu.react_s, REACT_S[k]);
        for c in 0..200u32 {
            let x = reaction_delay(&tu, 7, 1, c);
            assert!(x >= 0.5 * tu.react_s && x < 1.5 * tu.react_s, "{x}");
            assert_eq!(x.to_bits(), reaction_delay(&tu, 7, 1, c).to_bits());
        }
    }
    let (r, v, x) = (tuning(&cfg(Difficulty::Recruit)), tuning(&cfg(Difficulty::Veteran)), tuning(&cfg(Difficulty::Expert)));
    assert!(r.react_s > v.react_s && v.react_s > x.react_s);
    assert!(r.surprise_s > v.surprise_s && v.surprise_s > x.surprise_s);
    assert!(!r.coordinated && v.coordinated && x.coordinated);
}

/// A red ship with a radar, commanded by the AI; a blue ship appears in its radar range after
/// five minutes. Returns the tick at which the commander takes the new contact into its
/// situation (decision log).
fn reacts_at(d: Difficulty) -> u64 {
    let mut e = Engine::new(9);
    let r = e.add_sensor_model(radar());
    e.spawn(ship(1, 1, 55.0, 18.0, 0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    attach(&mut e, 1, cfg(d));
    e.run_until(Tick(100 * 300));
    assert!(!e.decisions().iter().any(|x| x.text.starts_with("@ai.react|")), "{}", log(&e));
    e.spawn(ship(2, 0, 55.2, 18.0, 1)).unwrap();
    let sig = e.add_signature(Signature { rcs: [1000.0; 4], ..Default::default() });
    e.set_signature(UnitId(2), sig).unwrap();
    e.run_until(Tick(100 * 900));
    let at = e.decisions().iter().find(|x| x.text.starts_with("@ai.react|1|")).unwrap_or_else(|| panic!("contact taken into account\n{}", log(&e)));
    at.tick.0
}

#[test]
fn a_recruit_reacts_later_than_an_expert_to_the_same_contact() {
    let (r, v, x) = (reacts_at(Difficulty::Recruit), reacts_at(Difficulty::Veteran), reacts_at(Difficulty::Expert));
    let t0 = 100 * 300;
    // Expert: a few seconds of delay, then its 30 s cycle; recruit: at least 45 s, then its 3 min cycle.
    assert!(x - t0 <= 100 * 45, "expert {}", (x - t0) / 100);
    assert!(r - t0 >= 100 * 45, "recruit {}", (r - t0) / 100);
    assert!(r > v && v > x, "recruit {r}, veteran {v}, expert {x}");
}

fn weapon(range: [f64; 4]) -> WeaponModel {
    WeaponModel { name: "test weapon".into(), kind: WeaponKind::Missile, range_min: [500.0, 500.0, 500.0, 0.0], range_max: range, speed: 300.0, explosive: 50.0,
        pok: [0.7; 4], needs_channel: false, kin: None, profile: storm_core::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

fn jet() -> storm_core::flight::AirModel {
    use storm_core::flight::{AirModel, BandInput, Wing};
    const KT: f64 = 1852.0 / 3600.0;
    let band = |lo: f64, hi: f64, s: [f64; 4], f: [f64; 4]| BandInput { lo, hi, has_flank: true, rows: (0..4).map(|i| (s[i] * KT, f[i] / 60.0)).collect() };
    AirModel::fit(Wing::Fixed, &[band(0.0, 6000.0, [340.0, 470.0, 570.0, 660.0], [33.0, 41.0, 52.0, 170.0]),
                                 band(6000.0, 14000.0, [340.0, 470.0, 540.0, 820.0], [22.0, 28.0, 35.0, 128.0])], Some(75_000.0), 9_000.0, 3_200.0, 8.0).unwrap()
}

/// Red AI (Russian doctrine, aggressive): four strike aircraft in the air and a ship with
/// long-range missiles, blue ground forces known in the zone to destroy.
fn package_world(d: Difficulty) -> Engine {
    let mut e = Engine::new(33);
    let m = e.add_air_model(jet());
    let ag = e.add_weapon_model(weapon([0.0, 60_000.0, 60_000.0, 0.0]));
    let lr = e.add_weapon_model(weapon([0.0, 300_000.0, 300_000.0, 0.0]));
    let launcher = |w: u32| Arsenal { launchers: vec![Launcher { weapon: w, ready: 4, capacity: 4, reserve: 0, cycle: 200, reload: 0, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }],
                                      stores: vec![], channels: 0 };
    for k in 0..4u32 {
        let id = UnitId(200 + k);
        e.spawn(UnitSpec { id, side: 1, platform: 70, lat: (54.0 + 0.01 * f64::from(k)) * DEG, lon: 20.0 * DEG, alt: 5000.0, hdg: 0.0,
                           max_speed: 300.0, motion: Motion::Air(m), spd: 200.0, fuel: 3200.0, home: None }).unwrap();
        e.fit_weapons(id, launcher(ag)).unwrap();
    }
    e.spawn(ship(300, 1, 54.3, 20.0, 80)).unwrap();
    e.fit_weapons(UnitId(300), launcher(lr)).unwrap();
    let z = Zone { lat: 54.6 * DEG, lon: 20.0 * DEG, radius: 10_000.0 };
    e.add_objective(Objective { id: 1, side: 1, name: "Nord".into(), kind: ObjectiveKind::Destroy { zone: z, platforms: vec![] }, value: 10.0, phase: 1 }).unwrap();
    let intel = [Intel { lat: 54.6 * DEG, lon: 20.0 * DEG, domain: LAND, count: 2, error: 1_000.0 }];
    attach_with(&mut e, 1, Config { doctrine: Doctrine::Russia, profile: Profile::Aggressive, difficulty: d }, &intel);
    e.run_until(Tick(100 * 60 * 4));
    e
}

#[test]
fn a_veteran_coordinates_its_package_and_a_recruit_does_not() {
    let strikes = |e: &Engine| e.missions().values().filter(|m| m.side == 1 && matches!(m.kind, MissionKind::Strike { .. })).cloned().collect::<Vec<_>>();
    // Veteran: aircraft and ship in one coordination group with a common time on target.
    let v = package_world(Difficulty::Veteran);
    let sv = strikes(&v);
    assert_eq!(sv.len(), 2, "{}", log(&v));
    let g = sv[0].links.coord.unwrap_or_else(|| panic!("coordinated\n{}", log(&v)));
    assert_eq!(sv[1].links.coord, Some(g));
    assert!(v.group_tot(g).is_some(), "{}", log(&v));
    assert!(v.decisions().iter().any(|d| d.text.starts_with("@ai.package_tot|ia:Nord|")), "{}", log(&v));
    let air = sv.iter().find(|m| m.legs.contains_key(&UnitId(200))).expect("aircraft strike");
    assert_eq!(v.strike_plan(air.id).min_launch as usize, 4.min(air.legs.len()));
    // Recruit: the same two strikes, each on its own: no group, no time on target, no threshold.
    let r = package_world(Difficulty::Recruit);
    let sr = strikes(&r);
    assert_eq!(sr.len(), 2, "{}", log(&r));
    assert!(sr.iter().all(|m| m.links.coord.is_none() && m.links.after.is_none()), "{}", log(&r));
    assert!(!r.decisions().iter().any(|d| d.text.starts_with("@ai.package_tot|") || d.text.starts_with("@ai.link_coord|")), "{}", log(&r));
    assert!(r.decisions().iter().any(|d| d.text.starts_with("@ai.uncoordinated|Nord|")), "{}", log(&r));
    let air = sr.iter().find(|m| m.legs.contains_key(&UnitId(200))).expect("aircraft strike");
    assert_eq!(r.strike_plan(air.id).min_launch, 0);
}
