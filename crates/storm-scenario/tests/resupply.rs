//! Lot P10.98: resupply of the air bases by transport aircraft. The cargo comes out of the stock
//! of the base of departure, flies to the base of arrival, joins its stock; rotations; cargo lost
//! with the aircraft; the AI resupplies its own bases. Played on the reconstructed base.

use storm_core::engine::logistics::ShipmentKind;
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// Two blue bases 200 km apart; a C-130J at Rear; Rear holds 40 GBU-38, Front 2. `extra`: more TOML.
fn scenario(plane: &str, mission: &str, extra: &str) -> String {
    format!(r#"
[scenario]
name = "resupply"
start = "2027-06-15T08:00:00Z"
seed = 3
[[base]]
name = "Rear"
lat = 53.0
lon = 18.0
elevation_m = 50
stock = [{{ weapon = "dbs:munition:gbu-38", count = 40 }}]
[[base]]
name = "Front"
lat = 54.8
lon = 18.0
elevation_m = 30
stock = [{{ weapon = "dbs:munition:gbu-38", count = 2 }}]
[[unit]]
name = "Cargo"
platform = "dbs:aircraft:{plane}"
side = "blue"
base = "Rear"
[[unit]]
name = "Viper"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
base = "Front"
{mission}
{extra}"#)
}

/// GBU-38 rounds in a base's stock (the only munition of these scenarios; the fuel the stock also
/// holds, in kg under `FUEL_ITEM`, is left out).
fn gbu38(e: &storm_core::engine::Engine, base: &str) -> u32 {
    use storm_core::engine::damage::FUEL_ITEM;
    e.airbases().stocks.iter().find(|s| s.name == base)
        .map(|s| s.items.iter().filter(|(w, _)| **w != FUEL_ITEM).map(|(_, n)| *n).sum()).unwrap_or(0)
}

const ONE_WAY: &str = r#"[[mission]]
side = "blue"
name = "LOG-1"
kind = "ravitaillement"
from = "Rear"
to = "Front"
load = [{ weapon = "dbs:munition:gbu-38", count = 30 }]
units = ["Cargo"]
"#;

#[test]
fn a_transport_carries_the_manifest_from_one_stock_to_the_other() {
    let l = storm_scenario::file::load(&scenario("c-130j", ONE_WAY, ""), &base()).expect("scenario");
    let mut e = l.engine;
    assert_eq!((gbu38(&e, "Rear"), gbu38(&e, "Front")), (40, 2));
    e.run_until(Tick(100 * 3600 * 4));
    let j = &e.logistics().journal;
    assert!(j.iter().any(|s| s.what == ShipmentKind::Loaded && s.rounds == 30 && s.base == "Rear"), "{j:?}");
    assert!(j.iter().any(|s| s.what == ShipmentKind::Delivered && s.rounds == 30 && s.base == "Front"), "{j:?}");
    assert_eq!((gbu38(&e, "Rear"), gbu38(&e, "Front")), (10, 32), "nothing created, nothing lost");
    // Back home at Rear, mission done.
    let mid = *e.missions().keys().next().expect("mission");
    assert_eq!(e.missions()[&mid].state, storm_core::engine::missions::MissionState::Done);
}

#[test]
fn the_payload_limits_what_one_rotation_carries_and_rotations_continue() {
    // 400 rounds wanted, 300 in stock; a GBU-38 weighs about 230 kg: a C-130J (19 t) takes some
    // 80 per flight, and comes back for more.
    let m = ONE_WAY.replace("count = 30", "count = 400").replace("units = [\"Cargo\"]", "units = [\"Cargo\"]\nrepeat = true");
    let s = scenario("c-130j", &m, "").replace("count = 40", "count = 300");
    let mut e = storm_scenario::file::load(&s, &base()).expect("scenario").engine;
    e.run_until(Tick(100 * 3600 * 8));
    let loads: Vec<u32> = e.logistics().journal.iter().filter(|s| s.what == ShipmentKind::Loaded).map(|s| s.rounds).collect();
    assert!(loads.len() >= 2, "rotations: {loads:?}");
    assert!(loads.iter().all(|&n| n > 0 && n <= 90), "payload bound: {loads:?}");
    let delivered: u32 = e.logistics().journal.iter().filter(|s| s.what == ShipmentKind::Delivered).map(|s| s.rounds).sum();
    let aboard: u32 = e.logistics().freight.values().flat_map(|c| c.values()).sum();
    assert_eq!(gbu38(&e, "Rear") + gbu38(&e, "Front") + aboard, 302, "stocks + aboard constant");
    assert_eq!(gbu38(&e, "Front"), 2 + delivered);
}

#[test]
fn the_ai_resupplies_a_base_short_of_a_weapon() {
    // Blue under AI: Front starts with 40 GBU-38, then falls to 5 (below half): the AI sends the
    // C-130J to fetch some from Rear.
    let s = scenario("c-130j", "", "[[ai]]\nside = \"blue\"\ndoctrine = \"otan\"\n").replace("count = 2 }", "count = 40 }");
    let mut e = storm_scenario::file::load(&s, &base()).expect("scenario").engine;
    let front = e.airbases().stocks.iter().position(|s| s.name == "Front").unwrap();
    let w = *e.airbases().stocks[front].items.keys().next().unwrap();
    let (lat, lon) = (e.airbases().stocks[front].lat, e.airbases().stocks[front].lon);
    let mut items = std::collections::BTreeMap::new();
    items.insert(w, 5);
    // Keep Front's initial reference at 40 while its stock falls to 5.
    let init = e.logistics().initial.get("Front").cloned().unwrap();
    e.set_base_stock("Front", lat, lon, items);
    assert_eq!(init.values().sum::<u32>(), 40);
    let _ = init;
    e.run_until(Tick(100 * 3600 * 4));
    assert!(e.missions().values().any(|m| matches!(m.kind, storm_core::engine::missions::MissionKind::Resupply { .. })), "the AI defined a resupply");
    assert!(e.logistics().journal.iter().any(|s| s.what == ShipmentKind::Delivered && s.base == "Front"), "{:?}", e.logistics().journal);
}

#[test]
fn the_cargo_is_lost_with_the_aircraft() {
    // A red air-defence battery under the route, weapons free.
    let sam = "[[formation]]\nname = \"SAM\"\nformation = \"dbs:formation:ru-s-400-battalion\"\nside = \"red\"\nlat = 53.9\nlon = 18.05\nroe = \"libres\"\n";
    let mut e = storm_scenario::file::load(&scenario("c-130j", ONE_WAY, sam), &base()).expect("scenario").engine;
    e.run_until(Tick(100 * 3600 * 3));
    let j = &e.logistics().journal;
    assert!(j.iter().any(|s| s.what == ShipmentKind::Lost && s.rounds == 30), "{j:?}");
    assert_eq!((gbu38(&e, "Rear"), gbu38(&e, "Front")), (10, 2), "the 30 rounds are gone");
}

/// Registry 26.51: a load that mixes munitions and fuel is logged with two totals, rounds and kg.
#[test]
fn a_mixed_load_is_logged_with_munitions_and_fuel_apart() {
    use storm_core::engine::{damage::FUEL_ITEM, Command};
    let s = scenario("c-130j", "", "").replace("elevation_m = 50", "elevation_m = 50\nfuel_kg = 20000");
    let mut e = storm_scenario::file::load(&s, &base()).expect("scenario").engine;
    let w = *e.airbases().stocks.iter().find(|s| s.name == "Rear").unwrap().items.keys().find(|w| **w != FUEL_ITEM).unwrap();
    let cargo = e.units().iter().filter(|u| matches!(u.motion, storm_core::engine::Motion::Air(_))).map(|u| u.id).min().expect("aircraft");
    let side = e.unit(cargo).unwrap().side;
    let id = e.define_resupply(side, "MIX", "Rear", "Front", vec![(w, 30), (FUEL_ITEM, 5000)], false).expect("mission");
    e.submit(Command::AssignMission { unit: cargo, mission: id });
    e.run_until(Tick(100 * 3600 * 4));
    let j = &e.logistics().journal;
    assert!(j.iter().any(|s| s.what == ShipmentKind::Loaded && s.rounds == 30 && s.fuel_kg == 5000), "{j:?}");
    assert!(j.iter().any(|s| s.what == ShipmentKind::Delivered && s.rounds == 30 && s.fuel_kg == 5000 && s.base == "Front"), "{j:?}");
    // The fuel survives a save and a reload.
    let back = storm_core::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).expect("reload");
    assert_eq!(back.logistics.journal, e.logistics().journal);
}
