//! Lot P10.105 (Black Sea, after the demonstration raid): planned targets, helicopters against drone
//! boats, and the night sights of the ships. Played on the reconstructed base shipped with the
//! application.

use storm_core::engine::weapons::Event;
use storm_core::engine::UnitId;
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn id_of(names: &std::collections::BTreeMap<u32, String>, n: &str) -> UnitId { UnitId(*names.iter().find(|(_, v)| v.as_str() == n).expect(n).0) }

fn launches(e: &storm_core::engine::Engine, shooter: UnitId) -> Vec<String> {
    e.engagements().iter().filter_map(|x| match x {
        Event::Launch { weapon, shooter: s, .. } if *s == shooter => Some(e.weapon_model(*weapon).map(|m| m.name.clone()).unwrap_or_default()),
        _ => None,
    }).collect()
}

/// A Russian command bunker in Sevastopol and a Ukrainian Su-24M with Storm Shadow at Kulbakino,
/// sent on a strike 30 minutes in; nothing blue ever sees the bunker.
const STRIKE: &str = r#"
[scenario]
name = "strike"
start = "2027-03-10T00:30:00Z"
seed = 7
[[base]]
name = "Koulbakino"
lat = 46.935
lon = 32.100
elevation_m = 50
[[unit]]
name = "PC"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 44.616
lon = 33.525
[[unit]]
name = "Fencer"
platform = "dbs:aircraft:su-24m"
side = "blue"
base = "Koulbakino"
alt_m = 300
stores = [{ weapon = "dbs:munition:storm-shadow", count = 2 }]
[[mission]]
side = "blue"
name = "Frappe"
kind = "frappe"
domains = ["terre"]
zone = { lat = 44.616, lon = 33.525, radius_km = 10 }
units = ["Fencer"]
alt = 300
delay_min = 30
[[planned_target]]
side = "blue"
units = ["PC"]
"#;

#[test]
fn a_planned_target_is_known_from_the_start_and_struck() {
    let b = base();
    let l = storm_scenario::file::load(STRIKE, &b).unwrap();
    let mut e = l.engine;
    let (pc, fencer) = (id_of(&l.names, "PC"), id_of(&l.names, "Fencer"));
    let tr = e.picture(0).track_of(pc).cloned().expect("the bunker is a contact of blue at the start");
    assert!(tr.planned() && tr.class == storm_core::engine::sense::Class::Identified);
    // Older than the time after which an unseen contact is dropped, and still there.
    e.run_until(Tick(100 * 60 * 29));
    assert!(launches(&e, fencer).is_empty(), "nothing fired before the mission");
    e.run_until(Tick(100 * 60 * 55));
    assert!(launches(&e, fencer).iter().any(|w| w.contains("Storm Shadow")), "the Su-24M fires at the planned target");
    assert!(e.harm(pc).is_some_and(|h| h.hits > 0), "the bunker is hit");
    // Without the planned target, the strike has nothing to fire at.
    let blind = STRIKE.replace("[[planned_target]]\nside = \"blue\"\nunits = [\"PC\"]\n", "");
    let l = storm_scenario::file::load(&blind, &b).unwrap();
    let mut e = l.engine;
    assert!(e.picture(0).track_of(pc).is_none());
    e.run_until(Tick(100 * 60 * 55));
    assert!(launches(&e, fencer).is_empty());
    // A planned target must be an enemy unit.
    let own = STRIKE.replace("units = [\"PC\"]", "units = [\"Fencer\"]");
    assert!(storm_scenario::file::load(&own, &b).is_err());
}

/// At night, a Ka-29 on patrol at 150 m and a Magura V5 crossing its track at 30 knots.
const HUNT: &str = r#"
[scenario]
name = "hunt"
start = "2027-03-10T00:30:00Z"
seed = 11
[[unit]]
name = "Helix"
platform = "dbs:aircraft:ka-29"
side = "red"
roe = "libres"
lat = 44.66
lon = 33.10
goto = [44.66, 32.90]
speed_kt = 80
alt_m = 150
[[unit]]
name = "Magura"
platform = "dbs:surface:magura-v5"
side = "blue"
roe = "hold"
lat = 44.66
lon = 32.80
goto = [44.66, 33.40]
speed_kt = 30
"#;

#[test]
fn a_ka29_hunts_a_drone_boat_at_night_with_its_guns() {
    let b = base();
    let l = storm_scenario::file::load(HUNT, &b).unwrap();
    let mut e = l.engine;
    let (helix, magura) = (id_of(&l.names, "Helix"), id_of(&l.names, "Magura"));
    assert!(e.comms().fits.get(&helix).is_some_and(|f| !f.is_empty()), "the Ka-29 has a radio (networked side)");
    let mut t = 0;
    while t < 100 * 60 * 20 && e.unit(magura).is_some_and(|u| u.alive) { t += 100 * 30; e.run_until(Tick(t)); }
    let fired = launches(&e, helix);
    assert!(fired.iter().any(|w| w.contains("2A42") || w.contains("GShG") || w.contains("S-8")), "the helicopter's guns or rockets fire at the boat: {fired:?}");
    assert!(!e.unit(magura).unwrap().alive, "the drone boat is put out of action");
}

#[test]
fn ships_have_a_night_sight_of_one_kilometre() {
    let b = base();
    for k in ["dbs:surface:ropucha", "dbs:surface:admiral-grigorovich", "dbs:surface:project-22160"] {
        let p = b.platform(k).expect(k);
        assert!(p.sensors.iter().any(|s| s.starts_with("dbs:sensor:ship-thermal-sight")), "{k} carries the thermal sight");
    }
    let twins: Vec<_> = b.sensors.iter().filter(|s| s.key.starts_with("dbs:sensor:ship-thermal-sight")).collect();
    assert!(twins.len() >= 2, "a visible and a thermal channel");
    for s in twins { assert!(s.range_max.as_ref().is_some_and(|r| (r.value - 1000.0).abs() < 1.0), "{} bounded at 1 km", s.key); }
}

#[test]
fn small_craft_and_machine_guns() {
    // Lot P10.106: a one-tonne drone boat holds about 1 kg of TNT (small-craft line joined to Beall
    // at 100 t), presents a few square metres to a gun, and a machine gun fires ball rounds.
    let b = base();
    let sp = b.physics["dbs:surface:magura-v5"].staying_power.as_ref().unwrap().value;
    assert!((sp - 0.973).abs() < 0.01, "{sp}");
    let area = storm_core::engine::weapons::ship_area(sp);
    assert!(area > 1.0 && area < 5.0, "{area}");
    assert_eq!(storm_core::engine::weapons::ship_area(500.0), 600.0);
    let kord = b.weapon_physics["dbs:weapon:kord"].explosive_mass.as_ref().unwrap().value;
    assert!((kord - 0.00427).abs() < 1e-5 && kord < storm_core::engine::weapons::BALL_ROUND_MAX, "{kord}");
    // Mounts times the gun's belt or magazine: two Kord of 50 rounds, two twin AK-725 of 2 x 550,
    // two KPV of 40 on the patrol ship.
    let fleet = r#"
[scenario]
name = "fleet"
start = "2027-03-10T00:30:00Z"
seed = 1
[[unit]]
name = "R"
platform = "dbs:surface:ropucha"
side = "red"
lat = 44.6
lon = 33.3
[[unit]]
name = "K"
platform = "dbs:surface:project-22160"
side = "red"
lat = 44.6
lon = 33.0
"#;
    let l = storm_scenario::file::load(fleet, &b).unwrap();
    let ready = |unit: &str, w: &str| {
        let a = l.engine.arsenal(id_of(&l.names, unit)).unwrap();
        a.launchers.iter().filter(|x| l.engine.weapon_model(x.weapon).is_some_and(|m| m.name.starts_with(w))).map(|x| x.ready + x.reserve).sum::<u32>()
    };
    assert_eq!(ready("R", "Kord"), 100);
    assert_eq!(ready("R", "AK-725"), 2200);
    assert_eq!(ready("K", "KPV"), 80);
}
