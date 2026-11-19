//! Engagement log in words (lot P5.10), for the interface and the command line.
//!
//! A side sees the events of its own units and munitions, and the hits it takes; the other
//! side's units are named by the side's contact number when it holds one. `viewer = None`
//! shows everything (God eyes).

use std::collections::BTreeMap;
use storm_core::engine::combat::{Effect, HitResult, Round};
use storm_core::engine::damage::SysKind;
use storm_core::engine::weapons::{Aim, DecoyKind, Event, Loss, Outcome};
use storm_core::engine::{Engine, UnitId};
use storm_core::time::Tick;

/// One line of the log.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Line { pub tick: u64, pub text: String, pub own: bool, pub kind: &'static str }

/// The engagement log seen by `viewer`, oldest first (at most `max` lines, the latest).
pub fn lines(e: &Engine, names: &BTreeMap<u32, String>, platform_name: &dyn Fn(u32) -> String, viewer: Option<u8>, max: usize) -> Vec<Line> {
    let log = e.engagements();
    // Munition → (shooter, weapon), from the launches.
    let mut launched: BTreeMap<u32, (UnitId, u32)> = BTreeMap::new();
    for ev in log { if let Event::Launch { munition, shooter, weapon, .. } = ev { launched.insert(*munition, (*shooter, *weapon)); } }
    // Direct-fire shot → weapon (lot P6.5).
    let mut shots: BTreeMap<u32, u32> = BTreeMap::new();
    for ev in log { if let Event::DirectShot { shot, model, .. } = ev { shots.insert(*shot, *model); } }
    let direct = |shot: u32| shots.get(&shot).and_then(|m| e.direct_model(*m)).map(|m| m.name.clone()).unwrap_or_else(|| "?".into());
    let side_of = |id: UnitId| e.unit(id).map(|u| u.side);
    let mine = |id: UnitId| viewer.is_none_or(|v| side_of(id) == Some(v));
    let pic = viewer.map(|v| e.picture(v));
    let unit_name = |id: UnitId| -> String {
        let own = mine(id);
        if own || viewer.is_none() {
            let n = names.get(&id.0).cloned().unwrap_or_else(|| e.unit(id).map(|u| platform_name(u.platform)).unwrap_or_default());
            return n;
        }
        match pic.as_ref().and_then(|p| p.track_of(id)) { Some(t) => format!("contact C{}", t.contact), None => "une cible".into() }
    };
    let weapon = |w: u32| e.weapon_model(w).map(|m| m.name.clone()).unwrap_or_else(|| "?".into());
    let munition_of = |m: u32| launched.get(&m).copied();
    let aim_text = |a: &Aim| match a {
        Aim::Contact(c) => format!("le contact C{c}"),
        Aim::Unit(id) => unit_name(*id),
        Aim::Point { .. } => "un point".into(),
        Aim::Munition(_) => "une munition en approche".into(),
    };
    let mut out = Vec::new();
    for ev in log {
        let (t, own, kind, text): (Tick, bool, &'static str, String) = match ev {
            Event::Launch { t, shooter, weapon: w, aim, .. } => {
                if !mine(*shooter) { continue; }
                (*t, true, "tir", format!("{} tire {} sur {}", unit_name(*shooter), weapon(*w), aim_text(aim)))
            }
            Event::Effect { t, munition, target, miss, outcome, pok, hits } => {
                let by = munition_of(*munition);
                let ours = by.is_some_and(|(s, _)| mine(s));
                if !ours && !mine(*target) { continue; }
                let w = by.map(|(_, w)| weapon(w)).unwrap_or_default();
                let what = match outcome {
                    Outcome::Killed => "détruit".to_string(),
                    Outcome::Damaged => "endommagé, mission avortée".to_string(),
                    Outcome::Impact => if *hits > 1 { format!("{hits} coups au but") } else { "coup au but".to_string() },
                    Outcome::Unharmed => "sans effet".to_string(),
                };
                let how = match pok { Some(p) => format!(" (PoK DB3K {:.0} %)", p * 100.0), None => format!(" (passage {:.0} m)", miss) };
                (*t, ours, if *outcome == Outcome::Unharmed { "rate" } else { "touche" }, format!("{w} → {} : {what}{how}", unit_name(*target)))
            }
            Event::Lost { t, munition, why } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                if *why == Loss::Intercepted {
                    // A munition of the other side shot down is told by the Intercept line.
                    if !mine(s) { continue; }
                    (*t, true, "perdu", format!("{} de {} abattu en vol", weapon(w), unit_name(s)))
                } else {
                    if !mine(s) { continue; }
                    let why = match why { Loss::Missed => "manqué", Loss::OutOfRange => "hors de portée", Loss::Spent => "à court d'énergie",
                        Loss::Crashed => "écrasé au sol", Loss::Decoyed => "leurré", Loss::Intercepted => "abattu" };
                    (*t, true, "perdu", format!("{} de {} : {why}", weapon(w), unit_name(s)))
                }
            }
            Event::Intercept { t, munition, target, miss, kill } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                if !mine(s) { continue; }
                let tw = munition_of(*target).map(|(_, x)| weapon(x)).unwrap_or_else(|| "une munition".into());
                (*t, true, if *kill { "touche" } else { "rate" },
                 format!("{} de {} {} {tw} (passage {:.0} m)", weapon(w), unit_name(s), if *kill { "abat" } else { "manque" }, miss))
            }
            Event::Decoy { t, unit, kind, .. } => {
                if !mine(*unit) { continue; }
                let k = match kind { DecoyKind::Chaff => "des paillettes", DecoyKind::Flare => "des leurres IR", DecoyKind::Towed => "son leurre remorqué", DecoyKind::Acoustic => "un leurre acoustique" };
                (*t, true, "leurre", format!("{} largue {k}", unit_name(*unit)))
            }
            Event::Seduced { t, munition, .. } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                (*t, mine(s), "leurre", format!("{} de {} détourné par un leurre", weapon(w), unit_name(s)))
            }
            Event::SystemHit { t, unit, system, destroyed } => {
                if !mine(*unit) { continue; }
                let sys = system_name(e, *unit, *system);
                (*t, true, "avarie", format!("{} : {sys} {}", unit_name(*unit), if *destroyed { "détruit" } else { "hors service" }))
            }
            Event::Sunk { t, unit } => {
                let naval = e.unit(*unit).is_some_and(|u| matches!(u.motion, storm_core::engine::Motion::Sea(_)));
                let own = mine(*unit);
                if !own && viewer.is_some() && pic.as_ref().and_then(|p| p.track_of(*unit)).is_none() { continue; }
                (*t, own, "perte", format!("{} {}", unit_name(*unit), if naval { "coule" } else { "est détruit" }))
            }
            Event::Refused { t, unit, aim } => {
                if !mine(*unit) { continue; }
                (*t, true, "refus", format!("{} : tir sur {} refusé par les règles d'engagement", unit_name(*unit), aim_text(aim)))
            }
            Event::Lock { t, munition, target } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                if !mine(s) { continue; }
                (*t, true, "guidage", format!("{} de {} accroche {}", weapon(w), unit_name(s), unit_name(*target)))
            }
            Event::DirectShot { t, shooter, target, model, round, p_hit, .. } => {
                if !mine(*shooter) { continue; }
                let w = e.direct_model(*model).map(|m| m.name.clone()).unwrap_or_default();
                (*t, true, "tir", format!("{} tire {} ({}) sur {} — {:.0} % de toucher", unit_name(*shooter), w, round_fr(*round), unit_name(*target), p_hit * 100.0))
            }
            Event::DirectResult { t, shot, shooter, target, result } => {
                let ours = mine(*shooter);
                if !ours && !mine(*target) { continue; }
                let w = direct(*shot);
                let (kind, what) = match result {
                    HitResult::Miss => ("rate", "manqué".to_string()),
                    HitResult::Lost => ("rate", "guidage perdu".to_string()),
                    HitResult::Intercepted => ("rate", "détruit par la protection active".to_string()),
                    HitResult::Hit { face, pen, armour, era, effect } => {
                        let eff = match effect { Effect::None => "sans pénétration", Effect::Damaged => "endommagé", Effect::Killed => "détruit", Effect::Exploded => "détruit, explosion des munitions" };
                        ("touche", format!("{} ({}{} : {:.0} mm contre {:.0} mm)", eff, face_fr(*face), if *era { ", brique réactive" } else { "" }, pen * 1e3, armour * 1e3))
                    }
                };
                (*t, ours, kind, format!("{w} de {} → {} : {what}", unit_name(*shooter), unit_name(*target)))
            }
            Event::Arrival { .. } | Event::LockLost { .. } => continue,
        };
        out.push(Line { tick: t.0, text, own, kind });
    }
    let n = out.len();
    if n > max { out.drain(..n - max); }
    out
}

/// Round type in French.
pub fn round_fr(r: Round) -> &'static str {
    match r { Round::He => "explosif", Round::Ap => "perforant", Round::Heat => "charge creuse", Round::Sabot => "flèche", Round::Missile => "missile" }
}

/// Face of a vehicle in French.
pub fn face_fr(f: u8) -> &'static str {
    ["caisse avant", "caisse flanc", "caisse arrière", "tourelle avant", "tourelle flanc", "tourelle arrière", "toit"].get(f as usize).copied().unwrap_or("?")
}

/// Name of a damaged system in French.
pub fn system_name(e: &Engine, unit: UnitId, s: SysKind) -> String {
    match s {
        SysKind::Sensor(i) => e.fits(unit).get(i as usize).and_then(|f| e.sensor_model(f.model)).map(|m| m.name.clone()).unwrap_or_else(|| "capteur".into()),
        SysKind::Launcher(j) => e.arsenal(unit).and_then(|a| a.launchers.get(j as usize)).and_then(|l| e.weapon_model(l.weapon)).map(|m| format!("lanceur {}", m.name)).unwrap_or_else(|| "lanceur".into()),
        SysKind::Propulsion => "propulsion".into(),
        SysKind::Command => "commandement".into(),
    }
}
