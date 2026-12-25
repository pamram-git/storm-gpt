//! Registry 50.6 (P, 24/12/2026, TA-07 bis): a mission whose units join it after its `delay_min`
//! is not « without means » meanwhile; the engine tells when its units are due and how many.

use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const SCENARIO: &str = r#"
[scenario]
name = "mission arrivals"
start = "2027-07-10T10:00:00Z"

[[base]]
name = "Base"
lat = 51.55
lon = 19.18
elevation_m = 180

[[unit]]
name = "Runway"
platform = "dbs:facility:runway"
side = "blue"
lat = 51.55
lon = 19.18

[[unit]]
name = "Hog"
platform = "dbs:aircraft:a-10c"
side = "blue"
count = 2
base = "Base"

[[mission]]
side = "blue"
name = "Appui"
kind = "patrouille-aerienne"
units = ["Hog 1", "Hog 2"]
zone = { lat = 52.0, lon = 20.0, radius_km = 20 }
alt = 4000
delay_min = 45
"#;

const MIN: u64 = 100 * 60;

#[test]
fn a_delayed_mission_tells_when_its_units_arrive() {
    let b = base();
    let mut e = storm_scenario::file::load(SCENARIO, &b).unwrap_or_else(|x| panic!("{x}")).engine;
    e.run_until(Tick(MIN));
    let id = *e.missions().iter().find(|(_, m)| m.name == "Appui").expect("mission").0;
    assert!(e.missions()[&id].legs.is_empty(), "no unit before the delay");
    assert_eq!(e.mission_arrivals(id), Some((Tick(45 * MIN), 2)));
    e.run_until(Tick(46 * MIN));
    assert_eq!(e.mission_arrivals(id), None);
    assert_eq!(e.missions()[&id].legs.len(), 2);
}
