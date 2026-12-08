//! Lot V0d: electronic support missions in a scenario (`kind = "soutien-electronique"`): zone or
//! axis, speed, times, and the checks of the loader.

use storm_core::engine::missions::MissionKind;
use storm_core::math::DEG;
use storm_core::time::Tick;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn text(mission: &str, b: &storm_data::Base) -> String {
    let jet = b.platforms.iter().find(|p| p.domain == storm_data::Domain::Air && p.class == "fighter").or_else(|| b.platforms.iter().find(|p| p.domain == storm_data::Domain::Air)).unwrap().key.clone();
    format!("[scenario]\nname = \"ews\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 7\n\n\
             [[base]]\nname = \"Home\"\nlat = 55.0\nlon = 18.0\nelevation_m = 20\n\n\
             [[unit]]\nname = \"Jammer\"\nplatform = \"{jet}\"\nside = \"blue\"\nbase = \"Home\"\nlat = 55.0\nlon = 18.0\nalt_m = 3000\n\n\
             [[mission]]\nside = \"blue\"\nname = \"EW\"\nunits = [\"Jammer\"]\n{mission}")
}

#[test]
fn electronic_support_missions_are_read_with_their_zone_or_axis_speed_and_times() {
    let b = base();
    let l = load(&text("kind = \"soutien-electronique\"\naxis = [[55.5, 17.5], [55.5, 18.5]]\nalt = 9000\nspeed_kt = 300\nstart_min = 10\nend_min = 70\n", &b), &b).unwrap();
    let m = l.engine.missions().values().find(|m| m.name == "EW").unwrap();
    let MissionKind::EwSupport { zone, alt, speed, axis, start, stop } = m.kind else { panic!("{:?}", m.kind) };
    assert_eq!(alt, 9000.0);
    assert!((speed - 300.0 * 1852.0 / 3600.0).abs() < 1e-9);
    assert_eq!(axis, Some([(55.5 * DEG, 17.5 * DEG), (55.5 * DEG, 18.5 * DEG)]));
    assert!((zone.lat / DEG - 55.5).abs() < 0.01 && (zone.lon / DEG - 18.0).abs() < 0.01);
    assert_eq!((start, stop), (Some(Tick(60_000)), Some(Tick(420_000))));
    // The English alias, over a zone, without speed nor times.
    let l = load(&text("kind = \"ew-support\"\nzone = { lat = 55.5, lon = 18.0, radius_km = 20 }\n", &b), &b).unwrap();
    let m = l.engine.missions().values().find(|m| m.name == "EW").unwrap();
    assert!(matches!(m.kind, MissionKind::EwSupport { axis: None, speed: 0.0, start: None, stop: None, alt: 6000.0, .. }));
}

#[test]
fn malformed_electronic_support_missions_are_refused() {
    let b = base();
    let err = |m: &str| load(&text(m, &b), &b).err().unwrap_or_else(|| panic!("accepted: {m}"));
    assert!(err("kind = \"soutien-electronique\"\n").contains("zone or axis needed"));
    assert!(err("kind = \"soutien-electronique\"\naxis = [[55.5, 17.5]]\n").contains("two [lat, lon] points"));
    assert!(err("kind = \"soutien-electronique\"\naxis = [[55.5, 18.0], [55.5, 18.05]]\n").contains("at least 10 km"));
    assert!(err("kind = \"soutien-electronique\"\naxis = [[55.5, 17.5], [55.5, 18.5]]\nzone = { lat = 55.5, lon = 18.0, radius_km = 20 }\n").contains("not both"));
    assert!(err("kind = \"soutien-electronique\"\naxis = [[55.5, 17.5], [55.5, 18.5]]\nstart_min = 30\nend_min = 20\n").contains("end_min must come after start_min"));
    assert!(err("kind = \"soutien-electronique\"\naxis = [[55.5, 17.5], [55.5, 18.5]]\nspeed_kt = -5\n").contains("speed_kt"));
    assert!(err("kind = \"cap\"\nzone = { lat = 55.5, lon = 18.0, radius_km = 20 }\nend_min = 20\n").contains("are for electronic support missions"));
}
