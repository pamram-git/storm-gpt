//! The situation map (lot P8.3, E10 §3): what the commander believes, built only from its side's
//! view. Enemy forces it has seen and lost are remembered where they were last seen, with how far
//! they may have gone since; nothing is revealed.
//!
//! Layers, computed on demand from the lists below rather than stored on a grid (the AI has a few
//! hundred units and contacts at most, a grid would cost more than it saves):
//! - threat: how many known or remembered enemy weapons reach a point, by target domain;
//! - forces: estimated combat power of each side in a zone (control, force ratio);
//! - value: the side's objectives;
//! - uncertainty: whether a point is within the side's own sensor cover.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use storm_core::engine::ai::{ContactView, SideView};
use storm_core::engine::missions::Zone;
use storm_core::engine::sense::{AIR, LAND, SUBSURFACE, SURFACE};
use storm_core::engine::{Motion, Task, UnitId};
use storm_core::time::{Tick, TICK_S};

/// Contact numbers of the scenario's initial intelligence (above any picture's).
pub const INTEL_CONTACTS: u32 = 1 << 30;

/// A remembered enemy: a contact of the picture now, or the last of a contact the picture lost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Estimate {
    pub contact: u32,
    pub lat: f64,
    pub lon: f64,
    pub domain: u8,
    pub platform: Option<u32>,
    pub seen: Tick,
    /// Position error when last seen (m).
    pub error: f64,
    /// In the picture now (else remembered).
    pub live: bool,
}

/// Fastest a target of a domain may have moved since it was seen (m/s), for remembered enemies.
fn drift(domain: u8) -> f64 { match domain { AIR => 250.0, SURFACE => 10.0, SUBSURFACE => 6.0, LAND => 8.0, _ => 10.0 } }

/// Point 27.23: a contact found again is taken for a lost one within this distance at most (m, H),
/// whatever the time since it was lost.
pub const RELINK_MAX: f64 = 20_000.0;

/// How far from where it was lost a remembered enemy may be found again: both position errors
/// plus how far it may have gone since, at most `RELINK_MAX`.
fn relink_radius(e: &Estimate, error: f64, t: Tick) -> f64 {
    (e.error + error + drift(e.domain) * (t.0.saturating_sub(e.seen.0)) as f64 * TICK_S).min(RELINK_MAX)
}

/// Remembered enemies are dropped after this long (s): aircraft sooner.
fn forget_after(domain: u8) -> f64 { if domain == AIR { 1800.0 } else { 6.0 * 3600.0 } }

/// Weapon reach assumed for an enemy not identified, by its domain (m): (air, surface, land, sub).
fn assumed_reach(domain: u8) -> [f64; 4] {
    match domain {
        AIR => [80_000.0, 50_000.0, 30_000.0, 0.0],
        SURFACE => [40_000.0, 150_000.0, 0.0, 10_000.0],
        SUBSURFACE => [0.0, 40_000.0, 0.0, 20_000.0],
        LAND => [8_000.0, 0.0, 3_000.0, 0.0],
        _ => [0.0; 4],
    }
}

/// Combat power of a unit by domain and weapons (doctrine weights in P8.7).
pub fn power(domain: u8, reach: [f64; 4]) -> f64 {
    let base = match domain { AIR => 1.0, SURFACE => 3.0, SUBSURFACE => 2.0, LAND => 0.5, _ => 0.2 };
    base + if reach[0] > 20_000.0 && domain != AIR { 0.5 } else { 0.0 }
}

pub fn dom_index(bit: u8) -> usize { match bit { AIR => 0, SURFACE => 1, LAND => 2, SUBSURFACE => 3, _ => 0 } }

/// What the commander keeps between calls.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Memory { pub enemies: BTreeMap<u32, Estimate> }

impl Memory {
    /// Refresh from the picture: live contacts replace their memory, lost ones stay until stale.
    /// Returns the lost contacts found again under a new number (old, new), point 27.23.
    pub fn update(&mut self, view: &SideView) -> Vec<(u32, u32)> {
        let t = view.tick();
        for e in self.enemies.values_mut() { e.live = false; }
        let contacts = view.contacts();
        let now: std::collections::BTreeSet<u32> = contacts.iter().filter(|c| c.solved).map(|c| c.contact).collect();
        let mut relinked = Vec::new();
        for c in contacts {
            if !c.solved { continue; }
            // A contact seen where intelligence put an enemy of its domain replaces that estimate.
            if !self.enemies.contains_key(&c.contact) {
                let hit = self.enemies.iter().filter(|(k, e)| **k >= INTEL_CONTACTS && e.domain == c.domain && dist(e.lat, e.lon, c.lat, c.lon) <= e.error + 5_000.0)
                    .map(|(k, _)| *k).next();
                if let Some(k) = hit { self.enemies.remove(&k); }
                // Point 27.23: a contact the picture lost, found again under a new number, is the
                // same enemy (it counted twice for up to 6 h): the nearest remembered enemy of the
                // domain (and type, when both are known) it may have reached since it was lost.
                let lost = self.enemies.iter().filter(|(k, e)| **k < INTEL_CONTACTS && !now.contains(k) && e.domain == c.domain
                        && (e.platform.is_none() || c.platform.is_none() || e.platform == c.platform))
                    .map(|(k, e)| (dist(e.lat, e.lon, c.lat, c.lon), *k, relink_radius(e, c.error, t)))
                    .filter(|(d, _, r)| d <= r)
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                if let Some((_, k, _)) = lost { self.enemies.remove(&k); relinked.push((k, c.contact)); }
            }
            self.enemies.insert(c.contact, estimate(&c));
        }
        self.enemies.retain(|_, e| e.live || (t.0.saturating_sub(e.seen.0)) as f64 * TICK_S < forget_after(e.domain));
        relinked
    }
}

fn estimate(c: &ContactView) -> Estimate {
    Estimate { contact: c.contact, lat: c.lat, lon: c.lon, domain: c.domain, platform: c.platform, seen: c.last, error: c.error, live: true }
}

/// A friendly unit as the map sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Friend { pub id: UnitId, pub lat: f64, pub lon: f64, pub domain: u8, pub platform: u32, pub power: f64, pub reach: [f64; 4], pub busy: bool }

/// The map at one moment.
pub struct Situation {
    pub tick: Tick,
    pub friends: Vec<Friend>,
    /// Enemies with their reach (identified: their type's; else assumed by domain) and power.
    pub enemies: Vec<(Estimate, [f64; 4], f64)>,
    /// Points covered by the side's sensors (own units with a nominal cover radius by domain).
    cover: Vec<(f64, f64, f64)>,
}

impl Situation {
    pub fn build(view: &SideView, mem: &Memory) -> Situation {
        let t = view.tick();
        let mut reach_of: BTreeMap<u32, [f64; 4]> = BTreeMap::new();
        let mut type_reach = |p: u32| *reach_of.entry(p).or_insert_with(|| view.type_reach(p));
        // Registry 26.32: a delegated commander reckons with the units the player kept (cover,
        // support: the side's forces in a zone) after its own, as busy friends it never orders.
        let kept = view.kept();
        let friends: Vec<Friend> = view.own().iter().map(|u| (u, false)).chain(kept.iter().map(|u| (u, true))).map(|(u, kept)| {
            let d = view.domain(u);
            let reach = type_reach(u.platform);
            let busy = kept || view.mission_of(u.id).is_some() || matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase);
            Friend { id: u.id, lat: u.lat, lon: u.lon, domain: d, platform: u.platform, power: power(d, reach), reach, busy }
        }).collect();
        let enemies = mem.enemies.values().map(|e| {
            let reach = match e.platform { Some(p) => type_reach(p), None => assumed_reach(e.domain) };
            (e.clone(), reach, power(e.domain, reach))
        }).collect();
        let cover = view.own().iter().map(|u| {
            let r = match view.domain(u) { AIR => 150_000.0, SURFACE => 40_000.0, SUBSURFACE => 20_000.0, LAND => 5_000.0, _ => 0.0 };
            let r = if matches!(u.motion, Motion::Air(_)) && matches!(u.task, Task::Grounded { .. }) { 0.0 } else { r };
            (u.lat, u.lon, r)
        }).collect();
        Situation { tick: t, friends, enemies, cover }
    }

    /// Uncertainty of an estimate's position now (m): its error plus how far it may have gone.
    pub fn spread(&self, e: &Estimate) -> f64 {
        e.error + if e.live { 0.0 } else { drift(e.domain) * (self.tick.0.saturating_sub(e.seen.0)) as f64 * TICK_S }
    }

    /// Known or remembered enemy weapons that reach a point against a target domain (bit).
    pub fn threat(&self, lat: f64, lon: f64, target: u8) -> u32 {
        let d = dom_index(target);
        self.enemies.iter().filter(|(e, reach, _)| {
            reach[d] > 0.0 && dist(e.lat, e.lon, lat, lon) <= reach[d] + self.spread(e).min(50_000.0)
        }).count() as u32
    }

    /// Point 27.23: known or remembered enemy air defences (not aircraft) whose weapons reach
    /// aircraft at least `min_reach` (m) and reach the point.
    pub fn air_defences(&self, lat: f64, lon: f64, min_reach: f64) -> u32 {
        self.enemies.iter().filter(|(e, reach, _)| {
            e.domain != AIR && reach[0] >= min_reach && dist(e.lat, e.lon, lat, lon) <= reach[0] + self.spread(e).min(50_000.0)
        }).count() as u32
    }

    /// Estimated combat power of the side and of the enemy in a zone (enemy remembered within
    /// the zone grown by its spread, capped at 20 km).
    pub fn forces(&self, z: &Zone) -> (f64, f64) {
        let ours = self.friends.iter().filter(|f| z.contains(f.lat, f.lon)).map(|f| f.power).fold(0.0, |a, b| a + b);
        let theirs = self.enemies.iter().filter(|(e, _, _)| { let lim = z.radius + self.spread(e).min(20_000.0); !z.surely_beyond(e.lat, lim) && z.dist(e.lat, e.lon) <= lim }).map(|x| x.2).fold(0.0, |a, b| a + b);
        (ours, theirs)
    }

    /// Registry 26.37 (decision of P of 13/12/2026): the enemy land forces in a zone (radius plus
    /// the uncertainty of each estimate, as `forces`), without aircraft, ships or weapons.
    pub fn land_forces(&self, z: &Zone) -> f64 {
        self.enemies.iter().filter(|(e, _, _)| { let lim = z.radius + self.spread(e).min(20_000.0); e.domain & LAND != 0 && !z.surely_beyond(e.lat, lim) && z.dist(e.lat, e.lon) <= lim }).map(|x| x.2).fold(0.0, |a, b| a + b)
    }

    /// Whether a point is within the side's sensor cover now.
    pub fn covered(&self, lat: f64, lon: f64) -> bool { self.cover.iter().any(|&(a, b, r)| r > 0.0 && dist(a, b, lat, lon) <= r) }

    /// Live and remembered enemies of the domains (bits) in a zone.
    pub fn enemies_in(&self, z: &Zone, domains: u8) -> Vec<&Estimate> {
        self.enemies.iter().filter(|(e, _, _)| e.domain & domains != 0 && z.contains(e.lat, e.lon)).map(|x| &x.0).collect()
    }
}

pub fn dist(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 { storm_core::engine::motion::distance(lat1, lon1, lat2, lon2) }
