//! Tutorial TA-05 (suppression of air defences): the three rules of the engine it rests on, on a
//! layered air defence around Kaliningrad (`data/ta-05-suppression.toml`).

use std::collections::BTreeMap;
use storm_core::engine::weapons::Event;
use storm_core::engine::{Engine, UnitId};
use storm_core::time::Tick;
use storm_scenario::file::{load, Loaded};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// Runs the scenario minute by minute, keeping the whole engagement journal (the engine's log only
/// keeps the latest events).
fn play(minutes: u64) -> (Loaded, Vec<Event>) {
    storm_ai::install();
    let mut l = load(include_str!("data/ta-05-suppression.toml"), &base()).unwrap();
    let mut log: Vec<Event> = Vec::new();
    let mut seen = 0usize;
    for m in 1..=minutes {
        l.engine.run_until(Tick(m * 6_000));
        let now = l.engine.engagements();
        log.extend_from_slice(&now[seen.min(now.len())..]);
        seen = now.len();
    }
    (l, log)
}

#[test]
#[ignore = "report of the whole run, by hand: cargo test --release -p storm-scenario --test sead_rules -- --ignored --nocapture"]
fn report() {
    let (l, log) = play(130);
    let e: &Engine = &l.engine;
    let n = |u: UnitId| l.names.get(&u.0).cloned().unwrap_or_default();
    let mut fired: BTreeMap<u32, (UnitId, String)> = BTreeMap::new();
    for ev in &log {
        let s = |t: &Tick| format!("{:6.1}", t.seconds() / 60.0);
        match ev {
            Event::Launch { t, munition, shooter, weapon, aim } => {
                let w = e.weapon_model(*weapon).unwrap().name.clone();
                println!("{} launch {munition} {w} by {} at {aim:?}", s(t), n(*shooter));
                fired.insert(*munition, (*shooter, w));
            }
            Event::Lock { t, munition, target } => println!("{} lock {munition} {} on {}", s(t), fired[munition].1, n(*target)),
            Event::Effect { t, munition, target, miss, outcome, .. } => println!("{} effect {munition} {} on {} miss {miss:.1} {outcome:?}", s(t), fired[munition].1, n(*target)),
            Event::Lost { t, munition, why } => println!("{} lost {munition} {} {why:?}", s(t), fired[munition].1),
            Event::Blast { t, munition, target, miss, effect } => println!("{} blast {munition} on {} miss {miss:.1} {effect:?}", s(t), n(*target)),
            Event::Intercept { t, munition, target, kill: true, .. } => println!("{} intercept of {target} {} by {munition}", s(t), fired[target].1),
            Event::Sunk { t, unit } => println!("{} destroyed {}", s(t), n(*unit)),
            Event::OutOfAction { t, unit, until } => println!("{} out of action {} until {:.0} min", s(t), n(*unit), until.seconds() / 60.0),
            _ => {}
        }
    }
    for d in e.decisions() { println!("{:6.1} log {}", d.tick.seconds() / 60.0, d.text); }
    for u in e.units() { println!("{:3} {:16} side {} alive {} radars on {}", u.id.0, n(u.id), u.side, u.alive, e.fits(u.id).iter().filter(|f| f.on && e.sensor_model(f.model).is_some_and(|m| m.kind.emits())).count()); }
}
