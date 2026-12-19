//! Registry 46.16 (P, 19/12/2026): escort orders. An aircraft, a ship or a submarine ordered to
//! escort a unit of its side, or a contact of its side's picture, keeps station on it: an
//! aircraft close on its wing, a ship or a submarine astern. P, tutorial 1: "I found no simple way
//! to tell my Rambos to escort the Su-30s and see them out over the border".
//!
//! Once a second the escort heads for its station, led by the target's motion, at the target's
//! speed plus what closes the gap in a minute (within a catch-up margin and its top speed), and an
//! aircraft takes the target's altitude. The order ends when the target is lost (contact dropped,
//! unit destroyed or gone home), when the escort goes home or is destroyed, or with any other
//! order of route, attack or mission to it.

use super::{motion, sense, Command, Engine, Motion, Task, Unit, UnitId};
use crate::time::Tick;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What an escort keeps station on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FollowTarget {
    /// A unit of the escort's side (its true position: the escort sees its own).
    Unit(UnitId),
    /// A contact of the escort's side's picture (its track).
    Contact(u32),
}

/// One escort order: its target and its last known position, so that the escort keeps on it
/// when the picture drops the contact and takes it up again under another number (registry 46.6:
/// the fusion still trades numbers at times), as an operator would: the nearest contact of the
/// same domain where it was.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FollowOrder {
    pub target: FollowTarget,
    pub last: (f64, f64),
    /// Since when the target is not in the picture (the escort heads for where it was last, for
    /// `LOST_S` at most, to find it again).
    pub lost: Option<Tick>,
}

/// Escort orders in force, by escort (saved, format 59).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Follows(pub BTreeMap<UnitId, FollowOrder>);

/// Station of an escort (STORM assumptions, H): an aircraft 1 km from an intercepted aircraft, on
/// its right rear quarter, in sight of its crew (1.5 km from a friendly one); a ship 3 km astern
/// of its target, a submarine 5 km.
pub const AIR_STATION_CONTACT: f64 = 1_000.0;
pub const AIR_STATION_FRIEND: f64 = 1_500.0;
pub const SEA_STATION: f64 = 3_000.0;
pub const SUB_STATION: f64 = 5_000.0;
/// Time (s) the escort aims ahead along the target's motion, and in which it closes its gap.
const LEAD_S: f64 = 60.0;
/// Most it goes faster than its target to close the gap (m/s): aircraft, ships.
const AIR_CATCH_UP: f64 = 60.0;
const SEA_CATCH_UP: f64 = 6.0;
/// A contact taken up again under another number must be this near its last position (m).
const REACQUIRE: f64 = 30_000.0;
/// Registry 46.6: how fast (m/s) that distance widens while the target stays lost.
const REACQUIRE_SPEED: f64 = 300.0;
/// Where a target is as an escort knows it: latitude, longitude (rad), altitude (m), heading
/// (rad), speed (m/s).
type Seen = (f64, f64, f64, f64, f64);
/// How long (s) an escort looks for a target the picture lost before its order ends (H).
pub const LOST_S: f64 = 180.0;

impl Engine {
    /// The escort order of a unit, if any.
    pub fn follow_of(&self, unit: UnitId) -> Option<FollowTarget> {
        self.world.resource::<Follows>().0.get(&unit).map(|o| o.target)
    }

    /// Position, altitude, heading and speed of what `u` escorts, as `u` knows it, with the
    /// contact it is now known by (the same, or another number for the same object).
    fn follow_target(&self, u: &Unit, o: &FollowOrder) -> Option<(Seen, FollowTarget)> {
        match o.target {
            FollowTarget::Unit(id) => self.unit(id)
                .filter(|x| x.alive && x.side == u.side && x.id != u.id && !matches!(x.task, Task::ReturnToBase | Task::Grounded { .. }))
                .map(|x| ((x.lat, x.lon, x.alt, x.hdg, x.spd), o.target)),
            FollowTarget::Contact(c) => {
                let pic = self.world.resource::<sense::Pictures>().0.get(&u.side)?;
                // Registry 46.6: the longer it has been lost, the farther it may be found again (the
                // picture may merge a contact lost a while into the one it was found again under,
                // some way off): `REACQUIRE`, plus what an aircraft flies meanwhile.
                let lost_s = o.lost.map_or(0.0, |l| self.tick().0.saturating_sub(l.0) as f64 * crate::time::TICK_S);
                let reach = REACQUIRE + REACQUIRE_SPEED * lost_s;
                // The contact it was given, or once dropped the nearest confirmed contact of the
                // same domain within `REACQUIRE` of where it was.
                let dom = |d: u8| if d & sense::AIR != 0 { 1 } else if d & sense::SUBSURFACE != 0 { 2 } else { 3 };
                let want = dom(if u.alt > 0.0 && matches!(u.motion, Motion::Air(_)) { sense::AIR } else if u.alt < -1.0 { sense::SUBSURFACE } else { sense::SURFACE });
                let tr = pic.tracks.get(&c).filter(|tr| tr.hits >= 3).or_else(|| {
                    pic.confirmed().filter(|tr| dom(if tr.domain != 0 { tr.domain } else { tr.sensed }) == want || !matches!(u.motion, Motion::Air(_)))
                        .map(|tr| (motion::distance(tr.lat, tr.lon, o.last.0, o.last.1), tr))
                        .filter(|(d, _)| *d < reach)
                        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.contact.cmp(&b.1.contact))).map(|(_, tr)| tr)
                })?;
                Some(((tr.lat, tr.lon, tr.alt, tr.hdg, tr.spd), FollowTarget::Contact(tr.contact)))
            }
        }
    }

    /// The order an escort command gives, if `unit` may escort `target`: an aircraft, a ship or
    /// a submarine, alive, and a target it knows.
    pub(crate) fn follow_order(&self, unit: UnitId, target: FollowTarget) -> Option<FollowOrder> {
        let u = self.unit(unit).filter(|u| u.alive)?;
        if !matches!(u.motion, Motion::Air(_) | Motion::Sea(_)) || target == FollowTarget::Unit(unit) { return None; }
        let o = FollowOrder { target, last: (0.0, 0.0), lost: None };
        let ((la, lo, ..), _) = self.follow_target(&u, &o)?;
        Some(FollowOrder { last: (la, lo), ..o })
    }

    /// Escort orders, once a second (phase 64).
    pub(crate) fn run_follows(&mut self, t: Tick) {
        if t.0 % 100 != 64 || self.world.resource::<Follows>().0.is_empty() { return; }
        let list: Vec<(UnitId, FollowOrder)> = self.world.resource::<Follows>().0.iter().map(|(u, f)| (*u, *f)).collect();
        for (id, o) in list {
            let Some(u) = self.unit(id).filter(|u| u.alive && u.task != Task::ReturnToBase) else {
                self.world.resource_mut::<Follows>().0.remove(&id);
                continue;
            };
            let Some(((lat, lon, alt, hdg, spd), now)) = self.follow_target(&u, &o) else {
                // Lost: it heads for where the target was last seen, for a while.
                let since = o.lost.unwrap_or(t);
                if (t.0 - since.0) as f64 * crate::time::TICK_S > LOST_S {
                    self.world.resource_mut::<Follows>().0.remove(&id);
                } else {
                    self.world.resource_mut::<Follows>().0.insert(id, FollowOrder { lost: Some(since), ..o });
                    if !matches!(u.task, Task::Grounded { .. } | Task::Evade { .. }) && motion::distance(u.lat, u.lon, o.last.0, o.last.1) > 2_000.0 {
                        let e = self.index[&id];
                        let speed = u.cmd_spd.min(u.max_speed);
                        super::apply(&mut self.world.get_mut::<Unit>(e).expect("indexed"), Command::Goto { unit: id, lat: o.last.0, lon: o.last.1, speed });
                    }
                }
                continue;
            };
            self.world.resource_mut::<Follows>().0.insert(id, FollowOrder { target: now, last: (lat, lon), lost: None });
            if matches!(u.task, Task::Grounded { .. } | Task::Evade { .. }) { continue; }
            let air = matches!(u.motion, Motion::Air(_));
            let sub = matches!(u.motion, Motion::Sea(_)) && u.alt < -1.0;
            let (range, rel) = if air {
                (if matches!(now, FollowTarget::Contact(_)) { AIR_STATION_CONTACT } else { AIR_STATION_FRIEND }, 135f64.to_radians())
            } else { (if sub { SUB_STATION } else { SEA_STATION }, std::f64::consts::PI) };
            // Station, then where it will be a minute on.
            let (sla, slo) = motion::destination(lat, lon, hdg + rel, range);
            let (gla, glo) = motion::destination(sla, slo, hdg, spd.max(0.0) * LEAD_S);
            let gap = motion::distance(u.lat, u.lon, sla, slo);
            // Close to the station and ahead of it (it lies behind): slower than the target, to
            // fall back onto it; otherwise faster, to close the gap.
            let (_, b) = motion::distance_bearing(sla, slo, u.lat, u.lon);
            let ahead = gap > 200.0 && gap < 10_000.0 && crate::math::cos(b - hdg) > 0.0;
            // Far behind (more than 20 km), an aircraft closes faster.
            let catch = if air { if gap > 20_000.0 { 2.5 * AIR_CATCH_UP } else { AIR_CATCH_UP } } else { SEA_CATCH_UP };
            let speed = if ahead { (spd - gap / LEAD_S).max(0.7 * spd) } else { spd + (gap / LEAD_S).min(catch) }.clamp(0.0, u.max_speed);
            let e = self.index[&id];
            let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
            super::apply(&mut w, Command::Goto { unit: id, lat: gla, lon: glo, speed });
            if air && (w.cmd_alt - alt).abs() > 150.0 { super::apply(&mut w, Command::SetAltitude { unit: id, alt: alt.max(150.0) }); }
        }
    }
}
