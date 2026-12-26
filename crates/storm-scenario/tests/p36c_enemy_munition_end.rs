//! Registry 45.2: the end of a munition of the other side, for the side it threatened: "lost from
//! sight" unless intercepted; shot down by the viewer's own interceptor, the interception line says
//! it already, and the interception sound is heard once.
use std::collections::BTreeMap;
use storm_core::engine::weapons::{Event, Loss};
use storm_core::engine::UnitId;
use storm_core::time::Tick;
use storm_scenario::i18n::Lang;
use storm_scenario::log::{enemy_munitions, lines};

#[test]
fn an_enemy_munition_ends_intercepted_or_lost_from_sight() {
    use storm_scenario::file::{LoadOptions, load_seeded};
    storm_ai::install();
    let base = storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    let scene = include_str!("data/ta-09-saturation-varsovie.toml");
    let mut e = load_seeded(scene, &base, LoadOptions { space: false, geopolitics: true }, Some(20271118)).unwrap().engine;
    let blue = e.units().iter().find(|u| u.id == UnitId(3)).map(|u| u.side).expect("defended site");
    let side_of = |e: &storm_core::engine::Engine, id: UnitId| e.unit(id).map(|u| u.side);
    // Run until the defence has shot some down and lost sight of others.
    let (mut down, mut lost) = (0, 0);
    while e.tick().0 < 120 * 6000 && e.ended().is_none() && (down == 0 || lost == 0) {
        e.run_until(Tick(e.tick().0 + 6000));
        let (threats, killer) = enemy_munitions(&e, Some(blue));
        let shooter: BTreeMap<u32, UnitId> = e.engagements().iter().filter_map(|ev| match ev { Event::Launch { munition, shooter, .. } => Some((*munition, *shooter)), _ => None }).collect();
        (down, lost) = (0, 0);
        for ev in e.engagements() {
            if let Event::Lost { munition, why, .. } = ev && threats.contains(munition) && shooter.get(munition).is_some_and(|s| side_of(&e, *s) != Some(blue)) {
                if *why == Loss::Intercepted && killer.get(munition).and_then(|k| shooter.get(k)).is_some_and(|s| side_of(&e, *s) == Some(blue)) { down += 1 } else { lost += 1 }
            }
        }
    }
    assert!(down > 0 && lost > 0, "down {down}, lost {lost}");
    let names = BTreeMap::new();
    let text = lines(&e, &names, &|_| String::new(), Some(blue), usize::MAX, Lang::En);
    let n_lost = text.iter().filter(|l| l.text.ends_with(" lost from sight")).count();
    assert_eq!(n_lost, lost, "{:#?}", text.iter().filter(|l| l.kind == "perdu").collect::<Vec<_>>());
    assert!(!text.iter().any(|l| l.text.contains(" intercepted by ")), "no third side here");
    // One interception sound per munition shot down by the defence.
    let shots = storm_scenario::sound::events(&e, &|_| None, Some(blue), 0).iter().filter(|s| s.id == "mer/missile-intercepte").count();
    let kills = e.engagements().iter().filter(|ev| matches!(ev, Event::Intercept { kill: true, .. })).count();
    assert!(shots >= down && shots <= kills, "{shots} sounds, {down} down, {kills} kills");
}
