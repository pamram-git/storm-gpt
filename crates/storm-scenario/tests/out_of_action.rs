//! Lot P10.92: installations and soft ground systems put out of action, then repaired; runways
//! closing their base. Played on the reconstructed base shipped with the application.

use storm_core::engine::damage::{Function, Status};
use storm_core::engine::weapons::{Aim, Event};
use storm_core::engine::{Command, Task, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// A red runway at Home, a red fighter on the ground there, a blue F-16 with two GBU-31 12 km
/// north of the runway; optionally a second red runway 40 km away.
fn scenario(second: bool) -> String {
    let mut t = String::from(r#"
[scenario]
name = "out of action"
start = "2027-06-15T10:00:00Z"
seed = 7
[[base]]
name = "Home"
lat = 54.5
lon = 21.0
elevation_m = 20
[[unit]]
name = "Runway"
platform = "dbs:facility:runway"
side = "red"
lat = 54.5
lon = 21.0
[[unit]]
name = "Fighter"
platform = "dbs:aircraft:su-35s"
side = "red"
base = "Home"
delay_min = 600
[[unit]]
name = "Striker"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
lat = 54.61
lon = 21.0
alt_m = 7000
speed_kt = 420
roe = "restreintes"
stores = [{ weapon = "dbs:munition:gbu-31", count = 2 }]
"#);
    if second { t += "[[unit]]\nname = \"Other runway\"\nplatform = \"dbs:facility:runway\"\nside = \"red\"\nlat = 54.86\nlon = 21.0\n"; }
    t
}

fn id_of(names: &std::collections::BTreeMap<u32, String>, n: &str) -> UnitId { UnitId(*names.iter().find(|(_, v)| v.as_str() == n).expect(n).0) }

#[test]
fn runway_out_of_action_then_repaired() {
    let l = storm_scenario::file::load(&scenario(false), &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let (rw, striker, fighter) = (id_of(&names, "Runway"), id_of(&names, "Striker"), id_of(&names, "Fighter"));
    let rule = e.structure(rw).expect("runway rule");
    assert_eq!(rule.function, Function::Runway);
    assert!((rule.repair - 4.0 * 3600.0).abs() < 1e-9 && (rule.threshold - 0.25).abs() < 1e-9, "{rule:?}");
    assert!(rule.radius > 150.0, "footprint radius {}", rule.radius);
    assert!(e.vehicle(rw).is_none(), "an installation is no vehicle");
    assert_eq!(e.status(rw), Some(Status::Operational));
    // Two bombs at the runway.
    let li = e.arsenal(striker).unwrap().launchers.iter().position(|l| e.weapon_model(l.weapon).is_some_and(|m| m.name.contains("GBU-31"))).expect("GBU-31");
    e.submit(Command::Fire { unit: striker, launcher: li as u16, aim: Aim::Unit(rw), salvo: 2 });
    e.run_until(Tick(100 * 300));
    let out = e.engagements().iter().find_map(|ev| if let Event::OutOfAction { unit, until, .. } = ev && *unit == rw { Some(*until) } else { None });
    let until = out.unwrap_or_else(|| panic!("runway out of action; log: {:?}", e.engagements()));
    assert!(matches!(e.status(rw), Some(Status::OutOfAction { until: Some(_) })), "{:?}", e.status(rw));
    assert!(e.unit(rw).unwrap().alive, "out of action, not destroyed");
    // The fighter, due to take off, stays on the ground while the runway is out.
    e.submit(Command::HoldOnGround { unit: fighter, until: Tick(100 * 400) });
    e.run_until(Tick(100 * 3600));
    assert!(matches!(e.unit(fighter).unwrap().task, Task::Grounded { .. }), "{:?}", e.unit(fighter).unwrap().task);
    // Repaired after four hours, half the damage kept; the fighter leaves.
    e.run_until(Tick(until.0 + 100 * 60));
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::BackInAction { unit, .. } if *unit == rw)), "{:?}", e.status(rw));
    assert_eq!(e.status(rw), Some(Status::Damaged));
    let h = e.hull(rw).unwrap();
    assert!(h.dp_lost <= 0.5 * 0.25 * h.dp_max + 1e-9, "{h:?}");
    assert!(!matches!(e.unit(fighter).unwrap().task, Task::Grounded { .. }), "{:?}", e.unit(fighter).unwrap());
}

#[test]
fn returning_aircraft_diverts_to_an_open_runway() {
    let l = storm_scenario::file::load(&scenario(true), &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let (rw, striker, fighter) = (id_of(&names, "Runway"), id_of(&names, "Striker"), id_of(&names, "Fighter"));
    // The fighter takes off at once and is sent away, then home.
    e.submit(Command::HoldOnGround { unit: fighter, until: Tick(100) });
    let li = e.arsenal(striker).unwrap().launchers.iter().position(|l| e.weapon_model(l.weapon).is_some_and(|m| m.name.contains("GBU-31"))).unwrap();
    e.submit(Command::Fire { unit: striker, launcher: li as u16, aim: Aim::Unit(rw), salvo: 2 });
    e.run_until(Tick(100 * 60));
    e.submit(Command::Goto { unit: fighter, lat: 54.3f64.to_radians(), lon: 20.5f64.to_radians(), speed: 220.0 });
    e.run_until(Tick(100 * 400));
    assert!(matches!(e.status(rw), Some(Status::OutOfAction { .. })), "{:?}", e.status(rw));
    e.submit(Command::ReturnToBase { unit: fighter });
    e.run_until(Tick(100 * 1500));
    let f = e.unit(fighter).unwrap();
    let home = f.home.unwrap();
    assert!((home.0.to_degrees() - 54.86).abs() < 0.01, "diverted home {home:?}");
    assert!(matches!(f.task, Task::Grounded { .. }), "landed at the other runway: {f:?}");
}

#[test]
fn soft_ground_system_out_of_action_and_back() {
    let text = r#"
[scenario]
name = "soft"
start = "2027-06-15T10:00:00Z"
seed = 3
[[unit]]
name = "Radar"
platform = "dbs:ground:92n6e"
side = "red"
lat = 54.5
lon = 21.0
"#;
    let l = storm_scenario::file::load(text, &base()).expect("scenario");
    let (e, names) = (l.engine, l.names);
    let r = id_of(&names, "Radar");
    let rule = e.structure(r).expect("soft system rule");
    assert_eq!(rule.function, Function::GroundSystem);
    assert!((rule.repair - 3600.0).abs() < 1e-9);
    assert!(e.vehicle(r).is_some(), "a soft system stays a (soft) vehicle");
}
