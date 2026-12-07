//! Registry 26.42: fuel stock of the air bases, consumed by the refuelling of their aircraft.

use super::damage::{DEFAULT_FUEL_LOADS, FUEL_ITEM};
use super::*;
use crate::math::DEG;

/// A fighter (3 200 kg of fuel at most) on the ground at base "B" with `fuel` kg, its turnaround
/// ending at 30 s; the base's stock holds one missile and `stock` kg of fuel (none: not declared).
fn base(fuel: f64, stock: Option<u32>) -> Engine {
    let mut e = Engine::new(31);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(f), spd: 0.0, fuel, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    let mut items: std::collections::BTreeMap<u32, u32> = [(0, 1)].into();
    if let Some(kg) = stock { items.insert(FUEL_ITEM, kg); }
    e.set_base_stock("B", 55.0 * DEG, 18.0 * DEG, items);
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(3_000) });
    // Registry 27.3: without a mission it would stay on the ground; told to take off.
    e.exec(Tick(0), Command::TakeOff { unit: UnitId(1) });
    e
}

fn fuel_left(e: &Engine) -> u32 { e.airbases().stocks[0].items.get(&FUEL_ITEM).copied().unwrap_or(0) }

#[test]
fn an_aircraft_on_the_ground_is_refuelled_from_its_base_stock() {
    // No fuel declared: ten loads of the aircraft based there, less what it took.
    let mut e = base(1_000.0, None);
    e.run_until(Tick(200));
    assert!((e.unit(UnitId(1)).unwrap().fuel - 3_200.0).abs() < 1.0, "{}", e.unit(UnitId(1)).unwrap().fuel);
    assert_eq!(fuel_left(&e), (DEFAULT_FUEL_LOADS * 3_200.0) as u32 - 2_200);
    // It takes off with what it got, the stock unchanged at take-off.
    e.run_until(Tick(3_500));
    assert!(!matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }));
    assert_eq!(fuel_left(&e), (DEFAULT_FUEL_LOADS * 3_200.0) as u32 - 2_200);
}

#[test]
fn a_dry_stock_keeps_an_aircraft_below_half_tanks_on_the_ground() {
    // 600 kg in stock: 300 + 600 = 900 kg, under half its tanks: it stays on the ground.
    let mut e = base(300.0, Some(600));
    e.run_until(Tick(5_000));
    let u = e.unit(UnitId(1)).unwrap();
    assert!((u.fuel - 900.0).abs() < 1.0, "{}", u.fuel);
    assert_eq!(fuel_left(&e), 0);
    assert!(matches!(u.task, Task::Grounded { .. }), "{:?}", u.task);
    // Fuel delivered: refuelled, then off.
    e.world.resource_mut::<damage::Airbases>().stocks[0].items.insert(FUEL_ITEM, 10_000);
    e.run_until(Tick(5_300));
    assert!(e.unit(UnitId(1)).unwrap().fuel > 3_000.0);
    assert!(!matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }));
}
