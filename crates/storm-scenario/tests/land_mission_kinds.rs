//! Requirement F-31 (lot V0d): screen and fire-support missions in the scenario file
//! (`[[mission]]` kinds "couverture" and "soutien"), on the reconstructed base.

use storm_core::engine::missions::MissionKind;
use storm_core::math::DEG;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const HEAD: &str = r#"
[scenario]
name = "land missions"
start = "2027-06-15T10:00:00Z"
seed = 3
[[unit]]
name = "Tank 1"
platform = "dbs:ground:leopard-2a6"
side = "blue"
lat = 54.30
lon = 22.30
[[unit]]
name = "Tank 2"
platform = "dbs:ground:leopard-2a6"
side = "blue"
lat = 54.30
lon = 22.32
[[unit]]
name = "Gun"
platform = "dbs:ground:k9"
side = "blue"
lat = 54.20
lon = 22.30
[[mission]]
side = "blue"
name = "Hold"
kind = "defense"
zone = { lat = 54.31, lon = 22.30, radius_km = 3 }
units = ["Tank 1"]
"#;

fn with(extra: &str) -> String { format!("{HEAD}{extra}") }

const GOOD: &str = r#"
[[mission]]
side = "blue"
name = "Screen"
kind = "couverture"
ligne = [[54.40, 22.15], [54.40, 22.45]]
fallback = { lat = 54.33, lon = 22.30 }
profondeur_m = 3000
rapport = 2.5
units = ["Tank 2"]
[[mission]]
side = "blue"
name = "Fires"
kind = "soutien"
supported = "Hold"
units = ["Gun"]
"#;

#[test]
fn a_screen_and_a_fire_support_reach_the_engine() {
    let b = base();
    let l = load(&with(GOOD), &b).unwrap();
    let ms = l.engine.missions();
    let screen = ms.values().find(|m| m.name == "Screen").expect("screen");
    let MissionKind::Screen { a, b: end, fallback, depth, ratio } = screen.kind else { panic!("{:?}", screen.kind) };
    assert!((a.0 - 54.40 * DEG).abs() < 1e-12 && (end.1 - 22.45 * DEG).abs() < 1e-12 && (fallback.0 - 54.33 * DEG).abs() < 1e-12);
    assert_eq!((depth, ratio), (3000.0, 2.5));
    let hold = ms.values().find(|m| m.name == "Hold").unwrap().id;
    let fires = ms.values().find(|m| m.name == "Fires").expect("support");
    assert_eq!(fires.kind, MissionKind::Support { mission: hold });
    // English names and defaults.
    let en = GOOD.replace("\"couverture\"", "\"screen\"").replace("\"soutien\"", "\"support\"").replace("profondeur_m = 3000\nrapport = 2.5\n", "");
    let l = load(&with(&en), &b).unwrap();
    let s = l.engine.missions().values().find(|m| m.name == "Screen").unwrap().kind;
    assert!(matches!(s, MissionKind::Screen { depth, ratio, .. } if depth == 2000.0 && ratio == 3.0), "{s:?}");
}

#[test]
fn bad_screens_and_fire_supports_are_refused_with_a_message() {
    let b = base();
    let err = |extra: &str| load(&with(extra), &b).err().expect("refused");
    let screen = |body: &str| format!("[[mission]]\nside = \"blue\"\nname = \"S\"\nkind = \"couverture\"\n{body}");
    assert!(err(&screen("fallback = { lat = 54.33, lon = 22.30 }\n")).contains("line needs 2 points"));
    assert!(err(&screen("line = [[54.40, 22.15], [54.40, 22.45]]\n")).contains("fallback needed"));
    assert!(err(&screen("line = [[54.40, 22.15], [54.40, 22.45]]\nfallback = { lat = 54.33, lon = 22.30 }\nzone = { lat = 54.4, lon = 22.3, radius_km = 2 }\n")).contains("not a zone"));
    assert!(err(&screen("line = [[54.40, 22.15], [54.40, 22.45]]\nfallback = { lat = 54.33, lon = 22.30 }\nratio = 0\n")).contains("ratio"));
    assert!(err(&screen("line = [[54.40, 22.15], [54.40, 22.15001]]\nfallback = { lat = 54.33, lon = 22.30 }\n")).contains("line of"));
    let support = |body: &str| format!("[[mission]]\nside = \"blue\"\nname = \"F\"\nkind = \"soutien\"\n{body}");
    assert!(err(&support("units = [\"Gun\"]\n")).contains("supported needed"));
    assert!(err(&support("supported = \"Nowhere\"\n")).contains("earlier mission"));
    assert!(err(&support("supported = \"Hold\"\nunits = [\"Tank 2\"]\n")).contains("no field or rocket artillery"));
    assert!(err(&support("supported = \"Hold\"\nzone = { lat = 54.4, lon = 22.3, radius_km = 2 }\n")).contains("has no zone"));
    // Keys of these kinds on another one.
    assert!(err("[[mission]]\nside = \"blue\"\nname = \"D\"\nkind = \"defense\"\nzone = { lat = 54.4, lon = 22.3, radius_km = 2 }\nratio = 2\n").contains("for a screen"));
    assert!(err("[[mission]]\nside = \"blue\"\nname = \"D\"\nkind = \"defense\"\nzone = { lat = 54.4, lon = 22.3, radius_km = 2 }\nsupported = \"Hold\"\n").contains("for a fire support"));
}
