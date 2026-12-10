//! Early warning of ballistic missile launches by satellite (lot P11.7, decisions of P,
//! 29/11/2026).
//!
//! - Only ballistic missiles are seen (Iskander, ATACMS…: weapons of kind `ballistic-missile` in
//!   the base); guided rockets, artillery and anti-aircraft missiles are not.
//! - Detection is triggered by the launch (no scanning): `DETECT_S` after it, every other side
//!   with an early-warning satellite (SBIRS, EKS Tundra) above 10° over the launch point is
//!   warned. The real coverage is kept, gaps included (the few Tundra orbits of EKS).
//! - The warning is a track handed to the side's defence: the missile counts as seen by the side
//!   (`sense::Threats`) until it ends, so that an anti-missile system can fire before its own
//!   radar sees it.
//! - The launch point is located with an error (`LAUNCH_ERROR_SIGMA` per axis): a contact of the
//!   side's picture, which the player and the AI can strike (counter-battery).
//!
//! Checked every second, only once there is a ballistic weapon in the scenario and space is on;
//! everything is saved (format 30).

use super::sense::{self, Pictures, Threats};
use super::space::{ecef, elevation, site, Space, SpaceCache, MIN_ELEVATION};
use super::weapons::Munitions;
use super::{Engine, UnitId};
use crate::math;
use crate::rng::{uniform, Stream};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Time from the launch to the warning (s): the boost plume seen, the launch confirmed and
/// reported (playful value, E).
pub const DETECT_S: f64 = 30.0;
/// Standard deviation of the located launch point per axis (m): error radius about 2 km (2 sigma).
pub const LAUNCH_ERROR_SIGMA: f64 = 1000.0;
/// Category of the early-warning satellites in the base.
pub const WARNING_CATEGORY: &str = "early-warning-satellite";

/// A ballistic missile launch followed by the early warning.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Launch {
    pub munition: u32,
    pub weapon: u32,
    pub shooter: UnitId,
    pub side: u8,
    /// Launch point (rad) and time.
    pub lat: f64,
    pub lon: f64,
    pub t: Tick,
    /// The detection has been made (sides warned below).
    pub done: bool,
    pub warned: Vec<u8>,
}

/// A warning given to a side (journal, automatic stop).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Warning {
    pub tick: Tick,
    /// Side warned, and side that fired.
    pub side: u8,
    pub by: u8,
    pub munition: u32,
    pub weapon: u32,
    /// Estimated launch point (rad), error radius (m, 2 sigma), contact of the side's picture.
    pub lat: f64,
    pub lon: f64,
    pub error: f64,
    pub contact: u32,
    /// One of the warned side's satellites that saw it (index in `Space.sats`).
    pub sat: u16,
}

/// Saved state of the early warning.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct EarlyWarning {
    /// Weapon models that are ballistic missiles (set at loading).
    pub ballistic: BTreeSet<u32>,
    /// Launches in flight, by munition.
    pub launches: BTreeMap<u32, Launch>,
    /// Warnings given, the last 200.
    pub warnings: Vec<Warning>,
}

impl EarlyWarning {
    pub fn is_empty(&self) -> bool { self.launches.is_empty() && self.warnings.is_empty() }
}

impl Engine {
    /// Mark a weapon model as a ballistic missile (lot P11.7), seen by the early warning.
    pub fn set_ballistic(&mut self, weapon: u32) { self.world.resource_mut::<EarlyWarning>().ballistic.insert(weapon); }

    pub fn early_warning(&self) -> &EarlyWarning { self.world.resource::<EarlyWarning>() }

    /// Early-warning satellites of a side above 10° over a point (rad) now (lot P11.7).
    pub fn warning_sats_in_view(&self, side: u8, lat: f64, lon: f64) -> Vec<usize> {
        let (space, cache) = (self.world.resource::<Space>(), self.world.resource::<SpaceCache>());
        let t = self.now_unix();
        let here = site(lat, lon);
        space.sats.iter().enumerate().filter(|(_, s)| s.category == WARNING_CATEGORY && s.side == Some(side))
            .filter(|(i, _)| cache.0.get(*i).and_then(|rec| ecef(rec, t)).is_some_and(|p| elevation(here, lat, lon, Some(p)) >= MIN_ELEVATION))
            .map(|(i, _)| i).collect()
    }

    /// Whether a side has early-warning satellites in the scenario.
    pub fn has_early_warning(&self, side: u8) -> bool {
        self.world.resource::<Space>().sats.iter().any(|s| s.category == WARNING_CATEGORY && s.side == Some(side))
    }

    /// Every second: new launches recorded, detections due, tracks handed to the defences.
    pub(crate) fn run_early_warning(&mut self, t: Tick) {
        if t.0 % 100 != 50 || !self.space_enabled() || self.world.resource::<EarlyWarning>().ballistic.is_empty() { return; }
        // New launches, from the munitions in flight.
        let fresh: Vec<(u32, u32, UnitId, u8, Tick)> = {
            let ew = self.world.resource::<EarlyWarning>();
            self.world.resource::<Munitions>().live.values()
                .filter(|m| ew.ballistic.contains(&m.weapon) && !ew.launches.contains_key(&m.id) && !ew.warnings.iter().any(|w| w.munition == m.id))
                .map(|m| (m.id, m.weapon, m.shooter, m.side, m.launched)).collect()
        };
        for (mid, weapon, shooter, side, launched) in fresh {
            // The launch point: the launcher (it fired from where it stands), or the missile itself.
            let (lat, lon) = self.unit(shooter).map(|u| (u.lat, u.lon))
                .or_else(|| self.world.resource::<Munitions>().live.get(&mid).map(|m| (m.lat, m.lon))).unwrap_or((0.0, 0.0));
            self.world.resource_mut::<EarlyWarning>().launches.insert(mid, Launch { munition: mid, weapon, shooter, side, lat, lon, t: launched, done: false, warned: Vec::new() });
        }
        // Detections due.
        let due: Vec<Launch> = self.world.resource::<EarlyWarning>().launches.values()
            .filter(|l| !l.done && (t.0.saturating_sub(l.t.0)) as f64 * TICK_S >= DETECT_S).cloned().collect();
        if !due.is_empty() {
            let mut sides: Vec<u8> = self.world.resource::<Space>().sats.iter().filter(|s| s.category == WARNING_CATEGORY).filter_map(|s| s.side).collect();
            sides.sort_unstable();
            sides.dedup();
            for l in due {
                let mut warned = Vec::new();
                for &side in sides.iter().filter(|&&s| s != l.side) {
                    let sats = self.warning_sats_in_view(side, l.lat, l.lon);
                    if sats.is_empty() { continue; }
                    let (lat, lon, error, contact) = self.locate_launch(side, &l, t);
                    let w = Warning { tick: t, side, by: l.side, munition: l.munition, weapon: l.weapon, lat, lon, error, contact, sat: sats[0] as u16 };
                    let mut ew = self.world.resource_mut::<EarlyWarning>();
                    ew.warnings.push(w);
                    if ew.warnings.len() > 200 { let n = ew.warnings.len() - 200; ew.warnings.drain(..n); }
                    warned.push(side);
                }
                let mut ew = self.world.resource_mut::<EarlyWarning>();
                if let Some(x) = ew.launches.get_mut(&l.munition) { x.done = true; x.warned = warned; }
            }
        }
        // Missiles ended: forgotten. Missiles in flight that a side was warned of: seen by it.
        let live: BTreeSet<u32> = self.world.resource::<Munitions>().live.keys().copied().collect();
        self.world.resource_mut::<EarlyWarning>().launches.retain(|m, _| live.contains(m));
        let seen: Vec<(u8, u32)> = self.world.resource::<EarlyWarning>().launches.values().flat_map(|l| l.warned.iter().map(move |s| (*s, l.munition))).collect();
        if !seen.is_empty() {
            let mut th = self.world.resource_mut::<Threats>();
            for (side, mid) in seen { th.0.entry(side).or_default().insert(mid, t); }
        }
    }

    /// The launch point located by a side (rad, error radius in m) and the contact of its picture
    /// it becomes: a ground contact, classified, at the estimated point.
    fn locate_launch(&mut self, side: u8, l: &Launch, t: Tick) -> (f64, f64, f64, u32) {
        let seed = self.seed();
        let key = (u64::from(l.munition) << 8) | u64::from(side);
        let u1 = uniform(seed, Stream::Space, 0x5e_a7, key, 1).max(1e-12);
        let u2 = uniform(seed, Stream::Space, 0x5e_a7, key, 2);
        let (r, a) = (math::sqrt(-2.0 * math::ln(u1)), math::TAU * u2);
        let (dn, de) = (r * math::cos(a) * LAUNCH_ERROR_SIGMA, r * math::sin(a) * LAUNCH_ERROR_SIGMA);
        let lat = l.lat + dn / 6_371_000.0;
        let lon = l.lon + de / (6_371_000.0 * math::cos(l.lat).max(0.05));
        let error = 2.0 * LAUNCH_ERROR_SIGMA;
        let mut pics = self.world.resource_mut::<Pictures>();
        let pic = pics.0.entry(side).or_default();
        // A launcher already in the picture: its track takes the new estimate if it is better.
        if let Some(tr) = pic.tracks.values_mut().find(|tr| tr.src == l.shooter && !tr.planned()) {
            if error < tr.error || t.0.saturating_sub(tr.last.0) as f64 * TICK_S > 60.0 {
                tr.lat = lat; tr.lon = lon; tr.error = error; tr.last = t; tr.fix = t; tr.solved = true;
                tr.vn = 0.0; tr.ve = 0.0; tr.spd = 0.0;
            }
            tr.hits = tr.hits.max(3);
            return (lat, lon, error, tr.contact);
        }
        pic.next_contact += 1;
        let c = pic.next_contact;
        pic.tracks.insert(c, sense::Track { contact: c, first: t, last: t, lat, lon, alt: 0.0, hdg: 0.0, spd: 0.0,
            error, class: sense::Class::Classified, domain: sense::LAND, by: 0, hits: 3,
            vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: t, solved: true, sensed: sense::LAND, bearings: Vec::new(), src: l.shooter, covered: Default::default() });
        (lat, lon, error, c)
    }
}
