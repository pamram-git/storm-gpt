//! Carried-units state (P20 lot 1).
//! Deterministic storage only (`BTreeMap`/`BTreeSet`).

use super::UnitId;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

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
}
