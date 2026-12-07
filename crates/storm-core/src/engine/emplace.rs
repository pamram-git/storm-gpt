//! Setting up and "shoot and scoot" of field and rocket artillery (point 26.22, part; lot M31d).
//!
//! The field and rocket artillery of the engine (ground units with an indirect-fire weapon reaching
//! at most `ai::FIRE_UNIT_MAX_REACH` on land) fired on the move and stayed where it fired. Now:
//! - **Setting up** (always on): a unit that has moved (speed above `MOVING`) fires its indirect
//!   weapons only once it has stood still for its setting-up time: `SETUP_ROCKET_S` for a rocket
//!   launcher (an indirect launcher holding several rounds ready, H: the base does not tell
//!   rockets from shells to the engine otherwise), `SETUP_GUN_S` for a self-propelled howitzer;
//!   `SETUP_TOWED_S` is kept for the towed guns, not simulated yet. A salvo ordered meanwhile
//!   waits. A unit that has not moved since the start is set up.
//! - **Shoot and scoot** (option by side and unit, `Command::SetShootScoot`, off by default, on in
//!   the doctrines that call for it): once a fire mission is over (no salvo left on its artillery
//!   launchers), or `MISSION_MAX_S` after its first round from that position, the unit leaves its
//!   firing position for a new one `SCOOT_MIN` to `SCOOT_MAX` away (drawn on its own stream),
//!   on a bearing turned away from its target by up to 90°, cross-country; it then sets up again.
//!   A battery gone before the counter-battery fire arrives (`weaponloc`: its firing point is
//!   located a few seconds after its first round) survives it. A move order of the player ends the
//!   displacement (the unit goes where it is sent).
//!
//! Each displacement is written to the decision log (level tactical). Saved from format 50, in
//! the fingerprint once not empty (nothing is kept for a unit that never moved and never fired
//! with the option on, so scenarios without moving artillery keep their fingerprints).
//!
//! Hypotheses (H): `SETUP_GUN_S`, `SETUP_TOWED_S`, `SETUP_ROCKET_S`, `MOVING`, `SCOOT_MIN`,
//! `SCOOT_MAX`, `MISSION_MAX_S`, `ARRIVED`, the rocket launcher test, the default `DEFAULT`.

use super::ai::{Decision, Level};
use super::weapons::{Arsenals, Munitions, WeaponModel, WeaponModels};
use super::{Command, Engine, Motion, Task, Tick, UnitId};
use crate::math;
use crate::rng::{uniform, Stream};
use crate::time::TICK_S;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Setting-up time of a self-propelled howitzer after a move (s, H).
pub const SETUP_GUN_S: f64 = 60.0;
/// Setting-up time of a towed gun (s, H; towed guns are not simulated yet).
pub const SETUP_TOWED_S: f64 = 180.0;
/// Setting-up time of a rocket launcher (s, H).
pub const SETUP_ROCKET_S: f64 = 30.0;
/// A unit faster than this is moving (m/s, H).
pub const MOVING: f64 = 0.5;
/// Distance of a displacement after a fire mission (m, H).
pub const SCOOT_MIN: f64 = 500.0;
pub const SCOOT_MAX: f64 = 2000.0;
/// Longest fire from one position before the displacement, from its first round (s, H).
pub const MISSION_MAX_S: f64 = 120.0;
/// A displacing unit within this distance of its new position has arrived (m, H).
pub const ARRIVED: f64 = 100.0;
/// Shoot and scoot when neither the unit nor its side says otherwise (H: off; the AI's doctrines
/// switch it on for their side).
pub const DEFAULT: bool = false;

/// Where an artillery unit stands (absent: set up, ready to fire).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Emp {
    /// On the move.
    Moving,
    /// Standing, set up at that tick.
    SettingUp(Tick),
    /// Leaving its firing position for that one (rad).
    Scooting { lat: f64, lon: f64 },
}

/// Options and states (saved, format 50).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Emplacement {
    /// Shoot-and-scoot options by side and unit: 0 inherited, 1 on, 2 off.
    pub sides: BTreeMap<u8, u8>,
    pub units: BTreeMap<UnitId, u8>,
    pub state: BTreeMap<UnitId, Emp>,
    /// First round fired from the present position (shoot and scoot on).
    pub fired: BTreeMap<UnitId, Tick>,
}

impl Emplacement {
    pub fn is_empty(&self) -> bool { self.sides.is_empty() && self.units.is_empty() && self.state.is_empty() && self.fired.is_empty() }
    /// Whether shoot and scoot is on for a unit: its own option, else its side's, else `DEFAULT`.
    pub fn enabled(&self, side: u8, unit: UnitId) -> bool {
        let pick = |c: Option<&u8>| match c { Some(1) => Some(true), Some(2) => Some(false), _ => None };
        pick(self.units.get(&unit)).or_else(|| pick(self.sides.get(&side))).unwrap_or(DEFAULT)
    }
    /// Whether a unit may fire its indirect weapons now.
    pub fn ready(&self, unit: UnitId) -> bool { !self.state.contains_key(&unit) }
}

/// Indirect-fire weapon of field or rocket artillery (as the AI's fire units, lot M23).
pub fn artillery_weapon(m: &WeaponModel) -> bool {
    m.kind == super::weapons::WeaponKind::Indirect && m.range_max[2] > 0.0 && m.range_max[2] <= super::ai::FIRE_UNIT_MAX_REACH
}

fn msg(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}

impl Engine {
    /// Shoot and scoot on, off or back to inherited (`None`) for a side or one of its units.
    pub(crate) fn set_shoot_scoot(&mut self, side: u8, unit: Option<UnitId>, on: Option<bool>) -> bool {
        if let Some(id) = unit && self.unit(id).is_none_or(|u| u.side != side) { return false; }
        let code = match on { None => 0, Some(true) => 1, Some(false) => 2 };
        let mut em = self.world.resource_mut::<Emplacement>();
        fn put<K: Ord>(m: &mut BTreeMap<K, u8>, k: K, c: u8) { if c == 0 { m.remove(&k); } else { m.insert(k, c); } }
        match unit { Some(id) => put(&mut em.units, id, code), None => put(&mut em.sides, side, code) }
        true
    }

    /// Options and states of the artillery.
    pub fn emplacement(&self) -> &Emplacement { self.world.resource::<Emplacement>() }

    /// Whether shoot and scoot is on for a unit.
    pub fn shoot_scoot_on(&self, id: UnitId) -> bool { self.unit(id).is_some_and(|u| self.world.resource::<Emplacement>().enabled(u.side, id)) }

    /// Setting-up time of a unit's artillery (s), None when it has none.
    pub fn setup_time(&self, id: UnitId) -> Option<f64> {
        let u = self.unit(id)?;
        if !matches!(u.motion, Motion::Ground(_)) { return None; }
        let models = &self.world.resource::<WeaponModels>().0;
        let a = self.world.resource::<Arsenals>().0.get(&id)?;
        let arty: Vec<_> = a.launchers.iter().filter(|l| models.get(l.weapon as usize).is_some_and(artillery_weapon)).collect();
        if arty.is_empty() { return None; }
        // Rocket launcher (H): a launcher holding several rounds ready (a gun holds one).
        Some(if arty.iter().any(|l| l.capacity >= 2) { SETUP_ROCKET_S } else { SETUP_GUN_S })
    }

    /// Ready to fire, setting up (until when), moving or displacing: for the interface.
    pub fn emplacement_of(&self, id: UnitId) -> Option<Emp> { self.world.resource::<Emplacement>().state.get(&id).copied() }

    /// Once a second (phase 65): moves, setting up, fire missions and displacements.
    pub(crate) fn run_emplacement(&mut self, t: Tick) {
        if t.0 % 100 != 65 { return; }
        if !self.world.resource::<WeaponModels>().0.iter().any(artillery_weapon) { return; }
        let arty: Vec<(UnitId, f64)> = {
            let ids: Vec<UnitId> = self.world.resource::<Arsenals>().0.keys().copied().collect();
            ids.into_iter().filter_map(|id| self.setup_time(id).map(|s| (id, s))).collect()
        };
        let (from, to) = (t.0.saturating_sub(100), t.0);
        // Rounds launched in the last second by each unit: (unit, aim point of the last).
        let mut launched: BTreeMap<UnitId, (f64, f64)> = BTreeMap::new();
        {
            let models = &self.world.resource::<WeaponModels>().0;
            for m in self.world.resource::<Munitions>().live.values() {
                if m.launched.0 > from && m.launched.0 <= to && models.get(m.weapon as usize).is_some_and(artillery_weapon) {
                    launched.insert(m.shooter, (m.aim_point.0, m.aim_point.1));
                }
            }
        }
        let seed = self.seed();
        for (id, setup) in arty {
            let Some(u) = self.unit(id) else { continue };
            if !u.alive {
                let mut em = self.world.resource_mut::<Emplacement>();
                em.state.remove(&id); em.fired.remove(&id);
                continue;
            }
            let moving = u.spd > MOVING;
            let st = self.world.resource::<Emplacement>().state.get(&id).copied();
            let ready_at = Tick(t.0 + (setup / TICK_S).round() as u64);
            let next = match st {
                Some(Emp::Scooting { lat, lon }) => {
                    let goal = matches!(u.task, Task::Goto { lat: a, lon: b, .. } if a == lat && b == lon);
                    let there = super::motion::distance(u.lat, u.lon, lat, lon) <= ARRIVED;
                    // Arrived, or sent elsewhere by an order: sets up when it stops.
                    if there || !goal { if moving { Some(Emp::Moving) } else { Some(Emp::SettingUp(ready_at)) } } else { st }
                }
                _ if moving => Some(Emp::Moving),
                Some(Emp::Moving) => Some(Emp::SettingUp(ready_at)),
                Some(Emp::SettingUp(at)) if t >= at => None,
                other => other,
            };
            {
                let mut em = self.world.resource_mut::<Emplacement>();
                match next { Some(x) => { em.state.insert(id, x); } None => { em.state.remove(&id); } }
                if next.is_some_and(|x| !matches!(x, Emp::SettingUp(_))) { em.fired.remove(&id); }
            }
            // Shoot and scoot: a unit set up that has fired, once its fire mission is over (no
            // salvo left, nothing fired in the last second) or after `MISSION_MAX_S`.
            if next.is_some() || !self.shoot_scoot_on(id) { continue; }
            if launched.contains_key(&id) { self.world.resource_mut::<Emplacement>().fired.entry(id).or_insert(t); }
            let Some(first) = self.world.resource::<Emplacement>().fired.get(&id).copied() else { continue };
            let firing = {
                let models = &self.world.resource::<WeaponModels>().0;
                self.world.resource::<Arsenals>().0.get(&id).is_some_and(|a| a.launchers.iter().any(|l| l.salvo.is_some() && models.get(l.weapon as usize).is_some_and(artillery_weapon)))
            };
            let long = t.0.saturating_sub(first.0) as f64 * TICK_S >= MISSION_MAX_S;
            if !long && (firing || launched.contains_key(&id)) { continue; }
            // Displacement: away from the target (the last aim point, else straight back on its heading).
            let aim = self.last_aim(id).unwrap_or_else(|| super::motion::destination(u.lat, u.lon, u.hdg, 10_000.0));
            let (_, from_target) = super::motion::distance_bearing(aim.0, aim.1, u.lat, u.lon);
            let u1 = uniform(seed, Stream::ShootScoot, u64::from(id.0), t.0, 1);
            let u2 = uniform(seed, Stream::ShootScoot, u64::from(id.0), t.0, 2);
            let brg = math::wrap_tau(from_target + (u1 - 0.5) * math::PI);
            let d = SCOOT_MIN + u2 * (SCOOT_MAX - SCOOT_MIN);
            let (la, lo) = super::motion::destination(u.lat, u.lon, brg, d);
            let (la, lo) = self.dry(la, lo);
            // The salvos left are dropped (the fire mission is over); the attack order stays.
            let models = self.world.resource::<WeaponModels>().0.clone();
            if let Some(a) = self.world.resource_mut::<Arsenals>().0.get_mut(&id) {
                for l in a.launchers.iter_mut() { if models.get(l.weapon as usize).is_some_and(artillery_weapon) { l.salvo = None; } }
            }
            let e = self.index[&id];
            super::apply(&mut self.world.get_mut::<super::Unit>(e).expect("indexed"), Command::Goto { unit: id, lat: la, lon: lo, speed: f64::INFINITY });
            self.world.resource_mut::<super::Drives>().0.remove(&id);
            {
                let mut em = self.world.resource_mut::<Emplacement>();
                em.state.insert(id, Emp::Scooting { lat: la, lon: lo });
                em.fired.remove(&id);
            }
            let side = u.side;
            let text = msg("ai.shoot_scoot", &[&id.0, &format!("{:.1}", d / 1000.0), &format!("{:.0}", (t.0 - first.0) as f64 * TICK_S)]);
            self.world.resource_mut::<super::ai::AiData>().log.push(Decision { tick: t, side, level: Level::Tactical, text });
        }
    }

    /// Aim point of the unit's last artillery round still in flight.
    fn last_aim(&self, id: UnitId) -> Option<(f64, f64)> {
        let models = &self.world.resource::<WeaponModels>().0;
        self.world.resource::<Munitions>().live.values().filter(|m| m.shooter == id && models.get(m.weapon as usize).is_some_and(artillery_weapon))
            .max_by_key(|m| (m.launched, m.id)).map(|m| (m.aim_point.0, m.aim_point.1))
    }
}
