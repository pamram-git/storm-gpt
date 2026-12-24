//! Lot P26: objective "neutraliser" (`ObjectiveKind::Neutralize`): achieved while every target in
//! the zone is destroyed or out of action, pending again once one is back in action.

use super::damage::{Function, Outage, Rule, Structures};
use super::ends::{EndReason, EndSpec, Sides};
use super::missions::*;
use super::save::{Snapshot, SAVE_FORMAT};
use super::tests::{mover, test_frigate};
use super::*;
use crate::math::DEG;

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

/// Frigate 1 of side 0, frigate 4 of side 1 (the site) at 55.0 N 19.0 E, with a repair rule of
/// 20 s; objectives of side 0 on its zone: 1 "neutraliser", 2 "détruire".
fn world(both: bool) -> Engine {
    let mut e = Engine::new(26);
    let f = e.add_sea_model(test_frigate());
    for (id, side, lon) in [(1, 0, 18.0), (4, 1, 19.0)] {
        e.spawn(UnitSpec { motion: Motion::Sea(f), fuel: 500_000.0, max_speed: 14.0, ..mover(id, side, 55.0, lon, 0.0, 0.0, 0.0) }).unwrap();
    }
    e.set_structure(UnitId(4), Rule { function: Function::Industrial, threshold: 0.5, repair: 20.0, radius: 50.0 }).unwrap();
    let z = zone(55.0, 19.0, 5.0);
    e.add_objective(Objective { id: 1, side: 0, name: "neutraliser".into(), kind: ObjectiveKind::Neutralize { zone: z, platforms: vec![] }, value: 10.0, phase: 1 }).unwrap();
    if both { e.add_objective(Objective { id: 2, side: 0, name: "detruire".into(), kind: ObjectiveKind::Destroy { zone: z, platforms: vec![] }, value: 5.0, phase: 1 }).unwrap(); }
    e
}

/// Put unit `id` out of action until `until`, as a hit beyond its threshold would.
fn put_out(e: &mut Engine, id: u32, until: Tick) {
    e.world.resource_mut::<Structures>().out.insert(UnitId(id), Outage { until, was_on: Vec::new(), speed: 0.0 });
}

#[test]
fn a_site_out_of_action_is_neutralised_not_destroyed_and_back_in_action_it_is_pending_again() {
    let mut e = world(true);
    let (n, d) = (e.objectives()[0].clone(), e.objectives()[1].clone());
    assert_eq!(e.objective_status(&n), Status::Pending, "the site is in action");
    assert_eq!(e.objective_status(&d), Status::Pending);
    e.run_until(Tick(100 * 5));
    put_out(&mut e, 4, Tick(100 * 25));
    assert!(matches!(e.status(UnitId(4)), Some(damage::Status::OutOfAction { .. })));
    assert_eq!(e.objective_status(&n), Status::Achieved, "out of action: neutralised");
    assert_eq!(e.objective_status(&d), Status::Pending, "but not destroyed");
    // Judged on the moment: achieved for the missions, events and condition A; not decided for
    // good before the end (running score), achieved at the end if achieved then.
    assert_eq!(e.objective_decided_now(&n), Status::Achieved);
    assert_eq!(e.objective_decided(&n), Some(true));
    assert_eq!(e.objective_verdict(&n, false), Status::Pending);
    assert_eq!(e.objective_verdict(&n, true), Status::Achieved);
    assert_eq!(e.objective_verdict(&d, true), Status::Failed);
    assert_eq!(e.scores(), [0.0, 0.0]);
    assert!(!Engine::is_hold_kind(&n), "no hold of HOLD_S");
    // The repair ends at 25 s: back in action, pending again.
    e.run_until(Tick(100 * 30));
    assert_eq!(e.status(UnitId(4)), Some(damage::Status::Operational));
    assert_eq!(e.objective_status(&n), Status::Pending, "back in action");
    assert_eq!(e.objective_decided_now(&n), Status::Pending);
    assert_eq!(e.objective_verdict(&n, true), Status::Failed);
    // Destroyed: both achieved.
    let ent = e.index[&UnitId(4)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    assert_eq!(e.objective_status(&n), Status::Achieved);
    assert_eq!(e.objective_status(&d), Status::Achieved);
}

#[test]
fn platforms_restrict_a_neutralise_objective_to_their_units() {
    let mut e = world(false);
    let other = e.unit(UnitId(4)).unwrap().platform + 1;
    let o = Objective { id: 9, side: 0, name: "autre".into(), kind: ObjectiveKind::Neutralize { zone: zone(55.0, 19.0, 5.0), platforms: vec![other] }, value: 1.0, phase: 1 };
    assert_eq!(e.objective_status(&o), Status::Achieved, "no unit of that platform in the zone");
    let mine = Objective { kind: ObjectiveKind::Neutralize { zone: zone(55.0, 19.0, 5.0), platforms: vec![other - 1] }, ..o };
    assert_eq!(e.objective_status(&mine), Status::Pending);
    put_out(&mut e, 4, Tick(100 * 600));
    assert_eq!(e.objective_status(&mine), Status::Achieved);
}

#[test]
fn a_neutralised_site_decides_the_end_on_objectives_and_counts_at_the_end() {
    let mut e = world(false);
    e.set_end(EndSpec { decided: Some(Sides::Blue), ..Default::default() });
    e.run_until(Tick(100 * 3));
    assert!(e.ended().is_none());
    put_out(&mut e, 4, Tick(100 * 600));
    e.run_until(Tick(100 * 5));
    let r = e.ended().expect("ended on objectives");
    assert_eq!(r.reason, EndReason::Decided { side: 0 });
    assert_eq!(r.status, vec![(1, Status::Achieved)]);
    assert_eq!(r.scores, [10.0, 0.0]);
}

#[test]
fn a_save_keeps_a_neutralise_objective_and_format_60_saves_are_read() {
    let mut e = world(true);
    put_out(&mut e, 4, Tick(100 * 600));
    e.run_until(Tick(100 * 2));
    let snap = e.snapshot();
    let bytes = snap.to_bytes();
    const { assert!(SAVE_FORMAT >= 61) };
    assert_eq!(u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]), SAVE_FORMAT);
    let back = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(back, snap);
    let r = Engine::from_snapshot(&back).unwrap();
    assert_eq!(r.fingerprint(), e.fingerprint());
    assert!(matches!(r.objectives()[0].kind, ObjectiveKind::Neutralize { .. }));
    assert_eq!(r.objective_status(&r.objectives()[0].clone()), Status::Achieved);
    // A format 60 save (same layout, no "neutraliser" objective in it) is still read.
    let mut old_engine = world(false);
    old_engine.world.resource_mut::<Plans>().objectives[0].kind = ObjectiveKind::Destroy { zone: zone(55.0, 19.0, 5.0), platforms: vec![] };
    let old_snap = old_engine.snapshot();
    let mut old = old_snap.to_bytes();
    old[8..12].copy_from_slice(&60u32.to_le_bytes());
    assert_eq!(Snapshot::from_bytes(&old).unwrap(), old_snap);
    // A later format is refused.
    let mut later = bytes.clone();
    later[8..12].copy_from_slice(&(SAVE_FORMAT + 1).to_le_bytes());
    assert!(Snapshot::from_bytes(&later).is_err());
}
