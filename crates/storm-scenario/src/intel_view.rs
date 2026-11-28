//! Space intelligence for the interface and the command line (lot P11.4): the requests of the
//! player's side, the products he has received, their objects named as far as the shot made
//! them out.

use serde::Serialize;
use storm_core::engine::intel::{Outcome, ReqState, Sensor};
use storm_core::engine::sense::{self, Class};
use storm_core::engine::Engine;
use storm_core::math::DEG;
use storm_data::Base;

use crate::i18n::{tr, Lang};

/// A request as the player sees it.
#[derive(Clone, Debug, Serialize)]
pub struct ReqView {
    pub id: u32,
    /// Number shown (without the side byte).
    pub num: u32,
    pub side: u8,
    /// Centre (degrees) and radius (km).
    pub lat: f64,
    pub lon: f64,
    pub radius_km: f64,
    pub priority: u8,
    /// `pending`, `done`, `refused`, `expired`, `cancelled`.
    pub state: &'static str,
    /// Planned shot: satellite, time (Unix s), by night; the product once taken.
    pub sat: Option<String>,
    pub at: Option<f64>,
    pub night: bool,
    pub clouded: u32,
    pub product: Option<u32>,
    /// Shot taken, product still being processed: when it will be received (Unix s).
    pub ready: Option<f64>,
    pub created: f64,
}

/// One object of a product.
#[derive(Clone, Debug, Serialize)]
pub struct ObjView {
    pub lat: f64,
    pub lon: f64,
    pub error_m: f64,
    /// `detected`, `classified`, `identified`.
    pub class: &'static str,
    /// `land`, `surface`, `air` (on the ground).
    pub domain: &'static str,
    /// What the shot made out: the type when identified, the kind when classified, the domain otherwise.
    pub label: String,
    pub moving: bool,
}

/// A product received.
#[derive(Clone, Debug, Serialize)]
pub struct ProductView {
    pub id: u32,
    pub side: u8,
    pub request: Option<u32>,
    pub sat: String,
    pub system: String,
    /// `optical`, `radar`, `sigint`.
    pub sensor: &'static str,
    pub shot: f64,
    pub ready: f64,
    pub lat: f64,
    pub lon: f64,
    pub radius_km: f64,
    pub asked_km: f64,
    pub resolution: f64,
    pub night: bool,
    pub cloud: f64,
    pub elev: f64,
    /// `ok`, `clouds`.
    pub outcome: &'static str,
    /// Objects by class: detected, classified, identified.
    pub counts: [usize; 3],
    pub objects: Vec<ObjView>,
}

/// Space intelligence of a viewer.
#[derive(Clone, Debug, Serialize)]
pub struct IntelView {
    pub enabled: bool,
    /// The viewer's side has an imaging satellite.
    pub can_request: bool,
    pub now: f64,
    /// Delays by priority (s).
    pub delays: [f64; 3],
    pub requests: Vec<ReqView>,
    /// Latest first.
    pub products: Vec<ProductView>,
}

fn sensor_key(s: Sensor) -> &'static str { match s { Sensor::Optical => "optical", Sensor::Radar => "radar", Sensor::Sigint => "sigint" } }
fn domain_key(d: u8) -> &'static str { if d == sense::SURFACE { "surface" } else if d == sense::AIR { "air" } else { "land" } }

/// The space intelligence seen by `viewer` (a side, or the arbiter with `None`), at most `max`
/// products, the objects of product `detail` only (all of them when `None` and `all_objects`).
pub fn view(e: &Engine, base: &Base, viewer: Option<u8>, max: usize, lang: Lang) -> IntelView {
    let now = e.now_unix();
    let mut v = IntelView { enabled: e.space_enabled(), can_request: false, now, delays: [e.intel_delay(0), e.intel_delay(1), e.intel_delay(2)], requests: Vec::new(), products: Vec::new() };
    if !v.enabled { return v; }
    let sp = e.space();
    v.can_request = viewer.is_some_and(|s| e.side_can_image(s)) || (viewer.is_none() && (e.side_can_image(0) || e.side_can_image(1)));
    let si = e.space_intel();
    for r in si.requests.iter().filter(|r| viewer.is_none_or(|s| r.side == s)) {
        let (state, product) = match r.state {
            ReqState::Pending => ("pending", None),
            ReqState::Done { product } => ("done", Some(product)),
            ReqState::Refused => ("refused", None),
            ReqState::Expired => ("expired", None),
            ReqState::Cancelled => ("cancelled", None),
        };
        v.requests.push(ReqView { id: r.id, num: r.id & 0x00ff_ffff, side: r.side, lat: r.lat / DEG, lon: r.lon / DEG, radius_km: r.radius / 1000.0,
            priority: r.priority, state, sat: r.plan.map(|p| sp.sats[p.sat as usize].name.clone()), at: r.plan.map(|p| p.t),
            night: r.plan.is_some_and(|p| p.night), clouded: r.clouded, product,
            ready: product.and_then(|id| si.products.iter().find(|p| p.id == id)).map(|p| p.ready), created: r.created });
    }
    v.requests.reverse();
    let mut list = e.space_products(viewer);
    if viewer.is_none() { list.retain(|p| p.ready <= now); }
    for p in list.into_iter().rev().take(max) {
        let sat = &sp.sats[p.sat as usize];
        let mut counts = [0usize; 3];
        let objects = p.objects.iter().map(|o| {
            counts[o.class as usize] += 1;
            let pl = base.platforms.get(o.platform as usize);
            let label = match (p.sensor, o.class) {
                (Sensor::Sigint, _) => tr(lang, "intel.emitter", &[]),
                (_, Class::Identified) => pl.map(|x| x.name.clone()).unwrap_or_default(),
                (_, Class::Classified) => pl.map(|x| tr(lang, storm_data::app6::category_key(x), &[])).unwrap_or_default(),
                (_, Class::Detected) => tr(lang, &format!("intel.dom.{}", domain_key(o.domain)), &[]),
            };
            let class = match o.class { Class::Detected => "detected", Class::Classified => "classified", Class::Identified => "identified" };
            ObjView { lat: o.lat / DEG, lon: o.lon / DEG, error_m: o.error, class, domain: domain_key(o.domain), label, moving: o.moving }
        }).collect();
        let system = base.satellites.iter().find(|b| b.key == sat.system).map(|b| b.name.clone()).unwrap_or_default();
        v.products.push(ProductView { id: p.id, side: p.side, request: p.request.map(|r| r & 0x00ff_ffff), sat: sat.name.clone(), system,
            sensor: sensor_key(p.sensor), shot: p.shot, ready: p.ready, lat: p.lat / DEG, lon: p.lon / DEG, radius_km: p.radius / 1000.0,
            asked_km: p.asked / 1000.0, resolution: p.resolution, night: p.night, cloud: p.cloud, elev: p.elev / DEG,
            outcome: if p.outcome == Outcome::Clouds { "clouds" } else { "ok" }, counts, objects });
    }
    v
}
