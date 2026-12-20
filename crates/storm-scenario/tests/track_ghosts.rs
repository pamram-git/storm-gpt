//! Registry 46.6 (P, 19/12/2026, tutorial 1: « autant de MiG qui apparaissent d'un seul coup ? »):
//! aircraft flying close together are one contact, a raid, and an aircraft lost for a while and
//! found again is not shown twice. Over three hours with no order (E-3 Sentry and Kellavere
//! radar), the blue picture seldom holds more Russian air contacts than there are Russian aircraft
//! in the air.

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

#[test]
fn close_aircraft_are_one_contact_and_a_lost_one_is_not_shown_twice() {
    let text = include_str!("../../../data/scenarios/tuto-ta-01-police-du-ciel.toml");
    let l = storm_scenario::file::load(text, &base()).expect("scenario");
    let mut e = l.engine;
    let air = storm_core::engine::sense::AIR;
    let (mut extra, mut worst, mut numbers) = (0usize, 0usize, std::collections::BTreeSet::new());
    for m in 1..=180u64 {
        e.run_until(storm_core::time::Tick(m * 6000));
        let p = e.picture(0);
        let red: Vec<_> = p.confirmed().filter(|tr| tr.sensed == air && e.unit(tr.src).is_some_and(|u| u.side == 1)).collect();
        let flying = e.units().iter().filter(|u| u.side == 1 && u.alive && u.alt > 50.0 && matches!(u.motion, storm_core::engine::Motion::Air(_))).count();
        let n = red.len().saturating_sub(flying);
        extra += n;
        worst = worst.max(n);
        for tr in &red { numbers.insert(tr.contact); }
    }
    eprintln!("contacts beyond the aircraft in the air: {extra} contact-minutes, {worst} at worst; {} numbers", numbers.len());
    assert!(worst <= 2, "up to {worst} contacts too many at once");
    assert!(extra <= 30, "{extra} contact-minutes too many over three hours");
}
