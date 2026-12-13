//! Lot M23 (point 7.5, artillery part): the commander uses its side's field and rocket artillery
//! as the player can — the player's attack order (`Command::Attack`) on a contact of the side's
//! picture, with the order delays, the fire mission and damage assessment of the engine — seeing
//! only what its side knows (the situation map, reaction delay of the difficulty included).
//!
//! Behaviours, each switched by the doctrine (`data/doctrines`):
//! - support of the units in contact (`artillery_support`): a friendly ground unit is engaged when
//!   a live enemy land contact of the situation is within `artillery_support_km` of it; the
//!   nearest ready battery within reach takes that contact.
//! - preparation of the side's ground attacks (`artillery_preparation`): for
//!   `artillery_prep_min` after one of the commander's `GroundAttack` missions becomes active, the
//!   live enemy land contacts within its zone (grown by `PREP_MARGIN`) are fired at, each by the
//!   nearest ready battery within reach; a contact whose fire would need an escalation level above
//!   the allowed one is left alone, and said in the log once an operational cycle.
//! - counter-battery (`artillery_counter_battery`): a live contact the side has identified as a
//!   type carrying field or rocket artillery (type knowledge, `SideView::fires_indirect`) is fired
//!   at by the nearest ready battery within reach; so is a firing point located by the side's
//!   weapon-locating radars (lot M26, `SideView::located_batteries`), without identification (the
//!   launch points of ballistic missiles warned by satellite are struck by `crate::counter_battery`).
//!
//! Priority within a call: support, then counter-battery, then preparation.
//!
//! Doctrine values (hypotheses H, `data/doctrines`): support distance 3 km (NATO, call for fire of
//! the unit in contact) or 5 km (Russia, the enemy engaged as it closes); preparation 10 min (NATO,
//! fires on call rather than long preparations) or 30 min (Russia, artillery preparation of the
//! offensive); all three behaviours on in both. Defaults when a doctrine file leaves them out:
//! 4 km and 15 min, all on.
//!
//! Hypotheses H (to be validated by P), common to the doctrines:
//! - `REACH_SHARE` = 0.75: a battery fires only at a contact within three quarters of its reach (the
//!   engine moves a unit ordered to attack beyond 0.8 of its reach; the margin keeps the guns where
//!   they are while the target moves);
//! - `DANGER_CLOSE` = 400 m: no fire at a contact that close to an own unit (about three times the
//!   circular error of an unguided 155 mm shell at 20 km);
//! - `MAX_ERROR` = 500 m: no fire at a contact whose position is known worse than that;
//! - `PREP_MARGIN` = 2 km: the preparation also takes the enemies just outside the attack's zone;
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
/// The zone of an attack is grown by this much for its preparation (m, H).
pub const PREP_MARGIN: f64 = 2_000.0;

/// A target the side may fire at: contact, position (rad), escalation level its fire needs, type
/// once identified.
#[derive(Clone, Copy, Debug)]
struct Target { contact: u32, lat: f64, lon: f64, need: u8, platform: Option<u32> }

/// One call: fire orders for the side's ready batteries. `ours`: the commander's missions;
/// `ops`: an operational cycle of the commander (refusals are logged then only).
pub fn think(view: &SideView, sit: &Situation, tu: &Tuning, ours: &BTreeSet<u32>, ops: bool, th: &mut Thought) {
    let d = &tu.d;
    if !d.artillery_support && !d.artillery_preparation && !d.artillery_counter_battery { return; }
    let mut guns = view.fire_units();
    // Units given an order in this call already (counter-battery on an early warning).
    let ordered: BTreeSet<UnitId> = th.orders.iter().map(|c| c.unit()).collect();
    guns.retain(|g| g.ready && !ordered.contains(&g.id));
    // Requirement F-31: the units of a fire-support mission are the engine's to order
    // (`storm_core::engine::landmis`), for the mission they support first.
    let supports: BTreeSet<u32> = view.missions().iter().filter(|m| matches!(m.kind, storm_core::engine::missions::MissionKind::Support { .. })).map(|m| m.id).collect();
    if !supports.is_empty() { guns.retain(|g| view.mission_of(g.id).is_none_or(|m| !supports.contains(&m))); }
    if guns.is_empty() { return; }
    // Contacts already taken by an attack order of the side, given or on its way.
    let mut taken: BTreeSet<u32> = view.own().iter().filter_map(|u| view.attack_of(u.id)).collect();
    taken.extend(view.attacks_on_the_way().into_iter().map(|(_, c)| c));
    for c in &th.orders { if let Command::Attack { contact, .. } = c { taken.insert(*contact); } }
    // Live enemy land contacts, well located, not danger close; `need`: escalation level their fire needs.
    let targets: Vec<Target> = sit.enemies.iter().map(|x| &x.0)
        .filter(|e| e.live && e.contact < INTEL_CONTACTS && e.domain == LAND && e.error <= MAX_ERROR && !taken.contains(&e.contact))
        .filter(|e| !sit.friends.iter().any(|f| may_be_within(f.lat, e.lat, DANGER_CLOSE) && dist(f.lat, f.lon, e.lat, e.lon) < DANGER_CLOSE))
        .map(|e| Target { contact: e.contact, lat: e.lat, lon: e.lon, need: if view.geo_on() { view.geo_need_at(e.lat, e.lon) } else { 0 }, platform: e.platform }).collect();
    if targets.is_empty() { return; }
    let allowed = if view.geo_on() { view.geo_allowed() } else { u8::MAX };
    let free: Vec<Target> = targets.iter().copied().filter(|t| t.need <= allowed).collect();
    let mut done: BTreeSet<u32> = BTreeSet::new();
    if d.artillery_support { support(view, sit, tu, &free, &mut guns, &mut done, th); }
    if d.artillery_counter_battery { counter_battery(view, &free, &mut guns, &mut done, th); }
    if d.artillery_preparation { preparation(view, tu, &targets, allowed, ours, ops, &mut guns, &mut done, th); }
}

/// Registry 26.53: false when two points are surely farther apart than `limit` (m) from their
/// latitudes alone (the great-circle distance is at least the difference of latitudes times the
/// Earth's radius), so that the full distance is only worked out for the near ones; a metre of
/// margin keeps the answer the same as the full test.
fn may_be_within(lat1: f64, lat2: f64, limit: f64) -> bool { (lat1 - lat2).abs() * storm_core::math::R_EARTH <= limit + 1.0 }

/// Nearest ready battery within reach of a point, taken out of the list.
fn take_gun(guns: &mut Vec<storm_core::engine::ai::FireUnit>, lat: f64, lon: f64) -> Option<(storm_core::engine::ai::FireUnit, f64)> {
    let best = guns.iter().enumerate().map(|(i, g)| (i, dist(g.lat, g.lon, lat, lon)))
        .filter(|(i, r)| *r <= REACH_SHARE * guns[*i].reach)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(guns[a.0].id.cmp(&guns[b.0].id)))?;
    Some((guns.remove(best.0), best.1))
}

/// Support of the units in contact: each enemy within the doctrine's distance of a friendly
/// ground unit, nearest first, gets the nearest ready battery that reaches it.
fn support(view: &SideView, sit: &Situation, tu: &Tuning, targets: &[Target], guns: &mut Vec<storm_core::engine::ai::FireUnit>, done: &mut BTreeSet<u32>, th: &mut Thought) {
    let limit = tu.d.artillery_support_km * 1000.0;
    // (distance to the nearest friendly ground unit, contact, friend).
    // Registry 26.53: the friendly ground units are listed once, not looked up again for every
    // target (same units, same order: same result).
    let ground: Vec<(f64, f64, UnitId)> = sit.friends.iter().filter(|f| f.domain == LAND && view.unit(f.id).is_some_and(|u| view.is_ground(&u))).map(|f| (f.lat, f.lon, f.id)).collect();
    let mut engaged: Vec<(f64, &Target, UnitId)> = targets.iter().filter_map(|t| {
        ground.iter().filter(|g| may_be_within(g.0, t.lat, limit))
            .map(|&(la, lo, id)| (dist(la, lo, t.lat, t.lon), id))
            .filter(|(r, _)| *r <= limit)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(r, f)| (r, t, f))
    }).collect();
    engaged.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.contact.cmp(&b.1.contact)));
    for (r, t, friend) in engaged {
        if guns.is_empty() { break; }
        let Some((g, shot)) = take_gun(guns, t.lat, t.lon) else { continue };
        th.orders.push(Command::Attack { unit: g.id, contact: t.contact });
        done.insert(t.contact);
        th.decisions.push((Level::Tactical, msg("ai.arty_support", &[&g.id.0, &t.contact, &friend.0, &format!("{:.1}", r / 1000.0), &format!("{:.0}", shot / 1000.0)])));
    }
}

/// Preparation of the commander's ground attacks that became active less than the doctrine's
/// window ago: the enemies of the attack's zone, nearest its centre first.
#[allow(clippy::too_many_arguments)]
fn preparation(view: &SideView, tu: &Tuning, targets: &[Target], allowed: u8, ours: &BTreeSet<u32>, ops: bool,
               guns: &mut Vec<storm_core::engine::ai::FireUnit>, done: &mut BTreeSet<u32>, th: &mut Thought) {
    use storm_core::engine::missions::{MissionKind, MissionState};
    let t = view.tick();
    let window = (tu.d.artillery_prep_min * 60.0 / storm_core::time::TICK_S).round() as u64;
    for m in view.missions() {
        let MissionKind::GroundAttack { zone } = m.kind else { continue };
        if m.state != MissionState::Active || !ours.contains(&m.id) { continue; }
        let Some(start) = m.started else { continue };
        if t.0.saturating_sub(start.0) > window { continue; }
        let mut list: Vec<(f64, &Target)> = targets.iter().filter(|x| !done.contains(&x.contact))
            .map(|x| (zone.dist(x.lat, x.lon), x)).filter(|(r, _)| *r <= zone.radius + PREP_MARGIN).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.contact.cmp(&b.1.contact)));
        let mut capped: Option<&Target> = None;
        for (_, x) in list {
            if x.need > allowed { capped = capped.or(Some(x)); continue; }
            if guns.is_empty() { break; }
            let Some((g, shot)) = take_gun(guns, x.lat, x.lon) else { continue };
            th.orders.push(Command::Attack { unit: g.id, contact: x.contact });
            done.insert(x.contact);
            let left = (window.saturating_sub(t.0.saturating_sub(start.0)) as f64 * storm_core::time::TICK_S / 60.0).ceil();
            th.decisions.push((Level::Operational, msg("ai.arty_prep", &[&m.name, &g.id.0, &x.contact, &format!("{:.0}", shot / 1000.0), &format!("{left:.0}")])));
        }
        if ops && let Some(x) = capped {
            th.decisions.push((Level::Operational, msg("ai.arty_prep_capped", &[&m.name, &x.contact, &x.need, &allowed.min(4)])));
        }
    }
}

/// Counter-battery: the enemy artillery the side has identified, nearest the side's batteries first.
fn counter_battery(view: &SideView, targets: &[Target], guns: &mut Vec<storm_core::engine::ai::FireUnit>, done: &mut BTreeSet<u32>, th: &mut Thought) {
    let mut kinds: std::collections::BTreeMap<u32, bool> = std::collections::BTreeMap::new();
    let located = view.located_batteries();
    let mut list: Vec<(f64, &Target)> = targets.iter().filter(|x| !done.contains(&x.contact))
        .filter(|x| located.contains(&x.contact) || x.platform.is_some_and(|p| *kinds.entry(p).or_insert_with(|| view.fires_indirect(p))))
        .map(|x| (guns.iter().map(|g| dist(g.lat, g.lon, x.lat, x.lon)).fold(f64::INFINITY, f64::min), x)).collect();
    list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.contact.cmp(&b.1.contact)));
    for (_, x) in list {
        if guns.is_empty() { break; }
        let Some((g, shot)) = take_gun(guns, x.lat, x.lon) else { continue };
        th.orders.push(Command::Attack { unit: g.id, contact: x.contact });
        done.insert(x.contact);
        th.decisions.push((Level::Tactical, msg("ai.arty_counter", &[&g.id.0, &x.contact, &format!("{:.0}", shot / 1000.0)])));
    }
}
