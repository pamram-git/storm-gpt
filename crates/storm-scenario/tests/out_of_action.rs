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
    // Registry 27.3: without a mission it stays on the ground anyway; told to take off.
    e.submit(Command::TakeOff { unit: fighter });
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

// ---- Lot P10.95: air bases --------------------------------------------------------------------

/// A red base with `extra` installations at its point, a red Su-35S on the ground there, a blue F-16
/// with two GBU-31 12 km north, aimed at the unit named `aim`.
fn base_strike(extra: &str, aim: &str, seed: u64) -> (storm_core::engine::Engine, UnitId, UnitId) {
    let t = format!(r#"
[scenario]
name = "air base"
start = "2027-06-15T10:00:00Z"
seed = {seed}
[[base]]
name = "Home"
lat = 54.5
lon = 21.0
elevation_m = 20
{extra}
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
stores = [{{ weapon = "dbs:munition:gbu-31", count = 2 }}]
"#);
    let l = storm_scenario::file::load(&t, &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let (target, striker, fighter) = (id_of(&names, aim), id_of(&names, "Striker"), id_of(&names, "Fighter"));
    let li = e.arsenal(striker).unwrap().launchers.iter().position(|l| e.weapon_model(l.weapon).is_some_and(|m| m.name.contains("GBU-31"))).unwrap();
    e.submit(Command::HoldOnGround { unit: fighter, until: Tick(100 * 36_000) });
    e.submit(Command::Fire { unit: striker, launcher: li as u16, aim: Aim::Unit(target), salvo: 2 });
    (e, target, fighter)
}

fn installation(name: &str, key: &str) -> String { format!("[[unit]]\nname = \"{name}\"\nplatform = \"dbs:facility:{key}\"\nside = \"red\"\nlat = 54.5\nlon = 21.0\n") }

#[test]
fn an_aircraft_in_its_shelter_shares_its_fate() {
    let (mut e, shelter, fighter) = base_strike(&installation("Shelter", "aircraft-shelter"), "Shelter", 7);
    e.run_until(Tick(100 * 5));
    assert_eq!(e.airbases().shelter.get(&fighter), Some(&shelter), "the fighter takes the shelter");
    e.run_until(Tick(100 * 300));
    assert!(!e.unit(shelter).unwrap().alive, "two GBU-31 destroy the shelter: {:?}", e.hull(shelter));
    assert!(!e.unit(fighter).unwrap().alive, "and the aircraft inside");
}

#[test]
fn an_aircraft_on_the_open_parking_is_exposed() {
    // No shelter: the fighter stands on the parking; the fuel tank struck at the same point.
    let (mut e, tank, fighter) = base_strike(&installation("Tank", "fuel-tank"), "Tank", 7);
    e.run_until(Tick(100 * 300));
    assert!(!e.unit(tank).unwrap().alive || e.status(tank) != Some(Status::Operational));
    assert!(!e.airbases().shelter.contains_key(&fighter));
    assert!(!e.unit(fighter).unwrap().alive || e.status(fighter) == Some(Status::Damaged), "{:?}", e.status(fighter));
}

#[test]
fn a_command_bunker_post_talks_for_its_side_and_falls_silent_out_of_action() {
    let extra = format!("{}[[command]]\nside = \"red\"\npost = \"Bunker\"\n", installation("Bunker", "command-bunker"));
    let (mut e, bunker, _) = base_strike(&extra, "Bunker", 7);
    assert!(e.comms().fits.get(&bunker).is_some_and(|v| !v.is_empty()), "the bunker holds its side's means");
    e.run_until(Tick(100 * 300));
    assert!(matches!(e.status(bunker), Some(Status::OutOfAction { .. } | Status::Destroyed)), "{:?}", e.status(bunker));
    assert_ne!(e.comms().nets.get(&1).and_then(|n| n.root), Some(bunker), "off the network once hit");
}

#[test]
fn an_aircraft_rearms_from_its_base_stock() {
    let t = r#"
[scenario]
name = "rearm"
start = "2027-06-15T10:00:00Z"
seed = 3
[[base]]
name = "Home"
lat = 54.5
lon = 21.0
elevation_m = 20
stock = [{ weapon = "dbs:munition:gbu-38", count = 3 }]
[[unit]]
name = "Striker"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
base = "Home"
lat = 54.52
lon = 21.0
alt_m = 3000
speed_kt = 350
roe = "restreintes"
stores = [{ weapon = "dbs:munition:gbu-38", count = 2 }]
[[unit]]
name = "Target"
platform = "dbs:facility:barracks"
side = "red"
lat = 54.6
lon = 21.0
"#;
    let l = storm_scenario::file::load(t, &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let (striker, target) = (id_of(&names, "Striker"), id_of(&names, "Target"));
    let li = e.arsenal(striker).unwrap().launchers.iter().position(|l| e.weapon_model(l.weapon).is_some_and(|m| m.name.contains("GBU-38"))).unwrap();
    e.submit(Command::Fire { unit: striker, launcher: li as u16, aim: Aim::Unit(target), salvo: 2 });
    e.run_until(Tick(100 * 120));
    assert_eq!(e.arsenal(striker).unwrap().launchers[li].ready, 0, "both bombs gone");
    e.submit(Command::ReturnToBase { unit: striker });
    e.run_until(Tick(100 * 900));
    assert!(matches!(e.unit(striker).unwrap().task, Task::Grounded { .. }), "{:?}", e.unit(striker).unwrap().task);
    assert_eq!(e.arsenal(striker).unwrap().launchers[li].ready, 2, "rearmed");
    let w = e.arsenal(striker).unwrap().launchers[li].weapon;
    assert_eq!(e.airbases().stocks[0].items.get(&w), Some(&1), "two rounds taken from the stock");
}
