//! Registry 50.7 (fire reserve set by a journaled order) and 48.5 (a re-attack takes the polygon
//! zone of the mission it repeats). Fixed seeds.

use super::missions::{MissionKind, Zone};
use super::*;
use crate::math::DEG;

fn p(lat: f64, lon: f64) -> (f64, f64) { (lat * DEG, lon * DEG) }

fn jet(id: u32, side: u8) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 1, lat: 55.0 * DEG, lon: (18.0 + f64::from(id) * 0.01) * DEG, alt: 3000.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(0), spd: 220.0, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

/// Ten rounds of a test missile (8 ready, 2 in reserve).
fn arm(e: &mut Engine, id: u32, w: u32) {
    e.fit_weapons(UnitId(id), weapons::Arsenal { launchers: vec![super::tests::launcher(w, 8, 2, 2, 2)], stores: vec![], channels: 0 }).unwrap();
}

fn armed_world() -> (Engine, u32) {
    let mut e = Engine::new(36);
    e.add_air_model(crate::flight::test_fighter());
    let w = e.add_weapon_model(weapons::WeaponModel { name: "test missile".into(), kind: weapons::WeaponKind::Missile, range_min: [0.0; 4],
        range_max: [20_000.0, 20_000.0, 0.0, 0.0], speed: 300.0, explosive: 10.0, pok: [0.7; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: 10.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 100.0, rcs: 0.1 });
    for (id, side) in [(1, 0), (2, 1)] { e.spawn(jet(id, side)).unwrap(); arm(&mut e, id, w); }
    (e, w)
}

#[test]
fn a_fire_reserve_order_sets_the_rounds_kept_of_the_own_side_only() {
    let (mut e, w) = armed_world();
    // Own unit: 20 % of 10 rounds kept, journaled.
    e.submit(Command::SetFireReserve { side: 0, unit: UnitId(1), pct: 20 });
    e.step(); e.step();
    assert_eq!(e.fire_reserve().0.get(&(UnitId(1), w)), Some(&2));
    assert!(e.journal().iter().any(|j| matches!(j.command, Command::SetFireReserve { unit: UnitId(1), pct: 20, .. })));
    // 100 %: all; 0 clears it.
    assert!(e.exec(e.tick(), Command::SetFireReserve { side: 0, unit: UnitId(1), pct: 100 }));
    assert_eq!(e.fire_reserve().0.get(&(UnitId(1), w)), Some(&10));
    assert!(e.exec(e.tick(), Command::SetFireReserve { side: 0, unit: UnitId(1), pct: 0 }));
    assert!(e.fire_reserve().0.is_empty());
    // Above 100 %, another side's unit, an unknown unit: refused, nothing kept.
    assert!(!e.exec(e.tick(), Command::SetFireReserve { side: 0, unit: UnitId(1), pct: 101 }));
    assert!(!e.exec(e.tick(), Command::SetFireReserve { side: 0, unit: UnitId(2), pct: 50 }));
    assert!(!e.exec(e.tick(), Command::SetFireReserve { side: 0, unit: UnitId(9), pct: 50 }));
    assert!(e.fire_reserve().0.is_empty());
    // Through the journal, the other side's unit is refused as well (counted as rejected).
    let before = e.stats().orders_rejected;
    e.submit(Command::SetFireReserve { side: 0, unit: UnitId(2), pct: 50 });
    e.step(); e.step();
    assert_eq!(e.stats().orders_rejected, before + 1);
    assert!(e.fire_reserve().0.is_empty());
}

#[test]
fn a_reattack_takes_the_polygon_of_the_mission_it_repeats() {
    let (mut e, _) = armed_world();
    let poly = vec![p(55.0, 18.0), p(55.0, 18.6), p(55.3, 18.6), p(55.3, 18.0)];
    let (cl, co, r) = shapes::enclosing(&poly);
    let zone = Zone { lat: cl, lon: co, radius: r };
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone, domains: sense::LAND, alt: 3000.0 }).unwrap();
    e.set_mission_polygon(1, poly.clone());
    e.define_mission(2, 0, "STK-2", MissionKind::Strike { zone, domains: sense::LAND, alt: 3000.0 }).unwrap();
    e.define_mission(3, 0, "STK-3", MissionKind::Strike { zone, domains: sense::LAND, alt: 3000.0 }).unwrap();
    e.define_mission(1 << 24 | 1, 1, "RED", MissionKind::Strike { zone, domains: sense::LAND, alt: 3000.0 }).unwrap();
    e.set_mission_polygon(1 << 24 | 1, poly.clone());
    e.submit(Command::CopyMissionShape { id: 2, side: 0, from: 1 });
    e.step(); e.step();
    assert_eq!(e.shapes().missions.get(&2), Some(&poly));
    // From a mission without polygon, from or to the other side's: refused.
    assert!(!e.exec(e.tick(), Command::CopyMissionShape { id: 3, side: 0, from: 3 }));
    assert!(!e.exec(e.tick(), Command::CopyMissionShape { id: 3, side: 0, from: 1 << 24 | 1 }));
    assert!(!e.exec(e.tick(), Command::CopyMissionShape { id: 1 << 24 | 1, side: 0, from: 1 }));
    assert!(!e.shapes().missions.contains_key(&3));
}
