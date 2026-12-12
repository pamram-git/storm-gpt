//! Strike planning (series 1): flights and launch threshold (7.16), chosen time on target (7.14),
//! ships and land launchers in coordinated strikes (7.15), AI use, save and scenario round trips.

use storm_core::engine::strikes::{FireState, StrikeEventKind, StrikePlanning};
use storm_core::engine::weapons::Event;
use storm_core::engine::{Command, Engine, Motion, Task, UnitId};
use storm_core::math::DEG;
use storm_core::time::Tick;
use storm_scenario::file::{load, parse, to_toml};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const MIN: u64 = 6000;

const HEAD: &str = "[scenario]\nname = \"planning\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 3\n\n\
    [[base]]\nname = \"Khrabrovo\"\nlat = 54.89\nlon = 20.59\nelevation_m = 50\n\n\
    [[base]]\nname = \"Far\"\nlat = 54.9\nlon = 23.5\nelevation_m = 100\n\n";

fn su24(name: &str, base: &str) -> String {
    format!("[[unit]]\nname = \"{name}\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nbase = \"{base}\"\nstores = [{{ weapon = \"dbs:munition:storm-shadow\", count = 2 }}]\n\n")
}

fn uid(l: &storm_scenario::file::Loaded, name: &str) -> UnitId { UnitId(*l.names.iter().find(|(_, n)| n.as_str() == name).unwrap().0) }

fn grounded(e: &Engine, u: UnitId) -> bool { matches!(e.unit(u).unwrap().task, Task::Grounded { .. }) }
fn mission(e: &Engine, name: &str) -> u32 { *e.missions().iter().find(|(_, m)| m.name == name).unwrap().0 }
fn minutes(e: &mut Engine, m: u64) { e.run_until(Tick(m * MIN)); }

#[test]
fn flights_leave_together_and_the_threshold_holds_everyone() {
    // Four aircraft in flights of two; F4 is on the ground until 10 min (scramble, `SCRAMBLE_S`): F3 waits for it.
    let txt = format!("{HEAD}{}{}{}{}{}\
        [[mission]]\nside = \"blue\"\nname = \"Strike\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = {{ lat = 55.0, lon = 18.5, radius_km = 5 }}\nunits = [\"F1\", \"F2\", \"F3\"]\nalt = 3000\nflight_size = 2\n\n\
        [[mission]]\nside = \"blue\"\nname = \"Held\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = {{ lat = 55.0, lon = 18.5, radius_km = 5 }}\nunits = [\"H1\", \"H2\"]\nalt = 3000\nmin_launch = 3\n",
        su24("F1", "Khrabrovo"), su24("F2", "Khrabrovo"), su24("F3", "Khrabrovo"), su24("F4", "Khrabrovo"), su24("H1", "Khrabrovo") + &su24("H2", "Khrabrovo"));
    let l = load(&txt, &base()).unwrap();
    let (f1, f2, f3, f4, h1, h2) = (uid(&l, "F1"), uid(&l, "F2"), uid(&l, "F3"), uid(&l, "F4"), uid(&l, "H1"), uid(&l, "H2"));
    let mut e = l.engine;
    let (strike, held) = (mission(&e, "Strike"), mission(&e, "Held"));
    e.schedule(Tick(1), Command::HoldOnGround { unit: f4, until: Tick(40 * MIN) });
    e.run_until(Tick(2));
    e.submit(Command::AssignMission { unit: f4, mission: strike });
    minutes(&mut e, 5);
    assert!(!grounded(&e, f1) && !grounded(&e, f2), "the first flight took off");
    assert!(grounded(&e, f3), "F3 waits for the rest of its flight");
    assert!(grounded(&e, h1) && grounded(&e, h2), "below the launch threshold: held");
    assert!(e.strike_events().iter().any(|ev| ev.mission == held && ev.kind == StrikeEventKind::WaitingAircraft { have: 2, need: 3 }), "{:?}", e.strike_events());
    // The second flight leaves when F4 is ready (scrambled: ready 10 min after it joined).
    minutes(&mut e, 9);
    assert!(grounded(&e, f3) && grounded(&e, f4));
    minutes(&mut e, 11);
    assert!(!grounded(&e, f3) && !grounded(&e, f4), "the second flight took off together");
    let offs: Vec<_> = e.strike_events().iter().filter(|ev| ev.mission == strike).filter_map(|ev| match ev.kind { StrikeEventKind::FlightOff { flight, units } => Some((flight, units, ev.tick)), _ => None }).collect();
    assert_eq!(offs.len(), 2, "{offs:?}");
    assert_eq!((offs[0].0, offs[0].1, offs[1].0, offs[1].1), (0, 2, 1, 2));
    assert!(offs[1].2.0 >= 10 * MIN && offs[0].2.0 < MIN, "{offs:?}");
    // The threshold lowered by the player (journaled order, no delay): the held pair leaves.
    assert!(grounded(&e, h1));
    e.submit(Command::SetStrikePlan { id: held, plan: StrikePlanning { min_launch: 2, ..Default::default() } });
    e.run_until(Tick(11 * MIN + 300));
    assert!(!grounded(&e, h1) && !grounded(&e, h2), "released once the threshold is met");
    assert!(e.strike_events().iter().any(|ev| ev.mission == held && ev.kind == StrikeEventKind::Launched { have: 2 }));
}

#[test]
fn a_mission_without_flights_shows_its_actual_departure_once_gone() {
    // Point 23.2: launch threshold of two, no flights; B is scrambled (ready 10 min after joining).
    let txt = format!("{HEAD}{}{}{}\
        [[mission]]\nside = \"blue\"\nname = \"Pair\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = {{ lat = 55.0, lon = 18.5, radius_km = 5 }}\nunits = [\"A\"]\nalt = 3000\nmin_launch = 2\n\n\
        [[mission]]\nside = \"blue\"\nname = \"Free\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = {{ lat = 55.0, lon = 18.5, radius_km = 5 }}\nunits = [\"C\"]\nalt = 3000\n",
        su24("A", "Khrabrovo"), su24("B", "Khrabrovo"), su24("C", "Khrabrovo"));
    let l = load(&txt, &base()).unwrap();
    let (a, b, c) = (uid(&l, "A"), uid(&l, "B"), uid(&l, "C"));
    let mut e = l.engine;
    let (pair, free) = (mission(&e, "Pair"), mission(&e, "Free"));
    e.schedule(Tick(1), Command::HoldOnGround { unit: b, until: Tick(40 * MIN) });
    e.run_until(Tick(2));
    e.submit(Command::AssignMission { unit: b, mission: pair });
    minutes(&mut e, 5);
    // A mission without planning: its aircraft left when it became active.
    assert!(!grounded(&e, c));
    let g = &e.strike_schedule(free).unwrap().flights[0];
    assert!(g.departed && g.depart.is_some_and(|x| x.0 <= 2), "{g:?}");
    minutes(&mut e, 15);
    assert!(!grounded(&e, a) && !grounded(&e, b), "{:?} {:?}", e.unit(a).unwrap().task, e.unit(b).unwrap().task);
    let launched = e.strike_events().iter().find(|ev| ev.mission == pair && matches!(ev.kind, StrikeEventKind::Launched { .. })).expect("launched").tick;
    assert!(launched.0 >= 10 * MIN, "{launched:?}");
    let f = &e.strike_schedule(pair).unwrap().flights[0];
    assert!(f.departed, "{f:?}");
    assert_eq!(f.depart, Some(launched), "the actual departure, not the mission start nor now");
    // The departure stays put as time goes on.
    minutes(&mut e, 17);
    assert_eq!(e.strike_schedule(pair).unwrap().flights[0].depart, Some(launched));
}

/// Seconds after the chosen time on target at which each of the two aircraft (near, far) reaches
/// the edge of the zone, and the engine.
fn tot_pair(tot_min: u64) -> (f64, f64, Engine, u32) {
    let txt = format!("{HEAD}{}{}\
        [[mission]]\nside = \"blue\"\nname = \"Strike\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = {{ lat = 55.0, lon = 18.5, radius_km = 5 }}\nunits = [\"Near\", \"Far\"]\nalt = 3000\ntot_min = {tot_min}\n",
        su24("Near", "Khrabrovo"), su24("Far", "Far"));
    let l = load(&txt, &base()).unwrap();
    let (near, far) = (uid(&l, "Near"), uid(&l, "Far"));
    let mut e = l.engine;
    let m = mission(&e, "Strike");
    let edge = |e: &Engine, u: UnitId| { let x = e.unit(u).unwrap(); storm_core::engine::motion::distance(x.lat, x.lon, 55.0 * DEG, 18.5 * DEG) - 5_000.0 };
    let (mut tn, mut tf) = (None, None);
    let mut near_down_at_40 = false;
    for s in 1..(tot_min * 60 + 3600) {
        for _ in 0..100 { e.step(); }
        if s == 40 * 60 { near_down_at_40 = grounded(&e, near); }
        if tn.is_none() && edge(&e, near) < 1000.0 { tn = Some(s as f64); }
        if tf.is_none() && edge(&e, far) < 1000.0 { tf = Some(s as f64); }
        if tn.is_some() && tf.is_some() { break; }
    }
    if tot_min >= 60 { assert!(near_down_at_40, "the near aircraft waits on the ground for its departure"); }
    let t = (tot_min * 60) as f64;
    (tn.expect("near arrives") - t, tf.expect("far arrives") - t, e, m)
}

#[test]
fn a_chosen_time_on_target_is_met_by_two_aircraft_from_different_distances() {
    let (dn, df, e, m) = tot_pair(60);
    println!("near {dn:+.0} s, far {df:+.0} s");
    // Tolerance: 60 s (take-off and climb, speed trimmed once a second).
    assert!(dn.abs() <= 60.0 && df.abs() <= 60.0, "near {dn:+.0} s, far {df:+.0} s");
    assert_eq!(e.tot_late(m), None);
    assert_eq!(e.mission_tot(m), Some((Tick(60 * MIN), true)));
}

#[test]
fn a_time_on_target_out_of_reach_is_flagged_late_and_the_strike_still_runs() {
    let (dn, df, e, m) = tot_pair(12);
    // The far one (some 320 km, 22 min at transit speed) cannot be there at 12 min.
    let late = e.tot_late(m).expect("flagged late");
    assert!(late.0 > 5 * MIN, "{late:?}");
    assert!(e.strike_events().iter().any(|ev| ev.mission == m && matches!(ev.kind, StrikeEventKind::Late { .. })));
    assert!(df > 300.0 && dn.abs() <= 60.0, "the strike runs at the earliest: near {dn:+.0} s, far {df:+.0} s");
    let s = e.strike_schedule(m).unwrap();
    assert!(s.tot_chosen && s.late.is_some());
}

const SHIP_AND_AIR: &str = "\
    [[unit]]\nname = \"PC\"\nplatform = \"dbs:facility:command-bunker\"\nside = \"red\"\nlat = 55.0\nlon = 18.5\n\n\
    [[unit]]\nname = \"Dewey\"\nplatform = \"dbs:surface:arleigh-burke-iia\"\nside = \"blue\"\nlat = 56.0\nlon = 13.0\nstores = [{ weapon = \"dbs:munition:tomahawk-block-4\", count = 2 }]\n\n\
    [[planned_target]]\nside = \"blue\"\nunits = [\"PC\"]\n\n\
    [[mission]]\nside = \"blue\"\nname = \"Air\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.0, lon = 18.5, radius_km = 5 }\nunits = [\"Near\"]\nalt = 3000\ncoord = \"alpha\"\n\n\
    [[mission]]\nside = \"blue\"\nname = \"Sea\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.0, lon = 18.5, radius_km = 5 }\nunits = [\"Dewey\"]\ncoord = \"alpha\"\n\n\
    [[coord_group]]\nside = \"blue\"\nname = \"alpha\"\ntot_min = 70\n";

#[test]
fn a_ship_tomahawk_and_an_aircraft_of_one_group_arrive_together() {
    let txt = format!("{HEAD}{}{SHIP_AND_AIR}", su24("Near", "Khrabrovo"));
    let l = load(&txt, &base()).unwrap();
    let (near, dewey) = (uid(&l, "Near"), uid(&l, "Dewey"));
    let mut e = l.engine;
    let sea = mission(&e, "Sea");
    assert!(e.is_strike_launcher(dewey, storm_core::engine::sense::LAND));
    let start = e.unit(dewey).unwrap();
    let edge = |e: &Engine| { let x = e.unit(near).unwrap(); storm_core::engine::motion::distance(x.lat, x.lon, 55.0 * DEG, 18.5 * DEG) - 5_000.0 };
    let mut air_at = None;
    let mut hit_at = None;
    let mut fired_at = None;
    for s in 1..(100 * 60) {
        for _ in 0..100 { e.step(); }
        if air_at.is_none() && edge(&e) < 500.0 { air_at = Some(s as f64); }
        if fired_at.is_none() && e.engagements().iter().any(|ev| matches!(ev, Event::Launch { shooter, .. } if *shooter == dewey)) { fired_at = Some(s as f64); }
        if hit_at.is_none() && let Some(t) = e.engagements().iter().find_map(|ev| match ev { Event::Arrival { t, munition, .. } if e.engagements().iter().any(|x| matches!(x, Event::Launch { munition: m, shooter, .. } if m == munition && *shooter == dewey)) => Some(*t), _ => None }) {
            hit_at = Some(t.0 as f64 / 100.0);
        }
        if air_at.is_some() && hit_at.is_some() { break; }
    }
    let tot = 70.0 * 60.0;
    let (air, hit, fired) = (air_at.expect("aircraft arrives"), hit_at.expect("tomahawk arrives"), fired_at.expect("ship fires"));
    println!("fired {:.0} s, tomahawk {:+.0} s, aircraft {:+.0} s", fired, hit - tot, air - tot);
    // Tolerance: 90 s between the two, each within 90 s of the time on target (flight model of the
    // missile against its estimate, speed trimming of the aircraft).
    assert!((hit - air).abs() <= 90.0 && (hit - tot).abs() <= 90.0 && (air - tot).abs() <= 90.0, "tomahawk {:+.0} s, aircraft {:+.0} s", hit - tot, air - tot);
    assert!(fired < tot - 1200.0, "the ship fired well before (cruise missile): {fired:.0} s");
    // The ship did not sail to the zone.
    let now = e.unit(dewey).unwrap();
    assert!(storm_core::engine::motion::distance(start.lat, start.lon, now.lat, now.lon) < 2_000.0, "the ship stays where it is");
    let fires = e.fire_plans(sea);
    assert_eq!(fires.len(), 1);
    assert_eq!(fires[0].1.state, FireState::Fired);
    let s = e.strike_schedule(sea).unwrap();
    assert_eq!(s.launches.len(), 1);
    assert!(s.launches[0].fired && s.tot == Some(Tick(70 * MIN)));
    assert!(e.strike_events().iter().any(|ev| ev.mission == sea && matches!(ev.kind, StrikeEventKind::Fired { unit, .. } if unit == dewey)));
    assert!(matches!(e.unit(dewey).unwrap().motion, Motion::Sea(_)));
}

#[test]
fn planning_survives_a_save_and_replays_bit_for_bit() {
    let txt = format!("{HEAD}{}{SHIP_AND_AIR}", su24("Near", "Khrabrovo"));
    let mut e = load(&txt, &base()).unwrap().engine;
    let air = mission(&e, "Air");
    e.submit(Command::SetStrikePlan { id: air, plan: StrikePlanning { flight_size: 1, min_launch: 1, tot: None } });
    minutes(&mut e, 20);
    let snap = storm_core::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(r.strike_plan(air), StrikePlanning { flight_size: 1, min_launch: 1, tot: None });
    assert_eq!(r.group_tot(e.missions()[&air].links.coord.unwrap()), Some(Tick(70 * MIN)));
    minutes(&mut e, 40);
    minutes(&mut r, 40);
    assert_eq!(e.fingerprint(), r.fingerprint());
    // The planning order is journaled; replayed at its tick, it gives the same run.
    let j = *e.journal().iter().find(|j| matches!(j.command, Command::SetStrikePlan { .. })).expect("journaled");
    let mut x = load(&txt, &base()).unwrap().engine;
    x.schedule(j.tick, j.command);
    minutes(&mut x, 40);
    assert_eq!(x.fingerprint(), e.fingerprint());
}

#[test]
fn planning_keys_round_trip_and_are_checked() {
    let text = format!("{HEAD}{}{SHIP_AND_AIR}", su24("Near", "Khrabrovo"))
        .replace("units = [\"Near\"]\nalt = 3000\n", "units = [\"Near\"]\nalt = 3000\nflight_size = 2\nmin_launch = 1\ntot_min = 65\n");
    let once = to_toml(&parse(&text).unwrap()).unwrap();
    assert_eq!(to_toml(&parse(&once).unwrap()).unwrap(), once);
    for key in ["flight_size = 2", "min_launch = 1", "tot_min = 65", "[[coord_group]]", "tot_min = 70"] { assert!(once.contains(key), "{key} in\n{once}"); }
    let e = load(&once, &base()).unwrap().engine;
    let air = mission(&e, "Air");
    assert_eq!(e.strike_plan(air), StrikePlanning { flight_size: 2, min_launch: 1, tot: Some(Tick(65 * MIN)) });
    // The group's time on target comes before the mission's own.
    assert_eq!(e.mission_tot(air), Some((Tick(70 * MIN), true)));
    let err = |t: String| load(&t, &base()).err().unwrap_or_default();
    assert!(err(text.replace("tot_min = 65", "tot_min = -5")).contains("must not be negative"));
    assert!(err(text.replace("kind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.0, lon = 18.5, radius_km = 5 }\nunits = [\"Near\"]", "kind = \"patrouille-aerienne\"\nzone = { lat = 55.0, lon = 18.5, radius_km = 5 }\nunits = [\"Near\"]")).contains("needs a strike or SEAD"));
    assert!(err(text.replace("name = \"alpha\"\ntot_min = 70", "name = \"alpha\"\ntot_min = 70\nfoo = 1")).contains("unknown field"));
}

#[test]
fn the_ai_strikes_with_its_launchers_in_one_coordinated_package() {
    // Red AI (Russian doctrine): four Su-24M at Khrabrovo, a Karakurt with Kalibr at sea, blue
    // ground units known in the zone to destroy.
    let txt = "[scenario]\nname = \"ai\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 5\n\n\
        [[base]]\nname = \"Khrabrovo\"\nlat = 54.89\nlon = 20.59\nelevation_m = 50\n\n\
        [[unit]]\nname = \"R1\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"red\"\nbase = \"Khrabrovo\"\nstores = [{ weapon = \"dbs:munition:kh-29l\", count = 2 }]\n\n\
        [[unit]]\nname = \"R2\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"red\"\nbase = \"Khrabrovo\"\nstores = [{ weapon = \"dbs:munition:kh-29l\", count = 2 }]\n\n\
        [[unit]]\nname = \"R3\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"red\"\nbase = \"Khrabrovo\"\nstores = [{ weapon = \"dbs:munition:kh-29l\", count = 2 }]\n\n\
        [[unit]]\nname = \"R4\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"red\"\nbase = \"Khrabrovo\"\nstores = [{ weapon = \"dbs:munition:kh-29l\", count = 2 }]\n\n\
        [[unit]]\nname = \"Ship\"\nplatform = \"dbs:surface:karakurt\"\nside = \"red\"\nlat = 55.3\nlon = 19.5\nstores = [{ weapon = \"dbs:munition:3m-14\", count = 4 }]\n\n\
        [[unit]]\nname = \"B1\"\nplatform = \"dbs:facility:command-bunker\"\nside = \"blue\"\nlat = 54.6\nlon = 22.9\n\n\
        [[objective]]\nside = \"red\"\nname = \"Nord\"\nkind = \"detruire\"\nzone = { lat = 54.6, lon = 22.9, radius_km = 10 }\n\n\
        [[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"agressif\"\ndifficulty = \"veteran\"\nintel = [{ lat = 54.6, lon = 22.9, domain = \"terre\", count = 2, error_km = 1 }]\n";
    let l = load(txt, &base()).unwrap();
    let ship = uid(&l, "Ship");
    let mut e = l.engine;
    minutes(&mut e, 3);
    let log = || e.decisions().iter().map(|d| format!("{} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n");
    let strikes: Vec<_> = e.missions().values().filter(|m| m.side == 1 && matches!(m.kind, storm_core::engine::missions::MissionKind::Strike { .. })).cloned().collect();
    let lr = strikes.iter().find(|m| m.legs.contains_key(&ship)).unwrap_or_else(|| panic!("a strike with the ship\n{}", log()));
    let g = lr.links.coord.unwrap_or_else(|| panic!("coordinated\n{}", log()));
    let air = strikes.iter().find(|m| m.id != lr.id && m.links.coord == Some(g)).unwrap_or_else(|| panic!("with the aircraft\n{}", log()));
    assert!(air.legs.len() >= 2);
    assert!(e.group_tot(g).is_some_and(|t| t.0 > 15 * MIN), "time on target chosen\n{}", log());
    let p = e.strike_plan(air.id);
    // Russian doctrine: pairs, four aircraft before leaving (never more than the aircraft chosen).
    assert_eq!((p.flight_size, p.min_launch), (2, 4.min(air.legs.len() as u8)), "doctrine flights\n{}", log());
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.launchers|")), "{}", log());
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.package_tot|")), "{}", log());
    assert!(e.decisions().iter().any(|d| d.text.starts_with("@ai.flights|")), "{}", log());
}


