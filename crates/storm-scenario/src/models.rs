//! Engine motion models built from the compiled equipment base (lot P3.2).
//!
//! The engine (`storm-core`) knows nothing of the base: each aircraft type gets an
//! `AirModel` fitted here on its DB3K performance tables, stored with the scenario.

use storm_core::flight::{AirModel, BandInput, Wing};
use storm_core::naval::{Plant, PlantBand, SeaModel, Store};
use storm_core::ground::GroundModel;
use storm_data::{Domain, EngineKind, FuelKind, Platform, Throttle};

/// Correction of the DB3K fuel flows of jet aircraft (decision of P, 18/11/2026): the tables give
/// ranges 20 to 45 % above published figures. Factors at sea level and from 9 000 m up, fitted
/// with `storm calibrate` on the calibration half of `data/validation-ranges.toml` (10 % reserve)
/// and checked on the other half.
pub const JET_FLOW_FACTOR: (f64, f64) = (1.37, 1.14);

/// Structural load factor by DB3K aircraft type (EnumAircraftType): fighters 8, attack and
/// trainers 7, bombers 3, helicopters 3, everything else (transport, tanker, AEW, patrol) 2.5.
pub fn load_factor(p: &Platform) -> f64 {
    if p.class == "db3k-category-2003" { return 3.0; }
    match p.db3k_type.unwrap_or(0) {
        2001 | 2002 | 2101 => 8.0,
        3001 | 3002 | 3401 | 8101..=8103 => 7.0,
        3101 => 3.0,
        _ => 2.5,
    }
}

/// Flight model of an aircraft platform, when its base record holds an aviation engine table.
/// Mass without fuel: half the maximum take-off mass (fighters: empty + pilot + a light load;
/// transports: empty + a medium payload), documented estimate until P0.7 recalibration.
pub fn air_model(p: &Platform) -> Option<AirModel> {
    if p.domain != Domain::Air { return None; }
    let engines = &p.propulsion.as_ref()?.value;
    let e = engines.iter().find(|e| e.kind.fuel().is_some_and(|k| k.contains(&FuelKind::Aviation)) && !e.performance.is_empty())?;
    let fuel: f64 = p.fuel.as_ref()?.value.iter().filter(|t| t.kind == FuelKind::Aviation).map(|t| t.capacity).sum();
    if fuel <= 0.0 { return None; }
    let wing = if p.class == "db3k-category-2003" || e.kind == EngineKind::Turboshaft { Wing::Rotary } else { Wing::Fixed };
    // Group the rows by band, in the base order (band, then throttle).
    let mut bands: Vec<BandInput> = Vec::new();
    for r in &e.performance {
        let same = bands.last().is_some_and(|b| b.lo == r.alt_min && b.hi == r.alt_max);
        if !same { bands.push(BandInput { lo: r.alt_min, hi: r.alt_max, rows: vec![], has_flank: false }); }
        let b = bands.last_mut().expect("just pushed");
        b.rows.push((r.speed, r.consumption));
        if r.throttle == Throttle::Flank { b.has_flank = true; }
    }
    let mtow = p.mass.as_ref().map(|t| t.value).unwrap_or(2.0 * fuel);
    let dry = (0.5 * mtow).min(mtow - fuel).max(0.25 * mtow);
    let jet = matches!(e.kind, EngineKind::Turbofan | EngineKind::Turbojet);
    AirModel::fit(wing, &bands, e.thrust_military, dry, fuel, load_factor(p))
        .map(|m| AirModel { flow_factor: if jet { JET_FLOW_FACTOR } else { (1.0, 1.0) }, ..m })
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

/// Ship or submarine model from the base record: one plant per DB3K engine set (electric →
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

/// Wheeled ground classes (WinSPMBT vocabulary); every other vehicle class is taken as tracked.
/// Tracked families that DB3K files under wheeled-looking classes ("Light APC", "APC"). Provisional:
/// the running gear is not yet a field of the base.
pub const TRACKED_FAMILIES: [&str; 4] = ["BMP-", "BMD-", "MT-LB", "M113"];
pub const WHEELED: [&str; 8] = ["APC (Wheel)", "Light APC", "Scout Vehicle", "Armoured Car", "Heavy Armoured Car", "Truck", "Radar Vehicle", "APC"];

/// Ground vehicle model from the base record (not for CMO groups nor towed pieces).
pub fn ground_model(p: &Platform) -> Option<GroundModel> {
    if p.domain != Domain::Ground || p.class.starts_with("db3k-group-") || matches!(p.class.as_str(), "Towed Artillery" | "Mortar") { return None; }
    let tracked = TRACKED_FAMILIES.iter().any(|f| p.name.starts_with(f))
        || !(p.class.contains("Wheel") || WHEELED.contains(&p.class.as_str()));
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

#[cfg(test)]
mod tests {
    use super::*;
    use storm_data::*;

    #[test]
    fn fitted_model_and_ferry_range() {
        let src = Source::Default;
        let kt = 1852.0 / 3600.0;
        let rows: Vec<Performance> = [(0.0, 4000.0, [340.0, 470.0, 570.0, 660.0], [33.0, 41.0, 52.0, 170.0]),
                                      (4000.0, 8000.0, [340.0, 470.0, 560.0, 720.0], [29.0, 36.0, 46.0, 155.0])]
            .iter().flat_map(|&(lo, hi, s, f)| (0..4).map(move |i| Performance { alt_min: lo, alt_max: hi,
                throttle: [Throttle::Loiter, Throttle::Cruise, Throttle::Full, Throttle::Flank][i], speed: s[i] * kt, consumption: f[i] / 60.0 }))
            .collect();
        let p = Platform { key: "t".into(), name: "test fighter".into(), domain: Domain::Air, class: "db3k-category-2001".into(),
            nations: vec![], in_service: None, length: None, width: None, height: None,
            mass: Some(Traced::new(19_000.0, src.clone(), Confidence::Estimated)), crew: None, max_speed: None, rcs: None,
            armour: Armour::default(), sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: Some(2001),
            propulsion: Some(Traced::new(vec![Engine { key: "e".into(), name: "e".into(), kind: EngineKind::Turbofan, count: 1,
                thrust_military: Some(75_000.0), thrust_afterburner: None, sfc_military: None, sfc_afterburner: None, performance: rows }], src.clone(), Confidence::Estimated)),
            fuel: Some(Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: 3200.0 }], src, Confidence::Estimated)) };
        let m = air_model(&p).unwrap();
        assert_eq!((m.bands.len(), m.n_max, m.dry_mass), (2, 8.0, 9_500.0));
        // Cruise row of band 2: 3 200 kg / 36 kg/min = 89 min at 470 kt ≈ 1 290 km; a little less
        // with the climb, a little more as the aircraft gets lighter.
        let m = AirModel { flow_factor: (1.0, 1.0), ..m };
        let (d, _) = ferry_range(&m, 6000.0, 0.0);
        assert!(d > 1_150e3 && d < 1_450e3, "{} km", d / 1000.0);
        let (lo, _) = ferry_range(&m, 300.0, 0.0);
        assert!(lo < d);
    }
}
