//! Aircraft carriers (lot 123 ter, request of P of 25/11/2026): the aircraft of a ship with a flight
//! deck take off from it and land back on it while it steams.
//!
//! - **Moving base**: the home of an embarked aircraft is the ship's current position, at the
//!   height of the deck; an aircraft on the deck moves with the ship.
//! - **Launch**: a fixed-wing aircraft with a mission (patrol, transit) leaves the deck only when the catapults are free, one every
//!   `launch_interval` seconds of the ship (published: 30 s for the Charles de Gaulle) at the
//!   soonest, and no sooner than its catapults allow (registry 27.6, `launch_interval_s`): each
//!   catapult launches one aircraft every `CATAPULT_CYCLE_S`. Helicopters take off from their spots
//!   without waiting for the catapults.
//! - **Ski-jump or flat deck without catapult** (registry 27.6, the base's `catapults` = 0): a
//!   rolling take-off, one at a time, every `SKI_JUMP_S` at the soonest; the aircraft leaves with
//!   a take-off mass limited to `SKI_JUMP_MASS_SHARE` of its full mass (`ski_jump_fuel`).
//! - **Recovery**: a fixed-wing aircraft coming home flies the pattern around the ship and is
//!   recovered when the deck is free, the one with the least fuel first, one every
//!   `RECOVERY_S` seconds. Launches and recoveries never overlap: on the Charles de Gaulle the
//!   catapults run over the angled deck (Wikipedia). Helicopters land on their spots.
//! - **Deck out of action**: ship sunk, out of action, or half of its damage points lost. Nothing
//!   takes off; aircraft coming home go to another deck of their side, else divert to the nearest
//!   runway in action, else hold over the ship until they run dry. Aircraft on the deck of a ship
//!   that sinks are lost with it.
//! - **Magazine**: the ship can hold a munition stock (named after it, `set_deck_stock`) that moves
//!   with it; its aircraft rearm from it on the deck, as on an air base.
//!
//! - **Sea state** (lot M12, decision of P of 26/11/2026): no launch nor recovery of fixed-wing
//!   aircraft above `SEA_MAX_FIXED`, of helicopters above `SEA_MAX_ROTARY` (Douglas, at the ship);
//!   aircraft coming home hold over the ship until the sea calms down or they divert.
//!
//! Simulation hypotheses (H, to be sourced): `CATAPULT_CYCLE_S`, `SKI_JUMP_S`, `SKI_JUMP_MASS_SHARE`, `LANDING_RADIUS`.
//! Point 2c.3 (09/12/2026): `RECOVERY_S`, `SEA_MAX_FIXED`, `SEA_MAX_ROTARY`, `DECK_DAMAGE`,
//! `DECK_ALT` and the wind over the deck checked against published figures and kept (see each).

use super::damage::{Airbases, Closures, Function, Hulls, Structures};
use super::weapons::{EngageLog, Event};
use super::{AirModels, Clock, Mission, Motion, Task, Unit, UnitId, TURNAROUND_S};
use crate::time::Tick;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Interval between two recoveries (s). Point 2c.3 (09/12/2026), kept: the « perfect interval »
/// of 45 s, inside the 35 to 60 s between landings of US carriers (Air & Space Magazine,
/// Smithsonian, « Hook and release », 2015; the arresting gear resets in 35 s at the soonest)
/// and close to the 50 to 60 s of a Case I recovery (Wikipedia « Modern United States Navy
/// carrier air operations »).
pub const RECOVERY_S: f64 = 45.0;
/// Registry 27.6: cycle of one catapult (s): hook-up, launch, recharge and shuttle return.
/// Hypothesis H, 60 s, the published 30 s of the two catapults of the Charles de Gaulle taken as
/// two catapults working in turn.
pub const CATAPULT_CYCLE_S: f64 = 60.0;
/// Registry 27.6: interval between two rolling take-offs from a deck without catapult (ski-jump or
/// flat deck, s). Hypothesis H: the run is used by one aircraft at a time, the next one taxiing to
/// its mark and running up once it is clear, about a minute.
pub const SKI_JUMP_S: f64 = 60.0;
/// Registry 27.6: take-off mass of a fixed-wing aircraft from a deck without catapult, as a share
/// of its full mass (dry mass and full tanks; stores are not weighed yet). Hypothesis H, 90 %: the
/// short take-off run and the ski-jump lift less than a catapult (the MiG-29K and Su-33 of the
/// Kuznetsov leave its short positions well below their maximum take-off mass); the loss is taken
/// on the fuel.
pub const SKI_JUMP_MASS_SHARE: f64 = 0.9;

/// Share of its damage points lost that closes a flight deck (H). Point 2c.3 (09/12/2026), kept:
/// no published threshold; half the damage points is the rule that puts any ship out of combat
/// (`Hull::out_of_combat`), and a carrier that has lost them has lost its flight deck or the
/// power of its catapults and arresting gear with them.
pub const DECK_DAMAGE: f64 = 0.5;
/// Height of a flight deck above the sea (m, H). Point 2c.3 (09/12/2026), kept: no published
/// height found in admitted sources; 20 m is an order of magnitude of the freeboard of a large
/// carrier (hangar deck above the waterline, hangar, flight deck on top) and only sets the
/// altitude at which aircraft leave and land.
pub const DECK_ALT: f64 = 20.0;
/// Distance (m) from the ship within which an aircraft in the pattern can be recovered.
pub const LANDING_RADIUS: f64 = 3000.0;
/// Distance (m) from the ship within which an aircraft coming home flies the pattern at loiter speed.
pub const PATTERN: f64 = 10_000.0;

/// Highest sea state (Douglas) for deck operations of fixed-wing aircraft and of helicopters (H).
/// Point 2c.3 (09/12/2026), both kept:
/// - helicopters, 5: the ship helicopter operating limits are set in roll and pitch, not in sea
///   state (20 to 25° of roll and 4 to 6° of pitch for haul-down landings on Canadian frigates);
///   with a haul-down device trials reach high sea states 5 and 6 (J. L. Colwell, DRDC Atlantic,
///   « Real time ship motion criteria for maritime helicopter operations », ICAS 2002). The
///   engine has no haul-down device per ship, hence the lower bound for every ship.
/// - fixed-wing aircraft, 6: no published sea state limit found; a large carrier moves far less
///   than a frigate (about 1° of pitch, single amplitude, in the measured example of S. L. Bales,
///   « Practical seakeeping using directional wave spectra », JHU APL Technical Digest 8-1,
///   1987), so its operations stop one state above the helicopters'.
/// - wind over the deck: no effect, kept (H). The ship steams into the wind for its launches and
///   recoveries (natural or ship-made wind, same Wikipedia page); the published intervals used
///   here already assume it, and the engine does not turn the ship for its air operations.
pub const SEA_MAX_FIXED: f64 = 6.0;
pub const SEA_MAX_ROTARY: f64 = 5.0;

/// End of the wait of an aircraft kept on the deck until the player gives it an order.
pub const AWAITING: Tick = Tick(u64::MAX / 2);

/// What the base says of a flight deck.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeckSpec { pub catapults: u32, pub launch_interval: f64, pub aircraft_max: u32 }

impl DeckSpec {
    /// Registry 27.6: interval between two launches of fixed-wing aircraft (s): the ship's published
    /// interval at the soonest, and no sooner than its catapults launch (`CATAPULT_CYCLE_S` shared
    /// among them) or, without catapult, than a rolling take-off clears the deck (`SKI_JUMP_S`).
    pub fn launch_interval_s(&self) -> f64 {
        let gear = if self.catapults > 0 { CATAPULT_CYCLE_S / self.catapults as f64 } else { SKI_JUMP_S };
        self.launch_interval.max(gear).max(1.0)
    }
    /// The deck launches without catapult (ski-jump or flat deck).
    pub fn ski_jump(&self) -> bool { self.catapults == 0 }
}

/// Registry 27.6: most fuel (kg) a fixed-wing aircraft takes off with from a deck without catapult,
/// for a take-off mass of `SKI_JUMP_MASS_SHARE` of its dry mass and full tanks.
/// An electric aircraft (no mass per unit of store) is not limited.
pub fn ski_jump_fuel(m: &crate::flight::AirModel) -> f64 {
    if m.store_mass <= 0.0 { return m.fuel_max; }
    ((SKI_JUMP_MASS_SHARE * m.mass(m.fuel_max) - m.dry_mass) / m.store_mass).clamp(0.0, m.fuel_max)
}

/// A flight deck and its state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Deck {
    pub spec: DeckSpec,
    /// Name of the ship (and of its munition stock).
    pub name: String,
    /// The deck is taken by a launch or a recovery until then.
    pub busy_until: Tick,
    /// Last known position, heading and side of the ship; whether the deck is in action, whether the ship is lost.
    pub lat: f64, pub lon: f64, pub hdg: f64, pub side: u8,
    pub open: bool, pub sunk: bool,
    /// Launches and recoveries so far.
    pub launches: u32, pub recoveries: u32,
}

/// Flight decks by ship and the deck each embarked aircraft belongs to.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Decks { pub decks: BTreeMap<UnitId, Deck>, pub hosted: BTreeMap<UnitId, UnitId> }

impl Decks {
    /// Whether the unit is a fixed-wing aircraft of a flight deck (it lands only when recovered).
    pub fn recovered(&self, u: &Unit, air: &AirModels) -> bool {
        self.hosted.contains_key(&u.id) && fixed(u, air)
    }
    /// Registry 27.6: whether the unit is a fixed-wing aircraft of a deck without catapult.
    pub fn ski_jump(&self, u: &Unit, air: &AirModels) -> bool {
        fixed(u, air) && self.hosted.get(&u.id).and_then(|s| self.decks.get(s)).is_some_and(|k| k.spec.ski_jump())
    }
    fn aboard(&self, ship: UnitId) -> u32 { self.hosted.values().filter(|s| **s == ship).count() as u32 }
}

/// Sea state (Douglas) at a point and time.
fn sea_at(weather: &crate::weather::Weather, t: Tick, lat: f64, lon: f64) -> f64 { crate::naval::sea_state(weather.at(t, lat, lon).wind_speed, lat, lon) }

impl Decks {
    /// Whether the sea lets an aircraft of a flight deck take off from it or land on it (lot M12):
    /// always true for an aircraft that belongs to no deck.
    pub fn sea_allows(&self, u: &Unit, air: &AirModels, weather: &crate::weather::Weather, t: Tick) -> bool {
        let Some(k) = self.hosted.get(&u.id).and_then(|s| self.decks.get(s)) else { return true };
        sea_at(weather, t, k.lat, k.lon) <= if fixed(u, air) { SEA_MAX_FIXED } else { SEA_MAX_ROTARY }
    }
}

fn fixed(u: &Unit, air: &AirModels) -> bool {
    matches!(u.motion, Motion::Air(i) if air.0.get(i as usize).is_some_and(|m| m.wing == crate::flight::Wing::Fixed))
}

/// Flight decks, ten times a second, before the aircraft move.
#[allow(clippy::too_many_arguments)]
pub(crate) fn deck_ops(mut q: Query<&mut Unit>, clock: Res<Clock>, mut decks: ResMut<Decks>, hulls: Res<Hulls>, st: Res<Structures>,
                       mut closures: ResMut<Closures>, air: Res<AirModels>, mut ab: ResMut<Airbases>, mut log: ResMut<EngageLog>, weather: Res<super::WeatherData>,
                       plans: Res<super::missions::Plans>) {
    if decks.decks.is_empty() { return; }
    let t = clock.tick;
    let mut units: Vec<Mut<Unit>> = q.iter_mut().collect();
    units.sort_by_key(|u| u.id);
    let idx: BTreeMap<UnitId, usize> = units.iter().enumerate().map(|(i, u)| (u.id, i)).collect();
    let d = &mut *decks;
    // 1. State of each deck.
    for (sid, deck) in d.decks.iter_mut() {
        let Some(&i) = idx.get(sid) else { deck.open = false; deck.sunk = true; continue };
        let s = &units[i];
        (deck.lat, deck.lon, deck.hdg, deck.side) = (s.lat, s.lon, s.hdg, s.side);
        let hull_ok = hulls.0.get(sid).is_none_or(|h| h.dp_lost < DECK_DAMAGE * h.dp_max);
        deck.sunk = !s.alive;
        deck.open = s.alive && hull_ok && !st.out.contains_key(sid);
    }
    // 2. Embarked aircraft: home on the ship, those on the deck move with it.
    let list: Vec<(UnitId, UnitId)> = d.hosted.iter().map(|(a, s)| (*a, *s)).collect();
    for (aid, sid) in list {
        let Some(&ai) = idx.get(&aid) else { d.hosted.remove(&aid); continue };
        if !units[ai].alive { d.hosted.remove(&aid); continue; }
        let grounded = matches!(units[ai].task, Task::Grounded { .. });
        // Landed elsewhere (diverted to a runway): it now belongs to that base.
        if grounded && let Some(k) = d.decks.get(&sid) && super::motion::distance(units[ai].lat, units[ai].lon, k.lat, k.lon) > LANDING_RADIUS {
            d.hosted.remove(&aid);
            continue;
        }
        if d.decks.get(&sid).is_none_or(|k| k.sunk) {
            if grounded {
                let u = &mut units[ai];
                u.alive = false; u.spd = 0.0;
                log.push(Event::Sunk { t, unit: aid });
                d.hosted.remove(&aid);
                continue;
            }
            // In the air: the nearest deck of its side in action with room, else none.
            let (side, lat, lon) = (units[ai].side, units[ai].lat, units[ai].lon);
            let other = d.decks.iter().filter(|(k, o)| o.open && o.side == side && d.aboard(**k) < o.spec.aircraft_max.max(1))
                .map(|(k, o)| (super::motion::distance(lat, lon, o.lat, o.lon), *k))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, k)| k);
            match other { Some(k) => { d.hosted.insert(aid, k); } None => { d.hosted.remove(&aid); continue; } }
        }
        let k = &d.decks[&d.hosted[&aid]];
        let u = &mut units[ai];
        u.home = Some((k.lat, k.lon, DECK_ALT));
        if grounded { (u.lat, u.lon, u.alt, u.hdg, u.spd, u.vs) = (k.lat, k.lon, DECK_ALT, k.hdg, 0.0, 0.0); }
    }
    // 3. Launches and recoveries, one at a time per deck; recoveries first (fuel).
    let ships: Vec<UnitId> = d.decks.keys().copied().collect();
    for sid in ships {
        let mine: Vec<usize> = d.hosted.iter().filter(|(_, s)| **s == sid).filter_map(|(a, _)| idx.get(a).copied())
            .filter(|&i| units[i].alive && fixed(&units[i], &air)).collect();
        let deck = d.decks.get_mut(&sid).expect("listed");
        let ready = |u: &Unit| matches!(u.task, Task::Grounded { until } if until <= t);
        // Registry 25.9b: an aircraft of a mission (a scenario's or the AI's) has its order in the
        // plans, not in its own `mission`, as at a land base (`motion::advance_air`): it launches too.
        let tasked = |u: &Unit| u.mission != Mission::None || plans.assigned.contains_key(&u.id);
        let mut chosen: Option<usize> = None;
        if deck.open && t >= deck.busy_until && sea_at(&weather.0, t, deck.lat, deck.lon) <= SEA_MAX_FIXED {
            let back = mine.iter().copied().filter(|&i| units[i].task == Task::ReturnToBase
                && super::motion::distance(units[i].lat, units[i].lon, deck.lat, deck.lon) <= LANDING_RADIUS)
                .min_by(|&a, &b| units[a].fuel.total_cmp(&units[b].fuel).then(units[a].id.cmp(&units[b].id)));
            if let Some(i) = back {
                let u = &mut units[i];
                (u.lat, u.lon, u.alt, u.hdg, u.spd, u.vs) = (deck.lat, deck.lon, DECK_ALT, deck.hdg, 0.0, 0.0);
                u.task = Task::Grounded { until: Tick(t.0 + (TURNAROUND_S / crate::time::TICK_S) as u64) };
                deck.busy_until = Tick(t.0 + (RECOVERY_S / crate::time::TICK_S) as u64);
                deck.recoveries += 1;
            } else if let Some(i) = mine.iter().copied().filter(|&i| ready(&units[i]) && tasked(&units[i])).min_by_key(|&i| units[i].id) {
                chosen = Some(i);
                deck.busy_until = Tick(t.0 + (deck.spec.launch_interval_s() / crate::time::TICK_S) as u64);
                deck.launches += 1;
            }
        }
        // The others wait on the deck for the catapults (checked again at the next step); an
        // aircraft back from a transit, with no mission, stays there until it is given one.
        for &i in &mine {
            if Some(i) != chosen && ready(&units[i]) { units[i].task = Task::Grounded { until: Tick(t.0 + 1) }; }
        }
        // Helicopters leave their spots at once, if they have a mission.
        let helos: Vec<usize> = d.hosted.iter().filter(|(_, s)| **s == sid).filter_map(|(a, _)| idx.get(a).copied())
            .filter(|&i| units[i].alive && !fixed(&units[i], &air)).collect();
        for i in helos {
            if ready(&units[i]) && !tasked(&units[i]) { units[i].task = Task::Grounded { until: Tick(t.0 + 1) }; }
        }
    }
    // 4. The decks as runways of their side (in action or not), for take-offs, landings and diversions.
    closures.0.retain(|c| c.3 != Function::Deck);
    for deck in d.decks.values() { closures.0.push((deck.side, deck.lat, deck.lon, Function::Deck, deck.open)); }
    // 5. The magazine moves with the ship.
    for deck in d.decks.values() {
        if let Some(s) = ab.stocks.iter_mut().find(|s| s.name == deck.name) { (s.lat, s.lon) = (deck.lat, deck.lon); }
    }
}

impl super::Engine {
    /// Give a ship a flight deck (its name names its munition stock).
    pub fn add_deck(&mut self, ship: UnitId, name: &str, spec: DeckSpec) -> Result<(), String> {
        let s = self.unit(ship).ok_or_else(|| format!("no unit {}", ship.0))?;
        if !matches!(s.motion, Motion::Sea(_) | Motion::Kinematic) { return Err(format!("unit {} is not a ship", ship.0)); }
        let deck = Deck { spec, name: name.into(), busy_until: Tick(0), lat: s.lat, lon: s.lon, hdg: s.hdg, side: s.side, open: true, sunk: false, launches: 0, recoveries: 0 };
        self.world.resource_mut::<Decks>().decks.insert(ship, deck);
        Ok(())
    }

    /// Put an aircraft on the deck of a ship: its home becomes the ship, it waits on the deck for an order.
    pub fn embark(&mut self, aircraft: UnitId, ship: UnitId) -> Result<(), String> {
        let s = self.unit(ship).ok_or_else(|| format!("no unit {}", ship.0))?;
        let d = self.world.resource::<Decks>();
        let deck = d.decks.get(&ship).ok_or_else(|| format!("unit {} has no flight deck", ship.0))?;
        if deck.spec.aircraft_max > 0 && d.aboard(ship) >= deck.spec.aircraft_max {
            return Err(format!("{}: no room left on board ({} aircraft at most)", deck.name, deck.spec.aircraft_max));
        }
        let &e = self.index.get(&aircraft).ok_or_else(|| format!("no unit {}", aircraft.0))?;
        let mut u = self.world.get_mut::<Unit>(e).expect("indexed");
        if !matches!(u.motion, Motion::Air(_)) { return Err(format!("unit {} is not an aircraft", aircraft.0)); }
        u.home = Some((s.lat, s.lon, DECK_ALT));
        (u.lat, u.lon, u.alt, u.hdg, u.spd, u.vs) = (s.lat, s.lon, DECK_ALT, s.hdg, 0.0, 0.0);
        // It waits for an order (a transit or a patrol sends it to the catapults).
        u.task = Task::Grounded { until: AWAITING };
        self.world.resource_mut::<Decks>().hosted.insert(aircraft, ship);
        Ok(())
    }

    /// Munition stock of a ship's magazine, moving with it (its aircraft rearm from it).
    pub fn set_deck_stock(&mut self, ship: UnitId, items: BTreeMap<u32, u32>) -> Result<(), String> {
        let s = self.unit(ship).ok_or_else(|| format!("no unit {}", ship.0))?;
        let name = self.world.resource::<Decks>().decks.get(&ship).map(|d| d.name.clone()).ok_or_else(|| format!("unit {} has no flight deck", ship.0))?;
        let mut ab = self.world.resource_mut::<Airbases>();
        ab.stocks.retain(|x| x.name != name);
        ab.stocks.push(super::damage::BaseStock { name, lat: s.lat, lon: s.lon, items, depots_lost: Default::default() });
        Ok(())
    }

    pub fn decks(&self) -> &Decks { self.world.resource::<Decks>() }
}
