//! Air logistics in a scenario (point 7.4, IA2.4): the published configurations and the tankers
//! of the base reach the engine; the `[[air_logistics]]` table and the mission keys set the
//! options; the tanker and early warning missions are read.

use storm_core::engine::airlog as al;
use storm_core::engine::missions::MissionKind;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// A tanker and an aircraft with two published configurations or more (open to every nation).
fn picks(b: &storm_data::Base) -> (String, String, String) {
    let tanker = b.platforms.iter().find(|p| p.class == "tanker").expect("a tanker in the base").key.clone();
    let (fighter, cfg) = b.platforms.iter().filter(|p| p.domain == storm_data::Domain::Air && !b.nation_limits.contains_key(&p.key))
        .find_map(|p| b.physics.get(&p.key).filter(|ph| ph.loadouts.len() >= 2).map(|ph| (p.key.clone(), ph.loadouts[1].key.clone()))).expect("an aircraft with configurations");
    (tanker, fighter, cfg)
}

fn text(extra: &str, b: &storm_data::Base) -> String {
    let (tanker, fighter, _) = picks(b);
    format!("[scenario]\nname = \"aar\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 7\n\n\
             [[base]]\nname = \"Home\"\nlat = 55.0\nlon = 18.0\nelevation_m = 20\n\n\
             [[unit]]\nname = \"Tanker\"\nplatform = \"{tanker}\"\nside = \"blue\"\nbase = \"Home\"\nlat = 56.0\nlon = 18.0\nalt_m = 8000\n\n\
             [[unit]]\nname = \"Fighter\"\nplatform = \"{fighter}\"\nside = \"blue\"\nbase = \"Home\"\nlat = 57.0\nlon = 18.0\nalt_m = 9000\n\n\
             [[mission]]\nside = \"blue\"\nname = \"Track\"\nkind = \"ravitailleur\"\nzone = {{ lat = 56.0, lon = 18.0, radius_km = 20 }}\nalt = 8000\nunits = [\"Tanker\"]\n{extra}")
}

#[test]
fn tankers_configurations_and_options_reach_the_engine() {
    let b = base();
    let (_, fighter, cfg) = picks(&b);
    let extra = format!("\n[[mission]]\nside = \"blue\"\nname = \"Cap\"\nkind = \"cap\"\nzone = {{ lat = 57.0, lon = 18.0, radius_km = 30 }}\nalt = 9000\nunits = [\"Fighter\"]\n\
                         continuous = true\nrefuel = false\nloadout = \"{cfg}\"\n\n\
                         [[mission]]\nside = \"blue\"\nname = \"Guet\"\nkind = \"guet-aerien\"\nzone = {{ lat = 55.5, lon = 17.0, radius_km = 20 }}\nalt = 9000\n\n\
                         [[air_logistics]]\nside = \"blue\"\nloadout = false\n");
    let l = load(&text(&extra, &b), &b).unwrap();
    let mut e = l.engine;
    for _ in 0..5 { e.step(); }
    let id = |n: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, x)| x.as_str() == n).unwrap().0);
    assert!(e.is_tanker(id("Tanker")) && !e.is_tanker(id("Fighter")));
    let pf = e.unit(id("Fighter")).unwrap().platform;
    let cat = &e.air_logistics().catalog[&pf];
    assert_eq!(cat.len(), b.physics[&fighter].loadouts.len());
    let kinds: Vec<&MissionKind> = e.missions().values().map(|m| &m.kind).collect();
    assert!(kinds.iter().any(|k| matches!(k, MissionKind::Tanker { .. })) && kinds.iter().any(|k| matches!(k, MissionKind::Aew { .. })));
    let cap = *e.missions().iter().find(|(_, m)| m.name == "Cap").unwrap().0;
    let a = e.air_logistics();
    assert!(a.enabled(0, cap, al::RELIEF) && !a.enabled(0, cap, al::AAR) && !a.enabled(0, cap, al::LOADOUT));
    assert_eq!(a.imposed.get(&(cap, pf)), Some(&1), "configuration {cfg} imposed");
    // Errors: unknown side, unknown key, no configuration of that name.
    assert!(load(&text("\n[[air_logistics]]\nside = \"green\"\nrelief = true\n", &b), &b).is_err());
    assert!(load(&text("\n[[air_logistics]]\nside = \"red\"\nfoo = true\n", &b), &b).is_err());
    let bad = "\n[[mission]]\nside = \"blue\"\nname = \"Cap\"\nkind = \"cap\"\nzone = { lat = 57.0, lon = 18.0, radius_km = 30 }\nunits = [\"Fighter\"]\nloadout = \"no-such-configuration\"\n";
    assert!(load(&text(bad, &b), &b).is_err());
}

/// Point 26.20: `relief_pool` of a `[[mission]]` sets the relief from the base for that mission
/// only, over its side's.
#[test]
fn the_relief_pool_key_of_a_mission_reaches_the_engine() {
    let b = base();
    let extra = "\n[[mission]]\nside = \"blue\"\nname = \"Cap\"\nkind = \"cap\"\nzone = { lat = 57.0, lon = 18.0, radius_km = 30 }\nalt = 9000\nunits = [\"Fighter\"]\n\
                 continuous = true\nrelief_pool = true\n\n\
                 [[mission]]\nside = \"blue\"\nname = \"Cap2\"\nkind = \"cap\"\nzone = { lat = 57.5, lon = 18.0, radius_km = 30 }\nalt = 9000\nrelief_pool = false\n\n\
                 [[air_logistics]]\nside = \"blue\"\nrelief_pool = true\n";
    let l = load(&text(extra, &b), &b).unwrap();
    let mut e = l.engine;
    for _ in 0..5 { e.step(); }
    let mid = |n: &str| *e.missions().iter().find(|(_, m)| m.name == n).unwrap().0;
    let (cap, cap2, track) = (mid("Cap"), mid("Cap2"), mid("Track"));
    let a = e.air_logistics();
    assert!(a.enabled(0, cap, al::POOL) && !a.enabled(0, cap2, al::POOL) && a.enabled(0, track, al::POOL));
    assert_eq!(a.codes(0, Some(cap))[al::POOL], 1);
    assert_eq!(a.codes(0, Some(cap2))[al::POOL], 2);
    assert_eq!(a.codes(0, Some(track))[al::POOL], 0, "inherited from the side");
    // The key comes back unchanged through the editor's form.
    let f = storm_scenario::file::parse(&text(extra, &b)).unwrap();
    let back = storm_scenario::file::parse(&storm_scenario::file::to_toml(&f).unwrap()).unwrap();
    let keys: Vec<Option<bool>> = back.mission.iter().map(|m| m.relief_pool).collect();
    assert_eq!(keys, [None, Some(true), Some(false)]);
}
