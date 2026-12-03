//! Coordinated strikes (point 7.3): aircraft of one strike leaving together reach the zone together.

use storm_core::math::DEG;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

#[test]
fn a_strike_of_two_aircraft_at_different_distances_arrives_together() {
    // Two Su-24M in the air, 60 km and 150 km from the edge of the strike zone.
    let txt = "[scenario]\nname = \"tot\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 3\n\n\
               [[unit]]\nname = \"Near\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nlat = 55.0\nlon = 19.0\nalt_m = 3000\nstores = [{ weapon = \"dbs:munition:storm-shadow\", count = 2 }]\n\n\
               [[unit]]\nname = \"Far\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nlat = 55.0\nlon = 17.6\nalt_m = 3000\nstores = [{ weapon = \"dbs:munition:storm-shadow\", count = 2 }]\n\n\
               [[mission]]\nside = \"blue\"\nname = \"Strike\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.0, lon = 20.0, radius_km = 5 }\nunits = [\"Near\", \"Far\"]\nalt = 3000\n";
    let l = load(txt, &base()).unwrap();
    let id = |name: &str| *l.names.iter().find(|(_, n)| n.as_str() == name).unwrap().0;
    let (near_id, far_id) = (id("Near"), id("Far"));
    let mut e = l.engine;
    let edge = |e: &storm_core::engine::Engine, name: &str| {
        let want = if name == "Near" { near_id } else { far_id };
        let u = e.units().into_iter().find(|u| u.id.0 == want).unwrap();
        storm_core::engine::motion::distance(u.lat, u.lon, 55.0 * DEG, 20.0 * DEG) - 5_000.0
    };
    let (n0, f0) = (edge(&e, "Near"), edge(&e, "Far"));
    assert!(f0 > n0 + 50_000.0, "set-up: {n0} {f0}");
    // When the far one reaches the edge, the near one is there too (within 15 km), not 90 km ahead.
    let mut arrived = None;
    for s in 0..3600u32 {
        for _ in 0..100 { e.step(); }
        if edge(&e, "Far") < 2_000.0 { arrived = Some(s); break; }
    }
    assert!(arrived.is_some(), "the far aircraft reaches the zone");
    let near = edge(&e, "Near");
    assert!(near < 15_000.0, "the near aircraft held back to arrive with the other: {near:.0} m from the edge");
}
