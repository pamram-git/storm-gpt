//! Cyber operations (lot P12.4, decisions of P, 29/11/2026): game rules only, abstract.
//!
//! - Each side has cyber teams (2 by default, set by the scenario; 0: none). A team prepares one
//!   operation at a time against an enemy unit its side knows (a contact of its picture).
//! - Six operations, each with its preparation, duration and escalation level:
//!   reconnaissance (the target's position stays known), network cut (the target's network
//!   family of the adverse side transmits nothing), command jamming (the adverse side's orders
//!   take 5 min more), radar neutralisation (its sensors off), base paralysis (aircraft on the
//!   ground there turn round twice as slowly), satellite products (the adverse side gets them 2 h
//!   later).
//! - Success 60 % (model cyber-v1, class C), less 20 points for each earlier operation of the
//!   side on the same target within 24 h (the adversary patches). A failure frees the team, with
//!   no effect. An operation above the allowed escalation level is an overstep, as fire is.
//! - Part of the geopolitics: only with the module on. Saved (format 33); checked every second.

use super::{Engine, UnitId};
use crate::rng::{uniform, Stream};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Teams of a side by default.
pub const TEAMS: u8 = 2;
/// Chance of success (model cyber-v1, C), its loss for each earlier operation on the same target
/// within the window.
pub const SUCCESS: f64 = 0.6;
pub const REPEAT_PENALTY: f64 = 0.2;
pub const REPEAT_WINDOW_S: f64 = 24.0 * 3600.0;
/// Extra delay of the orders of a side whose command is jammed (s).
pub const COMMAND_DELAY_S: f64 = 300.0;
/// Extra delay of the satellite products of a side whose ground station is attacked (s).
pub const STATION_DELAY_S: f64 = 7200.0;
/// Radius around the targeted base within which grounded aircraft are slowed (m), and the factor.
pub const BASE_RADIUS: f64 = 3000.0;
pub const BASE_SLOW: f64 = 2.0;
/// Phase of the check (ticks, modulo 100).
const PHASE: u64 = 45;

/// The six operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CyberKind { Recon, NetworkCut, CommandJam, Radar, Base, Station }

impl CyberKind {
    pub fn from_u8(x: u8) -> Option<CyberKind> {
        [CyberKind::Recon, CyberKind::NetworkCut, CyberKind::CommandJam, CyberKind::Radar, CyberKind::Base, CyberKind::Station].get(x as usize).copied()
    }
    /// Preparation and duration of the effect (s), escalation level (decisions of P, 29/11/2026).
    pub fn params(self) -> (f64, f64, u8) {
        match self {
            CyberKind::Recon => (3600.0, 7200.0, 1),
            CyberKind::NetworkCut => (7200.0, 1800.0, 2),
            CyberKind::CommandJam => (7200.0, 3600.0, 2),
            CyberKind::Radar => (10800.0, 1200.0, 2),
            CyberKind::Base => (14400.0, 7200.0, 3),
            CyberKind::Station => (10800.0, 7200.0, 2),
        }
    }
    /// Dictionary key of its name.
    pub fn key(self) -> &'static str {
        match self {
            CyberKind::Recon => "cyber.recon", CyberKind::NetworkCut => "cyber.network", CyberKind::CommandJam => "cyber.command",
            CyberKind::Radar => "cyber.radar", CyberKind::Base => "cyber.base", CyberKind::Station => "cyber.station",
        }
    }
}

/// Where an operation stands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum OpState {
    Preparing,
    Active { until: Tick },
    Failed,
    Ended,
    Cancelled,
    /// The target was lost before the end of the preparation.
    Void,
}

/// An operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CyberOp {
    pub id: u32,
    pub side: u8,
    pub kind: CyberKind,
    pub target: UnitId,
    pub target_side: u8,
    /// Network family cut (network cut only).
    pub family: u32,
    /// Position of the targeted base (rad, base paralysis only).
    pub base: (f64, f64),
    pub made: Tick,
    pub ready: Tick,
    pub chance: f64,
    pub state: OpState,
    /// Radar: which sensors were on when it began. Base: aircraft already slowed.
    pub was_on: Vec<bool>,
    pub slowed: BTreeSet<UnitId>,
}

/// What happened, for the journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CyberEventKind { Started, Succeeded, Failed, Ended, Cancelled, Void }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CyberEvent { pub tick: Tick, pub side: u8, pub op: u32, pub kind: CyberEventKind }

/// Saved cyber state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct Cyber {
    pub teams: [u8; 2],
    pub ops: Vec<CyberOp>,
    pub next_id: u32,
    pub events: Vec<CyberEvent>,
}

impl Cyber {
    pub fn is_empty(&self) -> bool { self.ops.is_empty() && self.teams == [0, 0] }
    fn active(&self, kind: CyberKind, against: u8) -> impl Iterator<Item = &CyberOp> {
        self.ops.iter().filter(move |o| o.kind == kind && o.target_side == against && matches!(o.state, OpState::Active { .. }))
    }
    /// Network families of `side` cut now.
    pub fn cut_families(&self, side: u8) -> BTreeSet<u32> { self.active(CyberKind::NetworkCut, side).map(|o| o.family).collect() }
    /// Extra delay of the orders of `side` (s).
    pub fn command_delay(&self, side: u8) -> f64 { if self.active(CyberKind::CommandJam, side).next().is_some() { COMMAND_DELAY_S } else { 0.0 } }
    /// Extra delay of the satellite products of `side` (s).
    pub fn station_delay(&self, side: u8) -> f64 { if self.active(CyberKind::Station, side).next().is_some() { STATION_DELAY_S } else { 0.0 } }
    /// Teams of `side` busy preparing.
    pub fn busy(&self, side: u8) -> u8 { self.ops.iter().filter(|o| o.side == side && o.state == OpState::Preparing).count() as u8 }
}

impl Engine {
    pub fn cyber(&self) -> &Cyber { self.world.resource::<Cyber>() }

    /// Cyber teams of each side (scenario loader).
    pub fn set_cyber_teams(&mut self, teams: [u8; 2]) { self.world.resource_mut::<Cyber>().teams = teams; }

    /// Command `CyberStart`: a free team of `side` prepares operation `kind` against the unit
    /// behind `contact` of its picture; refused when the module is off, no team is free, the
    /// contact is unknown or the target does not suit the operation.
    pub(crate) fn cyber_start(&mut self, side: u8, kind: u8, contact: u32) -> bool {
        let Some(kind) = CyberKind::from_u8(kind) else { return false };
        if !self.geopolitics_enabled() || side > 1 { return false; }
        let cy = self.world.resource::<Cyber>();
        if cy.busy(side) >= cy.teams[side as usize] { return false; }
        let Some(src) = self.world.resource::<super::sense::Pictures>().0.get(&side).and_then(|p| p.tracks.get(&contact)).map(|tr| tr.src) else { return false };
        let Some(u) = self.unit(src).filter(|u| u.alive && u.side != side && u.side < 2) else { return false };
        // What the target must be.
        let comms = self.world.resource::<super::comms::Comms>();
        let mut family = 0u32;
        let mut base = (0.0, 0.0);
        let ok = match kind {
            CyberKind::Recon => true,
            CyberKind::NetworkCut => {
                // Its best networking means (highest quality, then lowest family).
                let best = comms.fits.get(&src).into_iter().flatten().filter_map(|f| comms.models.get(f.model as usize))
                    .filter(|m| matches!(m.role, super::comms::CommRole::Voice | super::comms::CommRole::TacticalLink | super::comms::CommRole::Satcom))
                    .max_by(|a, b| a.quality.cmp(&b.quality).then(b.family.cmp(&a.family)));
                best.map(|m| family = m.family).is_some()
            }
            CyberKind::CommandJam => comms.posts.get(&u.side) == Some(&src)
                || self.world.resource::<super::damage::Structures>().rules.get(&src).is_some_and(|r| r.function == super::damage::Function::Command),
            CyberKind::Radar => {
                let models = &self.world.resource::<super::sense::SensorModels>().0;
                self.world.resource::<super::sense::Fits>().0.get(&src).is_some_and(|v| v.iter().any(|f| models.get(f.model as usize).is_some_and(|m| m.kind == super::sense::SensorKind::Radar)))
            }
            CyberKind::Base => {
                base = (u.lat, u.lon);
                self.world.resource::<super::damage::Structures>().rules.get(&src).is_some_and(|r| matches!(r.function,
                    super::damage::Function::Runway | super::damage::Function::AircraftShelter | super::damage::Function::Hangar | super::damage::Function::FuelTank | super::damage::Function::Depot))
            }
            CyberKind::Station => self.counter_space().stations.get(&src) == Some(&u.side),
        };
        if !ok { return false; }
        let t = self.tick();
        let window = (REPEAT_WINDOW_S / TICK_S) as u64;
        let mut cy = self.world.resource_mut::<Cyber>();
        let earlier = cy.ops.iter().filter(|o| o.side == side && o.target == src && !matches!(o.state, OpState::Cancelled | OpState::Void)
            && t.0.saturating_sub(o.made.0) <= window).count();
        let chance = (SUCCESS - REPEAT_PENALTY * earlier as f64).max(0.0);
        let (prep, _, _) = kind.params();
        let id = cy.next_id;
        cy.next_id += 1;
        cy.ops.push(CyberOp { id, side, kind, target: src, target_side: u.side, family, base, made: t, ready: Tick(t.0 + (prep / TICK_S).round() as u64),
            chance, state: OpState::Preparing, was_on: Vec::new(), slowed: BTreeSet::new() });
        cy.events.push(CyberEvent { tick: t, side, op: id, kind: CyberEventKind::Started });
        true
    }

    /// Command `CyberCancel`: an operation still in preparation.
    pub(crate) fn cyber_cancel(&mut self, id: u32) -> bool {
        let t = self.tick();
        let mut cy = self.world.resource_mut::<Cyber>();
        let Some(o) = cy.ops.iter_mut().find(|o| o.id == id && o.state == OpState::Preparing) else { return false };
        o.state = OpState::Cancelled;
        let side = o.side;
        cy.events.push(CyberEvent { tick: t, side, op: id, kind: CyberEventKind::Cancelled });
        true
    }

    /// Operations every second: preparations that end (success or failure), effects that run
    /// and end.
    pub(crate) fn run_cyber(&mut self, t: Tick) {
        if t.0 % 100 != PHASE || self.world.resource::<Cyber>().ops.is_empty() { return; }
        let seed = self.seed();
        let n = self.world.resource::<Cyber>().ops.len();
        for i in 0..n {
            let op = self.world.resource::<Cyber>().ops[i].clone();
            match op.state {
                OpState::Preparing if t >= op.ready => {
                    if !self.unit(op.target).is_some_and(|u| u.alive) {
                        self.cyber_set(i, OpState::Void, CyberEventKind::Void, t);
                        continue;
                    }
                    let draw = uniform(seed, Stream::Cyber, u64::from(op.id), 0, 0);
                    if draw >= op.chance {
                        self.cyber_set(i, OpState::Failed, CyberEventKind::Failed, t);
                        continue;
                    }
                    let (_, dur, level) = op.kind.params();
                    self.cyber_set(i, OpState::Active { until: Tick(t.0 + (dur / TICK_S).round() as u64) }, CyberEventKind::Succeeded, t);
                    // As fire: an act of its level against the target's side (lot P12.2).
                    self.geo_act(op.side, level, Some(op.target_side), t);
                    if op.kind == CyberKind::Radar { self.cyber_radar(i, true); }
                }
                OpState::Active { until } if t >= until => {
                    if op.kind == CyberKind::Radar { self.cyber_radar(i, false); }
                    self.cyber_set(i, OpState::Ended, CyberEventKind::Ended, t);
                }
                OpState::Active { .. } => match op.kind {
                    CyberKind::Recon => self.cyber_recon(&op, t),
                    CyberKind::Radar => self.cyber_radar(i, true),
                    CyberKind::Base => self.cyber_base(i, t),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn cyber_set(&mut self, i: usize, state: OpState, kind: CyberEventKind, t: Tick) {
        let mut cy = self.world.resource_mut::<Cyber>();
        cy.ops[i].state = state;
        let (side, op) = (cy.ops[i].side, cy.ops[i].id);
        cy.events.push(CyberEvent { tick: t, side, op, kind });
    }

    /// Reconnaissance: the target in the side's picture, at its true position.
    fn cyber_recon(&mut self, op: &CyberOp, t: Tick) {
        let Some(u) = self.unit(op.target).filter(|u| u.alive) else { return };
        let dom = super::sense::domain_of(&u);
        let mut pics = self.world.resource_mut::<super::sense::Pictures>();
        let pic = pics.0.entry(op.side).or_default();
        if let Some(tr) = pic.tracks.values_mut().find(|tr| tr.src == op.target && !tr.planned()) {
            tr.lat = u.lat; tr.lon = u.lon; tr.alt = u.alt; tr.last = t; tr.fix = t; tr.error = tr.error.min(100.0); tr.solved = true;
            if tr.class == super::sense::Class::Detected { tr.class = super::sense::Class::Classified; }
            tr.hits = tr.hits.max(3);
            return;
        }
        pic.next_contact += 1;
        let c = pic.next_contact;
        pic.tracks.insert(c, super::sense::Track { contact: c, first: t, last: t, lat: u.lat, lon: u.lon, alt: u.alt, hdg: u.hdg, spd: 0.0,
            error: 100.0, class: super::sense::Class::Classified, domain: dom, by: 0, hits: 3,
            vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: t, solved: true, sensed: dom, bearings: Vec::new(), src: op.target });
    }

    /// Radar neutralisation: sensors of the target off while it lasts (`on`), back as they were
    /// at the end.
    fn cyber_radar(&mut self, i: usize, on: bool) {
        let (target, mut was) = { let o = &self.world.resource::<Cyber>().ops[i]; (o.target, o.was_on.clone()) };
        let mut fits = self.world.resource_mut::<super::sense::Fits>();
        let Some(v) = fits.0.get_mut(&target) else { return };
        if on {
            if was.is_empty() { was = v.iter().map(|f| f.on).collect(); }
            for f in v.iter_mut() { f.on = false; }
        } else {
            for (f, w) in v.iter_mut().zip(was.iter()) { f.on = *w; }
        }
        self.world.resource_mut::<Cyber>().ops[i].was_on = was;
    }

    /// Base paralysis: aircraft of the target's side on the ground near the base turn round
    /// twice as slowly (each once).
    fn cyber_base(&mut self, i: usize, t: Tick) {
        let (side, (bla, blo), slowed) = { let o = &self.world.resource::<Cyber>().ops[i]; (o.target_side, o.base, o.slowed.clone()) };
        let list: Vec<UnitId> = self.units().iter().filter(|u| u.alive && u.side == side && !slowed.contains(&u.id)
            && matches!(u.task, super::Task::Grounded { .. }) && super::motion::distance(u.lat, u.lon, bla, blo) <= BASE_RADIUS).map(|u| u.id).collect();
        for id in list {
            let Some(&e) = self.index.get(&id) else { continue };
            if let Some(mut u) = self.world.get_mut::<super::Unit>(e) && let super::Task::Grounded { until } = u.task && until > t {
                u.task = super::Task::Grounded { until: Tick(t.0 + ((until.0 - t.0) as f64 * BASE_SLOW) as u64) };
            }
            self.world.resource_mut::<Cyber>().ops[i].slowed.insert(id);
        }
    }
}
