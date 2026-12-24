//! Air support (P28). Hypothesis H, lot P29: a passive sight is a team
//! ability independent of emission settings. Check terrain at release and
//! arrival only. In between, a living carrier must stay within the game
//! radius. Prefer the shooter, then the lowest friendly unit id.
//! The compiled catalogue has no marker flag, so only the listed display
//! labels grant the ability. Other optical equipment is unaffected.

use super::{Epoch, Unit, UnitId, ai, sense};
use crate::time::{Tick, TICK_S};

pub const DARK_SHARE: f64 = 0.5;
/// Hypothesis H, lot P29: horizontal game radii in metres.
pub const MARK_DAY: f64 = 15_000.0;
pub const MARK_NIGHT: f64 = MARK_DAY * 0.5;

#[derive(Clone, Copy)]
pub enum Mark<'a> {
    Endpoint(&'a Unit),
    Transit(f64, f64),
}
pub const BURST: u32 = 20;
pub const BURST_CHANCE: f64 = 0.4;
pub const LOW_PASS: f64 = 500.0;
pub const MG_CHANCE: f64 = 0.02;
pub const MG_LIMIT: f64 = 1_000.0;
pub const CLOSE: f64 = 1_500.0;

pub fn laser(name: &str) -> bool {
    matches!(name.split_whitespace().next(), Some("GBU-12" | "AGM-65E" | "AGM-114" | "AGM-114R" | "AGM-114K"))
}

pub fn dark(epoch: &Epoch, t: Tick, lat: f64, lon: f64) -> bool {
    crate::astro::sun_moon_altitudes(lat, lon, epoch.unix_start + t.0 as f64 * TICK_S).0 <= 0.0
}

pub fn note(log: &mut ai::AiData, tick: Tick, u: &Unit, key: &str, value: &str) {
    let text = format!("@mis.p28_{key}|{}|{}", u.id.0, value.replace('|', "/"));
    if key == "blocked" && log.log.iter().rev().take_while(|d| tick.0.saturating_sub(d.tick.0) < 3000)
        .any(|d| d.side == u.side && d.text == text) { return; }
    log.log.push(ai::Decision { tick, side: u.side, level: ai::Level::Tactical, text });
}

pub struct Markers<'a> {
    pub fits: &'a sense::Fits,
    pub models: &'a sense::SensorModels,
    pub land: &'a dyn crate::ground::Land,
    pub memo: &'a sense::LosMemo,
}

impl Markers<'_> {
    pub fn provider<'a>(&self, units: impl Iterator<Item=&'a Unit>, shooter: &Unit, mark: Mark<'_>, night: bool) -> Option<UnitId> {
        let (lat, lon) = match mark { Mark::Endpoint(t) => (t.lat, t.lon), Mark::Transit(lat, lon) => (lat, lon) };
        let limit = if night { MARK_NIGHT } else { MARK_DAY };
        units.filter(|u| u.alive && u.side == shooter.side && sense::domain_of(u) == sense::AIR)
            .filter(|u| self.fits.0.get(&u.id).is_some_and(|fs| fs.iter()
                .filter_map(|f| self.models.0.get(f.model as usize)).any(|s| {
                    matches!(s.kind, sense::SensorKind::Visual | sense::SensorKind::Infrared)
                        && (!night || s.kind == sense::SensorKind::Infrared)
                        && ["Sniper", "AAS-52", "EOTS", "TADS", "(laser)"].iter().any(|label| s.name.contains(label))
                })))
            .filter(|u| super::motion::distance(u.lat, u.lon, lat, lon) <= limit)
            .filter(|u| match mark {
                Mark::Endpoint(target) => !sense::ground_masked(self.land, self.memo, u, target, 0.0, 1.0),
                Mark::Transit(..) => true,
            })
            .map(|u| u.id).min_by_key(|&id| (id != shooter.id, id))
    }
}
