//! Lot P10.96: the Lancet sent to search a zone circles there, its operator picks the best target
//! the video shows (air defence and radars first), and it falls at the end of its endurance when
//! the zone is empty. Played on the reconstructed base shipped with the application.

use storm_core::engine::weapons::{Aim, Event, Loss};
use storm_core::engine::{Command, Engine, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const LAT: f64 = 54.5;
const LON: f64 = 21.0;

/// A red Lancet launcher; with `targets`, a blue tank, howitzer and infantry fighting vehicle
/// 15 km north, within 600 m of each other.
fn scenario(targets: bool) -> String { with(if targets { &[("Tank", "leopard-2a6", 0.1350, -0.004), ("Howitzer", "k9", 0.1355, 0.004), ("IFV", "m2a3-bradley", 0.1345, 0.0)] } else { &[] }) }

/// A red Lancet launcher and these blue units (name, platform, offset north and east in degrees).
fn with(targets: &[(&str, &str, f64, f64)]) -> String {
    let mut t = format!(r#"
[scenario]
name = "loitering"
start = "2027-06-15T10:00:00Z"
seed = 11
[[unit]]
name = "Lancet"
platform = "dbs:ground:lancet-launcher"
side = "red"
lat = {LAT}
lon = {LON}
"#);
    for (n, p, dlat, dlon) in targets {
        t += &format!("[[unit]]\nname = \"{n}\"\nplatform = \"dbs:ground:{p}\"\nside = \"blue\"\nlat = {}\nlon = {}\n", LAT + dlat, LON + dlon);
    }
    t
}

fn id_of(names: &std::collections::BTreeMap<u32, String>, n: &str) -> UnitId { UnitId(*names.iter().find(|(_, v)| v.as_str() == n).expect(n).0) }

fn lancet(e: &Engine, u: UnitId) -> (u16, u32) {
    let a = e.arsenal(u).expect("arsenal");
    let li = a.launchers.iter().position(|l| e.loiter_endurance(l.weapon).is_some()).expect("loitering munition");
    (li as u16, a.launchers[li].weapon)
}

fn zone(radius: f64) -> Aim { Aim::Area { lat: (LAT + 0.135f64).to_radians(), lon: LON.to_radians(), radius } }

/// Fire one Lancet at the zone and return what it chose and how close it came.
fn strike(s: &str) -> (std::collections::BTreeMap<u32, String>, UnitId, f64) {
    let l = storm_scenario::file::load(s, &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let launcher = id_of(&names, "Lancet");
    let (li, w) = lancet(&e, launcher);
    assert!((e.loiter_endurance(w).unwrap() - 2400.0).abs() < 1e-9, "Lancet-3: 40 min");
    e.submit(Command::Fire { unit: launcher, launcher: li, aim: zone(2000.0), salvo: 1 });
    e.run_until(Tick(100 * 1500));
    let lock = e.engagements().iter().find_map(|ev| if let Event::Lock { target, .. } = ev { Some(*target) } else { None });
    let hit = e.engagements().iter().find_map(|ev| if let Event::Arrival { target, miss, .. } = ev { Some((*target, *miss)) } else { None });
    let (target, miss) = hit.unwrap_or_else(|| panic!("the Lancet reaches its target; log {:?}", e.engagements()));
    assert_eq!(lock, Some(target), "strikes what it chose");
    (names, target, miss)
}

#[test]
fn lancet_prefers_artillery_to_tanks_and_vehicles() {
    let (names, target, miss) = strike(&scenario(true));
    assert_eq!(target, id_of(&names, "Howitzer"));
    assert!(miss < 15.0, "miss {miss:.1} m");
}

#[test]
fn lancet_strikes_a_radar_first() {
    let (names, target, _) = strike(&with(&[("IFV", "m2a3-bradley", 0.1345, 0.0), ("Radar", "an-mpq-65", 0.1355, 0.002)]));
    assert_eq!(target, id_of(&names, "Radar"));
}

#[test]
fn lancet_circles_an_empty_zone_then_falls() {
    let l = storm_scenario::file::load(&scenario(false), &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let launcher = id_of(&names, "Lancet");
    let (li, _) = lancet(&e, launcher);
    e.submit(Command::Fire { unit: launcher, launcher: li, aim: zone(3000.0), salvo: 1 });
    e.run_until(Tick(100 * 30));
    let mid = e.munitions().first().expect("in flight").id;
    // On its circuit once there (15 km at about 110 km/h: under 10 min).
    e.run_until(Tick(100 * 900));
    // Saved and restored, it still loiters.
    let mut e = Engine::from_snapshot(&e.snapshot()).expect("restore");
    let (clat, clon) = ((LAT + 0.135f64).to_radians(), LON.to_radians());
    let mut far = 0.0_f64;
    for k in 0..20 {
        e.run_until(Tick(100 * (900 + 60 * k)));
        let m = e.munitions().into_iter().find(|m| m.id == mid).expect("still loitering");
        far = far.max(storm_core::engine::motion::distance(m.lat, m.lon, clat, clon));
        assert!(m.alt > 300.0, "circuit height {:.0} m", m.alt);
    }
    assert!(far < 3000.0, "stays over its zone: {far:.0} m");
    e.run_until(Tick(100 * 2700));
    assert!(e.munitions().is_empty(), "fallen at the end of its endurance");
    let end = e.engagements().iter().find_map(|ev| if let Event::Lost { t, munition, why } = ev && *munition == mid { Some((*t, *why)) } else { None });
    let (t, why) = end.expect("lost");
    assert_eq!(why, Loss::Spent);
    let flown = t.0 as f64 / 100.0;
    assert!((2300.0..=2500.0).contains(&flown), "endurance {flown:.0} s");
}

#[test]
fn only_a_loitering_munition_searches_a_zone() {
    let s = scenario(false).replace("lancet-launcher", "geran-2-launcher");
    let l = storm_scenario::file::load(&s, &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let launcher = id_of(&names, "Lancet");
    e.submit(Command::Fire { unit: launcher, launcher: 0, aim: zone(3000.0), salvo: 1 });
    e.run_until(Tick(100 * 10));
    assert!(e.munitions().is_empty(), "a Geran-2 is not sent to a zone");
}

#[test]
fn the_log_lists_the_player_s_vehicle_lost() {
    let l = storm_scenario::file::load(&scenario(true), &base()).expect("scenario");
    let (mut e, names) = (l.engine, l.names);
    let launcher = id_of(&names, "Lancet");
    let (li, _) = lancet(&e, launcher);
    e.submit(Command::Fire { unit: launcher, launcher: li, aim: zone(2000.0), salvo: 1 });
    e.run_until(Tick(100 * 1500));
    // Blue's log: its howitzer, killed by the burst, is a loss of its own (it was only a hit).
    let lines = storm_scenario::log::lines(&e, &names, &|_| String::new(), Some(0), 400, storm_scenario::i18n::Lang::Fr);
    let loss = lines.iter().find(|l| l.kind == "perte").unwrap_or_else(|| panic!("{:?}", lines.iter().map(|l| (l.kind, l.text.clone())).collect::<Vec<_>>()));
    assert!(loss.own && loss.text.contains("Howitzer"), "{}", loss.text);
}
