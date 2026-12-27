//! Space domain (lot P11.2): switch, sides, passes, save and resume.

use storm_core::engine::{save::Snapshot, Engine};
use storm_scenario::file::{load, load_with, LoadOptions};

fn base() -> storm_data::Base {
    // Lot diffusion 2: the public elements of the 2026-11-28 download (test data, not in the
    // executable), so that the satellites fly the orbits the fingerprints were taken with.
    storm_scenario::orbits::set_orbit_path(Some(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/orbits-2026-11-28.tle").into()));
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const DUSK: &str = include_str!("../../../data/scenarios/crepuscule-baltique.toml");

fn run(e: &mut Engine, ticks: u64) { for _ in 0..ticks { e.step(); } }

#[test]
fn space_off_changes_nothing() {
    let b = base();
    let mut a = load(DUSK, &b).unwrap().engine;
    let mut c = load_with(DUSK, &b, LoadOptions { space: false, geopolitics: true }).unwrap().engine;
    assert!(!a.space_enabled());
    run(&mut a, 3000);
    run(&mut c, 3000);
    assert_eq!(a.fingerprint(), c.fingerprint());
}

#[test]
fn space_on_gives_sides_and_passes() {
    let b = base();
    let e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
    assert!(!load_with(&off, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine.space_enabled());
    let moved = DUSK.replacen("[weather]", "[space]\narea = [54.7, 20.5]\n[[space.side]]\nside = \"red\"\nadd = [\"dbs:satellite:galileo\"]\n\n[weather]", 1);
    let e = load_with(&moved, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    assert!(e.space().sats.iter().filter(|s| s.system == "dbs:satellite:galileo").all(|s| s.side == Some(1)));
    assert!((e.space().lat / storm_core::math::DEG - 54.7).abs() < 1e-9);
}

#[test]
fn passes_are_extended_and_resume_is_bit_for_bit() {
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
    let mut a = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    let mut c = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
    let e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    let fams: Vec<String> = vec!["isr".into(), "warning".into()];
    let god = storm_scenario::space_view::view(&e, &b, None, &fams, true, None);
    let red = storm_scenario::space_view::view(&e, &b, Some(1), &fams, true, None);
    let blue = storm_scenario::space_view::view(&e, &b, Some(0), &fams, true, Some(god.sats.iter().find(|s| s.system == "dbs:satellite:cso").unwrap().i));
    let has = |v: &storm_scenario::space_view::SpaceView, k: &str| v.sats.iter().any(|s| s.system == k);
    assert!(has(&god, "dbs:satellite:kh-11") && has(&blue, "dbs:satellite:kh-11") && !has(&red, "dbs:satellite:kh-11"));
    assert!(has(&red, "dbs:satellite:gps") && has(&red, "dbs:satellite:bars-m"));
    assert_eq!(god.sats.len(), 163);
    assert!(red.passes.len() < god.passes.len());
    // Tracks for the chosen families only; CSO footprints (horizon and 20 km swath when given).
    assert!(blue.sats.iter().filter(|s| s.family == "isr").all(|s| !s.track.is_empty()));
    assert!(blue.sats.iter().filter(|s| s.family == "nav").all(|s| s.track.is_empty()));
    assert!(blue.horizon.len() > 60);
}

#[test]
fn journal_warns_of_enemy_intelligence_passes() {
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
    let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
    let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
        let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
    let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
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
    let off = load_with(DUSK, &b, LoadOptions { space: false, geopolitics: true }).unwrap().engine;
    assert_eq!(off.gnss_quality(1, la, lo), GnssQuality::Good);
}

#[test]
fn gnss_jammers_and_zones() {
    use storm_core::engine::{Command, gnss::jam_intensity};
    use storm_core::math::DEG;
    let b = base();
    let units = "\n[[unit]]\nname = \"Zhitel\"\nplatform = \"dbs:ground:r-330zh\"\nside = \"red\"\nlat = 54.60\nlon = 21.50\n\n[[unit]]\nname = \"Pole\"\nplatform = \"dbs:ground:pole-21\"\nside = \"red\"\nlat = 54.40\nlon = 21.00\n";
    let text = format!("{DUSK}{units}");
    let l = load_with(&text, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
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
    let mut z = load_with(&zones, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    run(&mut z, 1000);
    assert_eq!(z.gnss_jamming(54.71 * DEG, 20.51 * DEG, false), 1.0);
    assert!(z.gnss_jamming(56.0 * DEG, 21.0 * DEG, true) > 0.0);
    assert_eq!(z.gnss_jamming(57.0 * DEG, 24.0 * DEG, true), 1.0);
    assert_eq!(z.gnss_jam().active.len(), 2);
    // Space off: no jamming at all.
    let mut off = load_with(&zones, &b, LoadOptions { space: false, geopolitics: true }).unwrap().engine;
    run(&mut off, 1000);
    assert_eq!(off.gnss_jamming(54.71 * DEG, 20.51 * DEG, false), 0.0);
}

/// Mean miss (m) of GBU-31 dropped by an F-16 on a bunker at 54.5 N 21.0 E, over several seeds,
/// with or without the background jamming of Kaliningrad (lot P11.5.e).
fn gbu_mean_miss(kaliningrad: bool) -> (f64, usize) {
    use storm_core::engine::{weapons::{Aim, Event}, Command, UnitId};
    use storm_core::time::Tick;
    let b = base();
    let (mut total, mut n) = (0.0, 0usize);
    for seed in 1..=8u64 {
        let space = if kaliningrad { "[space]\ngnss_kaliningrad = true\n" } else { "" };
        let t = format!("[scenario]\nname = \"gnss strike\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = {seed}\n{space}\
            [[unit]]\nname = \"Bunker\"\nplatform = \"dbs:facility:command-bunker\"\nside = \"red\"\nlat = 54.5\nlon = 21.0\n\
            [[unit]]\nname = \"Striker\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nlat = 54.61\nlon = 21.0\nalt_m = 7000\nspeed_kt = 420\nroe = \"restreintes\"\n\
            stores = [{{ weapon = \"dbs:munition:gbu-31\", count = 2 }}]\n");
        let l = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
        let id = |n: &str| UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
        let (target, striker) = (id("Bunker"), id("Striker"));
        let mut e = l.engine;
        let li = e.arsenal(striker).unwrap().launchers.iter().position(|x| e.weapon_model(x.weapon).is_some_and(|m| m.name.contains("GBU-31"))).unwrap();
        e.submit(Command::Fire { unit: striker, launcher: li as u16, aim: Aim::Unit(target), salvo: 2 });
        e.run_until(Tick(100 * 200));
        for ev in e.engagements() { if let Event::Effect { miss, .. } = ev { total += miss; n += 1; } }
    }
    (total / n.max(1) as f64, n)
}

#[test]
fn gnss_jamming_degrades_satellite_guided_bombs() {
    let (clear, n1) = gbu_mean_miss(false);
    let (jammed, n2) = gbu_mean_miss(true);
    eprintln!("GBU-31 mean miss: {clear:.1} m clear ({n1}), {jammed:.1} m under Kaliningrad jamming ({n2})");
    assert!(n1 >= 8 && n2 >= 8);
    assert!(clear < 10.0, "{clear}");
    assert!(jammed > 2.0 * clear, "{jammed} vs {clear}");
}


#[test]
fn gnss_lost_drone_drifts_on_inertial() {
    use storm_core::engine::UnitId;
    use storm_core::time::Tick;
    let b = base();
    let run_drone = |kaliningrad: bool| {
        let space = if kaliningrad { "[space]\ngnss_kaliningrad = true\n" } else { "" };
        let t = format!("[scenario]\nname = \"drone\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 5\n{space}\
            [[unit]]\nname = \"Drone\"\nplatform = \"dbs:aircraft:mq-9a\"\nside = \"blue\"\nlat = 54.7\nlon = 20.0\nalt_m = 3000\nspeed_kt = 150\n");
        let l = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
        let d = UnitId(*l.names.iter().find(|(_, v)| v.as_str() == "Drone").unwrap().0);
        let mut e = l.engine;
        e.run_until(Tick(100 * 600));
        let u = e.unit(d).unwrap();
        (u.lat, u.lon, e.gnss_lost(d), e.gnss_jam().drones.contains(&d))
    };
    let (la0, lo0, lost0, drone0) = run_drone(false);
    let (la1, lo1, lost1, _) = run_drone(true);
    assert!(drone0 && !lost0 && lost1);
    // Ten minutes at about 77 m/s under full jamming: 1 % of some 46 km, about 460 m off.
    let off = storm_core::engine::motion::distance(la0, lo0, la1, lo1);
    eprintln!("drone drift after 10 min: {off:.0} m");
    assert!((200.0..=700.0).contains(&off), "{off}");
}

#[test]
fn gnss_spoofing_leads_astray_until_noticed() {
    use storm_core::engine::{gnss::GnssEventKind, Command, UnitId};
    use storm_core::time::Tick;
    let b = base();
    // A blue drone flying past a red Pole-21 switched on (25 km ground, 80 km air, 5 km offset).
    let t = "[scenario]\nname = \"spoof\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 9\n\
        [[unit]]\nname = \"Pole\"\nplatform = \"dbs:ground:pole-21\"\nside = \"red\"\nlat = 54.5\nlon = 21.0\n\
        [[unit]]\nname = \"Drone\"\nplatform = \"dbs:aircraft:mq-9a\"\nside = \"blue\"\nlat = 54.6\nlon = 20.9\nalt_m = 3000\nspeed_kt = 150\n";
    let l = load_with(t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
    let id = |n: &str| UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let (pole, drone) = (id("Pole"), id("Drone"));
    let mut e = l.engine;
    e.submit(Command::SetJamming { unit: pole, on: true });
    let mut taken_max = 0.0f64;
    for k in 1..=60 {
        e.run_until(Tick(100 * 10 * k));
        if let Some(s) = e.gnss_spoofed(drone) { taken_max = taken_max.max(s.taken); }
    }
    let ev: Vec<_> = e.gnss_jam().events.iter().filter(|x| x.unit == drone).map(|x| x.kind).collect();
    eprintln!("spoofed offset taken {taken_max:.0} m; events {ev:?}");
    assert!(taken_max > 0.0);
    // At 20 % a minute, ten minutes go by without noticing in about one case in ten only.
    assert!(ev.contains(&GnssEventKind::SpoofNoticed), "{ev:?}");
    assert!(ev.contains(&GnssEventKind::Lost));
}

#[test]
fn gnss_jammer_switched_on_is_heard_from_space() {
    use storm_core::engine::{intel::Sensor, Command, UnitId};
    let b = base();
    // A red R-330Zh far east of the Baltic scenario: the blue listening satellites hear it only when on.
    let heard = |on: bool| {
        let text = format!("{DUSK}\n[[unit]]\nname = \"Zhitel\"\nplatform = \"dbs:ground:r-330zh\"\nside = \"red\"\nlat = 55.5\nlon = 26.0\n");
        let l = load_with(&text, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
        let z = UnitId(*l.names.iter().find(|(_, v)| v.as_str() == "Zhitel").unwrap().0);
        let mut e = l.engine;
        if on { e.submit(Command::SetJamming { unit: z, on: true }); }
        run(&mut e, 12 * 3600 * 100);
        e.space_intel().products.iter().filter(|p| p.side == 0 && p.sensor == Sensor::Sigint)
            .flat_map(|p| p.objects.iter()).filter(|o| o.src == z).count()
    };
    let (off, on) = (heard(false), heard(true));
    eprintln!("R-330Zh heard from space: off {off}, on {on}");
    assert_eq!(off, 0);
    assert!(on > 0);
}

#[test]
fn gnss_view_follows_the_fog_of_war() {
    use storm_core::engine::{Command, UnitId};
    use storm_core::time::Tick;
    let b = base();
    let t = "[scenario]\nname = \"gnss view\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 9\n[space]\ngnss_kaliningrad = true\n\
        [[unit]]\nname = \"Pole\"\nplatform = \"dbs:ground:pole-21\"\nside = \"red\"\nlat = 54.5\nlon = 22.5\n\
        [[unit]]\nname = \"Drone\"\nplatform = \"dbs:aircraft:mq-9a\"\nside = \"blue\"\nlat = 54.7\nlon = 20.0\nalt_m = 3000\nspeed_kt = 150\n";
    let l = load_with(t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
    let names = l.names.clone();
    let id = |n: &str| UnitId(*names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let (pole, drone) = (id("Pole"), id("Drone"));
    let mut e = l.engine;
    e.submit(Command::SetJamming { unit: pole, on: true });
    e.run_until(Tick(100 * 120));
    let god = storm_scenario::gnss_view::view(&e, None, &names);
    let blue = storm_scenario::gnss_view::view(&e, Some(0), &names);
    let red = storm_scenario::gnss_view::view(&e, Some(1), &names);
    // The arbiter and red see the Pole-21 and the Kaliningrad zone; blue only the zone (no contact).
    assert_eq!(god.zones.len(), 2);
    assert!(red.zones.iter().any(|z| z.kind == 0 && z.name == "Pole" && (z.full_km - 25.0 / 3.0).abs() < 1e-9 && z.air_km == 80.0));
    assert!(blue.zones.iter().all(|z| z.kind == 2) && blue.zones[0].name == "Kaliningrad");
    // The blue drone under the Kaliningrad jamming: lost, on blue's map and card, journal line.
    assert!(blue.units.iter().any(|u| u.id == drone.0 && !u.doubtful));
    assert!(red.units.is_empty());
    assert_eq!(storm_scenario::gnss_view::unit_state(&e, drone, true), Some("gnss.lost"));
    let lines = storm_scenario::log::lines(&e, &names, &|_| String::new(), Some(0), 200, storm_scenario::i18n::Lang::Fr);
    assert!(lines.iter().any(|l| l.text.contains("navigation inertielle")), "{:?}", lines.iter().map(|l| &l.text).collect::<Vec<_>>());
    // Space off: nothing.
    let off = load_with(t, &b, LoadOptions { space: false, geopolitics: true }).unwrap().engine;
    assert!(!storm_scenario::gnss_view::view(&off, Some(0), &names).enabled);
}

#[test]
fn ai_switches_its_gnss_jammer_on_threat_only() {
    use storm_core::engine::UnitId;
    use storm_core::time::Tick;
    let b = base();
    // A red Pole-21 under a red AI; blue units come within its 120 km reach and are seen.
    let t = "[scenario]\nname = \"ai jam\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 3\n\
        [[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"prudent\"\ndifficulty = \"veteran\"\n\
        [[unit]]\nname = \"Pole\"\nplatform = \"dbs:ground:pole-21\"\nside = \"red\"\nlat = 54.5\nlon = 21.0\n\
        [[unit]]\nname = \"Radar\"\nplatform = \"dbs:ground:36d6\"\nside = \"red\"\nlat = 54.52\nlon = 21.02\nemcon = \"radars\"\n";
    let quiet = load_with(t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
    let pole = UnitId(*quiet.names.iter().find(|(_, v)| v.as_str() == "Pole").unwrap().0);
    let mut e = quiet.engine;
    e.run_until(Tick(100 * 300));
    assert!(e.gnss_jammers(pole).unwrap().iter().all(|j| !j.on), "no threat: jammer off");
    let threat = format!("{t}[[unit]]\nname = \"Drone\"\nplatform = \"dbs:aircraft:mq-9a\"\nside = \"blue\"\nlat = 54.9\nlon = 21.0\nalt_m = 3000\nspeed_kt = 150\n[[unit]]\nname = \"Scout\"\nplatform = \"dbs:ground:fennek\"\nside = \"blue\"\nlat = 54.535\nlon = 21.02\n");
    let l = load_with(&threat, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
    let mut e = l.engine;
    e.run_until(Tick(100 * 300));
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.gnss_on")));
    assert!(e.gnss_jammers(pole).unwrap().iter().any(|j| j.on), "drone seen within reach: jammer on");
}

#[test]
fn ai_knows_the_jamming_zones_it_can_see() {
    use storm_core::engine::ai::SideView;
    use storm_core::math::DEG;
    use storm_core::time::Tick;
    let b = base();
    // Kaliningrad background (scenario zone, known to both) and a red Pole-21 switched on, far
    // from any blue sensor: blue does not know the Pole-21, red does.
    let t = "[scenario]\nname = \"known\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 4\n[space]\ngnss_kaliningrad = true\n\
        [[unit]]\nname = \"Pole\"\nplatform = \"dbs:ground:pole-21\"\nside = \"red\"\nlat = 57.0\nlon = 30.0\n\
        [[unit]]\nname = \"Scout\"\nplatform = \"dbs:ground:fennek\"\nside = \"blue\"\nlat = 52.5\nlon = 15.0\n";
    let l = load_with(t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
    let mut e = l.engine;
    let pole = storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == "Pole").unwrap().0);
    e.submit(storm_core::engine::Command::SetJamming { unit: pole, on: true });
    e.run_until(Tick(100 * 120));
    let (kl, ko) = (54.71 * DEG, 20.51 * DEG);
    assert_eq!(SideView::new(&e, 0).gnss_known(kl, ko, true), 1.0);
    assert_eq!(SideView::new(&e, 1).gnss_known(kl, ko, false), 1.0);
    assert_eq!(SideView::new(&e, 0).gnss_known(57.0 * DEG, 30.0 * DEG, true), 0.0, "enemy jammer not seen");
    assert_eq!(SideView::new(&e, 1).gnss_known(57.0 * DEG, 30.0 * DEG, true), 1.0, "own jammer");
    // Without space, nothing is known.
    let off = load_with(t, &b, LoadOptions { space: false, geopolitics: true }).unwrap();
    assert_eq!(SideView::new(&off.engine, 0).gnss_known(kl, ko, true), 0.0);
}

#[test]
fn ai_keeps_its_drones_out_of_jammed_zones() {
    use storm_core::time::Tick;
    let b = base();
    // A red AI holds Pravdinsk (inside the Kaliningrad background) with a reconnaissance drone only.
    let run = |kaliningrad: bool| {
        let space = if kaliningrad { "[space]\ngnss_kaliningrad = true\n" } else { "" };
        let t = format!("[scenario]\nname = \"drone\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 6\n{space}\
            [[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"prudent\"\ndifficulty = \"veteran\"\n\
            [[objective]]\nside = \"red\"\nname = \"Pravdinsk\"\nkind = \"tenir\"\nzone = {{ lat = 54.44, lon = 20.98, radius_km = 6 }}\nvalue = 10\n\
            [[unit]]\nname = \"Orlan\"\nplatform = \"dbs:aircraft:forpost-r\"\nside = \"red\"\nlat = 54.6\nlon = 21.3\nalt_m = 3000\nspeed_kt = 90\n\
            [[unit]]\nname = \"Scout\"\nplatform = \"dbs:ground:fennek\"\nside = \"blue\"\nlat = 52.5\nlon = 15.0\n");
        let l = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
        let orlan = storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == "Orlan").unwrap().0);
        let mut e = l.engine;
        e.run_until(Tick(100 * 600));
        e.mission_of(orlan)
    };
    assert!(run(false).is_some(), "no jamming: the drone flies the reconnaissance");
    assert!(run(true).is_none(), "jammed zone: the drone stays out");
}

#[test]
fn ai_silences_its_jammer_while_its_drones_fly() {
    use storm_core::engine::UnitId;
    use storm_core::time::Tick;
    let b = base();
    // A red Pole-21 under a red AI, a blue scout seen on the ground within reach (no airborne
    // threat). With a red drone flying near the jammer, the jammer stays off.
    let run = |drone: bool| {
        let d = if drone { "[[unit]]\nname = \"Orlan\"\nplatform = \"dbs:aircraft:orlan-10\"\nside = \"red\"\nlat = 54.6\nlon = 21.1\nalt_m = 1000\nspeed_kt = 60\n" } else { "" };
        let t = format!("[scenario]\nname = \"hold\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 3\n\
            [[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"prudent\"\ndifficulty = \"veteran\"\n\
            [[unit]]\nname = \"Pole\"\nplatform = \"dbs:ground:pole-21\"\nside = \"red\"\nlat = 54.5\nlon = 21.0\n\
            [[unit]]\nname = \"Eyes\"\nplatform = \"dbs:ground:fennek\"\nside = \"red\"\nlat = 54.52\nlon = 21.0\n\
            [[unit]]\nname = \"Scout\"\nplatform = \"dbs:ground:fennek\"\nside = \"blue\"\nlat = 54.535\nlon = 21.02\n{d}");
        let l = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
        let pole = UnitId(*l.names.iter().find(|(_, v)| v.as_str() == "Pole").unwrap().0);
        let mut e = l.engine;
        e.run_until(Tick(100 * 300));
        e.gnss_jammers(pole).unwrap().iter().any(|j| j.on)
    };
    assert!(run(false), "ground contact within reach: jammer on");
    assert!(!run(true), "own drone flying near: jammer held off");
}

#[test]
fn satcom_coverage_by_side() {
    use storm_core::time::Tick;
    let b = base();
    let space_of = |extra: &str| DUSK.replacen("[weather]", &format!("[space]\n{extra}\n[weather]"), 1);
    // Both sides covered over the Baltic (geostationary satellites), all the time.
    let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    let (la, lo) = (e.space().lat, e.space().lon);
    assert!(e.satcom_systems(0) && e.satcom_systems(1));
    for k in 1..=8u64 {
        e.run_until(Tick(k * 100 * 1800));
        assert!(e.satcom_covered(0, la, lo) && e.satcom_covered(1, la, lo), "hour {}", k as f64 / 2.0);
        assert!(e.satcom_sats_in_view(0, la, lo) >= 4);
    }
    // Red without Blagovest: the four Meridian satellites relay one another on their Molniya
    // orbits (continuous coverage at 55° N), their number in view changes.
    let t = space_of("[[space.side]]\nside = \"red\"\nremove = [\"dbs:satellite:blagovest\"]");
    let mut e = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    let (mut lo_n, mut hi_n) = (u8::MAX, 0u8);
    for k in 1..=48u64 {
        e.run_until(Tick(k * 100 * 900));
        assert!(e.satcom_covered(1, la, lo), "quarter {k}");
        let n = e.satcom_sats_in_view(1, la, lo);
        lo_n = lo_n.min(n); hi_n = hi_n.max(n);
    }
    assert!(lo_n >= 1 && hi_n > lo_n, "Meridian in view: {lo_n} to {hi_n}");
    // Over the Arctic (grid centred at 80° N), geostationary satellites are below the horizon:
    // blue (geostationary only) is not covered, red is by Meridian part of the time.
    let t = DUSK.replacen("[weather]", "[space]\narea = [80.0, 20.0]\n[weather]", 1);
    let mut e = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    let (al, ao) = (80.0 * storm_core::math::DEG, 20.0 * storm_core::math::DEG);
    let mut red_on = 0;
    for k in 1..=48u64 {
        e.run_until(Tick(k * 100 * 900));
        assert!(!e.satcom_covered(0, al, ao), "blue covered over the Arctic, quarter {k}");
        if e.satcom_covered(1, al, ao) { red_on += 1; }
    }
    assert!(red_on > 0, "Meridian never over the Arctic");
    // Red without any communications satellite: means not entered, covered everywhere.
    let t = space_of("[[space.side]]\nside = \"red\"\nremove = [\"dbs:satellite:blagovest\", \"dbs:satellite:meridian\"]");
    let mut e = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    e.run_until(Tick(100 * 600));
    assert!(!e.satcom_systems(1) && e.satcom_covered(1, la, lo) && e.satcom_sats_in_view(1, la, lo) == 0);
    // Space off: covered everywhere, as before.
    let e = load_with(DUSK, &b, LoadOptions { space: false, geopolitics: true }).unwrap().engine;
    assert!(e.satcom_covered(0, la, lo) && e.satcom_covered(1, la, lo));
}

#[test]
fn military_satellite_terminals_need_coverage() {
    use storm_core::engine::UnitId;
    use storm_core::time::Tick;
    let b = base();
    // Two blue frigates over the Baltic, and the same pair in the Barents Sea (78° N), where the
    // geostationary satellites of the blue side are below the horizon.
    let run = |la: f64, area: &str| {
        let t = format!("[scenario]\nname = \"satcom\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 2\n{area}\
            [[unit]]\nname = \"F1\"\nplatform = \"dbs:surface:fremm-aquitaine\"\nside = \"blue\"\nlat = {la}\nlon = 15.0\n\
            [[unit]]\nname = \"F2\"\nplatform = \"dbs:surface:fremm-aquitaine\"\nside = \"blue\"\nlat = {la}\nlon = 25.0\n\
            [[unit]]\nname = \"R\"\nplatform = \"dbs:surface:admiral-grigorovich\"\nside = \"red\"\nlat = {}\nlon = 40.0\n", la - 2.0);
        let l = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
        let f1 = UnitId(*l.names.iter().find(|(_, v)| v.as_str() == "F1").unwrap().0);
        let mut e = l.engine;
        e.run_until(Tick(100 * 120));
        assert!(e.has_milsatcom(f1), "a frigate carries the generic military terminal");
        e.satcom_out(f1)
    };
    assert!(!run(55.0, ""), "Baltic: covered");
    assert!(run(78.0, "[space]\narea = [78.0, 25.0]\n"), "Barents Sea: blue geostationary satellites below the horizon");
}

#[test]
fn starlink_option_keeps_only_blue_terminals() {
    use storm_core::engine::comms::{OPERATOR_FAMILY, OPERATOR_SAT_FAMILY};
    use storm_core::engine::UnitId;
    let b = base();
    // A blue and a red Magura V5 (Starlink-steered sea drones) in the Black Sea.
    let run = |extra: &str, space: bool| {
        let t = format!("[scenario]\nname = \"starlink\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 5\n{extra}\
            [[unit]]\nname = \"MB\"\nplatform = \"dbs:surface:magura-v5\"\nside = \"blue\"\nlat = 44.0\nlon = 32.0\n\
            [[unit]]\nname = \"MR\"\nplatform = \"dbs:surface:magura-v5\"\nside = \"red\"\nlat = 44.5\nlon = 33.0\n");
        let l = load_with(&t, &b, LoadOptions { space, geopolitics: true }).unwrap();
        let fam = |n: &str| {
            let id = UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
            let c = l.engine.comms();
            c.fits[&id].iter().map(|f| c.models[f.model as usize].family).collect::<Vec<_>>()
        };
        (fam("MB"), fam("MR"))
    };
    // Without the option (or without space): every Starlink terminal works, as before.
    assert_eq!(run("", true), (vec![OPERATOR_SAT_FAMILY], vec![OPERATOR_SAT_FAMILY]));
    assert_eq!(run("[space]\nstarlink = true\n", false), (vec![OPERATOR_SAT_FAMILY], vec![OPERATOR_SAT_FAMILY]));
    // With the option: blue keeps Starlink, red falls back on the radio operator link.
    assert_eq!(run("[space]\nstarlink = true\n", true), (vec![OPERATOR_SAT_FAMILY], vec![OPERATOR_FAMILY]));
}

/// A red Tirada-2 near Sevastopol, a blue Magura V5 (Starlink) and a blue MQ-9A (military
/// satellite) 8 km away, a blue frigate far out; `starlink`: the scenario option.
fn satcom_world(starlink: bool) -> (storm_scenario::file::Loaded, [storm_core::engine::UnitId; 4]) {
    let opt = if starlink { "[space]\nstarlink = true\n" } else { "" };
    let t = format!("[scenario]\nname = \"satcom jam\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 8\n{opt}\
        [[unit]]\nname = \"T\"\nplatform = \"dbs:ground:tirada-2\"\nside = \"red\"\nlat = 44.60\nlon = 33.50\n\
        [[unit]]\nname = \"M\"\nplatform = \"dbs:surface:magura-v5\"\nside = \"blue\"\nlat = 44.55\nlon = 33.42\n\
        [[unit]]\nname = \"Q\"\nplatform = \"dbs:aircraft:mq-9a\"\nside = \"blue\"\nlat = 44.56\nlon = 33.45\nalt_m = 6000\nspeed_kt = 150\n\
        [[unit]]\nname = \"F\"\nplatform = \"dbs:surface:fremm-aquitaine\"\nside = \"blue\"\nlat = 43.00\nlon = 31.00\n");
    let l = load_with(&t, &base(), LoadOptions { space: true, geopolitics: true }).unwrap();
    let id = |n: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let ids = [id("T"), id("M"), id("Q"), id("F")];
    (l, ids)
}

#[test]
fn satcom_jammer_cuts_terminals_and_one_satellite() {
    use storm_core::engine::Command;
    use storm_core::time::Tick;
    let (l, [t, m, q, f]) = satcom_world(true);
    let mut e = l.engine;
    e.run_until(Tick(100 * 60));
    assert!(!e.sat_link_cut(m) && !e.sat_link_cut(q) && !e.sat_link_cut(f), "jammer off");
    assert!(e.satcom_jam().drones.contains_key(&m) && e.satcom_jam().drones.contains_key(&q));
    assert!(!e.satcom_jam().drones[&m].military && e.satcom_jam().drones[&q].military);
    e.submit(Command::SetJamming { unit: t, on: true });
    e.run_until(Tick(100 * 90));
    // Lot M30a (point 27.17): space weapons forbidden (the default), no satellite neutralised;
    // the terminals near the jammer are cut all the same.
    assert!(e.sat_link_cut(m) && e.sat_link_cut(q), "within the radius");
    assert!(e.satcom_jam().jammed.is_empty());
    e.set_space_roe(1, storm_core::engine::counterspace::SpaceRoe::Reversible);
    e.run_until(Tick(100 * 120));
    // Near the jammer: the Starlink drone and the military drone are cut; one blue satellite is
    // neutralised, the far frigate keeps the others.
    assert!(e.sat_link_cut(m) && e.sat_link_cut(q), "within the radius");
    assert!(!e.sat_link_cut(f), "far out, other satellites in view");
    assert_eq!(e.satcom_jam().jammed.len(), 1);
    // Without the Starlink option the Starlink drone is never jammed.
    let (l, [t, m, q, _]) = satcom_world(false);
    let mut e = l.engine;
    e.submit(Command::SetJamming { unit: t, on: true });
    e.run_until(Tick(100 * 90));
    assert!(!e.sat_link_cut(m) && e.sat_link_cut(q));
}

#[test]
fn drone_cut_off_returns_then_resumes() {
    use storm_core::engine::{satcom::SatEventKind, Command, Task};
    use storm_core::time::Tick;
    let (l, [t, m, _, _]) = satcom_world(true);
    let mut e = l.engine;
    let start = e.unit(m).unwrap();
    e.submit(Command::Goto { unit: m, lat: 44.9 * storm_core::math::DEG, lon: 33.6 * storm_core::math::DEG, speed: 15.0 });
    e.submit(Command::SetJamming { unit: t, on: true });
    e.run_until(Tick(100 * 60));
    assert!(e.satcom_jam().cut.contains_key(&m) && !e.satcom_jam().returning.contains_key(&m), "cut, not yet returning");
    e.run_until(Tick(100 * 200));
    assert!(e.satcom_jam().returning.contains_key(&m), "returning after two minutes");
    match e.unit(m).unwrap().task {
        Task::Goto { lat, lon, .. } => assert!((lat - start.lat).abs() < 1e-9 && (lon - start.lon).abs() < 1e-9, "back to its starting point"),
        x => panic!("task {x:?}"),
    }
    // Save and resume while returning: the same future.
    let snap = storm_core::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = storm_core::engine::Engine::from_snapshot(&snap).unwrap();
    e.run_until(Tick(100 * 300));
    r.run_until(Tick(100 * 300));
    assert_eq!(e.fingerprint(), r.fingerprint());
    // The jammer off: the link comes back; two minutes later the drone resumes its route.
    e.submit(Command::SetJamming { unit: t, on: false });
    e.run_until(Tick(100 * 400));
    assert!(e.satcom_jam().returning.contains_key(&m), "still returning before two minutes of link");
    e.run_until(Tick(100 * 470));
    assert!(!e.satcom_jam().cut.contains_key(&m) && !e.satcom_jam().returning.contains_key(&m));
    assert!(matches!(e.unit(m).unwrap().task, Task::Goto { lat, .. } if (lat - 44.9 * storm_core::math::DEG).abs() < 1e-9), "route resumed");
    let kinds: Vec<_> = e.satcom_jam().events.iter().filter(|x| x.unit == m).map(|x| x.kind).collect();
    assert_eq!(kinds, vec![SatEventKind::Lost, SatEventKind::Returning, SatEventKind::Regained]);
}

#[test]
fn ai_switches_its_satcom_jammer_on_threat_only() {
    use storm_core::engine::UnitId;
    use storm_core::time::Tick;
    let b = base();
    let run = |threat: bool| {
        let blue = if threat { "[[unit]]\nname = \"Scout\"\nplatform = \"dbs:ground:fennek\"\nside = \"blue\"\nlat = 54.535\nlon = 21.02\n" } else { "" };
        let t = format!("[scenario]\nname = \"ai satcom\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 3\n\
            [[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"prudent\"\ndifficulty = \"veteran\"\n\
            [[unit]]\nname = \"Tirada\"\nplatform = \"dbs:ground:tirada-2\"\nside = \"red\"\nlat = 54.5\nlon = 21.0\n\
            [[unit]]\nname = \"Eyes\"\nplatform = \"dbs:ground:fennek\"\nside = \"red\"\nlat = 54.52\nlon = 21.0\n{blue}");
        let l = load_with(&t, &b, LoadOptions { space: true, geopolitics: true }).unwrap();
        let ti = UnitId(*l.names.iter().find(|(_, v)| v.as_str() == "Tirada").unwrap().0);
        let mut e = l.engine;
        e.run_until(Tick(100 * 300));
        (e.satcom_jammers(ti).unwrap().iter().any(|j| j.on), e.decisions().iter().any(|d| d.text.starts_with("@ai.satcom_on")))
    };
    assert_eq!(run(false), (false, false), "no threat: jammer off");
    assert_eq!(run(true), (true, true), "enemy seen within reach: jammer on");
}

/// Lot P11.7: two Iskander-M in Kaliningrad, a HIMARS near Suwałki, a Patriot battery.
fn warning_world(space: bool, ai_blue: bool) -> (storm_scenario::file::Loaded, storm_core::engine::UnitId, storm_core::engine::UnitId) {
    let ai = if ai_blue { "[[ai]]\nside = \"blue\"\ndoctrine = \"otan\"\nprofile = \"methodique\"\ndifficulty = \"veteran\"\n" } else { "" };
    let t = format!("[scenario]\nname = \"early warning\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 2\n{ai}\
        [[unit]]\nname = \"Iskander\"\nplatform = \"dbs:ground:9p78-1\"\nside = \"red\"\nlat = 54.63\nlon = 21.81\nroe = \"restreintes\"\n\
        [[unit]]\nname = \"HIMARS\"\nplatform = \"dbs:ground:m142-himars\"\nside = \"blue\"\nlat = 53.15\nlon = 23.10\n\
        [[formation]]\nname = \"Patriot\"\nformation = \"dbs:formation:us-patriot-battery\"\nside = \"blue\"\nlat = 53.13\nlon = 23.16\nheading = 0\n");
    let l = load_with(&t, &base(), LoadOptions { space, geopolitics: true }).unwrap();
    let id = |n: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let (i, h) = (id("Iskander"), id("HIMARS"));
    (l, i, h)
}

fn fire_iskander(e: &mut Engine, i: storm_core::engine::UnitId) {
    use storm_core::engine::{weapons::Aim, Command};
    let li = e.arsenal(i).unwrap().launchers.iter().position(|x| e.weapon_model(x.weapon).is_some_and(|m| m.name.contains("9M723"))).unwrap();
    e.submit(Command::Fire { unit: i, launcher: li as u16, aim: Aim::Point { lat: 53.13 * storm_core::math::DEG, lon: 23.16 * storm_core::math::DEG, alt: 0.0 }, salvo: 1 });
}

#[test]
fn early_warning_hands_the_missile_and_the_launch_point() {
    use storm_core::time::Tick;
    let (l, i, _) = warning_world(true, false);
    let mut e = l.engine;
    fire_iskander(&mut e, i);
    e.run_until(Tick(100 * 20));
    assert!(e.early_warning().warnings.is_empty(), "nothing before 30 s");
    let mid = *e.early_warning().launches.keys().next().expect("launch recorded");
    e.run_until(Tick(100 * 32));
    let w = *e.early_warning().warnings.iter().find(|w| w.side == 0).expect("blue warned by SBIRS");
    assert_eq!((w.by, w.munition), (1, mid));
    assert!(e.threat_seen(0, mid), "the missile is handed to the defence");
    let tr = e.picture(0).tracks.get(&w.contact).cloned().expect("launch point contact");
    assert_eq!(tr.src, i);
    let u = e.unit(i).unwrap();
    assert!(storm_core::engine::motion::distance(tr.lat, tr.lon, u.lat, u.lon) < 6_000.0 && (2_000.0..3_000.0).contains(&tr.error));
    // Save and resume in flight: the same future.
    let snap = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    e.run_until(Tick(100 * 120));
    r.run_until(Tick(100 * 120));
    assert_eq!(e.fingerprint(), r.fingerprint());
}

#[test]
fn no_early_warning_without_space() {
    use storm_core::time::Tick;
    let (l, i, _) = warning_world(false, false);
    let mut e = l.engine;
    fire_iskander(&mut e, i);
    e.run_until(Tick(100 * 60));
    assert!(e.early_warning().warnings.is_empty());
}

#[test]
fn ai_answers_an_early_warning_with_counter_battery() {
    use storm_core::time::Tick;
    let (l, i, h) = warning_world(true, true);
    let mut e = l.engine;
    fire_iskander(&mut e, i);
    e.run_until(Tick(100 * 40));
    let w = *e.early_warning().warnings.iter().find(|w| w.side == 0).expect("warned");
    assert_eq!(e.attack_of(h), Some(w.contact), "the HIMARS strikes the launch point");
    assert!(e.decisions().iter().any(|d| d.text.contains("counter_battery")));
}

/// Lot P11.8: a Nudol and a Peresvet (red) in Kaliningrad, a blue ground station, the rules of
/// engagement given.
fn counter_world(roe: &str, stations: usize) -> (storm_scenario::file::Loaded, storm_core::engine::UnitId, storm_core::engine::UnitId) {
    let mut st = String::new();
    for k in 0..stations { st += &format!("[[unit]]\nname = \"Station {k}\"\nplatform = \"dbs:facility:satellite-ground-station\"\nside = \"blue\"\nlat = {}\nlon = 17.0\n", 54.0 + k as f64); }
    let t = format!("[scenario]\nname = \"counter-space\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 3\n\
        [space]\nroe = {{ red = \"{roe}\" }}\n\
        [[unit]]\nname = \"Nudol\"\nplatform = \"dbs:ground:nudol\"\nside = \"red\"\nlat = 54.70\nlon = 20.50\n\
        [[unit]]\nname = \"Peresvet\"\nplatform = \"dbs:ground:peresvet\"\nside = \"red\"\nlat = 54.75\nlon = 20.60\n\
        [[unit]]\nname = \"Leopard\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\nlat = 54.2\nlon = 22.6\n{st}");
    let l = load_with(&t, &base(), LoadOptions { space: true, geopolitics: true }).unwrap();
    let id = |n: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let (n, p) = (id("Nudol"), id("Peresvet"));
    (l, n, p)
}

/// A blue satellite that comes below `ceiling` within a day, by index.
fn low_blue_sat(e: &Engine, ceiling: f64) -> Option<u32> {
    let t0 = e.now_unix();
    e.space().sats.iter().enumerate().filter(|(_, s)| s.side == Some(0) && s.family() == "isr")
        .find(|(i, _)| e.satellite_track(*i, t0, t0 + 6.0 * 3600.0, 600.0).iter().flatten().any(|p| p.alt < ceiling)).map(|(i, _)| i as u32)
}

#[test]
fn asat_waits_for_its_rule_then_fires_at_the_next_pass_in_reach() {
    use storm_core::engine::{counterspace::{AsatState, CsKind}, Command};
    use storm_core::time::Tick;
    let (l, n, _) = counter_world("reversibles", 0);
    let mut e = l.engine;
    let sat = low_blue_sat(&e, 470_000.0).expect("a blue satellite below 470 km");
    e.submit(Command::AsatTarget { unit: n, sat });
    e.run_until(Tick(100 * 3600 * 3));
    let o = e.counter_space().orders[0];
    assert_eq!(o.state, AsatState::Waiting, "not under 'reversible only'");
    e.submit(Command::SetSpaceRoe { side: 1, level: 2 });
    e.run_until(Tick(100 * 3600 * 27));
    let o = e.counter_space().orders[0];
    assert!(matches!(o.state, AsatState::Hit | AsatState::Missed), "{:?}", o.state);
    assert!(e.counter_space().events.iter().any(|ev| ev.kind == CsKind::Fired));
    if o.state == AsatState::Hit {
        assert!(e.satellite_destroyed(sat));
        assert!(e.satellite_positions()[sat as usize].is_none(), "no position any more");
        assert!(!e.space().passes.iter().any(|p| p.sat == sat && p.aos > e.now_unix()), "no future pass");
        let snap = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
        let r = Engine::from_snapshot(&snap).unwrap();
        assert!(r.satellite_positions()[sat as usize].is_none(), "still lost after a save");
    }
    // Only one missile per launcher: a new order is refused.
    let before = e.counter_space().orders.len();
    if let Some(other) = low_blue_sat(&e, 470_000.0) { e.submit(Command::AsatTarget { unit: n, sat: other }); }
    e.run_until(Tick(e.tick().0 + 200));
    assert_eq!(e.counter_space().orders.len(), before);
}

#[test]
fn laser_dazzles_optical_shots_near_it_only_when_allowed() {
    use storm_core::engine::counterspace::CsKind;
    for (roe, expect) in [("interdites", None), ("reversibles", Some(CsKind::Dazzled))] {
        let (l, _, p) = counter_world(roe, 0);
        let mut e = l.engine;
        // Lot M30a (point 27.17): the laser is fitted switched off; switched off it dazzles nothing.
        let now = e.now_unix();
        let u = e.unit(p).unwrap();
        let opt0 = e.space().sats.iter().position(|s| s.side == Some(0) && s.category == "imint-optical-satellite").unwrap() as u32;
        assert_eq!(e.shot_countered(0, opt0, true, u.lat + 0.45 * storm_core::math::DEG, u.lon, 5_000.0, now), None, "{roe}: off");
        e.submit(storm_core::engine::Command::SetJammer { unit: p, kind: storm_core::engine::JAM_LASER, on: true });
        e.run_until(storm_core::time::Tick(e.tick().0 + 2));
        let optical = e.space().sats.iter().position(|s| s.side == Some(0) && s.category == "imint-optical-satellite").expect("a blue optical satellite") as u32;
        let u = e.unit(p).unwrap();
        let now = e.now_unix();
        // A shot 50 km from the laser, another 150 km away (outside its 90 km).
        assert_eq!(e.shot_countered(0, optical, true, u.lat + 0.45 * storm_core::math::DEG, u.lon, 5_000.0, now), expect, "{roe}");
        assert_eq!(e.shot_countered(0, optical, true, u.lat + 1.35 * storm_core::math::DEG, u.lon, 5_000.0, now), None, "{roe}: far");
        assert_eq!(e.shot_countered(0, optical, false, u.lat, u.lon, 5_000.0, now), None, "{roe}: not optical, no jammer");
    }
}

#[test]
fn satcom_jammer_spoils_the_shots_over_it_when_allowed() {
    use storm_core::engine::{counterspace::CsKind, Command};
    use storm_core::time::Tick;
    let (l, [i, _, _, _]) = satcom_world(false);
    let mut e = l.engine;
    e.submit(Command::SetJamming { unit: i, on: true });
    e.run_until(Tick(e.tick().0 + 2));
    let radar = e.space().sats.iter().position(|s| s.side == Some(0) && s.category == "imint-radar-satellite").expect("a blue radar satellite") as u32;
    let u = e.unit(i).unwrap();
    let now = e.now_unix();
    assert_eq!(e.shot_countered(0, radar, false, u.lat, u.lon, 5_000.0, now), None, "forbidden by default");
    e.set_space_roe(1, storm_core::engine::counterspace::SpaceRoe::Reversible);
    assert_eq!(e.shot_countered(0, radar, false, u.lat, u.lon, 5_000.0, now), Some(CsKind::Jammed));
}

#[test]
fn ground_stations_delay_then_stop_the_products() {
    let (l, _, _) = counter_world("interdites", 2);
    let e = l.engine;
    let st: Vec<storm_core::engine::UnitId> = e.counter_space().stations.keys().copied().collect();
    assert_eq!(st.len(), 2);
    assert_eq!(e.station_delay(0), Some(0.0));
    assert_eq!(e.station_delay(1), Some(0.0), "a side without station is not affected");
    let kill = |e: &Engine, ids: &[storm_core::engine::UnitId]| {
        let mut snap = e.snapshot();
        for u in snap.units.iter_mut().filter(|u| ids.contains(&u.id)) { u.alive = false; }
        Engine::from_snapshot(&snap).unwrap()
    };
    let e1 = kill(&e, &st[..1]);
    assert_eq!(e1.station_delay(0), Some(storm_core::engine::counterspace::STATION_DELAY_S));
    let e2 = kill(&e, &st);
    assert_eq!(e2.station_delay(0), None);
}

/// Lot P11.9: a red AI commander (difficulty given) with a column on the move and a Nudol,
/// blue imaging satellites passing; rule "space weapons" given.
fn ai_space_world(difficulty: &str, roe: &str) -> (storm_scenario::file::Loaded, storm_core::engine::UnitId, storm_core::engine::UnitId) {
    let t = format!("[scenario]\nname = \"ai space\"\nstart = \"2027-06-15T06:00:00Z\"\nseed = 4\n\
        [space]\nroe = {{ red = \"{roe}\" }}\n\
        [[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"methodique\"\ndifficulty = \"{difficulty}\"\n\
        [[ai.intel]]\nlat = 53.0\nlon = 23.0\ndomain = \"land\"\n\
        [[unit]]\nname = \"Truck\"\nplatform = \"dbs:ground:9p78-1\"\nside = \"red\"\nlat = 54.70\nlon = 20.50\n\
        [[unit]]\nname = \"Nudol\"\nplatform = \"dbs:ground:nudol\"\nside = \"red\"\nlat = 54.72\nlon = 20.55\n\
        [[unit]]\nname = \"Leopard\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\nlat = 53.0\nlon = 23.0\n");
    let l = load_with(&t, &base(), LoadOptions { space: true, geopolitics: true }).unwrap();
    let id = |n: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let (a, b) = (id("Truck"), id("Nudol"));
    (l, a, b)
}

#[test]
fn ai_hides_its_ground_units_during_enemy_passes() {
    use storm_core::engine::{Command, Task};
    use storm_core::time::Tick;
    let (l, truck, _) = ai_space_world("expert", "interdites");
    let mut e = l.engine;
    e.submit(Command::Goto { unit: truck, lat: 54.20 * storm_core::math::DEG, lon: 21.80 * storm_core::math::DEG, speed: 15.0 });
    // The first pass of a blue imaging satellite known to red.
    let now = e.now_unix();
    let p = e.known_passes(Some(1)).into_iter().filter(|p| e.space().sats[p.sat as usize].family() == "isr" && e.space().sats[p.sat as usize].side == Some(0) && p.aos > now + 120.0)
        .min_by(|a, b| a.aos.total_cmp(&b.aos)).expect("a blue pass");
    let at = |u: f64| Tick(((u - now) / storm_core::time::TICK_S) as u64 + e.tick().0);
    let (mid, after) = (at(0.5 * (p.aos + p.los)), at(p.los + 120.0));
    e.run_until(mid);
    let u = e.unit(truck).unwrap();
    assert!(matches!(u.task, Task::Idle), "stopped during the pass: {:?}", u.task);
    assert!(e.decisions().iter().any(|d| d.text.contains("ai.space_hide")));
    e.run_until(after);
    let u = e.unit(truck).unwrap();
    assert!(matches!(u.task, Task::Goto { .. } | Task::Drive { .. }), "on its way again: {:?}", u.task);
}

#[test]
fn ai_fires_its_anti_satellite_only_at_expert_with_the_rule_everything() {
    use storm_core::time::Tick;
    for (diff, roe, expect) in [("expert", "tout", true), ("veteran", "tout", false), ("expert", "reversibles", false)] {
        let (l, _, nudol) = ai_space_world(diff, roe);
        let mut e = l.engine;
        e.run_until(Tick(100 * 120));
        let ordered = e.counter_space().orders.iter().any(|o| o.unit == nudol);
        assert_eq!(ordered, expect, "{diff} {roe}");
    }
}

#[test]
fn ai_asks_its_satellites_for_pictures_of_stale_enemies() {
    use storm_core::time::Tick;
    let (l, _, _) = ai_space_world("veteran", "interdites");
    let mut e = l.engine;
    assert!(e.side_can_image(1), "red has imaging satellites");
    // The scenario intelligence on blue is fresh at the start: no request before 6 h.
    e.run_until(Tick(100 * 3600 * 5));
    assert_eq!(e.space_intel().requests.iter().filter(|r| r.side == 1).count(), 0);
    e.run_until(Tick(100 * 3600 * 7));
    let reqs: Vec<_> = e.space_intel().requests.iter().filter(|r| r.side == 1).collect();
    assert!(!reqs.is_empty() && reqs.len() <= 4, "{}", reqs.len());
    assert!(reqs.iter().any(|r| storm_core::engine::motion::distance(r.lat, r.lon, 53.0 * storm_core::math::DEG, 23.0 * storm_core::math::DEG) < 1000.0));
    assert!(e.decisions().iter().any(|d| d.text.contains("ai.space_request")));
}

#[test]
fn ai_counts_only_satellite_guided_weapons_for_a_jammed_strike() {
    // Lot P11.9, point 8.9: an F-16 with GBU-31 is "satellite-armed", one with AIM-120 only is not.
    let t = "[scenario]\nname = \"gnss armed\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 1\n\
        [[unit]]\nname = \"A\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nlat = 52.0\nlon = 18.0\nalt_m = 6000\nspeed_kt = 400\n\
        stores = [{ weapon = \"dbs:munition:gbu-31\", count = 2 }]\n\
        [[unit]]\nname = \"B\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nlat = 52.0\nlon = 18.1\nalt_m = 6000\nspeed_kt = 400\n\
        stores = [{ weapon = \"dbs:munition:aim-120c\", count = 4 }]\n";
    let l = load_with(t, &base(), LoadOptions { space: true, geopolitics: true }).unwrap();
    let id = |n: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, v)| v.as_str() == n).unwrap().0);
    let v = storm_core::engine::ai::SideView::new(&l.engine, 0);
    assert!(v.gnss_armed(id("A")));
    assert!(!v.gnss_armed(id("B")));
}

/// Registry 26.44: the passes over a region of the theatre (an objective's zone), computed for the
/// view: the same over the reference point as the engine's, others over a region far from it.
#[test]
fn the_passes_can_be_computed_over_a_region_of_the_theatre() {
    let b = base();
    let mut e = load_with(DUSK, &b, LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    let fams: Vec<String> = vec!["isr".into()];
    let whole = storm_scenario::space_view::view(&e, &b, None, &fams, false, None);
    assert!(whole.region.is_none());
    // The reference point as an objective of its own, and a region 1 500 km away.
    let sp = e.space().clone();
    let zone = |lat: f64, lon: f64| storm_core::engine::missions::Zone { lat, lon, radius: 5_000.0 };
    for (id, name, lat, lon) in [(901, "Ref", sp.lat, sp.lon), (902, "Loin", sp.lat - 0.25, sp.lon + 0.1)] {
        e.add_objective(storm_core::engine::missions::Objective { id, side: 0, name: name.into(), kind: storm_core::engine::missions::ObjectiveKind::Hold { zone: zone(lat, lon) }, value: 1.0, phase: 0 }).unwrap();
    }
    let v = storm_scenario::space_view::view(&e, &b, None, &fams, false, None);
    let at = |n: &str| v.regions.iter().position(|r| r.name == n).unwrap();
    let r = storm_scenario::space_view::view_region(&e, &b, None, &fams, false, None, Some(at("Ref")));
    assert_eq!(r.region, Some(at("Ref")));
    let key = |p: &storm_scenario::space_view::PassView| (p.sat, (p.aos / 10.0).round() as i64);
    let a: std::collections::BTreeSet<_> = whole.passes.iter().filter(|p| !p.open).map(key).collect();
    let c: std::collections::BTreeSet<_> = r.passes.iter().filter(|p| !p.open).map(key).collect();
    assert!(a.intersection(&c).count() * 10 >= a.len() * 9, "{} {}", a.len(), c.len());
    let far = storm_scenario::space_view::view_region(&e, &b, None, &fams, false, None, Some(at("Loin")));
    let f: std::collections::BTreeSet<_> = far.passes.iter().map(key).collect();
    assert!(!f.is_empty() && f != a);
}

/// Lot diffusion 2: without an orbit file every satellite flies the reference orbit of its
/// system (as many as the system has in service), and the notes say so.
#[test]
fn without_orbit_file_every_satellite_is_on_its_reference_orbit() {
    let b = base();
    let opts = LoadOptions { space: true, geopolitics: true };
    let with = load_with(DUSK, &b, opts).unwrap().engine;
    let none = storm_scenario::file::load_with_orbits(DUSK, &b, opts, None, None).unwrap().engine;
    assert!(with.space().sats.iter().filter(|s| s.public).count() > 100);
    assert_eq!(with.space().elements_date, "2026-11-28");
    assert_eq!(none.space().sats.len() as u32, b.satellites.iter().map(|s| s.count).sum::<u32>());
    assert!(none.space().sats.iter().all(|s| !s.public && matches!(s.orbit, storm_core::engine::space::Orbit::Reference(_))));
    assert!(none.space().notes.iter().any(|n| n.contains("Pas de fichier d'orbites")));
    assert!(!none.space().passes.is_empty());
}

/// Lot diffusion 2: a save holds the orbit of each satellite, so resuming it does not depend on
/// the orbit file: the image restored is the one saved (public elements included) and runs on
/// bit for bit, while a fresh load without the file would fly other orbits.
#[test]
fn saves_carry_the_orbits_without_the_orbit_file() {
    let b = base();
    let opts = LoadOptions { space: true, geopolitics: true };
    let mut e = load_with(DUSK, &b, opts).unwrap().engine;
    run(&mut e, 6000);
    let bytes = e.snapshot().to_bytes();
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&bytes).unwrap()).unwrap();
    assert_eq!(r.space(), e.space());
    assert!(r.space().sats.iter().any(|s| matches!(s.orbit, storm_core::engine::space::Orbit::Tle { .. })));
    run(&mut e, 30_000);
    run(&mut r, 30_000);
    assert_eq!(e.fingerprint(), r.fingerprint());
    let mut none = storm_scenario::file::load_with_orbits(DUSK, &b, opts, None, None).unwrap().engine;
    run(&mut none, 36_000);
    assert_ne!(none.fingerprint(), e.fingerprint());
}

/// Registry 54.5: a small world with blue imaging satellites passing, a red truck and a blue tank,
/// and a red objective far from the theatre's reference point ("Loin", 45° N 5° E); red AI when
/// `ai`.
fn zone_world(ai: bool) -> Engine {
    let t = format!("[scenario]\nname = \"zone passes\"\nstart = \"2027-06-15T06:00:00Z\"\nseed = 4\n{}\
        [[unit]]\nname = \"Truck\"\nplatform = \"dbs:ground:9p78-1\"\nside = \"red\"\nlat = 54.70\nlon = 20.50\n\
        [[unit]]\nname = \"Leopard\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\nlat = 53.0\nlon = 23.0\n",
        if ai { "[[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"methodique\"\ndifficulty = \"expert\"\n" } else { "" });
    let mut e = load_with(&t, &base(), LoadOptions { space: true, geopolitics: true }).unwrap().engine;
    let d = storm_core::math::DEG;
    let zone = storm_core::engine::missions::Zone { lat: 45.0 * d, lon: 5.0 * d, radius: 5_000.0 };
    e.add_objective(storm_core::engine::missions::Objective { id: 951, side: 1, name: "Loin".into(), kind: storm_core::engine::missions::ObjectiveKind::Hold { zone }, value: 1.0, phase: 0 }).unwrap();
    e
}

/// The first pass of `list` starting more than `after` seconds from now that no pass of `other`
/// of the same satellite overlaps.
fn own_pass(e: &Engine, list: &[storm_core::engine::space::Pass], other: &[storm_core::engine::space::Pass], after: f64) -> storm_core::engine::space::Pass {
    let now = e.now_unix();
    *list.iter().find(|p| p.aos > now + after && !other.iter().any(|q| q.sat == p.sat && q.aos <= p.los && q.los >= p.aos)).expect("a pass of the region alone")
}

/// Registry 54.5: with a region chosen in « Passages sur », the banner, the log lines (and the
/// automatic stop), and the sounds follow the passes over it; without one, the reference point.
#[test]
fn the_alerts_follow_the_region_chosen_for_the_passes() {
    use storm_scenario::space_view::{alert_passes, region_named, view, view_named};
    let b = base();
    let mut e = zone_world(false);
    let red = Some(1);
    let sp = e.space().clone();
    let enemy_isr = |p: &storm_core::engine::space::Pass| { let s = &sp.sats[p.sat as usize]; s.family() == "isr" && s.side == Some(0) };
    let ref_all = alert_passes(&e, red, None);
    assert_eq!(ref_all, e.known_passes(red));
    // An objective that does not exist (any more): the reference point.
    assert_eq!(region_named(&e, red, Some("Nope")), None);
    assert_eq!(alert_passes(&e, red, Some("Nope")), ref_all);
    let reg = alert_passes(&e, red, Some("Loin"));
    assert!(!reg.is_empty() && reg.iter().all(enemy_isr), "only the adverse imaging and listening passes");
    assert!(reg.windows(2).all(|w| w[0].aos <= w[1].aos));
    let refs: Vec<_> = ref_all.iter().filter(|p| enemy_isr(p)).copied().collect();
    let p = own_pass(&e, &reg, &refs, storm_scenario::log::SPACE_LEAD_S + 60.0);
    // Just after the alert time of that pass.
    let start = e.start();
    let at = p.aos - storm_scenario::log::SPACE_LEAD_S;
    let tick = ((at - start) / storm_core::time::TICK_S).round() as u64;
    e.run_until(storm_core::time::Tick(tick + 100));
    let name = sp.sats[p.sat as usize].name.clone();
    let names = std::collections::BTreeMap::new();
    let lines = |region: Option<&str>| storm_scenario::log::lines_over(&e, &names, &|_| String::new(), red, region, 10_000, storm_scenario::i18n::Lang::Fr)
        .into_iter().filter(|l| l.kind == "espace" && l.tick == tick && l.text.contains(&name)).count();
    assert_eq!(lines(Some("Loin")), 1, "log line of the region's pass");
    assert_eq!(lines(None), 0, "not over the reference point");
    let sounds = |region: Option<&str>| storm_scenario::sound::events_over(&e, &|_| None, red, region, 0)
        .into_iter().filter(|s| s.id == "espace/satellite-ennemi" && s.tick == tick).count();
    assert!(sounds(Some("Loin")) >= 1, "sound (and automatic stop) of the region's pass");
    assert_eq!(sounds(None), 0);
    let fams: Vec<String> = vec!["isr".into()];
    let banner = view_named(&e, &b, red, &fams, false, None, Some("Loin"));
    assert_eq!(banner.region, region_named(&e, red, Some("Loin")));
    assert!(banner.upcoming.iter().any(|q| q.sat == p.sat), "banner of the region's pass");
    assert!(!view(&e, &b, red, &fams, false, None).upcoming.iter().any(|q| q.sat == p.sat && q.aos <= p.los && q.los >= p.aos));
}

/// Registry 54.5: the AI watches the passes over its reference point and over its own objective
/// zones, as one list without duplicates; the same on a continuous run and after a load.
#[test]
fn the_ai_watches_the_passes_over_its_objective_zones() {
    use storm_core::engine::space::Pass;
    let e = zone_world(false);
    let sp = e.space().clone();
    let isr = |p: &Pass| { let s = &sp.sats[p.sat as usize]; s.family() == "isr" && s.side == Some(0) };
    let refs: Vec<Pass> = e.known_passes(Some(1)).into_iter().filter(isr).collect();
    let w = e.watched_isr_passes(1);
    // Every reference pass is in, within a merged pass of the same satellite.
    assert!(refs.iter().all(|r| w.iter().any(|q| q.sat == r.sat && q.aos <= r.aos && q.los >= r.los)));
    // No two passes of one satellite overlap; sorted by entry.
    for (i, a) in w.iter().enumerate() {
        assert!(w[i + 1..].iter().all(|b| b.sat != a.sat || b.aos > a.los), "duplicate pass {a:?}");
    }
    assert!(w.windows(2).all(|x| x[0].aos <= x[1].aos));
    // A pass over the zone alone, seen by the AI's view at its lead.
    let reg = e.isr_passes_over(45.0 * storm_core::math::DEG, 5.0 * storm_core::math::DEG, Some(1));
    let p = own_pass(&e, &reg, &refs, 600.0);
    assert!(w.iter().any(|q| q.sat == p.sat && q.aos <= p.aos && q.los >= p.los));
    // The blue side has no objective zone: its reference passes alone, as before.
    let blue: Vec<Pass> = e.known_passes(Some(0)).into_iter().filter(|p| sp.sats[p.sat as usize].family() == "isr" && sp.sats[p.sat as usize].side == Some(1)).collect();
    assert_eq!(e.watched_isr_passes(0), blue);
    // With the red AI: a continuous run and a run resumed from a save at 40 min are the same at 3 h.
    let mut a = zone_world(true);
    let mid = storm_core::time::Tick(100 * 2400);
    let end = storm_core::time::Tick(100 * 3 * 3600);
    a.run_until(mid);
    let snap = a.snapshot();
    a.run_until(end);
    let mut c = Engine::from_snapshot(&snap).unwrap();
    c.run_until(end);
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.watched_isr_passes(1), c.watched_isr_passes(1));
}
