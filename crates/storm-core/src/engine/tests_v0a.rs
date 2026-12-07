//! Lot V0b: behaviour corrections found while writing the user manual (registry 26.46, 27.2 to
//! 27.5).

use super::damage::FUEL_ITEM;
use super::save::Snapshot;
use super::*;
use crate::math::DEG;

fn resume(e: &Engine, land: bool) -> Engine {
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    if land {
        r.set_land(super::tests::test_land());
        r.set_roads(super::tests::test_roads());
    }
    r
}

/// Registry 26.46: ground vehicles saved while they drive, on the road and across country,
/// resume bit for bit, wherever the save falls within the second.
#[test]
fn ground_vehicles_driving_resume_bit_for_bit() {
    let start = || {
        let mut e = super::tests::road_world();
        e.spawn(UnitSpec { id: UnitId(2), side: 0, platform: 0, lat: 54.099 * DEG, lon: 14.003 * DEG, alt: 0.0, hdg: 0.0,
            max_speed: 60.0 / 3.6, motion: Motion::Ground(0), spd: 0.0, fuel: 1100.0, home: None }).unwrap();
        // On the road, then off it to a goal east of its end; the other across country, through the forest.
        e.submit(Command::Goto { unit: UnitId(1), lat: 54.402 * DEG, lon: 14.02 * DEG, speed: f64::INFINITY });
        e.submit(Command::SetRoads { unit: UnitId(2), roads: false });
        e.submit(Command::Goto { unit: UnitId(2), lat: 54.30 * DEG, lon: 14.03 * DEG, speed: 40.0 / 3.6 });
        e
    };
    let mut a = start();
    assert!(a.unit(UnitId(1)).is_some());
    for at in [6_037u64, 60_050, 150_099, 200_001] {
        a.run_until(Tick(at));
        let mut r = resume(&a, true);
        let mut c = start();
        c.run_until(Tick(at));
        let end = Tick(at + 60 * 100 * 10);
        r.run_until(end);
        c.run_until(end);
        for id in [UnitId(1), UnitId(2)] { assert_eq!(c.unit(id), r.unit(id), "save at {at}"); }
        assert_eq!(c.fingerprint(), r.fingerprint(), "save at {at}");
    }
    // The vehicles did drive and burn fuel.
    let u = a.unit(UnitId(1)).unwrap();
    assert!(u.fuel < 1100.0 && motion::distance(u.lat, u.lon, 54.099 * DEG, 14.001 * DEG) > 10_000.0, "{u:?}");
}

/// Registry 26.46: an aircraft waiting at a base whose fuel stock is dry stays on the ground after
/// a load too (the bases with a stock were not restored until the next second: it took off at
/// once with full tanks).
#[test]
fn an_aircraft_held_by_a_dry_stock_stays_grounded_after_a_load() {
    let mut e = Engine::new(31);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(f), spd: 0.0, fuel: 300.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    e.set_base_stock("B", 55.0 * DEG, 18.0 * DEG, [(0, 1), (FUEL_ITEM, 600)].into());
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(3_000) });
    // Just after the second of tick 4 050.
    e.run_until(Tick(4_051));
    let mut r = resume(&e, false);
    e.run_until(Tick(5_000));
    r.run_until(Tick(5_000));
    assert!(matches!(r.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }), "{:?}", r.unit(UnitId(1)));
    assert_eq!(e.unit(UnitId(1)), r.unit(UnitId(1)));
    assert_eq!(e.fingerprint(), r.fingerprint());
}
