//! Flight plans of the air missions (point 7.12): waypoints given by the scenario, checked and
//! round-tripped, flown by the aircraft.

use storm_core::engine::flightplan::WpKind;
use storm_core::engine::{Engine, UnitId};
use storm_core::math::DEG;
use storm_core::time::Tick;
use storm_scenario::file::{load, parse, to_toml};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const TEXT: &str = "[scenario]\nname = \"plans\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 3\n\n\
    [[base]]\nname = \"Khrabrovo\"\nlat = 54.89\nlon = 20.59\nelevation_m = 50\n\n\
    [[unit]]\nname = \"F1\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nbase = \"Khrabrovo\"\n\n\
    [[unit]]\nname = \"C1\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nbase = \"Khrabrovo\"\n\n\
    [[mission]]\nside = \"blue\"\nname = \"Strike\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.6, lon = 20.6, radius_km = 5 }\nunits = [\"F1\"]\nalt = 3000\n\
    waypoints = [{ lat = 55.2, lon = 21.4, alt_m = 500, speed_kt = 420 }, { lat = 55.5, lon = 21.0, kind = \"ip\" }, { lat = 55.7, lon = 20.0, kind = \"egress\" }]\n\n\
    [[mission]]\nside = \"blue\"\nname = \"Cap\"\nkind = \"patrouille-aerienne\"\nzone = { lat = 55.3, lon = 19.8, radius_km = 30 }\nunits = [\"C1\"]\nalt = 6000\n\
    waypoints = [{ lat = 55.2, lon = 19.6, kind = \"hippodrome\" }, { lat = 55.4, lon = 19.6, kind = \"station\" }, { lat = 55.4, lon = 20.0, kind = \"station\", speed_kt = 300 }]\n";

fn mission(e: &Engine, name: &str) -> u32 { *e.missions().iter().find(|(_, m)| m.name == name).unwrap().0 }

#[test]
fn scenario_waypoints_make_the_flight_plan_and_round_trip() {
    let once = to_toml(&parse(TEXT).unwrap()).unwrap();
    assert_eq!(to_toml(&parse(&once).unwrap()).unwrap(), once);
    assert!(once.contains("waypoints"), "{once}");
    let l = load(&once, &base()).unwrap();
    let mut e = l.engine;
    let (s, c) = (mission(&e, "Strike"), mission(&e, "Cap"));
    let p = e.custom_flight_plan(s).expect("custom plan").clone();
    assert_eq!(p.wps.iter().map(|w| w.kind).collect::<Vec<_>>(), vec![WpKind::Transit, WpKind::Initial, WpKind::Target, WpKind::Egress]);
    assert_eq!(p.wps[0].alt, Some(500.0));
    assert!((p.wps[0].speed - 420.0 * 1852.0 / 3600.0).abs() < 1e-9);
    assert_eq!(p.wps[1].alt, Some(3000.0), "the mission's altitude by default");
    assert!((p.wps[2].lat - 55.6 * DEG).abs() < 1e-12, "the target is the centre of the zone");
    let q = e.custom_flight_plan(c).unwrap();
    assert_eq!(q.stations().len(), 3);
    assert!((q.wps[2].speed - 300.0 * 1852.0 / 3600.0).abs() < 1e-9);
    // The strike aircraft goes by its low transit point.
    let f1 = UnitId(*l.names.iter().find(|(_, n)| n.as_str() == "F1").unwrap().0);
    let mut best = f64::INFINITY;
    for s in 1..2400 {
        e.run_until(Tick(s * 100));
        let u = e.unit(f1).unwrap();
        best = best.min(storm_core::engine::motion::distance(u.lat, u.lon, 55.2 * DEG, 21.4 * DEG));
    }
    assert!(best < 4000.0, "{best}");
}

#[test]
fn scenario_waypoints_are_checked() {
    let err = |t: String| load(&t, &base()).err().unwrap_or_default();
    assert!(err(TEXT.replace("kind = \"hippodrome\"", "kind = \"loop\"")).contains("unknown waypoint kind"));
    assert!(err(TEXT.replace("{ lat = 55.5, lon = 21.0, kind = \"ip\" }", "{ lat = 55.5, lon = 21.0, kind = \"station\" }")).contains("station points are for"));
    assert!(err(TEXT.replace("{ lat = 55.7, lon = 20.0, kind = \"egress\" }]", "{ lat = 55.7, lon = 20.0, kind = \"egress\" }, { lat = 55.0, lon = 20.0 }]")).contains("transit points come before"));
    assert!(err(TEXT.replace("kind = \"ip\" }", "kind = \"ip\", foo = 1 }")).contains("unknown field"));
}
