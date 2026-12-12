//! Registry 25.9b: aircraft on a flight deck given a scenario `[[mission]]` (here an air patrol)
//! launch, as they do from a land base; they used to wait on the deck for ever.

use storm_core::engine::{Motion, Task};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const SCENARIO: &str = r#"
[scenario]
name = "deck mission"
start = "2027-07-10T10:00:00Z"

[[unit]]
name = "QE"
platform = "dbs:surface:queen-elizabeth"
side = "blue"
lat = 56.55
lon = 17.10

[[unit]]
name = "L"
platform = "dbs:aircraft:f-35b"
side = "blue"
count = 2
ship = "QE"

[[mission]]
side = "blue"
name = "CAP"
kind = "patrouille-aerienne"
units = ["L 1", "L 2"]
zone = { lat = 56.3, lon = 18.8, radius_km = 40 }
alt = 9000
"#;

#[test]
fn aircraft_of_a_scenario_mission_launch_from_their_deck() {
    let b = base();
    let l = storm_scenario::file::load(SCENARIO, &b).expect("scenario");
    let mut e = l.engine;
    e.run_until(Tick(100 * 30 * 60));
    let airborne = e.units().iter().filter(|u| matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. })).count();
    assert_eq!(airborne, 2, "both F-35B in the air after 30 min");
}
