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
    // Same fire; with geopolitics on, the log also tells the unit behind each contact fired at
    // (`Event::Aimed`, bookkeeping of the escalation check).
    let fire = |e: &Engine| e.engagements().iter().filter(|ev| !matches!(ev, storm_core::engine::weapons::Event::Aimed { .. })).copied().collect::<Vec<_>>();
    assert!(top.engagements().len() > fire(&top).len(), "contacts fired at are told");
    assert_eq!(fire(&free), fire(&top));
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

// --- Lot P12.4: cyber operations -----------------------------------------------------------

fn suwalki_cyber(levels: (u8, u8), extra: &str) -> Engine {
    let text = format!("{SUW}\n[geopolitics]\ncyber = {{ blue = 6 }}\n{extra}[[geopolitics.side]]\nside = \"blue\"\nlevel = {}\n[[geopolitics.side]]\nside = \"red\"\nlevel = {}\n", levels.0, levels.1);
    load_with(&text, &base(), ON).unwrap().engine
}

/// Red contacts of the blue picture, by unit.
fn red_contacts(e: &Engine) -> Vec<(u32, storm_core::engine::UnitId)> {
    let mut v: Vec<_> = e.picture(0).tracks.values().filter(|tr| e.unit(tr.src).is_some_and(|u| u.side == 1 && u.alive)).map(|tr| (tr.contact, tr.src)).collect();
    v.sort();
    v
}

/// Whether operation `id` succeeds (the same draw as the engine).
fn succeeds(e: &Engine, id: u32, chance: f64) -> bool {
    storm_core::rng::uniform(e.seed(), storm_core::rng::Stream::Cyber, u64::from(id), 0, 0) < chance
}

#[test]
fn cyber_operations_prepare_draw_and_act() {
    use storm_core::engine::cyber::{CyberKind, OpState};
    // In crisis nobody fires: the targets live.
    let mut e = suwalki_cyber((1, 1), "");
    run(&mut e, 3 * 60 * 100);
    let reds = red_contacts(&e);
    assert!(reds.len() >= 3);
    // One of each kind that the targets allow: reconnaissance, network cut, radar.
    // Distinct targets (an earlier operation on the same target lowers the chance).
    for kind in [1u8, 3, 0] {
        for &(c, src) in &reds {
            if e.cyber().ops.iter().any(|o| o.target == src) { continue; }
            let n = e.cyber().ops.len();
            e.submit(Command::CyberStart { side: 0, kind, contact: c });
            run(&mut e, 2);
            if e.cyber().ops.len() > n { break; }
        }
    }
    let ops = e.cyber().ops.clone();
    assert!(ops.iter().any(|o| o.kind == CyberKind::Recon));
    assert!(ops.iter().any(|o| o.kind == CyberKind::NetworkCut), "a red unit with a network");
    assert!(ops.iter().all(|o| o.state == OpState::Preparing && (o.chance - 0.6).abs() < 1e-9));
    // An unknown kind or contact is refused.
    e.submit(Command::CyberStart { side: 0, kind: 9, contact: reds[0].0 });
    e.submit(Command::CyberStart { side: 0, kind: 0, contact: 999_999 });
    run(&mut e, 2);
    assert_eq!(e.cyber().ops.len(), ops.len());
    // Reconnaissance and network cut: ready after 1 h and 2 h; check while the effects run.
    run(&mut e, 2 * 3600 * 100 + 200);
    for o in e.cyber().ops.clone() {
        let ok = succeeds(&e, o.id, o.chance);
        match o.kind {
            CyberKind::Recon => {
                assert_eq!(matches!(o.state, OpState::Active { .. }), ok, "recon {o:?}");
                if ok { assert!(e.picture(0).tracks.values().any(|tr| tr.src == o.target && e.tick().0 - tr.last.0 < 200)); }
            }
            CyberKind::NetworkCut => {
                assert_eq!(matches!(o.state, OpState::Active { .. }), ok, "cut {o:?}");
                assert_eq!(e.cyber().cut_families(1).contains(&o.family), ok);
            }
            CyberKind::Radar => assert_eq!(o.state, OpState::Preparing),
            _ => {}
        }
    }
    // Radar: ready after 3 h; its sensors are off while it lasts.
    run(&mut e, 3600 * 100);
    for o in e.cyber().ops.clone().into_iter().filter(|o| o.kind == CyberKind::Radar) {
        let ok = succeeds(&e, o.id, o.chance);
        assert_eq!(matches!(o.state, OpState::Active { .. }), ok);
        if ok { assert!(e.fits(o.target).iter().all(|f| !f.on)); }
    }
}

#[test]
fn repeated_operations_lose_chance_and_teams_limit() {
    let mut e = suwalki_cyber((2, 2), "");
    run(&mut e, 3 * 60 * 100);
    let c = red_contacts(&e)[0].0;
    for _ in 0..3 { e.submit(Command::CyberStart { side: 0, kind: 0, contact: c }); }
    run(&mut e, 2);
    let ch: Vec<f64> = e.cyber().ops.iter().map(|o| o.chance).collect();
    assert_eq!(ch.len(), 3);
    assert!((ch[1] - 0.4).abs() < 1e-9 && (ch[2] - 0.2).abs() < 1e-9, "{ch:?}");
    // Red has the default 2 teams: a third preparation is refused.
    run(&mut e, 60 * 100);
    let pic = e.picture(1);
    let blue: Vec<u32> = pic.tracks.values().filter(|tr| e.unit(tr.src).is_some_and(|u| u.side == 0)).map(|tr| tr.contact).collect();
    if blue.len() >= 3 {
        for &b in &blue[..3] { e.submit(Command::CyberStart { side: 1, kind: 0, contact: b }); }
        run(&mut e, 2);
        assert_eq!(e.cyber().ops.iter().filter(|o| o.side == 1).count(), 2);
    }
    // Cancelling a preparation frees the team.
    let id = e.cyber().ops[0].id;
    e.submit(Command::CyberCancel { id });
    run(&mut e, 2);
    assert_eq!(e.cyber().ops[0].state, storm_core::engine::cyber::OpState::Cancelled);
}

#[test]
fn only_an_attributed_operation_oversteps_and_costs() {
    use storm_core::engine::geopol::{GeoKind, LEGITIMACY};
    let mut e = suwalki_cyber((1, 1), "");
    run(&mut e, 3 * 60 * 100);
    for &(c, _) in &red_contacts(&e) { e.submit(Command::CyberStart { side: 0, kind: 1, contact: c }); }
    run(&mut e, 2 * 3600 * 100 + 300);
    let detected = |e: &Engine| e.cyber().ops.iter().filter(|o| o.detected).count();
    let attributed_now = e.cyber().ops.iter().any(|o| o.attributed == Some(true));
    assert!(!attributed_now, "not before 4 h");
    // Nothing counts for the escalation before an attribution.
    assert!(!e.geopolitics().events.iter().any(|ev| ev.kind == GeoKind::Overstep));
    let ops = e.cyber().ops.clone();
    for o in &ops {
        let ok = succeeds(&e, o.id, o.chance);
        let p = if ok { 0.5 } else { 0.7 };
        assert_eq!(o.detected, storm_core::rng::uniform(e.seed(), storm_core::rng::Stream::Cyber, u64::from(o.id), 1, 0) < p);
    }
    run(&mut e, 4 * 3600 * 100 + 300);
    let attributed: Vec<_> = e.cyber().ops.iter().filter(|o| o.attributed == Some(true)).cloned().collect();
    for o in e.cyber().ops.iter().filter(|o| o.detected) {
        assert_eq!(o.attributed == Some(true), storm_core::rng::uniform(e.seed(), storm_core::rng::Stream::Cyber, u64::from(o.id), 2, 0) < 0.6);
    }
    let overstep = e.geopolitics().events.iter().any(|ev| ev.side == 0 && ev.kind == GeoKind::Overstep && ev.level == 2);
    assert_eq!(!attributed.is_empty(), overstep, "{} detected, {} attributed", detected(&e), attributed.len());
    if !attributed.is_empty() { assert!(e.geopolitics().sides[0].gauges[LEGITIMACY] < 50.0, "{:?}", e.geopolitics().sides[0].gauges); }
}

#[test]
fn defensive_posture_takes_a_team_and_slows_own_orders() {
    let mut e = suwalki_cyber((1, 1), "");
    e.submit(Command::SetCyberPosture { side: 1, level: 2 });
    run(&mut e, 3 * 60 * 100);
    assert_eq!(e.cyber().posture[1], 2);
    assert_eq!(e.cyber().busy(1), 1);
    assert!((e.cyber().command_delay(1) - 180.0).abs() < 1e-9);
    // Red keeps one free team of its two.
    let pic = e.picture(1);
    let blue: Vec<u32> = pic.tracks.values().filter(|tr| e.unit(tr.src).is_some_and(|u| u.side == 0)).map(|tr| tr.contact).collect();
    if blue.len() >= 2 {
        for &b in &blue[..2] { e.submit(Command::CyberStart { side: 1, kind: 0, contact: b }); }
        run(&mut e, 2);
        assert_eq!(e.cyber().ops.iter().filter(|o| o.side == 1).count(), 1);
    }
    e.submit(Command::SetCyberPosture { side: 1, level: 3 });
    run(&mut e, 2);
    assert_eq!(e.cyber().posture[1], 2, "an unknown posture is refused");
}

#[test]
fn cyber_survives_save() {
    let mut a = suwalki_cyber((2, 2), "");
    run(&mut a, 3 * 60 * 100);
    for &(c, _) in red_contacts(&a).iter().take(3) { a.submit(Command::CyberStart { side: 0, kind: 1, contact: c }); }
    run(&mut a, 60 * 100);
    let snap = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    c.set_land(a.land());
    run(&mut a, 2 * 3600 * 100);
    run(&mut c, 2 * 3600 * 100);
    assert_eq!(a.cyber(), c.cyber());
    assert_eq!(a.fingerprint(), c.fingerprint());
}

// --- Lot P12.6: what the interface shows ----------------------------------------------------

#[test]
fn the_view_shows_levels_gauges_decisions_alerts_and_territories() {
    use storm_scenario::geo_view::{territories, view};
    use storm_scenario::i18n::Lang;
    let b = base();
    let extra = "[[geopolitics.side]]\nside = \"blue\"\nopinion = 22\n\n[[geopolitics.event]]\nname = \"Ultimatum\"\nat_h = 0.05\nmessage = \"Ultimatum\"\n";
    let mut e = load_with(&with_geo(extra), &b, ON).unwrap().engine;
    let names = std::collections::BTreeMap::new();
    let pname = |_: u32| String::from("?");
    let v = view(&e, &names, &pname, Some(0), Lang::Fr);
    assert!(v.enabled && v.decisions.len() == 3 && v.allowed == [1, 1] && v.teams == 2);
    assert_eq!(v.level_names[0], "crise");
    assert!(v.alerts.iter().any(|a| a.key == "gauge:opinion"), "{:?}", v.alerts);
    e.submit(Command::GeoDecision { side: 0, kind: 2 });
    run(&mut e, 4 * 60 * 100);
    let v = view(&e, &names, &pname, Some(0), Lang::En);
    assert!(v.decisions[2].ready_in_s > 11.0 * 3600.0);
    assert!(v.alerts.iter().any(|a| a.kind == "geo_event" && a.text == "Ultimatum"));
    assert!(v.scores.is_none() && view(&e, &names, &pname, None, Lang::En).scores.is_some());
    let parts = territories(&e);
    assert!(parts.iter().any(|p| p.side == 0) && parts.iter().any(|p| p.side == 1) && parts.iter().any(|p| p.side == 2));
    assert!(parts.iter().flat_map(|p| &p.rings).all(|r| r.len() >= 4 && r[0] == r[r.len() - 1]));
}

// --- Lot P12.7: the AI ------------------------------------------------------------------------

const AIAI: &str = include_str!("../../../data/scenarios/test-ia-contre-ia.toml");

fn ai_vs_ai() -> Engine {
    let text = AIAI.replacen("difficulty = \"veteran\"", "difficulty = \"expert\"", 1);
    let text = format!("{text}\n[geopolitics]\ndelay_h = 0.25\n");
    load_with(&text, &base(), ON).unwrap().engine
}

#[test]
fn the_ai_never_oversteps_asks_by_profile_and_uses_cyber() {
    use storm_core::engine::geopol::GeoKind;
    let mut e = ai_vs_ai();
    assert_eq!(e.geopolitics().ai, [true, true]);
    run(&mut e, 3 * 3600 * 100);
    let g = e.geopolitics();
    // Shots and cyber of the AI stay under the allowed level: no overstep at all.
    assert_eq!(g.sides[0].oversteps + g.sides[1].oversteps + g.sides[0].neutral_strikes + g.sides[1].neutral_strikes, 0, "{:?}", g.events);
    // The cautious blue commander never asks; the aggressive red one does once engaged.
    assert!(!g.events.iter().any(|ev| ev.side == 0 && ev.kind == GeoKind::Requested));
    let red_asked = g.events.iter().any(|ev| ev.side == 1 && ev.kind == GeoKind::Requested);
    let red_ops = e.cyber().ops.iter().filter(|o| o.side == 1).count();
    println!("red asked {red_asked}, red cyber operations {red_ops}, levels {:?}", [g.sides[0].allowed, g.sides[1].allowed]);
    assert!(red_asked, "{:?}", g.events);
    assert!(red_ops > 0, "the expert red AI uses its cyber teams");
}

#[test]
fn the_ai_with_geopolitics_resumes_bit_for_bit() {
    let mut a = ai_vs_ai();
    run(&mut a, 3600 * 100);
    let snap = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    c.set_land(a.land());
    run(&mut a, 3600 * 100);
    run(&mut c, 3600 * 100);
    assert_eq!(a.fingerprint(), c.fingerprint());
}

#[test]
fn the_crisis_scenario_loads_with_its_events_and_fires_the_ultimatum() {
    let b = base();
    let src = include_str!("../../../data/scenarios/crise-baltique.toml");
    let mut e = load_with(src, &b, ON).unwrap().engine;
    let g = e.geopolitics();
    assert!(g.enabled);
    assert_eq!([g.sides[0].allowed, g.sides[1].allowed], [1, 1]);
    let names: Vec<&str> = g.scenario_events.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Ultimatum", "Seconde compagnie", "La Suède s'engage", "Médiation"]);
    run(&mut e, 95 * 60 * 100);
    let g = e.geopolitics();
    assert!(g.scenario_events[0].fired.is_some(), "the ultimatum fires at H+1:30");
    assert!(g.scenario_events[1].fired.is_none());
}
