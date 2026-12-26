//! Lot V0d: missions attached to the objectives of the theatre (F-41), and groups formed, changed
//! and dissolved during the simulation (F-24).
//!
//! **Missions and objectives.** A mission may be attached to one objective of its side
//! (`Command::SetMissionObjective`, scenario key `objective`). The attachment is shown with the
//! objective (the missions that work towards it). Once a second, an attached mission still open
//! (active or waiting) whose objective is decided ends if its option says so: achieved (held for
//! `missions::HOLD_S` for "tenir" and "interdire", or its phase passed; "protéger" is achieved only
//! by the passage of its phase) the mission is done;
//! failed for good (a unit to protect lost) it is cancelled. With the option "continue" it goes
//! on. A mission without attachment behaves as before. The AI attaches each mission it defines
//! to the nearest objective of its side whose zone (or unit to protect) is within reach of the
//! mission's zone, or to the objective of the mission it escorts; its missions continue.
//!
//! **Groups.** A group is a formation (`Formations`): name and units, leader first, ordered as a
//! whole by `Command::FormationGoto` and `FormationStop`. The player forms one from units of one
//! side and one medium (air, sea, land) with `Command::FormGroup`, adds and removes units, changes
//! the leader and, for ships and aircraft, the shape it keeps on the way (`STYLE_*`); dissolving it
//! empties its list (its number is kept so that the journal and the rules by formation stay
//! valid). A unit belongs to one group at most: joining one takes it out of the other.

use super::{Engine, Formations, FormationRec, Motion, UnitId};
use super::missions::{MissionEvent, MissionEventKind, MissionState, ObjectiveKind, Status};
use crate::time::Tick;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Shapes of a group of ships or aircraft on the way (`Command::SetGroupStyle`): line abreast (the
/// shape of before), column (line ahead for ships, trail for aircraft), wedge (leader ahead, the
/// others behind on both sides).
pub const STYLE_ABREAST: u8 = 0;
pub const STYLE_COLUMN: u8 = 1;
pub const STYLE_WEDGE: u8 = 2;
pub const STYLES: u8 = 3;

/// Mission attached to an objective: `stop` ends it once the objective is decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectiveLink { pub objective: u32, pub stop: bool }

/// State of lot V0d (saved from format 54).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GroupOps {
    /// Objective of each attached mission.
    pub links: BTreeMap<u32, ObjectiveLink>,
    /// Groups formed during the simulation (formation number → side).
    pub formed: BTreeMap<u32, u8>,
    /// Shape on the way of the groups of ships or aircraft that have one other than abreast.
    pub styles: BTreeMap<u32, u8>,
}

impl GroupOps {
    pub fn is_empty(&self) -> bool { self.links.is_empty() && self.formed.is_empty() && self.styles.is_empty() }
}

/// Medium of a unit for the groups: 0 air, 1 sea (ships and submarines), 2 land; None for the others.
pub fn medium(m: Motion) -> Option<u8> {
    match m { Motion::Air(_) => Some(0), Motion::Sea(_) => Some(1), Motion::Ground(_) => Some(2), Motion::Kinematic => None }
}

/// AI attachment (H, to be validated by P): an objective within this distance of the edge of a
/// mission's zone is near enough (m).
pub const AI_ATTACH_RANGE: f64 = 30_000.0;

impl Engine {
    /// State of lot V0d.
    pub fn group_ops(&self) -> &GroupOps { self.world.resource::<GroupOps>() }

    /// Objective a mission is attached to, if any.
    pub fn mission_objective(&self, id: u32) -> Option<ObjectiveLink> { self.world.resource::<GroupOps>().links.get(&id).copied() }

    /// Missions attached to an objective, by number.
    pub fn objective_missions(&self, objective: u32) -> Vec<u32> {
        self.world.resource::<GroupOps>().links.iter().filter(|(_, l)| l.objective == objective).map(|(m, _)| *m).collect()
    }

    /// Registry 48.22: whether an objective of a side is served by a mission still open (active or
    /// waiting): one attached to it, or, for « protéger », missions of its side that have each of
    /// the units to protect still alive among their units (an escorted tanker, a jammer escorting a
    /// package). The mission window warns of an objective no mission serves.
    pub fn objective_served(&self, objective: u32) -> bool {
        let open = |s: MissionState| matches!(s, MissionState::Active | MissionState::Waiting);
        let missions = self.missions();
        if self.objective_missions(objective).iter().any(|m| missions.get(m).is_some_and(|m| open(m.state))) { return true; }
        let Some(o) = self.objectives().iter().find(|o| o.id == objective) else { return false };
        let ObjectiveKind::Protect { units } = &o.kind else { return false };
        let alive: Vec<UnitId> = units.iter().copied().filter(|u| self.unit(*u).is_some_and(|x| x.alive)).collect();
        !alive.is_empty() && alive.iter().all(|u| missions.values().any(|m| m.side == o.side && open(m.state) && m.legs.contains_key(u)))
    }

    /// `Command::SetMissionObjective`: attach an open mission to an objective of its side, or take
    /// the attachment off (`None`).
    pub fn set_mission_objective(&mut self, id: u32, objective: Option<u32>, stop: bool) -> Result<(), String> {
        let m = self.missions().get(&id).ok_or_else(|| format!("no mission {id}"))?;
        if !matches!(m.state, MissionState::Active | MissionState::Waiting) { return Err(format!("mission {} has ended", m.name)); }
        let side = m.side;
        match objective {
            None => { self.world.resource_mut::<GroupOps>().links.remove(&id); }
            Some(o) => {
                if !self.objectives().iter().any(|x| x.id == o && x.side == side) { return Err(format!("no objective {o} of the mission's side")); }
                self.world.resource_mut::<GroupOps>().links.insert(id, ObjectiveLink { objective: o, stop });
            }
        }
        Ok(())
    }

    /// Whether an objective is decided: `Some(true)` achieved (held as the phases ask, or its phase
    /// passed; a unit to protect only through its phase), `Some(false)` failed for good (a unit to
    /// protect lost), `None` still open.
    pub fn objective_decided(&self, o: &super::missions::Objective) -> Option<bool> {
        if o.phase < self.phase(o.side) { return Some(true); }
        // A unit to protect is only judged at the end, unless it is lost.
        if matches!(o.kind, ObjectiveKind::Protect { .. }) { return (self.objective_status(o) == Status::Failed).then_some(false); }
        // "Tenir" and "interdire" held for `HOLD_S`, the others achieved (decision of P of 08/12/2026:
        // the same rule as the scenario events and the end on objectives).
        (self.objective_decided_now(o) == Status::Achieved).then_some(true)
    }

    /// Once a second, before the mission links: open missions attached to a decided objective end
    /// when their option says so (done if it is achieved, cancelled if it failed).
    pub(crate) fn run_objective_links(&mut self, t: Tick) {
        if self.world.resource::<GroupOps>().links.is_empty() { return; }
        let links: Vec<(u32, ObjectiveLink)> = self.world.resource::<GroupOps>().links.iter().filter(|(_, l)| l.stop).map(|(m, l)| (*m, *l)).collect();
        for (mid, l) in links {
            if !self.missions().get(&mid).is_some_and(|m| matches!(m.state, MissionState::Active | MissionState::Waiting)) { continue; }
            let Some(o) = self.objectives().iter().find(|o| o.id == l.objective).cloned() else { continue };
            let Some(achieved) = self.objective_decided(&o) else { continue };
            self.end_on_objective(mid, achieved, l.objective, t);
        }
    }

    /// End a mission on its objective: its units leave it (aircraft go home, the others stop).
    fn end_on_objective(&mut self, id: u32, achieved: bool, objective: u32, t: Tick) {
        let alive: Vec<UnitId> = self.missions().get(&id).map(|m| m.legs.keys().copied().filter(|u| self.unit(*u).is_some_and(|x| x.alive)).collect()).unwrap_or_default();
        let units: Vec<UnitId> = {
            let mut p = self.world.resource_mut::<super::missions::Plans>();
            let Some(m) = p.missions.get_mut(&id) else { return };
            m.state = if achieved { MissionState::Done } else { MissionState::Cancelled };
            m.ended = Some(t);
            m.last_units = alive;
            let u: Vec<UnitId> = m.legs.keys().copied().collect();
            m.legs.clear();
            for x in &u { p.assigned.remove(x); }
            p.events.push(MissionEvent { tick: t, mission: id, kind: MissionEventKind::ObjectiveEnded { objective, achieved } });
            u
        };
        for u in units { self.release_unit(u); }
        self.refresh_doctrine();
    }

    /// The AI attaches a mission it just defined (version simple of F-41): the objective of the
    /// mission it escorts, else the nearest objective of its side (current phase first) whose zone
    /// or unit to protect lies within `AI_ATTACH_RANGE` of the edge of the mission's zone.
    pub(crate) fn ai_attach(&mut self, side: u8, id: u32) {
        let Some(m) = self.missions().get(&id).cloned() else { return };
        if let super::missions::MissionKind::Escort { lead } = m.kind {
            if let Some(l) = self.mission_objective(lead) { let _ = self.set_mission_objective(id, Some(l.objective), false); }
            return;
        }
        let Some(z) = m.kind.zone() else { return };
        let ph = self.phase(side);
        let mut best: Option<(bool, f64, u32)> = None;
        for o in self.objectives().iter().filter(|o| o.side == side && o.phase >= ph) {
            let (lat, lon, r) = match &o.kind {
                ObjectiveKind::Hold { zone } | ObjectiveKind::Take { zone } | ObjectiveKind::Deny { zone, .. } | ObjectiveKind::DenyAtMost { zone, .. } | ObjectiveKind::Destroy { zone, .. }
                | ObjectiveKind::Neutralize { zone, .. } => (zone.lat, zone.lon, zone.radius),
                ObjectiveKind::Protect { units } => match units.iter().filter_map(|u| self.unit(*u)).find(|u| u.alive) { Some(u) => (u.lat, u.lon, 0.0), None => continue },
                ObjectiveKind::Endure { .. } => continue,
            };
            let d = (z.dist(lat, lon) - z.radius - r).max(0.0);
            if d > AI_ATTACH_RANGE { continue; }
            let key = (o.phase != ph, d, o.id);
            if best.is_none_or(|b| (key.0, key.1) < (b.0, b.1)) { best = Some(key); }
        }
        if let Some((_, _, o)) = best { let _ = self.set_mission_objective(id, Some(o), false); }
    }

    /// Side and medium of a group from its first living member (its first member if none lives).
    fn group_kind(&self, group: u32) -> Option<(u8, Option<u8>)> {
        let f = self.world.resource::<Formations>().0.get(group as usize)?;
        let u = f.units.iter().filter_map(|id| self.unit(*id)).find(|u| u.alive).or_else(|| f.units.first().and_then(|id| self.unit(*id)))?;
        Some((u.side, medium(u.motion)))
    }

    /// Take a unit out of every group but `keep`.
    fn leave_groups(&mut self, unit: UnitId, keep: Option<u32>) {
        let mut f = self.world.resource_mut::<Formations>();
        for (i, rec) in f.0.iter_mut().enumerate() {
            if Some(i as u32) != keep { rec.units.retain(|u| *u != unit); }
        }
    }

    /// `Command::FormGroup`: a new group `id` (the next formation number) led by `leader`.
    pub(crate) fn form_group(&mut self, id: u32, side: u8, leader: UnitId, name: &str, style: u8) -> bool {
        if name.is_empty() || style >= STYLES || id as usize != self.world.resource::<Formations>().0.len() { return false; }
        let Some(u) = self.unit(leader).filter(|u| u.alive && u.side == side) else { return false };
        let Some(med) = medium(u.motion) else { return false };
        self.leave_groups(leader, None);
        self.world.resource_mut::<Formations>().0.push(FormationRec { name: name.to_string(), units: vec![leader] });
        let mut g = self.world.resource_mut::<GroupOps>();
        g.formed.insert(id, side);
        if style != STYLE_ABREAST && med != 2 { g.styles.insert(id, style); }
        true
    }

    /// `Command::GroupAdd`: a living unit of the group's side and medium joins it, last.
    pub(crate) fn group_add(&mut self, group: u32, unit: UnitId) -> bool {
        let Some((side, med)) = self.group_kind(group) else { return false };
        let Some(u) = self.unit(unit).filter(|u| u.alive && u.side == side) else { return false };
        if medium(u.motion) != med || med.is_none() { return false; }
        if self.world.resource::<Formations>().0[group as usize].units.contains(&unit) { return false; }
        self.leave_groups(unit, Some(group));
        self.world.resource_mut::<Formations>().0[group as usize].units.push(unit);
        true
    }

    /// `Command::GroupRemove`: a unit leaves the group; the last one leaving dissolves it.
    pub(crate) fn group_remove(&mut self, group: u32, unit: UnitId) -> bool {
        let empty = {
            let mut f = self.world.resource_mut::<Formations>();
            let Some(rec) = f.0.get_mut(group as usize) else { return false };
            let n = rec.units.len();
            rec.units.retain(|u| *u != unit);
            if rec.units.len() == n { return false; }
            rec.units.is_empty()
        };
        if empty { self.world.resource_mut::<GroupOps>().styles.remove(&group); }
        true
    }

    /// `Command::SetGroupLeader`: a member becomes the leader (first of the list).
    pub(crate) fn set_group_leader(&mut self, group: u32, unit: UnitId) -> bool {
        let mut f = self.world.resource_mut::<Formations>();
        let Some(rec) = f.0.get_mut(group as usize) else { return false };
        let Some(i) = rec.units.iter().position(|u| *u == unit) else { return false };
        let u = rec.units.remove(i);
        rec.units.insert(0, u);
        true
    }

    /// `Command::SetGroupStyle`: shape on the way of a group of ships or aircraft.
    pub(crate) fn set_group_style(&mut self, group: u32, style: u8) -> bool {
        if style >= STYLES { return false; }
        let Some((_, med)) = self.group_kind(group) else { return false };
        if !matches!(med, Some(0 | 1)) { return false; }
        let mut g = self.world.resource_mut::<GroupOps>();
        if style == STYLE_ABREAST { g.styles.remove(&group); } else { g.styles.insert(group, style); }
        true
    }

    /// `Command::DissolveGroup`: the group's list is emptied (its number stays taken).
    pub(crate) fn dissolve_group(&mut self, group: u32) -> bool {
        {
            let mut f = self.world.resource_mut::<Formations>();
            let Some(rec) = f.0.get_mut(group as usize) else { return false };
            if rec.units.is_empty() { return false; }
            rec.units.clear();
        }
        self.world.resource_mut::<GroupOps>().styles.remove(&group);
        true
    }

    /// Shape on the way of a group (`STYLE_ABREAST` by default).
    pub fn group_style(&self, group: u32) -> u8 { self.world.resource::<GroupOps>().styles.get(&group).copied().unwrap_or(STYLE_ABREAST) }

    /// Offset of member `k` of `n` from the goal in a shape: (metres along the way, negative
    /// behind; metres across, positive to the right).
    pub fn group_offset(style: u8, k: usize, n: usize, gap: f64) -> (f64, f64) {
        match style {
            STYLE_COLUMN => (-(k as f64) * gap, 0.0),
            STYLE_WEDGE => {
                if k == 0 { return (0.0, 0.0); }
                let rank = k.div_ceil(2) as f64;
                (-rank * gap, if k % 2 == 1 { rank * gap } else { -rank * gap })
            }
            _ => (0.0, (k as f64 - 0.5 * (n as f64 - 1.0)) * gap),
        }
    }
}

/// Short name carried by `Command::FormGroup` (as the coordination groups: UTF-8, 32 bytes).
pub fn group_name_bytes(name: &str) -> [u8; 32] { super::missions::coord_name_bytes(name) }
