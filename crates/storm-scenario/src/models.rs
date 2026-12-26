//! Engine motion models built from the compiled equipment base (lot P3.2).
//!
//! The engine (`storm-core`) knows nothing of the base: each aircraft type gets an
//! `AirModel` fitted here on its imported performance tables, stored with the scenario.

use storm_core::engine::damage::{Function, Rule};
use storm_core::flight::{AirModel, BandInput, Wing};
use storm_core::naval::{Plant, PlantBand, SeaModel, Store};
use storm_core::ground::GroundModel;
use storm_data::{Domain, EngineKind, FuelKind, Platform, Throttle};

/// Correction of the imported fuel flows of jet aircraft (decision of P, 18/11/2026): the tables give
/// ranges 20 to 45 % above published figures. Factors at sea level and from 9 000 m up, fitted
/// with `storm calibrate` on the calibration half of `data/validation-ranges.toml` (10 % reserve)
/// and checked on the other half.
pub const JET_FLOW_FACTOR: (f64, f64) = (1.37, 1.14);

/// Structural load factor when the base publishes none: helicopters 3, other aircraft 2.5 (the
/// table by imported type code went with the type codes, lot M28; the reconstructed base gives its
/// own load factor through `PlatformPhysics`).
pub fn load_factor(p: &Platform) -> f64 {
    if p.class == "dbs-category-2003" { 3.0 } else { 2.5 }
}

/// Flight model of an aircraft platform, when its base record holds an aviation engine table.
/// Mass without fuel: half the maximum take-off mass (fighters: empty + pilot + a light load;
/// transports: empty + a medium payload), documented estimate until P0.7 recalibration.
pub fn air_model(p: &Platform) -> Option<AirModel> { air_model_with(p, None) }

/// Flight model with the physical quantities of the reconstructed base (format 11, lot P10.3):
/// published empty mass and load factor replace the estimates; tables built from public data
/// (engine key `dbs:engine:…`) are used as they are, without the correction fitted on the
/// imported tables.
pub fn air_model_with(p: &Platform, phys: Option<&storm_data::PlatformPhysics>) -> Option<AirModel> {
    if p.domain != Domain::Air { return None; }
    let engines = &p.propulsion.as_ref()?.value;
    let tanks = &p.fuel.as_ref()?.value;
    // Fuel-burning engines first; else a battery-electric aircraft (lot P17, point 24.7): its store
    // is the battery energy (J), its flows electrical powers (W), and it keeps its mass.
    let (e, fuel, store_mass) = match engines.iter().find(|e| e.kind.fuel().is_some_and(|k| k.contains(&FuelKind::Aviation)) && !e.performance.is_empty()) {
        Some(e) => (e, tanks.iter().filter(|t| t.kind == FuelKind::Aviation).map(|t| t.capacity).sum::<f64>(), 1.0),
        None => {
            let e = engines.iter().find(|e| e.kind == EngineKind::Electric && !e.performance.is_empty())?;
            (e, tanks.iter().filter(|t| matches!(t.kind, FuelKind::LithiumIon | FuelKind::Battery)).map(|t| t.capacity).sum::<f64>(), 0.0)
        }
    };
    if fuel <= 0.0 { return None; }
    let wing = if p.class == "dbs-category-2003" || e.kind == EngineKind::Turboshaft { Wing::Rotary } else { Wing::Fixed };
    // Group the rows by band, in the base order (band, then throttle).
    let mut bands: Vec<BandInput> = Vec::new();
    for r in &e.performance {
        let same = bands.last().is_some_and(|b| b.lo == r.alt_min && b.hi == r.alt_max);
        if !same { bands.push(BandInput { lo: r.alt_min, hi: r.alt_max, rows: vec![], has_flank: false }); }
        let b = bands.last_mut().expect("just pushed");
        b.rows.push((r.speed, r.consumption));
        if r.throttle == Throttle::Flank { b.has_flank = true; }
    }
    let fuel_kg = fuel * store_mass;
    let mtow = p.mass.as_ref().map(|t| t.value).unwrap_or(2.0 * fuel_kg);
    // A battery aircraft flies at its take-off mass all along: its "dry" mass is that mass.
    let dry = if store_mass == 0.0 { mtow } else { phys.and_then(|x| x.mass_empty.as_ref()).map(|t| t.value)
        .unwrap_or_else(|| (0.5 * mtow).min(mtow - fuel).max(0.25 * mtow)) };
    let n_max = phys.and_then(|x| x.load_factor.as_ref()).map(|t| t.value).unwrap_or_else(|| load_factor(p));
    let jet = matches!(e.kind, EngineKind::Turbofan | EngineKind::Turbojet);
    let reconstructed = e.key.starts_with("dbs:engine:");
    AirModel::fit(wing, &bands, e.thrust_military, dry, fuel, n_max)
        .map(|m| AirModel { flow_factor: if jet && !reconstructed { JET_FLOW_FACTOR } else { (1.0, 1.0) }, store_mass, ..m })
}

/// Range (m) and endurance (s) of a ferry flight, no wind: start at 300 m at the loiter speed,
/// climb to `alt`, cruise at the cruise-row speed of that altitude until only `reserve` (share of
/// the internal fuel) is left. Step 0.5 s.
pub fn ferry_range(m: &AirModel, alt: f64, reserve: f64) -> (f64, f64) {
    use storm_core::flight::{step, AirControl, AirState};
    let dt = 0.5;
    let mut s = AirState { v: m.v_loiter(300.0), h: 300.0, hdg: 0.0, fuel: m.fuel_max, vs: 0.0, turn: 0.0 };
    let (mut dist, mut t) = (0.0, 0.0);
    while s.fuel > reserve * m.fuel_max && t < 48.0 * 3600.0 {
        let c = AirControl { speed: m.v_cruise(s.h), alt, hdg: 0.0, n: storm_core::flight::N_NAV };
        let (n, _) = step(m, &s, &c, dt);
        dist += storm_core::math::sqrt((n.v * n.v - n.vs * n.vs).max(0.0)) * dt;
        t += dt;
        s = n;
    }
    (dist, t)
}

/// Best ferry range over the band altitudes of the model: (altitude m, range m, endurance s).
pub fn best_range(m: &AirModel, reserve: f64) -> (f64, f64, f64) {
    m.bands.iter().map(|b| { let h = b.mid.max(300.0); let (d, t) = ferry_range(m, h, reserve); (h, d, t) })
        .max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0.0, 0.0, 0.0))
}

/// Ship or submarine model from the base record: one plant per imported engine set (electric →
/// battery, air-independent → AIP, nuclear → unlimited, the rest → fuel), rows grouped by depth band.
pub fn sea_model(p: &Platform) -> Option<SeaModel> {
    if !matches!(p.domain, Domain::Surface | Domain::Subsurface) { return None; }
    let engines = &p.propulsion.as_ref()?.value;
    let tanks: &[storm_data::Tank] = p.fuel.as_ref().map(|t| t.value.as_slice()).unwrap_or(&[]);
    let mut plants = Vec::new();
    for e in engines {
        let store = match e.kind {
            EngineKind::Electric => Store::Battery,
            EngineKind::AirIndependent => Store::Aip,
            EngineKind::Nuclear => Store::Unlimited,
            _ => Store::Fuel,
        };
        let mut bands: Vec<PlantBand> = Vec::new();
        for r in &e.performance {
            if r.speed <= 0.0 { continue; }
            if !bands.last().is_some_and(|b| b.lo == r.alt_min && b.hi == r.alt_max) {
                bands.push(PlantBand { lo: r.alt_min, hi: r.alt_max, rows: vec![] });
            }
            bands.last_mut().expect("just pushed").rows.push((r.speed, r.consumption));
        }
        for b in &mut bands {
            b.rows.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
            b.rows.dedup_by(|x, y| x.0 <= y.0);
        }
        if !bands.is_empty() { plants.push(Plant { store, bands }); }
    }
    if plants.is_empty() { return None; }
    // Ships' fuel: every mass fuel except the aviation fuel kept for embarked aircraft.
    let fuel_max: f64 = tanks.iter().filter(|t| t.kind.is_mass() && t.kind != FuelKind::Aviation).map(|t| t.capacity).sum();
    let battery_max: f64 = tanks.iter().filter(|t| matches!(t.kind, FuelKind::Battery | FuelKind::LithiumIon)).map(|t| t.capacity).sum();
    let aip_max: f64 = tanks.iter().filter(|t| t.kind == FuelKind::AirIndependent).map(|t| t.capacity).sum();
    let submarine = p.domain == Domain::Subsurface;
    let lows = |st: Option<Store>| plants.iter().filter(|pl| st.is_none_or(|s| pl.store == s)).flat_map(|pl| pl.bands.iter().map(|b| b.lo)).fold(0.0, f64::min);
    Some(SeaModel {
        submarine,
        length: p.length.as_ref().map(|t| t.value).unwrap_or(50.0),
        fuel_max, battery_max, aip_max,
        max_depth: if submarine { lows(None).min(-50.0) } else { 0.0 },
        snorkel: if submarine { lows(Some(Store::Fuel)) } else { 0.0 },
        lithium: tanks.iter().any(|t| t.kind == FuelKind::LithiumIon),
        plants,
    })
}

/// sub-noise-v2 (registry 26.5): acoustic generation of a nuclear submarine (1 older, 2
/// intermediate, 3 recent) by the year of entry into service of its class; 0 for every other
/// ship or submarine.
pub fn noise_generation(p: &Platform, m: &SeaModel) -> u8 {
    if m.submarine && m.plants.iter().any(|pl| pl.store == Store::Unlimited) {
        storm_core::engine::sense::nuclear_generation(p.in_service.as_ref().map(|t| t.value.0))
    } else { 0 }
}

/// Adds the sea model of `p` to the engine with its acoustic generation; its index.
pub fn add_sea_model(e: &mut storm_core::engine::Engine, p: &Platform) -> Option<u32> {
    let m = sea_model(p)?;
    let generation = noise_generation(p, &m);
    let k = e.add_sea_model(m);
    if generation > 0 { e.set_noise_generation(k, generation); }
    Some(k)
}

/// Wheeled ground classes (imported vocabulary); every other vehicle class is taken as tracked.
pub const WHEELED: [&str; 8] = ["APC (Wheel)", "Light APC", "Scout Vehicle", "Armoured Car", "Heavy Armoured Car", "Truck", "Radar Vehicle", "APC"];

/// Ground vehicle model from the base record (not for ground groups nor towed pieces).
pub fn ground_model(p: &Platform) -> Option<GroundModel> {
    if p.domain != Domain::Ground || matches!(p.class.as_str(), "Towed Artillery" | "Mortar") { return None; }
    // A imported group (battery, site, radar): it stands on the ground like a vehicle (relief, masking)
    // and moves at its road speed, wheeled, with no fuel modelled (lot P6.10).
    if p.class.starts_with("dbs-group-") {
        return Some(GroundModel { tracked: false, road_speed: p.max_speed.as_ref().map_or(0.0, |t| t.value), rows: vec![], fuel_max: 0.0 });
    }
    let tracked = !(p.class.contains("Wheel") || WHEELED.contains(&p.class.as_str()));
    let tanks: &[storm_data::Tank] = p.fuel.as_ref().map(|t| t.value.as_slice()).unwrap_or(&[]);
    let engine = p.propulsion.as_ref().and_then(|t| t.value.iter().find(|e| e.kind.fuel().is_some()));
    let mut rows: Vec<(f64, f64)> = engine.map(|e| e.performance.iter().filter(|r| r.speed > 0.0).map(|r| (r.speed, r.consumption)).collect()).unwrap_or_default();
    rows.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
    rows.dedup_by(|x, y| x.0 <= y.0);
    let fuel_max = engine.and_then(|e| e.kind.fuel()).map(|k| tanks.iter().filter(|t| t.kind.is_mass() && k.contains(&t.kind)).map(|t| t.capacity).sum()).unwrap_or(0.0);
    let road_speed = p.max_speed.as_ref().map(|t| t.value).or(rows.last().map(|r| r.0))?;
    if fuel_max <= 0.0 { rows.clear(); }
    Some(GroundModel { tracked, road_speed, rows, fuel_max })
}

/// Distance (m) run at a steady `speed` and depth until the store that plant draws from is empty
/// (no reserve); `None` if no plant can hold that speed there.
pub fn endurance(m: &SeaModel, speed: f64, depth: f64) -> Option<f64> {
    use storm_core::naval::{step, SeaControl, SeaState};
    let mut s = SeaState { v: speed, h: depth, hdg: 0.0, fuel: m.fuel_max, battery: m.battery_max, aip: m.aip_max, vs: 0.0 };
    let store = m.plant(&s)?.store;
    if m.plant(&s)?.v_max(depth) < speed - 0.01 { return None; }
    let left = |s: &SeaState| match store { Store::Fuel => s.fuel, Store::Battery => s.battery, Store::Aip => s.aip, Store::Unlimited => 0.0 };
    let (mut d, mut t) = (0.0, 0.0);
    while left(&s) > 0.0 && t < 120.0 * 86400.0 {
        s = step(m, &s, &SeaControl { speed, depth, hdg: 0.0 }, 0.0, 10.0);
        d += s.v * 10.0;
        t += 10.0;
    }
    Some(d)
}

// ---- Sensors (lot P4.2) -------------------------------------------------------------------

use storm_core::engine::sense::{emcon_allows, Emcon, Emitter, Fit, RadarPhys, SonarPhys, Signature, SensorKind, SensorModel, AIR, LAND, SUBSURFACE, SURFACE};

/// Share of the imported radar range taken as the range at 50 % per scan against 5 m² head-on, for
/// the radars without a published figure (decision 8 of lot P4): median of the radars of
/// published figures (Zhuk-ME 0.59, Irbis-E 0.77, Bars 0.47, PS-05/A 0.54).
pub const RADAR_RANGE_FACTOR: f64 = 0.565;

/// Engine sensor model of a base sensor; `None` for what lot P4 does not simulate yet (jammers,
/// laser, magnetic detectors, mine countermeasures, sensor groups whose members are fitted).
pub fn sensor_model(s: &storm_data::Sensor) -> Option<SensorModel> {
    let Some(d) = s.detail.as_ref().map(|d| &d.value) else { return radar_model_phys(s) };
    let kind = match d.type_code {
        2001 => SensorKind::Radar,
        2003 => SensorKind::Visual,
        2004 => SensorKind::Infrared,
        3001 => SensorKind::Esm,
        5001 | 5002 | 5004 | 5011 | 5012 | 5021 | 5022 | 5031 | 5032 | 5041 => SensorKind::SonarPassive,
        5003 | 5013 | 5023 | 5033 => SensorKind::SonarActive,
        // Lot M11: mine-hunting sonar (code of storm-tools), reach set by the engine.
        5091 => SensorKind::MineHunting,
        // Point 24.28: side-scan sonar (code of storm-tools).
        5092 => SensorKind::SideScan,
        _ => return None,
    };
    // Targets by sensor role code; radars without a clear role see air and surface.
    let domains = match kind {
        SensorKind::Radar => match d.role {
            2001..=2006 | 2017..=2019 | 2111..=2113 | 2131..=2133 | 2201..=2299 => AIR,
            2011..=2016 | 2101..=2104 | 2121..=2123 | 2141..=2143 | 2191 => AIR | SURFACE,
            2021..=2031 | 2105 | 2151..=2161 => SURFACE,
            2032 | 2051 | 2124..=2126 => SURFACE | LAND,
            2109 => AIR,
            _ => AIR | SURFACE,
        },
        SensorKind::Esm => AIR | SURFACE | LAND,
        // A targeting pod (role 2900, lot P10.97) looks down only.
        SensorKind::Visual | SensorKind::Infrared => if d.role == 2900 { SURFACE | LAND } else { AIR | SURFACE | LAND },
        SensorKind::SonarPassive | SensorKind::SonarActive => SURFACE | SUBSURFACE,
        SensorKind::MineHunting | SensorKind::SideScan => 0,
    };
    let range = s.range_max.as_ref().map(|r| r.value).unwrap_or(match kind { SensorKind::Visual | SensorKind::Infrared => 30_000.0,
        SensorKind::MineHunting => storm_core::engine::navalops::HUNT_RANGE,
        SensorKind::SideScan => storm_core::uuv::SideScan::HIGH_FREQUENCY.range, _ => 0.0 });
    if range <= 0.0 { return None; }
    let (acc_r, acc_a) = match kind {
        // A passive sensor measures a bearing only (standard deviation); the range comes from the
        // motion analysis of the tactical picture (P4.7).
        SensorKind::Esm => (0.0, d.bearing_accuracy.max(storm_core::math::DEG)),
        SensorKind::SonarPassive => (0.0, d.resolution_angle.clamp(storm_core::math::DEG, 5.0 * storm_core::math::DEG)),
        // Point 24.28: the horizontal beamwidth of a side-scan sonar, the engine's default if none.
        SensorKind::SideScan => (0.0, if d.resolution_angle > 0.0 { d.resolution_angle } else { side_scan_default(range).beamwidth }),
        _ => (d.resolution_range.max(30.0), d.resolution_angle.max(0.2 * storm_core::math::DEG) * 0.5),
    };
    // What a radar radiates, for the ESM of the other side. The imported source often lacks the frequency
    // (71 % of radars): airborne fire-control radars are taken in X band, others in S band.
    let fcr_air = matches!(d.role, 2111..=2126);
    let emitter = match (kind, d.radar) {
        (SensorKind::Radar, Some(r)) => {
            let f = s.frequency.as_ref().map(|f| 0.5 * (f.value.0 + f.value.1)).filter(|f| *f > 1e6).unwrap_or(if fcr_air { 9.5e9 } else { 3.0e9 });
            let (bh, bv) = (r.beam_h.max(0.5 * storm_core::math::DEG), r.beam_v.max(0.5 * storm_core::math::DEG));
            let gain = 10.0 * storm_core::math::log10(0.6 * 4.0 * storm_core::math::PI / (bh * bv));
            Some(Emitter { peak_power: r.peak_power, gain_dbi: gain, frequency: f, sector: if fcr_air { 60.0 * storm_core::math::DEG } else { storm_core::math::PI } })
        }
        _ => None,
    };
    let (esm_dbm, precise_id) = d.esm.map(|e| (if e.sensitivity_db < 0.0 { e.sensitivity_db } else { -60.0 }, e.precise_id)).unwrap_or((-60.0, false));
    let zoom = match kind { SensorKind::Visual => d.visual_zoom, SensorKind::Infrared => d.ir_zoom, _ => None }.unwrap_or((1.0, 1.0));
    let radar = (kind == SensorKind::Radar).then(|| RadarPhys {
        r50_5m2: s.reference_range.as_ref().map(|r| r.value).unwrap_or(range * RADAR_RANGE_FACTOR),
        doppler: fcr_air,
        frequency: emitter.map(|e| e.frequency).unwrap_or(3.0e9),
    });
    let sonar = matches!(kind, SensorKind::SonarPassive | SensorKind::SonarActive).then(|| sonar_template(d));
    Some(SensorModel { name: s.name.clone(), kind, domains, range_max: range, scan: d.scan_interval.max(1.0), accuracy_range: acc_r, accuracy_angle: acc_a,
                       emitter, esm_dbm, precise_id, zoom, radar, sonar })
}

/// Radar of the reconstructed base (lot P10.3), without imported record: role from the STORM
/// category; reference range (50 % per scan against 5 m²) from the published range against a
/// stated target when there is one, else the published maximum range taken as that reference
/// (template); scan period from the published rotation rate (lot P10.115), else by role; accuracy
/// and peak power by role when not published (templates radar-template-v1); antenna gain from the
/// published diameter at the band's frequency (efficiency 0.6).
/// radar-template-v1, checked against open orders of magnitude (point 1.3, lot H1), kept:
/// - peak power of an airborne radar 10 kW: the airborne fire-control radars of the base that
///   publish it span 4 kW (N011M Bars) to 20 kW (Irbis-E), other Zhuk 5 and 6 kW (Wikipedia),
///   geometric mean about 7 kW; early warning 1 MW and other ground or naval radars 100 kW, between
///   the AN/SPS-49 (360 kW) and the light surveillance radars (tens of kW); no wider set published;
/// - accuracy 30 m in range and 0.25° in angle: with a 1 µs pulse (150 m of resolution) and the
///   13 dB of signal-to-noise of a 50 % detection, range accuracy c·τ / (2·√(2·SNR)) ≈ 24 m, angle
///   accuracy of a 2° beam θ / (1.6·√(2·SNR)) ≈ 0.2° (Skolnik, Introduction to Radar Systems);
///   no radar of the base publishes its accuracy.
pub fn radar_model_phys(s: &storm_data::Sensor) -> Option<SensorModel> {
    use storm_core::math::{log10, DEG, PI};
    let k = s.kind.as_str();
    // A radar jammer (lot P24) is no radar, even without its jamming parameters.
    if !k.starts_with("radar") || k.starts_with("radar-jammer") { return None; }
    let range = s.range_max.as_ref().map(|r| r.value).filter(|r| *r > 0.0)?;
    let airborne = k.contains("airborne-fire-control") || k.contains("airborne-multimode");
    // A ground air-search radar (air defence: Patriot, S-400, SAMP/T…) sees aircraft and
    // munitions; a ground surveillance radar (battlefield) sees vehicles and boats.
    let domains = if k.contains("surface-targeting") { SURFACE } else if k.contains("ground-air-search") { AIR } else if k.contains("ground-surveillance") { SURFACE | LAND }
        else if k.contains("acquisition") { AIR } else { AIR | SURFACE };
    // Lot P10.97: a published ground moving target mode adds the vehicles that move.
    let domains = if k.contains("-gmti") { domains | LAND } else { domains };
    // Lot P10.97 bis: a published ground-mapping (SAR) mode shows vehicles standing still.
    let domains = if k.contains("-sar") { domains | LAND | storm_core::engine::sense::SAR } else { domains };
    // Lot P10.115: the published rotation period ("-scan<s>" suffix) first, the role template otherwise.
    let published = k.split("-scan").nth(1).and_then(|x| x.split('-').next()).and_then(|x| x.parse::<f64>().ok()).filter(|x| *x > 0.0);
    let scan = published.unwrap_or(if k.contains("multifunction") { 1.0 } else if airborne { 2.0 } else if k.contains("early-warning") { 10.0 }
        else if k.contains("acquisition") { 6.0 } else { 4.0 });
    let f = s.frequency.as_ref().map(|f| 0.5 * (f.value.0 + f.value.1)).filter(|f| *f > 1e6).unwrap_or(if airborne { 10e9 } else { 3e9 });
    let power = s.peak_power.as_ref().map(|p| p.value).unwrap_or(if airborne { 10e3 } else if k.contains("early-warning") { 1e6 } else { 100e3 });
    let gain = 30.0 + 10.0 * log10(f / 3e9).max(0.0);
    let emitter = Some(Emitter { peak_power: power, gain_dbi: gain, frequency: f, sector: if airborne { 60.0 * DEG } else { PI } });
    let radar = Some(RadarPhys { r50_5m2: s.reference_range.as_ref().map(|r| r.value).unwrap_or(range), doppler: airborne || k.contains("early-warning"), frequency: f });
    // Lot P10.109: `precise_id` of a radar is its published NCTR mode (the engine identifies the
    // aircraft it sees nose on within half its detection range, nctr-v1).
    Some(SensorModel { name: s.name.clone(), kind: SensorKind::Radar, domains, range_max: range, scan, accuracy_range: 30.0, accuracy_angle: 0.25 * DEG,
                       emitter, esm_dbm: -60.0, precise_id: k.contains("-nctr"), zoom: (1.0, 1.0), radar, sonar: None })
}

/// Sonar parameters (lot P4.6). The imported source has no directivity index and no recognition differential
/// for any sonar: templates by type, from open textbook orders of magnitude (Urick; Ainslie),
/// marked here as estimates. Bands: hull and variable-depth sonars listen in LF and MF, towed
/// arrays in VLF and LF, dipping sonars in MF and HF.
fn sonar_template(d: &storm_data::SensorDetail) -> SonarPhys {
    let sl_active = d.sonar.map(|x| x.source_level_db).unwrap_or(0.0);
    let deploy = d.sonar.map(|x| x.depth_max).unwrap_or(0.0);
    let (di, rd_p, rd_a, bands, active_band, depth, self_noise, hull) = match d.type_code {
        5011..=5013 => (20.0, 0.0, 10.0, 0b0011, 1, if deploy > 0.0 { deploy.min(120.0) } else { 60.0 }, 45.0, false),
        5021..=5023 => (18.0, 3.0, 10.0, 0b0110, 2, if deploy > 0.0 { deploy.min(150.0) } else { 50.0 }, 48.0, false),
        5031..=5033 => (15.0, 6.0, 12.0, 0b1100, 2, if deploy > 0.0 { deploy.min(150.0) } else { 50.0 }, 40.0, false),
        5041 => (25.0, 0.0, 10.0, 0b0011, 1, 80.0, 40.0, false),
        _ => (18.0, 6.0, 12.0, 0b0110, 2, 0.0, 55.0, true),
    };
    SonarPhys { di, rd_passive: rd_p, rd_active: rd_a, sl_active, bands, active_band, depth, self_noise, hull }
}

/// Signature of a platform as a target (lot P4). Ranges missing from the base (vehicles without imported
/// signature) take domain defaults, marked as such here: aircraft 7/14/7/18 km seen, ground
/// vehicles 2 km seen and 0.5 km classified by eye, 3 and 0.8 km in infrared.
pub fn signature(p: &storm_data::Platform) -> Signature {
    let a = |x: &storm_data::Aspects| [x.front, x.side, x.rear, x.top];
    let mut s = Signature::default();
    if let Some(r) = &p.rcs { s.rcs = a(&r.value); }
    let defaults = match p.domain {
        storm_data::Domain::Air => ([7e3, 14e3, 7e3, 18e3], [3e3, 7e3, 3e3, 9e3]),
        storm_data::Domain::Ground => ([2e3; 4], [0.5e3; 4]),
        storm_data::Domain::Surface => ([15e3, 25e3, 15e3, 30e3], [6e3, 10e3, 6e3, 11e3]),
        _ => ([0.0; 4], [0.0; 4]),
    };
    (s.visual, s.visual_class) = defaults;
    (s.ir, s.ir_class) = if p.domain == storm_data::Domain::Ground { ([3e3; 4], [0.8e3; 4]) } else { defaults };
    if let Some(sg) = &p.signatures {
        let v = &sg.value;
        if let Some(x) = &v.rcs_low { s.rcs_low = a(x); }
        if let Some(x) = &v.visual_detection { s.visual = a(x); }
        if let Some(x) = &v.visual_classification { s.visual_class = a(x); }
        if let Some(x) = &v.ir_detection { s.ir = a(x); }
        if let Some(x) = &v.ir_classification { s.ir_class = a(x); }
        if let Some(n) = &v.noise {
            s.noise = [a(&n[0]), a(&n[1]), a(&n[2]), a(&n[3])];
            // Reconstructed noise is a true spectrum level: cancel the correction the engine adds
            // to the imported levels.
            if matches!(sg.source, storm_data::Source::Reconstructed { .. }) {
                for band in &mut s.noise { for x in band.iter_mut() { *x -= storm_core::engine::sense::PASSIVE_SL_OFFSET; } }
            }
        }
        if let Some(x) = &v.sonar_active { s.sonar_area = a(x); }
    }
    s
}

/// Class of the unmanned underwater vehicles (lot P17).
pub const UUV_CLASS: &str = "unmanned-underwater-vehicle";
/// Hull diameter (m) from which a UUV carries the lower-frequency, longer-range side-scan sonar
/// (hypothesis H: the 0.5 m and larger vehicles, HUGIN or REMUS 600 class, carry 100–400 kHz
/// sonars; the small ones 900 kHz).
pub const LARGE_UUV_DIAMETER: f64 = 0.5;

/// Engine default side-scan sonar for a reach per side (high frequency up to its own range).
fn side_scan_default(range: f64) -> storm_core::uuv::SideScan {
    use storm_core::uuv::SideScan;
    if range > SideScan::HIGH_FREQUENCY.range { SideScan::LOW_FREQUENCY } else { SideScan::HIGH_FREQUENCY }
}

/// Default side-scan sonar of a UUV by its diameter (published beam, else the small one).
pub fn uuv_side_scan(p: &storm_data::Platform) -> storm_core::uuv::SideScan {
    use storm_core::uuv::SideScan;
    if p.width.as_ref().is_some_and(|w| w.value >= LARGE_UUV_DIAMETER) { SideScan::LOW_FREQUENCY } else { SideScan::HIGH_FREQUENCY }
}

/// Engine sensor model of a side-scan sonar: reach per side, beamwidth as angular accuracy.
pub fn side_scan_model(ss: storm_core::uuv::SideScan) -> SensorModel {
    let name = if ss.range > storm_core::uuv::SideScan::HIGH_FREQUENCY.range { "sonar latéral (basse fréquence)" } else { "sonar latéral (haute fréquence)" };
    SensorModel { name: name.into(), kind: SensorKind::SideScan, domains: 0, range_max: ss.range, scan: 1.0, accuracy_range: 0.0, accuracy_angle: ss.beamwidth,
        emitter: None, esm_dbm: -60.0, precise_id: false, zoom: (1.0, 1.0), radar: None, sonar: None }
}

/// Places of a ship's sensors given to the damage model (lot M28, point 1b.1), in fit index (the
/// platform's sensors with a model, the order of `fit_sensors`), as slices from the bow (0 fore, 1
/// centre, 2 machinery, 3 aft): the published place (`PlatformPhysics::sensor_places`) when the
/// base has one, else the rule `sensor_place_rule`.
pub fn place_sensors(e: &mut storm_core::engine::Engine, base: &storm_data::Base, cache: &std::collections::BTreeMap<String, Option<u32>>,
                     unit: storm_core::engine::UnitId, p: &storm_data::Platform) -> Result<(), String> {
    let out = sensor_places_of(base, cache, p);
    e.set_sensor_places(unit, out)
}

/// The places of `place_sensors`: (fit index, slice).
pub fn sensor_places_of(base: &storm_data::Base, cache: &std::collections::BTreeMap<String, Option<u32>>, p: &storm_data::Platform) -> Vec<(u16, u8)> {
    let published = base.physics.get(&p.key).map(|ph| ph.sensor_places.as_slice()).unwrap_or_default();
    let kind_of = |k: &str| base.sensors.iter().find(|s| s.key == k).map(|s| s.kind.as_str()).unwrap_or("");
    let fitted: Vec<&String> = p.sensors.iter().filter(|k| matches!(cache.get(*k), Some(Some(_)))).collect();
    let mut rule = PlaceRule { multifunction: fitted.iter().any(|k| kind_of(k).starts_with("radar-naval-multifunction")), ..PlaceRule::default() };
    fitted.iter().enumerate().map(|(i, k)| {
        let slice = published.iter().find(|(key, _)| key == *k).map(|(_, s)| *s).unwrap_or_else(|| rule.place(kind_of(k)));
        (i as u16, slice)
    }).collect()
}

/// Rule `sensor-place-v1` (lot M28, hypothesis H to be validated by P) for a ship's sensor whose
/// place is not published, by its kind in the base and the slices of the damage model (from the
/// stern: aft fifth, machinery 20-50 %, centre 50-80 % with the bridge and the forward mast, fore
/// fifth with the gun and the cells): a towed or variable-depth sonar aft and the other sonars fore
/// (below the waterline); the multifunction and surface-targeting radars on the forward mast
/// (centre); fire-control illuminators by the forward weapons (centre), the second over the hangar
/// (machinery), then in turn; the first volume-search radar on the main mast (centre), or on the
/// aft mast (machinery) when a multifunction radar holds the forward one, the next ones aft of it
/// (machinery); the rest (electronic support, optronics) on the main mast (centre).
#[derive(Default)]
pub struct PlaceRule { pub multifunction: bool, pub search: u8, pub directors: u8 }

impl PlaceRule {
    pub fn place(&mut self, kind: &str) -> u8 {
        use storm_data::{SLICE_AFT, SLICE_CENTRE, SLICE_FORE, SLICE_MACHINERY};
        if kind.starts_with("sonar-towed") { return SLICE_AFT; }
        if kind.starts_with("sonar-") { return SLICE_FORE; }
        if kind.starts_with("radar-naval-multifunction") || kind.starts_with("radar-naval-surface-targeting") { return SLICE_CENTRE; }
        if kind.starts_with("illuminator") {
            self.directors += 1;
            return if self.directors.is_multiple_of(2) { SLICE_MACHINERY } else { SLICE_CENTRE };
        }
        if kind.starts_with("radar") {
            self.search += 1;
            return if self.search == 1 && !self.multifunction { SLICE_CENTRE } else { SLICE_MACHINERY };
        }
        SLICE_CENTRE
    }
}

/// Fits the sensors of a platform to a unit, adding each sensor model once (cache by key).
/// Emissions follow `emcon`, or the defaults of decision 7 of lot P4: aircraft, ships and SAM
/// sites (ground units with an air-search radar) keep their radars on, active sonars off;
/// submarines and other ground units stay silent.
pub fn fit_sensors(e: &mut storm_core::engine::Engine, base: &storm_data::Base, cache: &mut std::collections::BTreeMap<String, Option<u32>>,
                   unit: storm_core::engine::UnitId, p: &storm_data::Platform, emcon: Option<Emcon>) -> Result<(), String> {
    let mut models = Vec::new();
    for k in &p.sensors {
        let idx = match cache.get(k) {
            Some(i) => *i,
            None => {
                let bs = base.sensors.iter().find(|s| &s.key == k);
                let i = bs.and_then(sensor_model).map(|m| {
                    let i = e.add_sensor_model(m);
                    if let Some(&flag) = base.laser.designators.get(k) {
                        e.set_laser_designator(i, flag);
                    }
                    i
                });
                // Lot M26: a weapon-locating radar (kind suffix `-wl<m>`, `-wls<m>`).
                if let (Some(i), Some((range, shell))) = (i, bs.and_then(|s| weapon_locator(&s.kind))) { e.set_weapon_locator(i, range, shell); }
                cache.insert(k.clone(), i);
                i
            }
        };
        if let Some(model) = idx { models.push(model); }
    }
    // Point 24.28: an unmanned underwater vehicle without a side-scan sonar in its sheet carries
    // the default one of its size (the survey payload of these vehicles).
    if p.class == UUV_CLASS && !models.iter().any(|&i| e.sensor_model(i).is_some_and(|m| m.kind == SensorKind::SideScan)) {
        let ss = uuv_side_scan(p);
        let key = format!("side-scan:{}", ss.range);
        let model = match cache.get(&key) {
            Some(Some(i)) => *i,
            _ => { let i = e.add_sensor_model(side_scan_model(ss)); cache.insert(key, Some(i)); i }
        };
        models.push(model);
    }
    let air_radar = models.iter().any(|&i| e.sensor_model(i).is_some_and(|m| m.kind == SensorKind::Radar && m.domains & AIR != 0));
    // Lot M26: a weapon-locating radar is kept on, like an air-search radar.
    let locator = models.iter().any(|i| e.weapon_locating().models.contains_key(i));
    let level = emcon.unwrap_or(match p.domain {
        storm_data::Domain::Subsurface => Emcon::Silent,
        storm_data::Domain::Ground if !air_radar && !locator => Emcon::Silent,
        _ => Emcon::Radars,
    });
    let fits: Vec<Fit> = models.iter().map(|&model| Fit { model, on: e.sensor_model(model).is_some_and(|m| emcon_allows(m, level)) }).collect();
    if !fits.is_empty() { e.fit_sensors(unit, fits)?; }
    // Its signature as a target, one type per platform.
    let key = format!("sig:{}", p.key);
    let sig = match cache.get(&key) {
        Some(Some(i)) => *i,
        _ => {
            let s = match &p.ground { Some(k) => crate::ground::ground_signature(signature(p), &k.value), None => signature(p) };
            let i = e.add_signature(s);
            cache.insert(key, Some(i));
            i
        }
    };
    e.set_signature(unit, sig)?;
    // Noise jammers (lot P5.6), switched off: the player or the engagement rules turn them on.
    // Communications jammers go to the networks instead (lot P7.5).
    let ecms: Vec<&storm_data::Sensor> = p.sensors.iter().filter_map(|k| base.sensors.iter().find(|s| &s.key == k))
        .filter(|s| s.detail.as_ref().is_some_and(|d| d.value.ecm.is_some())).collect();
    let jam: Vec<storm_core::engine::sense::Jammer> = ecms.iter().filter(|s| !is_comm_jammer(s)).filter_map(|s| s.detail.as_ref()?.value.ecm).map(jammer).collect();
    e.fit_jammers(unit, jam)?;
    let cj: Vec<storm_core::engine::comms::CommJammer> = ecms.iter().filter(|s| is_comm_jammer(s)).filter_map(|s| {
        let x = s.detail.as_ref()?.value.ecm?;
        Some(storm_core::engine::comms::CommJammer { erp: x.peak_power * storm_core::math::pow(10.0, x.gain_db / 10.0),
            band: s.frequency.as_ref().map(|f| f.value).unwrap_or((0.0, 0.0)), on: false })
    }).collect();
    e.fit_comm_jammers(unit, cj)?;
    // GNSS jammers (lot P11.5.b), switched off.
    let gj: Vec<storm_core::engine::gnss::GnssJammer> = p.sensors.iter().filter_map(|k| base.sensors.iter().find(|s| &s.key == k))
        .filter_map(gnss_jammer).collect();
    e.fit_gnss_jammers(unit, gj)?;
    // Satellite communications jammers (lot P11.6.e), switched off.
    let sj: Vec<storm_core::engine::satcom::SatcomJammer> = p.sensors.iter().filter_map(|k| base.sensors.iter().find(|s| &s.key == k))
        .filter(|s| s.kind == "satcom-jammer").map(|s| storm_core::engine::satcom::SatcomJammer { range: s.range_max.as_ref().map_or(0.0, |r| r.value), on: false }).collect();
    e.fit_satcom_jammers(unit, sj)?;
    // Counter-space (lot P11.8): anti-satellite launcher, dazzling laser (ceiling in range_max).
    for sm in p.sensors.iter().filter_map(|k| base.sensors.iter().find(|s| &s.key == k)) {
        let ceiling = sm.range_max.as_ref().map_or(0.0, |r| r.value);
        if sm.kind == "asat-missile" { e.fit_asat(unit, ceiling); }
        if sm.kind == "laser-dazzler" { e.fit_laser(unit, ceiling); }
    }
    // Satellite ground station (lot P11.8): an installation whose loss delays the side's products.
    if p.key == "dbs:facility:satellite-ground-station" && let Some(side) = e.unit(unit).map(|u| u.side) { e.add_ground_station(unit, side); }
    // P29: use the platform class, not the current stores or a display name.
    if p.domain == Domain::Air && p.class == "male-drone" { e.set_surveillance_profile(unit); }
    // Uncrewed aircraft (lot P11.5.f): inertial drift without satellites.
    if p.crew.as_ref().is_some_and(|c| c.value == 0) && e.unit(unit).is_some_and(|u| matches!(u.motion, storm_core::engine::Motion::Air(_))) { e.set_gnss_drone(unit); }
    // ESM able to intercept communications (lot P7.7): a band reaching down to 500 MHz or below
    // (ship ESM, communications monitors, direction finders), not the radar warning receivers.
    for k in &p.sensors {
        let Some(s) = base.sensors.iter().find(|s| &s.key == k) else { continue };
        let (Some(Some(model)), Some(f)) = (cache.get(k).copied(), s.frequency.as_ref()) else { continue };
        if e.sensor_model(model).is_some_and(|m| m.kind == SensorKind::Esm) && f.value.0 > 0.0 && f.value.0 <= 5e8 { e.set_esm_band(model, f.value); }
    }
    // Damage points (lot P5.8), reconstructed base: the staying power in kg of TNT; warheads are
    // counted in the same unit.
    if let Some(sp) = base.physics.get(&p.key).and_then(|x| x.staying_power.as_ref()) { e.set_damage_points(unit, sp.value)?; }
    // Out-of-action rule of an installation or a soft ground system (lot P10.92); an installation is
    // struck anywhere on its footprint (radius of the circle of the same area).
    if let Some(st) = base.physics.get(&p.key).and_then(|x| x.structure.as_ref()).map(|x| x.value) {
        let area = p.length.as_ref().map_or(0.0, |l| l.value) * p.width.as_ref().map_or(0.0, |w| w.value);
        let radius = if st.function == storm_data::StructureFn::GroundSystem { 0.0 } else { storm_core::math::sqrt(area / storm_core::math::PI) };
        let function = match st.function {
            storm_data::StructureFn::Runway => Function::Runway, storm_data::StructureFn::AircraftShelter => Function::AircraftShelter,
            storm_data::StructureFn::Hangar => Function::Hangar, storm_data::StructureFn::FuelTank => Function::FuelTank,
            storm_data::StructureFn::Depot => Function::Depot, storm_data::StructureFn::Industrial => Function::Industrial,
            storm_data::StructureFn::Barracks => Function::Barracks, storm_data::StructureFn::Command => Function::Command,
            storm_data::StructureFn::GroundSystem => Function::GroundSystem,
        };
        e.set_structure(unit, Rule { function, threshold: st.threshold, repair: st.repair, radius })?;
    }
    // Communication means (lot P7.2).
    fit_comms(e, base, cache, unit, p)?;
    // Ground combat kit (lot P6.4): sights and combat vehicle.
    crate::ground::fit_ground(e, base, cache, unit, p)
}

/// Locating ranges (m) of a weapon-locating radar, from the suffixes `-wl<m>` (rockets and
/// missiles) and `-wls<m>` (gun shells, 0 when not published) of its kind (lot M26).
pub fn weapon_locator(kind: &str) -> Option<(f64, f64)> {
    if !kind.starts_with("radar") { return None; }
    let num = |tag: &str| kind.split(tag).nth(1).and_then(|x| x.split('-').next()).and_then(|x| x.parse::<f64>().ok()).filter(|x| *x > 0.0);
    let range = num("-wl")?;
    Some((range, num("-wls").unwrap_or(0.0)))
}

/// Engine GNSS jammer of a base sensor of kind `gnss-jammer-air<m>-spoof<m>` (lot P11.5.b).
pub fn gnss_jammer(s: &storm_data::Sensor) -> Option<storm_core::engine::gnss::GnssJammer> {
    let rest = s.kind.strip_prefix("gnss-jammer")?;
    let num = |tag: &str| rest.split('-').find_map(|p| p.strip_prefix(tag)).and_then(|v| v.parse::<f64>().ok());
    let ground = s.range_max.as_ref().map_or(0.0, |r| r.value);
    let frequency = s.frequency.as_ref().map_or(1.4e9, |f| 0.5 * (f.value.0 + f.value.1));
    Some(storm_core::engine::gnss::GnssJammer { range_ground: ground, range_air: num("air").unwrap_or(ground), spoof_offset: num("spoof").unwrap_or(0.0), on: false,
        power: s.peak_power.as_ref().map_or(0.0, |p| p.value), frequency })
}

/// An ECM set that jams communications rather than radars (lot P7.5): named so in the imported source, or
/// working below 2.6 GHz. Lot P24: a jammer of storm-dbs goes by its kind (`comms-jammer`,
/// `hf-comms-jammer`, `radar-jammer`) whatever its band.
pub fn is_comm_jammer(s: &storm_data::Sensor) -> bool {
    if s.kind.starts_with("comms-jammer") || s.kind.starts_with("hf-comms-jammer") { return true; }
    if s.kind.starts_with("radar-jammer") { return false; }
    let n = s.name.to_lowercase();
    n.contains("comms jammer") || n.contains("communications jammer") || n.contains("comm jammer") || n.contains("quick fix") || n.contains("low-band")
        || s.frequency.as_ref().is_some_and(|f| f.value.1 > 0.0 && f.value.1 <= 2.6e9)
}

/// Engine model of a communication means of the base (lot P7.2).
pub fn comm_model(c: &storm_data::Comm) -> storm_core::engine::comms::CommModel {
    use storm_core::engine::comms::{CommModel, CommRole as R};
    use storm_data::{CommBand, CommRole};
    let role = match c.role { CommRole::Voice => R::Voice, CommRole::TacticalLink => R::TacticalLink, CommRole::Satcom => R::Satcom,
                              CommRole::WeaponLink => R::WeaponLink, CommRole::Sonobuoy => R::Sonobuoy, CommRole::Other => R::Other };
    // Family: voice radios together, satellite terminals together, each data link with itself
    // (imported type; a template without one by its key).
    let family = match c.role {
        CommRole::Voice => 1,
        // Commercial terminals (Starlink) together; military terminals in their own family
        // (type code 3 from the compiler, lot P11.6.c).
        CommRole::Satcom if c.type_code > 0 => c.type_code,
        CommRole::Satcom => 2,
        _ if c.type_code > 0 => c.type_code,
        _ => 1_000_000 + c.key.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))) % 1_000_000,
    };
    // Carrier band from the imported bands (Hz); none given: VHF and UHF.
    let span = |b: &CommBand| -> Option<(f64, f64)> { Some(match b {
        CommBand::Hf => (3e6, 3e7), CommBand::Vhf => (3e7, 3e8), CommBand::Uhf => (3e8, 3e9), CommBand::Shf => (3e9, 3e10),
        CommBand::Ehf => (3e10, 3e11), CommBand::Lf | CommBand::Mf => (3e4, 3e6), CommBand::Vlf | CommBand::Elf | CommBand::Slf | CommBand::Ulf => (3.0, 3e4),
        _ => return None }) };
    let band = c.caps.bands.iter().filter_map(span).fold(None, |a: Option<(f64, f64)>, x| Some(a.map_or(x, |a| (a.0.min(x.0), a.1.max(x.1))))).unwrap_or((3e7, 3e9));
    CommModel {
        name: c.name.clone(), role, family, range: c.range.as_ref().map(|r| r.value).unwrap_or(0.0),
        quality: c.quality.value as u8, latency: c.latency.value as u8,
        beyond_los: c.caps.bands.contains(&CommBand::Hf) && !c.caps.line_of_sight,
        secure: c.caps.secure, jam_resistant: c.caps.jam_resistant, lpi: c.caps.lpi, band,
        // Ground wave: the combat net radios of the reconstructed base only (cnr-quality-v1, lot 66 of
        // P10); the imported voice radios keep the line-of-sight rule of lot P7.
        ground_wave: c.role == CommRole::Voice && !c.caps.line_of_sight && !c.caps.bands.contains(&CommBand::Hf) && band.1 <= 3e8
            && matches!(&c.quality.source, storm_data::Source::Reconstructed { origin, .. } if origin == "cnr-quality-v1"),
    }
}

/// Classes of the remotely piloted platforms (taxonomy of storm-dbs) that get an operator link
/// when the base gives them no means (lot P10.104).
pub const DRONE_CLASSES: [&str; 9] = ["male-drone", "tactical-drone", "interceptor-drone", "multirotor-interceptor-drone", "decoy-drone", "multirotor-bomber", "fpv-drone", "unmanned-surface-vessel", "unmanned-underwater-vehicle"];

/// Classes among `DRONE_CLASSES` that search on their own, without their operator (registry
/// 27.7a): they keep their behaviour when the operator link drops. An underwater vehicle runs its
/// programmed survey submerged, out of any radio link; a decoy flies its programmed route.
/// Hypothesis H (choice of classes).
pub const AUTONOMOUS_SEARCH_CLASSES: [&str; 2] = ["unmanned-underwater-vehicle", "decoy-drone"];

/// Key of the scenario cache that holds the Starlink option (lot P11.6.d): the side whose
/// Starlink terminals work (the blue side, decision of P); absent, every terminal works.
pub const STARLINK_OPTION: &str = "opt:starlink";

/// Reserved comm keys of the drone control links written by the compiler (lot P17, point 24.19):
/// FPV radio, and fibre with its length in metres.
pub const FPV_RADIO_KEY: &str = "storm:operator-link:fpv-radio";
pub const FIBER_KEY_PREFIX: &str = "storm:operator-link:fiber:";

/// The engine model of a reserved control-link key, `None` for any other key.
pub fn control_link_model(key: &str) -> Option<storm_core::engine::comms::CommModel> {
    if key == FPV_RADIO_KEY { return Some(storm_core::engine::comms::fpv_radio_link()); }
    let len: f64 = key.strip_prefix(FIBER_KEY_PREFIX)?.parse().ok().filter(|l: &f64| *l > 0.0)?;
    Some(storm_core::engine::comms::fiber_link(len))
}

/// Fit the communication means of a platform to a unit; the models are added once per scenario.
pub fn fit_comms(e: &mut storm_core::engine::Engine, base: &storm_data::Base, cache: &mut std::collections::BTreeMap<String, Option<u32>>,
                 unit: storm_core::engine::UnitId, p: &storm_data::Platform) -> Result<(), String> {
    let mut fits = Vec::new();
    for f in &p.comms {
        let ck = format!("comm:{}", f.comm);
        let idx = match cache.get(&ck) {
            Some(i) => *i,
            None => {
                let i = control_link_model(&f.comm).map(|m| e.add_comm_model(m)).or_else(|| base.comm(&f.comm).map(|c| e.add_comm_model(comm_model(c))));
                cache.insert(ck, i);
                i
            }
        };
        if let Some(model) = idx { fits.push(storm_core::engine::comms::CommFit { model, relay: f.relay }); }
    }
    // Starlink option (lot P11.6.d): the terminals of the other sides do not work; a drone left
    // without means then talks to its operator by radio (rule of lot P10.104 below).
    if let Some(Some(allowed)) = cache.get(STARLINK_OPTION).copied() && e.unit(unit).is_some_and(|u| u.side != allowed as u8) {
        fits.retain(|f| !(e.comm_model_role(f.model) == Some(storm_core::engine::comms::CommRole::Satcom) && e.comm_model_family(f.model) == Some(2)));
    }
    // Lot P10.112: a drone whose only means are satellite terminals is steered through them by its
    // operator (Magura V5 by Starlink): one satellite operator link, joined to the ground station.
    if !fits.is_empty() && DRONE_CLASSES.contains(&p.class.as_str())
        && fits.iter().all(|f| e.comm_model_role(f.model) == Some(storm_core::engine::comms::CommRole::Satcom)) {
        // Lot P11.6.f: a military terminal gives the military satellite operator link (MQ-9A,
        // Akinci), Starlink the commercial one; both are followed for coverage and jamming.
        let military = fits.iter().any(|f| e.comm_model_family(f.model) == Some(storm_core::engine::comms::MILSATCOM_FAMILY));
        let (key, link) = if military { ("comm:operator-milsat-link", storm_core::engine::comms::operator_milsat_link()) }
            else { ("comm:operator-satellite-link", storm_core::engine::comms::operator_satellite_link()) };
        let model = match cache.get(key) {
            Some(Some(i)) => *i,
            _ => { let i = e.add_comm_model(link); cache.insert(key.into(), Some(i)); i }
        };
        fits = vec![storm_core::engine::comms::CommFit { model, relay: false }];
    }
    // Lot P10.104: a drone without a means of its own talks to its operator.
    if fits.is_empty() && DRONE_CLASSES.contains(&p.class.as_str()) {
        let model = match cache.get("comm:operator-link") {
            Some(Some(i)) => *i,
            _ => { let i = e.add_comm_model(storm_core::engine::comms::operator_link()); cache.insert("comm:operator-link".into(), Some(i)); i }
        };
        fits.push(storm_core::engine::comms::CommFit { model, relay: false });
    }
    if fits.is_empty() { return Ok(()); }
    // Registry 27.7a: a drone steered by its operator (radio, FPV radio or fibre) holds, then
    // returns, when that link drops; the classes searching on their own are left out.
    if DRONE_CLASSES.contains(&p.class.as_str()) && !AUTONOMOUS_SEARCH_CLASSES.contains(&p.class.as_str())
        && fits.iter().any(|f| e.comm_model_family(f.model).is_some_and(storm_core::engine::comms::is_operator)) {
        e.set_link_drone(unit);
    }
    // Lot P11.6.f: a drone carrying a satellite terminal (or steered through one) is followed for
    // its satellite link: cut for two minutes, it returns.
    if DRONE_CLASSES.contains(&p.class.as_str()) {
        use storm_core::engine::comms::{MILSATCOM_FAMILY, OPERATOR_MILSAT_FAMILY, OPERATOR_SAT_FAMILY};
        let fams: Vec<u32> = fits.iter().filter_map(|f| e.comm_model_family(f.model)).collect();
        let military = fams.iter().any(|f| *f == MILSATCOM_FAMILY || *f == OPERATOR_MILSAT_FAMILY);
        if military || fams.iter().any(|f| *f == 2 || *f == OPERATOR_SAT_FAMILY) { e.set_sat_drone(unit, military); }
    }
    e.fit_comms(unit, fits)
}

/// Engine jammer from the imported ECM values: peak power in W, gain in dB, bandwidth in kHz (R-D8:
/// 50 000 for an airborne pod, 500 000 for the ALQ-99 or the SLQ-32 make 50 and 500 MHz).
pub fn jammer(x: storm_data::EcmParams) -> storm_core::engine::sense::Jammer {
    storm_core::engine::sense::Jammer { power: x.peak_power, gain_db: x.gain_db, bandwidth: (x.bandwidth * 1e3).max(1e6), on: false }
}

#[cfg(test)]
mod tests {
    use super::*;
    use storm_data::*;

    /// Lot P24 (registry 44.1): jammers of storm-dbs go by their kind, and an ecm-v1 radar jammer
    /// puts 10 W in a radar receiver for 1 kW, 10 dB over 1 GHz (stored as 1e6 kHz).
    #[test]
    fn dbs_jammers_go_by_their_kind() {
        let j = |kind: &str, f: (f64, f64)| Sensor { key: "k".into(), name: "J".into(), kind: kind.into(), range_max: None, peak_power: None,
            frequency: Some(Traced::new(f, Source::Default, Confidence::Estimated)), detail: None, reference_range: None };
        assert!(is_comm_jammer(&j("comms-jammer", (3e6, 3e9))), "above 2.6 GHz but a communications jammer");
        assert!(is_comm_jammer(&j("hf-comms-jammer", (3e6, 3e7))));
        assert!(!is_comm_jammer(&j("radar-jammer", (1e9, 2e9))), "an L-band radar jammer");
        assert!(radar_model_phys(&Sensor { range_max: Some(Traced::new(3e5, Source::Default, Confidence::Estimated)), ..j("radar-jammer", (8e9, 18e9)) }).is_none());
        let x = jammer(EcmParams { gain_db: 10.0, peak_power: 1_000.0, bandwidth: 1e6, targets: 1, pok_reduction: 0.0 });
        assert!((x.erp_in_band() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn uuvs_carry_a_side_scan_sonar_of_their_size() {
        let src = Source::Default;
        let uuv = |beam: f64| Platform { key: "u".into(), name: "uuv".into(), domain: Domain::Subsurface, class: UUV_CLASS.into(),
            nations: vec![], in_service: None, length: None, width: Some(Traced::new(beam, src.clone(), Confidence::Estimated)), height: None,
            mass: None, crew: None, max_speed: None, rcs: None, armour: Armour::default(), sensors: vec![], weapons: vec![], signatures: None, ground: None, comms: vec![], propulsion: None, fuel: None };
        assert_eq!(uuv_side_scan(&uuv(0.19)), storm_core::uuv::SideScan::HIGH_FREQUENCY);
        assert_eq!(uuv_side_scan(&uuv(0.75)), storm_core::uuv::SideScan::LOW_FREQUENCY);
        let mut e = storm_core::engine::Engine::new(1);
        e.spawn(storm_core::engine::UnitSpec { id: storm_core::engine::UnitId(1), side: 0, platform: 0, lat: 0.96, lon: 0.31, alt: -20.0, hdg: 0.0,
            max_speed: 2.0, motion: storm_core::engine::Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
        let base = storm_data::Base { format: storm_data::BASE_FORMAT, theatre: "t".into(), year: 2026, platforms: vec![uuv(0.19)], sensors: vec![], weapons: vec![],
            formations: vec![], comms: vec![], physics: Default::default(), weapon_physics: Default::default(), satellites: vec![], texts: Default::default(), nation_limits: Default::default(), damage_control: Default::default(), laser: Default::default() };
        fit_sensors(&mut e, &base, &mut Default::default(), storm_core::engine::UnitId(1), &uuv(0.19), None).unwrap();
        let fits = e.fits(storm_core::engine::UnitId(1)).to_vec();
        assert_eq!(fits.len(), 1);
        let m = e.sensor_model(fits[0].model).unwrap();
        assert!(m.kind == SensorKind::SideScan && m.range_max == 50.0 && fits[0].on);
    }

    #[test]
    fn fitted_model_and_ferry_range() {
        let src = Source::Default;
        let kt = 1852.0 / 3600.0;
        let rows: Vec<Performance> = [(0.0, 4000.0, [340.0, 470.0, 570.0, 660.0], [33.0, 41.0, 52.0, 170.0]),
                                      (4000.0, 8000.0, [340.0, 470.0, 560.0, 720.0], [29.0, 36.0, 46.0, 155.0])]
            .iter().flat_map(|&(lo, hi, s, f)| (0..4).map(move |i| Performance { alt_min: lo, alt_max: hi,
                throttle: [Throttle::Loiter, Throttle::Cruise, Throttle::Full, Throttle::Flank][i], speed: s[i] * kt, consumption: f[i] / 60.0 }))
            .collect();
        let p = Platform { key: "t".into(), name: "test fighter".into(), domain: Domain::Air, class: "dbs-category-2001".into(),
            nations: vec![], in_service: None, length: None, width: None, height: None,
            mass: Some(Traced::new(19_000.0, src.clone(), Confidence::Estimated)), crew: None, max_speed: None, rcs: None,
            armour: Armour::default(), sensors: vec![], weapons: vec![], signatures: None, ground: None, comms: vec![],
            propulsion: Some(Traced::new(vec![Engine { key: "e".into(), name: "e".into(), kind: EngineKind::Turbofan, count: 1,
                thrust_military: Some(75_000.0), thrust_afterburner: None, sfc_military: None, sfc_afterburner: None, performance: rows }], src.clone(), Confidence::Estimated)),
            fuel: Some(Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: 3200.0 }], src, Confidence::Estimated)) };
        let m = air_model(&p).unwrap();
        // No published load factor and no type code (lot M28): the default of 2.5 g.
        assert_eq!((m.bands.len(), m.n_max, m.dry_mass), (2, 2.5, 9_500.0));
        // Cruise row of band 2: 3 200 kg / 36 kg/min = 89 min at 470 kt ≈ 1 290 km; a little less
        // with the climb, a little more as the aircraft gets lighter.
        let m = AirModel { flow_factor: (1.0, 1.0), ..m };
        let (d, _) = ferry_range(&m, 6000.0, 0.0);
        assert!(d > 1_150e3 && d < 1_450e3, "{} km", d / 1000.0);
        let (lo, _) = ferry_range(&m, 300.0, 0.0);
        assert!(lo < d);
    }
}
