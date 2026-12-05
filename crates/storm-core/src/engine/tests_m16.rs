//! Lot M16: small fixes from the register of remaining points (engine side).

use super::*;
use crate::math::DEG;

/// Sea 30 m deep everywhere (as `tests::ShallowSea`).
struct ShallowSea;
impl crate::acoustic::OceanEnv for ShallowSea {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (30.0, 1450.0)] }
    fn identity(&self) -> u64 { 30 }
}

fn sub(id: u32, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: -10.0,
        hdg: 0.0, max_speed: 10.0, motion: Motion::Sea(model), spd: 3.0, fuel: 100_000.0, home: None }
}

// --- Point 25.11: the unit card shows the depth limit of the sea floor ---

#[test]
fn the_seabed_limit_of_a_submarine_is_readable() {
    let mut e = Engine::new(5);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let kilo = e.add_sea_model(crate::naval::test_kilo());
    e.spawn(sub(1, kilo)).unwrap();
    let (lim, floor) = e.seabed_limit(UnitId(1)).expect("ocean data");
    assert_eq!(floor, 30.0);
    assert!((lim + 30.0 - motion::seabed_clearance(73.0)).abs() < 1e-9, "{lim}");
    // Without ocean data: no limit.
    let mut f = Engine::new(5);
    let kilo = f.add_sea_model(crate::naval::test_kilo());
    f.spawn(sub(1, kilo)).unwrap();
    assert!(f.seabed_limit(UnitId(1)).is_none());
}

// --- Point 2.1: anti-submarine rockets fall in a pattern, not one on the other ---

#[test]
fn an_asw_salvo_lays_its_charges_in_a_pattern() {
    use super::weapons::{pattern_fall, pattern_slot, Outcome, ASW_PATTERN_SLOTS};
    let reach = 0.6 * super::weapons::lethal_radius(23.0);
    let r_max = reach * crate::math::sqrt(f64::from(ASW_PATTERN_SLOTS));
    let slots: Vec<(f64, f64)> = (0..ASW_PATTERN_SLOTS).map(|k| pattern_slot(k, reach)).collect();
    // Every slot inside the pattern's disc, no two closer than the charge's reach, and the next
    // salvo takes the same slots again.
    for (i, a) in slots.iter().enumerate() {
        assert!(crate::math::sqrt(a.0 * a.0 + a.1 * a.1) <= r_max + 1e-9);
        for b in &slots[i + 1..] {
            let d = crate::math::sqrt((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1));
            assert!(d > reach, "slots {a:?} {b:?} {d}");
        }
    }
    assert_eq!(pattern_slot(ASW_PATTERN_SLOTS + 3, reach), slots[3]);
    // A submarine 16 m off the aim point (the error of the contact): a pattern salvo of twelve
    // finds it far more often than twelve rounds piled on the aim point with the old 50 m scatter.
    let draw = |s: u64, k: u64, j: u64| crate::rng::uniform(77, crate::rng::Stream::Kill, s, k, j);
    let (mut pattern, mut piled) = (0, 0);
    let rel = (12.0, -9.0, 4.0);
    for s in 0..400u64 {
        let ids = (0..ASW_PATTERN_SLOTS).map(|k| s as u32 * ASW_PATTERN_SLOTS + k);
        if ids.clone().any(|id| pattern_fall(rel, id, reach, reach, draw(s, u64::from(id), 0), draw(s, u64::from(id), 1)).1 == Outcome::Impact) { pattern += 1; }
        let cpa = crate::math::sqrt(rel.0 * rel.0 + rel.1 * rel.1 + rel.2 * rel.2);
        if ids.clone().any(|id| super::weapons::bomb_fall(cpa, 50.0, reach, draw(s, u64::from(id), 0)).1 == Outcome::Impact) { piled += 1; }
    }
    // (The old model never hit beyond the reach: its miss was at least the error of the aim.)
    assert!(pattern > 150 && pattern > 3 * piled, "pattern {pattern}, piled {piled} (of 400)");
    // Deterministic.
    assert_eq!(pattern_fall(rel, 5, reach, reach, 0.3, 0.7), pattern_fall(rel, 5, reach, reach, 0.3, 0.7));
}
