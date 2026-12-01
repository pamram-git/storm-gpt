//! Lot ED3 bis (P, 01/12/2026): routes followed by any unit, once or in a loop, and objectives and
//! missions with a polygon zone. Played on the reconstructed base shipped with the application.

use storm_core::engine::missions::Status;
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const ROUTE: &str = r#"
[scenario]
name = "shapes"
start = "2027-06-15T10:00:00Z"
seed = 3
[[route]]
name = "Corridor"
points = [[55.00, 17.30], [55.10, 17.45], [55.05, 17.60]]
"#;

fn run(text: &str, minutes: f64) -> storm_core::engine::Engine {
    let l = storm_scenario::file::load(text, &base()).expect("loads");
    let mut e = l.engine;
    e.run_until(Tick((minutes * 6000.0) as u64));
    e
}

/// A frigate takes the corridor once and stops at its last point.
#[test]
fn ship_follows_a_corridor_once() {
    let text = format!("{ROUTE}[[unit]]\nname = \"F\"\nplatform = \"dbs:surface:fremm-aquitaine\"\nside = \"blue\"\nlat = 54.95\nlon = 17.20\nroute = \"Corridor\"\nspeed_kt = 25\n");
    let e = run(&text, 120.0);
    let u = e.units()[0];
    let d = storm_core::engine::motion::distance(u.lat, u.lon, 55.05 * storm_core::math::DEG, 17.60 * storm_core::math::DEG);
    assert!(d < 2_000.0, "{d} m from the last point, {:?}", u.task);
    assert!(e.shapes().itineraries.is_empty(), "the itinerary ends");
}

/// The same frigate on patrol keeps going round; a Stop order ends the patrol.
#[test]
fn ship_patrols_a_route_until_ordered() {
    let text = format!("{ROUTE}[[unit]]\nname = \"F\"\nplatform = \"dbs:surface:fremm-aquitaine\"\nside = \"blue\"\nlat = 54.95\nlon = 17.20\npatrol = \"Corridor\"\nspeed_kt = 25\n");
    let mut e = run(&text, 120.0);
    assert_eq!(e.shapes().itineraries.len(), 1, "still patrolling");
    let id = e.units()[0].id;
    e.submit(storm_core::engine::Command::Stop { unit: id });
    e.run_until(Tick(e.tick().0 + 200));
    assert!(e.shapes().itineraries.is_empty(), "stopped");
}

/// A polygon objective is judged on the polygon: a point of its enclosing circle outside the
/// polygon does not count.
#[test]
fn polygon_objective() {
    let text = r#"
[scenario]
name = "poly"
start = "2027-06-15T10:00:00Z"
seed = 3
[[unit]]
name = "T"
platform = "dbs:ground:t-90m"
side = "red"
lat = 54.62
lon = 20.62
[[objective]]
side = "blue"
name = "Triangle"
kind = "tenir"
zone = { polygon = [[54.5, 20.5], [54.5, 20.7], [54.62, 20.5]] }
"#;
    let e = run(text, 0.1);
    let o = e.objectives()[0].clone();
    // The tank stands in the enclosing circle but outside the triangle: the zone is held.
    assert_eq!(e.objective_status(&o), Status::Achieved);
    let inside = text.replace("lat = 54.62\nlon = 20.62", "lat = 54.53\nlon = 20.55");
    let e = run(&inside, 0.1);
    let o = e.objectives()[0].clone();
    assert_eq!(e.objective_status(&o), Status::Failed);
}

/// A tank and a submarine follow the corridor too (any platform).
#[test]
fn tank_and_submarine_follow_a_route() {
    for (key, extra) in [("dbs:ground:leopard-2a4", ""), ("dbs:subsurface:triomphant", "depth_m = 50\n")] {
        let text = format!("{ROUTE}[[unit]]\nname = \"U\"\nplatform = \"{key}\"\nside = \"blue\"\nlat = 55.00\nlon = 17.28\nroute = \"Corridor\"\n{extra}");
        let e = run(&text, 240.0);
        let u = e.units()[0];
        let d = storm_core::engine::motion::distance(u.lat, u.lon, 55.05 * storm_core::math::DEG, 17.60 * storm_core::math::DEG);
        assert!(d < 2_000.0, "{key}: {d} m from the last point, {:?}", u.task);
    }
}

/// An itinerary survives a save: resuming gives the same future.
#[test]
fn itinerary_is_saved() {
    let text = format!("{ROUTE}[[unit]]\nname = \"F\"\nplatform = \"dbs:surface:fremm-aquitaine\"\nside = \"blue\"\nlat = 54.95\nlon = 17.20\npatrol = \"Corridor\"\n");
    let mut a = run(&text, 20.0);
    let snap = storm_core::engine::save::Snapshot::from_bytes(&a.snapshot().to_bytes()).expect("reads");
    let mut b = storm_core::engine::Engine::from_snapshot(&snap).expect("restores");
    assert_eq!(b.shapes().itineraries.len(), 1);
    a.run_until(Tick(a.tick().0 + 60_000));
    b.run_until(Tick(b.tick().0 + 60_000));
    assert_eq!(a.fingerprint(), b.fingerprint());
}
