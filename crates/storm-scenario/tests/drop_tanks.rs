//! Registry 46.1: drop tanks chosen in a unit's stores add their fuel to the aircraft's, at the
//! start and at each take-off, and lengthen its flight; the tank costs mass and drag while carried.

use storm_core::engine::{Task, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn scenario(tanks: u32) -> String {
    format!("[scenario]\nname = \"t\"\nstart = \"2027-03-10T09:00:00Z\"\nseed = 1\n[[base]]\nname = \"Ämari\"\nlat = 59.26\nlon = 24.208\nelevation_m = 20\n\
        [[unit]]\nname = \"T\"\nplatform = \"dbs:aircraft:eurofighter-typhoon\"\nside = \"blue\"\nbase = \"Ämari\"\nlat = 59.3\nlon = 24.2\nalt_m = 7600\nspeed_kt = 450\n\
        goto = [55.0, 10.0]\nstores = [{{ weapon = \"dbs:munition:aim-120c\", count = 4 }}, {{ weapon = \"dbs:munition:iris-t\", count = 2 }}{}]\n",
        if tanks > 0 { format!(", {{ weapon = \"dbs:munition:fuel-tank-1000l-eurofighter\", count = {tanks} }}") } else { String::new() })
}

/// Minutes until the aircraft turns home.
fn endurance(tanks: u32) -> (f64, f64) {
    let l = storm_scenario::file::load(&scenario(tanks), &base()).expect("scenario");
    let mut e = l.engine;
    let fuel0 = e.unit(UnitId(1)).unwrap().fuel;
    for m in 1..400u64 {
        e.run_until(Tick(100 * 60 * m));
        if e.unit(UnitId(1)).unwrap().task == Task::ReturnToBase { return (fuel0, m as f64); }
    }
    (fuel0, f64::INFINITY)
}

#[test]
fn drop_tanks_add_fuel_and_endurance() {
    let (f0, t0) = endurance(0);
    let (f2, t2) = endurance(2);
    // Two 1 000 l tanks: 1 600 kg more at the start.
    assert!((f2 - f0 - 1600.0).abs() < 1.0, "{f0} {f2}");
    // Longer flight, but less than in proportion to the fuel (mass and drag of the tanks).
    assert!(t2 > t0 + 10.0 && t2 < t0 * (f2 / f0), "{t0} {t2}");
}
