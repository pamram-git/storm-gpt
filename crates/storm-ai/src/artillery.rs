//! Lot M23 (point 7.5, artillery part): the commander uses its side's field and rocket artillery
//! as the player can — the player's attack order (`Command::Attack`) on a contact of the side's
//! picture, with the order delays, the fire mission and damage assessment of the engine — seeing
//! only what its side knows (the situation map, reaction delay of the difficulty included).
//!
//! Behaviours, each switched by the doctrine (`data/doctrines`):
//! - support of the units in contact (`artillery_support`): a friendly ground unit is engaged when
//!   a live enemy land contact of the situation is within `artillery_support_km` of it; the
//!   nearest ready battery within reach takes that contact.
//!
//! Hypotheses H (to be validated by P), common to the doctrines:
//! - `REACH_SHARE` = 0.75: a battery fires only at a contact within three quarters of its reach (the
//!   engine moves a unit ordered to attack beyond 0.8 of its reach; the margin keeps the guns where
//!   they are while the target moves);
//! - `DANGER_CLOSE` = 400 m: no fire at a contact that close to an own unit (about three times the
//!   circular error of an unguided 155 mm shell at 20 km);
//! - `MAX_ERROR` = 500 m: no fire at a contact whose position is known worse than that;
//! - one battery per contact at a time (the engine shares the rounds of the units attacking one
//!   contact, its fire mission is 18 rounds in 5 min then the damage assessment).
//!
//! No state of its own: what is under way is read from the side's view (attack orders of its
//! units, orders on their way), so the commander's saved state does not change.

use crate::msg;
use crate::situation::{dist, Situation, INTEL_CONTACTS};
use crate::doctrine::Tuning;
use std::collections::BTreeSet;
use storm_core::engine::ai::{Level, SideView, Thought};
use storm_core::engine::sense::LAND;
use storm_core::engine::{Command, UnitId};

/// Share of a battery's reach it fires within (H).
pub const REACH_SHARE: f64 = 0.75;
/// No fire at a contact closer than this to an own unit (m, H).
pub const DANGER_CLOSE: f64 = 400.0;
/// No fire at a contact whose position error is larger (m, H).
pub const MAX_ERROR: f64 = 500.0;

/// A target the side may fire at: contact, position (rad).
#[derive(Clone, Copy, Debug)]
struct Target { contact: u32, lat: f64, lon: f64 }

/// One call: fire orders for the side's ready batteries.
pub fn think(view: &SideView, sit: &Situation, tu: &Tuning, th: &mut Thought) {
    let d = &tu.d;
    if !d.artillery_support { return; }
    let mut guns = view.fire_units();
    // Units given an order in this call already (counter-battery on an early warning).
    let ordered: BTreeSet<UnitId> = th.orders.iter().map(|c| c.unit()).collect();
    guns.retain(|g| g.ready && !ordered.contains(&g.id));
    if guns.is_empty() { return; }
    // Contacts already taken by an attack order of the side, given or on its way.
    let mut taken: BTreeSet<u32> = view.own().iter().filter_map(|u| view.attack_of(u.id)).collect();
    taken.extend(view.attacks_on_the_way().into_iter().map(|(_, c)| c));
    for c in &th.orders { if let Command::Attack { contact, .. } = c { taken.insert(*contact); } }
    // Live enemy land contacts, well located, not danger close, under the allowed escalation level.
    let targets: Vec<Target> = sit.enemies.iter().map(|x| &x.0)
        .filter(|e| e.live && e.contact < INTEL_CONTACTS && e.domain == LAND && e.error <= MAX_ERROR && !taken.contains(&e.contact))
        .filter(|e| !sit.friends.iter().any(|f| dist(f.lat, f.lon, e.lat, e.lon) < DANGER_CLOSE))
        .filter(|e| !view.geo_on() || view.geo_need_at(e.lat, e.lon) <= view.geo_allowed())
        .map(|e| Target { contact: e.contact, lat: e.lat, lon: e.lon }).collect();
    if targets.is_empty() { return; }
    support(view, sit, tu, &targets, &mut guns, th);
}

/// Nearest ready battery within reach of a point, taken out of the list.
fn take_gun(guns: &mut Vec<storm_core::engine::ai::FireUnit>, lat: f64, lon: f64) -> Option<(storm_core::engine::ai::FireUnit, f64)> {
    let best = guns.iter().enumerate().map(|(i, g)| (i, dist(g.lat, g.lon, lat, lon)))
        .filter(|(i, r)| *r <= REACH_SHARE * guns[*i].reach)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(guns[a.0].id.cmp(&guns[b.0].id)))?;
    Some((guns.remove(best.0), best.1))
}

/// Support of the units in contact: each enemy within the doctrine's distance of a friendly
/// ground unit, nearest first, gets the nearest ready battery that reaches it.
fn support(view: &SideView, sit: &Situation, tu: &Tuning, targets: &[Target], guns: &mut Vec<storm_core::engine::ai::FireUnit>, th: &mut Thought) {
    let limit = tu.d.artillery_support_km * 1000.0;
    // (distance to the nearest friendly ground unit, contact, friend).
    let mut engaged: Vec<(f64, &Target, UnitId)> = targets.iter().filter_map(|t| {
        sit.friends.iter().filter(|f| f.domain == LAND && view.unit(f.id).is_some_and(|u| view.is_ground(&u)))
            .map(|f| (dist(f.lat, f.lon, t.lat, t.lon), f.id))
            .filter(|(r, _)| *r <= limit)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(r, f)| (r, t, f))
    }).collect();
    engaged.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.contact.cmp(&b.1.contact)));
    for (r, t, friend) in engaged {
        if guns.is_empty() { break; }
        let Some((g, shot)) = take_gun(guns, t.lat, t.lon) else { continue };
        th.orders.push(Command::Attack { unit: g.id, contact: t.contact });
        th.decisions.push((Level::Tactical, msg("ai.arty_support", &[&g.id.0, &t.contact, &friend.0, &format!("{:.1}", r / 1000.0), &format!("{:.0}", shot / 1000.0)])));
    }
}
