//! Lot 123 ter: the Charles de Gaulle launches and recovers its air wing (reconstructed base): the
//! catapults launch one aircraft every 30 s (published), the deck recovers one every 45 s, the
//! aircraft rearm from the ship's magazine, and the scenario checks what can be embarked.

use storm_core::engine::{Task, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const GAN: &str = include_str!("../../../data/scenarios/groupe-aeronaval.toml");

fn id(l: &storm_scenario::file::Loaded, name: &str) -> UnitId {
    UnitId(*l.names.iter().find(|(_, n)| n.as_str() == name).unwrap_or_else(|| panic!("{name}")).0)
}

#[test]
fn the_base_gives_the_charles_de_gaulle_its_deck_and_air_wing() {
    let b = base();
    let fd = b.physics["dbs:surface:charles-de-gaulle"].flight_deck.as_ref().expect("flight deck").value.clone();
    assert_eq!((fd.catapults, fd.launch_interval, fd.aircraft_max), (2, 30.0, 40));
    assert!(fd.air_wing.contains(&("dbs:aircraft:rafale-m".to_string(), 30)) && fd.air_wing.contains(&("dbs:aircraft:e-2c-hawkeye".to_string(), 2)), "{:?}", fd.air_wing);
    assert!(b.platform("dbs:aircraft:e-2c-hawkeye").is_some() && b.platform("dbs:aircraft:nh90-caiman-marine").is_some());
}

#[test]
fn the_air_wing_is_launched_by_the_catapults_and_recovered_on_the_deck() {
    let b = base();
    let l = storm_scenario::file::load(GAN, &b).expect("scenario");
    let cdg = id(&l, "Charles de Gaulle");
    let hawkeye = id(&l, "Hawkeye");
    let cap: Vec<UnitId> = (1..=4).map(|k| id(&l, &format!("Rafale CAP {k}"))).collect();
    let alert: Vec<UnitId> = (1..=4).map(|k| id(&l, &format!("Rafale alerte {k}"))).collect();
    let caiman = id(&l, "Caïman");
    let mut e = l.engine;
    let flying = |e: &storm_core::engine::Engine, u: UnitId| !matches!(e.unit(u).unwrap().task, Task::Grounded { .. });
    // After 1 min: two catapult launches at most (one every 30 s); the helicopter is already off.
    e.run_until(Tick(100 * 60));
    assert!(e.decks().decks[&cdg].launches <= 3, "{:?}", e.decks().decks[&cdg]);
    assert!(flying(&e, caiman));
    // After 3 min the patrol and the Hawkeye are up; the alert aircraft wait for an order.
    e.run_until(Tick(100 * 180));
    assert!(flying(&e, hawkeye) && cap.iter().all(|&u| flying(&e, u)));
    assert!(alert.iter().all(|&u| !flying(&e, u)));
    let ship = e.unit(cdg).unwrap();
    for &u in &alert { let a = e.unit(u).unwrap(); assert!(storm_core::engine::motion::distance(a.lat, a.lon, ship.lat, ship.lon) < 50.0); }
    // Ordered off, an alert aircraft goes to the catapults.
    e.schedule(e.tick(), storm_core::engine::Command::Goto { unit: alert[0], lat: 55.6 * storm_core::math::DEG, lon: 17.0 * storm_core::math::DEG, speed: 250.0 });
    e.run_until(Tick(100 * 240));
    assert!(flying(&e, alert[0]));
    // Two and a half hours: the patrol has come back to the deck at least once, recovered one at a time.
    e.run_until(Tick(100 * 150 * 60));
    let d = &e.decks().decks[&cdg];
    assert!(d.recoveries >= 4 && d.open, "{d:?}");
    // No aircraft lost to the deck (fuel, recovery): point 27.19, the patrol in weapons tight now
    // engages the identified Su-30s of the scenario, so a unit may be shot down, never otherwise.
    let shot = |id: UnitId| e.engagements().iter().any(|ev| matches!(ev, storm_core::engine::weapons::Event::Arrival { target, .. } if *target == id));
    assert!(e.units().iter().all(|u| u.alive || shot(u.id)), "no aircraft lost to the deck");
}

#[test]
fn the_scenario_refuses_what_cannot_be_embarked() {
    let b = base();
    let head = "[scenario]\nname = \"t\"\nstart = \"2027-02-15T09:00:00Z\"\nseed = 1\n[[unit]]\nname = \"CdG\"\nplatform = \"dbs:surface:charles-de-gaulle\"\nside = \"blue\"\nlat = 55.3\nlon = 16.4\n";
    let frigate = "[[unit]]\nname = \"Alsace\"\nplatform = \"dbs:surface:fremm-alsace\"\nside = \"blue\"\nlat = 55.3\nlon = 16.5\n";
    // No such ship before it; a ship with no flight deck; too many aircraft on board.
    let r = format!("{head}[[unit]]\nname = \"R\"\nplatform = \"dbs:aircraft:rafale-m\"\nside = \"blue\"\nship = \"Foch\"\n");
    assert!(storm_scenario::file::load(&r, &b).err().unwrap().contains("no ship named"));
    let r = format!("{head}{frigate}[[unit]]\nname = \"R\"\nplatform = \"dbs:aircraft:rafale-m\"\nside = \"blue\"\nship = \"Alsace\"\n");
    assert!(storm_scenario::file::load(&r, &b).err().unwrap().contains("no flight deck"));
    let r = format!("{head}[[unit]]\nname = \"R\"\nplatform = \"dbs:aircraft:rafale-m\"\nside = \"blue\"\ncount = 41\nship = \"CdG\"\n");
    assert!(storm_scenario::file::load(&r, &b).err().unwrap().contains("no room left"));
    let r = format!("{head}[[unit]]\nname = \"R\"\nplatform = \"dbs:aircraft:rafale-m\"\nside = \"blue\"\ncount = 40\nship = \"CdG\"\n");
    assert!(storm_scenario::file::load(&r, &b).is_ok());
}
