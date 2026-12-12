//! Registry 29.1: the "Return / Recover" order of the radial menu sends an aircraft in flight back
//! to its base or ship (`Command::ReturnToBase`): it lands, and after its turnaround it resumes
//! what it was doing (here its patrol), unlike "Stay on the ground", which keeps it there.

use storm_core::engine::{Command, Task, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const GAN: &str = include_str!("../../../data/scenarios/groupe-aeronaval.toml");

fn id(l: &storm_scenario::file::Loaded, name: &str) -> UnitId {
    UnitId(*l.names.iter().find(|(_, n)| n.as_str() == name).unwrap_or_else(|| panic!("{name}")).0)
}

#[test]
fn an_aircraft_ordered_back_lands_on_its_ship_then_resumes_its_patrol() {
    let b = base();
    let l = storm_scenario::file::load(GAN, &b).expect("scenario");
    let cdg = id(&l, "Charles de Gaulle");
    let r = id(&l, "Rafale CAP 1");
    let mut e = l.engine;
    e.run_until(Tick(100 * 10 * 60));
    assert!(!matches!(e.unit(r).unwrap().task, Task::Grounded { .. }), "airborne after 10 min");
    let before = e.decks().decks[&cdg].recoveries;
    e.schedule(e.tick(), Command::ReturnToBase { unit: r });
    e.run_until(Tick(e.tick().0 + 100));
    assert!(matches!(e.unit(r).unwrap().task, Task::ReturnToBase), "{:?}", e.unit(r).unwrap().task);
    // Back on the deck within 20 min.
    let mut landed = None;
    for k in 1..=120 {
        e.run_until(Tick(100 * (10 * 60 + 10 * k)));
        if matches!(e.unit(r).unwrap().task, Task::Grounded { .. }) { landed = Some(e.tick()); break; }
    }
    let landed = landed.expect("landed on the Charles de Gaulle");
    assert!(e.decks().decks[&cdg].recoveries > before);
    // After its turnaround it flies again (its patrol).
    e.run_until(Tick(landed.0 + 100 * 90 * 60));
    assert!(!matches!(e.unit(r).unwrap().task, Task::Grounded { .. }), "{:?}", e.unit(r).unwrap().task);
}
