//! Mission links (point 7.4): chains, linked cancellation, coordination groups, in scenario files.

use storm_core::engine::missions::{LinkOn, MissionState};
use storm_core::engine::{Engine, Task};
use storm_core::math::DEG;
use storm_scenario::file::{load, parse, to_toml};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const HEAD: &str = "[scenario]\nname = \"links\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 3\n\n\
    [[base]]\nname = \"Khrabrovo\"\nlat = 54.89\nlon = 20.59\nelevation_m = 50\n\n";

/// Seconds between the arrivals of the two aircraft at their zones.
fn strike_pair(coord: bool) -> f64 {
    // Two Su-24M in the air, 100 km and 150 km from the edges (within the 60 % floor of speed) of two strike zones close together,
    // each in its own strike mission.
    let c = if coord { "coord = \"alpha\"\n" } else { "" };
    let txt = format!("{HEAD}\
        [[unit]]\nname = \"Near\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nlat = 55.0\nlon = 18.4\nalt_m = 3000\nstores = [{{ weapon = \"dbs:munition:storm-shadow\", count = 2 }}]\n\n\
        [[unit]]\nname = \"Far\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nlat = 55.0\nlon = 17.6\nalt_m = 3000\nstores = [{{ weapon = \"dbs:munition:storm-shadow\", count = 2 }}]\n\n\
        [[mission]]\nside = \"blue\"\nname = \"Strike A\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = {{ lat = 55.0, lon = 20.0, radius_km = 5 }}\nunits = [\"Near\"]\nalt = 3000\n{c}\n\
        [[mission]]\nside = \"blue\"\nname = \"Strike B\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = {{ lat = 55.1, lon = 20.0, radius_km = 5 }}\nunits = [\"Far\"]\nalt = 3000\n{c}");
    let l = load(&txt, &base()).unwrap();
    let id = |name: &str| *l.names.iter().find(|(_, n)| n.as_str() == name).unwrap().0;
    let (near, far) = (id("Near"), id("Far"));
    let mut e = l.engine;
    let edge = |e: &Engine, who: u32, lat: f64| {
        let u = e.units().into_iter().find(|u| u.id.0 == who).unwrap();
        storm_core::engine::motion::distance(u.lat, u.lon, lat * DEG, 20.0 * DEG) - 5_000.0
    };
    // Seconds between the two arrivals at the edges of their zones.
    let (mut tn, mut tf) = (None, None);
    for s in 0..3600i64 {
        for _ in 0..100 { e.step(); }
        if tn.is_none() && edge(&e, near, 55.0) < 1_000.0 { tn = Some(s); }
        if tf.is_none() && edge(&e, far, 55.1) < 1_000.0 { tf = Some(s); }
        if let (Some(a), Some(b)) = (tn, tf) { return (b - a).abs() as f64; }
    }
    panic!("the aircraft never reach their zones");
}

#[test]
fn two_strikes_of_one_coordination_group_arrive_together() {
    let (alone, together) = (strike_pair(false), strike_pair(true));
    assert!(alone > 150.0, "set-up: without the group, the near one arrives first ({alone} s)");
    assert!(together <= 45.0, "the group arrives together: {together} s apart");
}

const CHAIN: &str = "\
    [[unit]]\nname = \"Eye\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nbase = \"Khrabrovo\"\nlat = 55.2\nlon = 19.5\nalt_m = 3000\n\n\
    [[unit]]\nname = \"Late\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nbase = \"Khrabrovo\"\n\n\
    [[mission]]\nside = \"blue\"\nname = \"Reco\"\nkind = \"reconnaissance\"\nzone = { lat = 55.2, lon = 19.5, radius_km = 20 }\nunits = [\"Eye\"]\n\n\
    [[mission]]\nside = \"blue\"\nname = \"CAP\"\nkind = \"patrouille-aerienne\"\nzone = { lat = 55.3, lon = 19.8, radius_km = 30 }\nunits = [\"Late\"]\nafter = \"Reco\"\nafter_on = \"reussie\"\nafter_delay_min = 5\ntake_units = true\n";

#[test]
fn a_chained_mission_of_the_scenario_waits_with_its_aircraft_on_the_ground() {
    let l = load(&format!("{HEAD}{CHAIN}"), &base()).unwrap();
    let id = |name: &str| storm_core::engine::UnitId(*l.names.iter().find(|(_, n)| n.as_str() == name).unwrap().0);
    let (eye, late) = (id("Eye"), id("Late"));
    let mut e = l.engine;
    let mid = |e: &Engine, name: &str| *e.missions().iter().find(|(_, m)| m.name == name).unwrap().0;
    let (reco, cap) = (mid(&e, "Reco"), mid(&e, "CAP"));
    assert_eq!(e.missions()[&cap].state, MissionState::Waiting);
    let link = e.missions()[&cap].links.after.unwrap();
    assert_eq!((link.mission, link.on, link.delay.0, link.take_units), (reco, LinkOn::Done, 5 * 60 * 100, true));
    for _ in 0..3600 {
        for _ in 0..100 { e.step(); }
        if e.missions()[&cap].state == MissionState::Active { break; }
        if e.tick().0 > 200 { assert!(matches!(e.unit(late).unwrap().task, Task::Grounded { .. }), "held on the ground: {:?}", e.unit(late)); }
    }
    let (ended, started) = (e.missions()[&reco].ended.unwrap(), e.missions()[&cap].started.unwrap());
    assert_eq!(e.missions()[&reco].state, MissionState::Done);
    assert!(started.0 >= ended.0 + 30_000 && started.0 < ended.0 + 30_200, "{ended:?} {started:?}");
    for _ in 0..300 { e.step(); }
    assert_eq!(e.mission_of(eye), Some(cap), "the recon aircraft joins the CAP");
    for _ in 0..200 { e.step(); }
    assert!(!matches!(e.unit(late).unwrap().task, Task::Grounded { .. }), "took off: {:?}", e.unit(late));
}

#[test]
fn links_round_trip_and_are_checked() {
    let text = format!("{HEAD}{CHAIN}\n[[mission]]\nside = \"blue\"\nname = \"Strike\"\nkind = \"frappe\"\nzone = {{ lat = 55.0, lon = 20.0, radius_km = 5 }}\ncancel_with = \"CAP\"\ncoord = \"alpha\"\nafter = \"CAP\"\nafter_on = \"ended\"\n");
    let once = to_toml(&parse(&text).unwrap()).unwrap();
    assert_eq!(to_toml(&parse(&once).unwrap()).unwrap(), once);
    for key in ["after = \"CAP\"", "after_on = \"ended\"", "after_delay_min = 5", "take_units = true", "cancel_with = \"CAP\"", "coord = \"alpha\""] {
        assert!(once.contains(key), "{key} in\n{once}");
    }
    let e = load(&once, &base()).unwrap().engine;
    let s = e.missions().values().find(|m| m.name == "Strike").unwrap();
    assert_eq!(s.state, MissionState::Waiting);
    let g = s.links.coord.unwrap();
    assert_eq!(e.coord_group_name(g), Some("alpha"));
    // Errors: unknown mission, other side, loop, condition without chain, unknown condition.
    let err = |t: String| load(&t, &base()).err().unwrap_or_default();
    assert!(err(text.replace("cancel_with = \"CAP\"", "cancel_with = \"Nope\"")).contains("no mission named \"Nope\""));
    assert!(err(text.replace("after_on = \"ended\"", "after_on = \"bientot\"")).contains("unknown after_on"));
    assert!(err(format!("{HEAD}{CHAIN}").replace("after = \"Reco\"\n", "")).contains("need after"));
    let red = format!("{text}\n[[mission]]\nside = \"red\"\nname = \"Rouge\"\nkind = \"reconnaissance\"\nzone = {{ lat = 55.0, lon = 20.0, radius_km = 5 }}\nafter = \"Reco\"\n");
    assert!(err(red).contains("other side"));
    let looped = text.replace("name = \"Reco\"\nkind = \"reconnaissance\"", "name = \"Reco\"\nkind = \"reconnaissance\"\nafter = \"Strike\"");
    assert!(err(looped).contains("loops"));
}
