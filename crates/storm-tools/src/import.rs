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
pub const NATIONS: [(&str, i64, Option<u16>); 9] = [
    ("RU", 2079, Some(11)), ("PL", 2074, Some(2)), ("DE", 2035, Some(44)), ("DK", 2025, Some(35)),
    ("SE", 2091, Some(66)), ("FI", 2031, Some(65)), ("EE", 2030, None), ("LV", 2051, None), ("LT", 2054, None),
];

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
            db3k_type: None, propulsion: None, fuel: None, signatures: None, running_gear: None,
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
                   kmh_conf: Option<String>, ke: [f64; 7], ce: [f64; 7], era: Option<String> }

fn spmbt_rows(s: &Connection, filter: &str, params: (i64, i64)) -> Result<Vec<SpRow>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut st = s.prepare(&format!("select unit_slot, name, class_name, start_year, end_year, crew, speed_road_kmh, speed_confidence,
            rha_ke_hf_mm, rha_ke_hs_mm, rha_ke_hr_mm, rha_ke_tf_mm, rha_ke_ts_mm, rha_ke_tr_mm, rha_ke_top_mm,
            rha_ce_hf_mm, rha_ce_hs_mm, rha_ce_hr_mm, rha_ce_tf_mm, rha_ce_ts_mm, rha_ce_tr_mm, rha_ce_top_mm, era_type
         from v_units_physical where {filter} order by unit_slot")).map_err(e)?;
    let rows = st.query_map(params, |r| {
        let mut ke = [0f64; 7];
        let mut ce = [0f64; 7];
        for i in 0..7 { ke[i] = r.get::<_, Option<f64>>(8 + i)?.unwrap_or(0.0); ce[i] = r.get::<_, Option<f64>>(15 + i)?.unwrap_or(0.0); }
        Ok(SpRow { slot: r.get(0)?, name: r.get(1)?, class: r.get(2)?, y0: r.get(3)?, y1: r.get(4)?, crew: r.get(5)?, kmh: r.get(6)?,
                   kmh_conf: r.get(7)?, ke, ce, era: r.get(22)? })
    }).map_err(e)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(e)
}

/// Add a WinSPMBT unit for nation `iso`; the same equipment in several nations is one platform with several operators.
fn add_spmbt(platforms: &mut Vec<Platform>, by_name: &mut BTreeMap<String, usize>, nid: u16, r: SpRow, iso: &str) {
    let name = r.name.trim().to_string();
    if let Some(&i) = by_name.get(&name) {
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
        signatures: None, running_gear: None,
    });
    by_name.insert(name, platforms.len() - 1);
}

/// Attach WinSPMBT weapons (converted values, view v_weapons_physical) to ground vehicles of
/// WinSPMBT origin that carry no DB3K weapon; returns a French summary for the report.
fn spmbt_weapons(s: &Connection, platforms: &mut [Platform], weapons: &mut Vec<Weapon>) -> Result<String, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut uw = s.prepare("select weapon_slot from unit_weapons where nation_id = ?1 and unit_slot = ?2 and weapon_slot > 0 order by mount").map_err(e)?;
    let mut wp = s.prepare("select name, storm_category, range_m, sabot_pen_muzzle_mm, ap_pen_muzzle_mm, heat_pen_mm, sabot_range_m
                            from v_weapons_physical where nation_id = ?1 and weapon_slot = ?2").map_err(e)?;
    let mut known: BTreeMap<String, ()> = weapons.iter().map(|w| (w.key.clone(), ())).collect();
    let (mut n_platforms, mut n_new) = (0, 0);
    for p in platforms.iter_mut().filter(|p| p.domain == Domain::Ground && p.weapons.is_empty()) {
        let origin = std::iter::once(&p.key).chain(p.merged_from.iter()).find(|k| k.starts_with("spmbt:")).cloned();
        let Some(origin) = origin else { continue };
        let mut it = origin.split(':').skip(1).map(|v| v.parse::<i64>());
        let (Some(Ok(nid)), Some(Ok(slot))) = (it.next(), it.next()) else { continue };
        let slots: Vec<i64> = uw.query_map([nid, slot], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        for ws in slots {
            let key = format!("spmbt-weapon:{nid}:{ws}");
            if !known.contains_key(&key) {
                let Ok((name, cat, range, sabot, ap, heat, _sabot_range)) = wp.query_row([nid, ws], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<f64>>(2)?, r.get::<_, Option<f64>>(3)?, r.get::<_, Option<f64>>(4)?, r.get::<_, Option<f64>>(5)?, r.get::<_, Option<f64>>(6)?))) else { continue };
                let src = Source::Spmbt { nation: nid as u16, slot: ws as u16 };
                let cat = cat.unwrap_or_else(|| "unknown".into());
                let air = matches!(cat.as_str(), "aaa" | "sam" | "autocannon_aa");
                let ke = pos(sabot).or(pos(ap)).map(|mm| mm / 1000.0);
                weapons.push(Weapon { key: key.clone(), name: name.trim().into(), kind: format!("spmbt-{cat}"),
                    range_air_max: if air { tr(pos(range), &src, Confidence::Estimated) } else { None },
                    range_surface_max: None,
                    range_land_max: tr(pos(range), &src, Confidence::Estimated),
                    mass: None,
                    penetration_kinetic: tr(ke, &src, Confidence::Estimated),
                    penetration_shaped: tr(pos(heat).map(|mm| mm / 1000.0), &src, Confidence::Estimated) });
                known.insert(key.clone(), ());
                n_new += 1;
            }
            if !p.weapons.contains(&key) { p.weapons.push(key); }
        }
        if !p.weapons.is_empty() { n_platforms += 1; }
    }
    Ok(format!("\n## Armes WinSPMBT\n\n{n_platforms} véhicules terrestres d'origine WinSPMBT, sans arme DB3K, reçoivent leur armement WinSPMBT ({n_new} armes ajoutées : portée, pénétration cinétique et charge creuse, « estimated »).\n"))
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
            for row in rows {
                let (id, name, cat, y0, y1, len, wid, mass, crew) = row.map_err(e)?;
                let p = db3k_record(&d, t, Db3kRow { id, name, cat, y0, y1, len, wid, mass, crew }, iso, &mut sensor_ids, &mut weapon_ids)?;
                platforms.push(p);
            }
        }
    }

    // --- WinSPMBT ground vehicles (converted values, view v_units_physical) ------------------
    let corrections = crate::merge::Corrections::load(corrections_path)?;
    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    for (iso, _, spmbt) in NATIONS {
        let Some(nid) = spmbt else { continue };
        for r in spmbt_rows(&s, "nation_id = ?1 and start_year <= ?2 and end_year >= 2023", (nid as i64, YEAR as i64))? {
            if !GROUND_CLASSES.contains(&r.class.as_str()) { continue; }
            add_spmbt(&mut platforms, &mut by_name, nid, r, iso);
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
        add_spmbt(&mut platforms, &mut by_name, nid, r, &a.nation);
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

    // --- Sensors and weapons referenced by the platforms ------------------------------------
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
    merge_log += &crate::recal::radars(&mut sensors, &corrections_path.with_file_name("radars.toml"))?;
    merge_log += &sensor_coverage(&sensors, &platforms);
    let mut weapons = Vec::new();
    {
        let mut st = d.prepare("select Name, Type, AirRangeMax, SurfaceRangeMax, LandRangeMax, Weight from DataWeapon where ID = ?1").map_err(e)?;
        for &id in weapon_ids.keys() {
            if let Ok((name, kind, ra, rs, rl, w)) = st.query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<f64>>(2)?, r.get::<_, Option<f64>>(3)?, r.get::<_, Option<f64>>(4)?, r.get::<_, Option<f64>>(5)?))) {
                let src = db3k("DataWeapon", id);
                weapons.push(Weapon { key: format!("db3k:weapon:{id}"), name: name.trim().into(), kind: format!("db3k-type-{}", kind.unwrap_or(0)),
                    range_air_max: tr(pos(ra).map(|v| v * NM), &src, Confidence::Estimated),
                    range_surface_max: tr(pos(rs).map(|v| v * NM), &src, Confidence::Estimated),
                    range_land_max: tr(pos(rl).map(|v| v * NM), &src, Confidence::Estimated),
                    mass: tr(pos(w), &src, Confidence::Manufacturer), penetration_kinetic: None, penetration_shaped: None });
            }
        }
    }

    // --- WinSPMBT weapons for ground vehicles that have none from DB3K -------------------------
    merge_log += &spmbt_weapons(&s, &mut platforms, &mut weapons)?;

    let base = Base { format: BASE_FORMAT, theatre: "Baltic / Kaliningrad".into(), year: YEAR, platforms, sensors, weapons };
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
