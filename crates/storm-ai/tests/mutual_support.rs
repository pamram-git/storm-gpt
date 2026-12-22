//! Registry 7.3: mutual support between the AI's air patrols — an outnumbered patrol gets an
//! aircraft from a nearby patrol that is not threatened (doctrine `mutual_support`, off by default).

use storm_ai::doctrine::params;
use storm_ai::{attach_tuned, Config, Doctrine};
use storm_core::engine::missions::{MissionKind, MissionRec, Objective, ObjectiveKind, Zone};
use storm_core::engine::sense::{Emitter, Fit, SensorKind, SensorModel, Signature, AIR};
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

/// Side 1: four fighters in the air near their base (51° N 20° E), two zones to hold ("Nord" at
/// 53° N 20° E, "Est" 120 km east of it) and a radar seeing the air over both; three enemy
/// aircraft (side 0) hold over "Nord", 3.3 km apart: since registry 46.6 (commit c9d93ac, P,
/// 19/12/2026) aircraft closer than `RAID_JOIN` (1.5 km) are one contact, a raid, and the
/// commander counts contacts (they were 1.3 km apart, seen as one enemy: no patrol outnumbered).
fn world() -> Engine {
    let mut e = Engine::new(7);
    let m = e.add_air_model(jet());
    let aa = e.add_weapon_model(weapon([20_000.0, 0.0, 0.0, 0.0]));
    let home = Some((51.0 * DEG, 20.0 * DEG, 0.0));
    for id in 300..304 {
        e.spawn(UnitSpec { id: UnitId(id), side: 1, platform: 71, lat: 51.2 * DEG, lon: 20.0 * DEG, alt: 5000.0, hdg: 0.0,
                           max_speed: 300.0, motion: Motion::Air(m), spd: 200.0, fuel: 3200.0, home }).unwrap();
        e.fit_weapons(UnitId(id), Arsenal { launchers: vec![Launcher { weapon: aa, ready: 4, capacity: 4, reserve: 0, cycle: 200, reload: 0, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }],
                                            stores: vec![], channels: 0 }).unwrap();
    }
    let sig = e.add_signature(Signature { rcs: [5.0; 4], visual: [6000.0; 4], visual_class: [4000.0; 4], ..Default::default() });
    for k in 0..3 {
        e.spawn(UnitSpec { id: UnitId(400 + k), side: 0, platform: 80, lat: 53.0 * DEG, lon: (20.0 + 0.05 * f64::from(k)) * DEG, alt: 8000.0, hdg: 0.0,
                           max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
        e.set_signature(UnitId(400 + k), sig).unwrap();
    }
    e.spawn(UnitSpec { id: UnitId(1), side: 1, platform: 60, lat: 53.0 * DEG, lon: 20.9 * DEG, alt: 0.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    let r = e.add_sensor_model(SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: AIR, range_max: 300_000.0, scan: 1.0, accuracy_range: 50.0,
        accuracy_angle: 0.001, emitter: Some(Emitter { peak_power: 2_000_000.0, gain_dbi: 40.0, frequency: 3.0e9, sector: storm_core::math::PI }),
        esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: None, sonar: None });
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    for (id, name, lon, value) in [(1, "Nord", 20.0, 10.0), (2, "Est", 21.8, 5.0)] {
        let zone = Zone { lat: 53.0 * DEG, lon: lon * DEG, radius: 20_000.0 };
        e.add_objective(Objective { id, side: 1, name: name.into(), kind: ObjectiveKind::Hold { zone }, value, phase: 1 }).unwrap();
    }
    e
}

fn nato() -> Config { Config::parse("otan", "methodique", "expert").unwrap() }
fn log(e: &Engine) -> String { e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }
fn patrols(e: &Engine) -> Vec<MissionRec> { e.missions().values().filter(|m| m.side == 1 && matches!(m.kind, MissionKind::AirPatrol { .. })).cloned().collect() }

#[test]
fn an_outnumbered_patrol_gets_an_aircraft_from_its_neighbour() {
    let mut e = world();
    // The commander takes over once the radar has built the picture.
    e.run_until(Tick(100 * 60));
    attach_tuned(&mut e, 1, nato(), |t| t.d.mutual_support = true);
    e.run_until(Tick(100 * 600));
    let p = patrols(&e);
    assert_eq!(p.len(), 2, "{}", log(&e));
    let near = |m: &MissionRec, lon: f64| m.kind.zone().unwrap().dist(53.0 * DEG, lon * DEG) < 1_000.0;
    let nord = p.iter().find(|m| near(m, 20.0)).unwrap_or_else(|| panic!("{}", log(&e)));
    let est = p.iter().find(|m| near(m, 21.8)).unwrap_or_else(|| panic!("{}", log(&e)));
    let line = e.decisions().iter().map(|d| d.text.clone()).find(|t| t.starts_with("@ai.mutual_support|")).unwrap_or_else(|| panic!("{}", log(&e)));
    assert!(line.starts_with(&format!("@ai.mutual_support|{}|3|2|{}|", nord.name, est.name)), "{line}");
    assert_eq!((nord.legs.len(), est.legs.len()), (3, 1), "{}", log(&e));
}

#[test]
fn mutual_support_is_off_unless_the_doctrine_asks_for_it() {
    for d in [Doctrine::Nato, Doctrine::Russia] { assert!(!params(d).mutual_support); }
    let mut e = world();
    e.run_until(Tick(100 * 60));
    attach_tuned(&mut e, 1, nato(), |_| {});
    e.run_until(Tick(100 * 600));
    assert!(!e.decisions().iter().any(|d| d.text.starts_with("@ai.mutual_support")), "{}", log(&e));
    assert!(patrols(&e).iter().all(|m| m.legs.len() == 2), "{}", log(&e));
}
