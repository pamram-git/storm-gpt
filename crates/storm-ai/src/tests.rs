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
