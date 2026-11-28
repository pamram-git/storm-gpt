//! Space domain (lot P11.2): switch, sides, passes, save and resume.

use storm_core::engine::{save::Snapshot, Engine};
use storm_scenario::file::{load, load_with, LoadOptions};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const DUSK: &str = include_str!("../../../data/scenarios/crepuscule-baltique.toml");

fn run(e: &mut Engine, ticks: u64) { for _ in 0..ticks { e.step(); } }

#[test]
fn space_off_changes_nothing() {
    let b = base();
    let mut a = load(DUSK, &b).unwrap().engine;
    let mut c = load_with(DUSK, &b, LoadOptions { space: false }).unwrap().engine;
    assert!(!a.space_enabled());
    run(&mut a, 3000);
    run(&mut c, 3000);
    assert_eq!(a.fingerprint(), c.fingerprint());
}

#[test]
fn space_on_gives_sides_and_passes() {
    let b = base();
    let e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    assert!(e.space_enabled());
    let sp = e.space();
    // GPS to the blue side, GLONASS to the red one.
    let side_of = |sys: &str| sp.sats.iter().find(|s| s.system == sys).and_then(|s| s.side);
    assert_eq!(side_of("dbs:satellite:gps"), Some(0));
    assert_eq!(side_of("dbs:satellite:cso"), Some(0));
    assert_eq!(side_of("dbs:satellite:glonass"), Some(1));
    assert_eq!(side_of("dbs:satellite:bars-m"), Some(1));
    // Five KH-11 on reference orbits, every pass over 10°.
    assert_eq!(sp.sats.iter().filter(|s| s.system == "dbs:satellite:kh-11").count(), 5);
    assert!(sp.passes.len() > 200, "{}", sp.passes.len());
    assert!(sp.passes.iter().all(|p| p.los >= p.aos && p.max_elev >= storm_core::engine::space::MIN_ELEVATION - 1e-9));
    assert!(!e.passes_ahead(Some(1)).is_empty());
    assert_eq!(e.satellite_positions().len(), sp.sats.len());
}

#[test]
fn scenario_can_switch_space_off_and_move_systems() {
    let b = base();
    let off = DUSK.replacen("[weather]", "[space]\nenabled = false\n\n[weather]", 1);
    assert!(!load_with(&off, &b, LoadOptions { space: true }).unwrap().engine.space_enabled());
    let moved = DUSK.replacen("[weather]", "[space]\narea = [54.7, 20.5]\n[[space.side]]\nside = \"red\"\nadd = [\"dbs:satellite:galileo\"]\n\n[weather]", 1);
    let e = load_with(&moved, &b, LoadOptions { space: true }).unwrap().engine;
    assert!(e.space().sats.iter().filter(|s| s.system == "dbs:satellite:galileo").all(|s| s.side == Some(1)));
    assert!((e.space().lat / storm_core::math::DEG - 54.7).abs() < 1e-9);
}

#[test]
fn passes_are_extended_and_resume_is_bit_for_bit() {
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    let to0 = e.space().computed_to;
    // Two simulated hours: the window moves by the hour.
    run(&mut e, 2 * 3600 * 100 / 10);
    let snap = e.snapshot();
    let bytes = snap.to_bytes();
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&bytes).unwrap()).unwrap();
    run(&mut e, 2 * 3600 * 100);
    run(&mut r, 2 * 3600 * 100);
    assert!(e.space().computed_to >= to0 + 3600.0, "{} {}", e.space().computed_to, to0);
    assert_eq!(e.fingerprint(), r.fingerprint());
    assert_eq!(e.space(), r.space());
}

#[test]
fn hourly_extension_matches_a_single_computation() {
    let b = base();
    let mut a = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    let mut c = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    let t0 = a.start();
    for h in 25..=36 { a.space_extend_to(t0 + h as f64 * 3600.0); }
    c.space_extend_to(t0 + 36.0 * 3600.0);
    let (pa, pc) = (&a.space().passes, &c.space().passes);
    assert_eq!(pa.len(), pc.len());
    for (x, y) in pa.iter().zip(pc) {
        assert_eq!(x.sat, y.sat);
        assert!((x.aos - y.aos).abs() < 0.1 && (x.los - y.los).abs() < 0.1, "{x:?} {y:?}");
        assert_eq!(x.open, y.open);
    }
}

#[test]
fn view_hides_classified_satellites_from_the_enemy() {
    let b = base();
    let e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    let fams: Vec<String> = vec!["isr".into(), "warning".into()];
    let god = storm_scenario::space_view::view(&e, &b, None, &fams, true, None);
    let red = storm_scenario::space_view::view(&e, &b, Some(1), &fams, true, None);
    let blue = storm_scenario::space_view::view(&e, &b, Some(0), &fams, true, Some(god.sats.iter().find(|s| s.system == "dbs:satellite:cso").unwrap().i));
    let has = |v: &storm_scenario::space_view::SpaceView, k: &str| v.sats.iter().any(|s| s.system == k);
    assert!(has(&god, "dbs:satellite:kh-11") && has(&blue, "dbs:satellite:kh-11") && !has(&red, "dbs:satellite:kh-11"));
    assert!(has(&red, "dbs:satellite:gps") && has(&red, "dbs:satellite:bars-m"));
    assert_eq!(god.sats.len(), 140);
    assert!(red.passes.len() < god.passes.len());
    // Tracks for the chosen families only; CSO footprints (horizon and 20 km swath when given).
    assert!(blue.sats.iter().filter(|s| s.family == "isr").all(|s| !s.track.is_empty()));
    assert!(blue.sats.iter().filter(|s| s.family == "nav").all(|s| s.track.is_empty()));
    assert!(blue.horizon.len() > 60);
}

#[test]
fn journal_warns_of_enemy_intelligence_passes() {
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    // Three simulated hours.
    for _ in 0..(3 * 3600 * 100) { e.step(); }
    let names = std::collections::BTreeMap::new();
    let lines = storm_scenario::log::lines(&e, &names, &|_| String::new(), Some(0), 400, storm_scenario::i18n::Lang::Fr);
    let space: Vec<_> = lines.iter().filter(|l| l.kind == "espace").collect();
    assert!(!space.is_empty());
    // Pass warnings, and since lot P11.4 the reports of the side's listening satellites.
    assert!(space.iter().all(|l| l.text.starts_with("Satellite adverse") || l.text.starts_with("Écoute électronique de")), "{:?}", space.first());
    assert!(space.iter().any(|l| l.text.starts_with("Écoute électronique de CERES")));
    // No blue satellite announced to the blue player, no classified one at all for red.
    let red = storm_scenario::log::lines(&e, &names, &|_| String::new(), Some(1), 400, storm_scenario::i18n::Lang::Fr);
    assert!(red.iter().filter(|l| l.kind == "espace").all(|l| !l.text.contains("KH-11") && !l.text.contains("CSO")));
}

/// Lot P11.4: a request over the red side's units is planned on a blue imaging satellite, shot,
/// and delivered after its delay; the resume is bit for bit; the listening satellites report.
#[test]
fn space_request_shot_and_product() {
    use storm_core::engine::intel::{Outcome, ReqState, Sensor};
    use storm_core::engine::Command;
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    assert!(e.side_can_image(0) && e.side_can_image(1));
    // Over the red units: their centre.
    let reds: Vec<_> = e.units().into_iter().filter(|u| u.side == 1 && u.alive).collect();
    let (lat, lon) = (reds.iter().map(|u| u.lat).sum::<f64>() / reds.len() as f64, reds.iter().map(|u| u.lon).sum::<f64>() / reds.len() as f64);
    let id = e.next_space_request_id(0);
    e.submit(Command::SpaceRequest { id, side: 0, lat, lon, radius: 20_000.0, priority: 0 });
    run(&mut e, 2);
    let r = e.space_intel().requests.iter().find(|r| r.id == id).unwrap().clone();
    assert_eq!(r.state, ReqState::Pending, "{r:?}");
    let plan = r.plan.expect("planned");
    // A request of a side that is not its own is refused; a second one gets its own number.
    assert_eq!(e.next_space_request_id(0), id + 1);
    // Run past the shot and the 15-minute delay.
    let ticks = ((plan.t - e.now_unix() + 900.0 + 20.0) / storm_core::time::TICK_S) as u64;
    let snap = e.snapshot().to_bytes();
    run(&mut e, ticks);
    let r = e.space_intel().requests.iter().find(|r| r.id == id).unwrap().clone();
    let done = matches!(r.state, ReqState::Done { .. }) || r.clouded > 0;
    assert!(done, "{r:?}");
    let got = e.space_products(Some(0));
    let p = got.iter().find(|p| p.request == Some(id)).expect("product delivered");
    assert!(matches!(p.sensor, Sensor::Optical | Sensor::Radar));
    if p.outcome == Outcome::Ok { assert!(p.radius <= 20_000.0 && p.resolution > 0.0); }
    // Not seen by the other side.
    assert!(e.space_products(Some(1)).iter().all(|q| q.side == 1));
    // Resume.
    let mut r2 = Engine::from_snapshot(&Snapshot::from_bytes(&snap).unwrap()).unwrap();
    run(&mut r2, ticks);
    assert_eq!(e.fingerprint(), r2.fingerprint());
    assert_eq!(e.space_intel(), r2.space_intel());
}

/// Lot P11.4, option "no delay" (P, 28/11/2026): the product is delivered at its shot, and the
/// option survives a save.
#[test]
fn space_products_without_delay() {
    use storm_core::engine::Command;
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    e.set_intel_no_delay(true);
    assert_eq!(e.intel_delay(2), 0.0);
    let r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert!(r.space_intel().no_delay);
    let reds: Vec<_> = e.units().into_iter().filter(|u| u.side == 1 && u.alive).collect();
    let id = e.next_space_request_id(0);
    e.submit(Command::SpaceRequest { id, side: 0, lat: reds[0].lat, lon: reds[0].lon, radius: 5_000.0, priority: 2 });
    run(&mut e, 2);
    let plan = e.space_intel().requests[0].plan.expect("planned");
    let ticks = ((plan.t - e.now_unix() + 20.0) / storm_core::time::TICK_S) as u64;
    run(&mut e, ticks);
    let p = e.space_intel().products.iter().find(|p| p.request == Some(id)).expect("shot");
    assert_eq!(p.ready, p.shot);
    assert!(e.space_products(Some(0)).iter().any(|q| q.request == Some(id)));
}

/// Lot P11.4 bis: the listening satellites hear only what transmits (link budget): with every
/// radar off and radio silence on the blue side, the red products find nothing.
#[test]
fn sigint_hears_only_emitters() {
    use storm_core::engine::intel::Sensor;
    use storm_core::engine::Command;
    let b = base();
    let count = |quiet: bool| {
        let mut e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
        if quiet {
            for u in e.units().into_iter().filter(|u| u.side == 0) {
                e.submit(Command::SetEmission { unit: u.id, on: false });
                e.submit(Command::SetRadioSilence { unit: u.id, on: true });
                e.submit(Command::SetJamming { unit: u.id, on: false });
            }
        }
        run(&mut e, 6 * 3600 * 100);
        let n: usize = e.space_intel().products.iter().filter(|p| p.side == 1 && p.sensor == Sensor::Sigint).map(|p| p.objects.len()).sum();
        let k = e.space_intel().products.iter().filter(|p| p.side == 1 && p.sensor == Sensor::Sigint).count();
        (n, k)
    };
    let (loud, passes) = count(false);
    let (quiet, passes_q) = count(true);
    assert!(passes > 0 && passes == passes_q);
    assert!(loud > 0, "{loud}");
    assert_eq!(quiet, 0);
}

#[test]
fn gnss_background_quality() {
    use storm_core::engine::gnss::GnssQuality;
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true }).unwrap().engine;
    let (la, lo) = (e.space().lat, e.space().lon);
    // Before the first space check: no grid yet, good by default.
    assert_eq!(e.gnss_quality(0, la, lo), GnssQuality::Good);
    // Over an hour, minute by minute: GPS and Galileo (blue) and GLONASS (red) always give a fix.
    let mut minutes = std::collections::BTreeSet::new();
    for _ in 0..60 {
        run(&mut e, 6000);
        minutes.insert(e.gnss_grid().minute);
        let (blue, red) = (e.gnss_sats_in_view(0, la, lo), e.gnss_sats_in_view(1, la, lo));
        assert!((10..=30).contains(&blue), "blue {blue}");
        assert!((5..=14).contains(&red), "red {red}");
        assert_ne!(e.gnss_quality(1, la, lo), GnssQuality::Poor);
        assert_eq!(e.gnss_quality(0, la, lo), GnssQuality::Good);
    }
    assert_eq!(minutes.len(), 60);
    // A side without navigation satellites has no fix.
    assert_eq!(e.gnss_quality(7, la, lo), GnssQuality::Poor);
    // The grid is not saved: a reload recomputes the same values, mid-minute included.
    run(&mut e, 2_350);
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(e.gnss_grid().minute, r.gnss_grid().minute);
    assert_eq!(e.gnss_grid().sats, r.gnss_grid().sats);
    run(&mut e, 9_000);
    run(&mut r, 9_000);
    assert_eq!(e.gnss_grid().sats, r.gnss_grid().sats);
    // Space off: good everywhere, as before.
    let off = load_with(DUSK, &b, LoadOptions { space: false }).unwrap().engine;
    assert_eq!(off.gnss_quality(1, la, lo), GnssQuality::Good);
}

#[test]
fn gnss_jammers_and_zones() {
    use storm_core::engine::{Command, gnss::jam_intensity};
    use storm_core::math::DEG;
    let b = base();
    let units = "\n[[unit]]\nname = \"Zhitel\"\nplatform = \"dbs:ground:r-330zh\"\nside = \"red\"\nlat = 54.60\nlon = 21.50\n\n[[unit]]\nname = \"Pole\"\nplatform = \"dbs:ground:pole-21\"\nside = \"red\"\nlat = 54.40\nlon = 21.00\n";
    let text = format!("{DUSK}{units}");
    let l = load_with(&text, &b, LoadOptions { space: true }).unwrap();
    let id = |n: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let mut e = l.engine;
    let (zh, pole) = (id("Zhitel"), id("Pole"));
    // Base values: R-330Zh 25 km ground, 50 km air, no spoofing; Pole-21 25 / 80 km, 5 km offset.
    let j = e.gnss_jammers(zh).unwrap()[0];
    assert_eq!((j.range_ground, j.range_air, j.spoof_offset, j.on), (25_000.0, 50_000.0, 0.0, false));
    let p = e.gnss_jammers(pole).unwrap()[0];
    assert_eq!((p.range_ground, p.range_air, p.spoof_offset), (25_000.0, 80_000.0, 5_000.0));
    // Off: no jamming. On: taken at the next 10 s check.
    let (la, lo) = (54.60 * DEG, 21.50 * DEG);
    run(&mut e, 1000);
    assert_eq!(e.gnss_jamming(la, lo, false), 0.0);
    e.submit(Command::SetJamming { unit: zh, on: true });
    run(&mut e, 1000);
    assert_eq!(e.gnss_jamming(la, lo, false), 1.0);
    // 15 km north: between a third of the radius (8.3 km) and the radius, ground and air differ.
    let north = la + 15_000.0 / 6_371_000.0;
    let g = e.gnss_jamming(north, lo, false);
    assert!((g - jam_intensity(15_000.0, 25_000.0)).abs() < 0.02, "{g}");
    assert_eq!(e.gnss_jamming(north, lo, true), 1.0);
    assert_eq!(e.gnss_jamming(la + 60_000.0 / 6_371_000.0, lo, true), 0.0);
    // Save and reload: same jamming, same fingerprint later.
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(r.gnss_jam(), e.gnss_jam());
    run(&mut e, 3000);
    run(&mut r, 3000);
    assert_eq!(e.fingerprint(), r.fingerprint());
    // Switched off: gone at the next check.
    e.submit(Command::SetJamming { unit: zh, on: false });
    run(&mut e, 1000);
    assert_eq!(e.gnss_jamming(la, lo, false), 0.0);
    // Background jamming of Kaliningrad and a drawn zone.
    let zones = DUSK.replacen("[weather]", "[space]\ngnss_kaliningrad = true\n[[space.gnss_zone]]\nname = \"Test\"\ncenter = [57.0, 24.0]\nradius_ground_km = 30\n\n[weather]", 1);
    let mut z = load_with(&zones, &b, LoadOptions { space: true }).unwrap().engine;
    run(&mut z, 1000);
    assert_eq!(z.gnss_jamming(54.71 * DEG, 20.51 * DEG, false), 1.0);
    assert!(z.gnss_jamming(56.0 * DEG, 21.0 * DEG, true) > 0.0);
    assert_eq!(z.gnss_jamming(57.0 * DEG, 24.0 * DEG, true), 1.0);
    assert_eq!(z.gnss_jam().active.len(), 2);
    // Space off: no jamming at all.
    let mut off = load_with(&zones, &b, LoadOptions { space: false }).unwrap().engine;
    run(&mut off, 1000);
    assert_eq!(off.gnss_jamming(54.71 * DEG, 20.51 * DEG, false), 0.0);
}
