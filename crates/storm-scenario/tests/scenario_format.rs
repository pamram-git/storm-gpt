//! Lot M29 (06/12/2026): scenario format and objectives, points 27.27 to 27.47 and 27.60 of the
//! register. Played on the reconstructed base shipped with the application.

use storm_core::engine::ends::EndReason;
use storm_core::engine::missions::ObjectiveKind;
use storm_core::time::Tick;
use storm_scenario::file::{load, load_with, parse, summary, LoadOptions};

fn base() -> storm_data::Base {
    // Lot diffusion 2: the public elements of the 2026-11-28 download (test data, not in the
    // executable), so that the satellites fly the orbits the fingerprints were taken with.
    storm_scenario::orbits::set_orbit_path(Some(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/orbits-2026-11-28.tle").into()));
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const HEAD: &str = r#"
[scenario]
name = "format"
start = "2027-06-15T10:00:00Z"
seed = 7
"#;

/// A blue tank in Poland and a red one in Kaliningrad.
fn tanks(blue: &str, red: &str) -> String {
    format!("{HEAD}[[unit]]\nname = \"Leo\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"{blue}\"\nlat = 53.15\nlon = 23.10\n\
             [[unit]]\nname = \"Tank\"\nplatform = \"dbs:ground:t-72b3\"\nside = \"{red}\"\nlat = 54.62\nlon = 21.90\n")
}

fn err(text: &str) -> String { load(text, &base()).err().unwrap_or_else(|| panic!("should be refused:\n{text}")) }

/// Point 27.27: `bleu` and `rouge` are read in units, formations and the space rules of engagement.
#[test]
fn sides_read_in_french_everywhere() {
    let l = load(&tanks("bleu", "rouge"), &base()).expect("loads");
    assert_eq!(l.engine.units().iter().map(|u| u.side).collect::<Vec<_>>(), vec![0, 1]);
    let fm = format!("{}[[formation]]\nname = \"Cie\"\nformation = \"dbs:formation:ru-t-72b3-company\"\nside = \"rouge\"\nlat = 54.46\nlon = 19.96\n", tanks("blue", "red"));
    assert!(load(&fm, &base()).unwrap().engine.units().iter().skip(2).all(|u| u.side == 1));
    let roe = format!("{}[space]\nroe = {{ rouge = \"tout\", bleu = \"reversibles\" }}\n", tanks("blue", "red"));
    load_with(&roe, &base(), LoadOptions { space: true, geopolitics: false }).expect("space roe with French sides");
    // Point 26.33: units and formations also take the neutral side, and say so alike when refused.
    assert!(err(&tanks("vert", "red")).contains("unit Leo: unknown side \"vert\" (blue, red or neutral; bleu, rouge, neutre)"));
    assert!(err(&fm.replace("side = \"rouge\"", "side = \"vert\"")).contains("formation Cie: unknown side \"vert\" (blue, red or neutral; bleu, rouge, neutre)"));
    let neutral = load(&fm.replace("side = \"rouge\"", "side = \"neutre\""), &base()).expect("neutral formation");
    assert!(neutral.engine.units().iter().skip(2).all(|u| u.side == storm_core::engine::NEUTRAL_SIDE));
    // Elsewhere only blue and red.
    let ai = |s: &str| format!("{}[[ai]]\nside = \"{s}\"\ndoctrine = \"otan\"\n", tanks("blue", "red"));
    assert!(err(&ai("vert")).contains("ai: unknown side \"vert\" (blue or red; bleu, rouge)"));
    assert!(err(&ai("neutre")).contains("the neutral side is only for units and formations"));
}

/// Point 27.28: `terre` is a domain of the weapon doctrine as everywhere else.
#[test]
fn weapon_doctrine_reads_terre() {
    let t = format!("{}[[weapon_doctrine]]\nside = \"red\"\ndomain = \"terre\"\nrounds = 2\n", tanks("blue", "red"));
    load(&t, &base()).expect("terre");
    assert!(err(&t.replace("\"terre\"", "\"mer\"")).contains("(air, surface, land, subsurface; terre, sous-marin)"));
}

/// Point 27.29: `alt_m` is read as the altitude of a mission; giving both is refused.
#[test]
fn mission_altitude_reads_alt_m() {
    let m = |k: &str| format!("{HEAD}[[mission]]\nside = \"blue\"\nname = \"CAP\"\nkind = \"cap\"\nzone = {{ lat = 54.0, lon = 18.0, radius_km = 30 }}\n{k}\n");
    assert_eq!(parse(&m("alt_m = 7500")).unwrap().mission[0].alt, Some(7500.0));
    assert_eq!(parse(&m("alt = 7500")).unwrap().mission[0].alt, Some(7500.0));
    assert!(parse(&m("alt = 7500\nalt_m = 7000")).is_err(), "both spellings at once");
}

/// Point 27.30: `bounds` and `territory` ([lat, lon]) say what `area` and `polygon` ([lon, lat])
/// say, without reinterpreting the old keys.
#[test]
fn geopolitics_named_bounds_and_lat_lon_territory() {
    let geo = |extra: &str| format!("{}[geopolitics]\n{extra}", tanks("blue", "red"));
    let opts = LoadOptions { space: false, geopolitics: true };
    let old = geo("area = [10.0, 50.0, 30.0, 60.0]\n[[geopolitics.side]]\nside = \"blue\"\npolygon = [[[21.0, 54.0], [22.0, 54.0], [22.0, 55.0]]]\n");
    let new = geo("bounds = { south = 50.0, west = 10.0, north = 60.0, east = 30.0 }\n[[geopolitics.side]]\nside = \"blue\"\nterritory = [[[54.0, 21.0], [54.0, 22.0], [55.0, 22.0]]]\n");
    let (a, b) = (load_with(&old, &base(), opts).unwrap().engine, load_with(&new, &base(), opts).unwrap().engine);
    assert_eq!(a.geopolitics().area, b.geopolitics().area);
    assert_eq!(format!("{:?}", a.geopolitics().territory), format!("{:?}", b.geopolitics().territory));
    let e = |t: &str| load_with(t, &base(), opts).err().unwrap();
    assert!(e(&geo("area = [10.0, 50.0, 30.0, 60.0]\nbounds = { south = 50.0, west = 10.0, north = 60.0, east = 30.0 }\n")).contains("area or bounds, not both"));
    assert!(e(&geo("bounds = { south = 60.0, west = 10.0, north = 50.0, east = 30.0 }\n")).contains("south below north"));
    // A territory written [lon, lat] by mistake far east is caught; so is a polygon in [lat, lon] past 90°.
    assert!(e(&geo("[[geopolitics.side]]\nside = \"blue\"\nterritory = [[[21.0, 54.0], [22.0, 54.0], [122.0, 95.0]]]\n")).contains("territory point"));
    assert!(e(&geo("[[geopolitics.side]]\nside = \"blue\"\npolygon = [[[54.0, 121.0], [54.0, 22.0], [55.0, 22.0]]]\n")).contains("polygon is [lon, lat]"));
}

/// Point 27.34: unit names and levels are written as in the file.
#[test]
fn messages_name_what_the_file_says() {
    let t = format!("{}[[weapon_doctrine]]\nside = \"red\"\nunit = \"Leo\"\ndomain = \"air\"\n", tanks("blue", "red"));
    let m = err(&t);
    assert!(m.contains("unit \"Leo\" is not of side red") && !m.contains("Some("), "{m}");
    let g = format!("{}[geopolitics]\n[[geopolitics.side]]\nside = \"red\"\nlevel = 5\n", tanks("blue", "red"));
    let m = load_with(&g, &base(), LoadOptions { space: false, geopolitics: true }).err().unwrap();
    assert!(m.contains("side red: level 5 (1 to 4") && !m.contains("Number"), "{m}");
}

/// Points 27.35 and 27.36: one prefix per element, the element named, the kinds listed.
#[test]
fn errors_have_one_prefix_and_list_the_values() {
    let cap = |extra: &str| format!("{HEAD}[[mission]]\nside = \"blue\"\nname = \"A\"\nkind = \"cap\"\nzone = {{ lat = 54.0, lon = 18.0, radius_km = 30 }}\n{extra}\n");
    let m = err(&cap("after = \"A\""));
    assert!(m.starts_with("mission A ") && !m.contains("mission A: mission A"), "{m}");
    let mf = format!("{HEAD}[[minefield]]\nside = \"red\"\nweapon = \"dbs:munition:r-77-1\"\nlat = 54.9\nlon = 19.9\nradius_km = 3\ncount = 10\n");
    let m = err(&mf);
    assert!(m.starts_with("minefield 1 (dbs:munition:r-77-1): ") && m.contains("is not a mine"), "{m}");
    let ch = format!("{HEAD}[[mine_channel]]\nside = \"red\"\npoints = [[54.9, 19.9]]\nwidth_m = 500\n");
    assert_eq!(err(&ch), "mine_channel 1 (red): at least two points");
    let m = err(&cap("").replace("\"cap\"", "\"chasse\""));
    assert!(m.contains("unknown kind \"chasse\" (patrouille-aerienne, balayage, frappe,") && m.contains("ravitaillement"), "{m}");
}

/// Point 27.37: a circle of radius 0 and a polygon of fewer than three points are refused.
#[test]
fn degenerate_zones_are_refused() {
    let o = |zone: &str| format!("{}[[objective]]\nside = \"blue\"\nname = \"Z\"\nkind = \"tenir\"\nzone = {zone}\n", tanks("blue", "red"));
    assert!(err(&o("{ lat = 54.0, lon = 18.0, radius_km = 0 }")).contains("objective Z: zone radius_km 0"));
    assert!(err(&o("{ polygon = [[54.0, 18.0], [54.1, 18.1]] }")).contains("at least 3 points [lat, lon] (2 given)"));
    assert!(err(&o("{ lat = 154.0, lon = 18.0, radius_km = 5 }")).contains("outside the globe"));
    load(&o("{ polygon = [[54.0, 18.0], [54.1, 18.1], [54.0, 18.2]] }"), &base()).expect("a triangle");
}

/// Point 27.38: "interdire" without domains denies every domain; negative values and phase 0 refused.
#[test]
fn objective_values_phases_and_domains() {
    let o = |extra: &str| format!("{}[[objective]]\nside = \"red\"\nname = \"D\"\nkind = \"interdire\"\nzone = {{ lat = 53.15, lon = 23.10, radius_km = 5 }}\n{extra}\n", tanks("blue", "red"));
    let e = load(&o(""), &base()).unwrap().engine;
    let ObjectiveKind::Deny { domains, .. } = e.objectives()[0].kind else { panic!() };
    assert_eq!(domains, storm_core::engine::sense::AIR | storm_core::engine::sense::SURFACE | storm_core::engine::sense::SUBSURFACE | storm_core::engine::sense::LAND);
    // The blue tank stands in the zone: denied, not achieved (it was always achieved without domains).
    assert_eq!(e.objective_status(&e.objectives()[0]), storm_core::engine::missions::Status::Pending);
    assert!(err(&o("value = -3")).contains("objective D: value -3 (0 or more)"));
    assert!(err(&o("phase = 0")).contains("objective D: phase 0"));
}

/// Point 27.39: a "tenir" on an empty zone passes its phase after an hour held, not at once.
#[test]
fn a_hold_passes_its_phase_after_an_hour() {
    let t = format!("{}[[objective]]\nside = \"blue\"\nname = \"Tenir\"\nkind = \"tenir\"\nzone = {{ lat = 53.5, lon = 22.5, radius_km = 5 }}\n\
        [[objective]]\nside = \"blue\"\nname = \"Durer\"\nkind = \"durer\"\nuntil_min = 600\nphase = 2\n", tanks("blue", "red"));
    let mut e = load(&t, &base()).unwrap().engine;
    e.run_until(Tick(100 * 60 * 30));
    assert_eq!(e.phase(0), 1, "half an hour: still phase 1");
    e.run_until(Tick(100 * 60 * 61));
    assert_eq!(e.phase(0), 2, "an hour held: phase 2");
    // The hold survives a save.
    let back = storm_core::engine::Engine::from_snapshot(&storm_core::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.phase(0), 2);
}

/// Point 27.40: `[end] objectives` fires for a side holding a zone (after an hour) and for a side
/// whose only open objective is to protect a unit.
#[test]
fn end_on_objectives_with_hold_and_protect() {
    let hold = format!("{}[end]\nobjectives = \"blue\"\n[[objective]]\nside = \"blue\"\nname = \"Tenir\"\nkind = \"tenir\"\nzone = {{ lat = 53.5, lon = 22.5, radius_km = 5 }}\n", tanks("blue", "red"));
    let mut e = load(&hold, &base()).unwrap().engine;
    e.run_until(Tick(100 * 60 * 30));
    assert!(e.ended().is_none());
    e.run_until(Tick(100 * 60 * 61));
    assert_eq!(e.ended().map(|r| r.reason), Some(EndReason::Decided { side: 0 }));
    let protect = format!("{}[end]\nobjectives = \"blue\"\n[[objective]]\nside = \"blue\"\nname = \"Prendre\"\nkind = \"prendre\"\nzone = {{ lat = 53.15, lon = 23.10, radius_km = 2 }}\n\
        [[objective]]\nside = \"blue\"\nname = \"Garder\"\nkind = \"proteger\"\nunits = [\"Leo\"]\n", tanks("blue", "red"));
    let mut e = load(&protect, &base()).unwrap().engine;
    e.run_until(Tick(100 * 5));
    assert_eq!(e.ended().map(|r| r.reason), Some(EndReason::Decided { side: 0 }), "taken, and the protected tank alive");
    // Protecting alone stays open to the end.
    let alone = format!("{}[end]\nobjectives = \"blue\"\n[[objective]]\nside = \"blue\"\nname = \"Garder\"\nkind = \"proteger\"\nunits = [\"Leo\"]\n", tanks("blue", "red"));
    let mut e = load(&alone, &base()).unwrap().engine;
    e.run_until(Tick(100 * 60 * 61));
    assert!(e.ended().is_none());
}

/// Point 27.41: keys that silently overrode one another are refused.
#[test]
fn duplicates_are_refused() {
    let t = tanks("blue", "red");
    assert!(err(&format!("{t}[[unit]]\nname = \"Leo\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\nlat = 53.2\nlon = 23.1\n")).contains("unit Leo: name given to another unit line"));
    // "Leo 2" is also the second tank of a group "Leo" of two.
    assert!(err(&format!("{HEAD}[[unit]]\nname = \"Leo\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\ncount = 2\nlat = 53.15\nlon = 23.10\n\
        [[unit]]\nname = \"Leo 2\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\nlat = 53.2\nlon = 23.1\n")).contains("unit name \"Leo 2\" given twice"));
    let cap = "[[mission]]\nside = \"blue\"\nname = \"A\"\nkind = \"cap\"\nzone = { lat = 54.0, lon = 18.0, radius_km = 30 }\n";
    assert!(err(&format!("{t}{cap}{cap}")).contains("mission A: name given to another mission"));
    let ai = "[[ai]]\nside = \"red\"\ndoctrine = \"russie\"\n";
    assert!(err(&format!("{t}{ai}{ai}")).contains("two [[ai]] for side red"));
    assert!(err(&format!("{t}[[command]]\nside = \"red\"\ndelays = \"simplified\"\n[[command]]\nside = \"blue\"\ndelays = \"realistic\"\n")).contains("delays given twice"));
    let wd = "[[weapon_doctrine]]\nside = \"red\"\ndomain = \"air\"\nrounds = 2\n";
    assert!(err(&format!("{t}{wd}{}", wd.replace("rounds = 2", "rounds = 3"))).contains("weapon_doctrine: two lines for side red, domain air"));
    let ac = format!("{HEAD}[[unit]]\nname = \"F\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nlat = 54.0\nlon = 18.0\nloadout = \"cap\"\nstores = [{{ weapon = \"dbs:munition:aim-120c\", count = 2 }}]\n");
    assert!(err(&ac).contains("unit F: give loadout or stores, not both"));
}

/// Point 27.42: a delay without a departure order and a launch threshold above the aircraft are
/// told; patrol and goto together refused.
#[test]
fn silent_settings_are_told() {
    let t = format!("{HEAD}[[route]]\nname = \"R\"\npoints = [[54.0, 18.0], [54.2, 18.4]]\n\
        [[unit]]\nname = \"Leo\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\nlat = 53.15\nlon = 23.10\ndelay_min = 20\n\
        [[unit]]\nname = \"F\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nlat = 54.0\nlon = 18.0\nalt_m = 6000\n\
        [[mission]]\nside = \"blue\"\nname = \"Strike\"\nkind = \"frappe\"\nzone = {{ lat = 54.6, lon = 21.0, radius_km = 10 }}\nunits = [\"F\"]\nmin_launch = 4\n");
    let w = load(&t, &base()).unwrap().warnings;
    assert!(w.contains(&"@load.warn_unit_delay|Leo|20".to_string()), "{w:?}");
    assert!(w.contains(&"@load.warn_min_launch|Strike|4|1".to_string()), "{w:?}");
    let pg = format!("{HEAD}[[route]]\nname = \"R\"\npoints = [[54.0, 18.0], [54.2, 18.4]]\n\
        [[unit]]\nname = \"F\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nlat = 54.0\nlon = 18.0\npatrol = \"R\"\ngoto = [54.5, 18.5]\n");
    assert!(err(&pg).contains("unit F: give patrol or goto, not both"));
}

/// Point 27.44: removed countries checked; cyber teams bounded.
#[test]
fn geopolitics_codes_and_cyber_teams_are_checked() {
    let opts = LoadOptions { space: false, geopolitics: true };
    let g = |extra: &str| format!("{}[geopolitics]\n{extra}", tanks("blue", "red"));
    assert!(load_with(&g("[[geopolitics.side]]\nside = \"blue\"\nremove = [\"XX\"]\n"), &base(), opts).err().unwrap().contains("remove: no country \"XX\""));
    assert!(load_with(&g("cyber = { red = 11 }\n"), &base(), opts).err().unwrap().contains("cyber red: 11 teams (0 to 10)"));
    assert_eq!(load_with(&g("cyber = { red = 10 }\n"), &base(), opts).unwrap().engine.cyber().teams, [2, 10]);
}

/// Point 27.45: with Geopolitics off, the player is told the reinforcements are there from the start.
#[test]
fn reinforcements_without_geopolitics_are_told() {
    let g = format!("{}[geopolitics]\n[[geopolitics.event]]\nname = \"Renfort\"\nat_h = 2\nreinforce = [\"Tank\"]\n", tanks("blue", "red"));
    assert!(load_with(&g, &base(), LoadOptions { space: false, geopolitics: true }).unwrap().warnings.is_empty());
    assert_eq!(load(&g, &base()).unwrap().warnings, vec!["@load.warn_reinforce_no_geo|Tank".to_string()]);
}

/// Point 27.46: a weather zone without steps takes the theatre default; a drift needs both keys.
#[test]
fn weather_zone_steps_optional_and_drift_complete() {
    let z = |extra: &str| format!("{}[weather]\nwind_kt = 12\n[[weather.zone]]\nname = \"Z\"\npolygon = [[54.0, 14.0], [58.0, 14.0], [58.0, 16.0]]\n{extra}", tanks("blue", "red"));
    let e = load(&z(""), &base()).unwrap().engine;
    let w = e.weather().at(Tick(0), 55.0 * storm_core::math::DEG, 14.2 * storm_core::math::DEG);
    assert!((w.wind_speed - 12.0 * 1852.0 / 3600.0).abs() < 1e-9, "{w:?}");
    assert!(err(&z("drift_to = 90\n")).contains("weather zone Z: drift_to and drift_kt go together"));
}

/// Point 27.47: waypoints and air logistics refused where they were ignored.
#[test]
fn resupply_and_surface_missions_refuse_air_keys() {
    let m = |kind: &str, extra: &str| format!("{HEAD}[[mission]]\nside = \"blue\"\nname = \"M\"\nkind = \"{kind}\"\nzone = {{ lat = 54.0, lon = 18.0, radius_km = 30 }}\n{extra}\n");
    assert!(err(&m("ravitaillement", "from = \"A\"\nto = \"B\"\nwaypoints = [{ lat = 54.0, lon = 18.0 }]")).contains("mission M: no waypoints for a resupply"));
    assert!(err(&m("ravitaillement", "from = \"A\"\nto = \"B\"\nrefuel = true")).contains("not for a resupply"));
    assert!(err(&m("patrouille-navale", "continuous = true")).contains("mission M: auto_loadout, continuous, refuel, relief_pool and loadout are for air missions"));
    load(&m("cap", "continuous = true"), &base()).expect("an air patrol takes them");
}

/// Every scenario shipped loads under the new checks, with the options on and off; point 27.60:
/// blue has objectives in the three scenarios that had none; lot V0b: and in the seven others
/// that had none, red too.
#[test]
fn shipped_scenarios_load_and_blue_has_objectives() {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/scenarios"));
    // The shipped tutorials too (data/tutorials, copied into the player's folder at start-up).
    let tutorials = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/tutorials"));
    let mut names: Vec<_> = [dir, tutorials].iter().flat_map(|d| std::fs::read_dir(d).unwrap()).filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    names.sort();
    let b = base();
    for p in &names {
        let text = std::fs::read_to_string(p).unwrap();
        for opts in [LoadOptions::default(), LoadOptions { space: true, geopolitics: true }] {
            if let Err(m) = load_with(&text, &b, opts) { panic!("{}: {m}", p.display()); }
        }
    }
    for n in ["ia-kaliningrad", "crise-baltique", "espace-baltique"] {
        let s = summary(&std::fs::read_to_string(dir.join(format!("{n}.toml"))).unwrap()).unwrap();
        assert!(s.objectives.iter().filter(|o| o.0 == 0).count() >= 3, "{n}");
    }
    for n in ["crepuscule-baltique", "frappe-antinavire", "frappe-mixte", "groupe-aeronaval", "raid-baltique", "reseaux-baltique", "suwalki-bataillon"] {
        let s = summary(&std::fs::read_to_string(dir.join(format!("{n}.toml"))).unwrap()).unwrap();
        assert!(s.objectives.iter().filter(|o| o.0 == 0).count() >= 3, "{n}: blue");
        assert!(s.objectives.iter().filter(|o| o.0 == 1).count() >= 2, "{n}: red");
    }
}

/// Registry 26.41: a scenario without any unit (a new one in the editor) loads with space on in
/// the options, without satellites, instead of being refused ("space: no unit and no [space] area").
#[test]
fn a_scenario_without_units_loads_with_space_on() {
    let b = storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    let text = "[scenario]\nname = \"vide\"\nstart = \"2027-06-15T06:00:00Z\"\n";
    let l = storm_scenario::file::load_with(text, &b, storm_scenario::file::LoadOptions { space: true, geopolitics: true });
    assert!(l.is_ok(), "{:?}", l.err());
}
