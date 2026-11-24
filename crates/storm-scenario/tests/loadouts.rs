//! Lot P10.107: configurations published for an aircraft, chosen by the scenario.

use storm_core::engine::UnitId;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn one(platform: &str, loadout: &str) -> String {
    format!("[scenario]\nname = \"l\"\nstart = \"2027-03-10T10:00:00Z\"\nseed = 1\n[[unit]]\nname = \"A\"\nplatform = \"{platform}\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\nalt_m = 6000\nloadout = \"{loadout}\"\n")
}

/// Rounds by weapon name: launchers, and the direct-fire guns of a helicopter's kit.
fn ready(text: &str, b: &storm_data::Base) -> Vec<(String, u32)> {
    let l = storm_scenario::file::load(text, b).unwrap();
    let id = UnitId(*l.names.keys().next().unwrap());
    let mut out: Vec<(String, u32)> = l.engine.arsenal(id).map(|a| a.launchers.iter().map(|x| (l.engine.weapon_model(x.weapon).map(|m| m.name.clone()).unwrap_or_default(), x.ready + x.reserve)).collect()).unwrap_or_default();
    if let Some(v) = l.engine.vehicle(id) {
        for g in &v.guns { out.push((l.engine.direct_model(g.model).map(|m| m.name.clone()).unwrap_or_default(), g.heat + g.he + g.ap + g.sabot)); }
    }
    out
}

#[test]
fn every_published_configuration_loads() {
    let b = base();
    let mut n = 0;
    for p in &b.platforms {
        let Some(ph) = b.physics.get(&p.key) else { continue };
        for l in &ph.loadouts {
            let got = ready(&one(&p.key, &l.key), &b);
            for (w, c) in &l.items {
                let name = &b.weapons.iter().find(|x| x.key == *w).unwrap().name;
                assert!(got.iter().any(|(g, k)| g == name && k == c), "{} « {} »: {name} ×{c} in {got:?}", p.name, l.name);
            }
            n += 1;
        }
    }
    assert!(n >= 10, "{n} configurations");
}

#[test]
fn a_configuration_by_part_of_its_name_or_none() {
    let b = base();
    let got = ready(&one("dbs:aircraft:jas-39e", "supériorité"), &b);
    assert!(got.iter().any(|(g, k)| g.contains("Meteor") && *k == 7), "{got:?}");
    let err = storm_scenario::file::load(&one("dbs:aircraft:jas-39e", "nuclear"), &b).err().unwrap();
    assert!(err.contains("air-supremacy"), "{err}");
}
