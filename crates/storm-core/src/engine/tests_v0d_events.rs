//! Requirement F-132: declarative scenario events, one test per trigger and per action.

use super::events::{Actions, Cond, Decided, Event, EventEnd};
use super::missions::{MissionKind, MissionState, Objective, ObjectiveKind, Zone};
use super::save::Snapshot;
use super::*;
use crate::math::DEG;

/// Blue units 1 and 2 at 55° N 20° E, red unit 3 at 56° N, 20° E heading south at 50 m/s.
fn world() -> Engine {
    let mut e = Engine::new(132);
    e.spawn(super::tests::mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(super::tests::mover(2, 0, 55.0, 20.1, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(super::tests::mover(3, 1, 56.0, 20.0, 0.0, 180.0, 50.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(3), lat: 55.0 * DEG, lon: 20.0 * DEG, speed: 50.0 });
    e
}

fn event(name: &str, trigger: Cond, actions: Actions) -> Event { Event { name: name.into(), trigger, conditions: Vec::new(), actions, fired: None } }

fn message(text: &str) -> Actions { Actions { message_en: text.into(), message_fr: text.into(), ..Actions::default() } }

fn kill(e: &mut Engine, id: u32) {
    let ent = e.index[&UnitId(id)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
}

fn fired(e: &Engine, i: usize) -> Option<Tick> { e.scenario_events().events[i].fired }

#[test]
fn time_trigger_fires_once_at_its_second() {
    let mut e = world();
    e.add_event(event("t", Cond::Time { at: Tick(100 * 60) }, message("one minute")));
    e.run_until(Tick(100 * 60));
    assert_eq!(fired(&e, 0), None);
    e.run_until(Tick(100 * 62));
    // Evaluated once a second at its phase, and only once.
    assert_eq!(fired(&e, 0), Some(Tick(100 * 60 + super::events::PHASE)));
    e.run_until(Tick(100 * 70));
    assert_eq!(e.scenario_events().log.len(), 1);
}

#[test]
fn units_lost_trigger_counts_the_listed_units() {
    let mut e = world();
    e.add_event(event("all", Cond::UnitsLost { units: vec![UnitId(1), UnitId(2)], count: 2 }, message("both")));
    e.add_event(event("one", Cond::UnitsLost { units: vec![UnitId(1), UnitId(2)], count: 1 }, message("one")));
    e.run_until(Tick(200));
    kill(&mut e, 2);
    e.run_until(Tick(400));
    assert!(fired(&e, 0).is_none());
    assert!(fired(&e, 1).is_some());
    kill(&mut e, 1);
    e.run_until(Tick(600));
    assert!(fired(&e, 0).is_some());
}

#[test]
fn side_losses_trigger_counts_a_side() {
    let mut e = world();
    e.add_event(event("red", Cond::SideLosses { side: 1, count: 1, domains: 0 }, message("red")));
    e.add_event(event("blue2", Cond::SideLosses { side: 0, count: 2, domains: 0 }, message("blue")));
    kill(&mut e, 1);
    e.run_until(Tick(300));
    assert!(fired(&e, 0).is_none() && fired(&e, 1).is_none());
    kill(&mut e, 3);
    kill(&mut e, 2);
    e.run_until(Tick(500));
    assert!(fired(&e, 0).is_some() && fired(&e, 1).is_some());
}

#[test]
fn zone_trigger_fires_when_a_unit_of_the_side_enters_a_circle_or_a_polygon() {
    let mut e = world();
    // Circle of 10 km at 55.5° N: blue units outside; red unit 3 reaches it after ~45 km (900 s).
    let circle = Zone { lat: 55.5 * DEG, lon: 20.0 * DEG, radius: 10_000.0 };
    e.add_event(event("red in", Cond::InZone { side: 1, zone: circle, polygon: None, domains: 0, count: 1 }, message("red")));
    e.add_event(event("blue in", Cond::InZone { side: 0, zone: circle, polygon: None, domains: 0, count: 1 }, message("blue")));
    let poly: Vec<(f64, f64)> = [(55.25, 19.9), (55.25, 20.1), (55.35, 20.1), (55.35, 19.9)].iter().map(|p| (p.0 * DEG, p.1 * DEG)).collect();
    let (lat, lon, r) = super::shapes::enclosing(&poly);
    e.add_event(event("poly", Cond::InZone { side: 1, zone: Zone { lat, lon, radius: r }, polygon: Some(poly), domains: 0, count: 1 }, message("poly")));
    e.run_until(Tick(100 * 600));
    assert!(fired(&e, 0).is_none());
    e.run_until(Tick(100 * 1000));
    let t = fired(&e, 0).expect("red unit in the circle");
    assert!(t > Tick(100 * 600), "{t:?}");
    assert!(fired(&e, 1).is_none());
    assert!(fired(&e, 2).is_none(), "the polygon is further south");
    // The polygon starts 72 km south of the unit: about 1 440 s at 50 m/s.
    e.run_until(Tick(100 * 1800));
    assert!(fired(&e, 2).is_some());
}

#[test]
fn objective_trigger_fires_when_the_objective_is_decided() {
    let mut e = world();
    e.add_objective(Objective { id: 1, side: 0, name: "Endure".into(), kind: ObjectiveKind::Endure { until: Tick(100 * 30) }, value: 1.0, phase: 1 }).unwrap();
    e.add_event(event("failed", Cond::Objective { id: 1, on: Decided::Failed }, message("no")));
    e.add_event(event("achieved", Cond::Objective { id: 1, on: Decided::Achieved }, message("yes")));
    e.add_event(event("decided", Cond::Objective { id: 1, on: Decided::Either }, message("any")));
    e.run_until(Tick(100 * 20));
    assert!(fired(&e, 1).is_none());
    e.run_until(Tick(100 * 40));
    assert!(fired(&e, 0).is_none());
    assert!(fired(&e, 1).is_some() && fired(&e, 2).is_some());
}

/// Decision of P of 08/12/2026: a "tenir" objective fires an event once held for an hour without
/// a break (`missions::HOLD_S`), at the same second as a mission attached to it would end.
#[test]
fn hold_objective_trigger_fires_after_an_hour_held_as_for_the_missions() {
    let mut e = world();
    // A zone far from every unit: nobody of the other side in it, held from the first second.
    e.add_objective(Objective { id: 1, side: 0, name: "Tenir".into(), kind: ObjectiveKind::Hold { zone: Zone { lat: 50.0 * DEG, lon: 10.0 * DEG, radius: 5_000.0 } }, value: 1.0, phase: 1 }).unwrap();
    e.add_event(event("held", Cond::Objective { id: 1, on: Decided::Achieved }, message("held")));
    e.add_event(event("failed", Cond::Objective { id: 1, on: Decided::Failed }, message("lost")));
    let hold = (super::missions::HOLD_S / crate::time::TICK_S) as u64;
    e.run_until(Tick(hold - 100 * 10));
    assert!(fired(&e, 0).is_none(), "not before an hour held");
    let o = e.objectives()[0].clone();
    assert_eq!(e.objective_decided(&o), None);
    e.run_until(Tick(hold + 100 * 10));
    let t = fired(&e, 0).expect("held for an hour");
    assert!(t >= Tick(hold) && t <= Tick(hold + 100 * 2), "{t:?}");
    assert_eq!(e.objective_decided(&o), Some(true), "same rule as the missions attached to it");
    assert!(fired(&e, 1).is_none());
}

#[test]
fn conditions_must_hold_with_the_trigger() {
    let mut e = world();
    let mut ev = event("late loss", Cond::UnitsLost { units: vec![UnitId(1)], count: 1 }, message("x"));
    ev.conditions.push(Cond::Time { at: Tick(100 * 20) });
    e.add_event(ev);
    kill(&mut e, 1);
    e.run_until(Tick(100 * 10));
    assert!(fired(&e, 0).is_none());
    e.run_until(Tick(100 * 22));
    assert_eq!(fired(&e, 0), Some(Tick(100 * 20 + super::events::PHASE)));
}

#[test]
fn message_action_is_journaled() {
    let mut e = world();
    e.add_event(Event { name: "hello".into(), trigger: Cond::Time { at: Tick(0) }, conditions: vec![],
        actions: Actions { message_en: "Hello".into(), message_fr: "Bonjour".into(), ..Actions::default() }, fired: None });
    e.run_until(Tick(200));
    let s = e.scenario_events();
    assert_eq!(s.log.len(), 1);
    assert_eq!(s.log[0].event, 0);
    assert_eq!(s.events[0].actions.message_fr, "Bonjour");
}

#[test]
fn activate_action_starts_a_held_mission_and_cancel_action_cancels_one() {
    let mut e = world();
    let zone = Zone { lat: 55.2 * DEG, lon: 20.0 * DEG, radius: 5_000.0 };
    e.define_mission(1, 0, "Held", MissionKind::SeaPatrol { zone, asw: false }).unwrap();
    e.define_mission(2, 0, "Open", MissionKind::SeaPatrol { zone, asw: false }).unwrap();
    e.hold_mission(1).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    e.add_event(event("go", Cond::Time { at: Tick(100 * 10) }, Actions { activate: vec![1], cancel: vec![2], ..Actions::default() }));
    e.run_until(Tick(100 * 5));
    assert_eq!(e.missions()[&1].state, MissionState::Waiting);
    assert_eq!(e.missions()[&2].state, MissionState::Active);
    e.run_until(Tick(100 * 12));
    assert_eq!(e.missions()[&1].state, MissionState::Active);
    assert_eq!(e.missions()[&2].state, MissionState::Cancelled);
    assert_eq!(e.mission_of(UnitId(2)), None);
}

#[test]
fn reinforce_action_brings_in_held_units_with_their_orders() {
    let mut e = world();
    e.spawn(super::tests::mover(4, 0, 54.0, 20.0, 0.0, 0.0, 30.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(4), lat: 54.5 * DEG, lon: 20.0 * DEG, speed: 30.0 });
    e.hold_for_event(UnitId(4)).unwrap();
    e.add_event(event("reinforce", Cond::Time { at: Tick(100 * 60) }, Actions { reinforce: vec![UnitId(4)], ..Actions::default() }));
    let fp = e.fingerprint();
    e.run_until(Tick(100 * 30));
    assert!(e.unit(UnitId(4)).is_none());
    assert_ne!(fp, 0);
    e.run_until(Tick(100 * 90));
    let u = e.unit(UnitId(4)).expect("in the world");
    assert!(matches!(u.task, Task::Goto { .. }), "{:?}", u.task);
    assert!(u.lat > 54.0 * DEG, "it moves");
    assert!(e.scenario_events().reserve.is_empty());
}

#[test]
fn roe_action_sets_the_side_and_drops_its_units_own_rules() {
    let mut e = world();
    e.submit(Command::SetRoe { unit: UnitId(1), level: weapons::RoeLevel::Hold });
    e.submit(Command::SetRoe { unit: UnitId(3), level: weapons::RoeLevel::Hold });
    e.add_event(event("free", Cond::Time { at: Tick(100 * 5) }, Actions { roe: Some((0, weapons::RoeLevel::Free)), ..Actions::default() }));
    e.run_until(Tick(100 * 7));
    let r = e.world.resource::<weapons::Roe>();
    assert_eq!(r.sides.get(&0), Some(&weapons::RoeLevel::Free));
    assert!(!r.units.contains_key(&UnitId(1)));
    assert_eq!(r.units.get(&UnitId(3)), Some(&weapons::RoeLevel::Hold), "the other side keeps its rules");
}

#[test]
fn end_action_ends_the_scenario() {
    let mut e = world();
    e.add_event(event("end", Cond::Time { at: Tick(100 * 5) }, Actions { end: Some(EventEnd::Winner(1)), ..Actions::default() }));
    e.run_until(Tick(100 * 7));
    let r = e.ended().expect("ended");
    assert_eq!(r.reason, super::ends::EndReason::Event { winner: Some(1) });
}

#[test]
fn events_are_saved_and_resumed_identically() {
    let mut e = world();
    e.spawn(super::tests::mover(4, 0, 54.0, 20.0, 0.0, 0.0, 30.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(4), lat: 54.5 * DEG, lon: 20.0 * DEG, speed: 30.0 });
    e.hold_for_event(UnitId(4)).unwrap();
    e.add_event(event("first", Cond::Time { at: Tick(100 * 10) }, message("1")));
    e.add_event(event("second", Cond::Time { at: Tick(100 * 40) }, Actions { reinforce: vec![UnitId(4)], ..Actions::default() }));
    e.run_until(Tick(100 * 20));
    let bytes = e.snapshot().to_bytes();
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&bytes).unwrap()).unwrap();
    assert_eq!(r.scenario_events(), e.scenario_events());
    e.run_until(Tick(100 * 60));
    r.run_until(Tick(100 * 60));
    assert_eq!(r.fingerprint(), e.fingerprint());
    assert_eq!(r.scenario_events().log.len(), 2);
    // A format 53 save is read with no events.
    let raw = lz4_flex::decompress_size_prepended(&world().snapshot().to_bytes()[20..]).unwrap();
    let mut old = bytes[..8].to_vec();
    old.extend_from_slice(&53u32.to_le_bytes());
    old.extend_from_slice(&0u64.to_le_bytes());
    old.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    assert!(Snapshot::from_bytes(&old).unwrap().scenario_events.is_empty());
}

#[test]
fn no_event_leaves_the_fingerprint_unchanged() {
    let mut a = world();
    a.run_until(Tick(100 * 30));
    assert!(a.scenario_events().is_empty());
    let mut b = world();
    b.add_event(event("never", Cond::Time { at: Tick(u64::MAX / 2) }, message("x")));
    b.run_until(Tick(100 * 30));
    // Events present: the fingerprint takes them in.
    assert_ne!(a.fingerprint(), b.fingerprint());
    b.world.resource_mut::<super::events::ScenarioEvents>().events.clear();
    assert_eq!(a.fingerprint(), b.fingerprint());
}
