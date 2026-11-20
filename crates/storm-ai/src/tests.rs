use super::*;
use storm_core::engine::{Engine, Motion, UnitId, UnitSpec};
use storm_core::time::Tick;
use storm_core::math::DEG;

fn small_world() -> Engine {
    let mut e = Engine::new(5);
    for i in 0..6u32 {
        e.spawn(UnitSpec { id: UnitId(1 + i), side: (i % 2) as u8, platform: 0, lat: (54.0 + 0.1 * f64::from(i)) * DEG, lon: 20.0 * DEG, alt: 0.0,
                           hdg: 0.0, max_speed: 10.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    }
    e
}

#[test]
fn config_words() {
    let c = Config::parse("russie", "prudent", "veteran").unwrap();
    assert_eq!(c, Config { doctrine: Doctrine::Russia, profile: Profile::Cautious, difficulty: Difficulty::Veteran });
    assert!(Config::parse("otan", "fou", "expert").is_err());
    assert_eq!(c.describe(), "doctrine Russie, profil prudent, difficulté vétéran");
}

#[test]
fn takes_command_and_survives_a_save() {
    let mut e = small_world();
    attach(&mut e, 1, Config::parse("russie", "agressif", "expert").unwrap());
    e.run_until(Tick(100 * 30));
    assert_eq!(e.decisions().len(), 1);
    assert_eq!(e.decisions()[0].text, "Prise de commandement : 3 unités ; doctrine Russie, profil agressif, difficulté expert.");
    let snap = storm_core::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(r.ai_sides(), vec![1]);
    e.run_until(Tick(100 * 60));
    r.run_until(Tick(100 * 60));
    assert_eq!(e.fingerprint(), r.fingerprint());
}

use storm_core::engine::sense::{Emitter, Fit, SensorKind, SensorModel, AIR, SURFACE};

fn radar() -> SensorModel {
    SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: AIR | SURFACE, range_max: 100_000.0, scan: 1.0, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: Some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: storm_core::math::PI }),
        esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar: None }
}

fn ship(id: u32, side: u8, lat: f64, lon: f64, platform: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 10.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }
}

/// A red ship with a radar, a blue ship in its range; `hidden`: a third ship, blue, far out of
/// sight, of a type of its own.
fn seen_world(hidden: bool) -> Engine {
    let mut e = Engine::new(9);
    let r = e.add_sensor_model(radar());
    e.spawn(ship(1, 1, 55.0, 18.0, 0)).unwrap();
    e.spawn(ship(2, 0, 55.2, 18.0, 1)).unwrap();
    if hidden { e.spawn(ship(3, 0, 58.0, 22.0, 7)).unwrap(); }
    let sig = e.add_signature(storm_core::engine::sense::Signature { rcs: [1000.0; 4], ..Default::default() });
    e.set_signature(UnitId(2), sig).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    attach(&mut e, 1, Config::parse("russie", "prudent", "veteran").unwrap());
    e
}

#[test]
fn the_situation_map_knows_only_what_the_side_saw() {
    use storm_core::engine::ai::SideView;
    let mut a = seen_world(false);
    let mut b = seen_world(true);
    a.run_until(Tick(100 * 60));
    b.run_until(Tick(100 * 60));
    let mem = |e: &Engine| { let mut m = situation::Memory::default(); m.update(&SideView::new(e, 1)); m };
    let (ma, mb) = (mem(&a), mem(&b));
    assert_eq!(ma, mb);
    assert_eq!(ma.enemies.len(), 1);
    let s = situation::Situation::build(&SideView::new(&a, 1), &ma);
    // A radar classifies, it does not identify: a ship is assumed to reach 150 km against ships.
    assert!(ma.enemies[&1].platform.is_none());
    assert_eq!(s.threat(55.0 * DEG, 18.0 * DEG, SURFACE), 1);
    assert_eq!(s.threat(57.0 * DEG, 18.0 * DEG, SURFACE), 0);
    // Identified, its type's weapons count: this type carries none.
    let mut m2 = ma.clone();
    m2.enemies.get_mut(&1).unwrap().platform = Some(1);
    let s2 = situation::Situation::build(&SideView::new(&a, 1), &m2);
    assert_eq!(s2.threat(55.0 * DEG, 18.0 * DEG, SURFACE), 0);
    let z = storm_core::engine::missions::Zone { lat: 55.2 * DEG, lon: 18.0 * DEG, radius: 10_000.0 };
    assert_eq!(s.forces(&z), (0.0, 3.5));
    assert!(s.covered(55.3 * DEG, 18.0 * DEG) && !s.covered(57.0 * DEG, 18.0 * DEG));
    // The commander's own state (memory included) is the same in both worlds.
    assert_eq!(a.snapshot().ai.states, b.snapshot().ai.states);
}

#[test]
fn intelligence_is_remembered_until_a_contact_replaces_it() {
    use storm_core::engine::ai::SideView;
    let mut e = Engine::new(9);
    let r = e.add_sensor_model(radar());
    e.spawn(ship(1, 1, 55.0, 18.0, 0)).unwrap();
    e.spawn(ship(2, 0, 55.2, 18.0, 1)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    let intel = [Intel { lat: 55.21 * DEG, lon: 18.0 * DEG, domain: SURFACE, count: 1, error: 5_000.0 },
                 Intel { lat: 56.0 * DEG, lon: 19.0 * DEG, domain: SURFACE, count: 2, error: 20_000.0 }];
    attach_with(&mut e, 1, Config::parse("russie", "prudent", "veteran").unwrap(), &intel);
    let mut m = Brain::new(1, Config::parse("russie", "prudent", "veteran").unwrap()).with_intel(&intel).memory;
    assert_eq!(m.enemies.len(), 3);
    e.run_until(Tick(100 * 60));
    m.update(&SideView::new(&e, 1));
    // The ship seen replaces the first estimate; the two others are still remembered.
    assert_eq!(m.enemies.len(), 3);
    assert_eq!(m.enemies.keys().filter(|k| **k >= INTEL_CONTACTS).count(), 2);
    let s = situation::Situation::build(&SideView::new(&e, 1), &m);
    let z = storm_core::engine::missions::Zone { lat: 56.0 * DEG, lon: 19.0 * DEG, radius: 10_000.0 };
    assert_eq!(s.forces(&z).1, 7.0);
}
