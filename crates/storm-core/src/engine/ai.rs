//! Hook for the AI commanders (lot P8.1, E10).
//!
//! A side commanded by the AI has a `Commander` (written in the `storm-ai` crate). The engine
//! calls it once a simulated second, between two ticks, with a `SideView`: what that side knows
//! (its own units, its tactical picture, its formations), never the truth about the enemy. The
//! commander answers with ordinary orders (`Command`), which travel like the player's: through
//! the side's network, with the order delays of lot P7.6. An order to a unit out of reach is lost
//! (the commander sees it did not happen and decides again).
//!
//! Determinism: the commander runs inside the step, at fixed ticks, on sorted inputs; its own
//! state is saved with the world (`AiData::states`) and rebuilt on load by the factory that the
//! `storm-ai` crate installs. Its orders are not journaled: a replay runs the commander again and
//! it gives the same orders. Each decision of the operational and theatre levels is written to
//! the decision log with its reason (E10 I5), shown at the debriefing (P9).

use super::{Command, Engine, Motion, Tick, Unit, UnitId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Level of a decision in the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level { Theatre, Operational, Tactical }

/// One line of the decision log: when, which side, which level, what and why (French, shown
/// to the player at the debriefing).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decision { pub tick: Tick, pub side: u8, pub level: Level, pub text: String }

/// What a commander returns from one call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thought {
    pub orders: Vec<Command>,
    pub decisions: Vec<(Level, String)>,
    /// Missions defined at the side's headquarters (no delay), before the orders are sent:
    /// (id, name, kind); ids are `side << 24 | n`.
    pub missions: Vec<(u32, String, super::missions::MissionKind)>,
    /// Missions cancelled.
    pub cancel: Vec<u32>,
    /// Links set on the side's missions (point 7.4), at the headquarters (no delay), after the
    /// missions are defined and before the orders are sent: (mission id, links). A link refused
    /// by `Engine::set_mission_links` is dropped.
    pub links: Vec<(u32, super::missions::MissionLinks)>,
    /// Coordination groups put on the side's missions (point 7.4), after `links`: (mission id,
    /// group name); the group is found or created by name (`Engine::coord_group`) and set on the
    /// mission's links, the others kept. A link refused is dropped.
    pub coord: Vec<(u32, String)>,
    /// Planning of the side's missions (series 1: flights, launch threshold, time on target),
    /// after `coord`: (mission id, planning). A planning refused is dropped.
    pub plans: Vec<(u32, super::strikes::StrikePlanning)>,
    /// Chosen times on target of coordination groups (series 1), after `plans`: (group name,
    /// tick); the group is found or created by name.
    pub group_tot: Vec<(String, Tick)>,
    /// Point 25.3 (lot M22): channels the side declares through the minefields it lays, at the
    /// headquarters (no delay), before the orders are sent; a channel of another side is dropped.
    pub channels: Vec<super::navalops::Channel>,
    /// Registry 26.35 (g): the side's ground missions given a new kind and zone in place (a
    /// formation changing role keeps its mission), at the headquarters (no delay), after the
    /// missions are defined: (mission id, new kind). A change refused is dropped.
    pub retask: Vec<(u32, super::missions::MissionKind)>,
}

/// An AI commander for one side.
pub trait Commander: Send + Sync {
    fn side(&self) -> u8;
    /// Called once a simulated second. Must depend only on its own state and the view.
    fn think(&mut self, view: &SideView) -> Thought;
    /// State to save with the world; `factory(side, state)` rebuilds the same commander.
    fn save(&self) -> Vec<u8>;
}

/// Rebuilds a commander from its saved state.
pub type Factory = fn(side: u8, state: &[u8]) -> Result<Box<dyn Commander>, String>;

static FACTORY: OnceLock<Factory> = OnceLock::new();

/// Installed once by the `storm-ai` crate, so that saves and replays rebuild their commanders.
pub fn install(f: Factory) { let _ = FACTORY.set(f); }

/// Registry 26.32: makes a new commander of a side from its settings (doctrine, profile,
/// difficulty as `storm_ai` numbers them), for `Command::Delegate`.
pub type Maker = fn(side: u8, cfg: [u8; 3]) -> Box<dyn Commander>;

static MAKER: OnceLock<Maker> = OnceLock::new();

/// Installed once by the `storm-ai` crate, with `install`.
pub fn install_maker(f: Maker) { let _ = MAKER.set(f); }

/// Registry 26.32: units given by `Command::DelegateUnit`, waiting for the `Command::Delegate`
/// applied after them in the same tick (not saved: both are applied in one tick).
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default)]
pub struct DelegationDraft(pub BTreeMap<u8, std::collections::BTreeSet<UnitId>>);

/// Saved part of the AI: orders in transit, commanders' states, decision log (save format 9).
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AiData {
    pub next_seq: u64,
    /// Orders of the commanders waiting for their tick, keyed by (tick, sequence).
    pub pending: BTreeMap<(Tick, u64), Command>,
    /// Commanders' states by side, as of the last snapshot.
    pub states: BTreeMap<u8, Vec<u8>>,
    pub log: Vec<Decision>,
    /// Orders lost because their unit was out of reach of its network.
    pub lost: u64,
}

impl AiData {
    pub fn is_empty(&self) -> bool { self.pending.is_empty() && self.states.is_empty() && self.log.is_empty() && self.next_seq == 0 }
}

/// What an AI commander commands (point 7.7, decision of P of 05/12/2026: delegation of a
/// component and allies commanded by the AI). Without a scope, a commander commands its whole
/// side. With one, only the units it covers: of the domains named (`domains`, bits of AIR,
/// SURFACE, SUBSURFACE, LAND; 0 for all; a ship counts for the sea, surface and subsurface alike,
/// an aircraft on the ground for the air), and among `units` when it is not empty (the units of
/// the allied nations, resolved by the scenario). The rest stays with the player. The commander
/// sees and orders only its units and its own missions (`missions`, those it defined while
/// scoped), and leaves the side-wide choices (rules of engagement, escalation, cyber, side-wide
/// tactics and logistics) to the player.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scope {
    pub domains: u8,
    pub units: std::collections::BTreeSet<UnitId>,
    pub missions: std::collections::BTreeSet<u32>,
}

impl Scope {
    /// Whether the scope covers a unit (of the commander's side).
    pub fn covers(&self, u: &Unit) -> bool {
        use super::sense::{AIR, LAND, SUBSURFACE, SURFACE};
        let d = match u.motion { Motion::Air(_) => AIR, Motion::Ground(_) => LAND, _ => SURFACE | SUBSURFACE };
        (self.domains == 0 || self.domains & d != 0) && (self.units.is_empty() || self.units.contains(&u.id))
    }
}

/// Scopes of the AI commanders by side (format 46, point 7.7); a side absent: its commander
/// commands it all.
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AiScopes(pub BTreeMap<u8, Scope>);

/// The commanders call at this phase of each second: after the sensors (phase 50), so that they
/// read a fresh picture.
pub const THINK_PHASE: u64 = 75;

/// Point 7.13: fuel figures of an aircraft model for the planning of the refuelling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FuelRates { pub fuel_max: f64, pub per_m: f64, pub loiter: f64 }

/// What one side knows: its own units in full, its picture of the others. The only door from a
/// commander to the world (E10 I2: an honest AI).
pub struct SideView<'a> {
    e: &'a Engine,
    side: u8,
    /// Point 27.24: missions waiting in the order queue for the units, read once per view.
    scheduled: std::cell::OnceCell<BTreeMap<UnitId, u32>>,
}

/// A contact of the side's picture, as the side knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactView {
    pub contact: u32,
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub hdg: f64,
    pub spd: f64,
    /// Radius of the position error (m).
    pub error: f64,
    pub class: super::sense::Class,
    /// Domain bit once classified, else the domain the sensors reported.
    pub domain: u8,
    /// Platform (base index) once identified.
    pub platform: Option<u32>,
    pub first: Tick,
    pub last: Tick,
    /// The position is known, not only a bearing.
    pub solved: bool,
}

/// What the commander knows of one of its own submarines to choose its depth (point 26.3): its
/// model's limits, the sea floor and the sound layer where it is, its battery. Own data and
/// oceanography only (bathythermograph, charts), nothing about the enemy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubDepth {
    /// Deepest operating depth of the model (m, negative) and deepest depth of its diesel plant
    /// (m, negative; 0 when it has none or the base gives none).
    pub max_depth: f64,
    pub snorkel: f64,
    /// Deepest depth the sea floor allows (m, negative) and depth of the floor (m, positive).
    pub seabed: Option<(f64, f64)>,
    /// Ocean data loaded (else the placeholder isovelocity sea).
    pub ocean: bool,
    /// Sonic layer depth where it is (m, positive), from the ocean data.
    pub layer: Option<f64>,
    /// Share of the battery left (1 without a battery).
    pub battery: f64,
    /// Diesel-electric boat that must come up to snorkel depth to recharge its battery (no
    /// reactor, no air-independent store left, fuel left).
    pub diesel: bool,
    /// Unmanned underwater vehicle (battery only).
    pub uuv: bool,
}

/// An object of a space product for the AI (lot P11.9): product, lat, lon (rad), error (m),
/// domain bit, platform when identified, delivery time (Unix s).
/// Lot M30a (point 27.17): the time of the shot comes last (the delivery time before it).
pub type SeenBySpace = (u32, f64, f64, f64, u8, Option<u32>, f64, f64);

impl<'a> SideView<'a> {
    pub fn new(e: &'a Engine, side: u8) -> SideView<'a> { SideView { e, side, scheduled: std::cell::OnceCell::new() } }
    pub fn side(&self) -> u8 { self.side }
    pub fn tick(&self) -> Tick { self.e.tick() }
    pub fn seed(&self) -> u64 { self.e.seed() }
    /// Unix time (s) of the current tick.
    pub fn utc(&self) -> f64 { self.e.utc() }
    /// Own units alive, in id order.
    /// The side's units alive that the commander commands (point 7.7: within its scope).
    pub fn own(&self) -> Vec<Unit> { self.e.index.values().filter_map(|&e| self.e.world.get::<Unit>(e)).filter(|u| u.side == self.side && u.alive && self.covers(u)).copied().collect() }
    pub fn unit(&self, id: UnitId) -> Option<Unit> { self.e.unit(id).filter(|u| u.side == self.side && self.covers(u)) }
    fn covers(&self, u: &Unit) -> bool { self.e.world.resource::<AiScopes>().0.get(&self.side).is_none_or(|s| s.covers(u)) }
    /// Point 7.7: the commander commands only part of its side (delegation, allies).
    pub fn scoped(&self) -> bool { self.e.world.resource::<AiScopes>().0.contains_key(&self.side) }
    /// Registry 26.32: the side's units alive that the commander does not command (kept by the
    /// player, scoped commander only), in id order: friends it reckons with, never orders.
    pub fn kept(&self) -> Vec<Unit> {
        if !self.scoped() { return Vec::new(); }
        self.e.index.values().filter_map(|&e| self.e.world.get::<Unit>(e)).filter(|u| u.side == self.side && u.alive && !self.covers(u)).copied().collect()
    }
    /// Confirmed contacts of the side's picture, in contact order.
    pub fn contacts(&self) -> Vec<ContactView> {
        let pics = self.e.world.resource::<super::sense::Pictures>();
        let Some(p) = pics.0.get(&self.side) else { return Vec::new() };
        // Point 26.33: the AI leaves the neutrals alone (they announce themselves, hypothesis H).
        p.confirmed().filter(|t| !self.e.neutral_track(t)).map(|t| ContactView {
            contact: t.contact, lat: t.lat, lon: t.lon, alt: t.alt, hdg: t.hdg, spd: t.spd, error: t.error, class: t.class,
            domain: if t.domain != 0 { t.domain } else { t.sensed },
            platform: if t.class == super::sense::Class::Identified { self.e.unit(t.src).map(|u| u.platform) } else { None },
            first: t.first, last: t.last, solved: t.solved,
        }).collect()
    }
    /// The side's formations: (index, name, vehicles alive).
    pub fn formations(&self) -> Vec<(u32, String, Vec<UnitId>)> {
        self.e.world.resource::<super::Formations>().0.iter().enumerate().filter_map(|(i, f)| {
            let alive: Vec<UnitId> = f.units.iter().copied().filter(|id| self.unit(*id).is_some_and(|u| u.alive)).collect();
            (!alive.is_empty()).then(|| (i as u32, f.name.clone(), alive))
        }).collect()
    }
    /// The side's missions (all states), by id.
    pub fn missions(&self) -> Vec<&super::missions::MissionRec> {
        let scope = self.e.world.resource::<AiScopes>().0.get(&self.side);
        self.e.missions().values().filter(|m| m.side == self.side && scope.is_none_or(|s| s.missions.contains(&m.id))).collect()
    }
    /// Mission of an own unit. Point 27.24: a mission the scenario gives it later (`delay_min`)
    /// counts already (its units were seen free and taken for the commander's own missions).
    pub fn mission_of(&self, id: UnitId) -> Option<u32> { self.unit(id).and_then(|_| self.e.mission_of(id).or_else(|| self.scheduled.get_or_init(|| self.e.scheduled_missions()).get(&id).copied())) }
    /// Point 27.24: the side's own setting of an air logistics option (`airlog::NAMES`), set by the
    /// scenario or the player: 0 none, 1 on, 2 off.
    pub fn air_logistics_code(&self, k: usize) -> u8 { self.e.air_logistics().codes(self.side, None).get(k).copied().unwrap_or(0) }
    /// Point 27.24: the side's own setting of an air tactic (`airtactics::NAMES`): 0 none, 1 on, 2 off.
    pub fn air_tactic_code(&self, k: usize) -> u8 { self.e.air_tactics().sides.get(&self.side).and_then(|a| a.get(k).copied()).unwrap_or(0) }
    /// Whether the chain trigger of a waiting mission of the side can still fire (point 7.4).
    /// Series 1: planning of one of the side's missions (flights, launch threshold, time on target).
    pub fn strike_plan(&self, id: u32) -> super::strikes::StrikePlanning {
        if self.e.missions().get(&id).is_some_and(|m| m.side == self.side) { self.e.strike_plan(id) } else { Default::default() }
    }
    pub fn link_can_fire(&self, id: u32) -> bool { self.e.missions().get(&id).is_some_and(|m| m.side == self.side) && self.e.link_can_fire(id) }
    /// Name of a coordination group of the side (point 7.4).
    pub fn coord_group_name(&self, group: u32) -> Option<&str> { (group >> 24 == u32::from(self.side)).then(|| self.e.coord_group_name(group)).flatten() }
    /// The side's objectives and current phase.
    pub fn objectives(&self) -> Vec<&super::missions::Objective> { self.e.objectives().iter().filter(|o| o.side == self.side).collect() }
    pub fn phase(&self) -> u32 { self.e.phase(self.side) }
    /// Registry 50.4: the end time the scenario set, if any (not the safety limit): the commander
    /// knows how long its operation may last, as a real one knows its deadline.
    pub fn end_tick(&self) -> Option<Tick> { let s = self.e.end_spec(); if s.safety { None } else { s.at } }
    /// Rounds left on an own unit for weapons reaching the domains (bits).
    pub fn rounds_for(&self, id: UnitId, domains: u8) -> u32 { if self.unit(id).is_some() { self.e.rounds_for(id, domains) } else { 0 } }
    /// Reach (m) of a platform's weapons against each target domain (air, surface, land,
    /// subsurface): the longest weapon any unit of that type carries. Type knowledge, as from
    /// open sources: used for identified contacts and for the side's own units.
    pub fn type_reach(&self, platform: u32) -> [f64; 4] {
        let models = &self.e.world.resource::<super::weapons::WeaponModels>().0;
        let ars = &self.e.world.resource::<super::weapons::Arsenals>().0;
        let mut r = [0.0f64; 4];
        // Walks the index without copying every unit (lot P10.78).
        for u in self.e.index.values().filter_map(|&e| self.e.world.get::<Unit>(e)).filter(|u| u.platform == platform) {
            let Some(a) = ars.get(&u.id) else { continue };
            for w in a.launchers.iter().map(|l| l.weapon).chain(a.stores.iter().map(|s| s.weapon)) {
                if let Some(m) = models.get(w as usize) && m.decoy.is_none() { for (x, y) in r.iter_mut().zip(m.range_max) { *x = x.max(y); } }
            }
        }
        // Registry 26.28 (b): an attack helicopter fights through its ground kit (lot P10.107:
        // Ataka, S-8 rockets, gun), not through launchers; its reach against land targets is the
        // longest of its kit's weapons with rounds (the Ka-52 and Mi-28N were never given a strike).
        let direct = &self.e.world.resource::<super::combat::DirectModels>().0;
        let vehicles = &self.e.world.resource::<super::combat::Vehicles>().0;
        for u in self.e.index.values().filter_map(|&e| self.e.world.get::<Unit>(e)).filter(|u| u.platform == platform && matches!(u.motion, Motion::Air(_))) {
            let Some(v) = vehicles.get(&u.id) else { continue };
            let kit = v.guns.iter().filter(|g| g.rounds() > 0).filter_map(|g| direct.get(g.model as usize)).map(|m| m.range).fold(0.0, f64::max);
            r[2] = r[2].max(kit);
        }
        r
    }
    /// Series 1 (point 7.15): longest reach (m) of an own unit's long-range weapons with rounds left
    /// against the domains (bits), 0 when it is no launcher of a strike (aircraft are none).
    pub fn strike_reach(&self, id: UnitId, domains: u8) -> f64 {
        if self.unit(id).is_none() { return 0.0; }
        let models = &self.e.world.resource::<super::weapons::WeaponModels>().0;
        let Some(a) = self.e.world.resource::<super::weapons::Arsenals>().0.get(&id) else { return 0.0 };
        self.e.strike_launchers(id, domains).iter().filter(|(_, w)| a.rounds(*w) > 0).filter_map(|(_, w)| models.get(*w as usize))
            .map(|m| [(super::sense::SURFACE, 1usize), (super::sense::LAND, 2usize)].iter().filter(|(b, _)| domains & b != 0).map(|(_, d)| m.range_max[*d]).fold(0.0, f64::max))
            .fold(0.0, f64::max)
    }
    /// Point 26.3: depth data of an own submarine (`None` for any other unit).
    pub fn sub_depth(&self, id: UnitId) -> Option<SubDepth> {
        use crate::naval::Store;
        let u = self.unit(id)?;
        let Motion::Sea(i) = u.motion else { return None };
        let m = self.e.sea_model(i).filter(|m| m.submarine)?;
        let ac = self.e.world.resource::<super::sense::Acoustics>();
        let ocean = ac.ocean.identity() != super::motion::NO_OCEAN;
        let layer = if ocean { crate::acoustic::sonic_layer_depth(&ac.ocean.profile(u.lat, u.lon, crate::acoustic::propagation_month(crate::acoustic::month_of(self.e.now_unix())))) } else { None };
        let has = |st: Store| m.plants.iter().any(|p| p.store == st);
        let diesel = has(Store::Fuel) && !has(Store::Unlimited) && m.battery_max > 0.0 && u.aip <= 0.0 && u.fuel > 0.0;
        Some(SubDepth { max_depth: m.max_depth, snorkel: m.snorkel, seabed: self.e.seabed_limit(id), ocean, layer,
                        battery: if m.battery_max > 0.0 { (u.battery / m.battery_max).clamp(0.0, 1.0) } else { 1.0 }, diesel, uuv: m.battery_only() })
    }
    /// Whether an own unit carries a camera or an infrared sensor able to see ground targets
    /// (reconnaissance).
    /// Point 7.4 (IA2.4): whether an own unit is a tanker, or an early warning aircraft.
    pub fn is_tanker(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.is_tanker(id) }
    pub fn is_aew(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.is_aew(id) }
    pub fn sees_ground(&self, id: UnitId) -> bool {
        if self.unit(id).is_none() { return false; }
        let models = &self.e.world.resource::<super::sense::SensorModels>().0;
        self.e.world.resource::<super::sense::Fits>().0.get(&id).is_some_and(|v| v.iter().any(|f| models.get(f.model as usize)
            .is_some_and(|m| m.domains & super::sense::LAND != 0 && matches!(m.kind, super::sense::SensorKind::Visual | super::sense::SensorKind::Infrared))))
    }
    /// Domain of an own unit (air, surface, subsurface, land; 0 for an aircraft on the ground).
    pub fn domain(&self, u: &Unit) -> u8 { super::sense::domain_of(u) }
    pub fn is_ground(&self, u: &Unit) -> bool { matches!(u.motion, Motion::Ground(_)) }
    /// GNSS jammers of an own unit (lot P11.5.i): whether one is on, and the longest airborne
    /// radius (m). Its own equipment: the side knows it.
    pub fn gnss_jammer(&self, id: UnitId) -> Option<(bool, f64)> {
        self.unit(id)?;
        let v = self.e.gnss_jammers(id)?;
        Some((v.iter().any(|j| j.on), v.iter().map(|j| j.range_air).fold(0.0, f64::max)))
    }
    /// GNSS jamming (0 to 1) the side knows of at a point (rad), for an airborne or a ground
    /// receiver (lot P11.5, end): zones of the scenario, its own jammers switched on, and the
    /// enemy jammers switched on that it holds as contacts (a jammer radiates). Nothing when
    /// space is off. Same knowledge as the player's map (honest AI, F-121).
    pub fn gnss_known(&self, lat: f64, lon: f64, airborne: bool) -> f64 {
        if !self.e.space_enabled() { return 0.0; }
        let pics = self.e.world.resource::<super::sense::Pictures>();
        let pic = pics.0.get(&self.side);
        let g = self.e.gnss_jam();
        let at = |la: f64, lo: f64, ground: f64, air: f64| super::gnss::jam_intensity(super::motion::distance(la, lo, lat, lon), if airborne { air } else { ground });
        // Zones of the scenario are fixed: known from the start, before the first check.
        let zones = g.zones.iter().map(|z| at(z.lat, z.lon, z.range_ground, z.range_air));
        // Lot M30a (point 27.17): an enemy jammer where the side's track puts it (it was its true
        // position); its own jammers where they are.
        let jammers = g.active.iter().filter_map(|s| {
            let u = s.unit?;
            if self.e.unit(u).is_some_and(|x| x.side == self.side) { return Some(at(s.lat, s.lon, s.range_ground, s.range_air)); }
            let t = pic.and_then(|p| p.track_of(u)).filter(|t| t.hits >= 3)?;
            Some(at(t.lat, t.lon, s.range_ground, s.range_air))
        });
        zones.chain(jammers).fold(0.0, f64::max)
    }
    /// Satellite communications jammers of an own unit (lot P11.6.h): whether one is on, and the
    /// longest radius (m).
    pub fn satcom_jammer(&self, id: UnitId) -> Option<(bool, f64)> {
        self.unit(id)?;
        let v = self.e.satcom_jammers(id)?;
        Some((v.iter().any(|j| j.on), v.iter().map(|j| j.range).fold(0.0, f64::max)))
    }
    /// Lot M30a (point 27.22): radar jammers of an own unit: whether one is on.
    /// Lot M31d (point 26.10): whether an own unit's radar jammer is run by its escort mission.
    pub fn escort_jamming(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.escort_jamming(id) }
    /// Lot V0d: whether an own unit's jammers are run by its electronic support mission.
    pub fn ew_support_jamming(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.ew_support_unit(id) }
    /// Lot M31d (point 26.22): the side's own shoot-and-scoot setting (0 none, 1 on, 2 off).
    pub fn shoot_scoot_code(&self) -> u8 { self.e.emplacement().sides.get(&self.side).copied().unwrap_or(0) }
    pub fn radar_jammer(&self, id: UnitId) -> Option<bool> {
        self.unit(id)?;
        let v = self.e.world.resource::<super::sense::Jammers>().0.get(&id)?;
        (!v.is_empty()).then(|| v.iter().any(|j| j.on))
    }
    /// Lot M30a (point 27.22): communications jammers of an own unit: whether one is on.
    pub fn comm_jammer(&self, id: UnitId) -> Option<bool> {
        self.unit(id)?;
        let v = self.e.world.resource::<super::comms::Comms>().jammers.get(&id)?;
        (!v.is_empty()).then(|| v.iter().any(|j| j.on))
    }
    /// Lot M30a (point 27.17): dazzling laser of an own unit: whether it is on.
    pub fn laser(&self, id: UnitId) -> Option<bool> {
        self.unit(id)?;
        self.e.counter_space().lasers.get(&id).map(|l| l.on)
    }
    /// Whether an own drone is steered by satellite (lot P11.6.h).
    pub fn sat_drone(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.satcom_jam().drones.contains_key(&id) }
    /// Whether an own unit's satellite link is cut, or the drone is returning for want of it.
    pub fn sat_cut(&self, id: UnitId) -> bool {
        self.unit(id).is_some() && (self.e.satcom_jam().cut.contains_key(&id) || self.e.satcom_jam().returning.contains_key(&id))
    }
    /// Early warnings given to the side in the last second (lot P11.7): each is seen by one
    /// thought only (the commanders think every second, after the warnings).
    pub fn fresh_warnings(&self) -> Vec<super::early_warning::Warning> {
        let t = self.tick().0;
        self.e.early_warning().warnings.iter().filter(|w| w.side == self.side && w.tick.0 + 100 > t && w.tick.0 <= t).copied().collect()
    }
    /// Whether an own unit could be ordered to attack a contact of the side (lot P11.7).
    pub fn can_attack(&self, id: UnitId, contact: u32) -> bool { self.unit(id).is_some() && self.e.can_attack(id, contact) }
    /// Whether an own unit has an attack order.
    pub fn attacking(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.attack_of(id).is_some() }
    /// Whether an own aircraft is an uncrewed drone that depends on satellite navigation (lot P11.5.f).
    pub fn gnss_drone(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.gnss_jam().drones.contains(&id) }
    // ---- Lot P11.9: space ------------------------------------------------------------------
    /// Whether space is on in this scenario.
    pub fn space_on(&self) -> bool { self.e.space_enabled() }
    /// Unix time now (s).
    pub fn now_unix(&self) -> f64 { self.e.now_unix() }
    /// A pass of an enemy imaging or listening satellite known to the side, under way or starting
    /// within `lead` seconds: (satellite, start, end) in Unix time. Registry 54.5: over the
    /// theatre's reference point or over the zone of one of the side's objectives.
    pub fn enemy_isr_pass(&self, lead: f64) -> Option<(u32, f64, f64)> {
        let now = self.e.now_unix();
        self.e.watched_isr_passes(self.side).into_iter()
            .find(|p| p.aos - lead <= now && p.los >= now).map(|p| (p.sat, p.aos, p.los))
    }
    /// Emission control and radio silence of an own unit.
    pub fn emcon(&self, id: UnitId) -> Option<super::sense::Emcon> { self.unit(id).map(|_| self.e.emcon(id)) }
    pub fn radio_silent(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.world.resource::<super::comms::Comms>().silent.contains(&id) }
    /// Whether the side can ask for pictures, and the next free request number.
    pub fn can_image(&self) -> bool { self.e.side_can_image(self.side) }
    pub fn next_space_request(&self) -> u32 { self.e.next_space_request_id(self.side) }
    /// The side's requests still waiting: centre (rad).
    pub fn pending_requests(&self) -> Vec<(f64, f64)> {
        self.e.space_intel().requests.iter().filter(|r| r.side == self.side && r.state == super::intel::ReqState::Pending).map(|r| (r.lat, r.lon)).collect()
    }
    /// Objects of the side's products delivered since `since` (Unix s): (product, lat, lon,
    /// error, domain, platform when identified, delivery time).
    pub fn products_since(&self, since: f64) -> Vec<SeenBySpace> {
        let now = self.e.now_unix();
        let mut out = Vec::new();
        for p in self.e.space_products(Some(self.side)).into_iter().filter(|p| p.ready > since && p.ready <= now) {
            for o in &p.objects {
                let platform = (o.class == super::sense::Class::Identified).then_some(o.platform);
                out.push((p.id, o.lat, o.lon, o.error, o.domain, platform, p.ready, p.shot));
            }
        }
        out
    }
    /// Rule "space weapons" of the side, its anti-satellite launchers (unit, missiles left) and
    /// whether a launcher has an order under way.
    pub fn space_roe(&self) -> super::counterspace::SpaceRoe { self.e.space_roe(self.side) }

    // ---- Geopolitics and cyber of the side (lot P12.7) ----
    pub fn geo_on(&self) -> bool { self.e.geopolitics_enabled() }
    /// Allowed level of the side and of the adversary.
    pub fn geo_allowed(&self) -> u8 { self.e.geopolitics().sides.get(self.side as usize).map_or(4, |s| s.allowed) }
    pub fn geo_foe_allowed(&self) -> u8 { self.e.geopolitics().sides.get(usize::from(self.side == 0)).map_or(4, |s| s.allowed) }
    pub fn geo_request_pending(&self) -> bool { self.e.geopolitics().sides.get(self.side as usize).is_some_and(|s| s.request.is_some()) }
    /// Gauges (legitimacy, opinion, cohesion), their start, the legitimacy threshold.
    pub fn geo_gauges(&self) -> [f64; 3] { self.e.geopolitics().sides.get(self.side as usize).map_or([100.0; 3], |s| s.gauges) }
    pub fn geo_start(&self) -> [f64; 3] { self.e.geopolitics().sides.get(self.side as usize).map_or([100.0; 3], |s| s.start) }
    pub fn geo_legitimacy_min(&self) -> f64 { self.e.geopolitics().config.legitimacy_min }
    pub fn geo_decision_ready(&self, kind: u8) -> bool {
        self.e.geopolitics().sides.get(self.side as usize).and_then(|s| s.ready.get(kind as usize)).is_some_and(|r| *r <= self.e.tick())
    }
    /// Free cyber teams of the side, operations it is preparing, its posture.
    pub fn cyber_free(&self) -> u8 { let c = self.e.cyber(); c.teams[self.side as usize].saturating_sub(c.busy(self.side)) }
    pub fn cyber_preparing(&self) -> u8 { self.e.cyber().ops.iter().filter(|o| o.side == self.side && o.state == super::cyber::OpState::Preparing).count() as u8 }
    pub fn cyber_posture(&self) -> u8 { self.e.cyber().posture[self.side as usize] }
    /// Enemy operations against the side detected within the last `window_s` seconds.
    pub fn cyber_intrusions(&self, window_s: f64) -> usize {
        let c = self.e.cyber();
        let from = self.e.tick().0.saturating_sub((window_s / crate::time::TICK_S) as u64);
        c.events.iter().filter(|ev| ev.kind == super::cyber::CyberEventKind::Detected && ev.tick.0 >= from
            && c.ops.iter().any(|o| o.id == ev.op && o.target_side == self.side)).count()
    }
    /// Whether operation `kind` suits the unit behind `contact` (the target the operation needs).
    pub fn cyber_suits(&self, kind: u8, contact: u32) -> bool { self.e.cyber_target(self.side, kind, contact).is_some() }
    /// Whether the side ran an operation against the unit behind `contact` within 24 h.
    pub fn cyber_tried(&self, contact: u32) -> bool {
        let Some(src) = self.e.world.resource::<super::sense::Pictures>().0.get(&self.side).and_then(|p| p.tracks.get(&contact)).map(|t| t.src) else { return false };
        let from = self.e.tick().0.saturating_sub((super::cyber::REPEAT_WINDOW_S / crate::time::TICK_S) as u64);
        self.e.cyber().ops.iter().any(|o| o.side == self.side && o.target == src && o.made.0 >= from)
    }
    pub fn asat_launchers(&self) -> Vec<(UnitId, u8, f64)> {
        self.e.counter_space().asats.iter().filter(|(k, _)| self.unit(**k).is_some_and(|u| u.alive)).map(|(k, a)| (*k, a.rounds, a.ceiling)).collect()
    }
    pub fn asat_busy(&self, id: UnitId) -> bool {
        self.e.counter_space().orders.iter().any(|o| o.unit == id && matches!(o.state, super::counterspace::AsatState::Waiting | super::counterspace::AsatState::Flying { .. }))
    }
    /// The enemy imaging satellite passing most often over the theatre (its reference point and the
    /// side's objective zones, registry 54.5) in the coming day among
    /// those that come below `ceiling` (m) within six hours (anti-satellite target).
    pub fn asat_target(&self, ceiling: f64) -> Option<u32> {
        let now = self.e.now_unix();
        let sp = self.e.space();
        // Registry 54.5: the passes over the reference point and over the side's objective zones.
        let passes = self.e.watched_isr_passes(self.side);
        sp.sats.iter().enumerate()
            .filter(|(i, s)| s.family() == "isr" && s.side.is_some_and(|x| x != self.side) && s.known_to(Some(self.side)) && !self.e.satellite_destroyed(*i as u32))
            .filter(|(i, _)| self.e.satellite_track(*i, now, now + 6.0 * 3600.0, 600.0).iter().flatten().any(|p| p.alt < ceiling))
            .map(|(i, _)| (i as u32, passes.iter().filter(|p| p.sat == i as u32 && p.aos >= now && p.aos <= now + 86_400.0).count()))
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map(|(i, _)| i)
    }
    /// Name of a satellite known to the side.
    pub fn sat_name(&self, i: u32) -> String { self.e.space().sats.get(i as usize).filter(|s| s.known_to(Some(self.side))).map(|s| s.name.clone()).unwrap_or_default() }
    /// Whether an own unit carries satellite-guided weapons with rounds left (lot P11.9, point 8.9).
    pub fn gnss_armed(&self, id: UnitId) -> bool {
        if self.unit(id).is_none() { return false; }
        let guided = &self.e.world.resource::<super::gnss::GnssJam>().guided;
        self.e.arsenal(id).is_some_and(|a| a.launchers.iter().any(|l| guided.contains_key(&l.weapon) && (l.ready > 0 || l.reserve > 0)))
    }

    /// Whether an order to this own unit can reach it now (always true without networks).
    pub fn reachable(&self, id: UnitId) -> bool {
        let cm = self.e.world.resource::<super::comms::Comms>();
        !cm.networked.contains(&self.side) || !cm.fits.contains_key(&id) || cm.reach(self.side, id).is_some()
    }
}

/// Lot M22 (naval missions of the AI): what the side knows of its own naval means and of the
/// mines it knows. Own equipment, own stores and the side's own mine picture only.
impl<'a> SideView<'a> {
    /// First mine launcher of an own unit with mines left: (launcher, mines left, shallowest and
    /// deepest sea floor the mine suits, m).
    pub fn mine_launcher(&self, id: UnitId) -> Option<(u16, u32, f64, f64)> {
        self.unit(id)?;
        let models = &self.e.world.resource::<super::weapons::WeaponModels>().0;
        let a = self.e.world.resource::<super::weapons::Arsenals>().0.get(&id)?;
        a.launchers.iter().enumerate().find_map(|(k, l)| {
            let m = models.get(l.weapon as usize).filter(|m| m.kind == super::weapons::WeaponKind::Mine)?;
            let stock = l.ready + l.reserve + a.stores.iter().filter(|s| s.weapon == l.weapon).map(|s| s.count).sum::<u32>();
            (stock > 0).then(|| (k as u16, stock, m.range_min[0], m.range_min[1].max(m.range_min[0])))
        })
    }
    /// Whether an own unit carries a mine-hunting or side-scan sonar.
    pub fn mine_hunter(&self, id: UnitId) -> bool {
        if self.unit(id).is_none() { return false; }
        let models = &self.e.world.resource::<super::sense::SensorModels>().0;
        self.e.world.resource::<super::sense::Fits>().0.get(&id).is_some_and(|v| v.iter().any(|f| models.get(f.model as usize)
            .is_some_and(|m| matches!(m.kind, super::sense::SensorKind::MineHunting | super::sense::SensorKind::SideScan))))
    }
    /// Lot M30a (point 27.12): whether an own ship can clear mines (a mine-hunting sonar: the
    /// engine neutralises only with it; a side-scan vehicle only finds them).
    pub fn mine_neutraliser(&self, id: UnitId) -> bool {
        if self.unit(id).is_none() { return false; }
        let models = &self.e.world.resource::<super::sense::SensorModels>().0;
        self.e.world.resource::<super::sense::Fits>().0.get(&id).is_some_and(|v| v.iter().any(|f| models.get(f.model as usize)
            .is_some_and(|m| m.kind == super::sense::SensorKind::MineHunting)))
    }
    /// Whether an own aircraft carries a dipping sonar (lot M12).
    pub fn dipping_sonar(&self, id: UnitId) -> bool {
        if !self.unit(id).is_some_and(|u| matches!(u.motion, Motion::Air(_))) { return false; }
        let models = &self.e.world.resource::<super::sense::SensorModels>().0;
        self.e.world.resource::<super::sense::Fits>().0.get(&id).is_some_and(|v| v.iter().any(|f| models.get(f.model as usize).is_some_and(|m| m.sonar.is_some_and(|s| s.depth > 0.0))))
    }
    /// Mines of other sides the side knows (found, seen): (mine, lat, lon).
    pub fn known_mines(&self) -> Vec<(u32, f64, f64)> {
        self.e.naval_ops().mines.values().filter(|m| m.side != self.side && m.known & (1 << self.side) != 0).map(|m| (m.id, m.lat, m.lon)).collect()
    }
    /// Registry 26.18: whether a mine the side knows is a moored one (its case floats under the
    /// surface: swept faster than hunted).
    pub fn mine_moored(&self, mine: u32) -> bool {
        self.e.naval_ops().mines.get(&mine).is_some_and(|m| m.side == self.side || m.known & (1 << self.side) != 0)
            && self.e.mine_settings().moored.contains_key(&mine)
    }
    /// Mines that fired at the side's ships since `since`: (tick, lat, lon of the burst). Lot
    /// M30a (point 27.13): the point of the burst (it was the ship's position when the AI looked,
    /// possibly kilometres on); the ship's position for a log saved before the bursts were logged.
    pub fn mine_hits_since(&self, since: Tick) -> Vec<(Tick, f64, f64)> {
        use super::weapons::Event;
        let log = &self.e.world.resource::<super::weapons::EngageLog>().0;
        let recent: Vec<&Event> = log.iter().rev().take_while(|ev| !matches!(ev, Event::MineFired { t, .. } | Event::MineBurst { t, .. } if *t < since)).collect();
        let burst: BTreeMap<u32, (f64, f64)> = recent.iter().filter_map(|ev| match **ev { Event::MineBurst { mine, lat, lon, .. } => Some((mine, (lat, lon))), _ => None }).collect();
        let mut out: Vec<(Tick, f64, f64)> = recent.iter().filter_map(|ev| match **ev {
                Event::MineFired { t, mine, target, .. } => self.unit(target).map(|u| { let (la, lo) = burst.get(&mine).copied().unwrap_or((u.lat, u.lon)); (t, la, lo) }),
                _ => None,
            }).collect();
        out.reverse();
        out
    }
    /// Share of its fuel an own ship or aircraft has left (None for the others).
    pub fn fuel_share(&self, id: UnitId) -> Option<f64> {
        let u = self.unit(id)?;
        let max = match u.motion {
            Motion::Sea(i) => self.e.world.resource::<super::SeaModels>().0.get(i as usize)?.fuel_max,
            Motion::Air(i) => self.e.world.resource::<super::AirModels>().0.get(i as usize)?.fuel_max,
            _ => return None,
        };
        (max > 0.0).then(|| (u.fuel / max).clamp(0.0, 1.0))
    }
    /// Registry 26.28: an own aircraft in the air whose mission would send it home at once (the
    /// bingo test of `missions::steer`, 5 % margin): giving it a mission ends that mission at the
    /// next step.
    pub fn at_bingo(&self, id: UnitId) -> bool {
        let Some(u) = self.unit(id) else { return false };
        let Motion::Air(i) = u.motion else { return false };
        if u.home.is_none() || matches!(u.task, super::Task::Grounded { .. }) { return false; }
        self.e.world.resource::<super::AirModels>().0.get(i as usize).is_some_and(|am| u.fuel <= super::motion::bingo_fuel(am, &u) * 1.05)
    }
    /// Point 7.13: fuel of an own aircraft's model at `alt` (m): tanks (kg), fuel per metre at
    /// cruise with 15 % for wind and manoeuvres (kg/m, as `motion::bingo_fuel`), loiter flow
    /// (kg/s), all with full tanks (planning of the refuelling).
    pub fn fuel_rates(&self, id: UnitId, alt: f64) -> Option<FuelRates> {
        let u = self.unit(id)?;
        let Motion::Air(i) = u.motion else { return None };
        let m = self.e.world.resource::<super::AirModels>().0.get(i as usize)?;
        let at = m.at(alt);
        let mass = m.mass(m.fuel_max);
        let v = at.v_cruise().clamp(0.6 * at.v_loiter(), at.v_max().max(0.6 * at.v_loiter())).max(1.0);
        let vl = at.v_loiter().max(1.0);
        Some(FuelRates { fuel_max: m.fuel_max, per_m: at.flow_thrust(at.drag(v, 1.0, mass)) / v * 1.15, loiter: at.flow_thrust(at.drag(vl, 1.0, mass)) })
    }
    /// Point 7.13: fuel an own tanker can give now (kg, above its own reserve), None for the others.
    pub fn tanker_offload(&self, id: UnitId) -> Option<f64> { self.unit(id)?; self.e.tanker_offload(id) }
    /// Point 7.13: fuel an own tanker can give with full tanks at its base (kg): its tanks less
    /// `airlog::TANKER_KEEP` times the 10 % reserve of its bingo fuel at the base.
    pub fn tanker_capacity(&self, id: UnitId) -> Option<f64> {
        if !self.is_tanker(id) { return None; }
        let u = self.unit(id)?;
        let Motion::Air(i) = u.motion else { return None };
        let m = self.e.world.resource::<super::AirModels>().0.get(i as usize)?;
        Some((m.fuel_max * (1.0 - super::airlog::TANKER_KEEP * 0.10)).max(0.0))
    }
    /// Fuel cargo of an own replenishment ship (kg left), lot M12.
    pub fn ras_cargo(&self, id: UnitId) -> Option<f64> { self.unit(id)?; self.e.naval_ops().cargo.get(&id).copied().filter(|c| *c > 0.0) }
    /// Registry 26.18: whether an own ship carries munitions for the others.
    pub fn ras_supply(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.logistics().freight.get(&id).is_some_and(|f| f.values().any(|n| *n > 0)) }
    /// Registry 26.18: whether an own ship has an empty launcher of a weapon that the own supply
    /// ship `tanker` carries.
    pub fn ras_wants_stores(&self, id: UnitId, tanker: UnitId) -> bool {
        if self.unit(id).is_none() || self.unit(tanker).is_none() { return false; }
        let Some(f) = self.e.logistics().freight.get(&tanker) else { return false };
        self.e.world.resource::<super::weapons::Arsenals>().0.get(&id).is_some_and(|a| a.launchers.iter()
            .any(|l| l.capacity > 0 && l.ready == 0 && l.reserve == 0 && l.loading.is_none() && f.get(&l.weapon).is_some_and(|n| *n > 0)))
    }
    /// Whether an own ship is replenishing (on its way or alongside).
    pub fn replenishing(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.naval_ops().ras.contains_key(&id) }
    /// Ships replenishing from an own tanker.
    pub fn ras_receivers(&self, tanker: UnitId) -> usize { if self.unit(tanker).is_none() { 0 } else { self.e.naval_ops().ras.values().filter(|r| r.tanker == tanker).count() } }
    /// Whether an own unit is laying mines.
    pub fn laying(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.naval_ops().lays.contains_key(&id) }
    /// Whether an own helicopter is sent to dip.
    pub fn dip_ordered(&self, id: UnitId) -> bool { self.unit(id).is_some() && self.e.naval_ops().dips.contains_key(&id) }
    /// Depth of the sea floor at a point (m), from the side's charts (the ocean data); None on
    /// land or without data.
    pub fn water_depth(&self, lat: f64, lon: f64) -> Option<f64> {
        super::navalops::water_depth(self.e.world.resource::<super::sense::Acoustics>(), self.e.world.resource::<super::Epoch>(), self.e.tick(), lat, lon)
    }
    /// Lot M27: land cover of the map at a point (the terrain is known to every side).
    pub fn cover(&self, lat: f64, lon: f64) -> crate::ground::Cover { self.e.land().cover(lat, lon) }
    /// Registry 26.35: the road network of the map (known to every side), if the scenario has one.
    pub fn roads(&self) -> Option<std::sync::Arc<crate::roads::RoadNet>> { self.e.roads() }
    /// Level of the escalation ladder an act of the side at a point needs (lot P12.2).
    pub fn geo_need_at(&self, lat: f64, lon: f64) -> u8 { self.e.geo_need(self.side, None, lat, lon) }
    /// Longest reach of an own unit's weapons by domain (air, surface, land, subsurface), m;
    /// mines left out.
    pub fn unit_reach(&self, id: UnitId) -> [f64; 4] {
        let mut r = [0.0f64; 4];
        if self.unit(id).is_none() { return r; }
        let models = &self.e.world.resource::<super::weapons::WeaponModels>().0;
        let Some(a) = self.e.world.resource::<super::weapons::Arsenals>().0.get(&id) else { return r };
        for w in a.launchers.iter().map(|l| l.weapon).chain(a.stores.iter().map(|s| s.weapon)) {
            if let Some(m) = models.get(w as usize) && m.decoy.is_none() && m.kind != super::weapons::WeaponKind::Mine { for (x, y) in r.iter_mut().zip(m.range_max) { *x = x.max(y); } }
        }
        r
    }
    /// Channels declared by the side (point 25.3).
    pub fn channels(&self) -> Vec<&super::navalops::Channel> { self.e.mine_channels().0.iter().filter(|c| c.side == self.side).collect() }
}

/// Lot M23 (point 7.5, artillery of the AI): longest reach (m) against land of an indirect-fire
/// weapon counted as field artillery or rocket artillery (H); theatre ballistic missiles beyond it
/// (Iskander, ATACMS) are left to the strikes (point 7.15).
pub const FIRE_UNIT_MAX_REACH: f64 = 100_000.0;

/// What the commander knows of one of its own indirect-fire units (lot M23): its own weapons,
/// rounds and orders only, as the player reads them on the unit's panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireUnit {
    pub id: UnitId,
    pub lat: f64,
    pub lon: f64,
    /// Longest reach (m) against land of its artillery weapons with rounds left.
    pub reach: f64,
    /// Rounds of those weapons left (ready, reserve and stores).
    pub rounds: u32,
    /// Rounds ready in the mounts now.
    pub ready_rounds: u32,
    /// Ready for a new fire order: an order reaches it, rounds are ready, no salvo is being fired
    /// and it has no attack order already, nor one on its way.
    pub ready: bool,
}

/// Indirect-fire weapon of field or rocket artillery (lot M23).
fn artillery_weapon(m: &super::weapons::WeaponModel) -> bool {
    m.kind == super::weapons::WeaponKind::Indirect && m.range_max[2] > 0.0 && m.range_max[2] <= FIRE_UNIT_MAX_REACH
}

/// Lot M23 (point 7.5): the side's own indirect-fire units, read only.
impl<'a> SideView<'a> {
    /// Own ground units carrying field or rocket artillery with rounds left, in id order.
    pub fn fire_units(&self) -> Vec<FireUnit> {
        let models = &self.e.world.resource::<super::weapons::WeaponModels>().0;
        let ars = &self.e.world.resource::<super::weapons::Arsenals>().0;
        let sent: Vec<UnitId> = self.attacks_on_the_way().into_iter().map(|(u, _)| u).collect();
        let mut out = Vec::new();
        for u in self.own() {
            if !matches!(u.motion, Motion::Ground(_)) { continue; }
            let Some(a) = ars.get(&u.id) else { continue };
            let mut weapons: Vec<u32> = a.launchers.iter().map(|l| l.weapon).filter(|w| models.get(*w as usize).is_some_and(artillery_weapon)).collect();
            weapons.sort_unstable();
            weapons.dedup();
            let rounds: u32 = weapons.iter().map(|w| a.rounds(*w)).sum();
            if rounds == 0 { continue; }
            let reach = weapons.iter().filter(|w| a.rounds(**w) > 0).filter_map(|w| models.get(*w as usize)).map(|m| m.range_max[2]).fold(0.0, f64::max);
            let arty: Vec<&super::weapons::Launcher> = a.launchers.iter().filter(|l| weapons.contains(&l.weapon)).collect();
            let ready_rounds: u32 = arty.iter().map(|l| l.ready).sum();
            let firing = arty.iter().any(|l| l.salvo.is_some());
            let ready = ready_rounds > 0 && !firing && self.reachable(u.id) && self.e.attack_of(u.id).is_none() && !sent.contains(&u.id);
            out.push(FireUnit { id: u.id, lat: u.lat, lon: u.lon, reach, rounds, ready_rounds, ready });
        }
        out
    }

    /// Contacts of the side's picture located as firing points by its weapon-locating radars in
    /// the last 10 minutes (lot M26).
    pub fn located_batteries(&self) -> Vec<u32> { self.e.located_batteries(self.side) }

    /// Contact an own unit is ordered to attack (its panel shows it).
    pub fn attack_of(&self, id: UnitId) -> Option<u32> { self.unit(id).and(self.e.attack_of(id)) }

    /// Attack orders the side's headquarters has sent and that are still on their way to their
    /// unit (order delay): (unit, contact), in sending order. The headquarters knows what it sent.
    pub fn attacks_on_the_way(&self) -> Vec<(UnitId, u32)> {
        self.e.world.resource::<AiData>().pending.values().filter_map(|c| match *c {
            Command::Attack { unit, contact } if self.unit(unit).is_some() => Some((unit, contact)),
            _ => None,
        }).collect()
    }

    /// Whether a type carries field or rocket artillery: type knowledge, as from open sources,
    /// for an identified contact (counter-battery, lot M23).
    pub fn fires_indirect(&self, platform: u32) -> bool {
        let models = &self.e.world.resource::<super::weapons::WeaponModels>().0;
        let ars = &self.e.world.resource::<super::weapons::Arsenals>().0;
        self.e.index.values().filter_map(|&e| self.e.world.get::<Unit>(e)).filter(|u| u.platform == platform)
            .filter_map(|u| ars.get(&u.id))
            .any(|a| a.launchers.iter().any(|l| models.get(l.weapon as usize).is_some_and(artillery_weapon)))
    }
}

impl Engine {
    /// Give a side to an AI commander (replaces the side's previous commander).
    /// Whether a commander of the AI plays `side` (lot P12.7).
    pub fn has_commander(&self, side: u8) -> bool { self.commanders.iter().any(|c| c.side() == side) }

    pub fn attach_commander(&mut self, c: Box<dyn Commander>) {
        let side = c.side();
        self.commanders.retain(|x| x.side() != side);
        self.commanders.push(c);
        self.commanders.sort_by_key(|x| x.side());
        let st = self.commanders.iter().find(|x| x.side() == side).map(|x| x.save()).unwrap_or_default();
        self.world.resource_mut::<AiData>().states.insert(side, st);
    }

    /// Sides commanded by the AI.
    pub fn ai_sides(&self) -> Vec<u8> { self.commanders.iter().map(|c| c.side()).collect() }

    /// Point 7.7: limit what a side's AI commander commands (`None`: the whole side). Missions it
    /// defined before keep belonging to it.
    pub fn set_ai_scope(&mut self, side: u8, scope: Option<Scope>) {
        let mut sc = self.world.resource_mut::<AiScopes>();
        match scope {
            Some(mut s) => { if let Some(old) = sc.0.get(&side) { s.missions.extend(old.missions.iter().copied()); } sc.0.insert(side, s); }
            None => { sc.0.remove(&side); }
        }
    }

    pub fn ai_scope(&self, side: u8) -> Option<&Scope> { self.world.resource::<AiScopes>().0.get(&side) }

    /// Whether a unit is commanded by an AI commander (its side's, within its scope).
    pub fn ai_commands(&self, id: UnitId) -> bool {
        self.unit(id).is_some_and(|u| self.commanders.iter().any(|c| c.side() == u.side) && self.ai_scope(u.side).is_none_or(|s| s.covers(&u)))
    }

    /// Whether a mission of a side belongs to its AI commander (all of the side's without a scope).
    pub fn ai_mission(&self, side: u8, id: u32) -> bool { self.ai_scope(side).is_none_or(|s| s.missions.contains(&id)) }

    /// Point 7.7: the player takes a side back from its AI commander (its scope dropped; orders
    /// already on their way arrive; the missions it defined go on with their units).
    /// Registry 26.32: `Command::Delegate` (see there). Refused without a maker installed.
    pub(crate) fn delegate(&mut self, side: u8, on: bool, cfg: [u8; 3], domains: u8) -> bool {
        let units = self.world.resource_mut::<DelegationDraft>().0.remove(&side).unwrap_or_default();
        if !on { let had = self.commanders.iter().any(|c| c.side() == side); self.detach_commander(side); return had; }
        if !self.commanders.iter().any(|c| c.side() == side) {
            let Some(make) = MAKER.get() else { return false };
            self.attach_commander(make(side, cfg));
        }
        self.set_ai_scope(side, (domains != 0 || !units.is_empty()).then(|| Scope { domains, units, missions: Default::default() }));
        true
    }

    pub fn detach_commander(&mut self, side: u8) {
        self.commanders.retain(|c| c.side() != side);
        self.world.resource_mut::<AiScopes>().0.remove(&side);
        self.world.resource_mut::<AiData>().states.remove(&side);
    }

    /// Decision log of the AI commanders, oldest first.
    pub fn decisions(&self) -> &[Decision] { &self.world.resource::<AiData>().log }

    /// Orders of the commanders lost on the way (unit out of reach).
    pub fn ai_orders_lost(&self) -> u64 { self.world.resource::<AiData>().lost }

    /// Rebuild the commanders of a loaded world from their saved states.
    pub(crate) fn restore_commanders(&mut self) -> Result<(), String> {
        let states = self.world.resource::<AiData>().states.clone();
        if states.is_empty() { return Ok(()); }
        let f = FACTORY.get().ok_or("this save has AI commanders, but the AI is not installed")?;
        self.commanders.clear();
        for (side, st) in states { self.commanders.push(f(side, &st)?); }
        Ok(())
    }

    /// Saved states of the commanders, refreshed (for a snapshot).
    pub(crate) fn ai_data(&self) -> AiData {
        let mut d = self.world.resource::<AiData>().clone();
        for c in &self.commanders { d.states.insert(c.side(), c.save()); }
        d
    }

    /// Run the commanders due at tick `t` and queue their orders.
    pub(crate) fn think(&mut self, t: Tick) {
        if self.commanders.is_empty() || t.0 % 100 != THINK_PHASE { return; }
        let mut cmds = std::mem::take(&mut self.commanders);
        let mut out: Vec<(u8, Thought)> = Vec::with_capacity(cmds.len());
        for c in cmds.iter_mut() {
            let view = SideView::new(self, c.side());
            out.push((c.side(), c.think(&view)));
        }
        self.commanders = cmds;
        for (side, th) in out {
            for (id, name, kind) in th.missions {
                if id >> 24 == u32::from(side) && self.define_mission(id, side, &name, kind).is_ok() {
                    if let Some(s) = self.world.resource_mut::<AiScopes>().0.get_mut(&side) { s.missions.insert(id); }
                    // Lot V0d (F-41): attached to the nearest objective of the side.
                    self.ai_attach(side, id);
                }
            }
            for (id, l) in th.links {
                if self.missions().get(&id).is_some_and(|m| m.side == side) && self.ai_mission(side, id) { let _ = self.set_mission_links(id, l); }
            }
            for (id, name) in th.coord {
                let Some(mut l) = self.missions().get(&id).filter(|m| m.side == side && self.ai_mission(side, id)).map(|m| m.links) else { continue };
                l.coord = Some(self.coord_group(side, &name));
                let _ = self.set_mission_links(id, l);
            }
            for (id, p) in th.plans {
                if self.missions().get(&id).is_some_and(|m| m.side == side) && self.ai_mission(side, id) { let _ = self.set_strike_plan(id, p); }
            }
            for (name, tot) in th.group_tot {
                let g = self.coord_group(side, &name);
                let _ = self.set_group_tot(g, Some(tot));
            }
            for c in th.channels {
                if c.side == side { let _ = self.add_mine_channel(side, c.points, c.width, c.known); }
            }
            for (id, kind) in th.retask {
                if self.missions().get(&id).is_some_and(|m| m.side == side) && self.ai_mission(side, id) { let _ = self.retask_mission(id, kind); }
            }
            for id in th.cancel {
                if self.missions().get(&id).is_some_and(|m| m.side == side) && self.ai_mission(side, id) { self.cancel_mission(id); }
            }
            for (level, text) in th.decisions {
                self.world.resource_mut::<AiData>().log.push(Decision { tick: t, side, level, text });
            }
            for c in th.orders { self.submit_ai(side, c); }
        }
    }

    /// Queue an order of a commander: only to its own side's units, with the order delay; lost
    /// when the unit is out of reach.
    pub(crate) fn submit_ai(&mut self, side: u8, c: Command) {
        let own = match c {
            Command::FormationGoto { formation, .. } | Command::FormationStop { formation } => self.world.resource::<super::Formations>().0
                .get(formation as usize).and_then(|f| f.units.first()).and_then(|id| self.unit(*id)).is_some_and(|u| u.side == side),
            Command::SetSideRoe { side: s, .. } => s == side,
            // Lot P11.9: the side's own picture requests.
            Command::SpaceRequest { side: s, .. } => s == side,
            // Lot P12.7: the side's own escalation, decisions and cyber.
            Command::RequestEscalation { side: s } | Command::RequestDeescalation { side: s } | Command::GeoDecision { side: s, .. }
            | Command::CyberStart { side: s, .. } | Command::SetCyberPosture { side: s, .. } => s == side,
            Command::BreakBridge { .. } => false,
            // Point 7.4: links of the side's own missions.
            Command::SetMissionLinks { id, .. } | Command::SetStrikePlan { id, .. } => self.missions().get(&id).is_some_and(|m| m.side == side),
            Command::SetGroupTot { group, .. } => group >> 24 == u32::from(side),
            // Point 7.2: the side's own air tactics.
            Command::SetAirTactic { side: s, unit, .. } => s == side && unit.is_none_or(|id| self.unit(id).is_some_and(|u| u.side == side)),
            // Point 7.4: the side's own air logistics.
            Command::SetAirLogistics { side: s, mission, .. } => s == side && mission.is_none_or(|id| self.missions().get(&id).is_some_and(|m| m.side == side)),
            Command::SetMissionLoadout { id, .. } | Command::EditFlightPlan { id, .. } => self.missions().get(&id).is_some_and(|m| m.side == side),
            // Point 26.14: the side's own depth reflex.
            Command::SetSubReflex { side: s, unit, .. } => s == side && unit.is_none_or(|id| self.unit(id).is_some_and(|u| u.side == side)),
            // Lot M31d: the side's own shoot and scoot, and its escorts' jamming.
            Command::SetShootScoot { side: s, unit, .. } | Command::SetAmmoEconomy { side: s, unit, .. } => s == side && unit.is_none_or(|id| self.unit(id).is_some_and(|u| u.side == side)),
            Command::SetEscortJam { id, .. } | Command::SetReleaseLine { id, .. } => self.missions().get(&id).is_some_and(|m| m.side == side),
            // Registry 48.4: the zone and altitude of the side's own missions.
            Command::SetMissionArea { id, side: s, .. } => s == side && self.missions().get(&id).is_some_and(|m| m.side == side),
            // Registry 48.2: the side's own objectives.
            Command::EditObjective { side: s, .. } => s == side,
            Command::SetFireReserve { side: s, unit, .. } => s == side && self.unit(unit).is_some_and(|u| u.side == side),
            Command::CopyMissionShape { id, side: s, from } => s == side && [id, from].iter().all(|x| self.missions().get(x).is_some_and(|m| m.side == side)),
            _ => self.unit(c.unit()).is_some_and(|u| u.side == side),
        };
        if !own { self.world.resource_mut::<AiData>().lost += 1; return; }
        // Point 7.7: a commander with a scope orders only its units and missions, and leaves the
        // side-wide choices to the player (dropped, not counted as lost).
        if let Some(scope) = self.world.resource::<AiScopes>().0.get(&side) {
            let unit_ok = |id: UnitId| self.unit(id).is_some_and(|u| scope.covers(&u));
            let ok = match c {
                Command::FormationGoto { formation, .. } | Command::FormationStop { formation } => self.world.resource::<super::Formations>().0
                    .get(formation as usize).is_some_and(|f| f.units.iter().all(|id| self.unit(*id).is_none_or(|u| !u.alive || scope.covers(&u)))),
                Command::SetSideRoe { .. } | Command::SetLevelRoe { .. } | Command::RequestEscalation { .. } | Command::RequestDeescalation { .. }
                | Command::GeoDecision { .. } | Command::CyberStart { .. } | Command::CyberCancel { .. } | Command::SetCyberPosture { .. } => false,
                Command::SetMissionLinks { id, .. } | Command::SetStrikePlan { id, .. } | Command::SetMissionLoadout { id, .. } | Command::EditFlightPlan { id, .. } => scope.missions.contains(&id),
                Command::SetAirTactic { unit, .. } | Command::SetSubReflex { unit, .. } | Command::SetShootScoot { unit, .. } | Command::SetAmmoEconomy { unit, .. } => unit.is_some_and(unit_ok),
                Command::SetEscortJam { id, .. } | Command::SetReleaseLine { id, .. } | Command::SetMissionArea { id, .. } | Command::CopyMissionShape { id, .. } => scope.missions.contains(&id),
                Command::SetAirLogistics { mission, .. } => mission.is_some_and(|id| scope.missions.contains(&id)),
                Command::AssignMission { unit, mission } => unit_ok(unit) && scope.missions.contains(&mission),
                Command::SpaceRequest { .. } | Command::SetGroupTot { .. } => true,
                _ => { let u = c.unit(); u == UnitId(u32::MAX) || unit_ok(u) }
            };
            if !ok { return; }
        }
        let mut at = Tick(self.tick().0 + 1);
        match self.order_delay(&c) {
            Some(None) => { self.world.resource_mut::<AiData>().lost += 1; return; }
            Some(Some(d)) => at = Tick(at.0 + (d / crate::time::TICK_S).round() as u64),
            None => {}
        }
        let mut d = self.world.resource_mut::<AiData>();
        let seq = d.next_seq;
        d.next_seq += 1;
        d.pending.insert((at, seq), c);
    }

    /// Orders of the commanders due at tick `t`, in (tick, sequence) order.
    pub(crate) fn take_ai_due(&mut self, t: Tick) -> Vec<Command> {
        let mut d = self.world.resource_mut::<AiData>();
        if d.pending.is_empty() { return Vec::new(); }
        let keys: Vec<(Tick, u64)> = d.pending.range(..=(t, u64::MAX)).map(|(k, _)| *k).collect();
        keys.into_iter().map(|k| d.pending.remove(&k).expect("key just read")).collect()
    }
}
