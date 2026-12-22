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

#[test]
fn standoff_transit_advances_departure_and_the_aircraft_returns() {
    use storm_core::engine::{Task, weapons::Event};
    use storm_core::time::Tick;
    let b = base();
    let scheduled = |s: &str| {
        let mut e = load(s, &b).unwrap().engine;
        e.run_until(Tick(200));
        let mid = *e.missions().keys().next().unwrap();
        let flight = e.strike_schedule(mid).unwrap().flights.remove(0);
        (e, flight.depart.unwrap().0)
    };
    let (mut e, early) = scheduled(CASE);
    let (_, late) = scheduled(&CASE.replace("transit_min = 5", "transit_min = 0"));
    assert_eq!(late - early, 5 * 6000);
    e.run_until(Tick(12 * 6000));
    let shots: Vec<_> = e.engagements().iter().filter_map(|ev| match ev {
        Event::Launch { shooter, t, .. } => Some((*shooter, t.seconds())), _ => None,
    }).collect();
    assert_eq!(shots.len(), 1, "{:?}", e.decisions());
    let (id, t) = shots[0];
    assert!((600.0..610.0).contains(&t), "released at {t}");
    assert!(matches!(e.unit(id).unwrap().task, Task::ReturnToBase | Task::Grounded { .. }));
}

#[test]
fn standoff_group_time_takes_precedence() {
    use storm_core::time::Tick;
    let case = format!("{CASE}\ncoord = \"alpha\"\n[[coord_group]]\nside = \"blue\"\nname = \"alpha\"\ntot_min = 20\n");
    let mut e = load(&case, &base()).unwrap().engine;
    e.run_until(Tick(200));
    let mid = *e.missions().keys().next().unwrap();
    assert_eq!(e.strike_schedule(mid).unwrap().flights[0].arrive, Some(Tick(20 * 6000)));
    e.run_until(Tick(17 * 6000));
    let t = e.engagements().iter().find_map(|ev| match ev {
        storm_core::engine::weapons::Event::Launch { t, .. } => Some(t.seconds()), _ => None,
    }).expect("group release");
    assert!((900.0..910.0).contains(&t), "group released at {t}");
}
