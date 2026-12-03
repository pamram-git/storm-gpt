//! Lot P16.6: formations of the reconstructed base. A battalion holds its companies (sub-
//! formations) and its own vehicles; a naval group is laid out 1 km abreast and sent together
//! at sea, at the speed of its slowest ship, without being pushed ashore.

use storm_core::engine::motion;
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const DEG: f64 = std::f64::consts::PI / 180.0;

#[test]
fn a_battalion_expands_its_companies_in_order() {
    let s = "[scenario]\nname = \"bataillon\"\nstart = \"2027-06-15T10:00:00Z\"\n\
        [[formation]]\nname = \"1 bcz\"\nformation = \"dbs:formation:pl-leopard-2a5-battalion\"\nside = \"blue\"\nlat = 53.8\nlon = 22.5\nheading = 90\n";
    let l = storm_scenario::file::load(s, &base()).expect("scenario");
    let names: Vec<&String> = l.names.values().collect();
    // Four companies of 14 and two command tanks: 58 Leopard 2A5.
    assert_eq!(names.len(), 58, "{names:?}");
    assert!(names.iter().all(|n| n.contains("Leopard 2A5")), "{names:?}");
    assert_eq!(l.engine.formations().len(), 1);
}

#[test]
fn a_naval_group_sails_together_at_sea() {
    let s = "[scenario]\nname = \"groupe\"\nstart = \"2027-06-15T10:00:00Z\"\n\
        [[formation]]\nname = \"F124\"\nformation = \"dbs:formation:de-f124-group\"\nside = \"blue\"\nlat = 55.2\nlon = 15.5\nheading = 90\n\
        goto = [55.2, 16.5]\nspeed_kt = 15\n";
    let l = storm_scenario::file::load(s, &base()).expect("scenario");
    let ids: Vec<_> = l.names.keys().map(|&i| storm_core::engine::UnitId(i)).collect();
    assert_eq!(ids.len(), 3);
    let mut e = l.engine;
    let start: Vec<(f64, f64)> = ids.iter().map(|&id| { let u = e.unit(id).unwrap(); (u.lat, u.lon) }).collect();
    // Laid out 1 km abreast.
    let d01 = motion::distance(start[0].0, start[0].1, start[1].0, start[1].1);
    assert!((900.0..1100.0).contains(&d01), "{d01}");
    e.run_until(Tick(100 * 3600));
    for (&id, s0) in ids.iter().zip(&start) {
        let u = e.unit(id).unwrap();
        // Eastward at 15 kn for an hour: about 27 km, still abreast near 55.2 N.
        let moved = motion::distance(s0.0, s0.1, u.lat, u.lon);
        assert!(moved > 20_000.0 && u.lon > s0.1, "{u:?}");
        assert!((u.lat / DEG - 55.2).abs() < 0.05, "{u:?}");
    }
}
