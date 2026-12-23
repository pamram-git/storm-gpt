//! End of the simulation (lot 131, asked by P on 26/11/2026).
//!
//! A scenario may end at a set time and on optional conditions, the first one reached winning:
//! - **A** every objective of a side decided (achieved or failed for good);
//! - **B** a side leads at the score by at least a margin;
//! - **C** a side has lost at least a share of its units (all, or of some domains);
//! - **D** no shot fired for a while, counted from the first shot (the approach before the first
//!   engagement never ends a scenario);
//! - **E** a safety limit (96 h by default) when the scenario sets no end at all.
//!
//! The end is only recorded: the simulation itself goes on unchanged (the application pauses
//! the clock and opens the debriefing; "continue anyway" resumes, and the end does not fire
//! again). The record keeps the final judgement of every objective: objectives that cannot be
//! decided before the end ("tenir", "interdire", "protéger", "durer" before its time, decision 4
//! of P) are judged on the state of the world at that moment. For condition A (point 27.40),
//! "tenir" and "interdire" count as decided once held for `missions::HOLD_S` without a break,
//! "protéger" once lost or once every other objective of its side is decided, "neutraliser"
//! (lot P26) while its targets are all out of action (judged on the moment, never decided for
//! good before the end: it does not count in the running score).
//!
//! Checked once a second (phase 85), from the truth only: deterministic, saved (format 21).

use super::missions::{Objective, ObjectiveKind, Status};
use super::Engine;
use crate::time::Tick;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

/// Which side condition A watches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sides { Blue, Red, Either, Both }

/// The end conditions of a scenario (all optional).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EndSpec {
    /// End time (set by the scenario, or the safety limit E when `safety`).
    pub at: Option<Tick>,
    /// The time above is the safety limit E, not a time chosen by the scenario.
    pub safety: bool,
    /// A: every objective of these sides decided.
    pub decided: Option<Sides>,
    /// B: a side leads by at least these points.
    pub margin: Option<f64>,
    /// C: a side has lost at least this share (0–1) of its units of these domains (bits of
    /// `sense::AIR`…, 0 for every unit).
    pub attrition: Option<(f64, u8)>,
    /// D: no shot fired for this long.
    pub quiet: Option<Tick>,
}

impl EndSpec {
    /// No end at all: the safety limit applies (E).
    pub fn is_empty(&self) -> bool {
        self.at.is_none() && self.decided.is_none() && self.margin.is_none() && self.attrition.is_none() && self.quiet.is_none()
    }
}

/// Why the simulation ended; `side` is the side concerned (decided, leading, worn down).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum EndReason {
    /// The end time of the scenario.
    Time,
    /// The safety limit (no end set by the scenario).
    Safety,
    Decided { side: u8 },
    Margin { side: u8 },
    Attrition { side: u8 },
    Quiet,
    /// The side's national opinion fell below 15: political defeat (lot P12.3).
    Political { side: u8 },
    /// A scenario event ended it: the winner, or a draw (lot P12.3).
    Event { winner: Option<u8> },
}

/// What the referee says once the simulation has ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EndRec {
    pub tick: Tick,
    pub reason: EndReason,
    /// Final judgement of each objective, in the order of `Engine::objectives`.
    pub status: Vec<(u32, Status)>,
    /// Final score of blue and red (value of the objectives achieved, less the value failed).
    pub scores: [f64; 2],
    /// Units lost and units at the start, for blue and red.
    pub losses: [(u32, u32); 2],
}

/// Outcome for the debriefing: the winner (None: draw) and whether the victory is decisive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict { pub winner: Option<u8>, pub decisive: bool }

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ends {
    pub spec: EndSpec,
    pub rec: Option<EndRec>,
    /// Last shot seen (for D); none before the first one.
    pub last_fire: Option<Tick>,
}

impl Engine {
    /// Set the end conditions of the scenario.
    pub fn set_end(&mut self, spec: EndSpec) { self.world.resource_mut::<Ends>().spec = spec; }

    /// The safety limit E: an end `hours` after the start, only if the scenario has none.
    pub fn default_end(&mut self, hours: f64) {
        if hours <= 0.0 || !self.world.resource::<Ends>().spec.is_empty() { return; }
        let at = Tick((hours * 3600.0 / crate::time::TICK_S).round() as u64);
        let mut e = self.world.resource_mut::<Ends>();
        e.spec.at = Some(at);
        e.spec.safety = true;
    }

    pub fn end_spec(&self) -> &EndSpec { &self.world.resource::<Ends>().spec }

    /// The end, once reached.
    pub fn ended(&self) -> Option<&EndRec> { self.world.resource::<Ends>().rec.as_ref() }

    /// The referee's judgement of an objective, as counted in the score: before the end, only
    /// what is decided for good counts (a zone taken, targets destroyed, a protected unit lost,
    /// an endurance reached); at the end (`last`), what is not achieved is failed.
    pub fn objective_verdict(&self, o: &Objective, last: bool) -> Status {
        let s = self.objective_status(o);
        if last { return if s == Status::Achieved { Status::Achieved } else { Status::Failed }; }
        match (&o.kind, s) {
            (ObjectiveKind::Take { .. } | ObjectiveKind::Destroy { .. } | ObjectiveKind::Endure { .. }, Status::Achieved) => Status::Achieved,
            (ObjectiveKind::Protect { .. }, Status::Failed) => Status::Failed,
            _ => Status::Pending,
        }
    }

    /// Score of blue and red: final once the simulation has ended, else what is decided so far.
    pub fn scores(&self) -> [f64; 2] {
        if let Some(r) = self.ended() { return r.scores; }
        self.scores_now(false)
    }

    fn scores_now(&self, last: bool) -> [f64; 2] {
        let mut s = [0.0; 2];
        for o in self.objectives() {
            let i = (o.side as usize).min(1);
            match self.objective_verdict(o, last) { Status::Achieved => s[i] += o.value, Status::Failed => s[i] -= o.value, Status::Pending => {} }
        }
        s
    }

    /// Units lost and units at the start, for blue and red, of the domains given (0: all).
    pub fn losses_by_side(&self, domains: u8) -> [(u32, u32); 2] {
        let mut l = [(0u32, 0u32); 2];
        for u in self.units() {
            // Point 26.33: the neutrals' losses are nobody's.
            if u.neutral() || (domains != 0 && super::sense::domain_of(&u) & domains == 0) { continue; }
            let i = u.side as usize;
            l[i].1 += 1;
            if !u.alive { l[i].0 += 1; }
        }
        l
    }

    /// Winner and decisiveness: by the score when the scenario has objectives (a draw within
    /// 10 % of their total value, decisive from half of it); without objectives, by the share
    /// of units lost (a draw within 10 points, decisive from 40 points).
    pub fn verdict(&self) -> Verdict {
        // Lot P12.3: a political defeat or a scenario event decides by itself.
        match self.ended().map(|r| r.reason) {
            Some(EndReason::Political { side }) => return Verdict { winner: Some(1 - side.min(1)), decisive: true },
            Some(EndReason::Event { winner }) => return Verdict { winner, decisive: false },
            _ => {}
        }
        let total: f64 = self.objectives().iter().map(|o| o.value.abs()).sum();
        if total > 0.0 {
            let s = self.scores();
            let m = s[0] - s[1];
            if m.abs() < 0.1 * total { return Verdict { winner: None, decisive: false }; }
            return Verdict { winner: Some(if m > 0.0 { 0 } else { 1 }), decisive: m.abs() >= 0.5 * total };
        }
        let l = self.ended().map(|r| r.losses).unwrap_or_else(|| self.losses_by_side(0));
        let share = |(lost, all): (u32, u32)| if all == 0 { 0.0 } else { f64::from(lost) / f64::from(all) };
        let d = share(l[1]) - share(l[0]);
        if d.abs() < 0.1 { return Verdict { winner: None, decisive: false }; }
        Verdict { winner: Some(if d > 0.0 { 0 } else { 1 }), decisive: d.abs() >= 0.4 }
    }

    /// Once a second (phase 85): the end conditions, in a fixed order.
    pub(crate) fn run_ends(&mut self, t: Tick) {
        if t.0 % 100 != 85 { return; }
        let (spec, last_fire) = {
            let e = self.world.resource::<Ends>();
            if e.rec.is_some() || e.spec.is_empty() { return; }
            (e.spec.clone(), e.last_fire)
        };
        // Last shot: launches, direct fire and artillery bursts of the engagement log.
        let fired = self.engagements().iter().rev().find_map(|ev| match ev {
            super::weapons::Event::Launch { t, .. } | super::weapons::Event::DirectShot { t, .. } => Some(*t),
            _ => None,
        });
        let last_fire = match (fired, last_fire) { (Some(f), Some(l)) => Some(f.max(l)), (f, l) => f.or(l) };
        self.world.resource_mut::<Ends>().last_fire = last_fire;
        let reason = self.end_reason(&spec, t, last_fire);
        if let Some(reason) = reason {
            let status: Vec<(u32, Status)> = self.objectives().iter().map(|o| (o.id, self.objective_verdict(o, true))).collect();
            let scores = self.scores_now(true);
            let losses = self.losses_by_side(0);
            self.world.resource_mut::<Ends>().rec = Some(EndRec { tick: t, reason, status, scores, losses });
        }
    }

    /// Records an end now, for a reason found outside the end conditions (lot P12.3).
    pub(crate) fn force_end(&mut self, t: Tick, reason: EndReason) {
        if self.world.resource::<Ends>().rec.is_some() { return; }
        let status: Vec<(u32, Status)> = self.objectives().iter().map(|o| (o.id, self.objective_verdict(o, true))).collect();
        let scores = self.scores_now(true);
        let losses = self.losses_by_side(0);
        self.world.resource_mut::<Ends>().rec = Some(EndRec { tick: t, reason, status, scores, losses });
    }

    fn end_reason(&self, spec: &EndSpec, t: Tick, last_fire: Option<Tick>) -> Option<EndReason> {
        if let Some((share, domains)) = spec.attrition {
            let l = self.losses_by_side(domains);
            for side in 0..2u8 {
                let (lost, all) = l[side as usize];
                if all > 0 && f64::from(lost) >= share * f64::from(all) { return Some(EndReason::Attrition { side }); }
            }
        }
        if let Some(sides) = spec.decided {
            // Point 27.40: "tenir" and "interdire" are never decided before the end; they count as
            // decided once held for `HOLD_S` without a break. "Protéger" counts once lost, or
            // once every other objective of the side is decided (it then holds to the end).
            let decided = |side: u8| {
                let mine: Vec<&Objective> = self.objectives().iter().filter(|o| o.side == side).collect();
                let firm = |o: &Objective| self.objective_decided_now(o) != Status::Pending;
                let others: Vec<&&Objective> = mine.iter().filter(|o| !matches!(o.kind, ObjectiveKind::Protect { .. })).collect();
                let others_done = !others.is_empty() && others.iter().all(|o| firm(o));
                !mine.is_empty() && mine.iter().all(|o| match o.kind {
                    ObjectiveKind::Protect { .. } => others_done || self.objective_verdict(o, false) == Status::Failed,
                    _ => firm(o),
                })
            };
            let (b, r) = (decided(0), decided(1));
            let hit = match sides { Sides::Blue => b.then_some(0), Sides::Red => r.then_some(1), Sides::Either => if b { Some(0) } else if r { Some(1) } else { None },
                Sides::Both => (b && r).then_some(0) };
            if let Some(side) = hit { return Some(EndReason::Decided { side }); }
        }
        if let Some(margin) = spec.margin {
            let s = self.scores_now(false);
            if (s[0] - s[1]).abs() >= margin && margin > 0.0 { return Some(EndReason::Margin { side: if s[0] > s[1] { 0 } else { 1 } }); }
        }
        if let Some(q) = spec.quiet && let Some(l) = last_fire && q.0 > 0 && t.0 >= l.0 + q.0 { return Some(EndReason::Quiet); }
        if let Some(at) = spec.at && t >= at { return Some(if spec.safety { EndReason::Safety } else { EndReason::Time }); }
        None
    }
}
