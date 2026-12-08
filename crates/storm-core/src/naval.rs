//! Ship and submarine motion (lot P3.3, study E5 §2).
//!
//! From the imported tables (speed and consumption per throttle, per depth band for submarines):
//! - speed follows the order with a first-order lag whose time constant grows with the ship's
//!   size; the top speed of the plant in use is reduced by the sea state for small hulls;
//! - turns are limited by a minimum turning radius proportional to the length (tactical
//!   diameter about five lengths), and need headway;
//! - fuel or energy flow is interpolated on speed in the table of the plant in use, with a
//!   hotel load when stopped;
//! - submarines choose their plant by depth: diesel at periscope/snorkel depth (recharging the
//!   battery), air-independent plant or battery deeper; nuclear plants work at any depth and
//!   use no store. The air-independent plant drives the boat at low speed only, while its store
//!   lasts; faster, or once it is empty, the battery takes over (registry 27.9). Depth changes at a limited rate that needs headway.
//!
//! Every function is pure: the new state depends only on the previous one (ADR-03).

use crate::math;
use serde::{Deserialize, Serialize};

/// What a propulsion plant draws from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Store { Fuel, Battery, Aip, Unlimited }

/// One depth band of a plant: limits (m, negative below the surface) and (speed m/s, flow /s)
/// rows sorted by speed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlantBand { pub lo: f64, pub hi: f64, pub rows: Vec<(f64, f64)> }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plant { pub store: Store, pub bands: Vec<PlantBand> }

impl Plant {
    /// Band containing depth `h`, or the nearest one.
    pub fn band(&self, h: f64) -> &PlantBand {
        let dist = |b: &PlantBand| if h < b.lo { b.lo - h } else if h > b.hi { h - b.hi } else { 0.0 };
        self.bands.iter().min_by(|a, b| dist(a).total_cmp(&dist(b))).expect("a plant has bands")
    }
    /// True when depth `h` lies inside one of the plant's bands (with 1 m of slack).
    pub fn works_at(&self, h: f64) -> bool { self.bands.iter().any(|b| h >= b.lo - 1.0 && h <= b.hi + 1.0) }
    pub fn v_max(&self, h: f64) -> f64 { self.band(h).rows.last().map(|r| r.0).unwrap_or(0.0) }
    /// Flow at speed `v` (store units per second): interpolated on speed; at rest, 20 % of the
    /// first row (hotel load).
    pub fn flow(&self, h: f64, v: f64) -> f64 {
        let r = &self.band(h).rows;
        if r.is_empty() { return 0.0; }
        if v <= r[0].0 { return r[0].1 * (0.2 + 0.8 * (v / r[0].0).max(0.0)); }
        for i in 1..r.len() {
            if v <= r[i].0 {
                let k = (v - r[i - 1].0) / (r[i].0 - r[i - 1].0).max(1e-9);
                return r[i - 1].1 + k * (r[i].1 - r[i - 1].1);
            }
        }
        r[r.len() - 1].1
    }
}

/// Motion model of one ship or submarine type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeaModel {
    pub submarine: bool,
    /// Length (m): turning radius and sea keeping.
    pub length: f64,
    /// Plants: the first that can run wins, in this order of preference by depth.
    pub plants: Vec<Plant>,
    /// Stores at full load: kg of fuel, joules for the battery (energy of the rebuilt base,
    /// `storm-tools` sea-perf and uuv-battery-v1 models) and for the air-independent store.
    pub fuel_max: f64,
    pub battery_max: f64,
    pub aip_max: f64,
    /// Deepest operating depth (m, negative) and shallowest depth of the diesel plant.
    pub max_depth: f64,
    pub snorkel: f64,
    /// Lithium-ion battery (milder Peukert effect).
    pub lithium: bool,
}

/// Dynamic state of a ship or submarine.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeaState {
    pub v: f64,
    /// Altitude (m): 0 at the surface, negative submerged.
    pub h: f64,
    pub hdg: f64,
    pub fuel: f64,
    pub battery: f64,
    pub aip: f64,
    pub vs: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeaControl { pub speed: f64, pub depth: f64, pub hdg: f64 }

/// Battery recharge time on the diesel plant (s): a full charge in about six hours of snorkelling.
pub const RECHARGE_S: f64 = 6.0 * 3600.0;
/// Peukert exponent of lead-acid batteries: drawing faster than the slowest table row costs
/// (flow / slowest flow)^(k−1) more charge. 1.2 gives the published 12.7 nm at 21 kn of a Kilo
/// whose battery lasts 400 nm at 3 kn. Lithium-ion batteries (`Store::Battery` with
/// `SeaModel::lithium`) use 1.05.
pub const PEUKERT: f64 = 1.2;
pub const PEUKERT_LI: f64 = 1.05;
/// Rate of depth change at full headway (m/s).
pub const DEPTH_RATE: f64 = 1.0;
/// Rise (m/s) of an unmanned underwater vehicle whose battery is flat, on its positive buoyancy
/// (lot P17): small survey vehicles are trimmed light so that they float up when power is lost.
/// Hypothesis H: buoyancy about 1 % of the weight (3.6 N for the 37 kg REMUS 100) against the
/// broadside drag of the hull rising level (C_D 1 on length times diameter, 0.35 m²), terminal
/// speed sqrt(2 F / (rho C_D A)) ≈ 0.14 m/s.
pub const BUOYANT_ASCENT: f64 = 0.14;

/// Effective fetch of the Baltic (m): waves rarely grow over more than a few hundred kilometres.
pub const BALTIC_FETCH: f64 = 250_000.0;
/// Registry 27.6: effective fetch of the Black Sea (m). The basin spans about 1 175 km from east
/// to west and 260 to 600 km from north to south; hypothesis H, 400 km, between its width and
/// its length (winds blow along every axis).
pub const BLACK_SEA_FETCH: f64 = 400_000.0;
/// Registry 27.6: effective fetch of the open sea (m), every other theatre. Hypothesis H, 2 000 km:
/// a mid-latitude storm's fetch; with it the Pierson–Moskowitz fully developed sea governs up to
/// winds of about 30 m/s (fetch-limited JONSWAP and fully developed seas meet at F ≈ 2 300 U², F in m and U in m/s).
pub const OPEN_SEA_FETCH: f64 = 2_000_000.0;
/// Registry 27.6: shipping noise spectrum level at 100 Hz (dB re 1 µPa²/Hz), by basin, after the
/// shipping curves of Wenz (1962, about 60 light, 70 moderate, 75–80 heavy). Baltic: heavy (one of
/// the busiest seas, some 2 000 ships under way at any time, the value used so far); Black Sea:
/// hypothesis H, moderate (traffic through the Bosporus and to its ports, much thinner than the
/// Baltic's); open sea: hypothesis H, 65, between light and moderate (distant shipping).
pub const BALTIC_SHIPPING_DB: f64 = 75.0;
pub const BLACK_SEA_SHIPPING_DB: f64 = 70.0;
pub const OPEN_SEA_SHIPPING_DB: f64 = 65.0;

/// Registry 27.6: sea basin of a point, for the fetch of its waves and its shipping noise. Broad
/// boxes (the same as the seabed of `navalops::side_scan_bed`): Baltic 53–66° N, 9–31° E; Black
/// Sea 40.5–47.5° N, 27–42° E; open sea elsewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basin { Baltic, BlackSea, Open }

impl Basin {
    /// Basin of a point (radians).
    pub fn at(lat: f64, lon: f64) -> Basin {
        let (la, lo) = (lat / math::DEG, lon / math::DEG);
        if (53.0..=66.0).contains(&la) && (9.0..=31.0).contains(&lo) { return Basin::Baltic; }
        if (40.5..=47.5).contains(&la) && (27.0..=42.0).contains(&lo) { return Basin::BlackSea; }
        Basin::Open
    }
    /// Effective fetch of the basin's waves (m).
    pub fn fetch(self) -> f64 {
        match self { Basin::Baltic => BALTIC_FETCH, Basin::BlackSea => BLACK_SEA_FETCH, Basin::Open => OPEN_SEA_FETCH }
    }
    /// Shipping noise spectrum level at 100 Hz (dB re 1 µPa²/Hz).
    pub fn shipping_db(self) -> f64 {
        match self { Basin::Baltic => BALTIC_SHIPPING_DB, Basin::BlackSea => BLACK_SEA_SHIPPING_DB, Basin::Open => OPEN_SEA_SHIPPING_DB }
    }
}

/// Significant wave height (m) raised by a 10 m wind `u10` (m/s) over a fetch (m): the smaller of
/// the fully developed sea (Pierson–Moskowitz, Hs = 0.21 U19.5²/g, U19.5 ≈ 1.07 U10) and the
/// fetch-limited sea (JONSWAP, g·Hs/U² = 0.0016 (g·F/U²)^½).
pub fn wave_height(u10: f64, fetch: f64) -> f64 {
    let u = u10.max(0.0);
    let g = crate::flight::G;
    let pm = 0.21 * (1.07 * u) * (1.07 * u) / g;
    let limited = 0.0016 * u * crate::math::sqrt(fetch / g);
    pm.min(limited)
}

/// Douglas sea state (0–9, continuous) of a significant wave height (m): class limits 0, 0.1,
/// 0.5, 1.25, 2.5, 4, 6, 9, 14 m, linear inside a class.
pub fn douglas(hs: f64) -> f64 {
    const LIM: [f64; 9] = [0.0, 0.1, 0.5, 1.25, 2.5, 4.0, 6.0, 9.0, 14.0];
    for k in 1..LIM.len() {
        if hs < LIM[k] { return (k - 1) as f64 + (hs - LIM[k - 1]) / (LIM[k] - LIM[k - 1]); }
    }
    9.0
}

/// Sea state raised by a 10 m wind (m/s) at a point (radians), over the fetch of its basin.
pub fn sea_state(u10: f64, lat: f64, lon: f64) -> f64 { douglas(wave_height(u10, Basin::at(lat, lon).fetch())) }

/// Share of the top speed a hull of `length` keeps in sea state `ss` (Douglas 0–9): none lost up to
/// 3 + length/50, then 15 % per step, never below 30 %.
pub fn sea_speed_factor(ss: f64, length: f64) -> f64 {
    let limit = 3.0 + length / 50.0;
    (1.0 - 0.15 * (ss - limit).max(0.0)).max(0.3)
}

impl SeaModel {
    /// A submarine on battery alone, with no fuel nor air-independent store to recharge it: an
    /// unmanned underwater vehicle (lot P17). Manned submarines all carry diesels, an
    /// air-independent plant or a reactor (`Store::Unlimited`).
    pub fn battery_only(&self) -> bool {
        self.submarine && self.fuel_max <= 0.0 && self.aip_max <= 0.0 && !self.plants.is_empty() && self.plants.iter().all(|p| p.store == Store::Battery)
    }
    /// Plant in use at depth `h` with the stores of `s`, at the speed of `s`: see [`Self::plant_for`].
    pub fn plant(&self, s: &SeaState) -> Option<&Plant> { self.plant_for(s, s.v) }

    /// Plant driving the boat at `speed` (m/s) at depth `h` with the stores of `s`: nuclear or surface
    /// plant within its bands, then air-independent, then battery. Registry 27.9: the
    /// air-independent plant only drives the boat up to its own top speed (the published AIP patrol
    /// speed, or the speed its published power reaches); asked to go faster, the submarine runs on
    /// its battery while it holds charge, and falls back on the air-independent plant when it is flat.
    pub fn plant_for(&self, s: &SeaState, speed: f64) -> Option<&Plant> {
        let p = self.plant_by_store(s);
        if let Some(a) = p && self.submarine && a.store == Store::Aip && speed > a.v_max(s.h) + 1e-6
            && let Some(b) = self.plants.iter().find(|q| q.store == Store::Battery && s.battery > 0.0 && q.works_at(s.h)) {
            return Some(b);
        }
        p
    }

    fn plant_by_store(&self, s: &SeaState) -> Option<&Plant> {
        let has = |p: &Plant| match p.store {
            Store::Fuel => s.fuel > 0.0, Store::Battery => s.battery > 0.0, Store::Aip => s.aip > 0.0, Store::Unlimited => true,
        };
        let order = [Store::Unlimited, Store::Fuel, Store::Aip, Store::Battery];
        order.iter().find_map(|st| self.plants.iter().find(|p| p.store == *st && has(p) && (!self.submarine || p.works_at(s.h))))
            // A surface ship's band does not depend on depth: any plant with something left.
            .or_else(|| if self.submarine { None } else { order.iter().find_map(|st| self.plants.iter().find(|p| p.store == *st && has(p))) })
    }

    /// Time constant (s) of speed changes: 30 s for a 50 m hull, growing with length, 30 s to 5 min.
    pub fn tau(&self) -> f64 { (30.0 * self.length / 50.0).clamp(30.0, 300.0) }
    /// Minimum turning radius (m): half a tactical diameter of five lengths.
    pub fn turn_radius(&self) -> f64 { (2.5 * self.length).max(10.0) }
}

/// One step of `dt` seconds; `ss` is the sea state (Douglas). A pure function of the previous state.
pub fn step(m: &SeaModel, s: &SeaState, c: &SeaControl, ss: f64, dt: f64) -> SeaState {
    let plant = m.plant_for(s, c.speed);
    // Surface (and periscope depth) speed is limited by the sea; deep submarines are not.
    let sea = if s.h > -20.0 { sea_speed_factor(ss, m.length) } else { 1.0 };
    let vmax = plant.map(|p| p.v_max(s.h)).unwrap_or(0.0) * sea;
    let target = c.speed.clamp(0.0, vmax);
    let v = (s.v + (target - s.v) * (dt / m.tau()).min(1.0)).max(0.0);
    // Turn: proportional to the heading error, within V / R_min.
    let w_max = v / m.turn_radius();
    let err = crate::flight::angle_diff(s.hdg, c.hdg);
    let turn = (0.3 * err).clamp(-w_max, w_max);
    // Depth: submarines only, with headway (half rate at 1 m/s, full from 2 m/s).
    let mut vs = 0.0;
    if m.submarine && s.battery <= 0.0 && m.battery_only() {
        // Lot P17: an unmanned vehicle with a flat battery floats up to the surface, without
        // headway; a manned submarine keeps its depth (trimmed neutral).
        if s.h < 0.0 { vs = BUOYANT_ASCENT.min(-s.h / dt.max(1e-9)); }
    } else if m.submarine {
        let want = c.depth.clamp(m.max_depth, 0.0);
        let rate = DEPTH_RATE * (v / 2.0).clamp(0.25, 1.0);
        vs = (0.02 * (want - s.h)).clamp(-rate, rate);
    }
    let h = (s.h + vs * dt).clamp(m.max_depth.min(0.0), 0.0);
    let mut n = SeaState { v, h, hdg: math::wrap_tau(s.hdg + turn * dt), vs, ..*s };
    if let Some(p) = plant {
        let used = p.flow(s.h, v) * dt;
        match p.store {
            Store::Fuel => {
                n.fuel = (s.fuel - used).max(0.0);
                // Diesel-electric submarine snorkelling: the diesels recharge the battery.
                if m.submarine && m.battery_max > 0.0 { n.battery = (s.battery + m.battery_max * dt / RECHARGE_S).min(m.battery_max); }
            }
            Store::Battery => {
                let slowest = p.bands.iter().filter_map(|b| b.rows.first().map(|r| r.1)).fold(f64::INFINITY, f64::min);
                let k = if m.lithium { PEUKERT_LI } else { PEUKERT };
                let rate = p.flow(s.h, v);
                let extra = if slowest > 0.0 && rate > slowest { math::pow(rate / slowest, k - 1.0) } else { 1.0 };
                n.battery = (s.battery - used * extra).max(0.0);
            }
            // Registry 27.9: the store burns as the power drawn (rows of the plant). Hypothesis H: the
            // air-independent plant does not recharge the battery (published on some boats, never
            // quantified in the admitted sources).
            Store::Aip => n.aip = (s.aip - used).max(0.0),
            Store::Unlimited => {}
        }
    }
    n
}

#[cfg(test)]
pub(crate) fn test_kilo() -> SeaModel {
    const KT: f64 = 1852.0 / 3600.0;
    let rows = |v: &[(f64, f64)]| v.iter().map(|&(s, f)| (s * KT, f / 60.0)).collect::<Vec<_>>();
    SeaModel {
        submarine: true, length: 73.0,
        plants: vec![
            Plant { store: Store::Fuel, bands: vec![PlantBand { lo: -20.0, hi: 0.0, rows: rows(&[(5.0, 3.0), (7.0, 3.3), (11.0, 6.4)]) }] },
            Plant { store: Store::Battery, bands: vec![
                PlantBand { lo: -240.0, hi: -20.0, rows: rows(&[(3.0, 1.0), (5.0, 4.0), (12.0, 25.0), (20.0, 85.0)]) },
                PlantBand { lo: -20.0, hi: 0.0, rows: rows(&[(3.0, 1.0), (5.0, 4.0), (11.0, 25.0)]) }] },
        ],
        fuel_max: 200_000.0, battery_max: 8000.0, aip_max: 0.0, max_depth: -240.0, snorkel: -20.0, lithium: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KT: f64 = 1852.0 / 3600.0;

    fn frigate() -> SeaModel {
        SeaModel { submarine: false, length: 130.0, fuel_max: 500_000.0, battery_max: 0.0, aip_max: 0.0, max_depth: 0.0, snorkel: 0.0, lithium: false,
            plants: vec![Plant { store: Store::Fuel, bands: vec![PlantBand { lo: 0.0, hi: 0.0,
                rows: vec![(5.0 * KT, 1.0 / 60.0), (18.0 * KT, 2.0 / 60.0), (28.0 * KT, 4.0 / 60.0), (30.0 * KT, 6.0 / 60.0)] }] }] }
    }

    fn run(m: &SeaModel, s: SeaState, c: SeaControl, ss: f64, secs: f64) -> SeaState {
        let mut s = s;
        for _ in 0..(secs * 10.0) as usize { s = step(m, &s, &c, ss, 0.1); }
        s
    }

    fn rest(m: &SeaModel) -> SeaState { SeaState { v: 0.0, h: 0.0, hdg: 0.0, fuel: m.fuel_max, battery: m.battery_max, aip: m.aip_max, vs: 0.0 } }

    #[test]
    fn ship_accelerates_turns_and_burns_fuel() {
        let m = frigate();
        let s = run(&m, rest(&m), SeaControl { speed: 18.0 * KT, depth: 0.0, hdg: 0.0 }, 0.0, 60.0);
        assert!(s.v > 5.0 * KT && s.v < 18.0 * KT, "lag: {} kt", s.v / KT);
        let s = run(&m, s, SeaControl { speed: 18.0 * KT, depth: 0.0, hdg: 0.0 }, 0.0, 600.0);
        assert!((s.v - 18.0 * KT).abs() < 0.05);
        // 2 kg/min at 18 kt.
        let f0 = s.fuel;
        let s2 = run(&m, s, SeaControl { speed: 18.0 * KT, depth: 0.0, hdg: 0.0 }, 0.0, 60.0);
        assert!((f0 - s2.fuel - 2.0).abs() < 0.01);
        // Turn rate at 18 kt with R = 325 m: about 1.6 °/s.
        let s3 = step(&m, &s, &SeaControl { speed: 18.0 * KT, depth: 0.0, hdg: 3.0 }, 0.0, 0.1);
        let rate = (s3.hdg - s.hdg) / 0.1 / math::DEG;
        assert!(rate > 1.4 && rate < 1.8, "{rate} °/s");
    }

    #[test]
    fn sea_state_from_wind() {
        let (la, lo) = (55.0 * math::DEG, 19.0 * math::DEG);
        assert_eq!(sea_state(0.0, la, lo), 0.0);
        // Force 4 (7 m/s): slight sea; force 8 (19 m/s): fetch-limited on the Baltic, about 4.7 m.
        assert!((sea_state(7.0, la, lo) - 3.0).abs() < 0.6, "{}", sea_state(7.0, la, lo));
        assert!((wave_height(19.0, BALTIC_FETCH) - 4.8).abs() < 0.3, "{}", wave_height(19.0, BALTIC_FETCH));
        assert!(sea_state(19.0, la, lo) > 5.0 && sea_state(19.0, la, lo) < 6.0);
    }

    #[test]
    fn fetch_and_shipping_follow_the_theatre() {
        // Registry 27.6: Baltic, Black Sea (off Sevastopol), open Atlantic.
        let d = math::DEG;
        let (baltic, black, open) = (Basin::at(55.0 * d, 19.0 * d), Basin::at(44.0 * d, 33.0 * d), Basin::at(45.0 * d, -20.0 * d));
        assert_eq!((baltic, black, open), (Basin::Baltic, Basin::BlackSea, Basin::Open));
        // Force 8: the longer the fetch, the higher the sea; the open sea is fully developed.
        let hs = |b: Basin| wave_height(19.0, b.fetch());
        assert!(hs(baltic) < hs(black) && hs(black) < hs(open), "{} {} {}", hs(baltic), hs(black), hs(open));
        assert!((hs(open) - 0.21 * (1.07 * 19.0) * (1.07 * 19.0) / crate::flight::G).abs() < 1e-9);
        assert!(sea_state(19.0, 45.0 * d, -20.0 * d) > sea_state(19.0, 55.0 * d, 19.0 * d));
        // Shipping: heavy in the Baltic, less elsewhere; it shows below 1 kHz.
        let amb = |b: Basin| crate::acoustic::ambient_spectrum(100.0, 1.0, b.shipping_db());
        assert!(amb(baltic) > amb(black) + 3.0 && amb(black) > amb(open) + 3.0);
        assert_eq!(crate::acoustic::ambient_spectrum(3000.0, 1.0, BALTIC_SHIPPING_DB), crate::acoustic::ambient_spectrum(3000.0, 1.0, OPEN_SEA_SHIPPING_DB));
    }

    #[test]
    fn sea_state_slows_small_hulls() {
        assert_eq!(sea_speed_factor(4.0, 130.0), 1.0);
        assert!((sea_speed_factor(6.0, 30.0) - 0.64).abs() < 0.01);
        let m = SeaModel { length: 30.0, ..frigate() };
        let s = run(&m, rest(&m), SeaControl { speed: 40.0, depth: 0.0, hdg: 0.0 }, 6.0, 1200.0);
        assert!((s.v - 0.64 * 30.0 * KT).abs() < 0.2, "{} kt", s.v / KT);
    }

    #[test]
    fn submarine_plants_by_depth_and_recharge() {
        let m = test_kilo();
        // Deep: on battery.
        let mut s = SeaState { h: -100.0, battery: 4000.0, ..rest(&m) };
        s = run(&m, s, SeaControl { speed: 3.0 * KT, depth: -100.0, hdg: 0.0 }, 0.0, 600.0);
        assert!(s.battery < 4000.0 && s.fuel == m.fuel_max);
        // 1 unit/min at 3 kt: 8 000 units ≈ 133 h ≈ 400 nm (the published Kilo figure).
        assert!((m.plants[1].flow(-100.0, 3.0 * KT) * 60.0 - 1.0).abs() < 1e-9);
        // Rising to snorkel depth: diesels run and recharge the battery.
        let b0 = s.battery;
        s = run(&m, s, SeaControl { speed: 7.0 * KT, depth: -10.0, hdg: 0.0 }, 0.0, 1800.0);
        assert!((s.h + 10.0).abs() < 1.0, "{}", s.h);
        assert!(s.fuel < m.fuel_max && s.battery > b0 - 50.0);
        // Never below the test depth, never above the surface.
        s = run(&m, s, SeaControl { speed: 5.0 * KT, depth: -1000.0, hdg: 0.0 }, 0.0, 3600.0);
        assert!(s.h >= -240.0 && s.h < -200.0);
        // Full speed on battery: the Peukert effect shortens the run (≈ 12 nm at 20 kt, not 31).
        let mut f = SeaState { v: 20.0 * KT, h: -100.0, battery: 8000.0, ..rest(&m) };
        let mut dist = 0.0;
        while f.battery > 0.0 { f = step(&m, &f, &SeaControl { speed: 20.0 * KT, depth: -100.0, hdg: 0.0 }, 0.0, 1.0); dist += f.v; }
        assert!(dist / 1852.0 > 11.0 && dist / 1852.0 < 14.5, "{} nm", dist / 1852.0);
        // Battery flat at depth: no plant, speed decays to 0.
        s.battery = 0.0;
        s = run(&m, s, SeaControl { speed: 5.0 * KT, depth: -200.0, hdg: 0.0 }, 0.0, 900.0);
        assert!(s.v < 0.1);
        // A manned submarine is not a battery-only vehicle: it stays deep (lot P17).
        assert!(!m.battery_only() && s.h < -150.0, "{}", s.h);
    }

    #[test]
    fn a_battery_only_vehicle_floats_up_when_its_battery_is_flat() {
        let m = SeaModel { submarine: true, length: 1.85, fuel_max: 0.0, battery_max: 4.0e6, aip_max: 0.0, max_depth: -100.0, snorkel: 0.0, lithium: true,
            plants: vec![Plant { store: Store::Battery, bands: vec![PlantBand { lo: -100.0, hi: 0.0, rows: vec![(0.5, 20.0), (2.0, 60.0)] }] }] };
        assert!(m.battery_only());
        // Charged: it holds the ordered depth.
        let s = SeaState { v: 1.5, h: -50.0, battery: 4.0e6, ..rest(&m) };
        let c = SeaControl { speed: 1.5, depth: -50.0, hdg: 0.0 };
        let held = run(&m, s, c, 0.0, 120.0);
        assert!((held.h + 50.0).abs() < 0.5 && held.battery > 0.0);
        // Flat: no headway, yet it rises at the buoyant rate and stays at the surface.
        let flat = SeaState { battery: 0.0, ..s };
        let up = run(&m, flat, c, 0.0, 100.0);
        assert!((up.h - (-50.0 + 100.0 * BUOYANT_ASCENT)).abs() < 0.01, "{}", up.h);
        let top = run(&m, up, c, 0.0, 600.0);
        assert!(top.h == 0.0 && top.v < 0.01, "{top:?}");
    }

    #[test]
    fn an_aip_submarine_patrols_on_its_plant_then_on_battery() {
        // Registry 27.9: a Gotland-like boat, AIP plant up to 5 kn, battery up to 20 kn.
        let mut m = test_kilo();
        m.plants.insert(1, Plant { store: Store::Aip, bands: vec![PlantBand { lo: -240.0, hi: 0.0,
            rows: vec![(2.5 * KT, 0.2 / 60.0), (5.0 * KT, 1.6 / 60.0)] }] });
        m.aip_max = 1000.0;
        // Slow and deep: the AIP store burns, the battery holds.
        let s = SeaState { v: 4.0 * KT, h: -100.0, ..rest(&m) };
        let slow = run(&m, s, SeaControl { speed: 4.0 * KT, depth: -100.0, hdg: 0.0 }, 0.0, 600.0);
        assert!(slow.aip < m.aip_max && slow.battery == m.battery_max, "{slow:?}");
        assert_eq!(m.plant(&slow).map(|p| p.store), Some(Store::Aip));
        // Faster than the AIP plant: on battery, the AIP store untouched.
        let fast = run(&m, slow, SeaControl { speed: 12.0 * KT, depth: -100.0, hdg: 0.0 }, 0.0, 600.0);
        assert!((fast.v - 12.0 * KT).abs() < 0.1 && fast.battery < m.battery_max && fast.aip == slow.aip, "{fast:?}");
        assert_eq!(m.plant(&fast).map(|p| p.store), Some(Store::Battery));
        // AIP store empty: back on battery at patrol speed.
        let dry = run(&m, SeaState { aip: 0.0, ..slow }, SeaControl { speed: 4.0 * KT, depth: -100.0, hdg: 0.0 }, 0.0, 600.0);
        assert!(dry.battery < m.battery_max && dry.aip == 0.0);
        // Battery flat, AIP left: the AIP plant holds 5 kn at most.
        let flat = run(&m, SeaState { battery: 0.0, ..slow }, SeaControl { speed: 12.0 * KT, depth: -100.0, hdg: 0.0 }, 0.0, 1200.0);
        assert!((flat.v - 5.0 * KT).abs() < 0.05 && flat.aip < slow.aip, "{} kt", flat.v / KT);
        // At snorkel depth the diesels still take over (and recharge the battery).
        let up = SeaState { h: -10.0, battery: 4000.0, ..slow };
        assert_eq!(m.plant_for(&up, 4.0 * KT).map(|p| p.store), Some(Store::Fuel));
    }
}
