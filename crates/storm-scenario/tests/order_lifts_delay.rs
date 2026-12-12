//! Point 25.9 (mission « CAP-3 », 12/12/2026): aircraft held on the ground by a scenario delay
//! (here `delay_min` of the unit, as the « Lightning Trieste » of `test-ia-25-9`) are scrambled
//! when the player assigns them to a mission: ready within 10 min at most (`SCRAMBLE_S`, `Engine::assign`,
//! « an aircraft held on the ground scrambles »), not at the end of the delay. Without an order
//! the delay still holds them.

use storm_core::engine::{Command, Motion, Task};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const SCENARIO: &str = r#"
[scenario]
name = "order lifts delay"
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
alt_m = 8000
patrol = "CAP QE"
delay_min = 120

[[route]]
name = "CAP QE"
points = [[56.45, 18.80], [56.15, 18.80]]

[[mission]]
side = "blue"
name = "CAP"
kind = "patrouille-aerienne"
units = []
zone = { lat = 56.3, lon = 18.8, radius_km = 40 }
alt = 9000
"#;

const MIN: u64 = 100 * 60;

fn airborne(e: &storm_core::engine::Engine) -> usize {
    e.units().iter().filter(|u| matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. })).count()
}

#[test]
fn a_player_assignment_lifts_the_scenario_delay() {
    let b = base();
    // Without an order: the delayed mission keeps both aircraft on the deck.
    let mut e = storm_scenario::file::load(SCENARIO, &b).expect("scenario").engine;
    e.run_until(Tick(40 * MIN));
    assert_eq!(airborne(&e), 0, "held by the 120 min delay");
    // The player assigns them at 5 min: ready by 15 min, in the air well before 40 min.
    let mut e = storm_scenario::file::load(SCENARIO, &b).expect("scenario").engine;
    e.run_until(Tick(5 * MIN));
    let cap = *e.missions().iter().find(|(_, m)| m.name == "CAP").expect("mission CAP").0;
    let ids: Vec<_> = e.units().iter().filter(|u| matches!(u.motion, Motion::Air(_))).map(|u| u.id).collect();
    for id in ids { e.submit(Command::AssignMission { unit: id, mission: cap }); }
    e.run_until(Tick(40 * MIN));
    assert_eq!(airborne(&e), 2, "both F-35B in the air after the player's order");
}
