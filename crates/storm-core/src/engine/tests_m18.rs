//! Lot M18: interface hooks and modelling fixes from the register of remaining points (engine side).

use super::*;
use crate::math::DEG;

fn still(id: u32, side: u8, lat: f64, alt: f64, motion: Motion) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt, hdg: 0.0, max_speed: 10.0, motion, spd: 0.0, fuel: 100_000.0, home: None }
}

// --- Point 26.2: air tactics set from the interface and read back by it ---

#[test]
fn air_tactics_set_by_the_player_are_read_back_by_side_and_by_unit() {
    use super::airtactics::{CRANK, EMCON, NOTCH, PROFILE};
    let mut e = Engine::new(18);
    e.spawn(still(1, 0, 55.0, 8000.0, Motion::Kinematic)).unwrap();
    e.spawn(still(2, 0, 55.1, 8000.0, Motion::Kinematic)).unwrap();
    e.spawn(still(3, 1, 56.0, 8000.0, Motion::Kinematic)).unwrap();
    // All on by default.
    assert!((0..4).all(|k| e.air_tactic_on(UnitId(1), k)));
    // The side switches the emission control off; one aircraft switches the crank off and the
    // emission control back on; another side's unit cannot be set by side 0.
    e.submit(Command::SetAirTactic { side: 0, unit: None, tactic: EMCON as u8, on: Some(false) });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: CRANK as u8, on: Some(false) });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: EMCON as u8, on: Some(true) });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(3)), tactic: NOTCH as u8, on: Some(false) });
    e.run_until(Tick(100));
    assert_eq!(e.air_tactics().sides.get(&0), Some(&[0, 0, 2, 0]));
    assert_eq!(e.air_tactics().units.get(&UnitId(1)), Some(&[2, 0, 1, 0]));
    assert!(!e.air_tactics().units.contains_key(&UnitId(3)));
    let on = |e: &Engine, u: u32| [CRANK, NOTCH, EMCON, PROFILE].map(|k| e.air_tactic_on(UnitId(u), k));
    assert_eq!(on(&e, 1), [false, true, true, true]);
    assert_eq!(on(&e, 2), [true, true, false, true]);
    assert_eq!(on(&e, 3), [true, true, true, true]);
    // Back to inherited: the unit's entry goes once all its settings are inherited again.
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: CRANK as u8, on: None });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: EMCON as u8, on: None });
    e.run_until(Tick(200));
    assert!(!e.air_tactics().units.contains_key(&UnitId(1)));
    assert_eq!(on(&e, 1), [true, true, false, true]);
}
