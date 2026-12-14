//! STORM Editor's mission panel (lot P18.3) and frame (lot P18.4): what the engine and the AI
//! would make of a mission of the scenario being edited, with their own rules and no new ones:
//! - aircraft on station of a patrol kept continuously: `airlog::station_size` (half of them,
//!   rounded up), so `wanted` on station with full relief takes twice as many;
//! - fuel each aircraft lacks over a sortie and the tankers it takes: the AI's tanker planning
//!   (`storm_ai::tanker::need`, `capacity`, `tankers_for`, `toward` for the refuelling point);
//! - the Sun at the start (`astro::subsolar`, as STORM's night shading).
//!
//! The scenario is loaded as STORM loads it (`file::load_with`), so units, home bases and
//! missions are the engine's; the air logistics options are read from the file as the loader
//! gives them to the engine (mission, then side, then `airlog::DEFAULTS`).

use storm_core::engine::{airlog, ai::SideView, Motion, UnitId};
use storm_core::math::DEG;

/// What STORM Editor shows of a mission (degrees, kg).
#[derive(serde::Serialize, Debug, Default, PartialEq)]
pub struct MissionNeed {
    /// The mission was found in the loaded scenario.
    pub found: bool,
    /// Load error, or why the fuel could not be worked out.
    pub message: String,
    /// The aircraft fly a racetrack (patrol, sweep, early warning, tanker, electronic support).
    pub standing: bool,
    /// Kept continuously (the mission's or its side's `relief` option, as the engine reads it).
    pub continuous: bool,
    /// Refuelling on (`aar` option).
    pub refuel: bool,
    /// Aircraft assigned, and those on station at a time (`airlog::station_size` when continuous).
    pub aircraft: u32,
    pub on_station: u32,
    /// Aircraft on station wanted by the designer, and the aircraft it takes.
    pub wanted: u32,
    pub need_aircraft: u32,
    /// Fuel burnt by one aircraft over a sortie (most of the assigned), its tanks, and what the
    /// whole mission lacks (kg; 0 when the tanks suffice).
    pub burn_kg: f64,
    pub tanks_kg: f64,
    pub lack_kg: f64,
    /// Tankers it takes (on station, in all) and what one of the side's tankers gives (kg; 0
    /// without tankers in the scenario).
    pub tankers_station: u32,
    pub tankers_total: u32,
    pub tanker_capacity_kg: f64,
    /// Where the AI would put the refuelling racetrack ([lat, lon] degrees).
    pub track_point: Option<[f64; 2]>,
}

/// Aircraft a mission takes for `wanted` on station: with relief, enough that as many wait on
/// the ground as fly (the engine puts `station_size(n)` on station), else `wanted`.
pub fn aircraft_for(wanted: u32, continuous: bool) -> u32 {
    if !continuous || wanted == 0 { return wanted; }
    let mut n = wanted as usize;
    while airlog::station_size(n) < wanted as usize || n - airlog::station_size(n) < airlog::station_size(n) { n += 1; }
    n as u32
}

/// The need of mission `name` of `side` (0 blue, 1 red) in the scenario `data` (editor JSON),
/// for `wanted` aircraft on station (None: the aircraft assigned).
pub fn mission_need(base: &storm_data::Base, data: serde_json::Value, name: &str, side: u8, wanted: Option<u32>) -> MissionNeed {
    let mut out = MissionNeed::default();
    let file: storm_scenario::file::ScenarioFile = match serde_json::from_value(data) { Ok(f) => f, Err(e) => { out.message = format!("scenario: {e}"); return out; } };
    let fm = file.mission.iter().find(|m| m.name == name);
    let labels: Vec<String> = fm.map(|m| m.units.clone()).unwrap_or_default();
    // Air logistics options as the engine resolves them: the mission's, else its side's line,
    // else the engine's defaults (`airlog::DEFAULTS`).
    let side_names = if side == 0 { ["blue", "bleu"] } else { ["red", "rouge"] };
    let line = file.air_logistics.iter().find(|a| side_names.contains(&a.side.as_str()));
    let relief = fm.and_then(|m| m.continuous).or(line.and_then(|a| a.relief)).unwrap_or(airlog::DEFAULTS[airlog::RELIEF]);
    let aar = fm.and_then(|m| m.refuel).or(line.and_then(|a| a.aar)).unwrap_or(airlog::DEFAULTS[airlog::AAR]);
    let text = match storm_scenario::file::to_toml(&file) { Ok(t) => t, Err(e) => { out.message = e; return out; } };
    let l = match storm_scenario::file::load_with(&text, base, storm_scenario::file::LoadOptions { space: false, geopolitics: false }) {
        Ok(l) => l,
        Err(e) => { out.message = e; return out; }
    };
    let e = &l.engine;
    let Some((_, m)) = e.missions().iter().find(|(_, m)| m.name == name && m.side == side) else { out.message = "mission not loaded".into(); return out };
    out.found = true;
    out.standing = storm_core::engine::flightplan::standing(&m.kind);
    out.continuous = out.standing && relief;
    out.refuel = aar;
    // The mission's aircraft: the unit lines it names (labels as the loader gives them).
    let ids: Vec<UnitId> = l.names.iter().filter(|(_, n)| labels.iter().any(|x| x == *n)).map(|(id, _)| UnitId(*id)).collect();
    let units: Vec<_> = ids.iter().filter_map(|id| e.unit(*id)).filter(|u| matches!(u.motion, Motion::Air(_))).collect();
    out.aircraft = units.len() as u32;
    out.on_station = if out.continuous { airlog::station_size(units.len()) as u32 } else { out.aircraft };
    out.wanted = wanted.unwrap_or(out.on_station);
    out.need_aircraft = aircraft_for(out.wanted, out.continuous);
    let view = SideView::new(e, side);
    // Tankers of the side in the scenario: what one gives (the AI's mean).
    let tankers: Vec<UnitId> = e.units().iter().filter(|u| u.side == side && e.is_tanker(u.id)).map(|u| u.id).collect();
    out.tanker_capacity_kg = storm_ai::tanker::capacity(&view, &tankers);
    let Some(zone) = m.kind.zone() else { out.message = "no zone".into(); return out };
    let home = units.iter().find_map(|u| u.home.map(|h| (h.0, h.1))).or_else(|| units.first().map(|u| (u.lat, u.lon)));
    if let Some(h) = home {
        let d = zone.dist(h.0, h.1);
        use storm_ai::tanker::{toward, TRACK_NEAREST, TRACK_STANDOFF};
        let p = toward(&zone, h, (zone.radius + TRACK_STANDOFF).max(0.5 * d).min(TRACK_NEAREST * d));
        out.track_point = Some([p.0 / DEG, p.1 / DEG]);
    }
    if units.is_empty() { out.message = "no aircraft assigned".into(); return out; }
    for u in &units {
        if let Some((burn, tanks)) = storm_ai::tanker::mission_fuel(&view, u, &m.kind) { out.burn_kg = out.burn_kg.max(burn); out.tanks_kg = if out.tanks_kg == 0.0 { tanks } else { out.tanks_kg.min(tanks) }; }
    }
    let size = (out.need_aircraft as usize).max(units.len());
    if let Some(n) = storm_ai::tanker::need(&view, name, &m.kind, &units, size, home.unwrap_or((zone.lat, zone.lon))) {
        out.lack_kg = n.kg;
        out.track_point = Some([n.point.0 / DEG, n.point.1 / DEG]);
        if out.tanker_capacity_kg > 0.0 {
            let (s, t) = storm_ai::tanker::tankers_for(n.kg, out.tanker_capacity_kg, out.continuous && n.standing);
            (out.tankers_station, out.tankers_total) = (s as u32, t as u32);
        }
    } else if out.burn_kg == 0.0 {
        out.message = "fuel not worked out for this kind of mission (patrol, strike and suppression only, as the AI)".into();
    }
    out
}

/// The point under the Sun at `start` (UTC, as in `[scenario]`), degrees: STORM's night shading.
pub fn subsolar(start: &str) -> Result<[f64; 2], String> {
    let t = storm_scenario::file::parse_utc(start)?;
    let (la, lo) = storm_core::astro::subsolar(t);
    Ok([la / DEG, lo / DEG])
}

/// Lot P18.4: the countries of each side by default (blue, red), as the loader gives them to the
/// geopolitics (`file::side_countries`: nations of the side's units in its alliance), before the
/// `add` and `remove` of the scenario.
pub fn side_countries(base: &storm_data::Base, data: serde_json::Value) -> Result<[Vec<String>; 2], String> {
    let mut file: storm_scenario::file::ScenarioFile = serde_json::from_value(data).map_err(|e| format!("scenario: {e}"))?;
    file.geopolitics = None;
    let text = storm_scenario::file::to_toml(&file)?;
    let l = storm_scenario::file::load_with(&text, base, storm_scenario::file::LoadOptions { space: false, geopolitics: false })?;
    let [b, r] = storm_scenario::file::side_countries(base, &l.engine);
    Ok([b.into_iter().collect(), r.into_iter().collect()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aircraft_for_a_relieved_patrol_is_twice_the_station() {
        assert_eq!(aircraft_for(2, false), 2);
        assert_eq!(aircraft_for(2, true), 4);
        assert_eq!(aircraft_for(3, true), 6);
        assert_eq!(airlog::station_size(aircraft_for(3, true) as usize), 3);
        assert_eq!(aircraft_for(0, true), 0);
    }

    #[test]
    fn subsolar_point_at_the_june_solstice_noon() {
        let p = subsolar("2027-06-21T12:00:00Z").unwrap();
        assert!((p[0] - 23.4).abs() < 0.3, "{p:?}");
        assert!(p[1].abs() < 3.0, "{p:?}");
        assert!(subsolar("bad").is_err());
    }

    /// A patrol far from its base: the AI's rules give a fuel lack, a refuelling point between the
    /// base and the zone, and tankers (twice as many with relief).
    #[test]
    fn a_far_patrol_needs_fuel_and_tankers() {
        let base = storm_data::Base::from_bytes(crate::BASE_OSINT).expect("built-in base");
        let data = serde_json::json!({
            "scenario": { "name": "t", "start": "2027-06-15T06:00:00Z", "seed": 1 },
            "base": [{ "name": "Mont-de-Marsan", "lat": 43.91, "lon": -0.5, "elevation_m": 60 }],
            "unit": [
                { "name": "Rafale", "platform": "dbs:aircraft:rafale-c", "side": "blue", "count": 2, "base": "Mont-de-Marsan" },
                { "name": "Phenix", "platform": "dbs:aircraft:a330-mrtt", "side": "blue", "count": 1, "base": "Mont-de-Marsan" }],
            "mission": [{ "side": "blue", "name": "CAP", "kind": "patrouille-aerienne", "zone": { "lat": 55.0, "lon": 18.0, "radius_km": 30 }, "units": ["Rafale 1", "Rafale 2"], "continuous": true }],
        });
        let n = mission_need(&base, data, "CAP", 0, Some(2));
        assert!(n.found, "{}", n.message);
        assert!(n.standing && n.continuous, "{n:?}");
        assert_eq!((n.aircraft, n.on_station, n.need_aircraft), (2, 1, 4));
        assert!(n.burn_kg > n.tanks_kg && n.lack_kg > 0.0, "{n:?}");
        assert!(n.tanker_capacity_kg > 10_000.0, "{n:?}");
        assert!(n.tankers_station >= 1 && n.tankers_total == 2 * n.tankers_station, "{n:?}");
        let p = n.track_point.unwrap();
        assert!(p[0] > 43.91 && p[0] < 55.0, "{p:?}");
        let sc = side_countries(&base, serde_json::json!({ "scenario": { "name": "t", "start": "2027-06-15T06:00:00Z" },
            "unit": [{ "name": "R", "platform": "dbs:aircraft:rafale-c", "side": "blue", "lat": 55.0, "lon": 18.0 }] })).unwrap();
        // The nations of the Rafale's platform (its users), all in the blue bloc.
        assert!(sc[0].contains(&"FR".to_string()), "{sc:?}");
        assert!(sc[1].is_empty());
        let none = mission_need(&base, serde_json::json!({ "scenario": { "name": "t", "start": "2027-06-15T06:00:00Z" } }), "CAP", 0, None);
        assert!(!none.found);
    }
}
