//! Carried-units state (P20 lot 1).
//! Deterministic storage only (`BTreeMap`/`BTreeSet`).

use super::{Motion, Task, Unit, UnitId};
use crate::time::Tick;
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
        if let Some(old) = self.carrier_of.insert(passenger, carrier)
            && let Some(set) = self.passengers_of.get_mut(&old) {
            set.remove(&passenger);
            if set.is_empty() {
                self.passengers_of.remove(&old);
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
pub(crate) fn carry_ops(mut q: Query<&mut Unit>, mut carried: ResMut<Carried>, events: Res<super::events::ScenarioEvents>) {
    if carried.carrier_of.is_empty() { return; }
    let mut units: Vec<Mut<Unit>> = q.iter_mut().collect();
    units.sort_by_key(|u| u.id);
    let idx: BTreeMap<UnitId, usize> = units.iter().enumerate().map(|(i, u)| (u.id, i)).collect();
    // Links to units that left the world; registry 55.6: not those of units held for an event
    // (a carrier held with its passengers aboard).
    let held = |id: &UnitId| events.reserve.iter().any(|h| h.unit.id == *id);
    let gone: Vec<UnitId> = carried.carrier_of.iter().filter(|&(p, c)| (!idx.contains_key(p) && !held(p)) || (!idx.contains_key(c) && !held(c))).map(|(p, _)| *p).collect();
    for p in gone { carried.remove_link(p); }
    // Root carriers first, then each depth level; a cycle has no root and is never visited.
    let mut queue: VecDeque<UnitId> = carried.passengers_of.keys().copied().filter(|c| !carried.is_carried(*c) && idx.contains_key(c)).collect();
    let mut seen: BTreeSet<UnitId> = BTreeSet::new();
    while let Some(cid) = queue.pop_front() {
        if !seen.insert(cid) { continue; }
        let Some(kids) = carried.passengers_of.get(&cid) else { continue };
        let c = &units[idx[&cid]];
        let (lat, lon, alt, hdg) = (c.lat, c.lon, c.alt, c.hdg);
        for &pid in kids {
            let Some(&pi) = idx.get(&pid) else { continue };
            let p = &mut units[pi];
            (p.lat, p.lon, p.alt, p.hdg, p.spd, p.vs) = (lat, lon, alt, hdg, 0.0, 0.0);
            if carried.passengers_of.contains_key(&pid) { queue.push_back(pid); }
        }
    }
}

/// Embarking (lot P20, micro-lot 3): largest distance (m) between a unit and its carrier (decision
/// of P of 16/12/2026).
pub const EMBARK_RANGE: f64 = 500.0;
/// Embarking delays (s) by carrier, decision D4 (STORM assumptions): vehicle, aircraft, ship.
pub const EMBARK_GROUND_S: f64 = 60.0;
pub const EMBARK_AIR_S: f64 = 120.0;
pub const EMBARK_SEA_S: f64 = 600.0;
/// Mass (kg) of one person with kit, for the payload of a carrier (STORM assumption).
pub const PERSON_KG: f64 = 100.0;
/// Persons of an infantry team or section without a published strength (STORM assumptions).
pub const TEAM_PERSONS: u32 = 4;
pub const SECTION_PERSONS: u32 = 8;

/// What a carrier can take aboard, from the base (`storm_data::TransportCapacity`, lot P20.1).
/// Each limit is checked on its own; 0 means none of that kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cap { pub persons: u32, pub mass_kg: f64, pub vehicles: u32 }

/// What a unit takes up aboard a carrier: persons (infantry) or one vehicle, and its mass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Load { pub persons: u32, pub mass_kg: f64, pub vehicle: bool }

/// Load of a ground unit: an infantry team or section counts its persons (published strength,
/// else `TEAM_PERSONS` or `SECTION_PERSONS`) at `PERSON_KG` each; a vehicle counts one vehicle and
/// its published mass, its crew riding with it.
pub fn load_of(infantry: bool, section: bool, persons: Option<u32>, mass_kg: Option<f64>) -> Load {
    if infantry {
        let n = persons.unwrap_or(if section { SECTION_PERSONS } else { TEAM_PERSONS });
        Load { persons: n, mass_kg: n as f64 * PERSON_KG, vehicle: false }
    } else {
        Load { persons: 0, mass_kg: mass_kg.unwrap_or(0.0), vehicle: true }
    }
}

/// Whether `add` fits aboard a carrier of capacity `cap` already holding `used` (sum of the loads
/// of its direct passengers, `vehicle` unused). Persons need room for persons; a vehicle needs a
/// vehicle place when the carrier has some, else payload mass; mass is checked whenever the
/// carrier has a payload limit.
pub fn fits(cap: &Cap, used: &Load, used_vehicles: u32, add: &Load) -> bool {
    let mass_ok = cap.mass_kg <= 0.0 || used.mass_kg + add.mass_kg <= cap.mass_kg;
    if add.vehicle {
        let place = if cap.vehicles > 0 { used_vehicles < cap.vehicles } else { cap.mass_kg > 0.0 };
        place && mass_ok
    } else {
        cap.persons > 0 && used.persons + add.persons <= cap.persons && mass_ok
    }
}

/// Embarking delay (s) by kind of carrier (decision D4).
pub fn embark_delay_s(carrier: &Unit) -> f64 {
    match carrier.motion {
        Motion::Air(_) => EMBARK_AIR_S,
        Motion::Sea(_) => EMBARK_SEA_S,
        _ => EMBARK_GROUND_S,
    }
}

/// A carrier takes units aboard when stopped (speed under 0.5 m/s) or on the ground.
pub fn carrier_ready(carrier: &Unit) -> bool {
    carrier.alive && (carrier.spd <= 0.5 || matches!(carrier.task, Task::Grounded { .. }))
}

/// Setting down (lot P20, micro-lot 4): how far (m) a carrier looks for land around itself, a ship
/// for the nearest shore, an aircraft around the drop point (STORM assumptions).
pub const LAND_REACH: f64 = 200.0;
pub const SHORE_REACH: f64 = 3_000.0;
pub const DROP_REACH: f64 = 1_000.0;
/// A carrier ordered to set down at a point halts once within this distance (m) of it.
pub const HALT_RADIUS: f64 = 300.0;
/// An aircraft drops its passengers when it passes within this distance (m) of the drop point.
pub const DROP_RADIUS: f64 = 1_000.0;
/// Units set down are spread on a circle of this radius (m) around the point (dropped: wider).
pub const SPREAD: f64 = 30.0;
pub const DROP_SPREAD: f64 = 300.0;
/// Decision D3: share of the passengers of a destroyed ground vehicle that survive (0.5, confirmed
/// by P on 16/12/2026); none survive an aircraft or a ship.
pub const GROUND_SURVIVAL: f64 = 0.5;
/// Third argument of the survival draw (`rng::Stream::Kill`), apart from the other kill draws.
pub const SURVIVAL_DRAW: u64 = 0x5032_3044; // "P20D"

/// A set-down order waiting on its carrier (lot P20, micro-lot 4).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum SetDown {
    /// Once the carrier is stopped or on the ground (`since`: from when), after its delay (D4).
    Disembark { since: Option<Tick> },
    /// When the aircraft passes within `DROP_RADIUS` of the point (radians), decision D6.
    Drop { lat: f64, lon: f64 },
    /// At a point of its route (radians): once within `HALT_RADIUS`, the carrier halts (`resume`:
    /// the task it had), sets its units down after its delay, then takes its task up again.
    DisembarkAt { lat: f64, lon: f64, since: Option<Tick>, resume: Option<super::Task> },
}

/// What a transport event of the engagement log tells (lot P20).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CarryEvent {
    /// The unit boarded the carrier.
    Embarked,
    /// The unit was set down by the carrier.
    Disembarked,
    /// The unit was dropped by the aircraft.
    Dropped,
    /// The unit was lost with its destroyed carrier (decision D3).
    Lost,
    /// The unit came out of the wreck of its ground vehicle (decision D3).
    Escaped,
    /// The carrier (`unit` = `carrier`) found no land to set its passengers down on.
    NoGround,
}

/// Carrying capacities and loads of the units, set by the scenario loader, the embarkings
/// waiting for their delay (lot P20, micro-lot 3) and the set-down orders (micro-lot 4), all in
/// `UnitId` order.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lift {
    pub cap: BTreeMap<UnitId, Cap>,
    pub load: BTreeMap<UnitId, Load>,
    /// (due tick, unit) -> carrier.
    pub pending: BTreeMap<(Tick, UnitId), UnitId>,
    /// Carrier -> its set-down order.
    pub set_down: BTreeMap<UnitId, SetDown>,
    /// Lot P20.11: units an AI carrier set down (passenger -> carrier), to take them back aboard.
    /// Last field: a format 57 save is read with none (format 58).
    pub dismounted: BTreeMap<UnitId, UnitId>,
}

/// Lot P20.11: an AI ground carrier sets its units down when its destination or a contact of its
/// side is within this distance (m), and takes them back when no contact is (STORM assumptions).
pub const AI_DISMOUNT: f64 = 1_500.0;
pub const AI_CONTACT: f64 = 2_000.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_counts_persons_vehicles_and_mass() {
        let section = load_of(true, true, None, None);
        assert_eq!((section.persons, section.vehicle), (8, false));
        let ifv = load_of(false, false, Some(3), Some(25_000.0));
        assert!(ifv.vehicle);
        // A vehicle carrying 8 persons, no payload limit.
        let apc = Cap { persons: 8, mass_kg: 0.0, vehicles: 0 };
        assert!(fits(&apc, &Load::default(), 0, &section));
        assert!(!fits(&apc, &Load { persons: 1, ..Load::default() }, 0, &section));
        assert!(!fits(&apc, &Load::default(), 0, &ifv), "no room for a vehicle");
        // A ship with 2 vehicle places.
        let ship = Cap { persons: 100, mass_kg: 0.0, vehicles: 2 };
        assert!(fits(&ship, &Load::default(), 1, &ifv));
        assert!(!fits(&ship, &Load::default(), 2, &ifv));
        // An aircraft with a payload mass only.
        let plane = Cap { persons: 60, mass_kg: 30_000.0, vehicles: 0 };
        assert!(fits(&plane, &Load::default(), 0, &ifv));
        assert!(!fits(&plane, &Load { mass_kg: 10_000.0, ..Load::default() }, 1, &ifv));
    }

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
