//! Point 26.3: the AI picks its submarines' depth from the sea floor, the sound layer and the
//! threat it knows, and logs why.

use storm_ai::subdepth::{choose, Reason, QUIET_SPEED};
use storm_ai::{attach_with, Config, Difficulty, Doctrine, Intel, Profile};
use storm_core::engine::ai::SubDepth;
use storm_core::engine::sense::{SUBSURFACE, SURFACE};
use storm_core::engine::{Command, Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::naval::{Plant, PlantBand, SeaModel, Store};
use storm_core::time::Tick;

/// A sea `floor` m deep with a sonic layer at 40 m (warm mixed water over a cold thermocline).
struct Layered { floor: f64 }
impl storm_core::acoustic::OceanEnv for Layered {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> {
        vec![(0.0, 1480.0), (40.0, 1485.0), (self.floor.min(200.0) - 1.0, 1470.0), (self.floor, 1471.0)]
    }
    fn identity(&self) -> u64 { 4000 + self.floor as u64 }
}

/// Kilo-like diesel-electric boat (73 m, 240 m), battery of `battery` units.
fn kilo(battery: f64) -> SeaModel {
    const KT: f64 = 1852.0 / 3600.0;
    let rows = |v: &[(f64, f64)]| v.iter().map(|&(s, f)| (s * KT, f / 60.0)).collect::<Vec<_>>();
    SeaModel {
        submarine: true, length: 73.0,
        plants: vec![
            Plant { store: Store::Fuel, bands: vec![PlantBand { lo: -20.0, hi: 0.0, rows: rows(&[(5.0, 3.0), (7.0, 3.3), (11.0, 6.4)]) }] },
            Plant { store: Store::Battery, bands: vec![
                PlantBand { lo: -240.0, hi: -20.0, rows: rows(&[(3.0, 1.0), (5.0, 4.0), (12.0, 25.0), (20.0, 85.0)]) },
                PlantBand { lo: -20.0, hi: 0.0, rows: rows(&[(3.0, 1.0), (5.0, 4.0), (11.0, 25.0)]) }] },
        ],
        fuel_max: 200_000.0, battery_max: battery, aip_max: 0.0, max_depth: -240.0, snorkel: -20.0, lithium: false,
    }
}

fn log(e: &Engine) -> String { e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }

/// A red submarine at 55° N 18° E commanded by the AI, at 6 m/s towards the north; `floor`: sea
/// depth with ocean data (None: no ocean data); `intel`: enemies known, (domain, km to the north).
fn world(floor: Option<f64>, intel: &[(u8, f64)], d: Difficulty, battery: f64, minutes: u64) -> Engine {
    let mut e = Engine::new(11);
    if let Some(f) = floor { e.set_ocean(std::sync::Arc::new(Layered { floor: f })); }
    let m = e.add_sea_model(kilo(battery));
    e.spawn(UnitSpec { id: UnitId(1), side: 1, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: -100.0, hdg: 0.0, max_speed: 10.0,
                       motion: Motion::Sea(m), spd: 6.0, fuel: 100_000.0, home: None }).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: 56.0 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    let intel: Vec<Intel> = intel.iter().map(|&(domain, km)| Intel { lat: 55.0 * DEG + km * 1000.0 / 6_371_000.0, lon: 18.0 * DEG, domain, count: 1, error: 500.0 }).collect();
    attach_with(&mut e, 1, Config { doctrine: Doctrine::Russia, profile: Profile::Cautious, difficulty: d }, &intel);
    e.run_until(Tick(100 * 60 * minutes));
    e
}

fn has(e: &Engine, text: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(text)) }

#[test]
fn a_quiet_submarine_patrols_at_fifty_metres_unless_the_floor_is_higher() {
    let e = world(Some(300.0), &[], Difficulty::Veteran, 8000.0, 1);
    assert!(has(&e, "@ai.sub_patrol|1|50"), "{}", log(&e));
    assert_eq!(e.unit(UnitId(1)).unwrap().cmd_alt, -50.0);
    // 40 m of water: the floor less the clearance (15 % of 73 m) caps the patrol depth.
    let s = world(Some(40.0), &[], Difficulty::Veteran, 8000.0, 1);
    assert!(has(&s, "@ai.sub_patrol|1|29") && has(&s, "@ai.sub_floor|1|29|40"), "{}", log(&s));
    assert!((s.unit(UnitId(1)).unwrap().cmd_alt + 40.0 - 0.15 * 73.0).abs() < 1e-9);
}

#[test]
fn a_submarine_hides_below_the_layer_from_surface_ships() {
    // Enemy ship known 40 km away: 30 m below the 40 m layer of the ocean data.
    let e = world(Some(300.0), &[(SURFACE, 40.0)], Difficulty::Expert, 8000.0, 1);
    assert!(has(&e, "@ai.sub_layer|1|70|40"), "{}", log(&e));
    assert_eq!(e.unit(UnitId(1)).unwrap().cmd_alt, -70.0);
    // Without ocean data: below the layer assumed at 50 m.
    let n = world(None, &[(SURFACE, 40.0)], Difficulty::Expert, 8000.0, 1);
    assert!(has(&n, "@ai.sub_layer_h|1|80|50"), "{}", log(&n));
    // A recruit does not use the layer: half its operating depth.
    let r = world(Some(300.0), &[(SURFACE, 40.0)], Difficulty::Recruit, 8000.0, 1);
    assert!(has(&r, "@ai.sub_hide|1|120"), "{}", log(&r));
}

#[test]
fn an_asw_threat_sends_it_deep_and_slow_within_the_floor() {
    // An enemy submarine known 15 km away: within its assumed weapon reach (20 km) plus margin.
    let e = world(Some(300.0), &[(SUBSURFACE, 15.0)], Difficulty::Veteran, 8000.0, 1);
    assert!(has(&e, "@ai.sub_deep|1|192|1"), "{}", log(&e));
    let u = e.unit(UnitId(1)).unwrap();
    assert_eq!((u.cmd_alt, u.cmd_spd), (-192.0, QUIET_SPEED));
    // In 120 m of water: as deep as the floor allows.
    let s = world(Some(120.0), &[(SUBSURFACE, 15.0)], Difficulty::Veteran, 8000.0, 1);
    assert!(has(&s, "@ai.sub_deep|1|109|1") && has(&s, "@ai.sub_floor|1|109|120"), "{}", log(&s));
}

#[test]
fn a_diesel_boat_snorkels_when_its_battery_runs_low_until_recharged() {
    // A small battery drained at 12 kn: the boat comes up to 15 m (its diesels work above 20 m).
    let e = world(Some(300.0), &[], Difficulty::Veteran, 100.0, 15);
    assert!(has(&e, "@ai.sub_patrol|1|50"), "{}", log(&e));
    assert!(has(&e, "@ai.sub_snorkel|1|15|"), "{}", log(&e));
    assert_eq!(e.unit(UnitId(1)).unwrap().cmd_alt, -15.0);
    let n = e.decisions().iter().filter(|d| d.text.starts_with("@ai.sub_snorkel")).count();
    assert_eq!(n, 1, "{}", log(&e));
    // Recharging (six hours for a full charge): it stays up until 90 %, then dives back.
    let d = SubDepth { max_depth: -240.0, snorkel: -20.0, seabed: None, ocean: true, layer: Some(40.0), battery: 0.6, diesel: true, uuv: false };
    assert_eq!(choose(&d, false, false, false, false, true).1, Reason::Snorkel);
    assert_eq!(choose(&SubDepth { battery: 0.95, ..d }, false, false, false, false, true).1, Reason::Patrol);
    assert_eq!(choose(&d, false, false, false, false, false).1, Reason::Patrol);
}

#[test]
fn the_reasons_come_in_their_order() {
    let d = SubDepth { max_depth: -240.0, snorkel: -20.0, seabed: Some((-289.0, 300.0)), ocean: true, layer: Some(40.0), battery: 0.05, diesel: true, uuv: false };
    assert_eq!(choose(&d, true, true, true, false, false).1, Reason::Launch);
    assert_eq!(choose(&d, false, true, true, false, false).1, Reason::Asw);
    // A flat battery: snorkel even with a surface ship near, never under an ASW threat.
    assert_eq!(choose(&d, false, false, true, false, false), (-15.0, Reason::Snorkel, false));
    let half = SubDepth { battery: 0.2, ..d };
    assert_eq!(choose(&half, false, false, true, false, false).1, Reason::Layer);
    assert_eq!(choose(&half, false, false, false, false, false).1, Reason::Snorkel);
    // A nuclear boat (no diesel) never snorkels; no layer in the data: half its operating depth.
    let ssn = SubDepth { diesel: false, layer: None, ..half };
    assert_eq!(choose(&ssn, false, false, true, false, false), (-120.0, Reason::Hide, false));
    assert_eq!(choose(&ssn, false, false, false, false, false), (-50.0, Reason::Patrol, false));
}
