//! A fictional strike with a player-defined release circle.
use storm_scenario::file::load;
const CASE: &str = r#"
[scenario]
name = "Circle"
start = "2027-06-15T12:00:00Z"
seed = 3

[[base]]
name = "Home"
lat = 0.0
lon = 0.0
elevation_m = 5

[[unit]]
name = "Blue"
platform = "dbs:aircraft:eurofighter-typhoon"
side = "blue"
base = "Home"
nation = "GB"
alt_m = 6000
stores = [{weapon = "dbs:munition:storm-shadow", count = 1}]

[[unit]]
name = "Site"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 1.0
lon = 0.0

[[planned_target]]
side = "blue"
units = ["Site"]

[[mission]]
name = "Circle"
side = "blue"
kind = "frappe"
domains = ["terre"]
zone = {lat = 1.0, lon = 0.0, radius_km = 3}
units = ["Blue"]
alt = 6000
standoff = true
release_distance_km = 65
release_policy = "strict"
munition_transit_min = 5
tot_min = 15
"#;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap()
}

#[test]
fn standoff_accepts_only_complete_strict_orders() {
    let b = base();
    let l = load(CASE, &b).unwrap();
    let bytes = l.engine.snapshot().to_bytes();
    let image = storm_core::engine::save::Snapshot::from_bytes(&bytes).unwrap();
    let restored = storm_core::engine::Engine::from_snapshot(&image).unwrap();
    assert_eq!(restored.snapshot().to_bytes(), bytes);
    for (old, new) in [("strict", "hold"), ("= 65", "= -1"), ("= 65", "= nan"), ("= true", "= false"), ("min = 5", "min = -2")] {
        assert!(load(&CASE.replace(old, new), &b).is_err(), "{new}");
    }
}
