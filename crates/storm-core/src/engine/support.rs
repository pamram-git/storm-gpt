//! Hypothesis H, lot P28. Simple game rules for air support. A mark is a team
//! ability, sampled once a simulation second. Any eligible friendly aircraft
//! may maintain it. No path planning, armour geometry or new persistent state.
//! The compiled catalogue has no marker flag, so only the listed display
//! labels grant the ability. Other optical equipment is unaffected.

use super::{Epoch, Unit, UnitId, ai, sense};
use crate::time::{Tick, TICK_S};

pub const DARK_SHARE: f64 = 0.5;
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
    /// An active sight in the game visibility envelope with an unobstructed
    /// view. The lowest unit id breaks ties independently of ECS iteration.
    pub fn provider<'a>(&self, units: impl Iterator<Item=&'a Unit>, side: u8, target: &Unit, night: bool) -> Option<UnitId> {
        units.filter(|u| u.alive && u.side == side && sense::domain_of(u) == sense::AIR)
            .filter(|u| self.fits.0.get(&u.id).is_some_and(|fs| fs.iter().filter(|f| f.on)
                .filter_map(|f| self.models.0.get(f.model as usize)).any(|s| {
                    let eligible = matches!(s.kind, sense::SensorKind::Visual | sense::SensorKind::Infrared)
                        && (!night || s.kind == sense::SensorKind::Infrared)
                        && ["Sniper ATP", "AAS-52", "EOTS", "TADS", "(laser)"].iter().any(|label| s.name.contains(label));
                    eligible && super::combat::range(u, target) <= s.range_max * if night { DARK_SHARE } else { 1.0 }
                })))
            .filter(|u| !sense::ground_masked(self.land, self.memo, u, target, 0.0, 1.0))
            .map(|u| u.id).min()
    }
}
