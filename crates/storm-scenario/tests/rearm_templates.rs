//! Lot P18.2b: loadout templates of the shared file join the catalogs of the aircraft (those that
//! do not fit are left out, those using a store of other nations barred); registry 37.2: the
//! briefing of each side in French and English, and the aircraft wanted on station, in the file.

use storm_core::engine::{Command, UnitId};
use storm_scenario::file::StoreSpec;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const TYPHOON: &str = "dbs:aircraft:eurofighter-typhoon";

fn typhoon(nation: &str) -> String {
    format!("[scenario]\nname = \"t\"\nstart = \"2027-03-10T10:00:00Z\"\nseed = 1\n[[unit]]\nname = \"A\"\nplatform = \"{TYPHOON}\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\nalt_m = 6000\nnation = \"{nation}\"\n")
}

#[test]
fn templates_join_the_catalog_and_are_checked() {
    let b = base();
    let ph = b.physics.get(TYPHOON).expect("typhoon physics");
    let key = |part: &str| ph.stores.iter().map(|s| s.weapon.clone()).find(|w| w.to_lowercase().contains(part)).unwrap_or_else(|| panic!("{part} in {:?}", ph.stores.iter().map(|s| &s.weapon).collect::<Vec<_>>()));
    let (asraam, iris) = (key("asraam"), key("iris"));
    let mut l = storm_scenario::file::load(&typhoon("GB"), &b).unwrap();
    let id = UnitId(*l.names.keys().next().unwrap());
    let platform = l.engine.unit(id).unwrap().platform;
    let before = l.engine.loadout_catalog(platform).len();
    let list = vec![
        ("CAP 4 ASRAAM".to_string(), TYPHOON.to_string(), vec![StoreSpec { weapon: asraam.clone(), count: 4 }]),
        ("German CAP".to_string(), TYPHOON.to_string(), vec![StoreSpec { weapon: iris.clone(), count: 4 }]),
        ("Too heavy".to_string(), TYPHOON.to_string(), vec![StoreSpec { weapon: asraam.clone(), count: 400 }]),
        ("Other aircraft".to_string(), "dbs:aircraft:rafale-m".to_string(), vec![StoreSpec { weapon: asraam, count: 2 }]),
    ];
    let notes = storm_scenario::arms::add_loadout_templates(&mut l, &b, &list);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("Too heavy"), "{notes:?}");
    let cat = l.engine.loadout_catalog(platform);
    assert_eq!(cat.len(), before + 2);
    assert!(cat[before].is_template() && cat[before].name == "CAP 4 ASRAAM");
    // The German store is barred to a British aircraft.
    let barred = l.engine.air_logistics().barred.get(&id).cloned().unwrap_or_default();
    assert!(barred.contains(&((before + 1) as u16)) && !barred.contains(&(before as u16)), "{barred:?}");
    // The order is journaled and taken for a template.
    l.engine.submit(Command::SetUnitLoadout { unit: id, loadout: Some(before as u16) });
    let t = l.engine.tick().0 + 300;
    l.engine.run_until(storm_core::time::Tick(t));
    assert_eq!(l.engine.unit_loadouts().orders.get(&id), Some(&(before as u16)));
}

#[test]
fn briefings_by_side_and_language_and_aircraft_on_station() {
    let text = r#"[scenario]
name = "b"
start = "2027-03-10T10:00:00Z"
seed = 1
description = "A summary."

[briefing.blue]
fr = "Tenez la ligne."
en = "Hold the line."

[briefing.red]
fr = "Percez."

[[mission]]
side = "blue"
name = "CAP-1"
kind = "patrouille-aerienne"
zone = { lat = 55.5, lon = 18.0, radius_km = 30 }
alt = 9000
on_station = 2
"#;
    let f = storm_scenario::file::parse(text).unwrap();
    assert_eq!(f.briefing.of(0, "fr"), Some("Tenez la ligne."));
    assert_eq!(f.briefing.of(0, "en"), Some("Hold the line."));
    assert_eq!(f.briefing.of(1, "en"), Some("Percez."), "the other language when the one asked is missing");
    assert_eq!(f.mission[0].on_station, Some(2));
    // Written back as read.
    let again = storm_scenario::file::parse(&storm_scenario::file::to_toml(&f).unwrap()).unwrap();
    assert_eq!(again.briefing, f.briefing);
    assert_eq!(again.mission[0].on_station, Some(2));
    // The summary carries them; the scenario loads.
    let s = storm_scenario::file::summary(text).unwrap();
    assert_eq!(s.briefing.of(0, "en"), Some("Hold the line."));
    assert!(storm_scenario::file::load(text, &base()).is_ok());
    // French aliases.
    let fr = text.replace("[briefing.blue]", "[briefing.bleu]").replace("on_station", "en_station");
    let f = storm_scenario::file::parse(&fr).unwrap();
    assert_eq!((f.briefing.of(0, "fr"), f.mission[0].on_station), (Some("Tenez la ligne."), Some(2)));
    // No briefing: none.
    let none = storm_scenario::file::parse("[scenario]\nname = \"n\"\nstart = \"2027-03-10T10:00:00Z\"\n").unwrap();
    assert!(none.briefing.is_empty() && none.briefing.of(0, "fr").is_none());
    assert!(!storm_scenario::file::to_toml(&none).unwrap().contains("briefing"));
}
