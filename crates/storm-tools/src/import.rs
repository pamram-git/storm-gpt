//! Import of DB3K and WinSPMBT for the MVP theatre (Baltic / Kaliningrad, 2026).

use rusqlite::{Connection, OpenFlags};
use std::collections::BTreeMap;
use std::path::Path;
use storm_data::*;

/// Nautical mile (m): DB3K ranges are in nautical miles.
pub const NM: f64 = 1852.0;
/// Class prefix of DB3K ground groups (CMO mobile facilities): formations, not single vehicles.
pub const GROUP_CLASS: &str = "db3k-group-";
/// Classes without armour: no armour template, not counted as missing armour.
pub const UNARMOURED: [&str; 4] = ["Towed Artillery", "Mortar", "Truck", "Radar Vehicle"];

/// DB3K ground unit category -> WinSPMBT class, so that both sources share one class vocabulary.
fn ground_class(cat: Option<i64>) -> Option<&'static str> {
    Some(match cat? {
        2000 => "MBT",
        2500 | 10000 | 10010 => "Scout Vehicle",
        3000 | 3020 => "SP Howitzer",
        3010 => "Towed Artillery",
        3110 | 3120 | 4000 => "SP Rocket Launcher",
        3200 => "Mortar",
        5000 => "SP Flak",
        6000 => "SP SAM",
        7000 => "Engineer Vehicle",
        8000 | 12000 => "Truck",
        9000 | 14000 | 14100 => "Radar Vehicle",
        11000 | 11010 | 11040 => "APC (Track)",
        11500 => "APC (Wheel)",
        13000 => "SP ATGM",
        _ => return None,
    })
}

/// Knot (m/s): DB3K speeds are in knots.
pub const KT: f64 = NM / 3600.0;
const YEAR: u16 = 2026;

/// Theatre nations: ISO code, DB3K operator id, WinSPMBT nation id (absent for the Baltic states).
/// United States, United Kingdom and Norway added in lot P6 (NATO forward presence, P's decision of 19/11/2026).
pub const NATIONS: [(&str, i64, Option<u16>); 12] = [
    ("RU", 2079, Some(11)), ("PL", 2074, Some(2)), ("DE", 2035, Some(44)), ("DK", 2025, Some(35)),
    ("SE", 2091, Some(66)), ("FI", 2031, Some(65)), ("EE", 2030, None), ("LV", 2051, None), ("LT", 2054, None),
    ("US", 2101, Some(12)), ("GB", 2100, Some(7)), ("NO", 2067, Some(29)),
];

/// Nations whose DB3K records are reduced to the latest record of each name (added in lot P6).
const LATEST_ONLY: [&str; 3] = ["US", "GB", "NO"];

/// WinSPMBT classes kept as ground vehicles/systems for the MVP (curated further in P0.1).
const GROUND_CLASSES: [&str; 33] = ["MBT", "Medium Tank", "CS MBT", "Reserve Tank", "Airborne Lt Tank", "Close Support Tank",
    "APC (Track)", "MRV APC", "APC", "Airborne APC", "Light APC", "MRV IFV", "Heavy MRV APC", "APC (Wheel)", "MRV Light IFV",
    "Heavy APC", "Gun APC (Wheeled)", "Gun APC (Tracked)", "Light MRV APC", "Scout Vehicle", "Armoured Car", "Heavy Armoured Car",
    "SP SAM", "Area SAM", "SP Flak", "SP ATGM", "Wheeled SP-ATGM", "Light SP ATGM", "SP Artillery", "SP Howitzer",
    "SP Rocket Launcher", "SP Mortar", "Drone"];

fn ro(p: &Path) -> Result<Connection, String> {
    Connection::open_with_flags(p, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| format!("{}: {e}", p.display()))
}
/// Wheels or tracks of every ground vehicle (format 6): the WinSPMBT movement class of the
/// vehicle or of a record merged into it; otherwise the DB3K class (wheeled classes, else tracked).
fn running_gear(s: &Connection, platforms: &mut [Platform]) -> Result<String, String> {
    let mut q = s.prepare("select move_class_id from units where nation_id = ?1 and unit_slot = ?2").map_err(|x| x.to_string())?;
    let (mut from_spmbt, mut from_class) = (0, 0);
    for p in platforms.iter_mut().filter(|p| p.domain == Domain::Ground && !p.class.starts_with(GROUP_CLASS)) {
        let keys = std::iter::once(&p.key).chain(p.merged_from.iter()).filter(|k| k.starts_with("spmbt:"));
        let mut found = None;
        for k in keys {
            let mut it = k.split(':').skip(1).map(|x| x.parse::<i64>());
            let (Some(Ok(n)), Some(Ok(slot))) = (it.next(), it.next()) else { continue };
            let gear = match q.query_row([n, slot], |r| r.get::<_, Option<i64>>(0)).ok().flatten() {
                Some(2) => Some(RunningGear::Wheeled), Some(3) => Some(RunningGear::AllTerrainWheeled), Some(4) => Some(RunningGear::Tracked), _ => None,
            };
            if let Some(g) = gear { found = Some(Traced::new(g, Source::Spmbt { nation: n as u16, slot: slot as u16 }, Confidence::Estimated)); break; }
        }
        p.running_gear = match found {
            Some(g) => { from_spmbt += 1; Some(g) }
            None => {
                from_class += 1;
                let wheeled = p.class.contains("Wheel") || WHEELED_CLASSES.contains(&p.class.as_str());
                Some(Traced::new(if wheeled { RunningGear::Wheeled } else { RunningGear::Tracked }, Source::ClassTemplate { class: p.class.clone() }, Confidence::Placeholder))
            }
        };
    }
    Ok(format!("\n## Train de roulement (format 6)\n\n{from_spmbt} véhicules d'après la classe de déplacement WinSPMBT, {from_class} d'après leur classe DB3K (« placeholder »).\n"))
}

/// DB3K ground classes of wheeled vehicles (used when WinSPMBT says nothing).
pub const WHEELED_CLASSES: [&str; 8] = ["APC (Wheel)", "Light APC", "Scout Vehicle", "Armoured Car", "Heavy Armoured Car", "Truck", "Radar Vehicle", "APC"];

/// Report section: what the sensor parameters and signatures cover (format 6, lot P4.1).
fn sensor_coverage(sensors: &[Sensor], platforms: &[Platform]) -> String {
    let family = |c: u32| match c { 2001 => "radar", 2003 => "optique", 2004 => "infrarouge", 3001 => "ESM", 3002 => "ECM", 5001..=5099 => "sonar", 9001 => "groupe", _ => "autre" };
    let mut rows: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    for s in sensors {
        let Some(x) = s.detail.as_ref().map(|t| &t.value) else { continue };
        let f = family(x.type_code);
        let full = match f {
            "radar" => x.radar.is_some_and(|r| r.prf > 0.0 && r.pulse_width > 0.0 && r.beam_h > 0.0),
            "ESM" => x.esm.is_some_and(|e| e.sensitivity_db < 0.0),
            "sonar" => x.sonar.is_some_and(|s| s.directivity_db > 0.0 && s.recognition_passive_db > 0.0),
            "optique" => x.visual_zoom.is_some(),
            "infrarouge" => x.ir_zoom.is_some(),
            _ => true,
        };
        let r = rows.entry(f).or_default();
        r[0] += 1;
        if full { r[1] += 1; }
        if x.scan_interval > 0.0 { r[2] += 1; }
    }
    let lines: Vec<String> = rows.iter().map(|(f, r)| format!("| {f} | {} | {} | {} |", r[0], r[1], r[2])).collect();
    let with_sig = platforms.iter().filter(|p| p.signatures.is_some()).count();
    let with_noise = platforms.iter().filter(|p| p.signatures.as_ref().is_some_and(|s| s.value.noise.is_some())).count();
    format!("\n## Capteurs et signatures (format 6, P4.1)\n\n| Famille | Capteurs | Paramètres complets | Période de balayage |\n|---|---|---|---|\n{}\n\nParamètres complets : radar (PRF, impulsion, faisceau), ESM (sensibilité), sonar (indice de directivité et différentiel de reconnaissance : **absents de toute la base DB3K**, gabarits nécessaires en P4.6), optique et IR (zoom). Signatures par aspect : {with_sig} plateformes, dont {with_noise} avec le bruit rayonné par bande. Les signatures visuelles et IR de DB3K sont des portées (milles nautiques convertis en mètres), pas des contrastes.\n", lines.join("\n"))
}

/// Signature rows of one platform: type code → (front, side, rear, top), raw DB3K values.
fn signature_rows(d: &rusqlite::Connection, table: &str, id: i64) -> Result<BTreeMap<i64, Aspects>, String> {
    let mut q = d.prepare(&format!("select Type, Front, Side, Rear, Top from {table} where ID = ?1 order by Type")).map_err(|x| x.to_string())?;
    let it = q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, Aspects { front: r.get(1)?, side: r.get(2)?, rear: r.get(3)?, top: r.get(4)? })))
        .map_err(|x| x.to_string())?;
    let mut out = BTreeMap::new();
    for row in it { let (k, a) = row.map_err(|x| x.to_string())?; out.insert(k, a); }
    Ok(out)
}

/// Full parameters of a DB3K sensor (format 6, lot P4.1). Units as found in DB3K and checked on
/// known sensors (R-D8): ranges in nautical miles, altitudes in metres, angles in degrees, pulse
/// width and blind time in microseconds, sonar pulse length in seconds, powers in watts.
fn sensor_detail(d: &rusqlite::Connection, id: i64) -> Result<Option<SensorDetail>, String> {
    const COLS: &str = "Type, Role, Generation, RangeMin, AltitudeMin, AltitudeMax, AltitudeMin_ASL, AltitudeMax_ASL, ScanInterval, \
        ResolutionRange, ResolutionHeight, ResolutionAngle, DirectionFindingAccuracy, MaxContactsAir, MaxContactsSurface, \
        MaxContactsSubmarine, MaxContactsIlluminate, Availability, FrequencyLowerIlluminate, FrequencyUpperIlluminate, \
        RadarHorizontalBeamwidth, RadarVerticalBeamwidth, RadarSystemNoiseLevel, RadarProcessingGainLoss, RadarPeakPower, RadarPulseWidth, RadarBlindTime, RadarPRF, \
        RadarHorizontalBeamwidthIlluminate, RadarVerticalBeamwidthIlluminate, RadarSystemNoiseLevelIlluminate, RadarProcessingGainLossIlluminate, \
        RadarPeakPowerIlluminate, RadarPulseWidthIlluminate, RadarBlindTimeIlluminate, RadarPRFIlluminate, \
        ESMSensitivity, ESMSystemLoss, ESMNumberOfChannels, ESMPreciseEmitterID, ECMGain, ECMPeakPower, ECMBandwidth, ECMNumberOfTargets, ECMPoKReduction, \
        SonarSourceLevel, SonarPulseLength, SonarDirectivityIndex, SonarRecognitionDifferentialActive, SonarRecognitionDifferentialPassive, \
        SonarSensorToMachineryDistance, SonarTowLength, SonarMinimumDeploymentDepth, SonarMaximumDeploymentDepth, SonarCZNumber, \
        VisualDetectionZoomLevel, VisualClassificationZoomLevel, IRDetectionZoomLevel, IRClassificationZoomLevel";
    let mut q = d.prepare(&format!("select {COLS} from DataSensor where ID = ?1")).map_err(|x| x.to_string())?;
    let v: Option<Vec<f64>> = q.query_row([id], |r| {
        let mut v = Vec::with_capacity(59);
        for i in 0..59 {
            // Booleans are stored as text in some rows ('True'/'False'): read leniently.
            let x = match r.get_ref(i)? {
                rusqlite::types::ValueRef::Integer(n) => n as f64,
                rusqlite::types::ValueRef::Real(f) => f,
                rusqlite::types::ValueRef::Text(t) => match std::str::from_utf8(t).unwrap_or("") { "True" | "Yes" | "true" => 1.0, s => s.parse().unwrap_or(0.0) },
                _ => 0.0,
            };
            v.push(x);
        }
        Ok(v)
    }).ok();
    let Some(v) = v else { return Ok(None) };
    let deg = storm_core::math::DEG;
    let radar = |o: usize| (v[o + 4] > 0.0).then(|| RadarParams { beam_h: v[o] * deg, beam_v: v[o + 1] * deg, noise_db: v[o + 2], processing_db: v[o + 3],
        peak_power: v[o + 4], pulse_width: v[o + 5] * 1e-6, blind_time: v[o + 6] * 1e-6, prf: v[o + 7] });
    let pair = |a: f64, b: f64| (a > 0.0 || b > 0.0).then_some((a, b));
    Ok(Some(SensorDetail {
        type_code: v[0] as u32, role: v[1] as u32, generation: v[2] as u32,
        range_min: v[3].max(0.0) * NM, altitude_min: v[4], altitude_max: v[5], altitude_min_asl: v[6], altitude_max_asl: v[7],
        scan_interval: v[8].max(0.0), resolution_range: v[9].max(0.0) * NM, resolution_height: v[10].max(0.0),
        resolution_angle: v[11].max(0.0) * deg, bearing_accuracy: v[12].max(0.0) * deg,
        max_contacts: [v[13] as u32, v[14] as u32, v[15] as u32, v[16] as u32], availability: (v[17] / 100.0).clamp(0.0, 1.0),
        frequency_illuminate: pair(v[18], v[19]),
        radar: radar(20), radar_illuminate: radar(28),
        esm: (v[36] != 0.0 || v[38] > 0.0).then(|| EsmParams { sensitivity_db: v[36], loss_db: v[37], channels: v[38] as u32, precise_id: v[39] != 0.0 }),
        ecm: (v[41] > 0.0).then(|| EcmParams { gain_db: v[40], peak_power: v[41], bandwidth: v[42], targets: v[43] as u32, pok_reduction: v[44] }),
        sonar: (v[45] > 0.0 || v[47] > 0.0 || v[49] > 0.0).then(|| SonarParams { source_level_db: v[45], pulse_length: v[46], directivity_db: v[47],
            recognition_active_db: v[48], recognition_passive_db: v[49], machinery_distance: v[50].max(0.0), tow_length: v[51].max(0.0),
            depth_min: v[52].max(0.0), depth_max: v[53].max(0.0), convergence_zones: v[54].max(0.0) as u32 }),
        visual_zoom: pair(v[55], v[56]), ir_zoom: pair(v[57], v[58]),
    }))
}

fn db3k(table: &str, id: i64) -> Source { Source::Db3k { table: table.into(), id } }
fn pos(v: Option<f64>) -> Option<f64> { v.filter(|x| x.is_finite() && *x > 0.0) }
fn tr<T>(v: Option<T>, s: &Source, c: Confidence) -> Option<Traced<T>> { v.map(|x| Traced::new(x, s.clone(), c)) }

struct Table { name: &'static str, domain: Domain, sensors: &'static str, mounts: &'static str, signatures: &'static str,
               width: &'static str, mass: &'static str, propulsion: Option<&'static str>, fuel: &'static str }
const TABLES: [Table; 5] = [
    Table { name: "DataAircraft", domain: Domain::Air, sensors: "DataAircraftSensors", mounts: "DataAircraftMounts", signatures: "DataAircraftSignatures", width: "Span", mass: "WeightMax", propulsion: Some("DataAircraftPropulsion"), fuel: "DataAircraftFuel" },
    Table { name: "DataShip", domain: Domain::Surface, sensors: "DataShipSensors", mounts: "DataShipMounts", signatures: "DataShipSignatures", width: "Beam", mass: "DisplacementFull", propulsion: Some("DataShipPropulsion"), fuel: "DataShipFuel" },
    Table { name: "DataSubmarine", domain: Domain::Subsurface, sensors: "DataSubmarineSensors", mounts: "DataSubmarineMounts", signatures: "DataSubmarineSignatures", width: "Beam", mass: "DisplacementFull", propulsion: Some("DataSubmarinePropulsion"), fuel: "DataSubmarineFuel" },
    Table { name: "DataGroundUnit", domain: Domain::Ground, sensors: "DataGroundUnitSensors", mounts: "DataGroundUnitMounts", signatures: "DataGroundUnitSignatures", width: "Width", mass: "Mass", propulsion: Some("DataGroundUnitPropulsion"), fuel: "DataGroundUnitFuel" },
    Table { name: "DataFacility", domain: Domain::Facility, sensors: "DataFacilitySensors", mounts: "DataFacilityMounts", signatures: "DataFacilitySignatures", width: "Width", mass: "NULL", propulsion: None, fuel: "DataFacilityFuel" },
];

/// Standard gravity (m/s²): DB3K thrust is in kilograms-force.
pub const G0: f64 = 9.80665;

/// Engines of a DB3K platform with their performance tables, in SI (lot P3.1).
/// DB3K: speed in knots, consumption in kg/min for the whole set, altitude bands in metres,
/// thrust per engine in kgf, specific consumption in kg/(kgf·h).
pub fn db3k_propulsion(d: &Connection, link: &str, id: i64) -> Result<Vec<Engine>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut q = d.prepare(&format!("select p.ID, p.Name, p.Type, p.NumberOfEngines, p.ThrustPerEngineMilitary, p.ThrustPerEngineAfterburner,
            p.SFCMilitary, p.SFCAfterburner from {link} l join DataPropulsion p on p.ID = l.ComponentID where l.ID = ?1 order by l.ComponentNumber, p.ID")).map_err(e)?;
    let mut perf = d.prepare("select AltitudeMin, AltitudeMax, Throttle, Speed, Consumption from DataPropulsionPerformance
            where ID = ?1 order by AltitudeBand, Throttle").map_err(e)?;
    let rows = q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i64>>(2)?, r.get::<_, Option<f64>>(3)?,
        r.get::<_, Option<f64>>(4)?, r.get::<_, Option<f64>>(5)?, r.get::<_, Option<f64>>(6)?, r.get::<_, Option<f64>>(7)?))).map_err(e)?
        .collect::<Result<Vec<_>, _>>().map_err(e)?;
    let mut out = Vec::new();
    for (pid, name, kind, n, t_mil, t_ab, sfc_mil, sfc_ab) in rows {
        let count = n.filter(|v| v.is_finite() && *v >= 1.0).map(|v| v.round() as u32).unwrap_or(1);
        let thrust = |t: Option<f64>| pos(t).map(|v| v * G0 * count as f64);
        let sfc = |v: Option<f64>| pos(v).map(|v| v / (G0 * 3600.0));
        let mut performance = Vec::new();
        for row in perf.query_map([pid], |r| Ok((r.get::<_, Option<f64>>(0)?, r.get::<_, Option<f64>>(1)?, r.get::<_, i64>(2)?,
                                                 r.get::<_, Option<f64>>(3)?, r.get::<_, Option<f64>>(4)?))).map_err(e)? {
            let (lo, hi, t, v, c) = row.map_err(e)?;
            let (Some(throttle), Some(speed)) = (Throttle::from_db3k(t as u32), pos(v)) else { continue };
            performance.push(Performance { alt_min: lo.unwrap_or(0.0), alt_max: hi.unwrap_or(0.0), throttle, speed: speed * KT,
                consumption: c.filter(|c| c.is_finite() && *c >= 0.0).unwrap_or(0.0) / 60.0 });
        }
        out.push(Engine { key: format!("db3k:propulsion:{pid}"), name: name.trim().into(), kind: EngineKind::from_db3k(kind.unwrap_or(0) as u32),
            count, thrust_military: thrust(t_mil), thrust_afterburner: thrust(t_ab), sfc_military: sfc(sfc_mil), sfc_afterburner: sfc(sfc_ab), performance });
    }
    Ok(out)
}

/// Fuel and energy stores of a DB3K platform (capacity in kg, or energy units for batteries and AIP).
pub fn db3k_fuel(d: &Connection, link: &str, id: i64) -> Result<Vec<Tank>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut q = d.prepare(&format!("select f.Type, f.Capacity from {link} l join DataFuel f on f.ID = l.ComponentID where l.ID = ?1
            order by l.ComponentNumber, f.ID")).map_err(e)?;
    let rows = q.query_map([id], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, Option<f64>>(1)?))).map_err(e)?;
    let mut out = Vec::new();
    for row in rows {
        let (t, c) = row.map_err(e)?;
        let kind = FuelKind::from_db3k(t.unwrap_or(0) as u32);
        if let (false, Some(capacity)) = (matches!(kind, FuelKind::Other(_)), pos(c)) { out.push(Tank { kind, capacity }); }
    }
    Ok(out)
}

/// Lenient numeric read: DB3K stores some booleans as text ('True'/'False') and leaves gaps.
fn num(r: &rusqlite::Row, i: usize) -> rusqlite::Result<f64> {
    Ok(match r.get_ref(i)? {
        rusqlite::types::ValueRef::Integer(n) => n as f64,
        rusqlite::types::ValueRef::Real(f) => f,
        rusqlite::types::ValueRef::Text(t) => match std::str::from_utf8(t).unwrap_or("") { "True" | "Yes" | "true" => 1.0, s => s.parse().unwrap_or(0.0) },
        _ => 0.0,
    })
}

/// The 16 arc columns of DB3K (SB1 … PS2, in table order) as a bit mask clockwise from the bow.
const ARC_COLUMNS: &str = "SB1, SB2, SMF1, SMF2, SMA1, SMA2, SS1, SS2, PB1, PB2, PMF1, PMF2, PMA1, PMA2, PS1, PS2";
// Half-sectors are numbered clockwise on both sides (checked on the JAS 39 gun, SB1 + PB2, and on
// the beam torpedo tubes of Visby and Admiral Grigorovich, which mirror each other exactly).
const ARC_BITS: [u32; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 14, 15, 12, 13, 10, 11, 8, 9];
fn arcs(r: &rusqlite::Row, first: usize) -> rusqlite::Result<Arcs> {
    let mut m: Arcs = 0;
    for (k, bit) in ARC_BITS.iter().enumerate() { if num(r, first + k)? != 0.0 { m |= 1 << bit; } }
    Ok(m)
}

/// Weapon records (DB3K `DataWeaponRecord`) listed by a link table, in order.
fn loads(d: &Connection, link: &str, id: i64, extra: bool, weapon_ids: &mut BTreeMap<i64, ()>) -> Result<Vec<Load>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let cols = if extra { "l.Optional, l.Internal" } else { "0, 0" };
    let mut q = d.prepare(&format!("select wr.ComponentID, wr.DefaultLoad, wr.MaxLoad, wr.ROF, wr.Multiple, {cols} from {link} l
            join DataWeaponRecord wr on wr.ID = l.ComponentID where l.ID = ?1 order by l.ComponentNumber, wr.ID")).map_err(e)?;
    let rows = q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, num(r, 1)?, num(r, 2)?, num(r, 3)?, num(r, 4)?, num(r, 5)?, num(r, 6)?))).map_err(e)?;
    let mut out = Vec::new();
    for row in rows {
        let (w, def, max, rof, mult, opt, int) = row.map_err(e)?;
        weapon_ids.insert(w, ());
        out.push(Load { weapon: format!("db3k:weapon:{w}"), default: def.max(0.0) as u32, max: max.max(0.0) as u32, cycle: rof.max(0.0),
            multiple: mult.max(1.0) as u32, optional: opt != 0.0, internal: int != 0.0 });
    }
    Ok(out)
}

fn sensor_list(d: &Connection, link: &str, id: i64) -> Result<Vec<i64>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut q = d.prepare(&format!("select ComponentID from {link} where ID = ?1 order by ComponentNumber, ComponentID")).map_err(e)?;
    let v = q.query_map([id], |r| r.get::<_, i64>(0)).map_err(e)?.collect::<Result<Vec<_>, _>>().map_err(e)?;
    Ok(v)
}

/// Mounts, magazines and loadouts of a DB3K platform (format 7, lot P5.1). Times in seconds
/// (DB3K "ROF" is the interval between two rounds), armour as `EnumArmorType`.
fn db3k_armament(d: &Connection, t: &Table, id: i64, sensor_ids: &mut BTreeMap<i64, ()>, weapon_ids: &mut BTreeMap<i64, ()>,
                 directors: &mut BTreeMap<i64, ()>) -> Result<Armament, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut a = Armament::default();
    let mut q = d.prepare(&format!("select l.ComponentID, {ARC_COLUMNS}, m.Name, m.ROF, m.Capacity, m.MagazineROF, m.MagazineCapacity, m.DamagePoints,
            m.ArmorGeneral, m.CanHotReload, m.Trainable, m.Autonomous from {} l join DataMount m on m.ID = l.ComponentID where l.ID = ?1
            order by l.ComponentNumber, l.ComponentID", t.mounts)).map_err(e)?;
    let rows = q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, arcs(r, 1)?, r.get::<_, String>(17)?,
        [num(r, 18)?, num(r, 19)?, num(r, 20)?, num(r, 21)?, num(r, 22)?, num(r, 23)?, num(r, 24)?, num(r, 25)?, num(r, 26)?]))).map_err(e)?
        .collect::<Result<Vec<_>, _>>().map_err(e)?;
    for (mid, arc, name, v) in rows {
        let code = v[5] as u32;
        let sensors = sensor_list(d, "DataMountSensors", mid)?;
        for &s in &sensors { sensor_ids.insert(s, ()); }
        let dirs = sensor_list(d, "DataMountDirectors", mid)?;
        for &s in &dirs { directors.insert(s, ()); }
        a.mounts.push(Mount { key: format!("db3k:mount:{mid}"), name: name.trim().into(), cycle: v[0].max(0.0), capacity: v[1].max(0.0) as u32,
            reload: v[2].max(0.0), reserve: v[3].max(0.0) as u32, damage_points: v[4].max(0.0), armour_code: code, armour: armour_rha(code), arcs: arc,
            hot_reload: v[6] != 0.0, trainable: v[7] != 0.0, autonomous: v[8] != 0.0,
            weapons: loads(d, "DataMountWeapons", mid, false, weapon_ids)?, reserve_weapons: loads(d, "DataMountMagazineWeapons", mid, false, weapon_ids)?,
            directors: dirs.iter().map(|s| format!("db3k:sensor:{s}")).collect(), sensors: sensors.iter().map(|s| format!("db3k:sensor:{s}")).collect() });
    }
    if t.domain != Domain::Air {
        let link = format!("{}Magazines", t.name);
        let mut q = d.prepare(&format!("select g.ID, g.Name, g.ROF, g.Capacity, g.ArmorGeneral, g.AviationMagazine from {link} l
                join DataMagazine g on g.ID = l.ComponentID where l.ID = ?1 order by l.ComponentNumber, l.ComponentID")).map_err(e)?;
        let rows = q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, num(r, 2)?, num(r, 3)?, num(r, 4)?, num(r, 5)?))).map_err(e)?
            .collect::<Result<Vec<_>, _>>().map_err(e)?;
        for (gid, name, rof, cap, arm, avi) in rows {
            let code = arm as u32;
            a.magazines.push(Magazine { key: format!("db3k:magazine:{gid}"), name: name.trim().into(), cycle: rof.max(0.0), capacity: cap.max(0.0) as u32,
                armour_code: code, armour: armour_rha(code), aviation: avi != 0.0, weapons: loads(d, "DataMagazineWeapons", gid, false, weapon_ids)? });
        }
    } else {
        let mut q = d.prepare("select o.ID, o.Name, o.LoadoutRole, o.TimeofDay, o.Weather, o.DefaultMissionProfile, o.ReadyTime, o.ReadyTime_Sustained,
                o.DefaultCombatRadius, o.DefaultTimeOnStation, o.RequiresBuddyIllumination from DataAircraftLoadouts l join DataLoadout o on o.ID = l.ComponentID
                where l.ID = ?1 order by o.ID").map_err(e)?;
        let rows = q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?,
            [num(r, 2)?, num(r, 3)?, num(r, 4)?, num(r, 5)?, num(r, 6)?, num(r, 7)?, num(r, 8)?, num(r, 9)?, num(r, 10)?]))).map_err(e)?
            .collect::<Result<Vec<_>, _>>().map_err(e)?;
        for (oid, name, v) in rows {
            // DB3K: ready times in minutes, combat radius in nautical miles, time on station in minutes.
            a.loadouts.push(Loadout { key: format!("db3k:loadout:{oid}"), name: name.trim().into(), role: v[0] as u32, time_of_day: v[1] as u32,
                weather: v[2] as u32, profile: v[3] as u32, ready_time: v[4].max(0.0) * 60.0, ready_time_sustained: v[5].max(0.0) * 60.0,
                combat_radius: v[6].max(0.0) * NM, time_on_station: v[7].max(0.0) * 60.0, buddy_illumination: v[8] != 0.0,
                weapons: loads(d, "DataLoadoutWeapons", oid, true, weapon_ids)? });
        }
    }
    Ok(a)
}

/// Damage points, armour by zone and agility of a DB3K platform (format 7).
fn db3k_protection(d: &Connection, t: &Table, id: i64) -> Result<Option<Protection>, String> {
    use ArmourZone::*;
    let zones: &[(&str, ArmourZone)] = match t.domain {
        Domain::Air => &[("AircraftEngineArmor", Engine), ("AircraftFuselageArmor", Fuselage), ("AircraftCockpitArmor", Cockpit)],
        Domain::Surface => &[("ArmorBelt", Belt), ("ArmorBulkheads", Bulkheads), ("ArmorDeck", Deck), ("ArmorBridge", Bridge), ("ArmorCIC", Cic),
                             ("ArmorEngineering", Engineering), ("ArmorRudder", Rudder)],
        Domain::Ground | Domain::Facility => &[("ArmorGeneral", General)],
        Domain::Subsurface => &[],
    };
    let mut cols = vec!["DamagePoints", if t.domain == Domain::Air { "Agility" } else { "0" }];
    cols.extend(zones.iter().map(|z| z.0));
    let mut q = d.prepare(&format!("select {} from {} where ID = ?1", cols.join(", "), t.name)).map_err(|x| x.to_string())?;
    let v: Vec<f64> = q.query_row([id], |r| (0..cols.len()).map(|i| num(r, i)).collect()).map_err(|x| x.to_string())?;
    let mut p = Protection { damage_points: v[0].max(0.0), armour: BTreeMap::new(), agility: (t.domain == Domain::Air && v[1] > 0.0).then_some(v[1]) };
    for (k, (_, z)) in zones.iter().enumerate() {
        let code = v[2 + k] as u32;
        if armour_rha(code) > 0.0 { p.armour.insert(*z, (code, armour_rha(code))); }
    }
    Ok((p.damage_points > 0.0 || !p.armour.is_empty() || p.agility.is_some()).then_some(p))
}

/// Full DB3K record of a weapon (format 7, lot P5.1). Seekers are added to `sensor_ids`,
/// directors to `directors` (kept later only if some platform of the theatre carries them).
fn db3k_weapon_detail(d: &Connection, id: i64, sensor_ids: &mut BTreeMap<i64, ()>, directors: &mut BTreeMap<i64, ()>) -> Result<Option<WeaponDetail>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    const COLS: &str = "Type, Generation, Length, Span, Diameter, BurnoutTime, BurnoutWeight, CruiseAltitude, CruiseAltitude_ASL, WaypointNumber,
        IlluminationTime, CEP, CEPSurface, AirPoK, SurfacePoK, LandPoK, SubsurfacePoK, ClimbRate, AirRangeMin, AirRangeMax, SurfaceRangeMin, SurfaceRangeMax,
        LandRangeMin, LandRangeMax, SubsurfaceRangeMin, SubsurfaceRangeMax, LaunchSpeedMin, LaunchSpeedMax, LaunchAltitudeMin, LaunchAltitudeMax,
        LaunchAltitudeMin_ASL, LaunchAltitudeMax_ASL, TargetSpeedMin, TargetSpeedMax, TargetAltitudeMin, TargetAltitudeMax, TargetAltitudeMin_ASL,
        TargetAltitudeMax_ASL, SnapUpDownAltitude, CanActAsSensor, MaxFlightTime, DetonationDelay, TorpedoSpeedCruise, TorpedoRangeCruise,
        TorpedoSpeedFull, TorpedoRangeFull";
    let n = COLS.split(',').count();
    let mut q = d.prepare(&format!("select {COLS} from DataWeapon where ID = ?1")).map_err(e)?;
    let v: Vec<f64> = match q.query_row([id], |r| (0..n).map(|i| num(r, i)).collect()) {
        Ok(v) => v, Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None), Err(x) => return Err(e(x)),
    };
    let p = |x: f64| x.max(0.0);
    let span = |a: f64, b: f64, k: f64| Span { min: p(a) * k, max: p(b) * k };
    let alt = |a: f64, b: f64, c: f64, f: f64| AltitudeLimits { agl: Span { min: a, max: b }, asl: Span { min: c, max: f } };
    let torpedo = (v[42] > 0.0 || v[44] > 0.0).then(|| TorpedoSpeeds { cruise_speed: p(v[42]) * KT, cruise_range: p(v[43]) * NM,
        full_speed: p(v[44]) * KT, full_range: p(v[45]) * NM });
    let mut seekers = Vec::new();
    let mut sq = d.prepare(&format!("select ComponentID, {ARC_COLUMNS}, {} from DataWeaponSensors where ID = ?1 order by ComponentNumber, ComponentID",
        ARC_COLUMNS.split(", ").map(|c| format!("{c}Max")).collect::<Vec<_>>().join(", "))).map_err(e)?;
    for row in sq.query_map([id], |r| Ok((r.get::<_, i64>(0)?, arcs(r, 1)?, arcs(r, 17)?))).map_err(e)? {
        let (s, a, m) = row.map_err(e)?;
        sensor_ids.insert(s, ());
        seekers.push(Seeker { sensor: format!("db3k:sensor:{s}"), arcs: a, arcs_max: m });
    }
    let mut warheads = Vec::new();
    let mut wq = d.prepare("select h.ID, h.Name, h.Type, h.DamagePoints, h.ExplosivesType, h.ExplosivesWeight, h.NumberOfWarheads, h.ProjectileCaliber,
            h.ClusterBombDispersionAreaLength, h.ClusterBombDispersionAreaWidth from DataWeaponWarheads l join DataWarhead h on h.ID = l.ComponentID
            where l.ID = ?1 order by l.ComponentNumber, h.ID").map_err(e)?;
    for row in wq.query_map([id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, [num(r, 2)?, num(r, 3)?, num(r, 4)?, num(r, 5)?, num(r, 6)?, num(r, 7)?, num(r, 8)?, num(r, 9)?]))).map_err(e)? {
        let (h, name, x) = row.map_err(e)?;
        // DB3K types 5002–5007 store the ID of what the warhead releases in DamagePoints.
        let payload = match x[0] as u32 {
            5002 => Some(format!("db3k:weapon:{}", x[1] as i64)), 5003 => Some(format!("db3k:aircraft:{}", x[1] as i64)),
            5004 => Some(format!("db3k:ship:{}", x[1] as i64)), 5005 => Some(format!("db3k:submarine:{}", x[1] as i64)),
            5006 => Some(format!("db3k:groundunit:{}", x[1] as i64)), 5007 => Some(format!("db3k:satellite:{}", x[1] as i64)),
            _ => None,
        };
        let carrier = payload.is_some();
        warheads.push(Warhead { key: format!("db3k:warhead:{h}"), name: name.trim().into(), type_code: x[0] as u32,
            damage_points: if carrier { 0.0 } else { p(x[1]) }, explosive_code: x[2] as u32, explosive_mass: if carrier { 0.0 } else { p(x[3]) },
            count: x[4].max(1.0) as u32, caliber_code: x[5] as u32, cluster_area: (x[6] > 0.0 && x[7] > 0.0).then_some((x[6], x[7])), payload });
    }
    let codes_of = |table: &str| -> Result<Vec<u32>, String> {
        let mut q = d.prepare(&format!("select distinct CodeID from {table} where ID = ?1 order by 1")).map_err(e)?;
        let v = q.query_map([id], |r| r.get::<_, i64>(0)).map_err(e)?.map(|c| c.map(|c| c as u32)).collect::<Result<Vec<_>, _>>().map_err(e)?;
        Ok(v)
    };
    let mut wra = Vec::new();
    let mut rq = d.prepare("select CodeID, WeaponQty, ShooterQty, AutoFireRange, SelfDefenceRange from DataWeaponWRA where ID = ?1 order by CodeID").map_err(e)?;
    for row in rq.query_map([id], |r| Ok(Wra { target: num(r, 0)? as u32, weapon_qty: num(r, 1)? as i32, shooter_qty: num(r, 2)? as i32,
        auto_fire: num(r, 3)? as i32, self_defence: num(r, 4)? as i32 })).map_err(e)? { wra.push(row.map_err(e)?); }
    let dirs = sensor_list(d, "DataWeaponDirectors", id)?;
    for &s in &dirs { directors.insert(s, ()); }
    // Signatures: radar in dBsm, IR detection range in nautical miles (no top aspect: side used).
    let mut gq = d.prepare("select Type, Front, Side, Rear from DataWeaponSignatures where ID = ?1").map_err(e)?;
    let (mut rcs, mut ir) = (None, None);
    for row in gq.query_map([id], |r| Ok((num(r, 0)? as i64, num(r, 1)?, num(r, 2)?, num(r, 3)?))).map_err(e)? {
        let (k, f, s, b) = row.map_err(e)?;
        if k == 5002 && (f != 0.0 || s != 0.0 || b != 0.0) {
            let m2 = |db: f64| storm_core::math::pow(10.0, db / 10.0);
            rcs = Some(Aspects { front: m2(f), side: m2(s), rear: m2(b), top: m2(s) });
        }
        if k == 4001 && (f > 0.0 || s > 0.0 || b > 0.0) { ir = Some(Aspects { front: p(f) * NM, side: p(s) * NM, rear: p(b) * NM, top: p(s) * NM }); }
    }
    Ok(Some(WeaponDetail {
        type_code: v[0] as u32, generation: v[1] as u32, length: p(v[2]), span: p(v[3]), diameter: p(v[4]),
        burnout_time: pos(Some(v[5])), burnout_mass: pos(Some(v[6])), cruise_agl: v[7], cruise_asl: v[8], waypoints: p(v[9]) as u32,
        illumination_time: p(v[10]), cep_land: p(v[11]), cep_surface: p(v[12]),
        pok: [p(v[13]) / 100.0, p(v[14]) / 100.0, p(v[15]) / 100.0, p(v[16]) / 100.0], climb_rate: p(v[17]),
        range: [span(v[18], v[19], NM), span(v[20], v[21], NM), span(v[22], v[23], NM), span(v[24], v[25], NM)],
        launch_speed: span(v[26], v[27], KT), launch_altitude: alt(v[28], v[29], v[30], v[31]),
        target_speed: span(v[32], v[33], KT), target_altitude: alt(v[34], v[35], v[36], v[37]),
        snap_altitude: p(v[38]), can_act_as_sensor: v[39] != 0.0, max_flight_time: p(v[40]), detonation_delay: p(v[41]), torpedo,
        propulsion: db3k_propulsion(d, "DataWeaponPropulsion", id)?, seekers, warheads, codes: codes_of("DataWeaponCodes")?, targets: codes_of("DataWeaponTargets")?,
        wra, directors: dirs.iter().map(|s| format!("db3k:sensor:{s}")).collect(), rcs, ir_detection: ir, kinematics: None,
    }))
}

/// One DB3K record as read from its main table.
pub struct Db3kRow { pub id: i64, pub name: String, pub cat: Option<i64>, pub y0: Option<i64>, pub y1: Option<i64>,
                     pub len: Option<f64>, pub wid: Option<f64>, pub mass: Option<f64>, pub crew: Option<i64> }

fn db3k_record(d: &Connection, t: &Table, r: Db3kRow, iso: &str, sensor_ids: &mut BTreeMap<i64, ()>, weapon_ids: &mut BTreeMap<i64, ()>)
    -> Result<Platform, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let Db3kRow { id, name, cat, y0, y1, len, wid, mass, crew } = r;
    let mass_factor = if matches!(t.domain, Domain::Surface | Domain::Subsurface) { 1000.0 } else { 1.0 };
        let src = db3k(t.name, id);
        // CMO files ground formations (e.g. "Armored Plt (Leopard 2A6M MBT x 4)") as mobile facilities,
        // categories 5001–5005: they become ground groups, not installations.
        let group = t.domain == Domain::Facility && matches!(cat, Some(5001..=5005));
        let mut p = Platform {
            key: format!("db3k:{}:{id}", t.name.trim_start_matches("Data").to_lowercase()),
            name: name.trim().to_string(), domain: if group { Domain::Ground } else { t.domain },
            class: if group { format!("{GROUP_CLASS}{}", cat.unwrap_or(0)) }
                   else if let (Domain::Ground, Some(c)) = (t.domain, ground_class(cat)) { c.to_string() }
                   else { format!("db3k-category-{}", cat.unwrap_or(0)) },
            nations: vec![iso.to_string()],
            in_service: tr(y0.map(|a| (a as u16, y1.unwrap_or(0) as u16)), &src, Confidence::Manufacturer),
            length: tr(pos(len), &src, Confidence::Manufacturer), width: tr(pos(wid), &src, Confidence::Manufacturer),
            height: None, mass: tr(pos(mass).map(|m| m * mass_factor), &src, Confidence::Manufacturer),
            crew: tr(crew.filter(|c| *c > 0).map(|c| c as u32), &src, Confidence::Manufacturer),
            max_speed: None, rcs: None, armour: Armour::default(), sensors: vec![], weapons: vec![], merged_from: vec![],
            db3k_type: None, propulsion: None, fuel: None, signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![],
        };
        // Detailed type (frigate, fighter, SAM site…): every DB3K table but ground units has one.
        if t.domain != Domain::Ground {
            let mut q = d.prepare(&format!("select Type from {} where ID = ?1", t.name)).map_err(e)?;
            p.db3k_type = q.query_row([id], |r| r.get::<_, Option<i64>>(0)).map_err(e)?.filter(|v| *v > 1001).map(|v| v as u32);
        }
        // Signatures by aspect (DB3K, one row per EnumSignatureType): radar in dBsm, converted to m²
        // (the sentinel -10000 of bunkers and buried sites means no return: 0 m²); visual and
        // infrared detection and classification ranges in nautical miles; radiated noise in dB.
        let rows = signature_rows(d, t.signatures, id)?;
        let m2 = |db: f64| if db <= -1000.0 { 0.0 } else { storm_core::math::pow(10.0, db / 10.0) };
        let get = |code: i64| rows.get(&code).copied();
        let map = |a: Option<Aspects>, f: &dyn Fn(f64) -> f64| a.map(|a| Aspects { front: f(a.front), side: f(a.side), rear: f(a.rear), top: f(a.top) });
        if let Some(a) = get(5002) { p.rcs = Some(Traced::new(map(Some(a), &m2).expect("some"), src.clone(), Confidence::Estimated)); }
        let nm = |v: f64| v.max(0.0) * NM;
        let noise = match (get(1001), get(1002), get(1003), get(1004)) { (Some(a), Some(b), Some(c), Some(e)) => Some([a, b, c, e]), _ => None };
        let sig = Signatures {
            rcs_low: map(get(5001), &m2),
            visual_detection: map(get(3001), &nm), visual_classification: map(get(3002), &nm),
            ir_detection: map(get(4001), &nm), ir_classification: map(get(4002), &nm),
            noise, sonar_active: get(2001),
        };
        if sig != Signatures::default() { p.signatures = Some(Traced::new(sig, src.clone(), Confidence::Estimated)); }
        // Maximum speed: best speed over every altitude/depth band and throttle setting of the fitted propulsion.
        if let Some(prop) = t.propulsion {
            let mut q = d.prepare(&format!("select max(pp.Speed) from {prop} p join DataPropulsionPerformance pp on pp.ID = p.ComponentID where p.ID = ?1")).map_err(e)?;
            let kt: Option<f64> = q.query_row([id], |r| r.get(0)).map_err(e)?;
            p.max_speed = tr(pos(kt).map(|v| v * KT), &src, Confidence::Manufacturer);
            let engines = db3k_propulsion(d, prop, id)?;
            if !engines.is_empty() { p.propulsion = Some(Traced::new(engines, src.clone(), Confidence::Manufacturer)); }
        }
        // Groups (CMO formations) keep no fuel: their stores describe a whole formation.
        if !group {
            let tanks = db3k_fuel(d, t.fuel, id)?;
            if !tanks.is_empty() { p.fuel = Some(Traced::new(tanks, src.clone(), Confidence::Manufacturer)); }
        }
        let mut q = d.prepare(&format!("select ComponentID from {} where ID = ?1 order by ComponentNumber", t.sensors)).map_err(e)?;
        for sid in q.query_map([id], |r| r.get::<_, i64>(0)).map_err(e)? {
            let sid = sid.map_err(e)?;
            sensor_ids.insert(sid, ());
            p.sensors.push(format!("db3k:sensor:{sid}"));
            // A sensor group (type 9001: a turret with IR, TV and laser, for instance) brings its members.
            let mut g = d.prepare("select ComponentID from DataSensorSensorGroups where ID = ?1 order by ComponentNumber").map_err(e)?;
            for m in g.query_map([sid], |r| r.get::<_, i64>(0)).map_err(e)? {
                let m = m.map_err(e)?;
                let k = format!("db3k:sensor:{m}");
                if !p.sensors.contains(&k) { sensor_ids.insert(m, ()); p.sensors.push(k); }
            }
        }
        let mut q = d.prepare(&format!("select distinct wr.ComponentID from {} m join DataMountWeapons mw on mw.ID = m.ComponentID
                 join DataWeaponRecord wr on wr.ID = mw.ComponentID where m.ID = ?1 order by 1", t.mounts)).map_err(e)?;
        for wid in q.query_map([id], |r| r.get::<_, i64>(0)).map_err(e)? {
            let wid = wid.map_err(e)?;
            weapon_ids.insert(wid, ());
            p.weapons.push(format!("db3k:weapon:{wid}"));
        }
        // Aircraft: weapons of every loadout (stores carried under the wings) in addition to fixed mounts.
        if t.domain == Domain::Air {
            let mut q = d.prepare("select distinct wr.ComponentID from DataAircraftLoadouts al join DataLoadoutWeapons lw on lw.ID = al.ComponentID
                     join DataWeaponRecord wr on wr.ID = lw.ComponentID where al.ID = ?1 order by 1").map_err(e)?;
            for wid in q.query_map([id], |r| r.get::<_, i64>(0)).map_err(e)? {
                let wid = wid.map_err(e)?;
                let key = format!("db3k:weapon:{wid}");
                if !p.weapons.contains(&key) { weapon_ids.insert(wid, ()); p.weapons.push(key); }
            }
        }
        // Format 7: mounts with their arcs, magazines, loadouts; weapons held only in reserve or in a magazine are listed too.
        let arms = db3k_armament(d, t, id, sensor_ids, weapon_ids, &mut BTreeMap::new())?;
        let held = arms.mounts.iter().flat_map(|m| m.weapons.iter().chain(m.reserve_weapons.iter()))
            .chain(arms.magazines.iter().flat_map(|g| g.weapons.iter())).map(|l| l.weapon.clone()).collect::<Vec<_>>();
        for k in held { if !p.weapons.contains(&k) { p.weapons.push(k); } }
        if arms != Armament::default() { p.arms = Some(Traced::new(arms, src.clone(), Confidence::Manufacturer)); }
        p.protection = db3k_protection(d, t, id)?.map(|x| Traced::new(x, src.clone(), Confidence::Estimated));
    Ok(p)
}

/// DB3K ground unit by ID, whatever its operator: used to enrich a WinSPMBT record of the
/// same equipment when DB3K files it under a nation outside the theatre.
pub fn db3k_ground(d: &Connection, facility: bool, id: i64, sensor_ids: &mut BTreeMap<i64, ()>, weapon_ids: &mut BTreeMap<i64, ()>) -> Result<Option<Platform>, String> {
    let t = &TABLES[if facility { 4 } else { 3 }];
    let e = |x: rusqlite::Error| x.to_string();
    let mut st = d.prepare(&format!("select ID, Name, Category, YearCommissioned, YearDecommissioned, Length, {}, {}, Crew from {} where ID = ?1", t.width, t.mass, t.name)).map_err(e)?;
    let row = st.query_row([id], |r| Ok(Db3kRow { id: r.get(0)?, name: r.get(1)?, cat: r.get(2)?, y0: r.get(3)?, y1: r.get(4)?,
        len: r.get(5)?, wid: r.get(6)?, mass: r.get(7)?, crew: r.get(8)? }));
    match row { Ok(r) => db3k_record(d, t, r, "", sensor_ids, weapon_ids).map(Some), Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None), Err(x) => Err(e(x)) }
}

/// One WinSPMBT unit as read from `v_units_physical`.
pub struct SpRow { slot: i64, name: String, class: String, y0: i64, y1: i64, crew: Option<i64>, kmh: Option<f64>,
                   kmh_conf: Option<String>, ke: [f64; 7], ce: [f64; 7], era: Option<String>, kit: GroundKit }

fn spmbt_rows(s: &Connection, filter: &str, params: (i64, i64)) -> Result<Vec<SpRow>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut st = s.prepare(&format!("select unit_slot, name, class_name, start_year, end_year, crew, speed_road_kmh, speed_confidence,
            rha_ke_hf_mm, rha_ke_hs_mm, rha_ke_hr_mm, rha_ke_tf_mm, rha_ke_ts_mm, rha_ke_tr_mm, rha_ke_top_mm,
            rha_ce_hf_mm, rha_ce_hs_mm, rha_ce_hr_mm, rha_ce_tf_mm, rha_ce_ts_mm, rha_ce_tr_mm, rha_ce_top_mm, era_type,
            era_hf, era_hs, era_hr, era_tf, era_ts, era_tr, era_top,
            vision_grade, rangefinder_type, fire_control_grade, stabiliser_grade, countermeasures, smoke_dischargers, signature_class, amphibious
         from v_units_physical where {filter} order by unit_slot")).map_err(e)?;
    let rows = st.query_map(params, |r| {
        let mut ke = [0f64; 7];
        let mut ce = [0f64; 7];
        let mut era = [0u8; 7];
        for i in 0..7 {
            ke[i] = r.get::<_, Option<f64>>(8 + i)?.unwrap_or(0.0);
            ce[i] = r.get::<_, Option<f64>>(15 + i)?.unwrap_or(0.0);
            era[i] = r.get::<_, Option<i64>>(23 + i)?.unwrap_or(0).clamp(0, 255) as u8;
        }
        let era_type: Option<String> = r.get(22)?;
        let n = |i: usize| -> rusqlite::Result<u32> { Ok(r.get::<_, Option<i64>>(i)?.unwrap_or(0).max(0) as u32) };
        let rf: Option<String> = r.get(31)?;
        let cm: Option<String> = r.get(34)?;
        let kit = GroundKit {
            era_kind: match era_type.as_deref() { Some("ERA") => Some(EraKind::Light), Some("heavy ERA (anti-KE)") => Some(EraKind::Heavy), _ => None },
            era,
            aps: cm.as_deref().and_then(|c| {
                let shots = c.rsplit('x').next().and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(1);
                if c.starts_with("APS") { Some(Aps { kind: ApsKind::Hard, shots }) } else if c.starts_with("VIRSS") { Some(Aps { kind: ApsKind::Soft, shots }) } else { None }
            }),
            smoke: n(35)?,
            rangefinder: match rf.as_deref() { Some("laser") => Rangefinder::Laser, Some("optical / ranging MG") => Rangefinder::Optical,
                                               Some("simple sight") => Rangefinder::Simple, _ => Rangefinder::None },
            vision: n(30)?, fire_control: n(32)?, stabiliser: n(33)?, size: n(36)?.min(255) as u8,
            amphibious: r.get::<_, Option<i64>>(37)?.unwrap_or(0) != 0, ammo: vec![],
        };
        Ok(SpRow { slot: r.get(0)?, name: r.get(1)?, class: r.get(2)?, y0: r.get(3)?, y1: r.get(4)?, crew: r.get(5)?, kmh: r.get(6)?,
                   kmh_conf: r.get(7)?, ke, ce, era: era_type, kit })
    }).map_err(e)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(e)
}

/// Add a WinSPMBT unit for nation `iso`; the same equipment in several nations is one platform with several operators.
fn add_spmbt(platforms: &mut Vec<Platform>, by_name: &mut BTreeMap<String, usize>, slots: &mut BTreeMap<(u16, u16), String>, nid: u16, r: SpRow, iso: &str) {
    let name = r.name.trim().to_string();
    if let Some(&i) = by_name.get(&name) {
        slots.insert((nid, r.slot as u16), platforms[i].key.clone());
        if !platforms[i].nations.iter().any(|n| n == iso) { platforms[i].nations.push(iso.to_string()); }
        return;
    }
    let src = Source::Spmbt { nation: nid, slot: r.slot as u16 };
    // Speed calibrated on DB3K (study E7): "high"/"medium"/"estimated" are usable estimates, anything else is a placeholder.
    let conf_speed = match r.kmh_conf.as_deref() { Some("high" | "medium" | "estimated") => Confidence::Estimated, _ => Confidence::Placeholder };
    let mut armour = Armour::default();
    for (i, f) in FACES.iter().enumerate() {
        armour.kinetic.insert(*f, Traced::new(r.ke[i] / 1000.0, src.clone(), Confidence::Estimated));
        armour.shaped.insert(*f, Traced::new(r.ce[i] / 1000.0, src.clone(), Confidence::Estimated));
    }
    armour.era = tr(r.era.filter(|x| !x.is_empty() && x != "none"), &src, Confidence::Estimated);
    platforms.push(Platform {
        key: format!("spmbt:{nid}:{}", r.slot), name: name.clone(), domain: Domain::Ground, class: r.class,
        nations: vec![iso.to_string()],
        // WinSPMBT stops every service date at its 2025 horizon: 2025 or later means still in service (0).
        in_service: Some(Traced::new((r.y0 as u16, if r.y1 >= 2025 { 0 } else { r.y1 as u16 }), src.clone(), Confidence::Estimated)),
        length: None, width: None, height: None, mass: None,
        crew: tr(r.crew.filter(|c| *c > 0).map(|c| c as u32), &src, Confidence::Estimated),
        max_speed: tr(pos(r.kmh).map(|v| v / 3.6), &src, conf_speed),
        rcs: None, armour, sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: None, propulsion: None, fuel: None,
        signatures: None, running_gear: None, arms: None, protection: None,
        ground: Some(Traced::new(r.kit, src.clone(), Confidence::Estimated)), comms: vec![],
    });
    slots.insert((nid, r.slot as u16), format!("spmbt:{nid}:{}", r.slot));
    by_name.insert(name, platforms.len() - 1);
}

/// Air defence classes keep their DB3K armament (radars, missiles, fire control of lot P5).
const AIR_DEFENCE: [&str; 3] = ["SP SAM", "Area SAM", "SP Flak"];

/// WinSPMBT origin (nation, slot) of a platform, from its key or a record merged into it.
fn spmbt_origin(p: &Platform) -> Option<(i64, i64)> {
    let origin = std::iter::once(&p.key).chain(p.merged_from.iter()).find(|k| k.starts_with("spmbt:"))?;
    let mut it = origin.split(':').skip(1).map(|v| v.parse::<i64>());
    match (it.next(), it.next()) { (Some(Ok(n)), Some(Ok(s))) => Some((n, s)), _ => None }
}

/// Decision 1a of lot P6: ground vehicles with a WinSPMBT record fight with the WinSPMBT armament
/// (weapon by weapon, rounds by type); DB3K mounts are kept only for air defence and for vehicles
/// without a WinSPMBT record. Returns a French summary for the report.
fn spmbt_arms(s: &Connection, platforms: &mut [Platform], weapons: &mut Vec<Weapon>) -> Result<String, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut uw = s.prepare("select mount, weapon_slot, he_rounds, ap_rounds, heat_rounds, sabot_rounds from unit_weapons
                            where nation_id = ?1 and unit_slot = ?2 and weapon_slot > 0 order by mount").map_err(e)?;
    let mut wp = s.prepare("select name, storm_category, range_m, sabot_pen_muzzle_mm, ap_pen_muzzle_mm, heat_pen_mm, class_name, warhead_size
                            from v_weapons_physical where nation_id = ?1 and weapon_slot = ?2").map_err(e)?;
    let mut known: BTreeMap<String, ()> = weapons.iter().map(|w| (w.key.clone(), ())).collect();
    let (mut n_platforms, mut n_new, mut n_replaced, mut n_rounds) = (0, 0, 0, 0u64);
    for p in platforms.iter_mut().filter(|p| p.domain == Domain::Ground) {
        let Some((nid, slot)) = spmbt_origin(p) else { continue };
        let air_defence = AIR_DEFENCE.contains(&p.class.as_str());
        if air_defence && !p.weapons.is_empty() { continue; }
        let rows: Vec<(i64, i64, i64, i64, i64, i64)> = uw.query_map([nid, slot], |r| Ok((r.get(0)?, r.get(1)?,
            r.get::<_, Option<i64>>(2)?.unwrap_or(0), r.get::<_, Option<i64>>(3)?.unwrap_or(0),
            r.get::<_, Option<i64>>(4)?.unwrap_or(0), r.get::<_, Option<i64>>(5)?.unwrap_or(0))))
            .map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        if rows.is_empty() { continue; }
        if !p.weapons.is_empty() { n_replaced += 1; }
        p.weapons.retain(|k| !k.starts_with("db3k:weapon:"));
        p.arms = None;
        let mut ammo = Vec::new();
        for (mount, ws, he, ap, heat, sabot) in rows {
            let key = format!("spmbt-weapon:{nid}:{ws}");
            if !known.contains_key(&key) {
                let Ok((name, cat, range, sabot_pen, ap_pen, heat_pen, class, warhead)) = wp.query_row([nid, ws], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<f64>>(2)?, r.get::<_, Option<f64>>(3)?, r.get::<_, Option<f64>>(4)?, r.get::<_, Option<f64>>(5)?,
                    r.get::<_, Option<String>>(6)?, r.get::<_, Option<i64>>(7)?))) else { continue };
                let src = Source::Spmbt { nation: nid as u16, slot: ws as u16 };
                let cat = cat.unwrap_or_else(|| "unknown".into());
                let air = matches!(cat.as_str(), "aaa" | "sam" | "autocannon_aa");
                let ke = pos(sabot_pen).or(pos(ap_pen)).map(|mm| mm / 1000.0);
                let gw = GroundWeapon { kinetic_range: 0.0, tandem: false, top_attack: false, anti_era: false,
                    class: class.unwrap_or_default(), warhead: warhead.unwrap_or(0).max(0) as u32 };
                weapons.push(Weapon { key: key.clone(), name: name.trim().into(), kind: format!("spmbt-{cat}"),
                    range_air_max: if air { tr(pos(range), &src, Confidence::Estimated) } else { None },
                    range_surface_max: None,
                    range_land_max: tr(pos(range), &src, Confidence::Estimated),
                    mass: None,
                    penetration_kinetic: tr(ke, &src, Confidence::Estimated),
                    penetration_shaped: tr(pos(heat_pen).map(|mm| mm / 1000.0), &src, Confidence::Estimated), detail: None, published: None,
                    ground: Some(Traced::new(gw, src.clone(), Confidence::Estimated)), comms: vec![] });
                known.insert(key.clone(), ());
                n_new += 1;
            }
            if !p.weapons.contains(&key) { p.weapons.push(key.clone()); }
            let c = |v: i64| v.max(0) as u32;
            n_rounds += (c(he) + c(ap) + c(heat) + c(sabot)) as u64;
            ammo.push(GroundAmmo { mount: mount.max(0) as u32, weapon: key, he: c(he), ap: c(ap), heat: c(heat), sabot: c(sabot) });
        }
        if let Some(g) = p.ground.as_mut() { g.value.ammo = ammo; }
        n_platforms += 1;
    }
    Ok(format!("\n## Armement WinSPMBT (P6.1, décision 1a)\n\n{n_platforms} véhicules terrestres d'origine WinSPMBT reçoivent leur armement WinSPMBT, arme par arme avec leur dotation ({n_rounds} coups au total). {n_replaced} d'entre eux portaient des montures DB3K, remplacées ; la défense sol-air garde ses montures DB3K. {n_new} armes WinSPMBT : portée, pénétration cinétique en bouche et charge creuse, « estimated ».\n"))
}

/// A formation member as read: unit slot, sub-formation slot, unit name, unit class.
type MemberRow = (Option<i64>, Option<i64>, Option<String>, Option<String>);

/// WinSPMBT formations of the theatre nations in service at the base year (decision 5 of lot P6),
/// members resolved to base platforms; elements not simulated (infantry…) kept by name.
fn spmbt_formations(s: &Connection, platforms: &[Platform], slots: &BTreeMap<(u16, u16), String>, defaults_path: &Path) -> Result<(Vec<Formation>, String), String> {
    let e = |x: rusqlite::Error| x.to_string();
    // Standard vehicles by nation and family (data/formations.toml).
    #[derive(serde::Deserialize)]
    struct Defaults { #[serde(default)] default: Vec<Default1> }
    #[derive(serde::Deserialize)]
    struct Default1 { nation: String, tank: String, ifv: String, apc: String }
    let mut std_of: BTreeMap<(String, u8), String> = BTreeMap::new();
    if defaults_path.exists() {
        let d: Defaults = toml::from_str(&std::fs::read_to_string(defaults_path).map_err(|x| x.to_string())?).map_err(|x| format!("formations.toml: {x}"))?;
        for x in d.default {
            for (fam, name) in [(1u8, &x.tank), (2, &x.ifv), (7, &x.apc)] {
                let p = platforms.iter().find(|p| p.domain == Domain::Ground && p.name == *name && p.nations.contains(&x.nation))
                    .ok_or_else(|| format!("formations.toml: no {} vehicle named {name:?}", x.nation))?;
                std_of.insert((x.nation.clone(), fam), p.key.clone());
            }
        }
    }
    // Platform key after merges: a WinSPMBT key may now live in another record's merged_from.
    let mut final_key: BTreeMap<String, String> = BTreeMap::new();
    for p in platforms {
        final_key.insert(p.key.clone(), p.key.clone());
        for m in &p.merged_from { final_key.entry(m.clone()).or_insert_with(|| p.key.clone()); }
    }
    let mut fs = s.prepare("select formation_slot, name, form_type, from_year, from_month, to_year, to_month from formations
                            where nation_id = ?1 and from_year + 1900 <= ?2 and (to_year >= 125 or to_year + 1900 >= ?2) order by formation_slot").map_err(e)?;
    let mut ms = s.prepare("select m.member_unit_slot, m.member_formation_slot, u.name, c.name from formation_members m
                            left join units u on u.nation_id = m.nation_id and u.unit_slot = m.member_unit_slot
                            left join unit_classes c on c.class_id = u.class_id
                            where m.nation_id = ?1 and m.formation_slot = ?2 order by m.position").map_err(e)?;
    // WinSPMBT formations name a template vehicle per slot (often an old one: the player picks the
    // equipment of the date). A template out of service at the base year is replaced by the most
    // recent vehicle of the same class in service with that nation.
    let standard_of = |iso: &str, class: &str| -> Option<String> {
        let c = class.to_lowercase();
        if ["infantry", "squad", "section", "team", "crew"].iter().any(|w| c.contains(w)) { return None; }
        let f = if c.contains("tank") || c.contains("mbt") { 1 } else if (c.contains("ifv") && !c.contains("mrv")) || c.contains("apc (track)") || c == "heavy apc" || c.contains("gun apc (tracked)") { 2 }
            else if c.contains("apc") || c.contains("mrv") { 7 } else { 0 };
        std_of.get(&(iso.to_string(), f)).cloned()
    };
    let current = |iso: &str, class: &str| -> Option<String> {
        let pick = |ok: &dyn Fn(&str) -> bool| platforms.iter().filter(|p| p.domain == Domain::Ground && ok(&p.class) && p.nations.iter().any(|n| n == iso))
            .filter_map(|p| p.in_service.as_ref().map(|t| (t.value, p)))
            .filter(|((y0, y1), _)| *y0 <= YEAR && (*y1 == 0 || *y1 >= YEAR))
            .max_by(|a, b| a.0.0.cmp(&b.0.0).then(b.1.key.cmp(&a.1.key)))
            .map(|(_, p)| p.key.clone());
        // Infantry, crews and towed weapons are not vehicles: no substitute.
        let lc = class.to_lowercase();
        if ["infantry", "squad", "section", "team", "crew", "sniper", "hq", "towed", "mortar", "mg unit", "sam unit"].iter().any(|w| lc.contains(w)) && !lc.contains("sp ") { return None; }
        // Main battle tanks, tracked carriers and wheeled carriers: the nation's standard vehicle
        // (data/formations.toml); other families: the most recent vehicle of the family.
        let family = |c: &str| -> u8 {
            let c = c.to_lowercase();
            if c.contains("tank") || c.contains("mbt") { 1 } else if c.contains("ifv") && !c.contains("mrv") || c.contains("apc (track)") || c == "heavy apc" || c.contains("gun apc (tracked)") { 2 }
            else if c.contains("apc") || c.contains("mrv") { 7 } else if c.contains("sam") || c.contains("flak") { 3 }
            else if c.contains("atgm") { 4 } else if c.contains("artillery") || c.contains("howitzer") || c.contains("rocket") { 5 }
            else if c.contains("scout") || c.contains("armoured car") { 6 } else { 0 }
        };
        let f = family(class);
        if let Some(k) = std_of.get(&(iso.to_string(), f)) { return Some(k.clone()); }
        pick(&|c| c == class).or_else(|| (f != 0).then(|| pick(&|c| family(c) == f && !c.contains("Airborne") && !c.contains("Amphib"))).flatten())
    };
    let mut out = Vec::new();
    let (mut n_veh, mut n_other, mut n_sub) = (0, 0, 0);
    for (iso, _, spmbt) in NATIONS {
        let Some(nid) = spmbt else { continue };
        let rows: Vec<(i64, String, i64, i64, i64, i64, i64)> = fs.query_map((nid as i64, YEAR as i64), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?,
            r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        let live: BTreeMap<i64, ()> = rows.iter().map(|r| (r.0, ())).collect();
        for (slot, name, kind, fy, fm, ty, tm) in rows {
            let kind = match kind { 0 => FormationKind::Section, 1 => FormationKind::Platoon, 2 => FormationKind::Company,
                                    3 => FormationKind::CombatGroup, 4 => FormationKind::Naval, _ => FormationKind::BattalionHq };
            let mut members = Vec::new();
            let mrows: Vec<MemberRow> = ms.query_map([nid as i64, slot], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
                .map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
            for (u, f, uname, uclass) in mrows {
                if let Some(f) = f.filter(|f| *f > 0) {
                    if live.contains_key(&f) { members.push(Member::Formation(format!("spmbt-formation:{nid}:{f}"))); }
                } else if let Some(u) = u.filter(|u| *u > 0) {
                    // The template of a slot is only an example of its class: tanks and carriers take
                    // the nation's standard vehicle, other slots keep a template still in service.
                    let direct = slots.get(&(nid, u as u16)).and_then(|k| final_key.get(k)).cloned();
                    let standard = uclass.as_deref().and_then(|c| standard_of(iso, c));
                    let sub = || uclass.as_deref().and_then(|c| current(iso, c));
                    let chosen = if standard.is_some() && standard != direct { n_sub += 1; standard }
                        else { direct.or_else(|| { let s = sub(); if s.is_some() { n_sub += 1; } s }) };
                    match chosen {
                        Some(k) => { members.push(Member::Platform(k)); n_veh += 1; }
                        None => { members.push(Member::Other(uname.unwrap_or_default().trim().to_string())); n_other += 1; }
                    }
                }
            }
            let to_y = ty as u16 + 1900;
            out.push(Formation { key: format!("spmbt-formation:{nid}:{slot}"), name: name.trim().into(), nation: iso.to_string(), kind,
                from: (fy as u16 + 1900, fm.clamp(0, 12) as u8), to: (if to_y >= 2025 { 0 } else { to_y }, tm.clamp(0, 12) as u8), members });
        }
    }
    let n = out.len();
    Ok((out, format!("\n## Formations WinSPMBT (P6.1, décision 5)\n\n{n} formations des nations du théâtre en service en {YEAR}. Membres : {n_veh} véhicules de la base, dont {n_sub} remplacés : le véhicule modèle de WinSPMBT n'est qu'un exemple de sa classe ; chars et transports prennent le véhicule standard du pays (data/formations.toml), les autres un véhicule de la même famille en service ; {n_other} éléments non simulés en P6 (infanterie, pièces tractées…), gardés par leur nom.\n")))
}

pub fn build(db3k_path: &Path, spmbt_path: &Path, xref_path: &Path, corrections_path: &Path, out: &Path) -> Result<(), String> {
    let d = ro(db3k_path)?;
    let s = ro(spmbt_path)?;
    let mut platforms: Vec<Platform> = Vec::new();
    let mut sensor_ids: BTreeMap<i64, ()> = BTreeMap::new();
    let mut weapon_ids: BTreeMap<i64, ()> = BTreeMap::new();
    let e = |x: rusqlite::Error| x.to_string();

    // --- DB3K / CWDB-type platforms -------------------------------------------------------
    for t in &TABLES {
        for (iso, op, _) in NATIONS {
            let sql = format!("select ID, Name, Category, YearCommissioned, YearDecommissioned, Length, {w}, {m}, Crew from {n}
                 where OperatorCountry = ?1 and YearCommissioned <= ?2 and (YearDecommissioned = 0 or YearDecommissioned is null or YearDecommissioned >= ?2)
                 order by ID", w = t.width, m = t.mass, n = t.name);
            let mut st = d.prepare(&sql).map_err(e)?;
            let rows = st.query_map((op, YEAR), |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i64>>(2)?,
                r.get::<_, Option<i64>>(3)?, r.get::<_, Option<i64>>(4)?, r.get::<_, Option<f64>>(5)?, r.get::<_, Option<f64>>(6)?,
                r.get::<_, Option<f64>>(7)?, r.get::<_, Option<i64>>(8)?))).map_err(e)?;
            let mut rows: Vec<_> = rows.collect::<Result<Vec<_>, _>>().map_err(e)?;
            // Nations added in lot P6: DB3K keeps one record per refit with no end date; only the latest
            // record of each name is kept (latest commissioning year, then highest ID).
            if LATEST_ONLY.contains(&iso) {
                let mut best: BTreeMap<String, (i64, i64)> = BTreeMap::new();
                for r in &rows {
                    let k = (r.3.unwrap_or(0), r.0);
                    let b = best.entry(r.1.trim().to_lowercase()).or_insert(k);
                    if k > *b { *b = k; }
                }
                rows.retain(|r| best.get(&r.1.trim().to_lowercase()).map(|b| b.1) == Some(r.0));
            }
            for row in rows {
                let (id, name, cat, y0, y1, len, wid, mass, crew) = row;
                let p = db3k_record(&d, t, Db3kRow { id, name, cat, y0, y1, len, wid, mass, crew }, iso, &mut sensor_ids, &mut weapon_ids)?;
                platforms.push(p);
            }
        }
    }

    // --- WinSPMBT ground vehicles (converted values, view v_units_physical) ------------------
    let corrections = crate::merge::Corrections::load(corrections_path)?;
    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    let mut slots: BTreeMap<(u16, u16), String> = BTreeMap::new();
    for (iso, _, spmbt) in NATIONS {
        let Some(nid) = spmbt else { continue };
        for r in spmbt_rows(&s, "nation_id = ?1 and start_year <= ?2 and end_year >= 2023", (nid as i64, YEAR as i64))? {
            if !GROUND_CLASSES.contains(&r.class.as_str()) { continue; }
            add_spmbt(&mut platforms, &mut by_name, &mut slots, nid, r, iso);
        }
    }
    // Equipment of nations absent from WinSPMBT (Baltic states), attached by hand to the record of
    // another nation (data/corrections.toml, [[attach]]).
    let mut attached = Vec::new();
    for a in &corrections.attach {
        let mut it = a.spmbt.split(':').map(|v| v.parse::<u16>());
        let (Some(Ok(nid)), Some(Ok(slot))) = (it.next(), it.next()) else { return Err(format!("corrections.toml: bad spmbt key {}", a.spmbt)); };
        let Some(r) = spmbt_rows(&s, "nation_id = ?1 and unit_slot = ?2", (nid as i64, slot as i64))?.pop()
            else { return Err(format!("corrections.toml: no WinSPMBT unit {}", a.spmbt)); };
        attached.push(format!("| {} | {} | {} | {} |", a.nation, r.name.trim(), a.spmbt, a.reason));
        add_spmbt(&mut platforms, &mut by_name, &mut slots, nid, r, &a.nation);
    }

    // --- Merge WinSPMBT records into their DB3K counterparts (task P0.5) ---------------------
    let pairs = crate::merge::pairs(&ro(xref_path)?, &platforms, &corrections)?;
    let mut merge_log = format!("\n## Rattachements manuels (pays absents de WinSPMBT)\n\n{} matériels rattachés.\n\n| Pays | Fiche WinSPMBT | Clé | Justification |\n|---|---|---|---|\n{}\n", attached.len(), attached.join("\n"));
    merge_log += &crate::merge::apply(&mut platforms, &pairs);
    // WinSPMBT records left alone: enrich from the DB3K record of the same equipment filed under another nation.
    let mut enriched = Vec::new();
    for (s_key, facility, id) in crate::merge::enrichment(&ro(xref_path)?, &platforms, &corrections)? {
        let Some(other) = db3k_ground(&d, facility, id, &mut sensor_ids, &mut weapon_ids)? else { continue };
        if let Some(p) = platforms.iter_mut().find(|p| p.key == s_key) {
            enriched.push(format!("| {} | {} | {} | {} |", p.name, other.name, other.key, if facility { "capteurs, armes" } else { "toutes valeurs" }));
            crate::merge::enrich(p, other, facility);
        }
    }
    merge_log += &format!("\n## Enrichissement par DB3K (fiches d'autres pays)\n\n{} fiches WinSPMBT complétées par la fiche DB3K du même matériel, quel que soit le pays qui l'emploie dans DB3K. Fiche véhicule : dimensions, masse, vitesse, SER, capteurs, armes. Groupement (section CMO) : capteurs et armes seulement. Dates et pays restent ceux de WinSPMBT.\n\n| WinSPMBT | DB3K | Clé DB3K | Apport |\n|---|---|---|---|\n{}\n", enriched.len(), enriched.join("\n"));

    // --- Platforms entered by hand (recent drones, task P0.8): data/plateformes.toml ------------
    let (manual, log) = crate::recal::Manual::load(&corrections_path.with_file_name("plateformes.toml"))?.platforms(&platforms)?;
    platforms.extend(manual);
    merge_log += &log;

    // --- Class templates for the fields still empty (task P0.6) ------------------------------
    merge_log += &crate::templates::apply(&mut platforms);
    merge_log += &crate::templates::ground_propulsion(&mut platforms);
    merge_log += &running_gear(&s, &mut platforms)?;

    // --- Manual re-calibration (task P0.7): data/recalage.toml next to corrections.toml -------
    let recal_path = corrections_path.with_file_name("recalage.toml");
    merge_log += &crate::recal::apply(&mut platforms, &crate::recal::Recal::load(&recal_path)?)?;

    // --- Communication means (format 9, lot P7.1): the platform's own, then those of its mounts;
    // for a WinSPMBT vehicle merged with or enriched by DB3K, those of the DB3K record(s). ---------
    let mut comm_ids: BTreeMap<i64, ()> = BTreeMap::new();
    for p in platforms.iter_mut() {
        let mut fits = Vec::new();
        for k in std::iter::once(&p.key).chain(p.merged_from.iter()) {
            let mut it = k.split(':');
            let (Some("db3k"), Some(kind), Some(Ok(id))) = (it.next(), it.next(), it.next().map(|v| v.parse::<i64>())) else { continue };
            let Some(t) = TABLES.iter().find(|t| t.name.trim_start_matches("Data").to_lowercase() == kind) else { continue };
            for f in crate::comms::fits(&d, &format!("{}Comms", t.name), id, &mut comm_ids)? {
                if !fits.iter().any(|x: &storm_data::CommFit| x.comm == f.comm) { fits.push(f); }
            }
            crate::comms::mount_fits(&d, t.mounts, id, &mut comm_ids, &mut fits)?;
        }
        p.comms = fits;
    }

    // --- Weapons referenced by the platforms (format 7: full record; seekers join the sensors) ---
    let mut weapons = Vec::new();
    {
        let mut st = d.prepare("select Name, Type, AirRangeMax, SurfaceRangeMax, LandRangeMax, Weight from DataWeapon where ID = ?1").map_err(e)?;
        // Weapons released by another weapon's warhead (terminal stages) are added as they are found.
        let mut todo: std::collections::BTreeSet<i64> = weapon_ids.keys().copied().collect();
        let mut done = std::collections::BTreeSet::new();
        while let Some(id) = todo.pop_first() {
            if !done.insert(id) { continue; }
            if let Ok((name, kind, ra, rs, rl, w)) = st.query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<f64>>(2)?, r.get::<_, Option<f64>>(3)?, r.get::<_, Option<f64>>(4)?, r.get::<_, Option<f64>>(5)?))) {
                let src = db3k("DataWeapon", id);
                let detail = db3k_weapon_detail(&d, id, &mut sensor_ids, &mut BTreeMap::new())?;
                let links = crate::comms::weapon_links(&d, id, &mut comm_ids)?;
                for k in detail.iter().flat_map(|x| x.warheads.iter()).filter_map(|h| h.payload.as_deref()) {
                    if let Some(Ok(n)) = k.strip_prefix("db3k:weapon:").map(|v| v.parse::<i64>()) && !done.contains(&n) { todo.insert(n); }
                }
                weapons.push(Weapon { key: format!("db3k:weapon:{id}"), name: name.trim().into(), kind: format!("db3k-type-{}", kind.unwrap_or(0)),
                    range_air_max: tr(pos(ra).map(|v| v * NM), &src, Confidence::Estimated),
                    range_surface_max: tr(pos(rs).map(|v| v * NM), &src, Confidence::Estimated),
                    range_land_max: tr(pos(rl).map(|v| v * NM), &src, Confidence::Estimated),
                    mass: tr(pos(w), &src, Confidence::Manufacturer), penetration_kinetic: None, penetration_shaped: None,
                    detail: detail.map(|x| Traced::new(x, src.clone(), Confidence::Estimated)), published: None, ground: None, comms: links });
            }
        }
        weapons.sort_by_key(|w| w.key.rsplit(':').next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0));
    }
    merge_log += &crate::armes::apply(&mut weapons, &corrections_path.with_file_name("armes.toml"))?;

    // --- Sensors referenced by the platforms and the weapons ---------------------------------
    let mut sensors = Vec::new();
    {
        let mut st = d.prepare("select Name, Type, RangeMax, RadarPeakPower, FrequencyLower, FrequencyUpper from DataSensor where ID = ?1").map_err(e)?;
        for &id in sensor_ids.keys() {
            if let Ok((name, kind, rmax, pp, fl, fu)) = st.query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<f64>>(2)?, r.get::<_, Option<f64>>(3)?, r.get::<_, Option<f64>>(4)?, r.get::<_, Option<f64>>(5)?))) {
                let src = db3k("DataSensor", id);
                sensors.push(Sensor { key: format!("db3k:sensor:{id}"), name: name.trim().into(), kind: format!("db3k-type-{}", kind.unwrap_or(0)),
                    range_max: tr(pos(rmax).map(|v| v * NM), &src, Confidence::Estimated),
                    peak_power: tr(pos(pp), &src, Confidence::Estimated),
                    frequency: match (pos(fl), pos(fu)) { (Some(a), Some(b)) => Some(Traced::new((a, b), src.clone(), Confidence::Estimated)), _ => None },
                    detail: sensor_detail(&d, id)?.map(|x| Traced::new(x, src.clone(), Confidence::Estimated)), reference_range: None });
            }
        }
    }
    // Directors: DB3K lists every sensor able to guide a weapon or a mount, on any platform of
    // the world; keep those present in the theatre.
    {
        let known: std::collections::BTreeSet<&str> = sensors.iter().map(|x| x.key.as_str()).collect();
        for w in weapons.iter_mut() { if let Some(x) = w.detail.as_mut() { x.value.directors.retain(|k| known.contains(k.as_str())); } }
        for p in platforms.iter_mut() { if let Some(a) = p.arms.as_mut() { for m in a.value.mounts.iter_mut() { m.directors.retain(|k| known.contains(k.as_str())); } } }
    }
    merge_log += &crate::recal::radars(&mut sensors, &corrections_path.with_file_name("radars.toml"))?;
    merge_log += &sensor_coverage(&sensors, &platforms);
    // --- WinSPMBT armament of ground vehicles (P6.1, decision 1a) and formations (decision 5) --
    merge_log += &spmbt_arms(&s, &mut platforms, &mut weapons)?;
    merge_log += &crate::recal::Blindage::load(&corrections_path.with_file_name("blindage.toml"))?.apply(&mut platforms, &mut weapons)?;
    let (formations, log) = spmbt_formations(&s, &platforms, &slots, &corrections_path.with_file_name("formations.toml"))?;
    merge_log += &log;
    merge_log += &weapon_coverage(&weapons, &platforms);
    merge_log += &crate::kinematics::calibrate_all(&mut weapons, &platforms);

    let templates = crate::comms::Templates::load(&corrections_path.with_file_name("liaisons.toml"))?;
    templates.db3k_ids(&mut comm_ids);
    let mut comms = crate::comms::load(&d, &comm_ids)?;
    merge_log += &templates.apply(&mut platforms, &mut comms, GROUP_CLASS)?;
    merge_log += &crate::comms::coverage(&comms, &platforms, &weapons);
    let base = Base { format: BASE_FORMAT, theatre: "Baltic / Kaliningrad".into(), year: YEAR, platforms, sensors, weapons, formations, comms };
    std::fs::create_dir_all(out).map_err(|x| x.to_string())?;
    let bin = out.join("storm-base-p0.bin");
    std::fs::write(&bin, base.to_bytes()).map_err(|x| x.to_string())?;
    let mut rep = crate::report::markdown(&base);
    let (n_out, checks) = crate::export::checks(&base);
    rep += &checks;
    rep += &merge_log;
    crate::export::sqlite(&base, &out.join("storm-base-p0.db3"))?;
    std::fs::write(out.join("rapport-base-p0.md"), &rep).map_err(|x| x.to_string())?;
    println!("{rep}");
    println!("written: {} (+ storm-base-p0.db3); {n_out} values out of physical bounds", bin.display());
    Ok(())
}

/// Report section: what the weapon records and platform mounts cover (format 7, lot P5.1).
fn weapon_coverage(weapons: &[Weapon], platforms: &[Platform]) -> String {
    let family = |c: u32| match c {
        2001 => "arme guidée", 2002 => "roquette", 2003 => "bombe", 2004 => "canon", 2005..=2007 => "leurre", 2012 => "projectile guidé",
        4001 => "torpille", 4002 | 4012 => "grenade ASM", 4003 => "bouée", 4004..=4011 => "mine", 3001..=3004 => "nacelle, réservoir", _ => "autre",
    };
    let mut rows: BTreeMap<&str, [usize; 6]> = BTreeMap::new();
    let mut no_detail = 0;
    for w in weapons {
        let Some(x) = w.detail.as_ref().map(|d| &d.value) else { no_detail += 1; continue };
        let r = rows.entry(family(x.type_code)).or_default();
        r[0] += 1;
        if x.propulsion.iter().any(|e| !e.performance.is_empty()) { r[1] += 1; }
        if !x.seekers.is_empty() { r[2] += 1; }
        if !x.warheads.is_empty() { r[3] += 1; }
        if x.burnout_time.is_some() { r[4] += 1; }
        if x.rcs.is_some() { r[5] += 1; }
    }
    let lines: Vec<String> = rows.iter().map(|(f, r)| format!("| {f} | {} | {} | {} | {} | {} | {} |", r[0], r[1], r[2], r[3], r[4], r[5])).collect();
    let by_domain = |d: Domain| {
        let ps: Vec<&Platform> = platforms.iter().filter(|p| p.domain == d).collect();
        let armed = ps.iter().filter(|p| p.arms.as_ref().is_some_and(|a| !a.value.mounts.is_empty() || !a.value.loadouts.is_empty())).count();
        let prot = ps.iter().filter(|p| p.protection.as_ref().is_some_and(|x| x.value.damage_points > 0.0)).count();
        format!("{armed}/{} avec montures ou emports, {prot} avec points de dégâts", ps.len())
    };
    let mounts: usize = platforms.iter().filter_map(|p| p.arms.as_ref()).map(|a| a.value.mounts.len()).sum();
    let magazines: usize = platforms.iter().filter_map(|p| p.arms.as_ref()).map(|a| a.value.magazines.len()).sum();
    let loadouts: usize = platforms.iter().filter_map(|p| p.arms.as_ref()).map(|a| a.value.loadouts.len()).sum();
    format!("\n## Armes, montures et soutes (format 7, P5.1)\n\n| Famille | Armes | Table de vitesse | Autodirecteur | Charge | Temps de combustion | SER |\n|---|---|---|---|---|---|---|\n{}\n\n{no_detail} armes WinSPMBT sans fiche détaillée. Montures : {mounts} ; soutes : {magazines} ; emports d'aéronefs : {loadouts}.\n\n- Aéronefs : {}\n- Navires : {}\n- Sous-marins : {}\n- Terrestres : {}\n- Installations : {}\n\nUnités vérifiées sur des armes connues (R-D8) : portées en milles nautiques (Kh-35U 140 → 259 km, RB 15 Mk3 110 → 204 km), vitesses en nœuds (AMRAAM 1 620 à 2 500), cadences en secondes entre deux coups (VLS 2 s, Phalanx 4 s par rafale), PoK en pourcentage. Le blindage DB3K est une classe (`EnumArmorType`), convertie en sa borne haute en mm RHA.\n",
        lines.join("\n"), by_domain(Domain::Air), by_domain(Domain::Surface), by_domain(Domain::Subsurface), by_domain(Domain::Ground), by_domain(Domain::Facility))
}
