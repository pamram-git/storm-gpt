//! Requirement F-30 (lot V0d): mine laying, mine clearance and convoy missions in the scenario file
//! (`[[mission]]` kinds "minage", "deminage", "convoi"), on the reconstructed base.

use storm_core::engine::missions::MissionKind;
use storm_core::engine::UnitId;
use storm_core::math::DEG;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const HEAD: &str = r#"
[scenario]
name = "naval missions"
start = "2027-06-15T10:00:00Z"
seed = 3
[[unit]]
name = "Hunter"
platform = "dbs:surface:alexandrit"
side = "red"
lat = 55.0
lon = 18.0
[[unit]]
name = "Lander"
platform = "dbs:surface:ropucha"
side = "red"
lat = 55.0
lon = 18.1
[[unit]]
name = "Escort"
platform = "dbs:surface:steregushchiy"
side = "red"
lat = 55.0
lon = 18.2
"#;

const MISSIONS: &str = r#"
[[mission]]
side = "red"
name = "Field"
kind = "minage"
zone = { lat = 55.1, lon = 18.0, radius_km = 1.5 }
count = 12
spacing_m = 300
[[mission]]
side = "red"
name = "Lane"
kind = "deminage"
channel = [[54.9, 18.0], [55.1, 18.0]]
channel_width_m = 800
sweep = true
units = ["Hunter"]
[[mission]]
side = "red"
name = "Run"
kind = "convoi"
start = { lat = 55.0, lon = 18.15 }
destination = { lat = 55.4, lon = 18.15 }
route = [[55.2, 18.3]]
speed_kt = 12
loss_pct = 34
units = ["Lander", "Escort"]
escorts = ["Escort"]
"#;

#[test]
fn naval_missions_are_read_with_their_keys_and_round_trip() {
    let text = format!("{HEAD}{MISSIONS}");
    let f = storm_scenario::file::parse(&text).unwrap();
    let back = storm_scenario::file::to_toml(&f).unwrap();
    assert!(back.contains("kind = \"convoi\"") && back.contains("escorts = [\"Escort\"]") && back.contains("channel_width_m = 800"), "{back}");
    let l = storm_scenario::file::load(&text, &base()).expect("loads");
    let e = l.engine;
    let ms: Vec<_> = e.missions().values().collect();
    assert_eq!(ms.len(), 3);
    assert!(matches!(ms[0].kind, MissionKind::MineLay { count: 12, spacing, .. } if spacing == 300.0));
    // The channel is searched as a polygon (its two edges), the zone its enclosing circle.
    assert!(matches!(ms[1].kind, MissionKind::MineClear { sweep: true, zone } if zone.radius > 10_000.0 && zone.radius < 12_000.0));
    assert_eq!(e.shapes().missions[&ms[1].id].len(), 4);
    let MissionKind::Convoy { from, to, speed, loss_pct } = ms[2].kind else { panic!("{:?}", ms[2].kind) };
    assert!((from.0 - 55.0 * DEG).abs() < 1e-12 && (to.0 - 55.4 * DEG).abs() < 1e-12 && (speed - 12.0 * 1852.0 / 3600.0).abs() < 1e-9 && loss_pct == 34);
    assert_eq!(e.convoy_route(ms[2].id).len(), 3);
    let esc = UnitId(*l.names.iter().find(|(_, n)| n.as_str() == "Escort").expect("named").0);
    assert!(e.nav_missions().escorts[&ms[2].id].contains(&esc));
}

#[test]
fn naval_missions_with_missing_or_foreign_keys_are_refused() {
    let bad = |m: &str, what: &str| {
        let text = format!("{HEAD}[[mission]]\nside = \"red\"\nname = \"X\"\n{m}");
        let err = storm_scenario::file::load(&text, &base()).err().unwrap_or_else(|| panic!("accepted: {m}"));
        assert!(err.contains(what), "{err}");
    };
    bad("kind = \"minage\"\nzone = { lat = 55.1, lon = 18.0, radius_km = 1 }\n", "count needed");
    bad("kind = \"minage\"\nzone = { lat = 55.1, lon = 18.0, radius_km = 1 }\ncount = 5\nspacing_m = 10\n", "spacing_m");
    bad("kind = \"deminage\"\nzone = { lat = 55.1, lon = 18.0, radius_km = 1 }\nchannel = [[55.0, 18.0], [55.1, 18.0]]\nchannel_width_m = 500\n", "not both");
    bad("kind = \"convoi\"\nstart = { lat = 55.0, lon = 18.0 }\n", "destination needed");
    bad("kind = \"convoi\"\nstart = { lat = 55.0, lon = 18.0 }\ndestination = { lat = 55.2, lon = 18.0 }\ncount = 3\n", "keys of another kind");
    bad("kind = \"convoi\"\nstart = { lat = 55.0, lon = 18.0 }\ndestination = { lat = 55.2, lon = 18.0 }\nunits = [\"Lander\"]\nescorts = [\"Escort\"]\n", "is not a unit of the mission");
}
