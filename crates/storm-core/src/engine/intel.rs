//! Space intelligence (lot P11.4): requests of the player over an area, shots taken by the
//! imaging satellites of his side on their passes, products delivered after a delay; electronic
//! intelligence collected on every pass of the listening satellites.
//!
//! Decisions of P (28/11/2026): a quota per satellite and per pass; three delays, 15 min, 1 h and
//! 4 h; the product holds contacts, a report and an image composed by the interface; at night an
//! optical satellite sees only through an infrared channel (published or estimated), at a coarser
//! resolution; clouds stop every optical shot, infrared included.
//!
//! The shot is a picture frozen at its instant: one look at the units inside the scene, never a
//! track. Its contacts live in the product, not in the tactical picture (a picture track would be
//! dropped long before a four-hour product arrives). Nothing here moves a unit: with no request
//! and no listening satellite, the fingerprint is the one of before.

use super::sense::{self, Class};
use super::space::{ecef, elevation, site, Space, SpaceCache};
use super::{Engine, Motion, Task, Unit};
use crate::math::{self, DEG};
use crate::rng::{uniform, Stream};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};

/// Shots of one satellite on one pass (space-shots-v1, a rule of STORM): an agile optical
/// satellite points at three scenes, a radar at two.
pub const SHOTS_OPTICAL: u32 = 3;
pub const SHOTS_RADAR: u32 = 2;
/// Lowest elevation of the satellite seen from the scene (rad): 45° for an optical camera (about
/// 40° off nadir from 500 to 800 km), 35° for a radar.
pub const LOOK_OPTICAL: f64 = 45.0 * DEG;
pub const LOOK_RADAR: f64 = 35.0 * DEG;
/// Delay from the shot to the product (s), by priority: urgent, priority, routine (choice of P).
pub const DELAYS: [f64; 3] = [15.0 * 60.0, 3600.0, 4.0 * 3600.0];
/// A request not served within this time is dropped (s).
pub const REQUEST_LIFE_S: f64 = 24.0 * 3600.0;
/// Earliest shot after a request (s): the plan goes up to the satellite.
const LEAD_S: f64 = 120.0;
/// Cloud cover above which an optical shot fails.
pub const CLOUD_LIMIT: f64 = 0.5;
/// Electronic intelligence and ocean surveillance: products at the "priority" delay.
pub const SIGINT_PRIORITY: u8 = 1;
/// Listening satellites (sigint-sat-v1, a rule of STORM: their receivers are not published):
/// receiver gain 20 dBi from 500 MHz up (radars), 6 dBi below (radios); sensitivity -100 dBm;
/// heard above 5° of elevation. A radar points its main lobe up to 30° above the horizon, a
/// satellite higher up hears only its sidelobes, 25 dB lower; outside the sector it scans, 30 dB.
const SIGINT_ELEV: f64 = 5.0 * DEG;
const SIGINT_GAIN_HIGH: f64 = 20.0;
const SIGINT_GAIN_LOW: f64 = 6.0;
const SIGINT_SENS_DBM: f64 = -100.0;
const RADAR_COVER: f64 = 30.0 * DEG;
const RADAR_SIDELOBE_DB: f64 = 25.0;
/// Location error (m, about 2 sigma) of an emitter: 10 km at the threshold, shrinking with the
/// square root of the signal-to-threshold ratio, 1 km at best.
const SIGINT_ERR_MAX: f64 = 10_000.0;
const SIGINT_ERR_MIN: f64 = 1_000.0;
/// Ocean surveillance radar (ocean-radar-v1, a rule of STORM): ships within 250 km of the ground
/// track of the pass (a swath 500 km wide), found with a chance that grows with their radar cross-section (none
/// under 1 m², one in two at 10 m², all from 100 m²), located to 1 km.
const OCEAN_RADIUS: f64 = 250_000.0;
const OCEAN_ERROR: f64 = 1_000.0;
/// Pixels across the critical dimension of an object (sat-imaging-niirs-v1, a rule of STORM):
/// detection, recognition of its kind, identification of its type. Anchored on the civil NIIRS
/// scale for a vehicle (3.5 m): detected from about 3.5 m of resolution (levels 3-4), tank told
/// from truck about 1.2 m (level 5), type identified about 0.5 m (levels 6-7).
const PX_DETECT: f64 = 1.0;
const PX_CLASSIFY: f64 = 3.0;
const PX_IDENTIFY: f64 = 7.0;
/// A radar image is read like an optical one 1.5 times coarser; a moving vehicle is smeared.
const RADAR_READ: f64 = 1.5;
const MOVING: f64 = 1.0;

/// The sensor behind a shot or a product.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sensor { Optical, Radar, Sigint, Ocean }

/// What an imaging or listening satellite carries (from the base, at the start).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SatSensor {
    pub sensor: Option<Sensor>,
    /// Ground resolution by day and at night (infrared channel), and scene width (m).
    pub resolution: Option<f64>,
    pub night_resolution: Option<f64>,
    pub swath: Option<f64>,
}

impl SatSensor {
    /// Shots allowed per pass.
    pub fn quota(&self) -> u32 { match self.sensor { Some(Sensor::Optical) => SHOTS_OPTICAL, Some(Sensor::Radar) => SHOTS_RADAR, _ => 0 } }
    fn imaging(&self) -> bool { matches!(self.sensor, Some(Sensor::Optical | Sensor::Radar)) && self.resolution.is_some_and(|r| r > 0.0) }
}

/// Sensor of a satellite category.
pub fn sensor_of(category: &str) -> Option<Sensor> {
    match category {
        "imint-optical-satellite" => Some(Sensor::Optical),
        "imint-radar-satellite" => Some(Sensor::Radar),
        "sigint-satellite" => Some(Sensor::Sigint),
        "ocean-surveillance-satellite" => Some(Sensor::Ocean),
        _ => None,
    }
}

/// Where a request stands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ReqState {
    /// Waiting for a satellite: a shot is planned, or none is free yet.
    Pending,
    /// Shot taken (product `product`).
    Done { product: u32 },
    /// No satellite of the side can see the area within 24 hours.
    Refused,
    /// Not served within 24 hours.
    Expired,
    Cancelled,
}

/// The planned shot of a request: satellite, time (Unix s), elevation (rad), by night.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan { pub sat: u32, pub t: f64, pub elev: f64, pub night: bool }

/// A request of a side over a circle (centre in rad, radius in m).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: u32,
    pub side: u8,
    pub lat: f64,
    pub lon: f64,
    pub radius: f64,
    /// 0 urgent, 1 priority, 2 routine.
    pub priority: u8,
    /// Unix time it was made.
    pub created: f64,
    pub state: ReqState,
    pub plan: Option<Plan>,
    /// Optical shots lost to the clouds so far.
    pub clouded: u32,
}

/// One object seen in a shot: position with its error radius (m), what was made out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeenObject {
    pub lat: f64,
    pub lon: f64,
    pub error: f64,
    pub class: Class,
    /// Domain bit (LAND, SURFACE; AIR for an aircraft on the ground).
    pub domain: u8,
    /// Platform index: shown only when identified (the kind is shown when classified).
    pub platform: u32,
    pub moving: bool,
    /// Engine bookkeeping, never shown.
    pub src: super::UnitId,
}

/// Why a shot gave nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Ok,
    Clouds,
    /// Lot P11.8: an optical satellite dazzled by a laser.
    Dazzled,
    /// Lot P11.8: the satellite's links jammed over the scene.
    Jammed,
    /// Lot P11.8: no ground station of the side left to receive it.
    NoStation,
}

/// A product: the shot, its conditions and what it holds. Visible to its side from `ready`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub id: u32,
    pub side: u8,
    pub request: Option<u32>,
    pub sat: u32,
    pub sensor: Sensor,
    /// Shot and delivery (Unix s).
    pub shot: f64,
    pub ready: f64,
    /// Scene: centre (rad), radius covered and radius asked (m).
    pub lat: f64,
    pub lon: f64,
    pub radius: f64,
    pub asked: f64,
    /// Ground resolution used (m), by night (infrared), cloud cover at the scene, elevation (rad).
    pub resolution: f64,
    pub night: bool,
    pub cloud: f64,
    pub elev: f64,
    pub outcome: Outcome,
    pub objects: Vec<SeenObject>,
}

/// The space intelligence of every side (saved, format 26).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct SpaceIntel {
    /// Sensors of the satellites, in the order of `Space::sats`.
    pub sensors: Vec<SatSensor>,
    pub requests: Vec<Request>,
    pub products: Vec<Product>,
    pub next_product: u32,
    /// Passes of the listening satellites are collected up to this time (Unix s).
    pub sigint_to: f64,
    /// Products delivered at the shot, whatever the priority (option "no delay", format 27).
    pub no_delay: bool,
}

/// Space intelligence of format 26 (before the "no delay" option), read and converted on load.
#[derive(Clone, Debug, Deserialize)]
pub struct SpaceIntelV26 { pub sensors: Vec<SatSensor>, pub requests: Vec<Request>, pub products: Vec<Product>, pub next_product: u32, pub sigint_to: f64 }
impl From<SpaceIntelV26> for SpaceIntel {
    fn from(o: SpaceIntelV26) -> Self {
        SpaceIntel { sensors: o.sensors, requests: o.requests, products: o.products, next_product: o.next_product, sigint_to: o.sigint_to, no_delay: false }
    }
}

/// Distance on the ground (m).
fn dist(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 { super::motion::distance(lat1, lon1, lat2, lon2) }

/// Ground range (m) within which a satellite at height `h` (m) is above `elev` (rad).
pub fn reach(h: f64, elev: f64) -> f64 {
    let re = 6_371_000.0;
    (math::acos((re / (re + h.max(0.0)) * math::cos(elev)).clamp(-1.0, 1.0)) - elev).max(0.0) * re
}

/// Best looks of a satellite at a point within [t0, t1] (Unix s): the culmination of every pass
/// that climbs above `min_elev`, as (time, elevation). Samples every 30 s, refines each peak by a
/// golden-section search to 1 s.
pub fn looks(rec: &crate::sgp4::Satrec, lat: f64, lon: f64, t0: f64, t1: f64, min_elev: f64) -> Vec<(f64, f64)> {
    let st = site(lat, lon);
    let el = |t: f64| elevation(st, lat, lon, ecef(rec, t));
    let step = 30.0;
    let mut out = Vec::new();
    let (mut ta, mut ea) = (t0, el(t0));
    let (mut tb, mut eb) = (t0 + step, el(t0 + step));
    while tb <= t1 {
        let tc = tb + step;
        let ec = el(tc);
        if eb >= ea && eb >= ec && eb > min_elev - 15.0 * DEG {
            // Golden section on [ta, tc].
            let g = 0.618_033_988_749_895;
            let (mut a, mut b) = (ta, tc);
            let (mut x1, mut x2) = (b - g * (b - a), a + g * (b - a));
            let (mut f1, mut f2) = (el(x1), el(x2));
            while b - a > 1.0 {
                if f1 > f2 { b = x2; x2 = x1; f2 = f1; x1 = b - g * (b - a); f1 = el(x1); } else { a = x1; x1 = x2; f1 = f2; x2 = a + g * (b - a); f2 = el(x2); }
            }
            let t = 0.5 * (a + b);
            let e = el(t);
            if e >= min_elev && t >= t0 && t <= t1 { out.push((t, e)); }
        }
        (ta, ea) = (tb, eb);
        (tb, eb) = (tc, ec);
    }
    out
}

impl Engine {
    /// Installs the sensors of the satellites (lot P11.4), in the order of `space().sats`.
    pub fn init_space_intel(&mut self, sensors: Vec<SatSensor>) {
        let now = self.now_unix();
        let mut si = self.world.resource_mut::<SpaceIntel>();
        si.sensors = sensors;
        si.sigint_to = now;
    }

    /// The space intelligence (requests and products of every side).
    pub fn space_intel(&self) -> &SpaceIntel { self.world.resource::<SpaceIntel>() }

    /// Option "no delay" (Options, réalisme): every product is delivered at its shot.
    pub fn set_intel_no_delay(&mut self, on: bool) { self.world.resource_mut::<SpaceIntel>().no_delay = on; }

    /// Delay from the shot to the product (s) for a priority, under the option.
    pub fn intel_delay(&self, priority: u8) -> f64 {
        if self.world.resource::<SpaceIntel>().no_delay { 0.0 } else { DELAYS[priority.min(2) as usize] }
    }

    /// Next free request number of a side (side in the top byte).
    pub fn next_space_request_id(&self, side: u8) -> u32 {
        let si = self.world.resource::<SpaceIntel>();
        let base = u32::from(side) << 24;
        si.requests.iter().filter(|r| r.side == side).map(|r| r.id + 1).max().unwrap_or(base + 1).max(base + 1)
    }

    /// Whether a side has a satellite able to take a picture.
    pub fn side_can_image(&self, side: u8) -> bool {
        let sp = self.world.resource::<Space>();
        let si = self.world.resource::<SpaceIntel>();
        sp.enabled && sp.sats.iter().zip(&si.sensors).any(|(s, c)| s.side == Some(side) && c.imaging())
    }

    /// A request (command `SpaceRequest`): refused if the id is taken or not the side's, or the
    /// side has no imaging satellite.
    pub(crate) fn space_request(&mut self, id: u32, side: u8, lat: f64, lon: f64, radius: f64, priority: u8) -> bool {
        if id >> 24 != u32::from(side) || !lat.is_finite() || !lon.is_finite() || !radius.is_finite() || !self.side_can_image(side) { return false; }
        if self.world.resource::<SpaceIntel>().requests.iter().any(|r| r.id == id) { return false; }
        let now = self.now_unix();
        self.world.resource_mut::<SpaceIntel>().requests.push(Request { id, side, lat, lon, radius: radius.clamp(500.0, 50_000.0),
            priority: priority.min(2), created: now, state: ReqState::Pending, plan: None, clouded: 0 });
        self.plan_space(side);
        true
    }

    /// Cancels a request still waiting.
    pub(crate) fn space_cancel(&mut self, id: u32) -> bool {
        let side = {
            let mut si = self.world.resource_mut::<SpaceIntel>();
            let Some(r) = si.requests.iter_mut().find(|r| r.id == id && r.state == ReqState::Pending) else { return false };
            r.state = ReqState::Cancelled;
            r.plan = None;
            r.side
        };
        self.plan_space(side);
        true
    }

    /// Plans the waiting requests of a side again: by priority then age, each takes the earliest
    /// look of a satellite of the side with a shot left on that pass (by night, only through an
    /// infrared channel). Deterministic: requests and satellites in a fixed order.
    fn plan_space(&mut self, side: u8) {
        let now = self.now_unix();
        let mut order: Vec<usize> = {
            let si = self.world.resource::<SpaceIntel>();
            (0..si.requests.len()).filter(|&i| { let r = &si.requests[i]; r.side == side && r.state == ReqState::Pending }).collect()
        };
        {
            let si = self.world.resource::<SpaceIntel>();
            order.sort_by(|&a, &b| { let (x, y) = (&si.requests[a], &si.requests[b]); x.priority.cmp(&y.priority).then(x.id.cmp(&y.id)) });
        }
        let sats: Vec<(u32, SatSensor)> = {
            let sp = self.world.resource::<Space>();
            let si = self.world.resource::<SpaceIntel>();
            sp.sats.iter().zip(&si.sensors).enumerate().filter(|(_, (s, c))| s.side == Some(side) && c.imaging()).map(|(i, (_, c))| (i as u32, c.clone())).collect()
        };
        // Shots used per (satellite, revolution).
        let mut used: std::collections::BTreeMap<(u32, i64), u32> = std::collections::BTreeMap::new();
        let mut plans: Vec<(usize, Option<Plan>, bool)> = Vec::new();
        for &i in &order {
            let (lat, lon, created) = { let r = &self.world.resource::<SpaceIntel>().requests[i]; (r.lat, r.lon, r.created) };
            let (t0, t1) = (now + LEAD_S, created + REQUEST_LIFE_S);
            let mut best: Option<(Plan, i64)> = None;
            let mut any = false;
            for (k, c) in &sats {
                let rec = &self.world.resource::<SpaceCache>().0[*k as usize];
                let period = rec.period_s().max(1.0);
                let min = if c.sensor == Some(Sensor::Radar) { LOOK_RADAR } else { LOOK_OPTICAL };
                for (t, e) in looks(rec, lat, lon, t0, t1.max(t0), min) {
                    let night = c.sensor == Some(Sensor::Optical) && crate::astro::sun_moon_altitudes(lat, lon, t).0 <= 0.0;
                    if night && c.night_resolution.is_none() { continue; }
                    any = true;
                    let rev = (t / period).floor() as i64;
                    if used.get(&(*k, rev)).copied().unwrap_or(0) >= c.quota() { continue; }
                    if best.as_ref().is_none_or(|(b, _)| t < b.t) { best = Some((Plan { sat: *k, t, elev: e, night }, rev)); }
                    break;
                }
            }
            if let Some((p, rev)) = best { *used.entry((p.sat, rev)).or_insert(0) += 1; plans.push((i, Some(p), true)); } else { plans.push((i, None, any)); }
        }
        let mut si = self.world.resource_mut::<SpaceIntel>();
        for (i, p, possible) in plans {
            let r = &mut si.requests[i];
            r.plan = p;
            // Nothing can see the area before the request runs out: refused at once.
            if p.is_none() && !possible { r.state = ReqState::Refused; }
        }
    }

    /// Shots due, products, electronic intelligence and expired requests (every 10 s, space on).
    pub(crate) fn run_space_intel(&mut self) {
        let now = self.now_unix();
        let due: Vec<usize> = {
            let si = self.world.resource::<SpaceIntel>();
            si.requests.iter().enumerate().filter(|(_, r)| r.state == ReqState::Pending && r.plan.is_some_and(|p| p.t <= now)).map(|(i, _)| i).collect()
        };
        let mut replan = std::collections::BTreeSet::new();
        for i in due {
            let (side, done) = self.take_shot(i);
            if !done { replan.insert(side); }
        }
        // Requests that ran out.
        {
            let mut si = self.world.resource_mut::<SpaceIntel>();
            for r in si.requests.iter_mut().filter(|r| r.state == ReqState::Pending && r.plan.is_none() && now > r.created + REQUEST_LIFE_S) {
                r.state = ReqState::Expired;
            }
        }
        for side in replan { self.plan_space(side); }
        self.collect_sigint(now);
    }

    /// Takes the planned shot of request `i`; false when the clouds spoilt it (planned again).
    fn take_shot(&mut self, i: usize) -> (u8, bool) {
        let r = self.world.resource::<SpaceIntel>().requests[i].clone();
        let p = r.plan.expect("planned");
        let c = self.world.resource::<SpaceIntel>().sensors[p.sat as usize].clone();
        let sensor = c.sensor.unwrap_or(Sensor::Optical);
        let cloud = self.weather().at(self.tick(), r.lat, r.lon).cloud_cover;
        // Lot M30a (point 27.17): more than half the sky covered, as the help says (it was half or more).
        let clouded = sensor == Sensor::Optical && cloud > CLOUD_LIMIT;
        let res = if p.night { c.night_resolution.unwrap_or(f64::MAX) } else { c.resolution.unwrap_or(f64::MAX) };
        let radius = r.radius.min(0.5 * c.swath.unwrap_or(2.0 * r.radius));
        let id = self.world.resource::<SpaceIntel>().next_product;
        let delay = self.intel_delay(r.priority);
        // Lot P11.8: counter-space (laser, jamming) and the side's ground stations.
        let countered = if clouded { None } else { self.shot_countered(r.side, p.sat, sensor == Sensor::Optical, r.lat, r.lon, radius, p.t) };
        let station = self.station_delay(r.side);
        let outcome = if clouded { Outcome::Clouds } else { match (countered, station) {
            (Some(super::counterspace::CsKind::Dazzled), _) => Outcome::Dazzled,
            (Some(_), _) => Outcome::Jammed,
            (None, None) => Outcome::NoStation,
            (None, Some(_)) => Outcome::Ok,
        } };
        let objects = if outcome == Outcome::Ok { self.look_at(r.side, sensor, r.lat, r.lon, radius, res, p.night, id) } else { Vec::new() };
        let product = Product { id, side: r.side, request: Some(r.id), sat: p.sat, sensor, shot: p.t, ready: p.t + delay + station.unwrap_or(0.0),
            lat: r.lat, lon: r.lon, radius, asked: r.radius, resolution: res, night: p.night, cloud, elev: p.elev, outcome, objects };
        // A lost pass (clouds, laser, jamming) is planned again; a product without station is lost.
        let lost = matches!(outcome, Outcome::Clouds | Outcome::Dazzled | Outcome::Jammed);
        let mut si = self.world.resource_mut::<SpaceIntel>();
        si.next_product += 1;
        si.products.push(product);
        let q = &mut si.requests[i];
        if lost { if clouded { q.clouded += 1; } q.plan = None; } else { q.state = ReqState::Done { product: id }; }
        (r.side, !lost)
    }

    /// One look at the scene: every unit of the other sides inside, made out by the pixels across
    /// its critical dimension, hidden under trees by chance, placed with the error of the image.
    #[allow(clippy::too_many_arguments)]
    fn look_at(&self, side: u8, sensor: Sensor, lat: f64, lon: f64, radius: f64, res: f64, night: bool, product: u32) -> Vec<SeenObject> {
        let seed = self.seed();
        let t = self.tick();
        let land = self.world.resource::<super::LandData>().0.clone();
        let read = if sensor == Sensor::Radar { res * RADAR_READ } else { res };
        let error = 5.0 + 20.0 * res;
        let mut units: Vec<Unit> = self.units();
        units.sort_by_key(|u| u.id);
        let mut out = Vec::new();
        for u in units.iter().filter(|u| u.alive && u.side != side) {
            let grounded_air = matches!(u.motion, Motion::Air(_)) && matches!(u.task, Task::Grounded { .. });
            let dom = if grounded_air { sense::AIR } else { sense::domain_of(u) };
            if !(dom == sense::LAND || dom == sense::SURFACE || grounded_air) { continue; }
            if dist(lat, lon, u.lat, u.lon) > radius { continue; }
            // Critical dimension (m): a vehicle, a ship or an aircraft on the ground.
            let crit = if dom == sense::LAND { 3.5 } else { 10.0 };
            let px = crit / read.max(1e-3);
            if px < PX_DETECT { continue; }
            let moving = u.spd > MOVING;
            let mut class = if px >= PX_IDENTIFY { Class::Identified } else if px >= PX_CLASSIFY { Class::Classified } else { Class::Detected };
            if sensor == Sensor::Radar && moving { class = Class::Detected; }
            // Under trees: an optical camera rarely sees a vehicle, infrared and radar half the time.
            let hidden = if dom == sense::LAND && land.cover(u.lat, u.lon) == crate::ground::Cover::Tree {
                if sensor == Sensor::Optical && !night { 0.8 } else { 0.5 }
            } else { 0.0 };
            let key = u64::from(product) << 32 | u64::from(u.id.0);
            if uniform(seed, Stream::Space, t.0, key, 1) < hidden { continue; }
            let (g1, g2) = gauss(seed, t.0, key);
            let s = 0.5 * error;
            let dlat = g1 * s / 6_371_000.0;
            let dlon = g2 * s / (6_371_000.0 * math::cos(u.lat).max(0.05));
            out.push(SeenObject { lat: u.lat + dlat, lon: u.lon + dlon, error, class, domain: dom, platform: u.platform, moving, src: u.id });
        }
        out
    }

    /// Electronic intelligence and ocean surveillance (lots P11.4 and P11.4 bis): at the middle of
    /// every pass of a listening satellite that serves a side, the emitters of the other sides it
    /// hears by the link budget (radars, jammers, radios and data links transmitting), located
    /// to 1 to 10 km by the strength of the signal; an ocean surveillance satellite also finds the
    /// ships under it with its radar.
    fn collect_sigint(&mut self, now: f64) {
        let from = self.world.resource::<SpaceIntel>().sigint_to;
        if now <= from { return; }
        let todo: Vec<(u32, u8, f64, Sensor, f64, f64)> = {
            let sp = self.world.resource::<Space>();
            let si = self.world.resource::<SpaceIntel>();
            sp.passes.iter().filter_map(|p| {
                let mid = 0.5 * (p.aos + p.los);
                let side = sp.sats[p.sat as usize].side?;
                let sensor = si.sensors.get(p.sat as usize).and_then(|c| c.sensor).filter(|x| matches!(x, Sensor::Sigint | Sensor::Ocean))?;
                (mid > from && mid <= now && !p.open).then_some((p.sat, side, mid, sensor, p.aos, p.los))
            }).collect()
        };
        self.world.resource_mut::<SpaceIntel>().sigint_to = now;
        if todo.is_empty() { return; }
        let mut units: Vec<Unit> = self.units();
        units.sort_by_key(|u| u.id);
        // Emitters on, by unit: (emitter, is a radar).
        let mut emitters: std::collections::BTreeMap<super::UnitId, Vec<(sense::Emitter, bool)>> = std::collections::BTreeMap::new();
        {
            let fits = self.world.resource::<sense::Fits>();
            let models = self.world.resource::<sense::SensorModels>();
            let jammers = self.world.resource::<sense::Jammers>();
            let cm = self.world.resource::<super::comms::Comms>();
            for u in units.iter().filter(|u| u.alive) {
                let mut v = Vec::new();
                if let Some(list) = fits.0.get(&u.id) {
                    for f in list.iter().filter(|f| f.on) {
                        if let Some(e) = models.0.get(f.model as usize).and_then(|m| m.emitter) { v.push((e, true)); }
                    }
                }
                if let Some(list) = jammers.0.get(&u.id) {
                    for j in list.iter().filter(|j| j.on) { v.push((sense::Emitter { peak_power: j.power, gain_dbi: j.gain_db, frequency: 9e9, sector: math::PI }, true)); }
                }
                if cm.talking.contains_key(&u.id) && !cm.silent.contains(&u.id) && let Some(list) = cm.fits.get(&u.id) {
                    for f in list {
                        let Some(m) = cm.models.get(f.model as usize) else { continue };
                        if !matches!(m.role, super::comms::CommRole::Voice | super::comms::CommRole::TacticalLink) || super::comms::is_wired(m.family) { continue; }
                        let p = super::comms::tx_power(m) * if m.lpi { math::pow(10.0, -super::comms::LPI_DB / 10.0) } else { 1.0 };
                        v.push((sense::Emitter { peak_power: p, gain_dbi: 0.0, frequency: 0.5 * (m.band.0 + m.band.1), sector: math::PI }, false));
                    }
                }
                if let Some(list) = cm.jammers.get(&u.id) {
                    for j in list.iter().filter(|j| j.on) {
                        let band = if j.band == (0.0, 0.0) { (3e7, 3e9) } else { j.band };
                        v.push((sense::Emitter { peak_power: j.erp, gain_dbi: 0.0, frequency: 0.5 * (band.0 + band.1), sector: math::PI }, false));
                    }
                }
                // GNSS jammers switched on (lot P11.5.h).
                for (e, _) in super::gnss::emitters_of(self.world.resource::<super::gnss::GnssJam>(), u.id) { v.push((e, false)); }
                // Lot M30a (point 27.17): satellite communications jammers switched on radiate too.
                if let Some(list) = self.world.resource::<super::satcom::SatcomJam>().jammers.get(&u.id) {
                    for _ in list.iter().filter(|j| j.on) { v.push((sense::Emitter { peak_power: super::satcom::JAMMER_ERP, gain_dbi: 0.0, frequency: super::satcom::JAMMER_FREQUENCY, sector: math::PI }, false)); }
                }
                if !v.is_empty() { emitters.insert(u.id, v); }
            }
        }
        let sigs = self.world.resource::<sense::Signatures>().clone();
        let seed = self.seed();
        let tick = self.tick();
        let mut products = Vec::new();
        let mut next = self.world.resource::<SpaceIntel>().next_product;
        let delay = self.intel_delay(SIGINT_PRIORITY);
        for (sat, side, mid, sensor, aos, los) in todo {
            // Lot P11.8: no ground station of the side left, no product; some lost, later.
            let Some(late) = self.station_delay(side) else { continue };
            let delay = delay + late;
            let Some(p_ecef) = ecef(&self.world.resource::<SpaceCache>().0[sat as usize], mid) else { continue };
            let pos = super::space::geodetic(p_ecef);
            // Electronic intelligence.
            let mut objects = Vec::new();
            for u in units.iter().filter(|u| u.alive && u.side != side) {
                let Some(list) = emitters.get(&u.id) else { continue };
                let st = site(u.lat, u.lon);
                let elev = elevation(st, u.lat, u.lon, Some(p_ecef));
                if elev < SIGINT_ELEV { continue; }
                let d = [p_ecef[0] - st[0], p_ecef[1] - st[1], p_ecef[2] - st[2]];
                let range = math::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) * 1000.0;
                let (_, brg) = super::motion::distance_bearing(u.lat, u.lon, pos.lat, pos.lon);
                let off = math::wrap_pi(brg - u.hdg).abs();
                let (mut best, mut radar) = (f64::NEG_INFINITY, false);
                for (e, is_radar) in list {
                    let mut g = e.gain_dbi;
                    if *is_radar {
                        if elev > RADAR_COVER { g -= RADAR_SIDELOBE_DB; }
                        if off > e.sector { g -= 30.0; }
                    }
                    let gr = if e.frequency >= 5e8 { SIGINT_GAIN_HIGH } else { SIGINT_GAIN_LOW };
                    let lambda = 299_792_458.0 / e.frequency.max(1e6);
                    let p_dbm = 10.0 * math::log10(e.peak_power.max(1e-3) * 1000.0) + g + gr + 20.0 * math::log10(lambda / (4.0 * math::PI * range.max(1.0)));
                    if p_dbm > best { best = p_dbm; radar = *is_radar; }
                }
                let margin = best - SIGINT_SENS_DBM;
                let p = ((margin + 3.0) / 6.0).clamp(0.0, 1.0);
                let key = u64::from(next) << 32 | u64::from(u.id.0);
                if p <= 0.0 || uniform(seed, Stream::Space, tick.0, key, 4) >= p { continue; }
                let error = (SIGINT_ERR_MAX / math::sqrt(math::pow(10.0, margin.max(0.0) / 10.0))).clamp(SIGINT_ERR_MIN, SIGINT_ERR_MAX);
                let (g1, g2) = gauss(seed, tick.0, key);
                let s = 0.5 * error;
                let dom = sense::domain_of(u);
                objects.push(SeenObject { lat: u.lat + g1 * s / 6_371_000.0, lon: u.lon + g2 * s / (6_371_000.0 * math::cos(u.lat).max(0.05)),
                    error, class: if radar { Class::Classified } else { Class::Detected }, domain: if dom == 0 { sense::LAND } else { dom },
                    platform: u.platform, moving: u.spd > MOVING, src: u.id });
            }
            let radius = reach(pos.alt, SIGINT_ELEV);
            products.push(Product { id: next, side, request: None, sat, sensor: Sensor::Sigint, shot: mid, ready: mid + delay,
                lat: pos.lat, lon: pos.lon, radius, asked: radius, resolution: SIGINT_ERR_MAX, night: false, cloud: 0.0, elev: 90.0 * DEG,
                outcome: Outcome::Ok, objects });
            next += 1;
            if sensor != Sensor::Ocean { continue; }
            // Ocean surveillance radar: ships at sea along the ground track of the pass (every 20 s).
            let rec = &self.world.resource::<SpaceCache>().0[sat as usize];
            let n = (((los - aos) / 20.0).ceil() as usize).clamp(1, 500);
            let track: Vec<(f64, f64)> = (0..=n).filter_map(|k| ecef(rec, aos + (los - aos) * k as f64 / n as f64).map(super::space::geodetic)).map(|g| (g.lat, g.lon)).collect();
            let mut ships = Vec::new();
            for u in units.iter().filter(|u| u.alive && u.side != side && sense::domain_of(u) == sense::SURFACE && matches!(u.motion, Motion::Sea(_))) {
                if !track.iter().any(|&(la, lo)| dist(la, lo, u.lat, u.lon) <= OCEAN_RADIUS) { continue; }
                let rcs = sigs.of.get(&u.id).and_then(|k| sigs.models.get(*k as usize)).map_or(10.0, |m| m.rcs.iter().sum::<f64>() / 4.0);
                let p = (math::log10(rcs.max(1e-3)) / 2.0).clamp(0.0, 1.0);
                let key = u64::from(next) << 32 | u64::from(u.id.0);
                if p <= 0.0 || uniform(seed, Stream::Space, tick.0, key, 5) >= p { continue; }
                let (g1, g2) = gauss(seed, tick.0, key);
                let s = 0.5 * OCEAN_ERROR;
                ships.push(SeenObject { lat: u.lat + g1 * s / 6_371_000.0, lon: u.lon + g2 * s / (6_371_000.0 * math::cos(u.lat).max(0.05)),
                    error: OCEAN_ERROR, class: Class::Detected, domain: sense::SURFACE, platform: u.platform, moving: u.spd > MOVING, src: u.id });
            }
            // Nothing at sea under the track: no product (the journal stays readable).
            if ships.is_empty() { continue; }
            products.push(Product { id: next, side, request: None, sat, sensor: Sensor::Ocean, shot: mid, ready: mid + delay,
                lat: pos.lat, lon: pos.lon, radius: OCEAN_RADIUS, asked: OCEAN_RADIUS, resolution: OCEAN_ERROR, night: false, cloud: 0.0, elev: 90.0 * DEG,
                outcome: Outcome::Ok, objects: ships });
            next += 1;
        }
        let mut si = self.world.resource_mut::<SpaceIntel>();
        si.next_product = next;
        si.products.extend(products);
    }

    /// Products a side has received (all of them for the arbiter, `None`).
    pub fn space_products(&self, viewer: Option<u8>) -> Vec<&Product> {
        let now = self.now_unix();
        self.world.resource::<SpaceIntel>().products.iter().filter(|p| viewer.is_none_or(|s| p.side == s && p.ready <= now)).collect()
    }
}

/// A pair of independent standard normal draws (Box–Muller) on the space stream.
fn gauss(seed: u64, t: u64, key: u64) -> (f64, f64) {
    let u1 = uniform(seed, Stream::Space, t, key, 2).max(1e-12);
    let u2 = uniform(seed, Stream::Space, t, key, 3);
    let (r, a) = (math::sqrt(-2.0 * math::ln(u1)), math::TAU * u2);
    (r * math::cos(a), r * math::sin(a))
}
