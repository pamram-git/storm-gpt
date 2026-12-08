//! Lot M22 (points 7.5 naval part and 3.9): the AI lays mines, hunts them, replenishes at sea,
//! dips its helicopters' sonars and escorts its transports, and logs why.

use storm_ai::{attach, Config, Difficulty, Doctrine, Profile};
use storm_core::engine::geopol::{GeoConfig, Territory};
use storm_core::engine::missions::{Objective, ObjectiveKind, Zone};
use storm_core::engine::sense::{Fit, SensorKind, SensorModel, SonarPhys, SUBSURFACE, SURFACE};
use storm_core::engine::weapons::{Arsenal, Event, Launcher, WeaponKind, WeaponModel};
use storm_core::engine::{Command, Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::time::Tick;

struct ShallowSea;
impl storm_core::acoustic::OceanEnv for ShallowSea {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (30.0, 1450.0)] }
    fn identity(&self) -> u64 { 30 }
}

fn frigate() -> storm_core::naval::SeaModel {
    use storm_core::naval::{Plant, PlantBand, SeaModel, Store};
    const KT: f64 = 1852.0 / 3600.0;
    SeaModel { submarine: false, length: 130.0, fuel_max: 500_000.0, battery_max: 0.0, aip_max: 0.0, max_depth: 0.0, snorkel: 0.0, lithium: false,
        plants: vec![Plant { store: Store::Fuel, bands: vec![PlantBand { lo: 0.0, hi: 0.0,
            rows: vec![(5.0 * KT, 1.0 / 60.0), (18.0 * KT, 2.0 / 60.0), (28.0 * KT, 4.0 / 60.0)] }] }] }
}

fn helicopter() -> storm_core::flight::AirModel {
    use storm_core::flight::{AirModel, BandInput, Wing};
    const KT: f64 = 1852.0 / 3600.0;
    AirModel::fit(Wing::Rotary, &[BandInput { lo: 0.0, hi: 3600.0, has_flank: false,
        rows: vec![(60.0 * KT, 6.5 / 60.0), (110.0 * KT, 8.0 / 60.0), (135.0 * KT, 10.5 / 60.0)] }], None, 8000.0, 2000.0, 3.0).unwrap()
}

fn weapon(kind: WeaponKind, range: [f64; 4]) -> WeaponModel {
    let none = storm_core::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    let mine = kind == WeaponKind::Mine;
    WeaponModel { name: format!("{kind:?}"), kind, range_min: if mine { [12.0, 120.0, 0.0, 0.0] } else { [0.0; 4] }, range_max: range, speed: if mine { 7.72 } else { 300.0 },
        explosive: if mine { 1120.0 } else { 20.0 }, pok: [0.9; 4], needs_channel: false, kin: None, profile: none, stage: None, seeker: None, lethal_radius: 10.0,
        decoy: None, cep: [4.12, 0.0], rounds: 1, torpedo: None, wire: false, damage: if mine { 1120.0 } else { 10.0 }, rcs: 0.1 }
}

fn launcher(weapon: u32, n: u32) -> Launcher {
    Launcher { weapon, ready: n, capacity: n, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }
}

fn sensor(kind: SensorKind, range: f64, sonar: Option<SonarPhys>) -> SensorModel {
    SensorModel { name: format!("{kind:?}"), kind, domains: SUBSURFACE, range_max: range, scan: 1.0, accuracy_range: 50.0, accuracy_angle: 0.01,
        emitter: None, esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar }
}

/// A world of the Baltic at 55° N 18° E, 30 m of water, side 1 to the AI (Russian doctrine).
struct World { e: Engine, ship: u32, mine: u32, gun: u32 }

impl World {
    fn new(seed: u64) -> World {
        let mut e = Engine::new(seed);
        e.set_ocean(std::sync::Arc::new(ShallowSea));
        let ship = e.add_sea_model(frigate());
        let mine = e.add_weapon_model(weapon(WeaponKind::Mine, [0.0; 4]));
        let gun = e.add_weapon_model(weapon(WeaponKind::Missile, [0.0, 20_000.0, 0.0, 9_000.0]));
        World { e, ship, mine, gun }
    }
    fn ship(&mut self, id: u32, side: u8, lat: f64, lon: f64, armed: bool) {
        self.e.spawn(UnitSpec { id: UnitId(id), side, platform: id, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 14.0,
            motion: Motion::Sea(self.ship), spd: 0.0, fuel: 400_000.0, home: None }).unwrap();
        if armed { self.e.fit_weapons(UnitId(id), Arsenal { launchers: vec![launcher(self.gun, 8)], stores: vec![], channels: 0 }).unwrap(); }
    }
    fn layer(&mut self, id: u32, lat: f64, lon: f64) {
        self.ship(id, 1, lat, lon, false);
        self.e.fit_weapons(UnitId(id), Arsenal { launchers: vec![launcher(self.mine, 40)], stores: vec![], channels: 0 }).unwrap();
    }
    fn objective(&mut self, id: u32, kind: ObjectiveKind) {
        self.e.add_objective(Objective { id, side: 1, name: format!("Z{id}"), kind, value: 10.0, phase: 1 }).unwrap();
    }
    fn ai(&mut self) { attach(&mut self.e, 1, Config { doctrine: Doctrine::Russia, profile: Profile::Methodical, difficulty: Difficulty::Veteran }); }
    fn run(&mut self, minutes: u64) { let t = self.e.tick().0; self.e.run_until(Tick(t + 100 * 60 * minutes)); }
    fn has(&self, text: &str) -> bool { self.e.decisions().iter().any(|d| d.text.starts_with(text)) }
    fn log(&self) -> String { self.e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }
}

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

/// Defensive mining of a sea zone to deny, with a channel along the side's route left clear.
#[test]
fn the_ai_mines_a_sea_zone_to_deny_and_leaves_a_channel() {
    let mut w = World::new(3);
    w.layer(1, 55.0, 18.0);
    w.ship(2, 1, 54.8, 18.0, true);
    w.objective(1, ObjectiveKind::Deny { zone: zone(55.2, 18.0, 6.0), domains: SURFACE });
    w.ai();
    w.run(150);
    assert!(w.has("@ai.mine_lay_def|1|Z1|20|3.0") && w.has("@ai.mine_channel|600|180|Z1"), "{}", w.log());
    let ch = w.e.mine_channels().clone();
    assert_eq!(ch.0.len(), 1);
    let mines = &w.e.naval_ops().mines;
    assert!(mines.len() >= 10, "{} mines\n{}", mines.len(), w.log());
    assert!(mines.values().all(|m| m.side == 1 && !ch.in_lane(1, m.lat, m.lon)));
    // The layer was kept out of the sea patrol while it laid.
    assert!(w.e.missions().values().all(|m| !m.legs.contains_key(&UnitId(1)) || m.ended.is_some()));
}

/// Offensive mining of an enemy zone at sea waits for the escalation level that allows it.
#[test]
fn offensive_mining_waits_for_the_escalation_level() {
    let run = |level: u8| {
        let mut w = World::new(4);
        w.layer(1, 55.0, 18.0);
        w.objective(1, ObjectiveKind::Destroy { zone: zone(55.2, 18.0, 6.0), platforms: vec![] });
        w.e.set_geopolitics(GeoConfig { delay_s: 7200.0, legitimacy_min: 40.0 }, [level, level], [Territory::default(), Territory::default()], Territory::default(),
            [17.0 * DEG, 54.0 * DEG, 19.0 * DEG, 56.0 * DEG]);
        w.e.set_geo_ai([false, true]);
        w.ai();
        w.run(5);
        w
    };
    let low = run(2);
    assert!(low.has("@ai.mine_lay_capped|Z1|3|2") && !low.has("@ai.mine_lay_off"), "{}", low.log());
    let high = run(3);
    assert!(high.has("@ai.mine_lay_off|1|Z1|20|3.0|3") && !high.has("@ai.mine_channel"), "{}", high.log());
}

/// A doctrine without mining lays nothing (each behaviour is switchable).
#[test]
fn a_doctrine_without_mining_lays_nothing() {
    let mut w = World::new(3);
    w.layer(1, 55.0, 18.0);
    w.objective(1, ObjectiveKind::Deny { zone: zone(55.2, 18.0, 6.0), domains: SURFACE });
    let cfg = Config { doctrine: Doctrine::Russia, profile: Profile::Methodical, difficulty: Difficulty::Veteran };
    let mut tu = storm_ai::doctrine::tuning(&cfg);
    tu.d.defensive_mining = false;
    let view = storm_core::engine::ai::SideView::new(&w.e, 1);
    let sit = storm_ai::situation::Situation::build(&view, &storm_ai::situation::Memory::default());
    let mut naval = storm_ai::naval::NavalAi::default();
    let mut th = storm_core::engine::ai::Thought::default();
    naval.think(&view, &sit, &tu, &Default::default(), &mut th);
    assert!(th.orders.is_empty() && th.channels.is_empty() && naval.is_empty(), "{th:?}");
    tu.d.defensive_mining = true;
    naval.think(&view, &sit, &tu, &Default::default(), &mut th);
    assert!(th.orders.iter().any(|c| matches!(c, Command::LayMines { unit: UnitId(1), .. })) && th.channels.len() == 1);
}

/// A ship hit by a mine: the AI sends its minehunter to search the area, which finds and
/// neutralises mines.
#[test]
fn a_mine_hit_sends_the_minehunter() {
    let mut w = World::new(7);
    // A blue field across the route of the red frigate.
    w.e.add_minefield(0, w.mine, 55.1 * DEG, 18.0 * DEG, 400.0, 40).unwrap();
    w.ship(1, 1, 55.0, 18.0, true);
    w.ship(2, 1, 54.9, 18.05, false);
    let hunt = w.e.add_sensor_model(sensor(SensorKind::MineHunting, storm_core::engine::navalops::HUNT_RANGE, None));
    w.e.fit_sensors(UnitId(2), vec![Fit { model: hunt, on: true }]).unwrap();
    w.e.submit(Command::Goto { unit: UnitId(1), lat: 55.2 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    w.ai();
    w.run(8 * 60);
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { target: UnitId(1), .. })), "the frigate fires a mine");
    assert!(w.has("@ai.mine_hunt_suspect|2|"), "{}", w.log());
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, Event::MineCleared { unit: UnitId(2), .. })), "{}", w.log());
}

/// Registry 26.18: moored mines found are swept (runs over them), not hunted one by one.
#[test]
fn moored_mines_found_are_swept() {
    let mut w = World::new(7);
    // Moored mines fire only on contact (8 m): a dense field.
    w.e.add_minefield(0, w.mine, 55.1 * DEG, 18.0 * DEG, 300.0, 200).unwrap();
    w.e.set_minefield_options(1, 3.0);
    w.ship(1, 1, 55.0, 18.0, true);
    w.ship(2, 1, 54.9, 18.05, false);
    let hunt = w.e.add_sensor_model(sensor(SensorKind::MineHunting, storm_core::engine::navalops::HUNT_RANGE, None));
    w.e.fit_sensors(UnitId(2), vec![Fit { model: hunt, on: true }]).unwrap();
    w.e.submit(Command::Goto { unit: UnitId(1), lat: 55.2 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    w.ai();
    let mut fast = false;
    for _ in 0..120 {
        w.run(1);
        let u = w.e.unit(UnitId(2)).unwrap();
        let near = storm_core::engine::motion::distance(u.lat, u.lon, 55.1 * DEG, 18.0 * DEG) < 2_000.0;
        fast |= near && u.spd > storm_core::engine::navalops::HUNT_SPEED && u.spd <= storm_core::engine::navalops::SWEEP_SPEED_MAX;
    }
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { target: UnitId(1), .. })), "the frigate fires a mine");
    let cleared = w.e.engagements().iter().filter(|ev| matches!(ev, Event::MineCleared { unit: UnitId(2), .. })).count();
    assert!(fast && cleared >= 2, "sweeping {fast}, {cleared} cut: {}", w.log());
}

/// A ship short of fuel replenishes at sea from the side's tanker, which then keeps station
/// behind the patrol.
#[test]
fn a_ship_short_of_fuel_replenishes_at_sea_and_the_tanker_follows_the_patrol() {
    let mut w = World::new(5);
    w.ship(1, 1, 55.0, 18.0, true);
    w.e.spawn(UnitSpec { id: UnitId(2), side: 1, platform: 2, lat: 54.9 * DEG, lon: 18.1 * DEG, alt: 0.0, hdg: 0.0, max_speed: 10.0,
        motion: Motion::Sea(w.ship), spd: 0.0, fuel: 400_000.0, home: None }).unwrap();
    w.e.set_cargo(UnitId(2), 2_000_000.0).unwrap();
    // 20 % of its fuel.
    w.e.spawn(UnitSpec { id: UnitId(3), side: 1, platform: 3, lat: 55.05 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 14.0,
        motion: Motion::Sea(w.ship), spd: 0.0, fuel: 100_000.0, home: None }).unwrap();
    w.e.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w.gun, 8)], stores: vec![], channels: 0 }).unwrap();
    w.objective(1, ObjectiveKind::Deny { zone: zone(55.3, 18.0, 10.0), domains: SURFACE });
    w.ai();
    w.run(5 * 60);
    assert!(w.has("@ai.ras|3|20|2|"), "{}", w.log());
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, Event::Replenished { unit: UnitId(3), tanker: UnitId(2), .. })), "{}", w.log());
    assert!(w.has("@ai.ras_station|2|SUW-"), "{}", w.log());
    // The tanker was never put on the patrol.
    assert!(w.e.missions().values().all(|m| !m.legs.contains_key(&UnitId(2))));
}

/// The helicopters with a dipping sonar dip around the ships of an anti-submarine patrol.
#[test]
fn helicopters_dip_around_an_asw_patrol() {
    let mut w = World::new(6);
    w.ship(1, 1, 55.2, 18.0, true);
    let heli = w.e.add_air_model(helicopter());
    w.e.spawn(UnitSpec { id: UnitId(5), side: 1, platform: 5, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 300.0, hdg: 0.0, max_speed: 70.0,
        motion: Motion::Air(heli), spd: 50.0, fuel: 1_800.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    let dip = SonarPhys { di: 15.0, rd_passive: 10.0, rd_active: 10.0, sl_active: 215.0, bands: 4, active_band: 2, depth: 100.0, self_noise: 50.0, hull: false };
    let s = w.e.add_sensor_model(sensor(SensorKind::SonarActive, 15_000.0, Some(dip)));
    w.e.fit_sensors(UnitId(5), vec![Fit { model: s, on: true }]).unwrap();
    w.objective(1, ObjectiveKind::Deny { zone: zone(55.2, 18.0, 15.0), domains: SUBSURFACE });
    w.ai();
    w.run(20);
    assert!(w.has("@ai.dip|5|ASW-1|15"), "{}", w.log());
    assert!(w.e.naval_ops().dips.contains_key(&UnitId(5)) || w.e.unit(UnitId(5)).is_some_and(|u| u.spd < 3.0), "{:?}", w.e.unit(UnitId(5)));
}

/// A transport under way gets an armed escort ahead of it; the state of the commander with a
/// naval task survives a save.
#[test]
fn a_transport_under_way_is_escorted() {
    let mut w = World::new(8);
    w.ship(1, 1, 55.0, 18.0, false);
    w.ship(2, 1, 55.1, 18.3, true);
    w.e.submit(Command::Goto { unit: UnitId(1), lat: 55.0 * DEG, lon: 19.5 * DEG, speed: 8.0 });
    w.ai();
    w.run(120);
    assert!(w.has("@ai.convoy_escort|2|1|22|~ai.convoy.surface"), "{}", w.log());
    let (t, e) = (w.e.unit(UnitId(1)).unwrap(), w.e.unit(UnitId(2)).unwrap());
    let d = storm_core::engine::motion::distance(t.lat, t.lon, e.lat, e.lon);
    assert!(d < 8_000.0, "escort {d} m from the transport {t:?} {e:?}");
    storm_ai::install();
    let back = Engine::from_snapshot(&storm_core::engine::save::Snapshot::from_bytes(&w.e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), w.e.fingerprint());
}

/// Lot M30a (point 27.12): an objective "protect" at sea lays no field around the units it
/// protects; a vehicle with a side-scan sonar is not sent to clear mines (it cannot neutralise).
#[test]
fn protect_lays_no_mines_and_side_scan_vehicles_are_not_minehunters() {
    let mut w = World::new(3);
    w.layer(1, 55.0, 18.0);
    w.ship(2, 1, 55.1, 18.0, true);
    w.objective(1, ObjectiveKind::Protect { units: vec![UnitId(2)] });
    w.ai();
    w.run(30);
    assert!(!w.has("@ai.mine_lay_def"), "{}", w.log());
    let mut v = World::new(7);
    v.e.add_minefield(0, v.mine, 55.1 * DEG, 18.0 * DEG, 400.0, 40).unwrap();
    v.ship(1, 1, 55.0, 18.0, true);
    v.ship(2, 1, 54.9, 18.05, false);
    let scan = v.e.add_sensor_model(sensor(SensorKind::SideScan, 100.0, None));
    v.e.fit_sensors(UnitId(2), vec![Fit { model: scan, on: true }]).unwrap();
    v.e.submit(Command::Goto { unit: UnitId(1), lat: 55.2 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    v.ai();
    v.run(3 * 60);
    assert!(v.e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { target: UnitId(1), .. })), "the frigate fires a mine");
    assert!(!v.has("@ai.mine_hunt"), "{}", v.log());
}

/// Requirement F-30: with the doctrine option `naval_missions`, the known mines get a mine
/// clearance mission (the minehunter assigned), and a transport under way a convoy mission with
/// its escort.
#[test]
fn with_naval_missions_the_ai_clears_known_mines_and_convoys_its_transports_by_missions() {
    use storm_core::engine::missions::MissionKind;
    fn tune(t: &mut storm_ai::doctrine::Tuning) { t.d.naval_missions = true; }
    let cfg = Config { doctrine: Doctrine::Russia, profile: Profile::Methodical, difficulty: Difficulty::Veteran };
    // A red field found by a blue (side 1) minehunter stopped in it, a frigate of the side nearby.
    let mut w = World::new(7);
    w.e.add_minefield(0, w.mine, 55.1 * DEG, 18.0 * DEG, 400.0, 10).unwrap();
    w.ship(1, 1, 55.0, 18.0, true);
    w.ship(2, 1, 55.1, 18.0, false);
    let hunt = w.e.add_sensor_model(sensor(SensorKind::MineHunting, storm_core::engine::navalops::HUNT_RANGE, None));
    w.e.fit_sensors(UnitId(2), vec![Fit { model: hunt, on: true }]).unwrap();
    storm_ai::attach_tuned(&mut w.e, 1, cfg, tune);
    w.run(20);
    assert!(w.has("@ai.mcm_mission|MCM-1|2|"), "{}", w.log());
    assert!(!w.has("@ai.mine_hunt|"), "{}", w.log());
    let m = w.e.missions().values().find(|m| m.side == 1 && matches!(m.kind, MissionKind::MineClear { .. })).expect("mission").clone();
    assert!(m.legs.contains_key(&UnitId(2)) || m.last_units.contains(&UnitId(2)), "{m:?}");
    // A transport under way and an armed ship: a convoy mission with it as escort.
    let mut v = World::new(8);
    v.ship(1, 1, 55.0, 18.0, false);
    v.ship(2, 1, 55.1, 18.3, true);
    v.e.submit(Command::Goto { unit: UnitId(1), lat: 55.0 * DEG, lon: 19.5 * DEG, speed: 8.0 });
    storm_ai::attach_tuned(&mut v.e, 1, cfg, tune);
    v.run(120);
    assert!(v.has("@ai.convoy_mission|CONVOY-1|1|1|"), "{}", v.log());
    assert!(!v.has("@ai.convoy_escort"), "{}", v.log());
    let c = v.e.missions().values().find(|m| matches!(m.kind, MissionKind::Convoy { .. })).expect("convoy");
    assert_eq!(v.e.nav_missions().ships[&c.id].iter().copied().collect::<Vec<_>>(), vec![UnitId(1)]);
    let (t, e) = (v.e.unit(UnitId(1)).unwrap(), v.e.unit(UnitId(2)).unwrap());
    let d = storm_core::engine::motion::distance(t.lat, t.lon, e.lat, e.lon);
    assert!(d < 10_000.0, "escort {d} m from the transport");
}
