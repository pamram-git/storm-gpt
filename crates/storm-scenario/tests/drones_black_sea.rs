//! Lot P10.104 (Black Sea demonstration): the operator link of the drones, the small-craft rule and
//! the aircraft that wait at their base for a delayed mission. Played on the reconstructed base
//! shipped with the application.

use storm_core::engine::weapons::Event;
use storm_core::engine::UnitId;
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn id_of(names: &std::collections::BTreeMap<u32, String>, n: &str) -> UnitId { UnitId(*names.iter().find(|(_, v)| v.as_str() == n).expect(n).0) }

/// A red patrol ship off Crimea, a blue TB2 watching it from 10 km and two blue Neptune launchers
/// (fitted with combat net radios) 150 km away: the side is networked, the launchers its largest group.
const WATCH: &str = r#"
[scenario]
name = "watch"
start = "2027-03-10T10:30:00Z"
seed = 5
[[unit]]
name = "Kotov"
platform = "dbs:surface:project-22160"
side = "red"
roe = "hold"
lat = 44.60
lon = 32.96
[[unit]]
name = "TB2"
platform = "dbs:aircraft:bayraktar-tb2"
side = "blue"
roe = "hold"
lat = 44.60
lon = 32.83
goto = [44.60, 32.80]
alt_m = 3000
[[unit]]
name = "Neptune"
platform = "dbs:ground:uspu-360"
side = "blue"
count = 2
roe = "hold"
lat = 45.90
lon = 32.20
"#;

#[test]
fn a_drone_reports_through_its_operator_link() {
    let b = base();
    let l = storm_scenario::file::load(WATCH, &b).unwrap();
    let mut e = l.engine;
    let (tb2, kotov) = (id_of(&l.names, "TB2"), id_of(&l.names, "Kotov"));
    assert!(e.comms().fits.get(&tb2).is_some_and(|f| !f.is_empty()), "the TB2 gets an operator link");
    e.run_until(Tick(100 * 120));
    assert!(e.picture(0).track_of(kotov).is_some(), "what the TB2 sees reaches the networked side");
    // Out of the link's reach (300 km), the drone's detections stay local.
    let far = WATCH.replace("lat = 45.90\nlon = 32.20", "lat = 48.40\nlon = 30.50");
    let l = storm_scenario::file::load(&far, &b).unwrap();
    let mut e = l.engine;
    e.run_until(Tick(100 * 120));
    assert!(e.picture(0).track_of(id_of(&l.names, "Kotov")).is_none());
}

#[test]
fn small_craft_draw_no_anti_ship_missile_nor_torpedo() {
    // A frigate free to fire, a Magura (1 t) running at it, seen from the start (daylight).
    let s = r#"
[scenario]
name = "small"
start = "2027-03-10T10:30:00Z"
seed = 6
[[unit]]
name = "Essen"
platform = "dbs:surface:admiral-grigorovich"
side = "red"
roe = "libres"
lat = 44.66
lon = 33.20
[[unit]]
name = "Magura"
platform = "dbs:surface:magura-v5"
side = "blue"
roe = "hold"
lat = 44.66
lon = 33.12
goto = [44.66, 33.40]
speed_kt = 35
"#;
    let b = base();
    let l = storm_scenario::file::load(s, &b).unwrap();
    let mut e = l.engine;
    e.run_until(Tick(100 * 600));
    let fired: Vec<String> = e.engagements().iter().filter_map(|x| match x { Event::Launch { weapon, .. } => Some(e.weapon_model(*weapon).map(|m| m.name.clone()).unwrap_or_default()), _ => None }).collect();
    assert!(!fired.iter().any(|n| n.contains("Kalibr") || n.contains("SET-65") || n.contains("53-65")), "{fired:?}");
}

#[test]
fn an_aircraft_waits_at_its_base_for_a_delayed_mission() {
    let s = r#"
[scenario]
name = "delay"
start = "2027-03-10T10:30:00Z"
seed = 7
[[base]]
name = "Koulbakino"
lat = 46.935
lon = 32.100
elevation_m = 45
[[unit]]
name = "Fencer"
platform = "dbs:aircraft:su-24m"
side = "blue"
base = "Koulbakino"
alt_m = 300
[[mission]]
side = "blue"
name = "Frappe"
kind = "patrouille-aerienne"
zone = { lat = 46.50, lon = 32.20, radius_km = 20 }
units = ["Fencer"]
delay_min = 30
"#;
    let b = base();
    let l = storm_scenario::file::load(s, &b).unwrap();
    let mut e = l.engine;
    let f = id_of(&l.names, "Fencer");
    e.run_until(Tick(100 * 60 * 20));
    let u = e.unit(f).unwrap();
    assert!(u.alt < 100.0 && u.spd < 1.0, "on the ground at 20 min: {u:?}");
    assert!(e.mission_of(f).is_none());
    e.run_until(Tick(100 * 60 * 40));
    assert!(e.unit(f).unwrap().alt > 100.0, "airborne once the mission is given");
}
