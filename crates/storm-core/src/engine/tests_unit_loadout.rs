//! Lot P18.2b: the loadout ordered by the player for an aircraft at its rearming (published
//! configuration or loadout template), refused with its reason when it cannot be taken; saved,
//! resumed and replayed bit for bit. Fixed seeds: each run is deterministic.

use super::airlog::{LoadoutDef, RearmResult, TEMPLATE_KEY};
use super::save::Snapshot;
use super::weapons::{Arsenal, Launcher, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;

fn weapon(name: &str, range: [f64; 4]) -> WeaponModel {
    let none = crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    WeaponModel { name: name.into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: range, speed: 300.0, explosive: 20.0,
        pok: [0.9; 4], needs_channel: false, kin: None, profile: none, stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [0.0; 2],
        rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

fn launcher(weapon: u32, n: u32) -> Launcher {
    Launcher { weapon, ready: n, capacity: n, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }
}

fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }

fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }

fn load_of(e: &Engine, id: u32) -> Vec<(u32, u32)> { e.arsenal(UnitId(id)).unwrap().launchers.iter().map(|l| (l.weapon, l.ready)).collect() }

/// A fighter on the ground at a base (stock: 10 air-to-air missiles, 10 bombs, 2 cruise missiles),
/// carrying 4 bombs; catalog of its platform: 0 "strike" (4 bombs), 1 "cap" (4 AAM), then the
/// template 2 "heavy" (4 cruise missiles).
fn base(seed: u64) -> (Engine, [u32; 3]) {
    let mut e = Engine::new(seed);
    let f = e.add_air_model(crate::flight::test_fighter());
    let aam = e.add_weapon_model(weapon("AAM", [120_000.0, 0.0, 0.0, 0.0]));
    let bomb = e.add_weapon_model(weapon("BOMB", [0.0, 8_000.0, 8_000.0, 0.0]));
    let cm = e.add_weapon_model(weapon("CRUISE", [0.0, 300_000.0, 300_000.0, 0.0]));
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(f), spd: 0.0, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(bomb, 4)], stores: vec![], channels: 0 }).unwrap();
    e.set_base_stock("B", 55.0 * DEG, 18.0 * DEG, [(aam, 10), (bomb, 10), (cm, 2)].into());
    e.set_loadout_catalog(1, vec![
        LoadoutDef { key: "strike".into(), name: "strike".into(), launchers: vec![launcher(bomb, 4)] },
        LoadoutDef { key: "cap".into(), name: "cap".into(), launchers: vec![launcher(aam, 4)] },
    ]);
    e.add_loadout_templates(1, vec![LoadoutDef { key: format!("{TEMPLATE_KEY}heavy"), name: "heavy".into(), launchers: vec![launcher(cm, 4)] }]);
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(3_000) });
    (e, [aam, bomb, cm])
}

#[test]
fn the_player_orders_the_loadout_of_an_aircraft_at_its_rearming() {
    let (mut e, [aam, bomb, _]) = base(91);
    assert!(!e.exec(e.tick(), Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(9) }), "no such configuration");
    e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(1) });
    run_s(&mut e, 3);
    assert_eq!(load_of(&e, 1), vec![(aam, 4)], "{:?}", e.decisions());
    let stock = &e.world.resource::<damage::Airbases>().stocks[0].items;
    assert_eq!((stock[&aam], stock[&bomb]), (6, 14), "the bombs went back to the stock");
    assert!(said(&e, "@air.rearm_fitted|1|cap"), "{:?}", e.decisions());
    assert_eq!(e.unit_loadouts().outcomes[&UnitId(1)].result, RearmResult::Fitted);
    // The order stands: no other change, and it wins over the choice of a strike mission.
    e.define_mission(1, 0, "STRIKE-1", missions::MissionKind::Strike { zone: missions::Zone { lat: 56.0 * DEG, lon: 18.0 * DEG, radius: 10_000.0 }, domains: sense::LAND, alt: 3_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    let n = e.decisions().len();
    run_s(&mut e, 5);
    assert_eq!(load_of(&e, 1), vec![(aam, 4)]);
    assert_eq!(e.decisions().len(), n, "{:?}", e.decisions());
    // Back to the automatic choice: the mission's choice applies again.
    e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: None });
    run_s(&mut e, 3);
    assert!(e.unit_loadouts().is_empty());
    assert_eq!(load_of(&e, 1), vec![(bomb, 4)], "{:?}", e.decisions());
}

#[test]
fn a_refused_rearming_says_why_and_the_aircraft_keeps_its_weapons() {
    // Not enough rounds in the stock: the template wants 4 cruise missiles, the base has 2.
    let (mut e, [_, bomb, cm]) = base(92);
    e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(2) });
    run_s(&mut e, 3);
    assert_eq!(load_of(&e, 1), vec![(bomb, 4)]);
    assert_eq!(e.unit_loadouts().outcomes[&UnitId(1)].result, RearmResult::Short(vec![(cm, 4, 2)]));
    assert!(said(&e, "@air.rearm_short|1|heavy|4 × CRUISE (2)"), "{:?}", e.decisions());
    // Said once for the turnaround.
    let n = e.decisions().len();
    run_s(&mut e, 5);
    assert_eq!(e.decisions().len(), n);

    // A configuration barred to the aircraft's nation.
    let (mut e, [_, bomb, _]) = base(93);
    e.bar_loadouts(UnitId(1), vec![1]);
    e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(1) });
    run_s(&mut e, 3);
    assert_eq!(load_of(&e, 1), vec![(bomb, 4)]);
    assert!(said(&e, "@air.rearm_barred|1|cap"), "{:?}", e.decisions());

    // No stock at its base: refused (registry 27.4 opens a stock only for the ordinary rearming of
    // a base of the side; here the aircraft is away from any base with a stock).
    let (mut e, _) = base(94);
    e.world.resource_mut::<damage::Airbases>().stocks.clear();
    e.world.resource_mut::<damage::Airbases>().stocks.push(damage::BaseStock { name: "far".into(), lat: 60.0 * DEG, lon: 18.0 * DEG, items: Default::default(), depots_lost: Default::default() });
    e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(1) });
    run_s(&mut e, 3);
    let o = &e.unit_loadouts().outcomes[&UnitId(1)];
    assert!(matches!(o.result, RearmResult::NoStock | RearmResult::Short(_)), "{o:?}");
}

#[test]
fn an_order_given_in_the_air_waits_for_the_landing() {
    let (mut e, [aam, bomb, _]) = base(95);
    e.exec(e.tick(), Command::TakeOff { unit: UnitId(1) });
    e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(1) });
    run_s(&mut e, 3);
    if !matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }) {
        assert_eq!(load_of(&e, 1), vec![(bomb, 4)], "nothing changes in the air");
        assert!(e.unit_loadouts().outcomes.is_empty());
        assert_eq!(e.unit_loadouts().orders.get(&UnitId(1)), Some(&1));
    } else {
        assert_eq!(load_of(&e, 1), vec![(aam, 4)]);
    }
}

#[test]
fn ordered_loadouts_are_saved_resumed_and_replayed_bit_for_bit() {
    let (e0, _) = base(96);
    let initial = e0.snapshot();
    let script = |e: &mut Engine| {
        run_s(e, 2);
        e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(1) });
        run_s(e, 4);
        e.submit(Command::SetUnitLoadout { unit: UnitId(1), loadout: Some(2) });
    };
    let (mut a, _) = base(96);
    script(&mut a);
    run_s(&mut a, 30);

    let (mut b, _) = base(96);
    script(&mut b);
    let bytes = b.snapshot().to_bytes();
    let mut b = Engine::from_snapshot(&Snapshot::from_bytes(&bytes).unwrap()).unwrap();
    b.set_land(a.land());
    run_s(&mut b, 30);

    let c = Engine::replay(&initial, a.journal(), a.tick(), &a.land(), None).unwrap();
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.unit_loadouts(), c.unit_loadouts());
    assert!(!a.unit_loadouts().is_empty());
}
