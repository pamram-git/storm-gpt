//! Lot P19 (tutorial T01): aircraft on ground alert (`alert = true`) wait on the ground at their
//! base for an order, then take off at once on a Go to (they used to be parked by a departure
//! delayed beyond the end, and an order did not lift it: P, 17/12/2026).

use storm_core::engine::{Command, Task, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

#[test]
fn alert_aircraft_wait_for_an_order_then_take_off() {
    let text = include_str!("../../../data/scenarios/tuto-01-police-du-ciel.toml");
    let l = storm_scenario::file::load(text, &base()).expect("scenario");
    let ids: Vec<UnitId> = l.names.iter().filter(|(_, n)| n.starts_with("Rambo")).map(|(i, _)| UnitId(*i)).collect();
    assert_eq!(ids.len(), 4);
    let mut e = l.engine;
    e.run_until(Tick(100 * 600));
    for &id in &ids {
        let u = e.unit(id).unwrap();
        assert!(matches!(u.task, Task::Grounded { .. }) && u.spd == 0.0, "{u:?}");
    }
    let r1 = e.unit(ids[0]).unwrap().clone();
    e.submit(Command::Goto { unit: ids[0], lat: r1.lat + 0.5_f64.to_radians(), lon: r1.lon - 1.0_f64.to_radians(), speed: 250.0 });
    e.run_until(Tick(100 * 1500));
    let u = e.unit(ids[0]).unwrap();
    assert!(u.alt > 1000.0 && !matches!(u.task, Task::Grounded { .. }), "{u:?}");
    // The others still wait.
    assert!(matches!(e.unit(ids[1]).unwrap().task, Task::Grounded { .. }));
}
