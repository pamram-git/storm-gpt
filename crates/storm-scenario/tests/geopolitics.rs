//! Geopolitics (lot P12.1): switch, territories, escalation requests, save and resume.

use storm_core::engine::{save::Snapshot, Command, Engine};
use storm_core::math::DEG;
use storm_scenario::file::{load, load_with, LoadOptions};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const KAL: &str = include_str!("../../../data/scenarios/ia-kaliningrad.toml");
const ON: LoadOptions = LoadOptions { space: false, geopolitics: true };

fn run(e: &mut Engine, ticks: u64) { for _ in 0..ticks { e.step(); } }

/// The Kaliningrad scenario with a geopolitics section.
fn with_geo(extra: &str) -> String { format!("{KAL}\n[geopolitics]\ndelay_h = 1.0\n{extra}") }

#[test]
fn without_the_section_or_the_option_nothing_changes() {
    let b = base();
    let mut a = load(KAL, &b).unwrap().engine;
    let mut c = load_with(KAL, &b, ON).unwrap().engine;
    let mut d = load_with(&with_geo(""), &b, LoadOptions { space: false, geopolitics: false }).unwrap().engine;
    assert!(!a.geopolitics_enabled() && !c.geopolitics_enabled() && !d.geopolitics_enabled());
    run(&mut a, 2000);
    run(&mut c, 2000);
    run(&mut d, 2000);
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.fingerprint(), d.fingerprint());
}

#[test]
fn territories_come_from_the_countries_of_the_units() {
    let b = base();
    let e = load_with(&with_geo(""), &b, ON).unwrap().engine;
    let g = e.geopolitics();
    assert!(g.enabled);
    assert!(g.territory[1].countries.contains(&"RU".to_string()), "red: {:?}", g.territory[1].countries);
    assert!(g.territory[0].countries.contains(&"PL".to_string()), "blue: {:?}", g.territory[0].countries);
    assert_eq!(g.owner(54.71 * DEG, 20.51 * DEG), Some(1), "Kaliningrad");
    assert_eq!(g.owner(53.5 * DEG, 21.0 * DEG), Some(0), "north-east Poland");
    assert_eq!(g.owner(55.5 * DEG, 19.0 * DEG), None, "Baltic Sea");
    assert_eq!(g.sides[0].allowed, 1);
}

#[test]
fn scenario_sets_levels_countries_and_polygons() {
    let b = base();
    let extra = "[[geopolitics.side]]\nside = \"blue\"\nlevel = \"conflit limité\"\nadd = [\"SE\"]\n\n\
                 [[geopolitics.side]]\nside = \"red\"\nlevel = 3\npolygon = [[[18.0, 55.0], [18.6, 55.0], [18.6, 55.4], [18.0, 55.4]]]\n";
    let e = load_with(&with_geo(extra), &b, ON).unwrap().engine;
    let g = e.geopolitics();
    assert_eq!((g.sides[0].allowed, g.sides[1].allowed), (2, 3));
    assert_eq!(g.owner(57.5 * DEG, 18.5 * DEG), Some(0), "Gotland, added to blue");
    assert_eq!(g.owner(55.2 * DEG, 18.3 * DEG), Some(1), "polygon at sea, added to red");
    assert!(load_with(&with_geo("[[geopolitics.side]]\nside = \"red\"\nlevel = \"guerre\"\n"), &b, ON).is_err());
    assert!(load_with(&with_geo("[[geopolitics.side]]\nside = \"red\"\nadd = [\"XX\"]\n"), &b, ON).is_err());
}

#[test]
fn escalation_is_granted_after_the_delay_or_refused_without_legitimacy() {
    let b = base();
    let mut e = load_with(&with_geo(""), &b, ON).unwrap().engine;
    e.submit(Command::RequestEscalation { side: 0 });
    run(&mut e, 200);
    assert!(e.geopolitics().sides[0].request.is_some());
    // A second request while one waits is refused.
    e.submit(Command::RequestEscalation { side: 0 });
    run(&mut e, 30 * 60 * 100);
    assert_eq!(e.geopolitics().sides[0].allowed, 1, "not before the delay (1 h)");
    run(&mut e, 31 * 60 * 100);
    assert_eq!(e.geopolitics().sides[0].allowed, 2);
    assert!(e.geopolitics().sides[0].request.is_none());
    // Going down is at once.
    e.submit(Command::RequestDeescalation { side: 0 });
    run(&mut e, 200);
    assert_eq!(e.geopolitics().sides[0].allowed, 1);
    // A threshold above the starting legitimacy: refused.
    let mut r = load_with(&with_geo("legitimacy_min = 90\n"), &b, ON).unwrap().engine;
    r.submit(Command::RequestEscalation { side: 1 });
    run(&mut r, 61 * 60 * 100 + 1000);
    assert_eq!(r.geopolitics().sides[1].allowed, 1);
    use storm_core::engine::geopol::GeoKind;
    assert!(r.geopolitics().events.iter().any(|ev| ev.kind == GeoKind::Refused && ev.side == 1));
}

#[test]
fn geopolitics_survives_save_and_replay() {
    let b = base();
    let mut a = load_with(&with_geo(""), &b, ON).unwrap().engine;
    a.submit(Command::RequestEscalation { side: 1 });
    run(&mut a, 3000);
    let snap = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    c.set_land(a.land());
    assert_eq!(c.geopolitics(), a.geopolitics());
    run(&mut a, 61 * 60 * 100);
    run(&mut c, 61 * 60 * 100);
    assert_eq!(a.geopolitics().sides[1].allowed, 2);
    assert_eq!(a.fingerprint(), c.fingerprint());
}

// --- Lot P12.2: caps on fire ---------------------------------------------------------------

const SUW: &str = include_str!("../../../data/scenarios/suwalki-bataillon.toml");

fn suwalki(levels: (u8, u8)) -> Engine {
    let text = format!("{SUW}\n[geopolitics]\n[[geopolitics.side]]\nside = \"blue\"\nlevel = {}\n[[geopolitics.side]]\nside = \"red\"\nlevel = {}\n", levels.0, levels.1);
    load_with(&text, &base(), ON).unwrap().engine
}

/// Shots at units or points (not at munitions).
fn shots(e: &Engine) -> Vec<storm_core::engine::UnitId> {
    use storm_core::engine::weapons::{Aim, Event};
    e.engagements().iter().filter_map(|ev| match ev {
        Event::Launch { shooter, aim, .. } if !matches!(aim, Aim::Munition(_)) => Some(*shooter),
        Event::DirectShot { shooter, .. } => Some(*shooter),
        _ => None,
    }).collect()
}

#[test]
fn in_crisis_automatic_fire_holds() {
    let mut e = suwalki((1, 1));
    assert_eq!(e.geo_zone(54.2 * DEG, 22.9 * DEG), 1, "north of Suwałki is Polish");
    run(&mut e, 10 * 60 * 100);
    assert!(shots(&e).is_empty(), "{} shots", shots(&e).len());
    assert!(e.geopolitics().events.is_empty());
}

#[test]
fn at_the_top_level_fire_is_as_without_geopolitics() {
    let b = base();
    let mut free = load(SUW, &b).unwrap().engine;
    let mut top = suwalki((4, 4));
    run(&mut free, 10 * 60 * 100);
    run(&mut top, 10 * 60 * 100);
    assert!(!shots(&free).is_empty());
    assert_eq!(free.engagements(), top.engagements());
    assert_eq!(top.geopolitics().sides[0].oversteps + top.geopolitics().sides[1].oversteps, 0);
}

#[test]
fn red_on_polish_soil_holds_at_limited_conflict_but_blue_fires() {
    let mut e = suwalki((2, 2));
    run(&mut e, 25 * 60 * 100);
    let side = |id: storm_core::engine::UnitId| e.unit(id).map(|u| u.side);
    let s = shots(&e);
    assert!(s.iter().any(|&id| side(id) == Some(0)), "blue fires on red forces on its soil");
    // Red only returns fire at the units that fired on it (self-defence), never first.
    let first_red = e.engagements().iter().position(|ev| matches!(ev, storm_core::engine::weapons::Event::DirectShot { shooter, .. } if side(*shooter) == Some(1)));
    let first_blue = e.engagements().iter().position(|ev| matches!(ev, storm_core::engine::weapons::Event::DirectShot { shooter, .. } if side(*shooter) == Some(0)));
    if let (Some(r), Some(b)) = (first_red, first_blue) { assert!(b < r, "red fired first"); }
    assert_eq!(e.geopolitics().sides[1].oversteps, 0);
}

#[test]
fn an_explicit_attack_oversteps_and_frees_the_adversary() {
    use storm_core::engine::geopol::GeoKind;
    let mut e = suwalki((1, 1));
    run(&mut e, 3 * 60 * 100);
    // A blue vehicle ordered to attack a red contact.
    let pic = e.picture(0);
    let tr = pic.tracks.values().find(|tr| e.unit(tr.src).is_some_and(|u| u.side == 1 && u.alive)).expect("a red contact").clone();
    let d = |u: &storm_core::engine::Unit| storm_core::engine::motion::distance(u.lat, u.lon, tr.lat, tr.lon);
    let mut blue: Vec<_> = e.units().into_iter().filter(|u| u.side == 0 && u.alive && u.alt < 100.0 && e.can_attack(u.id, tr.contact)).collect();
    blue.sort_by(|a, b| d(a).total_cmp(&d(b)));
    let shooter = blue.first().map(|u| u.id).expect("a blue shooter");
    e.submit(Command::Attack { unit: shooter, contact: tr.contact });
    run(&mut e, 12 * 60 * 100);
    let g = e.geopolitics();
    assert!(g.sides[0].oversteps > 0);
    assert!(g.events.iter().any(|ev| ev.side == 0 && ev.kind == GeoKind::Overstep && ev.level == 2));
    assert!(g.events.iter().any(|ev| ev.side == 1 && ev.kind == GeoKind::Reciprocal && ev.level == 2));
    assert_eq!(g.sides[1].allowed, 2);
    assert_eq!(g.sides[0].allowed, 1, "the shooter's own level does not change");
}


#[test]
fn caps_resume_bit_for_bit() {
    let mut a = suwalki((2, 1));
    run(&mut a, 12 * 60 * 100);
    let snap = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    c.set_land(a.land());
    run(&mut a, 10 * 60 * 100);
    run(&mut c, 10 * 60 * 100);
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.engagements(), c.engagements());
}

// --- Lot P12.3: gauges, decisions, scenario events -----------------------------------------

#[test]
fn decisions_move_the_gauges_and_reload() {
    use storm_core::engine::geopol::{LEGITIMACY, OPINION};
    let b = base();
    let mut e = load_with(&with_geo(""), &b, ON).unwrap().engine;
    e.submit(Command::GeoDecision { side: 0, kind: 0 });
    run(&mut e, 1100);
    assert!((e.geopolitics().sides[0].gauges[OPINION] - 65.0).abs() < 0.1, "{:?}", e.geopolitics().sides[0].gauges);
    // Reloading: a second statement is refused.
    e.submit(Command::GeoDecision { side: 0, kind: 0 });
    run(&mut e, 1100);
    assert!(e.geopolitics().sides[0].gauges[OPINION] < 65.1);
    // The diplomatic step comes 4 h later.
    e.submit(Command::GeoDecision { side: 1, kind: 1 });
    run(&mut e, 3 * 3600 * 100);
    assert!(e.geopolitics().sides[1].gauges[LEGITIMACY] < 60.1);
    run(&mut e, 3600 * 100 + 1100);
    assert!(e.geopolitics().sides[1].gauges[LEGITIMACY] > 63.0, "{:?}", e.geopolitics().sides[1].gauges);
    assert!(e.political_scores().is_some());
}

#[test]
fn an_overstep_costs_and_the_victim_gains() {
    use storm_core::engine::geopol::{COHESION, LEGITIMACY};
    let mut e = suwalki((1, 1));
    run(&mut e, 3 * 60 * 100);
    let pic = e.picture(0);
    let tr = pic.tracks.values().find(|tr| e.unit(tr.src).is_some_and(|u| u.side == 1 && u.alive)).expect("a red contact").clone();
    let d = |u: &storm_core::engine::Unit| storm_core::engine::motion::distance(u.lat, u.lon, tr.lat, tr.lon);
    let mut blue: Vec<_> = e.units().into_iter().filter(|u| u.side == 0 && u.alive && u.alt < 100.0 && e.can_attack(u.id, tr.contact)).collect();
    blue.sort_by(|a, b| d(a).total_cmp(&d(b)));
    e.submit(Command::Attack { unit: blue[0].id, contact: tr.contact });
    run(&mut e, 12 * 60 * 100);
    let g = e.geopolitics();
    assert!(g.sides[0].gauges[LEGITIMACY] < 52.0 && g.sides[0].gauges[COHESION] < 67.0, "blue {:?}", g.sides[0].gauges);
    assert!(g.sides[1].gauges[LEGITIMACY] > 63.0, "red {:?}", g.sides[1].gauges);
}

#[test]
fn scenario_events_message_reinforce_join_and_end() {
    let b = base();
    let extra = "[[geopolitics.event]]\nname = \"Renfort\"\nat_h = 0.5\nmessage = \"Le Sentry arrive\"\nreinforce = [\"Sentry\"]\n\n\
                 [[geopolitics.event]]\nname = \"Suède\"\nat_h = 1.0\nside = \"blue\"\njoin = \"SE\"\n\n\
                 [[geopolitics.event]]\nname = \"Médiation\"\nside = \"blue\"\nlevel_at_least = 2\nend = \"draw\"\n";
    let mut e = load_with(&with_geo(extra), &b, ON).unwrap().engine;
    let n0 = e.units().len();
    assert_eq!(e.geopolitics().reserve.len(), 1);
    assert_eq!(e.geo_zone(57.5 * DEG, 18.5 * DEG), 3, "Gotland neutral");
    run(&mut e, 29 * 60 * 100);
    assert_eq!(e.units().len(), n0);
    run(&mut e, 2 * 60 * 100);
    assert_eq!(e.units().len(), n0 + 1, "the Sentry came in");
    assert!(e.geopolitics().reserve.is_empty());
    run(&mut e, 31 * 60 * 100);
    assert_eq!(e.geo_zone(57.5 * DEG, 18.5 * DEG), 1, "Sweden joined blue");
    // Blue reaches level 2: the mediation ends the scenario in a draw.
    assert!(e.ended().is_none());
    e.submit(Command::RequestEscalation { side: 0 });
    run(&mut e, 61 * 60 * 100);
    let end = e.ended().expect("ended");
    assert_eq!(end.reason, storm_core::engine::ends::EndReason::Event { winner: None });
    assert!(load_with(&with_geo("[[geopolitics.event]]\nname = \"x\"\nat_h = 1\nreinforce = [\"Personne\"]\n"), &b, ON).is_err());
}

#[test]
fn low_gauges_defect_the_allies_and_defeat_politically() {
    use storm_core::engine::weapons::RoeLevel;
    let b = base();
    let extra = "[[geopolitics.side]]\nside = \"blue\"\ncohesion = 32\nopinion = 20\n\n\
                 [[geopolitics.event]]\nname = \"Doutes\"\nat_h = 0.1\nside = \"blue\"\nchange = { cohesion = -5 }\n\n\
                 [[geopolitics.event]]\nname = \"Scandale\"\nat_h = 0.2\nside = \"blue\"\nchange = { opinion = -10 }\n";
    let mut e = load_with(&with_geo(extra), &b, ON).unwrap().engine;
    let allies = e.geopolitics().allies[0].clone();
    assert!(!allies.is_empty(), "blue has allies");
    run(&mut e, 7 * 60 * 100);
    assert!(e.geopolitics().sides[0].defected);
    assert!(allies.iter().all(|id| e.roe(*id) == Some(RoeLevel::Hold) || e.unit(*id).is_none()));
    run(&mut e, 7 * 60 * 100);
    let end = e.ended().expect("political defeat");
    assert_eq!(end.reason, storm_core::engine::ends::EndReason::Political { side: 0 });
    assert_eq!(e.verdict().winner, Some(1));
}

#[test]
fn reserve_and_events_survive_save() {
    let b = base();
    let extra = "[[geopolitics.event]]\nname = \"Renfort\"\nat_h = 0.5\nreinforce = [\"Sentry\"]\n";
    let mut a = load_with(&with_geo(extra), &b, ON).unwrap().engine;
    run(&mut a, 10 * 60 * 100);
    let snap = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    c.set_land(a.land());
    run(&mut a, 30 * 60 * 100);
    run(&mut c, 30 * 60 * 100);
    assert_eq!(a.units().len(), c.units().len());
    assert_eq!(a.fingerprint(), c.fingerprint());
}
