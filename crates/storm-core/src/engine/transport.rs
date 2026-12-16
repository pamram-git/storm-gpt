//! Carried-units state (P20 lot 1).
//! Deterministic storage only (`BTreeMap`/`BTreeSet`).

use super::{Unit, UnitId};
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Marker on the entity of a carried unit (lot P20, micro-lot 2b). The systems of motion,
/// sensors, weapons and direct fire query `Without<Aboard>`: a passenger does not move nor burn
/// fuel by itself, neither sees nor is seen, neither fires nor is hit. Set and cleared only by
/// `Engine::link_carried` and `Engine::unlink_carried`, together with the `Carried` links.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Aboard;

/// One unit carried by another unit.
///
/// The relation is indexed both ways:
/// - `carrier_of`: passenger -> immediate carrier
/// - `passengers_of`: carrier -> direct passengers (sorted)
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Carried {
    /// Passenger -> immediate carrier.
    pub carrier_of: BTreeMap<UnitId, UnitId>,
    /// Carrier -> direct passengers.
    pub passengers_of: BTreeMap<UnitId, BTreeSet<UnitId>>,
}

impl Carried {
    /// Whether a unit is currently carried.
    pub fn is_carried(&self, unit: UnitId) -> bool {
        self.carrier_of.contains_key(&unit)
    }

    /// Immediate carrier of one unit, if any.
    pub fn carrier_of(&self, unit: UnitId) -> Option<UnitId> {
        self.carrier_of.get(&unit).copied()
    }

    /// Sorted direct passengers of a carrier, if any.
    pub fn passengers_of(&self, carrier: UnitId) -> Option<&BTreeSet<UnitId>> {
        self.passengers_of.get(&carrier)
    }

    /// Number of direct passengers.
    pub fn direct_count(&self, carrier: UnitId) -> usize {
        self.passengers_of.get(&carrier).map_or(0, |s| s.len())
    }

    /// Create/update the link passenger -> carrier, keeping reverse index consistent.
    pub fn set_link(&mut self, passenger: UnitId, carrier: UnitId) {
        if let Some(old) = self.carrier_of.insert(passenger, carrier) {
            if let Some(set) = self.passengers_of.get_mut(&old) {
                set.remove(&passenger);
                if set.is_empty() {
                    self.passengers_of.remove(&old);
                }
            }
        }
        self.passengers_of.entry(carrier).or_default().insert(passenger);
    }

    /// Remove the link for one passenger.
    /// Returns the former carrier when the link existed.
    pub fn remove_link(&mut self, passenger: UnitId) -> Option<UnitId> {
        let carrier = self.carrier_of.remove(&passenger)?;
        if let Some(set) = self.passengers_of.get_mut(&carrier) {
            set.remove(&passenger);
            if set.is_empty() {
                self.passengers_of.remove(&carrier);
            }
        }
        Some(carrier)
    }

    /// Whether a unit is active in the world systems (not carried).
    #[inline]
    pub fn is_active(&self, unit: UnitId) -> bool { !self.is_carried(unit) }
}

/// Carried units follow their carrier (lot P20, micro-lot 2a), ten times a second, after the
/// fast motion step so that passengers take the carrier's new position.
///
/// Deterministic order: units sorted by `UnitId`, root carriers (not carried themselves) first,
/// then each depth level, children sorted by `UnitId`. A passenger takes the carrier's position,
/// altitude and heading, with zero speed (it does not move nor burn fuel by itself).
///
/// The death of a carrier is not handled here: the links stay, and the losses (decision D3) are
/// applied by micro-lot 4. Links whose passenger or carrier no longer exists are dropped.
pub(crate) fn carry_ops(mut q: Query<&mut Unit>, mut carried: ResMut<Carried>) {
    if carried.carrier_of.is_empty() { return; }
    let mut units: Vec<Mut<Unit>> = q.iter_mut().collect();
    units.sort_by_key(|u| u.id);
    let idx: BTreeMap<UnitId, usize> = units.iter().enumerate().map(|(i, u)| (u.id, i)).collect();
    // Links to units that left the world.
    let gone: Vec<UnitId> = carried.carrier_of.iter().filter(|&(p, c)| !idx.contains_key(p) || !idx.contains_key(c)).map(|(p, _)| *p).collect();
    for p in gone { carried.remove_link(p); }
    // Root carriers first, then each depth level; a cycle has no root and is never visited.
    let mut queue: VecDeque<UnitId> = carried.passengers_of.keys().copied().filter(|c| !carried.is_carried(*c)).collect();
    let mut seen: BTreeSet<UnitId> = BTreeSet::new();
    while let Some(cid) = queue.pop_front() {
        if !seen.insert(cid) { continue; }
        let Some(kids) = carried.passengers_of.get(&cid) else { continue };
        let c = &units[idx[&cid]];
        let (lat, lon, alt, hdg) = (c.lat, c.lon, c.alt, c.hdg);
        for &pid in kids {
            let p = &mut units[idx[&pid]];
            (p.lat, p.lon, p.alt, p.hdg, p.spd, p.vs) = (lat, lon, alt, hdg, 0.0, 0.0);
            if carried.passengers_of.contains_key(&pid) { queue.push_back(pid); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_link_replaces_old_reverse_index() {
        let mut c = Carried::default();
        let p = UnitId(10);
        let a = UnitId(1);
        let b = UnitId(2);
        c.set_link(p, a);
        c.set_link(p, b);
        assert_eq!(c.carrier_of(p), Some(b));
        assert!(c.passengers_of(a).is_none());
        assert_eq!(c.direct_count(b), 1);
    }

    #[test]
    fn remove_link_cleans_empty_carrier_set() {
        let mut c = Carried::default();
        let p = UnitId(7);
        let a = UnitId(3);
        c.set_link(p, a);
        assert_eq!(c.remove_link(p), Some(a));
        assert_eq!(c.carrier_of(p), None);
        assert_eq!(c.direct_count(a), 0);
        assert!(c.passengers_of(a).is_none());
    }

    #[test]
    fn nested_follow_order_is_deterministic() {
        let mut c = Carried::default();
        // 1 carries 2, 2 carries 3
        c.set_link(UnitId(2), UnitId(1));
        c.set_link(UnitId(3), UnitId(2));
        assert!(c.is_carried(UnitId(2)));
        assert!(c.is_carried(UnitId(3)));
        assert!(c.is_active(UnitId(1)));
    }

    #[test]
    fn removing_dead_or_missing_links_keeps_consistency() {
        let mut c = Carried::default();
        c.set_link(UnitId(10), UnitId(20));
        assert_eq!(c.carrier_of(UnitId(10)), Some(UnitId(20)));
        assert_eq!(c.remove_link(UnitId(10)), Some(UnitId(20)));
        assert_eq!(c.carrier_of(UnitId(10)), None);
        assert!(c.passengers_of(UnitId(20)).is_none());
    }

    #[test]
    fn is_active_is_inverse_of_is_carried() {
        let mut c = Carried::default();
        let p = UnitId(42);
        let k = UnitId(7);
        assert!(c.is_active(p));
        c.set_link(p, k);
        assert!(!c.is_active(p));
        assert!(c.is_active(k));
    }
}
