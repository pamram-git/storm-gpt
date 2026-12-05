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
