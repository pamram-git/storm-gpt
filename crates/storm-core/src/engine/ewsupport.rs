//! Electronic support missions (`MissionKind::EwSupport`, lot V0d).
//!
//! The aircraft of an electronic support mission fly a racetrack over its zone, or along a drawn
//! axis, at the mission's altitude and speed (`missions`, like the other standing air missions:
//! flight plan, relief from the base, return at bingo fuel). This module runs their jammers, once
//! a second after the missions (phase 80), with the existing orders (`Command::SetJammer`, radar
//! and communications jammers):
//! - **Trigger.** With a start time, from that time; with linked missions (`Engine::ew_linked`:
//!   the other missions of its coordination group, the mission its cancellation is linked to and
//!   those whose cancellation is linked to it), while one of them is under way (active, with a
//!   unit at stage 1: on station, or on its way in for a strike); with both, either one; with
//!   neither, as soon as the aircraft is on station.
//! - **Who jams.** An aircraft of the mission on station (stage 1), in the air, not going home
//!   nor refuelling. The others switch theirs off (bingo fuel, return, turnaround).
//! - **End.** At the stop time, or (without one) once every linked mission has ended, the mission
//!   is done: its aircraft switch their jammers off and go home. A cancelled mission, and an
//!   aircraft taken from the mission, switch them off too.
//!
//! Each switch goes to the decision log (keys `air.ews_*`, shown in the journal). The state lies in
//! the jammers themselves and in the mission (no other data saved): a save of format 54 holds the
//! new mission kind. The AI's jammer rule leaves the jammers of these aircraft alone
//! (`Engine::ew_support_unit`). Hypotheses (H): radar and communications jammers only (not GNSS,
//! satellite links nor lasers), off while refuelling, the trigger by stage 1 of a linked mission.

use super::ai::{Decision, Level};
use super::missions::{MissionKind, MissionRec, MissionState, Plans};
use super::{Command, Engine, Motion, Task, Tick, UnitId};

/// Why the jammers of a mission are on (for the log).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why { Station, Time, Link(u32) }

fn msg(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}

impl Engine {
    /// The missions linked to an electronic support mission: the other missions of its side in
    /// its coordination group, the mission its cancellation is linked to, and those whose
    /// cancellation is linked to it; in id order.
    pub fn ew_linked(&self, id: u32) -> Vec<u32> {
        let p = self.world.resource::<Plans>();
        let Some(m) = p.missions.get(&id) else { return Vec::new() };
        p.missions.values().filter(|x| x.id != id && x.side == m.side)
            .filter(|x| (m.links.coord.is_some() && x.links.coord == m.links.coord) || m.links.cancel_with == Some(x.id) || x.links.cancel_with == Some(id))
            .map(|x| x.id).collect()
    }

    /// Whether a mission is under way: active, with a living unit at stage 1 not going home.
    fn under_way(&self, m: &MissionRec) -> bool {
        m.state == MissionState::Active && m.legs.iter().any(|(u, l)| l.stage == 1 && self.unit(*u).is_some_and(|x| x.alive && x.task != Task::ReturnToBase && !matches!(x.task, Task::Grounded { .. })))
    }

    /// Why the jammers of an electronic support mission are to be on now, if they are.
    fn ew_trigger(&self, m: &MissionRec, t: Tick) -> Option<Why> {
        let MissionKind::EwSupport { start, .. } = m.kind else { return None };
        let linked = self.ew_linked(m.id);
        if let Some(s) = start && t >= s { return Some(Why::Time); }
        if linked.is_empty() { return start.is_none().then_some(Why::Station); }
        let p = self.world.resource::<Plans>();
        linked.iter().find(|x| p.missions.get(x).is_some_and(|x| self.under_way(x))).map(|x| Why::Link(*x))
    }

    /// Whether an electronic support mission is over (point of `run_mission`): its stop time
    /// reached, or, without one, every linked mission ended.
    pub(crate) fn ew_over(&self, m: &MissionRec, t: Tick) -> Option<&'static str> {
        let MissionKind::EwSupport { stop, .. } = m.kind else { return None };
        if let Some(s) = stop { return (t >= s).then_some("air.ews_done_time"); }
        let linked = self.ew_linked(m.id);
        let p = self.world.resource::<Plans>();
        let ended = !linked.is_empty() && linked.iter().all(|x| p.missions.get(x).is_none_or(|x| matches!(x.state, MissionState::Done | MissionState::Failed | MissionState::Cancelled)));
        ended.then_some("air.ews_done_links")
    }

    /// Whether a unit is in an electronic support mission (its jammers are the mission's).
    pub fn ew_support_unit(&self, unit: UnitId) -> bool {
        self.mission_of(unit).and_then(|m| self.missions().get(&m)).is_some_and(|m| matches!(m.kind, MissionKind::EwSupport { .. }))
    }

    /// Switch a unit's radar and communications jammers to `on` where they differ; true if any
    /// changed.
    fn ew_switch(&mut self, unit: UnitId, on: bool, t: Tick) -> bool {
        let radar = self.world.resource::<super::sense::Jammers>().0.get(&unit).map(|v| v.iter().any(|j| j.on));
        let comms = self.world.resource::<super::comms::Comms>().jammers.get(&unit).map(|v| v.iter().any(|j| j.on));
        let mut changed = false;
        if radar.is_some_and(|c| c != on) { changed |= self.exec(t, Command::SetJammer { unit, kind: super::JAM_RADAR, on }); }
        if comms.is_some_and(|c| c != on) { changed |= self.exec(t, Command::SetJammer { unit, kind: super::JAM_COMMS, on }); }
        changed
    }

    fn ew_log(&mut self, t: Tick, side: u8, text: String) {
        self.world.resource_mut::<super::ai::AiData>().log.push(Decision { tick: t, side, level: Level::Tactical, text });
    }

    /// Switch off the jammers of a unit that leaves an electronic support mission `mission`
    /// (cancelled, ended, or the unit taken from it), with its log line.
    pub(crate) fn ew_release(&mut self, unit: UnitId, mission: u32) {
        let t = self.tick();
        let Some(u) = self.unit(unit).filter(|u| u.alive) else { return };
        if self.ew_switch(unit, false, t) {
            let name = self.missions().get(&mission).map(|m| m.name.clone()).unwrap_or_default();
            self.ew_log(t, u.side, msg("air.ews_jam_off", &[&unit.0, &name]));
        }
    }

    /// Once a second (phase 80, after the missions): the jammers of the electronic support missions.
    pub(crate) fn run_ew_support(&mut self, t: Tick) {
        let ms: Vec<MissionRec> = self.world.resource::<Plans>().missions.values()
            .filter(|m| m.state == MissionState::Active && matches!(m.kind, MissionKind::EwSupport { .. })).cloned().collect();
        for m in ms {
            let why = self.ew_trigger(&m, t);
            for (uid, leg) in &m.legs {
                let Some(u) = self.unit(*uid).filter(|u| u.alive) else { continue };
                let flying = matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase);
                let refuelling = self.world.resource::<super::airlog::AirLogistics>().refuelling(*uid);
                let want = why.is_some() && flying && leg.stage == 1 && !refuelling;
                if !self.ew_switch(*uid, want, t) { continue; }
                let text = match (want, why) {
                    (true, Some(Why::Link(x))) => {
                        let other = self.missions().get(&x).map(|o| o.name.clone()).unwrap_or_default();
                        msg("air.ews_jam_on_link", &[&uid.0, &m.name, &other])
                    }
                    (true, Some(Why::Time)) => msg("air.ews_jam_on_time", &[&uid.0, &m.name]),
                    (true, _) => msg("air.ews_jam_on", &[&uid.0, &m.name]),
                    (false, _) => msg("air.ews_jam_off", &[&uid.0, &m.name]),
                };
                self.ew_log(t, m.side, text);
            }
        }
    }

    /// Log line of an electronic support mission that ended by itself (`key` from `ew_over`).
    pub(crate) fn ew_note_end(&mut self, t: Tick, m: &MissionRec, key: &str) {
        self.ew_log(t, m.side, msg(key, &[&m.name]));
    }
}
