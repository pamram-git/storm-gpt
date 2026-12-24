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
            // Lot P16.8: a configuration used by some nations only is loaded by a unit of one of them.
            let mut text = one(&p.key, &l.key);
            if let Some(n) = b.nation_limits.get(&p.key).and_then(|m| m.loadouts.get(&l.key)).and_then(|n| n.first()) { text.push_str(&format!("nation = \"{n}\"\n")); }
            let got = ready(&text, &b);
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
fn stores_follow_the_unit_nation() {
    // Lot P16.8: a British Typhoon carries ASRAAM and no IRIS-T, a German one the reverse.
    let b = base();
    let text = |n: &str| format!("[scenario]\nname = \"n\"\nstart = \"2027-03-10T10:00:00Z\"\nseed = 1\n[[unit]]\nname = \"A\"\nplatform = \"dbs:aircraft:eurofighter-typhoon\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\nalt_m = 6000\nnation = \"{n}\"\n");
    let gb = ready(&text("GB"), &b);
    let de = ready(&text("DE"), &b);
    assert!(gb.iter().any(|(g, _)| g.contains("ASRAAM")) && !gb.iter().any(|(g, _)| g.contains("IRIS-T")), "{gb:?}");
    assert!(de.iter().any(|(g, _)| g.contains("IRIS-T")) && !de.iter().any(|(g, _)| g.contains("ASRAAM")), "{de:?}");
    assert!(storm_scenario::file::load(&text("FR"), &b).is_err());
    let cas = format!("{}loadout = \"cas-raf\"\n", text("DE"));
    assert!(storm_scenario::file::load(&cas, &b).is_err());
}

#[test]
fn a_configuration_by_part_of_its_name_or_none() {
    let b = base();
    let got = ready(&one("dbs:aircraft:jas-39e", "supériorité"), &b);
    assert!(got.iter().any(|(g, k)| g.contains("Meteor") && *k == 7), "{got:?}");
    let err = storm_scenario::file::load(&one("dbs:aircraft:jas-39e", "nuclear"), &b).err().unwrap();
    assert!(err.contains("air-supremacy"), "{err}");
}

#[test]
fn p28_fixed_inventory_survives_loadouts_and_explicit_stores() {
    let b = base();
    for (platform, config, gun) in [("a-10c", "appui-rapproche-2017", "GAU-8"), ("f-35a", "frappe-interne", "GAU-22"), ("ah-64e", "anti-armor", "M230")] {
        let key = format!("dbs:aircraft:{platform}");
        let text = one(&key, config);
        let prefix = text.split_once("loadout =").unwrap().0;
        let counts = |s: &str| ready(s, &b).into_iter().filter(|(name, _)| name.contains(gun)).map(|(_, n)| n).collect::<Vec<_>>();
        let original = counts(prefix);
        assert!(original.len() == 1 && original[0] > 0, "{key}: {:?}", ready(prefix, &b));
        assert_eq!(counts(&text), original, "{key}");
        assert_eq!(counts(&format!("{prefix}stores = []")), original, "{key}");
        let fixed = b.physics[&key].stores.iter().find(|s| b.weapons.iter().any(|w| w.key == s.weapon && w.name.contains(gun))).unwrap();
        assert_eq!(counts(&format!("{prefix}stores = [{{weapon = \"{}\", count = 1}}]", fixed.weapon)), [1], "{key}");
    }
}

#[test]
fn p28_kord_has_a_visible_non_interceptor_role() {
    let l = storm_scenario::file::load(r#"
[scenario]
name = "Inventory"
start = "2027-03-10T10:00:00Z"
seed = 1

[[unit]]
name = "Tank"
platform = "dbs:ground:t-90m"
side = "blue"
lat = 0.0
lon = 0.0
"#, &base()).unwrap();
    assert!(l.engine.decisions().iter().any(|d| d.text.starts_with("@mis.mg_no_intercept|") && d.text.contains("Kord")), "{:?}", l.engine.decisions());
}

#[test]
fn p28_only_attack_aircraft_get_a_ground_burst() {
    let b = base();
    for (platform, config, ground) in [("a-10c", "appui-rapproche-2017", true), ("f-35a", "frappe-interne", false)] {
        let l = storm_scenario::file::load(&one(&format!("dbs:aircraft:{platform}"), config), &b).unwrap();
        let id = UnitId(*l.names.keys().next().unwrap());
        let gun = l.engine.arsenal(id).unwrap().launchers.iter().find_map(|x| {
            l.engine.weapon_model(x.weapon).filter(|m| m.name.starts_with("GAU-"))
        }).unwrap();
        assert_eq!(gun.range_max[2] > 0.0, ground);
        if ground { assert_eq!(gun.range_max[2], gun.range_max[0]); }
    }
}

#[test]
fn p28_direct_kit_does_not_hide_aircraft_from_air_defence() {
    use storm_core::engine::{Command, weapons::{Aim, Event}};
    use storm_core::time::Tick;
    let b = base();
    for platform in ["tor-m2", "strela-10", "verba-team"] {
        let text = format!(r#"
[scenario]
name = "Air domain"
start = "2027-03-10T12:00:00Z"
seed = 1

[[unit]]
name = "A"
platform = "dbs:aircraft:ah-64e"
loadout = "anti-armor"
side = "blue"
lat = 0.0
lon = 0.0
alt_m = 100

[[unit]]
name = "B"
platform = "dbs:ground:{platform}"
side = "red"
lat = 0.02
lon = 0.0
"#);
        let mut e = storm_scenario::file::load(&text, &b).unwrap().engine;
        let gun = e.vehicle(UnitId(1)).unwrap().guns.iter().position(|g| e.direct_model(g.model).unwrap().name.contains("Hellfire")).unwrap();
        e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: gun.try_into().unwrap(), round: None });
        e.submit(Command::Fire { unit: UnitId(2), launcher: 0, aim: Aim::Unit(UnitId(1)), salvo: 1 });
        e.run_until(Tick(30));
        assert!(e.engagements().iter().any(|ev| matches!(ev, Event::DirectShot { shooter: UnitId(1), .. })), "{platform}: {:?}", e.engagements());
        assert!(e.engagements().iter().any(|ev| matches!(ev, Event::Launch { shooter: UnitId(2), aim: Aim::Unit(UnitId(1)), .. })), "{platform}: {:?}", e.engagements());
        assert!(e.decisions().iter().any(|d| d.text.starts_with("@mis.p28_mark|")));
    }
}
