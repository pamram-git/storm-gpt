//! Lot M23 (point 7.5, artillery part): the AI uses its side's field and rocket artillery as the
//! player can, with the same orders, the same delays and only its side's view.

use storm_ai::{attach, Config, Difficulty, Doctrine, Profile};
use storm_core::engine::ai::SideView;
use storm_core::engine::sense::{Fit, SensorKind, SensorModel, Signature, AIR, LAND};
use storm_core::engine::weapons::{Aim, Arsenal, Launcher, WeaponKind, WeaponModel};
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

/// An indirect-fire weapon reaching `km` against land (a howitzer, or a theatre missile beyond 100 km).
fn indirect(km: f64) -> WeaponModel {
    let none = storm_core::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    WeaponModel { name: format!("indirect {km} km"), kind: WeaponKind::Indirect, range_min: [0.0; 4], range_max: [0.0, 0.0, km * 1000.0, 0.0], speed: 900.0,
        explosive: 10.0, pok: [0.0; 4], needs_channel: false, kin: None, profile: none, stage: None, seeker: None,
        lethal_radius: storm_core::engine::weapons::lethal_radius(10.0), decoy: None, cep: [0.0, 0.0064], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.02 }
}

fn launcher(weapon: u32, ready: u32, reserve: u32) -> Launcher {
    Launcher { weapon, ready, capacity: ready, reserve, cycle: 1000, reload: 1000, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }
}

/// Flat ground at 55° N 20° E, a clear summer day; side 1 to the AI.
struct World { e: Engine, tank: u32, how: u32, sig: u32 }

impl World {
    fn new(seed: u64) -> World {
        use storm_core::weather::{Conditions, Timeline, Weather};
        let mut e = Engine::new(seed);
        e.set_land(std::sync::Arc::new(Flat));
        e.set_start(storm_core::astro::unix_time(2027, 6, 21, 11, 0, 0.0));
        e.set_weather(Weather { default: Timeline(vec![(Tick(0), Conditions { wind_speed: 0.0, visibility: 20_000.0, ..Conditions::default() })]), zones: vec![] });
        let tank = e.add_ground_model(tracked());
        let how = e.add_weapon_model(indirect(30.0));
        let sig = e.add_signature(Signature { visual: [6000.0; 4], visual_class: [4000.0; 4], ..Default::default() });
        World { e, tank, how, sig }
    }
    /// A ground unit at (lat, lon) degrees, of type `platform`.
    fn unit(&mut self, id: u32, side: u8, platform: u32, lat: f64, lon: f64) -> UnitId {
        self.e.spawn(UnitSpec { id: UnitId(id), side, platform, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 15.0,
            motion: Motion::Ground(self.tank), spd: 0.0, fuel: 1000.0, home: None }).unwrap();
        self.e.set_signature(UnitId(id), self.sig).unwrap();
        UnitId(id)
    }
    /// A howitzer battery (type 20 for side 1, 21 for side 0).
    fn battery(&mut self, id: u32, side: u8, lat: f64, lon: f64) -> UnitId {
        let u = self.unit(id, side, 20 + u32::from(side == 0), lat, lon);
        self.e.fit_weapons(u, Arsenal { launchers: vec![launcher(self.how, 6, 30)], stores: vec![], channels: 0 }).unwrap();
        u
    }
    /// An observer with a 6 km eye (identifies what it sees within the classification range).
    fn eyes(&mut self, id: UnitId) {
        let m = self.e.add_sensor_model(SensorModel { name: "eye".into(), kind: SensorKind::Visual, domains: LAND, range_max: 8_000.0, scan: 1.0,
            accuracy_range: 20.0, accuracy_angle: 0.002, emitter: None, esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar: None });
        self.e.fit_sensors(id, vec![Fit { model: m, on: true }]).unwrap();
    }
    #[allow(dead_code)]
    fn ai(&mut self, doctrine: Doctrine) { attach(&mut self.e, 1, Config { doctrine, profile: Profile::Methodical, difficulty: Difficulty::Expert }); }
    fn run_s(&mut self, s: u64) { let t = self.e.tick().0; self.e.run_until(Tick(t + 100 * s)); }
    #[allow(dead_code)]
    fn has(&self, text: &str) -> bool { self.e.decisions().iter().any(|d| d.text.starts_with(text)) }
    #[allow(dead_code)]
    fn log(&self) -> String { self.e.decisions().iter().map(|d| format!("{:>6} {}", d.tick.0 / 100, d.text)).collect::<Vec<_>>().join("\n") }
}

// ---- Step 1: the side's view of its own indirect-fire units ----

#[test]
fn the_view_lists_the_sides_own_artillery_only() {
    let mut w = World::new(3);
    let bat = w.battery(10, 1, 55.0, 20.0);
    w.unit(11, 1, 30, 55.01, 20.0); // a tank, no artillery
    // A theatre missile launcher (400 km): left to the strikes, not a fire unit.
    let msl = w.e.add_weapon_model(indirect(400.0));
    let tel = w.unit(12, 1, 31, 55.02, 20.0);
    w.e.fit_weapons(tel, Arsenal { launchers: vec![launcher(msl, 2, 0)], stores: vec![], channels: 0 }).unwrap();
    // An enemy battery: never in side 1's list.
    w.battery(50, 0, 55.3, 20.0);
    // A battery with nothing left.
    let empty = w.battery(13, 1, 55.0, 20.1);
    w.e.fit_weapons(empty, Arsenal { launchers: vec![launcher(w.how, 0, 0)], stores: vec![], channels: 0 }).unwrap();
    w.run_s(1);
    let v = SideView::new(&w.e, 1);
    let f = v.fire_units();
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].id, bat);
    assert!((f[0].reach - 30_000.0).abs() < 1e-6);
    assert_eq!((f[0].rounds, f[0].ready_rounds), (36, 6));
    assert!(f[0].ready);
    // Type knowledge: the enemy's battery type fires indirect, a tank or a theatre missile does not.
    assert!(v.fires_indirect(21) && v.fires_indirect(20));
    assert!(!v.fires_indirect(30) && !v.fires_indirect(31));
    // Side 0 sees its own battery only.
    let v0 = SideView::new(&w.e, 0);
    assert_eq!(v0.fire_units().iter().map(|f| f.id).collect::<Vec<_>>(), vec![UnitId(50)]);
}

#[test]
fn a_battery_firing_or_ordered_to_attack_is_not_ready() {
    let mut w = World::new(4);
    let bat = w.battery(10, 1, 55.0, 20.0);
    let obs = w.unit(11, 1, 30, 55.15, 20.0);
    w.eyes(obs);
    w.unit(50, 0, 40, 55.19, 20.0);
    w.run_s(30);
    let c = w.e.picture(1).track_of(UnitId(50)).expect("the observer sees the enemy").contact;
    assert!(SideView::new(&w.e, 1).fire_units()[0].ready);
    w.e.submit(Command::Attack { unit: bat, contact: c });
    w.run_s(1);
    let f = SideView::new(&w.e, 1).fire_units();
    assert!(!f[0].ready, "{f:?}");
}

// ---- Step 2: support of the units in contact ----

/// Side 1 (AI): a battery 20 km south of a friendly tank that sees an enemy tank `gap_km` north of it.
fn contact_world(seed: u64, gap_km: f64) -> World {
    let mut w = World::new(seed);
    w.battery(10, 1, 55.05, 20.0);
    let obs = w.unit(11, 1, 30, 55.18, 20.0);
    w.eyes(obs);
    w.unit(50, 0, 40, 55.18 + gap_km / 111.2, 20.0);
    // Point 27.19: weapons tight (the default) now fire on the identified contacts with every
    // weapon; the side holds its fire until a commander takes over (weapons free) or orders.
    w.e.submit(Command::SetSideRoe { side: 1, level: storm_core::engine::weapons::RoeLevel::Hold });
    w
}

/// What the commander would order now with the doctrine changed by `f` (no order sent).
fn would_order(w: &World, f: impl Fn(&mut storm_ai::doctrine::Tuning)) -> storm_core::engine::ai::Thought { would_order_for(w, &[], f) }

/// Same, `ours` being the commander's missions.
fn would_order_for(w: &World, ours: &[u32], f: impl Fn(&mut storm_ai::doctrine::Tuning)) -> storm_core::engine::ai::Thought {
    let v = SideView::new(&w.e, 1);
    let mut mem = storm_ai::situation::Memory::default();
    mem.update(&v);
    let sit = storm_ai::situation::Situation::build(&v, &mem);
    let mut tu = storm_ai::doctrine::tuning(&Config { doctrine: Doctrine::Russia, profile: Profile::Methodical, difficulty: Difficulty::Expert });
    f(&mut tu);
    let mut th = storm_core::engine::ai::Thought::default();
    storm_ai::artillery::think(&v, &sit, &tu, &ours.iter().copied().collect(), false, &mut th);
    th
}

#[test]
fn a_unit_in_contact_gets_the_fire_of_the_nearest_battery() {
    let mut w = contact_world(5, 3.0);
    w.ai(Doctrine::Russia);
    w.run_s(60);
    assert!(w.has("@ai.arty_support|10|"), "{}", w.log());
    let c = w.e.picture(1).track_of(UnitId(50)).unwrap().contact;
    assert_eq!(SideView::new(&w.e, 1).attack_of(UnitId(10)), Some(c));
    // One order, not one a second while it travels or fires.
    assert_eq!(w.e.decisions().iter().filter(|d| d.text.starts_with("@ai.arty_support")).count(), 1, "{}", w.log());
    w.run_s(240);
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, storm_core::engine::weapons::Event::Launch { shooter, .. } if *shooter == UnitId(10))), "the battery fires");
}

#[test]
fn no_support_far_from_friends_nor_danger_close_nor_when_switched_off() {
    // The enemy 6 km from the friendly tank, seen (a large signature): not in contact (4 km).
    let mut far = contact_world(6, 6.0);
    let big = far.e.add_signature(Signature { visual: [20_000.0; 4], visual_class: [15_000.0; 4], ..Default::default() });
    far.e.set_signature(UnitId(50), big).unwrap();
    far.run_s(20);
    assert!(far.e.picture(1).track_of(UnitId(50)).is_some());
    assert!(would_order(&far, |_| {}).orders.is_empty());
    // Danger close: the enemy 300 m from the friendly tank.
    let mut close = contact_world(7, 0.3);
    close.run_s(20);
    assert!(close.e.picture(1).track_of(UnitId(50)).is_some());
    assert!(would_order(&close, |_| {}).orders.is_empty());
    // In contact, but the doctrine switches the support off.
    let mut on = contact_world(8, 3.0);
    on.run_s(20);
    assert_eq!(would_order(&on, |_| {}).orders.len(), 1);
    assert!(would_order(&on, |t| t.d.artillery_support = false).orders.is_empty());
}

// ---- Step 3: preparation of the AI's ground attacks ----

/// Side 1 (AI) must take a zone 10 km north of its assault group, where an enemy tank stands; an
/// airborne radar sees the ground; a battery behind the group. `level`: escalation allowed (both
/// sides), none for no geopolitics.
fn assault_world(seed: u64, level: Option<u8>) -> World {
    let mut w = assault_ground(seed, level);
    w.ai(Doctrine::Russia);
    w
}

/// The same world without its commander.
fn assault_ground(seed: u64, level: Option<u8>) -> World {
    use storm_core::engine::missions::{Objective, ObjectiveKind, Zone};
    let mut w = World::new(seed);
    w.battery(10, 1, 55.15, 20.0);
    let ids: Vec<UnitId> = (0..3).map(|k| w.unit(20 + k, 1, 30, 55.20, 20.0 + 0.01 * f64::from(k))).collect();
    w.e.add_formation("Assaut", ids);
    w.unit(50, 0, 40, 55.29, 20.0);
    let r = w.e.add_sensor_model(SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: LAND, range_max: 150_000.0, scan: 1.0, accuracy_range: 50.0,
        accuracy_angle: 0.001, emitter: Some(storm_core::engine::sense::Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: storm_core::math::PI }),
        esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: None, sonar: None });
    w.e.spawn(UnitSpec { id: UnitId(1), side: 1, platform: 60, lat: 55.25 * DEG, lon: 20.3 * DEG, alt: 8000.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    w.e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    let sig = w.e.add_signature(Signature { rcs: [10.0; 4], visual: [6000.0; 4], visual_class: [4000.0; 4], ..Default::default() });
    w.e.set_signature(UnitId(50), sig).unwrap();
    w.e.add_objective(Objective { id: 1, side: 1, name: "Prendre la crete".into(), kind: ObjectiveKind::Take { zone: Zone { lat: 55.29 * DEG, lon: 20.0 * DEG, radius: 3_000.0 } }, value: 10.0, phase: 1 }).unwrap();
    if let Some(l) = level {
        use storm_core::engine::geopol::{GeoConfig, Territory};
        w.e.set_geopolitics(GeoConfig { delay_s: 7200.0, legitimacy_min: 40.0 }, [l, l], [Territory::default(), Territory::default()], Territory::default(),
            [19.0 * DEG, 54.0 * DEG, 21.0 * DEG, 56.0 * DEG]);
        w.e.set_geo_ai([false, true]);
    }
    w
}

#[test]
fn a_ground_attack_of_the_ai_is_prepared_by_its_artillery() {
    let mut w = assault_world(9, None);
    w.run_s(120);
    assert!(w.has("@ai.arty_prep|"), "{}", w.log());
    assert!(!w.has("@ai.arty_support"), "the enemy is far from the assault group: preparation, not support\n{}", w.log());
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, storm_core::engine::weapons::Event::Launch { shooter, .. } if *shooter == UnitId(10))), "the battery fires");
}

#[test]
fn the_preparation_follows_its_switch_and_window() {
    use storm_core::engine::missions::{MissionKind, Zone};
    // Without the AI attached: the attack defined by hand, as the commander would.
    let mut w = assault_ground(10, None);
    w.run_s(30);
    let id = (1 << 24) | 77;
    w.e.define_mission(id, 1, "Assaut", MissionKind::GroundAttack { zone: Zone { lat: 55.29 * DEG, lon: 20.0 * DEG, radius: 3_000.0 } }).unwrap();
    assert_eq!(would_order_for(&w, &[id], |_| {}).orders.len(), 1);
    assert!(would_order_for(&w, &[], |_| {}).orders.is_empty(), "a mission of the scenario, not the commander's");
    assert!(would_order_for(&w, &[id], |t| t.d.artillery_preparation = false).orders.is_empty());
    // Past the window of the doctrine.
    w.run_s((storm_ai::doctrine::params(Doctrine::Russia).artillery_prep_min * 60.0) as u64 + 60);
    assert!(w.e.picture(1).track_of(UnitId(50)).is_some());
    assert!(would_order_for(&w, &[id], |_| {}).orders.is_empty());
}

#[test]
fn the_preparation_waits_for_the_escalation_level() {
    let mut low = assault_world(9, Some(1));
    low.run_s(180);
    assert!(low.has("@ai.arty_prep_capped|") && !low.has("@ai.arty_prep|"), "{}", low.log());
    let mut high = assault_world(9, Some(2));
    high.run_s(180);
    assert!(high.has("@ai.arty_prep|") && !high.has("@ai.arty_prep_capped"), "{}", high.log());
}

// ---- Step 4: counter-battery ----

/// Side 1 (AI): a battery, and a friendly tank that sees an enemy unit of type `platform` 6 km north
/// of it (out of contact), close enough to identify it.
fn battery_seen(seed: u64, enemy_battery: bool) -> World {
    let mut w = World::new(seed);
    w.battery(10, 1, 55.05, 20.0);
    let obs = w.unit(11, 1, 30, 55.18, 20.0);
    w.eyes(obs);
    let lat = 55.18 + 6.0 / 111.2;
    let foe = if enemy_battery { w.battery(50, 0, lat, 20.0) } else { w.unit(50, 0, 40, lat, 20.0) };
    let big = w.e.add_signature(Signature { visual: [20_000.0; 4], visual_class: [15_000.0; 4], ..Default::default() });
    w.e.set_signature(foe, big).unwrap();
    // Point 27.19: weapons tight (the default) now fire on the identified contacts with every
    // weapon; the side holds its fire until a commander takes over (weapons free) or orders.
    w.e.submit(Command::SetSideRoe { side: 1, level: storm_core::engine::weapons::RoeLevel::Hold });
    w
}

#[test]
fn an_enemy_battery_identified_draws_counter_battery_fire() {
    let mut w = battery_seen(11, true);
    w.ai(Doctrine::Russia);
    w.run_s(60);
    assert!(w.has("@ai.arty_counter|10|"), "{}", w.log());
    assert!(!w.has("@ai.arty_support"), "{}", w.log());
    w.run_s(240);
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, storm_core::engine::weapons::Event::Launch { shooter, .. } if *shooter == UnitId(10))), "the battery fires");
}

#[test]
fn no_counter_battery_on_other_units_nor_when_switched_off() {
    let mut tank = battery_seen(12, false);
    tank.run_s(30);
    let tr = tank.e.picture(1).track_of(UnitId(50)).expect("seen").clone();
    assert_eq!(tr.class, storm_core::engine::sense::Class::Identified);
    assert!(would_order(&tank, |_| {}).orders.is_empty());
    let mut arty = battery_seen(12, true);
    arty.run_s(30);
    assert_eq!(would_order(&arty, |_| {}).orders.len(), 1);
    assert!(would_order(&arty, |t| t.d.artillery_counter_battery = false).orders.is_empty());
}

// ---- Step 5: honesty ----

/// An enemy battery never seen by the side, within reach of the AI's battery, changes no decision
/// and no state of the commander (the AI sees only its side's picture).
#[test]
fn an_enemy_never_seen_changes_no_artillery_decision() {
    let run = |hidden: bool| {
        let mut w = contact_world(13, 2.5);
        // 25 km north of the friendly tank: out of every sensor of the side, 21 km from the AI's battery.
        if hidden { w.battery(60, 0, 55.18 + 25.0 / 111.2, 20.0); }
        w.ai(Doctrine::Nato);
        w.run_s(300);
        w
    };
    let (a, b) = (run(false), run(true));
    assert!(b.e.picture(1).track_of(UnitId(60)).is_none(), "never seen");
    assert!(a.has("@ai.arty_support|10|"), "{}", a.log());
    assert_eq!(a.e.decisions(), b.e.decisions());
    assert_eq!(a.e.snapshot().ai.states, b.e.snapshot().ai.states);
    assert_eq!(SideView::new(&a.e, 1).attack_of(UnitId(10)), SideView::new(&b.e, 1).attack_of(UnitId(10)));
}

// ---- Lot M26: counter-battery on a firing point located by a weapon-locating radar ----

/// Side 1 (AI): a battery and an air-search radar next to it, weapon-locating (45 km rockets,
/// 23 km shells) when `locator`; an enemy battery 17 km north fires one salvo at them. No other
/// sensor of side 1 sees it.
fn located_world(seed: u64, locator: bool) -> World {
    let mut w = World::new(seed);
    w.battery(10, 1, 55.05, 20.0);
    let radar = w.unit(12, 1, 31, 55.06, 20.0);
    let m = w.e.add_sensor_model(SensorModel { name: "radar".into(), kind: SensorKind::Radar, domains: AIR, range_max: 100_000.0, scan: 2.0,
        accuracy_range: 50.0, accuracy_angle: 0.01, emitter: None, esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: None, sonar: None });
    if locator { w.e.set_weapon_locator(m, 45_000.0, 23_000.0); }
    w.e.fit_sensors(radar, vec![Fit { model: m, on: true }]).unwrap();
    let foe = w.battery(50, 0, 55.06 + 17.0 / 111.2, 20.0);
    w.e.submit(Command::Fire { unit: foe, launcher: 0, aim: Aim::Point { lat: 55.05 * DEG, lon: 20.0 * DEG, alt: 0.0 }, salvo: 2 });
    w
}

#[test]
fn a_firing_point_located_by_radar_draws_counter_battery_fire_without_identification() {
    let mut w = located_world(14, true);
    w.run_s(15);
    let tr = w.e.picture(1).track_of(UnitId(50)).expect("located").clone();
    assert_ne!(tr.class, storm_core::engine::sense::Class::Identified);
    assert_eq!(would_order(&w, |_| {}).orders.len(), 1);
    assert!(would_order(&w, |t| t.d.artillery_counter_battery = false).orders.is_empty());
    // Without the locating mode, the side has nothing to fire at.
    let mut blind = located_world(14, false);
    blind.run_s(15);
    assert!(blind.e.picture(1).track_of(UnitId(50)).is_none());
    assert!(would_order(&blind, |_| {}).orders.is_empty());
}

// ---- Lot M31d (point 26.22): shoot and scoot from the doctrine ----

#[test]
fn the_nato_doctrine_switches_shoot_and_scoot_on_for_a_side_with_artillery() {
    for (doctrine, on) in [(Doctrine::Nato, true), (Doctrine::Russia, false)] {
        let mut w = World::new(31);
        w.battery(1, 1, 55.0, 20.0);
        w.ai(doctrine);
        w.run_s(5);
        assert_eq!(w.e.shoot_scoot_on(UnitId(1)), on, "{doctrine:?}\n{}", w.log());
        assert_eq!(w.has("@ai.shoot_scoot_on"), on);
    }
    // Without artillery, nothing is set (the fingerprints of such scenarios stay).
    let mut w = World::new(31);
    w.unit(2, 1, 5, 55.0, 20.0);
    w.ai(Doctrine::Nato);
    w.run_s(5);
    assert!(w.e.emplacement().is_empty());
}
