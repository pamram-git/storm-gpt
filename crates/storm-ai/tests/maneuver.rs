//! Lot M27 (point 7.6): operational manoeuvre of the AI's ground forces — fix and outflank,
//! reserve, chained phases, withdrawal — each switchable by the doctrine, from the side's picture only.

use storm_ai::{attach, attach_tuned, doctrine::Tuning, Config, Difficulty, Doctrine, Profile};
use storm_core::engine::missions::{Objective, ObjectiveKind, Zone};
use storm_core::engine::sense::{Emitter, Fit, SensorKind, SensorModel, Signature, LAND};
use storm_core::engine::{Command, Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::time::Tick;

struct Flat;
impl storm_core::ground::Land for Flat {
    fn elevation(&self, _lat: f64, _lon: f64) -> f64 { 0.0 }
    fn cover(&self, _lat: f64, _lon: f64) -> storm_core::ground::Cover { storm_core::ground::Cover::Grass }
}

fn tracked() -> storm_core::ground::GroundModel {
    const KT: f64 = 1852.0 / 3600.0;
    storm_core::ground::GroundModel { tracked: true, road_speed: 60.0 / 3.6, fuel_max: 1100.0,
        rows: vec![(5.0 * KT, 0.74 / 60.0), (15.0 * KT, 0.92 / 60.0), (24.0 * KT, 1.75 / 60.0), (32.0 * KT, 3.47 / 60.0)] }
}

/// Flat ground at 55° N 20° E; side 1 to the AI. Units carry no weapons (nothing is destroyed).
struct World { e: Engine, g: u32, sig: u32 }

impl World {
    fn new() -> World {
        let mut e = Engine::new(11);
        e.set_land(std::sync::Arc::new(Flat));
        e.set_start(storm_core::astro::unix_time(2027, 6, 21, 11, 0, 0.0));
        let g = e.add_ground_model(tracked());
        let sig = e.add_signature(Signature { rcs: [10.0; 4], visual: [6000.0; 4], visual_class: [4000.0; 4], ..Default::default() });
        World { e, g, sig }
    }
    fn tank(&mut self, id: u32, side: u8, lat: f64, lon: f64) -> UnitId {
        self.e.spawn(UnitSpec { id: UnitId(id), side, platform: 30, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 15.0,
            motion: Motion::Ground(self.g), spd: 0.0, fuel: 1000.0, home: None }).unwrap();
        self.e.set_signature(UnitId(id), self.sig).unwrap();
        UnitId(id)
    }
    /// A formation of `n` tanks of side 1 from unit `first`, in a row eastwards.
    fn formation(&mut self, name: &str, first: u32, n: u32, lat: f64, lon: f64) -> u32 {
        let ids: Vec<UnitId> = (0..n).map(|k| self.tank(first + k, 1, lat, lon + 0.003 * f64::from(k))).collect();
        self.e.add_formation(name, ids)
    }
    /// An airborne radar of side 1 over (lat, lon), seeing land targets within `km`.
    fn radar(&mut self, lat: f64, lon: f64, km: f64) {
        self.e.spawn(UnitSpec { id: UnitId(1), side: 1, platform: 60, lat: lat * DEG, lon: lon * DEG, alt: 8000.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
        let r = self.e.add_sensor_model(SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: LAND, range_max: km * 1000.0, scan: 1.0, accuracy_range: 50.0,
            accuracy_angle: 0.001, emitter: Some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: storm_core::math::PI }),
            esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: None, sonar: None });
        self.e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    }
    #[allow(clippy::too_many_arguments)]
    fn objective(&mut self, id: u32, name: &str, take: bool, lat: f64, lon: f64, km: f64, value: f64) {
        let zone = Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 };
        let kind = if take { ObjectiveKind::Take { zone } } else { ObjectiveKind::Hold { zone } };
        self.e.add_objective(Objective { id, side: 1, name: name.into(), kind, value, phase: 1 }).unwrap();
    }
    fn ai(&mut self, doctrine: Doctrine, tune: Option<fn(&mut Tuning)>) {
        let cfg = Config { doctrine, profile: Profile::Methodical, difficulty: Difficulty::Expert };
        match tune { Some(f) => attach_tuned(&mut self.e, 1, cfg, f), None => attach(&mut self.e, 1, cfg) }
    }
    fn ai_profile(&mut self, doctrine: Doctrine, profile: Profile, tune: Option<fn(&mut Tuning)>) {
        let cfg = Config { doctrine, profile, difficulty: Difficulty::Expert };
        match tune { Some(f) => attach_tuned(&mut self.e, 1, cfg, f), None => attach(&mut self.e, 1, cfg) }
    }
    fn run_min(&mut self, m: u64) { let t = self.e.tick().0; self.e.run_until(Tick(t + 6000 * m)); }
    fn has(&self, text: &str) -> bool { self.e.decisions().iter().any(|d| d.text.starts_with(text)) }
    fn log(&self) -> String { self.e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }
    /// Centre (degrees) of `n` units from `first`.
    fn centre(&self, first: u32, n: u32) -> (f64, f64) {
        let us: Vec<_> = (0..n).filter_map(|k| self.e.unit(UnitId(first + k))).collect();
        let k = us.len() as f64;
        (us.iter().map(|u| u.lat).sum::<f64>() / k / DEG, us.iter().map(|u| u.lon).sum::<f64>() / k / DEG)
    }
}

fn km_between(a: (f64, f64), b: (f64, f64)) -> f64 { storm_core::engine::motion::distance(a.0 * DEG, a.1 * DEG, b.0 * DEG, b.1 * DEG) / 1000.0 }

// ---- 1. Fix and outflank ----

/// Russian (8 km flank): three formations 11 km south of the objective, one enemy tank on it, a
/// second enemy (when `right`) near the right-hand flank waypoint; `hidden`: an enemy group on the
/// left beyond the radar's reach. "Avant" (west) and "Centre" attack, "Arriere" (south) is the
/// reserve. The commander takes over after 2 min.
fn flank_world(right: bool, hidden: bool, tune: Option<fn(&mut Tuning)>) -> World {
    let mut w = World::new();
    w.formation("Avant", 20, 3, 55.20, 19.995);
    w.formation("Centre", 30, 3, 55.20, 20.010);
    w.formation("Arriere", 40, 3, 55.17, 20.0);
    w.objective(1, "Prendre la crete", true, 55.30, 20.0, 2.0, 10.0);
    w.tank(50, 0, 55.30, 20.0);
    if right { w.tank(51, 0, 55.25, 20.14); }
    if hidden { for k in 0..6 { w.tank(60 + k, 0, 55.25, 19.78 + 0.002 * f64::from(k)); } }
    w.radar(55.25, 20.0, 10.5);
    // The commander takes over once the radar has built the picture.
    w.run_min(2);
    w.ai(Doctrine::Russia, tune);
    w
}

#[test]
fn the_main_effort_goes_by_the_flank_the_picture_shows_weaker() {
    let mut w = flank_world(true, false, None);
    w.run_min(1);
    assert!(w.has("@ai.op_start|Prendre la crete|1|1|1"), "{}", w.log());
    assert!(w.has("@ai.flank|Prendre la crete|~ai.side.left|"), "{}", w.log());
    // "Avant", the most western, goes out west by the waypoint; "Centre" attacks at once.
    let mut west = f64::INFINITY;
    for _ in 0..20 { w.run_min(1); west = west.min(w.centre(20, 3).1); }
    assert!(west < 19.90, "flank formation went west to {west}\n{}", w.log());
    assert!(w.centre(30, 3).1 > 19.98, "{:?}", w.centre(30, 3));
    // It then turns in on the objective.
    w.run_min(25);
    assert!(w.has("@ai.flank_turn|Avant|Prendre la crete|"), "{}", w.log());
    assert!(km_between(w.centre(20, 3), (55.30, 20.0)) < 4.0, "{:?}\n{}", w.centre(20, 3), w.log());
    // Without the enemy on the right, the right flank (tie).
    let mut v = flank_world(false, false, None);
    v.run_min(1);
    assert!(v.has("@ai.flank|Prendre la crete|~ai.side.right|"), "{}", v.log());
}

#[test]
fn no_outflanking_when_switched_off() {
    let mut w = flank_world(true, false, Some(|t| t.d.maneuver_outflank = false));
    let mut west = f64::INFINITY;
    for _ in 0..20 { w.run_min(1); west = west.min(w.centre(20, 3).1); }
    assert!(!w.has("@ai.flank"), "{}", w.log());
    assert!(west > 19.98, "{west}");
    assert!(w.has("@ai.op_start|Prendre la crete|2|0|1"), "{}", w.log());
}

/// Formations already coming from two directions more than 90° apart are not sent round a flank.
#[test]
fn a_force_already_converging_does_not_outflank() {
    let mut w = World::new();
    w.formation("Sud", 20, 3, 55.20, 20.0);
    w.formation("Ouest", 30, 3, 55.32, 19.83);
    w.formation("Arriere", 40, 3, 55.17, 20.0);
    w.objective(1, "Prendre la crete", true, 55.30, 20.0, 2.0, 10.0);
    w.tank(50, 0, 55.30, 20.0);
    w.radar(55.25, 20.0, 10.5);
    w.run_min(2);
    w.ai(Doctrine::Russia, None);
    w.run_min(1);
    assert!(w.has("@ai.flank_pincer|Prendre la crete|"), "{}", w.log());
    assert!(w.has("@ai.op_start|Prendre la crete|2|0|1"), "{}", w.log());
}

/// Registry 26.35 (a): in a pincer, the main axis (two formations from the south) still outflanks;
/// the formation coming from the west fixes from there.
#[test]
fn in_a_pincer_the_main_axis_still_outflanks() {
    let build = |tune: Option<fn(&mut Tuning)>| {
        let mut w = World::new();
        w.formation("Sud", 20, 3, 55.20, 20.0);
        w.formation("Sud-Est", 30, 3, 55.20, 20.03);
        w.formation("Ouest", 50, 3, 55.32, 19.83);
        w.formation("Arriere", 40, 3, 55.17, 20.0);
        w.objective(1, "Prendre la crete", true, 55.30, 20.0, 2.0, 10.0);
        w.tank(60, 0, 55.30, 20.0);
        w.radar(55.25, 20.0, 10.5);
        w.run_min(2);
        w.ai(Doctrine::Russia, tune);
        w.run_min(1);
        w
    };
    let w = build(None);
    assert!(w.has("@ai.flank_axis|Prendre la crete|"), "{}", w.log());
    assert!(!w.has("@ai.flank_pincer|"), "{}", w.log());
    assert!(w.has("@ai.op_start|Prendre la crete|2|1|1"), "{}", w.log());
    // The western formation is in the fixing group, never sent round the flank.
    let flank = w.e.decisions().iter().map(|d| d.text.clone()).find(|t| t.starts_with("@ai.flank|")).unwrap_or_else(|| panic!("{}", w.log()));
    let f: Vec<&str> = flank.split('|').collect();
    assert!(f[f.len() - 1].contains("Ouest") && !f[f.len() - 2].contains("Ouest"), "{flank}");
    // Switched off: the pincer of lot M27.
    let off = build(Some(|t| t.d.maneuver_flank_axis = false));
    assert!(off.has("@ai.flank_pincer|Prendre la crete|"), "{}", off.log());
    assert!(off.has("@ai.op_start|Prendre la crete|3|0|1"), "{}", off.log());
}

/// Registry 26.35: with a road 0.7 km east of the left flank waypoint, the waypoint is put on it.
#[test]
fn the_flank_waypoint_is_put_on_the_nearest_road() {
    use storm_core::roads::{RoadClass, RoadData, RoadNet, Section};
    let road = || RoadNet::new(RoadData { nodes: vec![(55_200_000, 19_855_000), (55_300_000, 19_855_000)], points: vec![(55_250_000, 19_855_000)],
        sections: vec![Section { a: 0, b: 1, class: RoadClass::Secondary, bridge: false, pts: (0, 1) }] });
    let mut w = flank_world(true, false, None);
    w.e.set_roads(std::sync::Arc::new(road()));
    w.run_min(1);
    assert!(w.has("@ai.flank|Prendre la crete|~ai.side.left|"), "{}", w.log());
    let line = w.e.decisions().iter().map(|d| d.text.clone()).find(|t| t.starts_with("@ai.flank_road|Prendre la crete|")).unwrap_or_else(|| panic!("{}", w.log()));
    let moved: f64 = line.rsplit('|').next().unwrap().parse().unwrap();
    assert!(moved > 300.0 && moved < 1_500.0, "{line}");
    // The flank formation drives to the road.
    let mut west = f64::INFINITY;
    for _ in 0..20 { w.run_min(1); west = west.min(w.centre(20, 3).1); }
    assert!(west > 19.835 && west < 19.90, "{west}\n{}", w.log());
    // Switched off: the geometric waypoint, nothing logged.
    let mut off = flank_world(true, false, Some(|t| t.d.maneuver_flank_roads = false));
    off.e.set_roads(std::sync::Arc::new(road()));
    off.run_min(1);
    assert!(off.has("@ai.flank|Prendre la crete|~ai.side.left|") && !off.has("@ai.flank_road"), "{}", off.log());
}

// ---- Honesty ----

/// An enemy group never seen by the side, on the flank the AI goes by, changes no decision and no
/// state of the commander.
#[test]
fn an_enemy_never_seen_changes_no_manoeuvre_decision() {
    let run = |hidden: bool| { let mut w = flank_world(true, hidden, None); w.run_min(30); w };
    let (a, b) = (run(false), run(true));
    assert!(b.e.picture(1).track_of(UnitId(60)).is_none(), "never seen");
    assert!(a.has("@ai.flank|Prendre la crete|~ai.side.left|"), "{}", a.log());
    assert_eq!(a.e.decisions(), b.e.decisions());
    assert_eq!(a.e.snapshot().ai.states, b.e.snapshot().ai.states);
}

// ---- Save and restore ----

#[test]
fn a_manoeuvring_commander_resumes_bit_for_bit() {
    let mut a = flank_world(true, false, None);
    a.run_min(6);
    let snap = storm_core::engine::save::Snapshot::from_bytes(&a.e.snapshot().to_bytes()).unwrap();
    let mut b = Engine::from_snapshot(&snap).unwrap();
    // The land model is not part of a save (the scenario provides it).
    b.set_land(std::sync::Arc::new(Flat));
    a.run_min(30);
    b.run_until(a.e.tick());
    assert!(a.has("@ai.flank_turn|"), "{}", a.log());
    assert_eq!(a.e.decisions(), b.decisions());
    assert_eq!(a.e.fingerprint(), b.fingerprint());
}

// ---- 2. Reserve ----

/// The two enemy tanks on the objective drive 40 km north after 2 min (seen by a 150 km radar):
/// the enemy around the objective falls, the reserve is committed to exploit. Phases off.
fn exploit_world(tune: fn(&mut Tuning)) -> World {
    let mut w = World::new();
    w.formation("Avant", 20, 3, 55.20, 19.995);
    w.formation("Centre", 30, 3, 55.20, 20.010);
    w.formation("Arriere", 40, 3, 55.15, 20.0);
    w.objective(1, "Prendre la crete", true, 55.30, 20.0, 2.0, 10.0);
    w.tank(50, 0, 55.30, 20.0);
    w.tank(51, 0, 55.30, 20.003);
    w.radar(55.25, 20.3, 150.0);
    w.ai(Doctrine::Russia, Some(tune));
    for id in [50, 51] { w.e.schedule(Tick(12_000), Command::Goto { unit: UnitId(id), lat: 55.66 * DEG, lon: 20.0 * DEG, speed: 15.0 }); }
    w
}

#[test]
fn the_reserve_is_held_behind_then_committed_to_exploit_success() {
    let mut w = exploit_world(|t| t.d.maneuver_phases = false);
    w.run_min(5);
    assert!(w.has("@ai.reserve_hold|Arriere|Prendre la crete|7"), "{}", w.log());
    w.run_min(40);
    assert!(w.has("@ai.reserve_exploit|Arriere|Prendre la crete|"), "{}", w.log());
    w.run_min(15);
    assert!(km_between(w.centre(40, 3), (55.30, 20.0)) < 3.0, "{:?}\n{}", w.centre(40, 3), w.log());
    // Switched off: the reserve stays where it is, uncommitted.
    let mut off = exploit_world(|t| { t.d.maneuver_phases = false; t.d.maneuver_reserve = false; });
    off.run_min(60);
    assert!(!off.has("@ai.reserve_"), "{}", off.log());
    assert!(km_between(off.centre(40, 3), (55.15, 20.003)) < 0.5, "{:?}", off.centre(40, 3));
}

/// NATO holds a zone with a garrison in it and two formations 11 km south; an enemy tank drives
/// into the zone after 3 min.
fn breach_world(tune: Option<fn(&mut Tuning)>) -> World {
    let mut w = World::new();
    w.formation("Garnison", 20, 2, 55.30, 20.0);
    w.formation("Appui", 30, 2, 55.20, 20.0);
    w.formation("Reserve", 40, 2, 55.19, 20.02);
    w.objective(1, "Tenir le pont", false, 55.30, 20.0, 3.0, 10.0);
    w.tank(50, 0, 55.40, 20.02);
    w.radar(55.25, 20.3, 150.0);
    w.ai(Doctrine::Nato, tune);
    w.e.schedule(Tick(18_000), Command::Goto { unit: UnitId(50), lat: 55.31 * DEG, lon: 20.02 * DEG, speed: 15.0 });
    w
}

#[test]
fn the_reserve_plugs_a_breach_of_a_defended_zone() {
    let mut w = breach_world(None);
    w.run_min(4);
    assert!(w.has("@ai.reserve_hold|Reserve|Tenir le pont|"), "{}", w.log());
    assert!(!w.has("@ai.reserve_plug"), "{}", w.log());
    w.run_min(20);
    assert!(w.has("@ai.reserve_plug|Reserve|Tenir le pont|~ai.breach.penetration"), "{}", w.log());
    w.run_min(20);
    assert!(km_between(w.centre(40, 2), (55.30, 20.0)) < 4.0, "{:?}\n{}", w.centre(40, 2), w.log());
    let mut off = breach_world(Some(|t| t.d.maneuver_reserve = false));
    off.run_min(44);
    assert!(!off.has("@ai.reserve_"), "{}", off.log());
    assert!(km_between(off.centre(40, 2), (55.30, 20.0)) > 10.0, "{:?}", off.centre(40, 2));
}

/// Point 27.18: the same, the enemy (six tanks) halting 3 km beyond the edge of the zone, stronger
/// than the garrison: the reserve is committed on the threat, before any breach.
#[test]
fn the_reserve_is_committed_on_a_threat_before_the_breach() {
    let mut w = World::new();
    w.formation("Garnison", 20, 2, 55.30, 20.0);
    w.formation("Appui", 30, 2, 55.20, 20.0);
    w.formation("Reserve", 40, 2, 55.19, 20.02);
    w.objective(1, "Tenir le pont", false, 55.30, 20.0, 3.0, 10.0);
    for k in 0..6 { w.tank(50 + k, 0, 55.354, 19.99 + 0.004 * f64::from(k)); }
    w.radar(55.25, 20.3, 150.0);
    w.ai(Doctrine::Nato, None);
    w.run_min(10);
    assert!(w.has("@ai.reserve_plug|Reserve|Tenir le pont|~ai.breach.threat"), "{}", w.log());
    assert!(!w.has("@ai.reserve_plug|Reserve|Tenir le pont|~ai.breach.penetration"), "{}", w.log());
}

// ---- 3. Phases ----

/// Two objectives to take, no enemy: "Avant" takes the first, then the reserve exploits to the second.
fn phase_world(tune: Option<fn(&mut Tuning)>) -> World {
    let mut w = World::new();
    w.formation("Avant", 20, 2, 55.20, 20.0);
    w.formation("Arriere", 30, 2, 55.19, 20.0);
    w.objective(1, "Prendre le village", true, 55.28, 20.0, 2.0, 10.0);
    w.objective(2, "Prendre la gare", true, 55.38, 20.0, 2.0, 5.0);
    w.radar(55.25, 20.3, 150.0);
    w.ai(Doctrine::Russia, tune);
    w
}

#[test]
fn the_operation_chains_its_phases_when_the_objective_is_taken() {
    let mut w = phase_world(None);
    w.run_min(50);
    assert!(w.has("@ai.phase_taken|Prendre le village|Prendre la gare"), "{}", w.log());
    assert!(w.has("@ai.reserve_exploit_taken|Arriere|Prendre la gare"), "{}", w.log());
    assert!(km_between(w.centre(30, 2), (55.38, 20.0)) < 3.0, "{:?}\n{}", w.centre(30, 2), w.log());
    assert!(km_between(w.centre(20, 2), (55.28, 20.0)) < 3.0, "the fixing group consolidates {:?}", w.centre(20, 2));
    // Registry 26.35 (g): a formation changing role keeps its mission, changed in place.
    assert!(w.has("@ai.mission_retasked|"), "{}", w.log());
    let mut off = phase_world(Some(|t| t.d.maneuver_phases = false));
    off.run_min(50);
    assert!(!off.has("@ai.phase_"), "{}", off.log());
    assert!(km_between(off.centre(30, 2), (55.38, 20.0)) > 8.0, "{:?}", off.centre(30, 2));
}

#[test]
fn an_attack_that_lasts_too_long_pauses_then_resumes() {
    // The objective is out of reach for 10 min of phase: the attack pauses, then starts again.
    let mut w = phase_world(Some(|t| t.d.maneuver_phase_min = 5.0));
    w.run_min(12);
    assert!(w.has("@ai.phase_time|Prendre le village|5"), "{}", w.log());
    assert!(w.has("@ai.phase_resume|Prendre le village|5"), "{}", w.log());
}

/// The phase world with an enemy tank (unarmed, never destroyed) holding the first objective.
fn held_world(tune: fn(&mut Tuning)) -> World {
    let mut w = World::new();
    w.formation("Avant", 20, 2, 55.20, 20.0);
    w.formation("Arriere", 30, 2, 55.19, 20.0);
    w.objective(1, "Prendre le village", true, 55.28, 20.0, 2.0, 10.0);
    w.objective(2, "Prendre la gare", true, 55.38, 20.0, 2.0, 5.0);
    w.tank(70, 0, 55.28, 20.0);
    w.radar(55.25, 20.3, 150.0);
    w.run_min(2);
    w.ai(Doctrine::Russia, Some(tune));
    w
}

/// Registry 26.35 (f): pauses are counted; after the doctrine's limit the attack culminates and
/// holds instead of starting again. Without a limit (0), the cycle of lot M27 goes on.
#[test]
fn an_attack_paused_too_often_culminates_and_holds() {
    let mut w = held_world(|t| { t.d.maneuver_phase_min = 5.0; t.d.maneuver_pauses_max = 2; });
    w.run_min(40);
    let resumes = w.e.decisions().iter().filter(|d| d.text.starts_with("@ai.phase_resume|Prendre le village|")).count();
    assert_eq!(resumes, 1, "{}", w.log());
    assert!(w.has("@ai.phase_culminated|Prendre le village|2"), "{}", w.log());
    // Culminated: the formations hold where they stood, short of the objective.
    let at = w.centre(20, 2);
    w.run_min(20);
    assert!(km_between(at, w.centre(20, 2)) < 2.0, "{:?} {:?}\n{}", at, w.centre(20, 2), w.log());
    assert_eq!(w.e.decisions().iter().filter(|d| d.text.starts_with("@ai.phase_resume|")).count(), 1, "{}", w.log());
    // Saved and restored in the culminated state: same run bit for bit.
    let snap = storm_core::engine::save::Snapshot::from_bytes(&w.e.snapshot().to_bytes()).unwrap();
    let mut b = Engine::from_snapshot(&snap).unwrap();
    b.set_land(std::sync::Arc::new(Flat));
    w.run_min(10);
    b.run_until(w.e.tick());
    assert_eq!(w.e.fingerprint(), b.fingerprint());
    // No limit: it keeps pausing and resuming.
    let mut free = held_world(|t| { t.d.maneuver_phase_min = 5.0; t.d.maneuver_pauses_max = 0; });
    free.run_min(40);
    assert!(!free.has("@ai.phase_culminated"), "{}", free.log());
    assert!(free.e.decisions().iter().filter(|d| d.text.starts_with("@ai.phase_resume|")).count() >= 2, "{}", free.log());
}

/// Registry 50.4 (TA-07): the pause is cut to a quarter of the time left to the scenario's end
/// (never under 15 min), and a pause ends early once fresh formations bring at least half of what
/// the attack has left.
#[test]
fn a_pause_is_cut_by_the_scenario_end_and_ended_by_reinforcements() {
    // A 60 min pause in a scenario ending 90 min after the commander takes over.
    let mut w = held_world(|t| { t.d.maneuver_phase_min = 20.0; t.d.maneuver_pauses_max = 0; });
    let end = Tick(w.e.tick().0 + 6000 * 90);
    w.e.set_end(storm_core::engine::ends::EndSpec { at: Some(end), ..Default::default() });
    w.run_min(25);
    assert!(w.has("@ai.phase_time|Prendre le village|"), "{}", w.log());
    w.run_min(20);
    // Paused near T+22 with 68 min left: a pause of max(17, 15) min, not 20.
    let resume = w.e.decisions().iter().find(|d| d.text.starts_with("@ai.phase_resume|Prendre le village|")).expect("resumed");
    let mins: f64 = resume.text.rsplit('|').next().unwrap().parse().unwrap();
    assert!((15.0..20.0).contains(&mins), "{}", w.log());

    // Reinforcements: a fresh formation as strong as the attack joins during the pause.
    let mut r = held_world(|t| { t.d.maneuver_phase_min = 30.0; t.d.maneuver_pauses_max = 0; });
    r.run_min(33);
    assert!(r.has("@ai.phase_time|Prendre le village|"), "{}", r.log());
    r.formation("Renfort", 80, 4, 55.19, 20.01);
    r.run_min(20);
    let resume = r.e.decisions().iter().find(|d| d.text.starts_with("@ai.phase_resume_reinforced|Prendre le village|")).unwrap_or_else(|| panic!("{}", r.log()));
    let mins: f64 = resume.text.rsplit('|').next().unwrap().parse().unwrap();
    assert!((15.0..30.0).contains(&mins), "{}", r.log());
}

/// Registry 26.35 (f): a manoeuvre state written before the pause count (its extension ends after
/// the plugs) is still read, with no pause counted.
#[test]
fn a_manoeuvre_state_without_the_pause_count_is_read() {
    use storm_ai::maneuver::{ManeuverAi, ManeuverExt};
    let mut m = ManeuverAi { ext: ManeuverExt { standby_on: true, standby: vec![3, 4], ..ManeuverExt::default() }, ..ManeuverAi::default() };
    let old = bincode::serialize(&m).unwrap();
    let back: ManeuverAi = bincode::deserialize(&old).unwrap();
    assert_eq!(back, m);
    m.ext.pauses = 2;
    let new = bincode::serialize(&m).unwrap();
    assert_eq!(new.len(), old.len() + 4);
    assert_eq!(bincode::deserialize::<ManeuverAi>(&new).unwrap(), m);
}

// ---- 4. Withdrawal ----

/// Three tanks of side 1 with nine enemy tanks 2.2 km north, seen; no objective.
fn outnumbered(doctrine: Doctrine, tune: Option<fn(&mut Tuning)>) -> World {
    let mut w = World::new();
    w.formation("Peloton", 20, 3, 55.20, 20.0);
    for k in 0..9 { w.tank(50 + k, 0, 55.22, 19.99 + 0.003 * f64::from(k)); }
    w.radar(55.25, 20.3, 150.0);
    w.ai(doctrine, tune);
    w
}

#[test]
fn nato_falls_back_when_outnumbered_and_russia_holds() {
    let mut n = outnumbered(Doctrine::Nato, None);
    n.run_min(15);
    assert!(n.has("@ai.withdraw|Peloton|0.3"), "{}", n.log());
    assert!(n.centre(20, 3).0 < 55.15, "fell back south {:?}\n{}", n.centre(20, 3), n.log());
    // Russia accepts one to three.
    let mut r = outnumbered(Doctrine::Russia, None);
    r.run_min(15);
    assert!(!r.has("@ai.withdraw"), "{}", r.log());
    assert!(km_between(r.centre(20, 3), (55.20, 20.003)) < 0.5, "{:?}", r.centre(20, 3));
    // Switched off.
    let mut off = outnumbered(Doctrine::Nato, Some(|t| t.d.maneuver_withdraw_ratio = 0.0));
    off.run_min(15);
    assert!(!off.has("@ai.withdraw"), "{}", off.log());
    assert!(km_between(off.centre(20, 3), (55.20, 20.003)) < 0.5);
}


// ---- Registry 26.35 ----

/// NATO holds a zone with a garrison and four formations 11 km south; an enemy tank drives into
/// the zone after 3 min: the reserve plugs the breach, then a new one is formed from the fixing
/// group's rearmost (three fixing, two kept).
fn rebuild_world(tune: Option<fn(&mut Tuning)>) -> World {
    let mut w = World::new();
    w.formation("Garnison", 20, 2, 55.30, 20.0);
    w.formation("Appui", 30, 2, 55.20, 20.0);
    w.formation("Soutien", 70, 2, 55.19, 19.98);
    w.formation("Second", 80, 2, 55.17, 19.99);
    w.formation("Reserve", 40, 2, 55.15, 20.02);
    w.objective(1, "Tenir le pont", false, 55.30, 20.0, 3.0, 10.0);
    w.tank(50, 0, 55.40, 20.02);
    w.radar(55.25, 20.3, 150.0);
    w.ai(Doctrine::Nato, tune);
    w.e.schedule(Tick(18_000), Command::Goto { unit: UnitId(50), lat: 55.31 * DEG, lon: 20.02 * DEG, speed: 15.0 });
    w
}

#[test]
fn a_new_reserve_is_formed_once_the_first_is_committed() {
    let mut w = rebuild_world(None);
    w.run_min(30);
    assert!(w.has("@ai.reserve_plug|Reserve|Tenir le pont|"), "{}", w.log());
    assert!(w.has("@ai.reserve_rebuilt|"), "{}", w.log());
    // The breach already has its reserve: the new one is not sent to it.
    assert_eq!(w.e.decisions().iter().filter(|d| d.text.starts_with("@ai.reserve_plug|")).count(), 1, "{}", w.log());
    let mut off = rebuild_world(Some(|t| t.d.maneuver_reserve_rebuild = false));
    off.run_min(30);
    assert!(off.has("@ai.reserve_plug|Reserve|Tenir le pont|"), "{}", off.log());
    assert!(!off.has("@ai.reserve_rebuilt|"), "{}", off.log());
}

/// Russia: an objective to take held by twelve enemy tanks (the attack is deferred), a zone to
/// hold with its garrison, two free formations; an enemy tank drives into the zone after 3 min.
fn standby_world(tune: Option<fn(&mut Tuning)>) -> World {
    let mut w = World::new();
    w.formation("Garnison", 20, 2, 55.30, 20.0);
    w.formation("Appui", 30, 2, 55.20, 20.0);
    w.formation("Reserve", 40, 2, 55.15, 20.02);
    w.objective(1, "Prendre la ville", true, 55.10, 20.4, 2.0, 100.0);
    for k in 0..12 { w.tank(60 + k, 0, 55.10, 20.4 + 0.003 * f64::from(k)); }
    w.objective(2, "Tenir le pont", false, 55.30, 20.0, 3.0, 1.0);
    w.tank(50, 0, 55.40, 20.02);
    w.radar(55.25, 20.3, 150.0);
    w.ai(Doctrine::Russia, tune);
    w.e.schedule(Tick(18_000), Command::Goto { unit: UnitId(50), lat: 55.31 * DEG, lon: 20.02 * DEG, speed: 15.0 });
    w
}

#[test]
fn a_reserve_is_held_and_plugs_a_breach_while_the_attack_is_deferred() {
    let mut w = standby_world(None);
    w.run_min(30);
    assert!(w.has("@ai.attack_deferred|Prendre la ville|") || w.has("@ai.attack_aborted|Prendre la ville|"), "{}", w.log());
    assert!(w.has("@ai.reserve_standby|"), "{}", w.log());
    assert!(w.has("@ai.reserve_plug|"), "{}", w.log());
    w.run_min(20);
    assert!(km_between(w.centre(40, 2), (55.30, 20.0)) < 4.0 || km_between(w.centre(30, 2), (55.30, 20.0)) < 4.0, "{}", w.log());
    let mut off = standby_world(Some(|t| t.d.maneuver_reserve_standby = false));
    off.run_min(30);
    assert!(!off.has("@ai.reserve_standby") && !off.has("@ai.reserve_plug"), "{}", off.log());
}

#[test]
fn the_withdrawal_threshold_follows_the_profile_and_the_defender() {
    // Russia (one to four) holds at one to three when methodical, falls back when cautious.
    let mut w = World::new();
    w.formation("Peloton", 20, 3, 55.20, 20.0);
    for k in 0..9 { w.tank(50 + k, 0, 55.22, 19.99 + 0.003 * f64::from(k)); }
    w.radar(55.25, 20.3, 150.0);
    w.ai_profile(Doctrine::Russia, Profile::Cautious, None);
    w.run_min(15);
    assert!(w.has("@ai.withdraw|Peloton|0.33|0.35|"), "{}", w.log());
    assert!(w.has("@ai.withdraw_mod|Peloton|0.35|0.25|1.40|1.00"), "{}", w.log());
    // NATO (one to two) falls back at three to seven in the open, holds in a defended zone (x0.7).
    let open = |hold: bool| {
        let mut w = World::new();
        w.formation("Peloton", 20, 3, 55.20, 20.0);
        for k in 0..7 { w.tank(50 + k, 0, 55.22, 19.99 + 0.003 * f64::from(k)); }
        if hold { w.objective(1, "Tenir le bourg", false, 55.20, 20.0, 2.0, 10.0); }
        w.radar(55.25, 20.3, 150.0);
        w.ai(Doctrine::Nato, None);
        w.run_min(15);
        w
    };
    let a = open(false);
    assert!(a.has("@ai.withdraw|Peloton|0.43|0.50|"), "{}", a.log());
    let b = open(true);
    assert!(!b.has("@ai.withdraw|"), "{}", b.log());
}

/// Woods east of 20° E (slow going), grass west.
struct WoodsEast;
impl storm_core::ground::Land for WoodsEast {
    fn elevation(&self, _lat: f64, _lon: f64) -> f64 { 0.0 }
    fn cover(&self, _lat: f64, lon: f64) -> storm_core::ground::Cover {
        if lon > 20.0 * DEG { storm_core::ground::Cover::Tree } else { storm_core::ground::Cover::Grass }
    }
}

#[test]
fn with_both_flanks_alike_the_going_chooses_the_flank() {
    let mut w = World::new();
    w.e.set_land(std::sync::Arc::new(WoodsEast));
    w.formation("Avant", 20, 3, 55.20, 19.995);
    w.formation("Centre", 30, 3, 55.20, 20.010);
    w.formation("Arriere", 40, 3, 55.17, 20.0);
    w.objective(1, "Prendre la crete", true, 55.30, 20.0, 2.0, 10.0);
    w.tank(50, 0, 55.30, 20.0);
    w.radar(55.25, 20.0, 10.5);
    w.run_min(2);
    w.ai(Doctrine::Russia, None);
    w.run_min(1);
    assert!(w.has("@ai.flank|Prendre la crete|~ai.side.left|"), "{}", w.log());
    assert!(w.has("@ai.flank_going|Prendre la crete|~ai.side.left|"), "{}", w.log());
    // Flat ground everywhere: right by default, logged.
    let mut v = flank_world(false, false, None);
    v.run_min(1);
    assert!(v.has("@ai.flank_default|Prendre la crete"), "{}", v.log());
}

// ---- Registry 26.32: delegation ----

/// The threat world of point 27.18 without a commander: the player keeps the garrison (eight
/// tanks in the zone) and delegates "Appui" and "Reserve" by journaled orders (Russia, cautious,
/// expert).
fn delegation_world() -> (World, Snapshot) {
    let mut w = World::new();
    w.formation("Garnison", 20, 8, 55.30, 19.99);
    w.formation("Appui", 30, 2, 55.20, 20.0);
    w.formation("Reserve", 40, 2, 55.19, 20.02);
    w.objective(1, "Tenir le pont", false, 55.30, 20.0, 3.0, 10.0);
    for k in 0..6 { w.tank(50 + k, 0, 55.354, 19.99 + 0.004 * f64::from(k)); }
    w.radar(55.25, 20.3, 150.0);
    storm_ai::install();
    let snap = Snapshot::from_bytes(&w.e.snapshot().to_bytes()).unwrap();
    for id in [30, 31, 40, 41] { w.e.submit(Command::DelegateUnit { side: 1, unit: UnitId(id) }); }
    let cfg = Config { doctrine: Doctrine::Russia, profile: Profile::Cautious, difficulty: Difficulty::Expert }.code();
    w.e.submit(Command::Delegate { side: 1, on: true, cfg, domains: 0 });
    (w, snap)
}

use storm_core::engine::save::Snapshot;

#[test]
fn a_delegation_is_a_journaled_order_replayed_and_counts_the_kept_units_as_friends() {
    let (mut w, snap) = delegation_world();
    w.run_min(10);
    assert_eq!(w.e.ai_sides(), vec![1]);
    assert!(w.has("@ai.take_command|4|~ai.doctrine.russia|~ai.profile.cautious|~ai.difficulty.expert"), "{}", w.log());
    assert!(w.e.ai_commands(UnitId(30)) && !w.e.ai_commands(UnitId(20)));
    // The garrison kept by the player stands in the zone: no threat, no reserve sent to it.
    assert!(!w.has("@ai.reserve_plug"), "{}", w.log());
    // The replay of the journal from before the delegation gives the same world.
    let r = Engine::replay(&snap, w.e.journal(), w.e.tick(), &(std::sync::Arc::new(Flat) as std::sync::Arc<dyn storm_core::ground::Land>), None).unwrap();
    assert_eq!(r.decisions(), w.e.decisions());
    assert_eq!(r.fingerprint(), w.e.fingerprint());
    // Taken back by an order.
    w.e.submit(Command::Delegate { side: 1, on: false, cfg: [0; 3], domains: 0 });
    w.run_min(1);
    assert!(w.e.ai_sides().is_empty());
}
