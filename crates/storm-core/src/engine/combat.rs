//! Ground combat (lot P6.4 to P6.9): vehicles and their protection, smoke, direct fire,
//! penetration and the effects behind the armour.
//!
//! - Detection on the ground (P6.4): a vehicle that moves or has just fired is easier to see;
//!   one standing still under trees or among buildings is harder; smoke clouds block the line of
//!   sight between ground units for about two minutes, drifting with the wind.
//! - Direct fire (P6.5): physical hit probability from the gun's dispersion, the range error of
//!   the range finder, the lead error on a moving target and the shooter's own motion
//!   (stabiliser), against the silhouette the target presents (hull hidden by the ground: turret
//!   only). Rounds fly for their time of flight; guided missiles hit with the probability of their
//!   guidance and must keep the line of sight when command guided.
//! - Penetration (P6.6): kinetic penetration falls exponentially with range, shaped charges keep
//!   theirs; the face hit and the obliquity in that face set the armour; reactive armour and
//!   active protection act first.
//! - Effects (P6.7): drawn from the margin of penetration and the face hit, by vehicle class.
//! - Engagement (P6.9): each second, every armed vehicle under rules of engagement that allow it
//!   fires at the most threatening contact in reach and sight, with the round that fits.
//!
//! Every draw is counter-based (stream `Direct` for shots, `Effect` for what a hit does), keyed
//! by shooter, shot number and target: the outcome does not depend on the evaluation order.

use super::{Clock, Unit, UnitId};
use crate::math::{self, R_EARTH};
use crate::time::Tick;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Faces of a vehicle, in the order of the base: hull front, side, rear; turret front, side,
/// rear; top.
pub const HULL_FRONT: usize = 0;
pub const HULL_SIDE: usize = 1;
pub const HULL_REAR: usize = 2;
pub const TURRET_FRONT: usize = 3;
pub const TURRET_SIDE: usize = 4;
pub const TURRET_REAR: usize = 5;
pub const TOP: usize = 6;

/// Reactive armour family (lot P6.1) and its published effect (m RHA removed): against long-rod
/// penetrators, against a single shaped charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Era { Light, Heavy, Relikt }

impl Era {
    pub fn effect(self) -> (f64, f64) {
        match self { Era::Light => (0.0, 0.24), Era::Heavy => (0.20, 0.60), Era::Relikt => (0.25, 0.60) }
    }
}

/// What a vehicle is, for the effects of a hit (decision 7 of lot P6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum VClass {
    /// Main battle tank; `carousel`: ammunition in a carousel under the turret (T-64/72/80/90).
    Tank { carousel: bool },
    /// Infantry fighting vehicle or armoured carrier.
    Carrier,
    /// Lightly armoured or soft vehicle (trucks, cars, air defence, artillery).
    Light,
}

/// Kind of direct-fire weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DKind {
    /// Tank or anti-tank gun firing kinetic, shaped-charge and high-explosive rounds.
    Gun,
    /// Automatic cannon (20–57 mm): bursts of armour-piercing or explosive rounds.
    Autocannon,
    /// Guided anti-tank missile; `command`: the gunner guides it to the end (SACLOS, wire,
    /// laser beam) and must keep the target in sight.
    Atgm { command: bool },
    /// Machine gun: only against soft vehicles.
    MachineGun,
}

/// A direct-fire weapon type in play.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DirectModel {
    pub name: String,
    pub kind: DKind,
    /// Longest range at which it is fired (m).
    pub range: f64,
    /// Kinetic penetration (m RHA) at `ke_range` (m), shaped-charge penetration (m RHA).
    pub pen_ke: f64,
    pub ke_range: f64,
    pub pen_ce: f64,
    pub tandem: bool,
    pub top_attack: bool,
    pub anti_era: bool,
    /// Mean speed of the round (m/s), for the time of flight.
    pub speed: f64,
    /// Seconds between two shots (or bursts).
    pub cycle: f64,
}

impl DirectModel {
    /// Kinetic penetration at range `r` (decision 4b of lot P6): exponential fall from the
    /// published value, 4 % per km for a long-rod penetrator, 8 % for a full-calibre or
    /// autocannon round (more drag, lower velocity).
    pub fn pen_ke_at(&self, r: f64) -> f64 {
        let k = if self.kind == DKind::Gun { 0.04e-3 } else { 0.08e-3 };
        self.pen_ke * math::exp(-k * (r - self.ke_range))
    }
}

/// Direct-fire weapon types in play, indexed by `Gun::model`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DirectModels(pub Vec<DirectModel>);

/// One weapon of a vehicle and its rounds by type.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gun { pub model: u32, pub he: u32, pub ap: u32, pub heat: u32, pub sabot: u32, pub next: Tick }

impl Gun {
    pub fn rounds(&self) -> u32 { self.he + self.ap + self.heat + self.sabot }
}

/// Damage of a vehicle (lot P6.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VDamage {
    pub immobilised: bool,
    pub weapons_out: bool,
    pub optics_out: bool,
    /// Crew members lost.
    pub crew_lost: u8,
    /// Hits taken (penetrating or not).
    pub hits: u32,
}

/// A combat vehicle: protection, fire control, weapons and damage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vehicle {
    /// Armour by face (m RHA): against kinetic rounds and against shaped charges.
    pub ke: [f64; 7],
    pub ce: [f64; 7],
    pub era: Option<Era>,
    /// Reactive bricks left per face (index 0–20 of WinSPMBT: chance of cover and count).
    pub era_left: [u8; 7],
    /// The face's armour value already counts the reactive armour (WinSPMBT values not recalibrated).
    pub era_in_armour: [bool; 7],
    /// Active protection: destructive (Arena, Trophy) or soft (smoke against guided missiles), shots left.
    pub aps_hard: bool,
    pub aps_shots: u32,
    /// Smoke discharger salvos left.
    pub smoke: u32,
    /// Range finder: 0 none, 1 simple sight, 2 optical or ranging gun, 3 laser.
    pub rangefinder: u8,
    /// Fire-control quality (0 to 1) and stabilised gun.
    pub fire_control: f64,
    pub stabilised: bool,
    /// Thermal sight.
    pub thermal: bool,
    /// Silhouette (m): width, hull height, turret height above the hull (0: no turret).
    pub width: f64,
    pub hull_h: f64,
    pub turret_h: f64,
    pub class: VClass,
    /// Crew members.
    pub crew: u8,
    pub guns: Vec<Gun>,
    pub damage: VDamage,
    /// Shots fired, for the counter-based draws.
    pub shots: u32,
}

/// Combat vehicles in play.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vehicles(pub BTreeMap<UnitId, Vehicle>);

/// A smoke cloud: centre (rad) at creation, drift (m/s north, east), radius (m), end.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Smoke { pub lat: f64, pub lon: f64, pub t0: Tick, pub until: Tick, pub vn: f64, pub ve: f64, pub radius: f64 }

impl Smoke {
    /// Centre at tick `t`.
    pub fn centre(&self, t: Tick) -> (f64, f64) {
        let dt = t.0.saturating_sub(self.t0.0) as f64 * crate::time::TICK_S;
        (self.lat + self.vn * dt / R_EARTH, self.lon + self.ve * dt / (R_EARTH * math::cos(self.lat)).max(1.0))
    }
}

/// Smoke clouds and the last time each unit fired (detection, P6.4).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Battlefield { pub smokes: Vec<Smoke>, pub fired: BTreeMap<UnitId, Tick> }

/// Life of a smoke screen (s) and its radius (m); it is laid this far ahead of the vehicle (m).
pub const SMOKE_LIFE: f64 = 120.0;
pub const SMOKE_RADIUS: f64 = 60.0;
pub const SMOKE_AHEAD: f64 = 50.0;
/// A unit that fired is easier to see for this long (s).
pub const FIRE_SHOWS: f64 = 10.0;

impl Battlefield {
    /// Whether a ground-level line between two points (rad) crosses a live smoke cloud.
    pub fn smoke_blocks(&self, t: Tick, a: (f64, f64), b: (f64, f64)) -> bool {
        if self.smokes.is_empty() { return false; }
        let k = math::cos(0.5 * (a.0 + b.0));
        let (bx, by) = ((b.1 - a.1) * k * R_EARTH, (b.0 - a.0) * R_EARTH);
        let l2 = bx * bx + by * by;
        self.smokes.iter().filter(|s| t < s.until && t >= s.t0).any(|s| {
            let c = s.centre(t);
            let (cx, cy) = ((c.1 - a.1) * k * R_EARTH, (c.0 - a.0) * R_EARTH);
            let f = if l2 > 0.0 { ((cx * bx + cy * by) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let (dx, dy) = (cx - f * bx, cy - f * by);
            dx * dx + dy * dy <= s.radius * s.radius
        })
    }

    /// Signature factor of a ground target for optics (decision 8 of lot P6): ×1.5 moving,
    /// ×2 within 10 s of firing, ×0.6 standing still under trees or among buildings.
    pub fn sign_factor(&self, t: Tick, u: &Unit, cover: crate::ground::Cover) -> f64 {
        let fired = self.fired.get(&u.id).is_some_and(|f| t.0.saturating_sub(f.0) as f64 * crate::time::TICK_S <= FIRE_SHOWS);
        let mut k = if u.spd > 1.0 { 1.5 } else if matches!(cover, crate::ground::Cover::Tree | crate::ground::Cover::Built) { 0.6 } else { 1.0 };
        if fired { k *= 2.0; }
        k
    }

    /// Lay a smoke screen ahead of a vehicle, drifting with the wind.
    pub fn lay_smoke(&mut self, u: &Unit, t: Tick, wind: (f64, f64)) {
        let (la, lo) = super::motion::move_by(u.lat, u.lon, u.hdg, SMOKE_AHEAD);
        self.smokes.push(Smoke { lat: la, lon: lo, t0: t, until: Tick(t.0 + (SMOKE_LIFE / crate::time::TICK_S) as u64), vn: wind.1, ve: wind.0, radius: SMOKE_RADIUS });
    }
}

/// Spent smoke clouds are dropped once a second.
pub(crate) fn clear_smoke(clock: Res<Clock>, mut bf: ResMut<Battlefield>) {
    let t = clock.tick;
    if bf.smokes.iter().any(|s| t >= s.until) { bf.smokes.retain(|s| t < s.until); }
    let keep = (FIRE_SHOWS / crate::time::TICK_S) as u64;
    if bf.fired.values().any(|f| t.0.saturating_sub(f.0) > keep) { bf.fired.retain(|_, f| t.0.saturating_sub(f.0) <= keep); }
}
