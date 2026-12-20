//! Registry 46.1: drop tanks chosen in a unit's stores add their fuel to the aircraft's, at the
//! start and at each take-off, and lengthen its flight; the tank costs mass and drag while carried.

use storm_core::engine::{Task, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn scenario(tanks: u32) -> String {
    format!("[scenario]\nname = \"t\"\nstart = \"2027-03-10T09:00:00Z\"\nseed = 1\n[[base]]\nname = \"Ämari\"\nlat = 59.26\nlon = 24.208\nelevation_m = 20\n\
        [[unit]]\nname = \"T\"\nplatform = \"dbs:aircraft:eurofighter-typhoon\"\nside = \"blue\"\nbase = \"Ämari\"\nlat = 59.3\nlon = 24.2\nalt_m = 7600\nspeed_kt = 450\n\
        goto = [55.0, 10.0]\nstores = [{{ weapon = \"dbs:munition:aim-120c\", count = 4 }}, {{ weapon = \"dbs:munition:iris-t\", count = 2 }}{}]\n",
        if tanks > 0 { format!(", {{ weapon = \"dbs:munition:fuel-tank-1000l-eurofighter\", count = {tanks} }}") } else { String::new() })
}

/// Minutes until the aircraft turns home.
fn endurance(tanks: u32) -> (f64, f64) {
    let l = storm_scenario::file::load(&scenario(tanks), &base()).expect("scenario");
    let mut e = l.engine;
    let fuel0 = e.unit(UnitId(1)).unwrap().fuel;
    for m in 1..400u64 {
        e.run_until(Tick(100 * 60 * m));
        if e.unit(UnitId(1)).unwrap().task == Task::ReturnToBase { return (fuel0, m as f64); }
    }
    (fuel0, f64::INFINITY)
}

#[test]
fn drop_tanks_add_fuel_and_endurance() {
    let (f0, t0) = endurance(0);
    let (f2, t2) = endurance(2);
    // Two 1 000 l tanks: 1 600 kg more at the start.
    assert!((f2 - f0 - 1600.0).abs() < 1.0, "{f0} {f2}");
    // Longer flight, but less than in proportion to the fuel (mass and drag of the tanks).
    assert!(t2 > t0 + 10.0 && t2 < t0 * (f2 / f0), "{t0} {t2}");
}

/// P, 20/12/2026: an F-16 left the tanker with its internal tanks full but its drop tanks empty
/// (about 60 % of what it carries). In-flight refuelling fills the drop tanks still carried too.
#[test]
fn in_flight_refuelling_fills_the_drop_tanks_too() {
    let text = "[scenario]\nname = \"t\"\nstart = \"2027-04-14T07:00:00Z\"\nseed = 3\n\
        [[base]]\nname = \"Home\"\nlat = 52.0\nlon = 19.0\nelevation_m = 190\n\
        [[unit]]\nname = \"Tanker\"\nplatform = \"dbs:aircraft:a330-mrtt\"\nside = \"blue\"\nbase = \"Home\"\nlat = 53.3\nlon = 19.5\nalt_m = 8000\n\
        [[unit]]\nname = \"Viper\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nbase = \"Home\"\nlat = 54.0\nlon = 19.9\nalt_m = 6000\n\
        stores = [{ weapon = \"dbs:munition:aim-120c\", count = 6 }, { weapon = \"dbs:munition:fuel-tank-370gal\", count = 2 }]\n\
        [[mission]]\nside = \"blue\"\nname = \"Track\"\nkind = \"ravitailleur\"\nzone = { lat = 53.3, lon = 19.5, radius_km = 20 }\nalt = 8000\nunits = [\"Tanker\"]\n\
        [[mission]]\nside = \"blue\"\nname = \"Cap\"\nkind = \"cap\"\nzone = { lat = 54.0, lon = 19.9, radius_km = 35 }\nalt = 6000\nunits = [\"Viper\"]\n";
    let l = storm_scenario::file::load(text, &base()).expect("scenario");
    let viper = UnitId(*l.names.iter().find(|(_, n)| n.as_str() == "Viper").expect("Viper").0);
    let mut e = l.engine;
    let tanks = e.drop_tank_fuel(viper);
    let full = e.unit(viper).unwrap().fuel;
    assert!(tanks > 1_500.0, "two 370 gal tanks: {tanks}");
    let done = |e: &storm_core::engine::Engine| e.decisions().iter().any(|d| d.text.starts_with(&format!("@air.aar_done|{}|", viper.0)));
    let mut m = 0u64;
    while !done(&e) && m < 8 * 60 { m += 1; e.run_until(Tick(100 * 60 * m)); }
    assert!(done(&e), "no refuelling in 8 h: {:?}", e.decisions().iter().map(|d| &d.text).collect::<Vec<_>>());
    let after = e.unit(viper).unwrap().fuel;
    // Full to the refuelling threshold (98 %) of internal plus drop tanks, not of internal tanks only.
    assert!(after > full - tanks + 0.5 * tanks, "refuelled to {after} kg of {full} kg (drop tanks {tanks} kg)");
}
