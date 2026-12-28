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

use super::{Clock, Unit, UnitId, support};
use crate::math::{self, R_EARTH};
use crate::time::Tick;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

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
    /// Unguided air-to-ground rocket (lot P10.72): wide dispersion, shaped-charge or explosive head.
    Rocket,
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
    /// Effect of a high-explosive round (or machine-gun ball) as equivalent penetration (m RHA).
    pub pen_he: f64,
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
    /// Reactive bricks left per face (imported index 0–20: chance of cover and count).
    pub era_left: [u8; 7],
    /// The face's armour value already counts the reactive armour (imported values not recalibrated).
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
    /// Silhouette (m): length, width, hull height, turret height above the hull (0: no turret).
    pub length: f64,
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
pub struct Battlefield { pub smokes: Vec<Smoke>, pub fired: BTreeMap<UnitId, Tick>, pub shots: Vec<Shot>, pub next_shot: u32, pub halts: BTreeMap<UnitId, Tick> }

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
    if bf.halts.values().any(|h| t >= *h) { bf.halts.retain(|_, h| t < *h); }
}

// ---- Direct fire (lot P6.5) ----

/// Type of round fired.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Round { He, Ap, Heat, Sabot, Missile }

impl Round {
    /// Mean speed over the flight (m/s) for a gun or cannon round.
    pub fn speed(self, kind: DKind) -> f64 {
        match (kind, self) {
            (DKind::Gun, Round::Sabot) => 1650.0,
            (DKind::Gun, Round::Heat) => 950.0,
            (DKind::Gun, _) => 850.0,
            (DKind::Autocannon, Round::He) => 1000.0,
            (DKind::Autocannon, _) => 1100.0,
            (DKind::MachineGun, _) => 800.0,
            (DKind::Atgm { .. }, _) => 200.0,
            (DKind::Rocket, _) => 600.0,
        }
    }
}

/// A round or missile in flight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub id: u32,
    pub shooter: UnitId,
    pub target: UnitId,
    pub model: u32,
    pub round: Round,
    pub fired: Tick,
    pub impact: Tick,
    /// Probability of a hit, computed when fired (dispersion, range, lead, silhouette).
    pub p_hit: f64,
    /// Range at firing (m), for the kinetic penetration.
    pub range: f64,
    /// The target showed only its turret above the ground (hull down).
    pub hull_down: bool,
}

/// Why a fire order is not carried out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal { NoUnit, NoWeapon, NoRound, Reloading, OutOfRange, NoSight, WeaponsOut, LowChance }

/// What a shot did (logged).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum HitResult {
    Miss,
    /// A command-guided missile lost its guidance (target hidden, gunner killed).
    Lost,
    /// Destroyed by active protection.
    Intercepted,
    /// A hit on face `face` (see the constants): penetration and armour met (m RHA), a reactive
    /// brick fired, and what it did.
    Hit { face: u8, pen: f64, armour: f64, era: bool, effect: Effect },
}

/// Effect behind the armour (lot P6.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect { None, Damaged, Killed, Exploded }

/// Fixed part of the aiming error at the target (m: aim point, gun jump, ammunition lot) and the
/// gun's own dispersion (rad); the aiming error of the fire control grows from 0 (perfect) to
/// 0.9 mrad (none). Calibrated so that a modern tank (laser, fire control 0.6, stabilised)
/// hits a still tank seen from the front 9 times in 10 at 1 km, 7 at 2 km, 5 at 3 km.
pub const AIM_FIXED: f64 = 0.57;
pub const DISPERSION: f64 = 0.2e-3;
pub const AIM_FC: f64 = 0.9e-3;
/// Angular dispersion (rad, one standard deviation) of an unguided air-to-ground rocket (lot
/// P10.72), fin-stabilised 70–80 mm rockets. Registry H 3.6 (09/12/2026): 6 mrad before, now
/// 24 mrad from the published value: « Current dispersion of unguided motor is 29 mils CEP »
/// for the Hydra-70 MK 66 motor, aircraft effects and pilot aiming included (E. Hawley, NSWC
/// Indian Head, « Advanced Propulsion Concepts for the HYDRA-70 Rocket System », NDIA, 27 March
/// 2003); 29 mils (28.5 to 29 mrad) of CEP / 1.1774 = 24 mrad, one sigma per axis.
pub const ROCKET_DISPERSION: f64 = 24.0e-3;
/// Guidance success of an anti-tank missile, and of one guided by a gunner on the move.
pub const ATGM_P: f64 = 0.9;
pub const ATGM_P_MOVING: f64 = 0.5;

/// Silhouette presented to a shooter (m): width across the line of sight and height.
pub fn presented(v: &Vehicle, rel: f64, hull_down: bool) -> (f64, f64) {
    let w = (math::cos(rel) * v.width).abs() + (math::sin(rel) * v.length).abs();
    (w, if hull_down && v.turret_h > 0.0 { v.turret_h } else { v.hull_h + v.turret_h })
}

/// Hit probability of one shot (decision 3b of lot P6). `rel`: angle between the target's
/// heading and the direction to the shooter; `cross`: target speed across the line of sight
/// (m/s); `moving`: the shooter is moving.
#[allow(clippy::too_many_arguments)]
pub fn p_hit(shooter: &Vehicle, m: &DirectModel, round: Round, r: f64, target: &Vehicle, rel: f64, hull_down: bool, cross: f64, moving: bool) -> f64 {
    let (w, h) = presented(target, rel, hull_down);
    if let DKind::Atgm { command } = m.kind {
        return if moving && command { if shooter.stabilised { ATGM_P_MOVING } else { 0.0 } } else { ATGM_P };
    }
    let fc = if shooter.damage.optics_out { 0.0 } else { shooter.fire_control };
    let disp = if m.kind == DKind::Rocket { ROCKET_DISPERSION } else { DISPERSION };
    let mut ang = math::sqrt(disp * disp + math::sq(AIM_FC * (1.0 - fc)));
    if moving { ang += if shooter.stabilised { 0.3e-3 } else { 2.0e-3 }; }
    let v = round.speed(m.kind);
    let tof = r / v;
    let lead = (0.2 - 0.15 * fc) * cross.abs() * tof;
    let range_err = match shooter.rangefinder { 3 => 5.0, 2 => 0.1 * r, 1 => 0.2 * r, _ => 0.25 * r };
    let fall = 9.81 * tof / v;
    let base = math::sq(ang * r) + AIM_FIXED * AIM_FIXED;
    let sx = math::sqrt(base + lead * lead);
    let sy = math::sqrt(base + math::sq(range_err * fall));
    let p = math::erf(w / (2.0 * math::SQRT_2 * sx)) * math::erf(h / (2.0 * math::SQRT_2 * sy));
    // A burst of an automatic weapon: several rounds, each with this chance.
    match m.kind { DKind::Autocannon => 1.0 - math::pow(1.0 - p, 3.0), DKind::MachineGun => 1.0 - math::pow(1.0 - p, 5.0), _ => p }
}

/// Bearing (rad) from `a` to `b`.
pub fn bearing(a: &Unit, b: &Unit) -> f64 {
    math::atan2(math::wrap_pi(b.lon - a.lon) * math::cos(0.5 * (a.lat + b.lat)), b.lat - a.lat)
}

/// Range (m) between two units.
pub fn range(a: &Unit, b: &Unit) -> f64 { super::motion::distance(a.lat, a.lon, b.lat, b.lon) }

/// The round a weapon fires at a vehicle: a missile from a launcher; a gun fires its long rod at
/// a tank, its shaped charge at other armour when it has one, its explosive round at soft and
/// light vehicles; a cannon its armour-piercing round at armour, explosive otherwise.
pub fn choose_round(g: &Gun, m: &DirectModel, target: &Vehicle) -> Option<Round> {
    available_rounds(g, m, target).next()
}

fn available_rounds<'a>(g: &'a Gun, m: &DirectModel, target: &Vehicle) -> impl Iterator<Item = Round> + 'a {
    let armour = target.ke[HULL_FRONT].max(target.ke[TURRET_FRONT]);
    let order: &[Round] = match target.class {
        _ if matches!(m.kind, DKind::Atgm { .. }) => &[Round::Missile],
        VClass::Tank { .. } => &[Round::Sabot, Round::Heat, Round::Ap, Round::He],
        _ if armour >= 0.03 => &[Round::Ap, Round::Sabot, Round::Heat, Round::He],
        _ => &[Round::He, Round::Heat, Round::Ap, Round::Sabot],
    };
    order.iter().copied().filter(move |r| match r { Round::He => g.he > 0, Round::Ap => g.ap > 0, Round::Heat => g.heat > 0, Round::Sabot => g.sabot > 0, Round::Missile => g.rounds() > 0 })
}

/// Take one round of a type from a gun (a missile: from any count).
fn take(g: &mut Gun, round: Round) -> bool {
    let c = match round {
        Round::He => &mut g.he, Round::Ap => &mut g.ap, Round::Heat => &mut g.heat, Round::Sabot => &mut g.sabot,
        Round::Missile => if g.ap > 0 { &mut g.ap } else if g.heat > 0 { &mut g.heat } else if g.he > 0 { &mut g.he } else { &mut g.sabot },
    };
    if *c == 0 { return false; }
    *c -= 1;
    true
}

/// Whether the shooter sees the target (no smoke, not masked by the ground at full height), and
/// whether only the turret shows (hull down).
/// Registry 24.39: `eye` is the height of the shooter's sights (`sense::eye_height`).
#[allow(clippy::too_many_arguments)]
pub fn sight(bf: &Battlefield, land: &dyn crate::ground::Land, memo: &super::sense::LosMemo, t: Tick, s: &Unit, tg: &Unit, tv: &Vehicle, eye: f64) -> Option<bool> {
    use super::sense::ground_masked;
    if bf.smoke_blocks(t, (s.lat, s.lon), (tg.lat, tg.lon)) { return None; }
    if ground_masked(land, memo, s, tg, eye, tv.hull_h + tv.turret_h) { return None; }
    Some(tv.turret_h > 0.0 && ground_masked(land, memo, s, tg, eye, 0.8 * tv.hull_h))
}

/// Fire weapon `gun` of a vehicle at a target: checks, round taken, shot in flight. A shot whose
/// chance of hitting is below `min_p` is not fired.
#[allow(clippy::too_many_arguments)]
pub fn fire(bf: &mut Battlefield, vehicles: &mut Vehicles, models: &DirectModels, land: &dyn crate::ground::Land, memo: &super::sense::LosMemo,
            t: Tick, s: &Unit, tg: &Unit, gun: usize, round: Option<Round>, min_p: f64, night: bool) -> Result<Shot, Refusal> {
    if !s.alive || !tg.alive { return Err(Refusal::NoUnit); }
    let tv = vehicles.0.get(&tg.id).cloned().ok_or(Refusal::NoUnit)?;
    let sv = vehicles.0.get(&s.id).ok_or(Refusal::NoUnit)?;
    if sv.damage.weapons_out { return Err(Refusal::WeaponsOut); }
    let g = *sv.guns.get(gun).ok_or(Refusal::NoWeapon)?;
    let m = models.0.get(g.model as usize).ok_or(Refusal::NoWeapon)?;
    if g.next > t || matches!(m.kind, DKind::Atgm { command: true }) && bf.shots.iter().any(|shot|
        shot.shooter == s.id && shot.impact > t && models.0.get(shot.model as usize).is_some_and(|model| matches!(model.kind, DKind::Atgm { command: true }))) {
        return Err(Refusal::Reloading);
    }
    let round = match round { Some(r) => r, None => choose_round(&g, m, &tv).ok_or(Refusal::NoRound)? };
    let r = range(s, tg);
    let air = super::sense::domain_of(s) == super::sense::AIR;
    if r > m.range || air && m.kind == DKind::Autocannon && r > support::CLOSE { return Err(Refusal::OutOfRange); }
    let hull_down = sight(bf, land, memo, t, s, tg, &tv, super::sense::eye_height(vehicles, s.id)).ok_or(Refusal::NoSight)?;
    let rel = math::wrap_pi(bearing(tg, s) - tg.hdg);
    let cross = tg.spd * math::sin(math::wrap_pi(tg.hdg - bearing(s, tg)));
    let p = p_hit(sv, m, round, r, &tv, rel, hull_down, cross, s.spd > 1.0);
    let p = if air && night && matches!(m.kind, DKind::Autocannon | DKind::Rocket) { p * support::DARK_SHARE } else { p };
    if p < min_p { return Err(Refusal::LowChance); }
    let sv = vehicles.0.get_mut(&s.id).ok_or(Refusal::NoUnit)?;
    if !take(&mut sv.guns[gun], round) { return Err(Refusal::NoRound); }
    sv.guns[gun].next = Tick(t.0 + (m.cycle / crate::time::TICK_S) as u64);
    sv.shots += 1;
    let tof = r / round.speed(m.kind);
    let shot = Shot { id: bf.next_shot, shooter: s.id, target: tg.id, model: g.model, round, fired: t, impact: Tick(t.0 + ((tof / crate::time::TICK_S).ceil() as u64).max(1)),
                      p_hit: p, range: r, hull_down };
    bf.next_shot += 1;
    bf.fired.insert(s.id, t);
    bf.shots.push(shot);
    Ok(shot)
}

// ---- Penetration (lot P6.6) and effects (lot P6.7) ----

/// Penetration of a round at range `r` (m RHA).
pub fn penetration(m: &DirectModel, round: Round, r: f64) -> f64 {
    match round {
        Round::Sabot => m.pen_ke_at(r),
        Round::Ap => if m.kind == DKind::Gun { 0.6 * m.pen_ke_at(r) } else { m.pen_ke_at(r) },
        Round::Heat | Round::Missile => m.pen_ce,
        Round::He => m.pen_he,
    }
}

/// Face hit and obliquity in that face (rad): `rel` is the angle between the target's heading
/// and the direction to the shooter; `turret`: the round strikes the turret.
pub fn face_of(rel: f64, turret: bool, top: bool) -> (usize, f64) {
    if top { return (TOP, 0.0); }
    let a = math::wrap_pi(rel).abs();
    let q = 0.25 * math::PI;
    let (f, ob) = if a <= q { (0, a) } else if a <= 3.0 * q { (1, (a - 2.0 * q).abs()) } else { (2, math::PI - a) };
    (if turret { f + 3 } else { f }, ob)
}

/// Resolve a shot reaching its target: hit or miss, active protection, face, reactive armour,
/// penetration and effect. Draws: `Direct` for the hit, `Effect` for the rest, keyed by the shot.
#[allow(clippy::too_many_arguments)]
pub fn resolve(seed: u64, shot: &Shot, m: &DirectModel, s: Option<&Unit>, tg: &mut Unit, tv: &mut Vehicle, guided: bool) -> HitResult {
    use crate::rng::{uniform, Stream};
    let key = u64::from(shot.id);
    let tid = u64::from(tg.id.0);
    if !tg.alive { return HitResult::Miss; }
    if !guided { return HitResult::Lost; }
    if uniform(seed, Stream::Direct, key, tid, 0) >= shot.p_hit { return HitResult::Miss; }
    let e = |k: u64| uniform(seed, Stream::Effect, key, tid, k);
    let missile = shot.round == Round::Missile;
    // Active protection: a destructive system against missiles; a soft one against those a gunner guides.
    if missile && tv.aps_shots > 0 {
        let p = if tv.aps_hard { if m.top_attack { 0.5 } else { 0.8 } } else if matches!(m.kind, DKind::Atgm { command: true }) { 0.5 } else { 0.0 };
        if p > 0.0 {
            tv.aps_shots -= 1;
            if e(1) < p { return HitResult::Intercepted; }
        }
    }
    tv.damage.hits += 1;
    let rel = s.map_or(0.0, |s| math::wrap_pi(bearing(tg, s) - tg.hdg));
    let turret = tv.turret_h > 0.0 && (shot.hull_down || e(2) < tv.turret_h / (tv.hull_h + tv.turret_h));
    // An FPV drone is steered onto a weak spot from above: the roof, past the reactive armour
    // (hypothesis H, P, 28/12/2026; its effects have their own odds, see `effect_of_fpv`).
    let fpv = m.name == super::fpv::ARMOUR_MODEL;
    let (face, ob) = face_of(rel, turret, fpv || missile && m.top_attack);
    let kinetic = matches!(shot.round, Round::Sabot | Round::Ap);
    let mut armour = if kinetic || shot.round == Round::He { tv.ke[face] } else { tv.ce[face] } / math::cos(ob).max(0.5);
    // Reactive armour: a brick where the round strikes, with the chance of its coverage.
    let mut era = false;
    if let Some(x) = tv.era && !fpv && matches!(shot.round, Round::Sabot | Round::Heat | Round::Missile) {
        let (ke_eff, ce_eff) = x.effect();
        let eff = if kinetic { if m.anti_era { 0.5 * ke_eff } else { ke_eff } } else if m.tandem { 0.0 } else { ce_eff };
        let brick = e(3) < f64::from(tv.era_left[face]) / 20.0;
        if brick { tv.era_left[face] -= 1; era = true; }
        if tv.era_in_armour[face] { if !brick { armour = (armour - eff).max(0.3 * armour); } } else if brick { armour += eff; }
    }
    let pen = penetration(m, shot.round, shot.range);
    let margin = if armour > 0.0 { pen / armour } else { 10.0 };
    let effect = if fpv { effect_of_fpv(tv, &e) } else { effect_of(tv, face, margin, &e) };
    match effect {
        Effect::Killed | Effect::Exploded => { tg.alive = false; tg.spd = 0.0; }
        _ => if tv.damage.immobilised { tg.max_speed = 0.0; tg.spd = 0.0; tg.task = super::Task::Idle; }
    }
    HitResult::Hit { face: face as u8, pen, armour, era, effect }
}

/// Chance that an FPV drone which reaches a tank destroys it (hypothesis H, P, 28/12/2026). With
/// the chance to reach it (`fpv::DAY_SUCCESS`), about ten drones per tank, the order of magnitude
/// published for Ukraine (RUSI, February 2025; R. Lee, Foreign Policy, 9 April 2024).
pub const FPV_KILL_TANK: f64 = 1.0 / 3.0;
/// Same for a carrier or an infantry fighting vehicle (hypothesis H, P, 28/12/2026).
pub const FPV_KILL_CARRIER: f64 = 0.45;

/// Effect of an FPV drone on an armoured vehicle: destroyed with the odds above, else damaged at
/// random; the crew lost over several hits ends by putting the vehicle out.
fn effect_of_fpv(tv: &mut Vehicle, e: &dyn Fn(u64) -> f64) -> Effect {
    let d = &mut tv.damage;
    let pk = if matches!(tv.class, VClass::Tank { .. }) { FPV_KILL_TANK } else { FPV_KILL_CARRIER };
    if e(6) < pk { return Effect::Killed; }
    let (mobility, weapons, optics, crew) = (e(7) < 0.3, e(8) < 0.3, e(9) < 0.2, e(10) < 0.3);
    d.immobilised |= mobility;
    d.weapons_out |= weapons;
    d.optics_out |= optics;
    if crew { d.crew_lost += 1; }
    if d.crew_lost >= tv.crew { return Effect::Killed; }
    if mobility || weapons || optics || crew { Effect::Damaged } else { Effect::None }
}

/// Effect behind the armour from the margin of penetration (decision 7 of lot P6).
fn effect_of(tv: &mut Vehicle, face: usize, margin: f64, e: &dyn Fn(u64) -> f64) -> Effect {
    let d = &mut tv.damage;
    if margin < 0.8 {
        if e(4) < 0.05 { d.optics_out = true; return Effect::Damaged; }
        return Effect::None;
    }
    if margin < 1.0 {
        if e(4) >= 0.3 { return Effect::None; }
        match (e(5) * 4.0) as u32 { 0 => d.immobilised = true, 1 => d.weapons_out = true, 2 => d.optics_out = true, _ => d.crew_lost += 1 }
        return Effect::Damaged;
    }
    let over = (margin - 1.0).min(1.0);
    // T-64/72/80/90: the carousel under the turret explodes when the hull side is pierced.
    if let VClass::Tank { carousel: true } = tv.class && face == HULL_SIDE && e(4) < 0.7 { return Effect::Exploded; }
    let pk = match tv.class { VClass::Tank { .. } => 0.4 + 0.3 * over, VClass::Carrier => 0.6 + 0.3 * over, VClass::Light => 0.9 };
    if e(6) < pk { return Effect::Killed; }
    if e(7) < 0.3 { d.immobilised = true; }
    if e(8) < 0.3 { d.weapons_out = true; }
    if e(9) < 0.2 { d.optics_out = true; }
    d.crew_lost += if margin > 1.5 { 2 } else { 1 };
    if d.crew_lost >= tv.crew { return Effect::Killed; }
    Effect::Damaged
}

/// Equivalent penetration (m RHA) of a high-explosive burst against the face it strikes, per
/// cube root of its TNT mass in kg: calibrated on the rule of the direct-fire high-explosive
/// rounds (0.4 × calibre, 125 mm HE-FRAG with 3.4 kg: 50 mm), lot P10.64.
pub const BLAST_PEN: f64 = 0.033;

/// What an indirect-fire burst does to a ground unit at `r` metres (lot P10.64). An armoured
/// vehicle (tank, carrier) suffers only a burst on it (within half its length: the roof, with the
/// full equivalent penetration) or close to it (within the lethal radius of the blast: the side,
/// the penetration falling as 1/r); the effect behind the armour follows the margin, as a direct
/// hit (decision 7 of lot P6). An unarmoured vehicle, a launcher, a radar or a site is put out of
/// action with the chance of the physical burst model (`weapons::soft_kill`, lot P10.74: blast
/// overpressure and fragments). Draws: stream `Effect`, keyed by
/// the munition and the unit.
pub fn blast(seed: u64, munition: u32, u: &mut Unit, tv: Option<&mut Vehicle>, r: f64, explosive: f64) -> Effect {
    use crate::rng::{uniform, Stream};
    let key = 0x1_0000_0000 | u64::from(munition);
    let uid = u64::from(u.id.0);
    let e = |k: u64| uniform(seed, Stream::Effect, key, uid, k);
    let pen = BLAST_PEN * math::pow(explosive.max(0.0), 1.0 / 3.0);
    let effect = match tv {
        Some(tv) if !matches!(tv.class, VClass::Light) => {
            let hit_r = 0.5 * tv.length.max(4.0);
            let ef = if r <= hit_r {
                tv.damage.hits += 1;
                let armour = tv.ke[TOP].max(1e-3);
                effect_of(tv, TOP, pen / armour, &e)
            } else if r <= super::weapons::lethal_radius(explosive) {
                tv.damage.hits += 1;
                let armour = tv.ke[HULL_SIDE].max(1e-3);
                effect_of(tv, HULL_SIDE, pen * hit_r / r / armour, &e)
            } else { Effect::None };
            if tv.damage.immobilised { u.max_speed = 0.0; }
            ef
        }
        tv => {
            let p = super::weapons::soft_kill(explosive, r);
            if e(0) < p {
                if let Some(tv) = tv { tv.damage.hits += 1; }
                Effect::Killed
            } else if e(1) < p {
                match tv {
                    Some(tv) => { tv.damage.hits += 1; tv.damage.immobilised = true; u.max_speed = 0.0; }
                    None => u.max_speed *= 0.5,
                }
                Effect::Damaged
            } else { Effect::None }
        }
    };
    match effect {
        Effect::Killed | Effect::Exploded => { u.alive = false; u.spd = 0.0; }
        Effect::Damaged => if u.max_speed <= 0.0 { u.spd = 0.0; u.task = super::Task::Idle; },
        Effect::None => {}
    }
    effect
}

/// Shots reaching their target, every 0.1 s.
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_shots(mut q: Query<&mut Unit, Without<super::transport::Aboard>>, clock: Res<Clock>, land: Res<super::LandData>, memo: Res<super::sense::LosMemo>,
                            models: Res<DirectModels>, mut vehicles: ResMut<Vehicles>, mut bf: ResMut<Battlefield>, mut log: ResMut<super::weapons::EngageLog>,
                            fits: Res<super::sense::Fits>, sensors: Res<super::sense::SensorModels>, epoch: Res<super::Epoch>, mut notes: ResMut<super::ai::AiData>, laser: Res<support::LaserFlags>) {
    let t = clock.tick;
    if t.every(100) && !bf.shots.is_empty() {
        let markers = support::Markers { laser: &laser, fits: &fits, models: &sensors, land: land.0.as_ref(), memo: &memo };
        bf.shots.retain(|shot| {
            let Some(m) = models.0.get(shot.model as usize).filter(|m| laser.direct(shot.model, &m.name)) else { return true };
            let Some(s) = q.iter().find(|u| u.id == shot.shooter) else { return true };
            let Some(tg) = q.iter().find(|u| u.id == shot.target) else { return true };
            if markers.provider(q.iter(), s, support::Mark::Transit(tg.lat, tg.lon), support::dark(&epoch, t, tg.lat, tg.lon)).is_some() { return true; }
            support::note(&mut notes, t, s, "lost", &m.name);
            log.push(super::weapons::Event::DirectResult { t, shot: shot.id, shooter: shot.shooter, target: shot.target, result: HitResult::Lost });
            false
        });
    }
    if !bf.shots.iter().any(|s| s.impact <= t) { return; }
    let (due, keep): (Vec<Shot>, Vec<Shot>) = bf.shots.iter().partition(|s| s.impact <= t);
    bf.shots = keep;
    let mut units: BTreeMap<UnitId, Mut<Unit>> = q.iter_mut().map(|u| (u.id, u)).collect();
    for shot in due {
        let Some(m) = models.0.get(shot.model as usize) else { continue };
        let s = units.get(&shot.shooter).map(|u| **u);
        let Some(tv) = vehicles.0.get(&shot.target).cloned() else { continue };
        let eye = super::sense::eye_height(&vehicles, shot.shooter);
        // A missile guided by its gunner needs him alive and the target in his sight to the end.
        let guided = match m.kind {
            _ if laser.direct(shot.model, &m.name) => s.as_ref().zip(units.get(&shot.target)).is_some_and(|(s, tg)| {
                let markers = support::Markers { laser: &laser, fits: &fits, models: &sensors, land: land.0.as_ref(), memo: &memo };
                let ok = markers.provider(units.values().map(|u| &**u), s, support::Mark::Endpoint(tg), support::dark(&epoch, t, tg.lat, tg.lon)).is_some();
                if !ok { support::note(&mut notes, t, s, "lost", &m.name); }
                ok
            }),
            DKind::Atgm { command: true } => s.as_ref().zip(units.get(&shot.target)).is_some_and(|(s, tg)| s.alive && sight(&bf, land.0.as_ref(), &memo, t, s, tg, &tv, eye).is_some()),
            _ => true,
        };
        let Some(tg) = units.get_mut(&shot.target) else { continue };
        let mut tv = tv;
        let result = resolve(clock.seed, &shot, m, s.as_ref(), tg, &mut tv, guided);
        vehicles.0.insert(shot.target, tv);
        log.push(super::weapons::Event::DirectResult { t, shot: shot.id, shooter: shot.shooter, target: shot.target, result });
    }
}

// ---- Engagement (lot P6.9) ----

/// Possible targets by cell: the vehicle and whether its contact is identified.
type Cells = BTreeMap<(i32, i32), Vec<(UnitId, bool, u32, f64, f64)>>;

/// Cell of the target buckets of the engagement (rad of latitude and longitude: 0.1°).
const CELL: f64 = 0.1 * math::DEG;

/// Lowest chance of hitting at which a crew opens fire on its own.
pub const MIN_P: f64 = 0.15;

/// Reference target for practical ranges: a battle tank, still, seen from the front.
pub fn reference_tank() -> Vehicle {
    Vehicle { ke: [0.6; 7], ce: [0.9; 7], era: None, era_left: [0; 7], era_in_armour: [false; 7], aps_hard: false, aps_shots: 0, smoke: 0,
        rangefinder: 3, fire_control: 0.6, stabilised: true, thermal: true, length: 7.0, width: 3.6, hull_h: 1.6, turret_h: 0.7,
        class: VClass::Tank { carousel: false }, crew: 3, guns: vec![], damage: VDamage::default(), shots: 0 }
}

/// Practical range of a weapon of a vehicle (m): the farthest a still crew opens fire on its own
/// at a still battle tank seen from the front (chance of hitting at least `MIN_P`), with the
/// round it would choose; the maximum range when the chance never falls that low.
pub fn practical_range(v: &Vehicle, g: &Gun, m: &DirectModel) -> f64 {
    let target = reference_tank();
    let round = choose_round(g, m, &target).unwrap_or(match m.kind { DKind::Atgm { .. } => Round::Missile, DKind::Gun => Round::Sabot, _ => Round::Ap });
    let p = |r: f64| p_hit(v, m, round, r, &target, 0.0, false, 0.0, false);
    if p(m.range) >= MIN_P { return m.range; }
    let (mut lo, mut hi) = (0.0, m.range);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if p(mid) >= MIN_P { lo = mid } else { hi = mid }
    }
    lo
}

/// Rank of the kind of weapon in the choice: main gun, cannon, missile, machine gun.
fn kind_rank(k: DKind) -> u8 { match k { DKind::Gun => 0, DKind::Autocannon => 1, DKind::Atgm { .. } | DKind::Rocket => 2, DKind::MachineGun => 3 } }

/// Share of the armour presented that a round must reach to be worth firing: main gun and
/// missile 0.6 (a hit can still find a weak spot), cannon and machine gun 0.8.
fn worth(m: &DirectModel, round: Round, r: f64, tv: &Vehicle, rel: f64) -> bool {
    let (f, ob) = face_of(rel, false, round == Round::Missile && m.top_attack);
    let a = if matches!(round, Round::Sabot | Round::Ap | Round::He) { tv.ke[f] } else { tv.ce[f] } / math::cos(ob).max(0.5);
    let k = if matches!(m.kind, DKind::Gun | DKind::Atgm { .. } | DKind::Rocket) { 0.6 } else { 0.8 };
    penetration(m, round, r) >= k * a
}

/// P47 game rule: a ground automatic gun can fire at most four bursts in any minute.
const GROUND_BURST_CYCLE: u64 = 1500;
/// P47 game rule: wait for a missile already in flight, or two friendly shooters.
const DIRECT_SHOOTER_CAP: usize = 2;

/// Ground engagement, once a second (decision of lot P6.9): each armed vehicle whose rules of
/// engagement allow it (weapons free: any contact of its side; weapons tight: identified
/// contacts only; weapons held: none) fires at the most threatening enemy vehicle it can see
/// and hurt — tanks before carriers before light vehicles, nearer first — with the round that
/// fits, one main weapon (gun or missile) per second and its cannons and machine guns besides.
/// A vehicle without a stabiliser halts to fire (10 s, renewed while it engages).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn auto_fire(q: Query<&Unit, Without<super::transport::Aboard>>, clock: Res<Clock>, land: Res<super::LandData>, memo: Res<super::sense::LosMemo>, models: Res<DirectModels>,
                        roe: Res<super::weapons::Roe>, pics: Res<super::sense::Pictures>, mut vehicles: ResMut<Vehicles>, mut bf: ResMut<Battlefield>,
                        mut log: ResMut<super::weapons::EngageLog>, comms: Res<super::comms::Comms>, attacks: Res<super::weapons::Attacks>, doc: Res<super::weapons::Doctrine>,
                        dr: Res<super::weapons::DomainRoe>,
                        (geo, grid, plans, st, rx, fits, sensors, epoch, mut notes, laser): (Res<super::geopol::Geopolitics>, Res<super::geopol::GeoGrid>, Res<super::missions::Plans>, Res<super::damage::Structures>, Res<super::weapons::RoeExt>, Res<super::sense::Fits>, Res<super::sense::SensorModels>, Res<super::Epoch>, ResMut<super::ai::AiData>, Res<support::LaserFlags>)) {
    use super::weapons::{Event, RoeLevel};
    if vehicles.0.is_empty() { return; }
    let caps = super::geopol::Caps { g: &geo, grid: grid.0.as_deref(), plans: &plans, st: &st };
    let t = clock.tick;
    let units: BTreeMap<UnitId, &Unit> = q.iter().map(|u| (u.id, u)).collect();
    let ids: Vec<UnitId> = vehicles.0.iter().filter(|(_, v)| !v.guns.is_empty() && !v.damage.weapons_out).map(|(id, _)| *id).collect();
    // Possible targets of each side, once a second: its contacts that are living vehicles,
    // bucketed in cells of 0.1° of latitude (11 km) so that a shooter looks only near itself.
    let cell = |la: f64, lo: f64| ((la / CELL).floor() as i32, (lo / CELL).floor() as i32);
    let mut targets: BTreeMap<u8, Cells> = BTreeMap::new();
    for (side, pic) in &pics.0 {
        let cells = targets.entry(*side).or_default();
        for tr in pic.tracks.values() {
            let Some(tg) = units.get(&tr.src) else { continue };
            // Only ground targets here. Airborne shooters remain AIR contacts for weapons::auto_engage.
            if !tg.alive || tg.side == *side || !vehicles.0.contains_key(&tg.id) || super::sense::domain_of(tg) & super::sense::LAND == 0 { continue; }
            cells.entry(cell(tg.lat, tg.lon)).or_default().push((tg.id, tr.class == super::sense::Class::Identified, tr.contact, tr.lat, tr.lon));
        }
    }
    let mut committed: BTreeMap<(u8, UnitId), BTreeSet<UnitId>> = BTreeMap::new();
    let mut missile_targets = BTreeSet::new();
    for shot in &bf.shots {
        let Some(s) = units.get(&shot.shooter) else { continue };
        let key = (s.side, shot.target);
        committed.entry(key).or_default().insert(shot.shooter);
        if shot.round == Round::Missile { missile_targets.insert(key); }
    }
    for id in ids {
        let Some(&s) = units.get(&id) else { continue };
        // Point 26.33: neutral units do not fire.
        if !s.alive || s.neutral() || matches!(s.task, super::Task::Grounded { .. }) { continue; }
        // Vehicles fire at vehicles: the rules for land contacts (lot P9.5).
        let level = roe.of_domain(s, &doc, &dr, super::sense::LAND);
        // Lot P9.3: the vehicle the player ordered it to attack, whatever the rules, first.
        let designated = attacks.0.get(&id).and_then(|c| pics.0.get(&s.side)?.tracks.get(c)).map(|tr| tr.src);
        // F-34: zones of engagement may open fire at contacts inside them.
        let zoned = !rx.zones.is_empty() && roe.own(s, &dr, super::sense::LAND).is_none() && rx.zones.values().any(|z| z.side == s.side && z.level != RoeLevel::Hold);
        if level == RoeLevel::Hold && designated.is_none() && !zoned { continue; }
        let Some(cells) = targets.get(&s.side) else { continue };
        let sv = vehicles.0[&id].clone();
        let reach = sv.guns.iter().filter(|g| g.rounds() > 0).filter_map(|g| models.0.get(g.model as usize)).map(|m| m.range).fold(0.0, f64::max);
        if reach <= 0.0 { continue; }
        // Cells within reach: latitude span, and longitude span widened by 1/cos(latitude).
        let (cy, cx) = cell(s.lat, s.lon);
        let ny = (reach / (math::R_EARTH * CELL)).ceil() as i32;
        let nx = (reach / (math::R_EARTH * CELL * math::cos(s.lat).max(0.1))).ceil() as i32;
        let mut cands = Vec::new();
        for y in cy - ny..=cy + ny {
            for x in cx - nx..=cx + nx {
                let Some(list) = cells.get(&(y, x)) else { continue };
                for &(tid, identified, contact, cla, clo) in list {
                    let forced = Some(tid) == designated;
                    // F-34: rules at the contact's place and the player's posture on it.
                    if !forced {
                        let lv = if rx.zones.is_empty() { level } else { roe.at_contact(s, &doc, &dr, &rx, super::sense::LAND, (cla, clo)) };
                        if !super::weapons::auto_allowed(lv, rx.posture(s.side, contact), identified) { continue; }
                    }
                    // Lot P7.3: a contact the vehicle saw itself, or received over a tactical picture.
                    if !forced && !comms.knows(s.side, id, tid, super::comms::Q_PICTURE, t) { continue; }
                    let (Some(tg), Some(tv)) = (units.get(&tid), vehicles.0.get(&tid)) else { continue };
                    // Point 26.33: a neutral only on an attack order.
                    if !forced && tg.neutral() { continue; }
                    // Lot P12.2: automatic fire stays under the side's allowed escalation level.
                    if (!forced || caps.ai_side(s.side)) && !caps.auto_ok(s, Some(tg), tg.lat, tg.lon, t) { continue; }
                    let r = range(s, tg);
                    if r > reach { continue; }
                    let priority = if forced { 0 } else { match tv.class { VClass::Tank { .. } => 1, VClass::Carrier => 2, VClass::Light => 3 } };
                    cands.push((priority, tid, r));
                }
            }
        }
        if cands.is_empty() { continue; }
        // A vehicle seen as two contacts counts once.
        cands.sort_by_key(|c| c.1);
        cands.dedup_by_key(|c| c.1);
        cands.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.total_cmp(&b.2)).then(a.1.cmp(&b.1)));
        if !sv.stabilised {
            bf.halts.insert(id, Tick(t.0 + (10.0 / crate::time::TICK_S) as u64));
            if s.spd > 1.0 { continue; }
        }
        let mut order: Vec<usize> = (0..sv.guns.len()).collect();
        // P28 (H): an airborne direct-fire kit uses the guided slot first
        // outside the close band. It never consults enemy weapon ranges.
        let airborne = super::sense::domain_of(s) == super::sense::AIR;
        let distant = airborne && cands[0].2 > support::CLOSE;
        order.sort_by_key(|&i| (models.0.get(sv.guns[i].model as usize).map_or(9, |m| {
            if distant && matches!(m.kind, DKind::Atgm { .. }) { 0 } else { kind_rank(m.kind) + 1 }
        }), i));
        let mut major = false;
        for gi in order {
            let g = vehicles.0[&id].guns[gi];
            if g.next > t || g.rounds() == 0 { continue; }
            let Some(m) = models.0.get(g.model as usize) else { continue };
            let is_major = matches!(m.kind, DKind::Gun | DKind::Atgm { .. } | DKind::Rocket);
            if is_major && major { continue; }
            for &(_, tid, r) in &cands {
                if r > m.range { continue; }
                let key = (s.side, tid);
                if Some(tid) != designated && (missile_targets.contains(&key)
                    || committed.get(&key).is_some_and(|shooters| shooters.len() >= DIRECT_SHOOTER_CAP && !shooters.contains(&id))) {
                    continue;
                }
                let Some(tg) = units.get(&tid).copied() else { continue };
                let tv = &vehicles.0[&tid];
                if matches!(m.kind, DKind::Atgm { .. }) && tv.class == VClass::Light { continue; }
                let rel = math::wrap_pi(bearing(tg, s) - tg.hdg);
                let Some(round) = available_rounds(&g, m, tv).find(|&round| worth(m, round, r, tv, rel)) else { continue };
                // Missiles are kept for what the main gun cannot do (reach or armour).
                if matches!(m.kind, DKind::Atgm { .. }) && sv.guns.iter().any(|og| models.0.get(og.model as usize).is_some_and(|om| om.kind == DKind::Gun && r <= om.range
                    && available_rounds(og, om, tv).any(|or| worth(om, or, r, tv, rel)))) { continue; }
                let night = airborne && support::dark(&epoch, t, tg.lat, tg.lon);
                let marker = if laser.direct(g.model, &m.name) {
                    let markers = support::Markers { laser: &laser, fits: &fits, models: &sensors, land: land.0.as_ref(), memo: &memo };
                    let Some(provider) = markers.provider(units.values().copied(), s, support::Mark::Endpoint(tg), night) else {
                        support::note(&mut notes, t, s, "blocked", &m.name);
                        continue;
                    };
                    Some(provider)
                } else { None };
                if let Ok(shot) = fire(&mut bf, &mut vehicles, &models, land.0.as_ref(), &memo, t, s, tg, gi, Some(round), MIN_P, night) {
                    if let Some(provider) = marker {
                        support::note(&mut notes, t, s, if night { "thermal" } else { "mark" }, &provider.0.to_string());
                    }
                    if airborne {
                        support::note(&mut notes, t, s, if r > support::CLOSE { "far" } else { "close" }, &m.name);
                        if night && matches!(m.kind, DKind::Autocannon | DKind::Rocket) { support::note(&mut notes, t, s, "night", &m.name); }
                    }
                    committed.entry(key).or_default().insert(id);
                    if shot.round == Round::Missile { missile_targets.insert(key); }
                    if !airborne && matches!(m.kind, DKind::Autocannon | DKind::MachineGun) {
                        let gun = &mut vehicles.0.get_mut(&id).expect("fired").guns[gi];
                        gun.next = gun.next.max(Tick(t.0 + GROUND_BURST_CYCLE));
                    }
                    log.push(Event::DirectShot { t, shot: shot.id, shooter: id, target: tid, model: shot.model, round: shot.round, p_hit: shot.p_hit });
                    major |= is_major;
                    break;
                }
            }
        }
    }
}
