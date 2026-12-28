//! Registry 55.6 (TA-10, airlift and bases under fire): engine limits found while building the
//! tutorial, each fixed as a game rule. Played on the reconstructed base shipped with the
//! application.

use storm_core::engine::logistics::ShipmentKind;
use storm_core::engine::transport::CarryEvent;
use storm_core::engine::weapons::{Aim, Event};
use storm_core::engine::{Command, Task, UnitId};
use storm_core::time::Tick;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn id_of(names: &std::collections::BTreeMap<u32, String>, n: &str) -> UnitId { UnitId(*names.iter().find(|(_, v)| v.as_str() == n).expect(n).0) }

const MIN: u64 = 6000;

/// Point 1: a transport diverted (its destination's runway out of action) waits at the diversion
/// runway with its cargo, then flies on and delivers once the runway is back in action.
#[test]
fn a_diverted_transport_resumes_its_resupply() {
    let text = r#"
[scenario]
name = "diversion"
start = "2027-06-15T10:00:00Z"
seed = 7
[[base]]
name = "Rear"
lat = 52.3
lon = 21.0
elevation_m = 50
stock = [{ weapon = "dbs:munition:r-77-1", count = 40 }]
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
name = "Other runway"
platform = "dbs:facility:runway"
side = "red"
lat = 54.86
lon = 21.0
[[unit]]
name = "Cargo"
platform = "dbs:aircraft:il-76md"
side = "red"
base = "Rear"
[[route]]
name = "Orbit"
points = [[54.62, 20.9], [54.62, 21.1]]
[[unit]]
name = "Striker"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
lat = 54.61
lon = 21.0
alt_m = 7000
patrol = "Orbit"
roe = "tenues"
stores = [{ weapon = "dbs:munition:gbu-31", count = 2 }]
[[mission]]
side = "red"
name = "LOG"
kind = "ravitaillement"
from = "Rear"
to = "Home"
load = [{ weapon = "dbs:munition:r-77-1", count = 20 }]
units = ["Cargo"]
"#;
    let l = load(text, &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let (rw, striker, cargo) = (id_of(&names, "Runway"), id_of(&names, "Striker"), id_of(&names, "Cargo"));
    // The runway is bombed once the transport is on its way (it lands back once to load at the
    // start, then leaves after its turnaround).
    e.run_until(Tick(52 * MIN));
    assert!(!matches!(e.unit(cargo).unwrap().task, Task::Grounded { .. }) && e.logistics().freight.contains_key(&cargo), "loaded and on its way");
    let li = e.arsenal(striker).unwrap().launchers.iter().position(|l| e.weapon_model(l.weapon).is_some_and(|m| m.name.contains("GBU-31"))).expect("GBU-31");
    e.submit(Command::Fire { unit: striker, launcher: li as u16, aim: Aim::Unit(rw), salvo: 2 });
    e.run_until(Tick(130 * MIN));
    let back = e.engagements().iter().find_map(|ev| if let Event::OutOfAction { unit, until, .. } = ev && *unit == rw { Some(*until) } else { None })
        .unwrap_or_else(|| panic!("runway out of action: {:?}", e.engagements()));
    // Landed at the other runway, cargo aboard, waiting.
    let c = e.unit(cargo).unwrap();
    assert!(matches!(c.task, Task::Grounded { .. }) && (c.lat.to_degrees() - 54.86).abs() < 0.02, "diverted: {c:?}");
    assert!(e.logistics().freight.contains_key(&cargo), "cargo aboard");
    assert!(!e.logistics().journal.iter().any(|s| s.what == ShipmentKind::Delivered), "{:?}", e.logistics().journal);
    // Back in action: it flies on to Home and delivers there.
    e.run_until(Tick(back.0 + 60 * MIN));
    let j = &e.logistics().journal;
    assert!(j.iter().any(|s| s.what == ShipmentKind::Delivered && s.base == "Home" && s.rounds == 20), "{j:?}");
}

/// A400M at Powidz with four US sections aboard and a drop point 40 km off the straight line to
/// Lielvārde. `extra`: more TOML.
fn airdrop(extra: &str) -> String {
    format!(r#"
[scenario]
name = "airdrop"
start = "2027-11-20T05:00:00Z"
seed = 5
[[base]]
name = "Powidz"
lat = 52.3794
lon = 17.8539
elevation_m = 105
stock = [{{ weapon = "dbs:munition:aim-120c", count = 50 }}]
[[base]]
name = "Lielvarde"
lat = 56.7775
lon = 24.8536
elevation_m = 30
[[unit]]
name = "Globe"
platform = "dbs:aircraft:a400m"
side = "blue"
base = "Powidz"
airdrop_at = [55.0, 22.2]
[[unit]]
name = "Para 1"
platform = "dbs:ground:us-infantry-section"
side = "blue"
lat = 52.3794
lon = 17.8539
embarked_in = "Globe"
[[unit]]
name = "Para 2"
platform = "dbs:ground:us-infantry-section"
side = "blue"
lat = 52.3794
lon = 17.8539
embarked_in = "Globe"
[[mission]]
side = "blue"
name = "LOG"
kind = "ravitaillement"
from = "Powidz"
to = "Lielvarde"
load = [{{ weapon = "dbs:munition:aim-120c", count = 16 }}]
units = ["Globe"]
{extra}"#)
}

fn dropped(e: &storm_core::engine::Engine) -> Vec<(UnitId, Tick)> {
    e.engagements().iter().filter_map(|ev| match ev { Event::Carry { t, unit, what: CarryEvent::Dropped, .. } => Some((*unit, *t)), _ => None }).collect()
}

/// Point 2: the carrier flies over its drop point on its way, drops its units there, then goes on.
#[test]
fn a_carrier_steers_to_its_drop_point() {
    let l = load(&airdrop(""), &base()).expect("scenario");
    let mut e = l.engine;
    // The straight line Powidz-Lielvārde passes some 40 km from the drop point.
    e.run_until(Tick(240 * MIN));
    let d = dropped(&e);
    assert_eq!(d.len(), 2, "{:?}", e.engagements().iter().filter(|x| matches!(x, Event::Carry { .. })).collect::<Vec<_>>());
    for (u, _) in d {
        let p = e.unit(u).unwrap();
        let km = storm_core::engine::motion::distance(p.lat, p.lon, 55.0f64.to_radians(), 22.2f64.to_radians()) / 1000.0;
        assert!(km < 1.5, "set down {km:.1} km from the point");
    }
    assert!(e.logistics().journal.iter().any(|s| s.what == ShipmentKind::Delivered && s.base == "Lielvarde"), "{:?}", e.logistics().journal);
}

/// Point 3: a carrier brought in by an event keeps its passengers aboard (it counted them lost at
/// the start), and drops them.
#[test]
fn a_reinforcement_carrier_comes_in_with_its_passengers() {
    let ev = "[[event]]\nname = \"In\"\ntrigger = { type = \"time\", after_min = 20 }\nreinforce = [\"Globe\"]\n";
    let l = load(&airdrop(ev), &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let (globe, p1) = (id_of(&names, "Globe"), id_of(&names, "Para 1"));
    e.run_until(Tick(10 * MIN));
    assert!(e.unit(globe).is_none() && e.unit(p1).is_none(), "both held out of the world");
    assert!(!e.engagements().iter().any(|x| matches!(x, Event::Carry { what: CarryEvent::Lost, .. })), "nobody lost");
    e.run_until(Tick(22 * MIN));
    assert_eq!(e.carrier_of(p1), Some(globe), "aboard again");
    assert!(e.unit(p1).is_some_and(|u| u.alive));
    e.run_until(Tick(260 * MIN));
    assert_eq!(dropped(&e).len(), 2, "dropped");
    assert!(!e.engagements().iter().any(|x| matches!(x, Event::Carry { what: CarryEvent::Lost, .. })), "nobody lost");
}

/// Point 4: an aircraft parked at its base with a route and a delay takes off and flies it.
#[test]
fn a_parked_aircraft_with_a_route_takes_off() {
    let text = r#"
[scenario]
name = "route"
start = "2027-11-20T05:00:00Z"
seed = 1
[[base]]
name = "Powidz"
lat = 52.3794
lon = 17.8539
elevation_m = 105
[[route]]
name = "R"
points = [[52.6, 18.2], [52.9, 18.6]]
[[unit]]
name = "Atlas"
platform = "dbs:aircraft:a400m"
side = "blue"
base = "Powidz"
route = "R"
delay_min = 5
"#;
    let l = load(text, &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let a = id_of(&names, "Atlas");
    e.run_until(Tick(4 * MIN));
    assert!(matches!(e.unit(a).unwrap().task, Task::Grounded { .. }), "waits for its delay");
    e.run_until(Tick(40 * MIN));
    let u = e.unit(a).unwrap();
    let km = storm_core::engine::motion::distance(u.lat, u.lon, 52.9f64.to_radians(), 18.6f64.to_radians()) / 1000.0;
    assert!(u.alt > 1000.0 && km < 5.0, "flew its route: {u:?} {km:.1} km");
}

/// Point 5: the scenario file loads fuel aboard a transport (`fuel_kg`), as the player's form does.
#[test]
fn a_resupply_carries_fuel_from_the_file() {
    use storm_core::engine::damage::FUEL_ITEM;
    let m = "[[mission]]\nside = \"blue\"\nname = \"LOG\"\nkind = \"ravitaillement\"\nfrom = \"Powidz\"\nto = \"Lielvarde\"\nfuel_kg = 15000\nunits = [\"Globe\"]\n";
    let t = airdrop("").replace("airdrop_at = [55.0, 22.2]\n", "").replace("embarked_in = \"Globe\"", "")
        .replace("elevation_m = 105\n", "elevation_m = 105\nfuel_kg = 200000\n");
    let t = t[..t.find("[[mission]]").unwrap()].to_string() + m;
    let mut e = load(&t, &base()).expect("scenario").engine;
    e.run_until(Tick(240 * MIN));
    let j = &e.logistics().journal;
    assert!(j.iter().any(|s| s.what == ShipmentKind::Loaded && s.rounds == 15000), "{j:?}");
    assert!(j.iter().any(|s| s.what == ShipmentKind::Delivered && s.rounds == 15000 && s.base == "Lielvarde"), "{j:?}");
    let s = e.airbases().stocks.iter().find(|s| s.name == "Lielvarde").expect("stock opened");
    assert!(s.items.get(&FUEL_ITEM).copied().unwrap_or(0) > 0);
    assert!(load(&t.replace("fuel_kg = 15000", "fuel_kg = -5"), &base()).is_err());
}

/// Two planned bunkers 1 km apart, red. `shooter`: the blue or red unit(s) and mission.
fn strike(shooter: &str) -> String {
    format!(r#"
[scenario]
name = "strike"
start = "2027-06-15T12:00:00Z"
seed = 3
[[base]]
name = "Home"
lat = 50.0
lon = 40.0
elevation_m = 100
[[unit]]
name = "Site"
platform = "dbs:facility:command-bunker"
side = "blue"
count = 2
lat = 56.78
lon = 24.85
[[planned_target]]
side = "red"
units = ["Site 1", "Site 2"]
{shooter}"#)
}

fn launches(e: &storm_core::engine::Engine) -> Vec<(UnitId, f64)> {
    e.engagements().iter().filter_map(|ev| match ev { Event::Launch { shooter, t, .. } => Some((*shooter, t.seconds())), _ => None }).collect()
}

/// Point 6: a Tu-95MS at its stand-off line fires the doctrine's rounds at each target (it fired
/// one Kh-101 per target, fire-observe-fire waiting 40 minutes for the first).
#[test]
fn standoff_bombers_fire_the_doctrine_rounds() {
    let s = strike(r#"
[[weapon_doctrine]]
side = "red"
domain = "land"
rounds = 3
[[unit]]
name = "Bear"
platform = "dbs:aircraft:tu-95ms"
side = "red"
base = "Home"
lat = 56.78
lon = 28.6
heading = 270
alt_m = 9000
stores = [{ weapon = "dbs:munition:kh-101", count = 6 }]
[[mission]]
side = "red"
name = "Strike"
kind = "frappe"
domains = ["terre"]
units = ["Bear"]
zone = { lat = 56.78, lon = 24.85, radius_km = 3 }
alt = 9000
standoff = true
release_distance_km = 200
release_policy = "strict"
munition_transit_min = 15
"#);
    let mut e = load(&s, &base()).expect("scenario").engine;
    e.run_until(Tick(40 * MIN));
    let n = launches(&e).len();
    assert_eq!(n, 6, "three Kh-101 at each of the two bunkers: {:?}", launches(&e));
}

/// Point 7: corvettes of a strike mission with a time on target launch for it (they fired at once).
#[test]
fn naval_launchers_keep_the_time_on_target() {
    let s = strike(r#"
[[unit]]
name = "Buyan"
platform = "dbs:surface:buyan-m"
side = "red"
lat = 59.78
lon = 28.25
roe = "libres"
stores = [{ weapon = "dbs:munition:3m-14", count = 2 }]
[[mission]]
side = "red"
name = "Strike"
kind = "frappe"
domains = ["terre"]
units = ["Buyan"]
zone = { lat = 56.78, lon = 24.85, radius_km = 3 }
tot_min = 60
"#);
    let mut e = load(&s, &base()).expect("scenario").engine;
    e.run_until(Tick(70 * MIN));
    let l = launches(&e);
    assert!(!l.is_empty(), "launched");
    // Some 410 km at about 250 m/s: launched some 27 minutes before the time on target.
    assert!(l.iter().all(|(_, t)| *t > 15.0 * 60.0), "not at once: {l:?}");
}
