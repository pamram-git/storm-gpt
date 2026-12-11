//! Point 26.78 a): the `escort_jam` key of `[[mission]]` (alias `brouillage`) is read by the loader
//! for escort missions only, and switches on the jamming of the escort's package.

use storm_core::engine::Engine;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const HEAD: &str = "[scenario]\nname = \"escort-jam\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 3\n\n\
    [[base]]\nname = \"Khrabrovo\"\nlat = 54.89\nlon = 20.59\nelevation_m = 50\n\n";

fn su24(name: &str) -> String {
    format!("[[unit]]\nname = \"{name}\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nbase = \"Khrabrovo\"\nstores = [{{ weapon = \"dbs:munition:storm-shadow\", count = 2 }}]\n\n")
}

const STRIKE: &str = "[[mission]]\nside = \"blue\"\nname = \"Strike\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.0, lon = 18.5, radius_km = 5 }\nunits = [\"F1\"]\nalt = 3000\n\n";

/// A strike followed by an escort of it, with the given line added to the escort's table.
fn scenario(extra: &str) -> String {
    format!(
        "{HEAD}{}{}{STRIKE}[[mission]]\nside = \"blue\"\nname = \"Escort\"\nkind = \"escorte\"\nlead = \"Strike\"\nunits = [\"E1\"]\n{extra}\n",
        su24("F1"),
        su24("E1"),
    )
}

fn escort_flag(e: &Engine, name: &str) -> bool {
    let id = *e.missions().iter().find(|(_, m)| m.name == name).unwrap().0;
    e.escort_jam(id)
}

#[test]
fn escort_jam_key_switches_the_escort_jamming_on() {
    let l = load(&scenario("escort_jam = true"), &base()).unwrap();
    assert!(escort_flag(&l.engine, "Escort"));
}

#[test]
fn brouillage_is_accepted_as_the_alias_of_escort_jam() {
    let l = load(&scenario("brouillage = true"), &base()).unwrap();
    assert!(escort_flag(&l.engine, "Escort"));
}

#[test]
fn escort_jam_is_off_when_the_key_is_absent() {
    let l = load(&scenario(""), &base()).unwrap();
    assert!(!escort_flag(&l.engine, "Escort"));
}

#[test]
fn escort_jam_is_refused_on_a_mission_that_is_not_an_escort() {
    let txt = format!("{HEAD}{}{STRIKE}escort_jam = true\n", su24("F1"));
    let err = load(&txt, &base()).err().expect("the loader must refuse the key");
    assert!(err.contains("escort_jam is for escort missions"), "{err}");
}
