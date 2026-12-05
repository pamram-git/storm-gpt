//! Lot M22, point 25.3: channels through the minefields of a scenario (`[[mine_channel]]`), on the
//! reconstructed base shipped with the application.

use storm_core::math::DEG;
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// 30 m of water everywhere (the scenario tests carry no ocean data).
struct ShallowSea;
impl storm_core::acoustic::OceanEnv for ShallowSea {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (30.0, 1450.0)] }
    fn identity(&self) -> u64 { 30 }
}

const FIELD: &str = r#"
[scenario]
name = "channel"
start = "2027-06-15T10:00:00Z"
seed = 3
[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 55.05
lon = 18.0
radius_km = 1
count = 60
"#;

const CHANNEL: &str = r#"
[[mine_channel]]
side = "red"
points = [[54.9, 18.0], [55.2, 18.0]]
width_m = 400
known_by = ["blue"]
"#;

fn run(text: &str) -> storm_core::engine::Engine {
    let l = storm_scenario::file::load(text, &base()).expect("loads");
    let mut e = l.engine;
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    e.run_until(Tick(300));
    e
}

#[test]
fn a_scenario_channel_is_read_kept_clear_and_round_trips() {
    let text = format!("{FIELD}{CHANNEL}");
    let f = storm_scenario::file::parse(&text).unwrap();
    assert_eq!(f.mine_channel.len(), 1);
    let back = storm_scenario::file::to_toml(&f).unwrap();
    assert!(back.contains("[[mine_channel]]") && back.contains("known_by = [\"blue\"]"), "{back}");
    let e = run(&text);
    let ch = e.mine_channels().clone();
    assert_eq!(ch.0.len(), 1);
    assert_eq!(ch.0[0].known, 0b11, "red lays it, blue knows it");
    assert!((ch.0[0].points[1].0 - 55.2 * DEG).abs() < 1e-12 && ch.0[0].width == 400.0);
    let mines = &e.naval_ops().mines;
    assert!(mines.len() >= 50, "{}", mines.len());
    assert!(mines.values().all(|m| !ch.in_lane(1, m.lat, m.lon)), "the channel stays clear");
    // Without the channel nothing is written, and the field fills the meridian.
    let plain = storm_scenario::file::parse(FIELD).unwrap();
    assert!(!storm_scenario::file::to_toml(&plain).unwrap().contains("mine_channel"));
    let p = run(FIELD);
    assert!(p.mine_channels().0.is_empty());
    assert!(p.naval_ops().mines.values().any(|m| ch.in_lane(1, m.lat, m.lon)));
}

#[test]
fn a_bad_channel_is_refused() {
    let bad = |c: &str| storm_scenario::file::load(&format!("{FIELD}{c}"), &base()).err().unwrap_or_default();
    assert!(bad("[[mine_channel]]\nside = \"red\"\npoints = [[54.9, 18.0]]\nwidth_m = 400\n").contains("two points"));
    assert!(bad("[[mine_channel]]\nside = \"red\"\npoints = [[54.9, 18.0], [55.0, 18.0]]\nwidth_m = 20\n").contains("width"));
    assert!(bad("[[mine_channel]]\nside = \"green\"\npoints = [[54.9, 18.0], [55.0, 18.0]]\nwidth_m = 400\n").contains("side"));
}
