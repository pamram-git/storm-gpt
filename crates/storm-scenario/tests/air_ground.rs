//! Lot P10.97: what an aircraft sees of vehicles on the ground. The naked eye works on the slant
//! range (it saw a tank 3 km away from 9 000 m, at night too); a targeting pod tells vehicles from
//! high up, its thermal channel at night; a radar with a ground moving target mode sees the
//! vehicles that move; its SAR images (one a minute, ahead, 50 km) show those that stand still. Played on the reconstructed base.

use storm_core::engine::sense::Class;
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// A red T-72B3 company at 54.5 N 21 E, a blue aircraft `dlat` degrees north at `alt` m flying
/// towards it (or orbiting where it is when `orbit`), for `minutes`; returns the classes of the
/// blue tracks on land at the end. With `moving`, four T-72B3 drive south at 10 m/s instead.
fn sortie(plat: &str, start: &str, alt: f64, dlat: f64, orbit: bool, moving: bool, minutes: u64) -> Vec<Class> {
    let targets = if moving {
        (0..4).map(|i| format!("[[unit]]\nname = \"T{i}\"\nplatform = \"dbs:ground:t-72b3\"\nside = \"red\"\nlat = {}\nlon = 21.0\nroe = \"tenues\"\nspeed_kt = 19.4\ngoto = [53.5, 21.0]\n", 54.5 + 0.002 * f64::from(i))).collect::<String>()
    } else {
        "[[formation]]\nname = \"Cible\"\nformation = \"dbs:formation:ru-t-72b3-company\"\nside = \"red\"\nlat = 54.5\nlon = 21.0\nroe = \"tenues\"\n".to_string()
    };
    let lat = 54.5 + dlat;
    let goto = if orbit { format!("[{lat}, 21.0]") } else { "[54.5, 21.0]".into() };
    let s = format!("[scenario]\nname = \"air-sol\"\nstart = \"{start}\"\nseed = 5\n{targets}[[unit]]\nname = \"Avion\"\nplatform = \"dbs:aircraft:{plat}\"\nside = \"blue\"\nlat = {lat}\nlon = 21.0\nalt_m = {alt}\nspeed_kt = 420\ngoto = {goto}\nroe = \"tenues\"\n");
    let mut e = storm_scenario::file::load(&s, &base()).expect("scenario").engine;
    e.set_net_mode(storm_core::engine::comms::NetMode::Off);
    e.run_until(Tick(100 * 60 * minutes));
    e.picture(0).tracks.values().filter(|t| (if t.domain != 0 { t.domain } else { t.sensed }) & storm_core::engine::sense::LAND != 0).map(|t| t.class).collect()
}

const DAY: &str = "2027-06-15T10:00:00Z";
const NIGHT: &str = "2027-06-16T00:30:00Z";

#[test]
fn the_naked_eye_does_not_see_tanks_from_9000_m() {
    // Su-30SM: no targeting pod.
    assert!(sortie("su-30sm", DAY, 9000.0, 0.25, false, false, 10).is_empty());
    // Low down, the crew sees them.
    assert!(!sortie("su-30sm", DAY, 1000.0, 0.25, false, false, 10).is_empty());
}

#[test]
fn a_targeting_pod_tells_tanks_by_day_and_its_thermal_channel_by_night() {
    for start in [DAY, NIGHT] {
        let c = sortie("f-16c-block-52", start, 9000.0, 0.25, false, false, 10);
        assert!(c.contains(&Class::Identified), "F-16 with its Sniper pod, {start}: {c:?}");
    }
    // The Su-34's Platan has a television channel only: by night it does not tell them. Its narrow
    // field is not published: 1 degree by analogy (storm-dbs v0c, after the forum-hosted Litening
    // brochure that gave 0.7 degree was dropped), over 576 analogue TV lines, i.e. 9.6 times the
    // naked eye; it tells tanks from 6 000 m, no longer from 9 000 m (registry 26.70).
    assert!(sortie("su-34", DAY, 6000.0, 0.25, false, false, 10).contains(&Class::Identified));
    assert!(!sortie("su-34", NIGHT, 6000.0, 0.25, false, false, 10).contains(&Class::Identified));
}

#[test]
fn a_ground_moving_target_mode_sees_moving_vehicles_only() {
    // 60 km away, beyond the pod's reach: the APG-68(V)9 alone.
    let moving = sortie("f-16c-block-52", DAY, 6000.0, 0.54, true, true, 3);
    assert!(!moving.is_empty(), "moving column seen by the radar");
    assert!(moving.iter().all(|c| *c != Class::Identified), "a radar contact is not identified: {moving:?}");
    assert!(sortie("f-16c-block-52", DAY, 6000.0, 0.54, true, false, 3).is_empty(), "standing vehicles stay hidden beyond the SAR reach");
}

#[test]
fn a_sar_image_shows_vehicles_standing_still_within_its_reach() {
    // 45 km away: beyond the pod's 40 km, within the 50 km of a SAR image (one a minute, ahead).
    let standing = sortie("f-16c-block-52", DAY, 6000.0, 0.405, true, false, 6);
    assert!(!standing.is_empty(), "standing company seen on a SAR image");
    assert!(standing.iter().all(|c| *c != Class::Identified), "a radar contact is not identified: {standing:?}");
    // The Su-30SM's radar publishes no ground mode: nothing.
    assert!(sortie("su-30sm", DAY, 6000.0, 0.405, true, false, 6).is_empty());
}
