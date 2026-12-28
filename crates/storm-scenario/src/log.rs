//! Engagement log in words (lot P5.10), for the interface and the command line.
//!
//! A side sees the events of its own units and munitions, and the hits it takes; the other
//! side's units are named by the side's contact number when it holds one. `viewer = None`
//! shows everything (God eyes).

use std::collections::BTreeMap;
use storm_core::engine::combat::{Effect, HitResult, Round};
use storm_core::engine::damage::SysKind;
use storm_core::engine::weapons::{Aim, DecoyKind, Event, Loss, Outcome, WeaponKind};
use storm_core::engine::{Engine, UnitId};
use storm_core::time::Tick;

use crate::i18n::{tr, Lang};

/// Terminal session diagnostics for a single munition. Arrival is a
/// waypoint in the log, followed by the effect. A failed interception is
/// still a terminal event for the interceptor, never for the target.
pub fn shot_end(event: &Event) -> Option<(u32, String)> {
    match *event {
        Event::Lost { t, munition, why } => Some((munition, format!("tick {} m{munition} lost: {why:?}", t.0))),
        Event::Effect { t, munition, target, miss, outcome, .. } =>
            Some((munition, format!("tick {} m{munition} effect on unit {} miss {miss:.1} m: {outcome:?}", t.0, target.0))),
        Event::Intercept { t, munition, target, kill, .. } => {
            let verb = if kill { "intercepted" } else { "missed" };
            Some((munition, format!("tick {} m{munition} {verb} munition m{target}", t.0)))
        }
        _ => None,
    }
}

/// Registry 45.2: the munitions of another side that `viewer` knows of (aimed or locked at one of
/// its units, or engaged by one of its interceptors), and for every munition destroyed in flight,
/// the interceptor that destroyed it (the first). Empty sets in God's eye (`viewer = None`).
pub fn enemy_munitions(e: &Engine, viewer: Option<u8>) -> (std::collections::BTreeSet<u32>, BTreeMap<u32, u32>) {
    let mut threats = std::collections::BTreeSet::new();
    let mut killer = BTreeMap::new();
    let Some(v) = viewer else { return (threats, killer) };
    let log = e.engagements();
    let side_of = |id: UnitId| e.unit(id).map(|u| u.side);
    let mine = |id: UnitId| side_of(id) == Some(v);
    let shooters: BTreeMap<u32, UnitId> = log.iter().filter_map(|ev| match ev { Event::Launch { munition, shooter, .. } => Some((*munition, *shooter)), _ => None }).collect();
    let pics: BTreeMap<u8, storm_core::engine::sense::Picture> = log.iter().filter_map(|ev| match ev {
        Event::Launch { shooter, aim: Aim::Contact(_), .. } if !mine(*shooter) => side_of(*shooter), _ => None,
    }).collect::<std::collections::BTreeSet<u8>>().into_iter().map(|sd| (sd, e.picture(sd))).collect();
    for ev in log {
        match ev {
            Event::Launch { munition, shooter, aim, .. } if !mine(*shooter) => {
                let at = match aim {
                    Aim::Unit(id) => Some(*id),
                    Aim::Contact(c) => side_of(*shooter).and_then(|sd| pics.get(&sd)).and_then(|p| p.tracks.get(c)).map(|tr| tr.src),
                    _ => None,
                };
                if at.is_some_and(mine) { threats.insert(*munition); }
            }
            Event::Launch { shooter, aim: Aim::Munition(m), .. } if mine(*shooter) => { threats.insert(*m); }
            Event::Lock { munition, target, .. } if mine(*target) && shooters.get(munition).is_some_and(|s| !mine(*s)) => { threats.insert(*munition); }
            Event::Intercept { munition, target, kill, .. } => {
                if shooters.get(munition).is_some_and(|s| mine(*s)) { threats.insert(*target); }
                if *kill { killer.entry(*target).or_insert(*munition); }
            }
            _ => {}
        }
    }
    (threats, killer)
}

/// Warning ahead of an adverse satellite pass (s), lot P11.3.
pub const SPACE_LEAD_S: f64 = 600.0;

/// One line of the log.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Line {
    /// Registry 26.42: the unit the line is about (the viewer's own first), selected by a click on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<u32>,
    pub tick: u64, pub text: String, pub own: bool, pub kind: &'static str,
    /// Point 51.10: the same key on the launch and the miss lines of the gun bursts of one shooter,
    /// weapon and aim, so that the interface folds a run of them into one line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub burst: Option<String>,
}

/// The engagement log seen by `viewer`, oldest first (at most `max` lines, the latest).
pub fn lines(e: &Engine, names: &BTreeMap<u32, String>, platform_name: &dyn Fn(u32) -> String, viewer: Option<u8>, max: usize, lang: Lang) -> Vec<Line> {
    lines_over(e, names, platform_name, viewer, None, max, lang)
}

/// Same, the adverse passes announced over the region `region` of the Space window (registry
/// 54.5, by name; `space_view::alert_passes`), over the theatre's reference point without one.
pub fn lines_over(e: &Engine, names: &BTreeMap<u32, String>, platform_name: &dyn Fn(u32) -> String, viewer: Option<u8>, region: Option<&str>, max: usize, lang: Lang) -> Vec<Line> {
    let t = |k: &str, a: &[&str]| tr(lang, k, a);
    let log = e.engagements();
    // Munition → (shooter, weapon), from the launches.
    let mut launched: BTreeMap<u32, (UnitId, u32)> = BTreeMap::new();
    for ev in log { if let Event::Launch { munition, shooter, weapon, .. } = ev { launched.insert(*munition, (*shooter, *weapon)); } }
    // Munition → (shooter, weapon, aim), for the folding key of gun bursts (point 51.10).
    let aims: BTreeMap<u32, (UnitId, u32, Aim)> = log.iter().filter_map(|ev| match ev {
        Event::Launch { munition, shooter, weapon, aim, .. } => Some((*munition, (*shooter, *weapon, *aim))), _ => None }).collect();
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
        match pic.as_ref().and_then(|p| p.track_of(id)) { Some(tr) => t("log.contact", &[&tr.contact.to_string()]), None => t("log.a_target", &[]) }
    };
    let weapon = |w: u32| e.weapon_model(w).map(|m| m.name.clone()).unwrap_or_else(|| "?".into());
    let munition_of = |m: u32| launched.get(&m).copied();
    let aim_text = |a: &Aim| match a {
        Aim::Contact(c) => t("log.the_contact", &[&c.to_string()]),
        Aim::Unit(id) => unit_name(*id),
        Aim::Point { .. } => t("log.a_point", &[]),
        Aim::Area { radius, .. } => t("log.an_area", &[&format!("{:.1}", radius / 1000.0)]),
        Aim::Munition(_) => t("log.incoming_munition", &[]),
    };
    let (threats, killer) = enemy_munitions(e, viewer);
    let mut out = Vec::new();
    // Units whose end the damage model reports itself (`Sunk`): no second loss line for them.
    let sunk: std::collections::BTreeSet<UnitId> = log.iter().filter_map(|ev| if let Event::Sunk { unit, .. } = ev { Some(*unit) } else { None }).collect();
    // A unit killed outright by a hit (an aircraft by a missile, a vehicle by a burst or a shell)
    // gets a loss line too, the player's own pinned at the top of the log (it had none: the
    // « losses » filter missed the tanks lost in direct fire).
    let mut lost: Vec<(Tick, UnitId)> = Vec::new();
    for ev in log {
        let (at, own, kind, text): (Tick, bool, &'static str, String) = match ev {
            Event::Launch { t: at, shooter, weapon: w, aim, .. } => {
                if !mine(*shooter) { continue; }
                (*at, true, "tir", t("log.launch", &[&unit_name(*shooter), &weapon(*w), &aim_text(aim)]))
            }
            Event::Effect { t: at, munition, target, miss, outcome, pok, hits } => {
                let by = munition_of(*munition);
                let ours = by.is_some_and(|(s, _)| mine(s));
                if !ours && !mine(*target) { continue; }
                let w = by.map(|(_, w)| weapon(w)).unwrap_or_default();
                let what = match outcome {
                    Outcome::Killed => t("log.killed", &[]),
                    Outcome::Damaged => t("log.damaged_aborted", &[]),
                    Outcome::Impact => if *hits > 1 { t("log.hits", &[&hits.to_string()]) } else { t("log.hit", &[]) },
                    // Point 3.18 (Test 1 Naval, 02/12/2026): a miss says so, and why a round had no
                    // effect; a gun burst with no round on target is not a "pass at 0 m".
                    Outcome::Unharmed => match by.and_then(|(_, w)| e.weapon_model(w)).map(|m| (m.kind, m.rounds)) {
                        Some((WeaponKind::Gun, 0 | 1)) => t("log.missed", &[]),
                        Some((WeaponKind::Gun, r)) => t("log.gun_missed", &[&r.max(1).to_string()]),
                        Some((WeaponKind::Missile | WeaponKind::Bomb | WeaponKind::Rocket | WeaponKind::Torpedo | WeaponKind::Indirect | WeaponKind::Contact, _)) | None => t("log.missed", &[]),
                        Some(_) => t("log.no_model", &[]),
                    },
                };
                let gun = by.and_then(|(_, w)| e.weapon_model(w)).is_some_and(|m| m.kind == WeaponKind::Gun);
                let how = match pok {
                    Some(p) => t("log.pok", &[&format!("{:.0}", p * 100.0)]),
                    None if gun => String::new(),
                    None => t("log.pass", &[&format!("{miss:.0}")]),
                };
                if *outcome == Outcome::Killed { lost.push((*at, *target)); }
                (*at, ours || mine(*target), if *outcome == Outcome::Unharmed { "rate" } else { "touche" }, t("log.effect", &[&w, &unit_name(*target), &what, &how]))
            }
            Event::Lost { t: at, munition, why } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                if !mine(s) {
                    // Registry 45.2: a munition of another side the viewer knew of. Shot down by one
                    // of the viewer's interceptors, the Intercept line tells it already.
                    if !threats.contains(munition) { continue; }
                    let by = if *why == Loss::Intercepted { killer.get(munition).and_then(|m| munition_of(*m)) } else { None };
                    match by {
                        Some((is, _)) if mine(is) => continue,
                        Some((is, iw)) => (*at, false, "touche", t("log.enemy_intercepted", &[&weapon(w), &weapon(iw), &unit_name(is)])),
                        None => (*at, false, "perdu", t("log.enemy_lost", &[&weapon(w)])),
                    }
                } else if *why == Loss::Intercepted {
                    (*at, true, "perdu", t("log.shot_down", &[&weapon(w), &unit_name(s)]))
                } else {
                    let why = match why { Loss::Missed => "log.loss.missed", Loss::OutOfRange => "log.loss.out_of_range", Loss::Spent => "log.loss.spent",
                        Loss::Crashed => "log.loss.crashed", Loss::Decoyed => "log.loss.decoyed", Loss::Intercepted => "log.loss.intercepted", Loss::TargetGone => "log.loss.target_gone" };
                    (*at, true, "perdu", t("log.lost", &[&weapon(w), &unit_name(s), &t(why, &[])]))
                }
            }
            Event::Intercept { t: at, munition, target, miss, kill } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                if !mine(s) { continue; }
                let tw = munition_of(*target).map(|(_, x)| weapon(x)).unwrap_or_else(|| t("log.a_munition", &[]));
                (*at, true, if *kill { "touche" } else { "rate" },
                 t(if *kill { "log.intercept_kill" } else { "log.intercept_miss" }, &[&weapon(w), &unit_name(s), &tw, &format!("{miss:.0}")]))
            }
            Event::Decoy { t: at, unit, kind, .. } => {
                if !mine(*unit) { continue; }
                let k = match kind { DecoyKind::Chaff => "log.decoy.chaff", DecoyKind::Flare => "log.decoy.flare", DecoyKind::Towed => "log.decoy.towed", DecoyKind::Acoustic => "log.decoy.acoustic" };
                (*at, true, "leurre", t("log.decoy", &[&unit_name(*unit), &t(k, &[])]))
            }
            Event::Seduced { t: at, munition, .. } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                (*at, mine(s), "leurre", t("log.seduced", &[&weapon(w), &unit_name(s)]))
            }
            Event::SystemHit { t: at, unit, system, destroyed } => {
                if !mine(*unit) { continue; }
                let sys = system_name(e, *unit, *system, lang);
                (*at, true, "avarie", t(if *destroyed { "log.system_destroyed" } else { "log.system_down" }, &[&unit_name(*unit), &sys]))
            }
            Event::Sunk { t: at, unit } => {
                let naval = e.unit(*unit).is_some_and(|u| matches!(u.motion, storm_core::engine::Motion::Sea(_)));
                let own = mine(*unit);
                if !own && viewer.is_some() && pic.as_ref().and_then(|p| p.track_of(*unit)).is_none() { continue; }
                (*at, own, "perte", t(if naval { "log.sunk" } else { "log.destroyed" }, &[&unit_name(*unit)]))
            }
            Event::Rammed { t: at, unit, target } => {
                let own = mine(*unit);
                if !own && !mine(*target) { continue; }
                (*at, own, "touche", t("log.rammed", &[&unit_name(*unit), &unit_name(*target)]))
            }
            Event::OutOfAction { t: at, unit, until } => {
                let own = mine(*unit);
                if !own && viewer.is_some() && pic.as_ref().and_then(|p| p.track_of(*unit)).is_none() { continue; }
                let mins = (until.0.saturating_sub(at.0) as f64 * storm_core::time::TICK_S / 60.0).round() as u64;
                let delay = if mins >= 60 && mins.is_multiple_of(60) { format!("{} h", mins / 60) } else { format!("{mins} min") };
                (*at, own, "avarie", t("log.out_of_action", &[&unit_name(*unit), &delay]))
            }
            Event::BackInAction { t: at, unit } => {
                if !mine(*unit) { continue; }
                (*at, true, "avarie", t("log.back_in_action", &[&unit_name(*unit)]))
            }
            Event::OutOfEnvelope { t: at, unit, aim, weapon: w, dist, min, max } => {
                if !mine(*unit) { continue; }
                let km = |m: f64| format!("{:.1}", m / 1000.0);
                let text = if dist < min { t("log.under_min_range", &[&unit_name(*unit), &weapon(*w), &aim_text(aim), &km(*dist), &km(*min)]) }
                    else { t("log.beyond_range", &[&unit_name(*unit), &weapon(*w), &aim_text(aim), &km(*dist), &km(*max)]) };
                (*at, true, "refus", text)
            }
            Event::Refused { t: at, unit, aim } => {
                if !mine(*unit) { continue; }
                (*at, true, "refus", t("log.refused", &[&unit_name(*unit), &aim_text(aim)]))
            }
            Event::Lock { t: at, munition, target } => {
                let Some((s, w)) = munition_of(*munition) else { continue };
                if !mine(s) { continue; }
                (*at, true, "guidage", t("log.lock", &[&weapon(w), &unit_name(s), &unit_name(*target)]))
            }
            Event::DirectShot { t: at, shooter, target, model, round, p_hit, .. } => {
                if !mine(*shooter) { continue; }
                let w = e.direct_model(*model).map(|m| m.name.clone()).unwrap_or_default();
                (*at, true, "tir", t("log.direct_shot", &[&unit_name(*shooter), &w, &t(round_key(*round), &[]), &unit_name(*target), &format!("{:.0}", p_hit * 100.0)]))
            }
            Event::Blast { t: at, munition, target, miss, effect } => {
                let by = munition_of(*munition);
                let ours = by.is_some_and(|(s, _)| mine(s));
                if !ours && !mine(*target) { continue; }
                if *effect == Effect::None && !mine(*target) { continue; }
                let w = by.map(|(_, w)| weapon(w)).unwrap_or_default();
                let eff = match effect { Effect::None => "log.no_effect", Effect::Damaged => "log.damaged", Effect::Killed => "log.killed", Effect::Exploded => "log.cookoff" };
                if matches!(effect, Effect::Killed | Effect::Exploded) { lost.push((*at, *target)); }
                (*at, ours || mine(*target), if *effect == Effect::None { "rate" } else { "touche" }, t("log.blast", &[&w, &unit_name(*target), &t(eff, &[]), &format!("{miss:.0}")]))
            }
            Event::DirectResult { t: at, shot, shooter, target, result } => {
                let ours = mine(*shooter);
                if !ours && !mine(*target) { continue; }
                let w = direct(*shot);
                let (kind, what) = match result {
                    HitResult::Miss => ("rate", t("log.loss.missed", &[])),
                    HitResult::Lost => ("rate", t("log.guidance_lost", &[])),
                    HitResult::Intercepted => ("rate", t("log.aps", &[])),
                    HitResult::Hit { face, pen, armour, era, effect } => {
                        if matches!(effect, Effect::Killed | Effect::Exploded) { lost.push((*at, *target)); }
                        let eff = match effect { Effect::None => "log.no_penetration", Effect::Damaged => "log.damaged", Effect::Killed => "log.killed", Effect::Exploded => "log.cookoff" };
                        let face = t(face_key(*face), &[]);
                        let face = if *era { t("log.with_era", &[&face]) } else { face };
                        ("touche", t("log.penetration", &[&t(eff, &[]), &face, &format!("{:.0}", pen * 1e3), &format!("{:.0}", armour * 1e3)]))
                    }
                };
                (*at, ours || mine(*target), kind, t("log.direct_result", &[&w, &unit_name(*shooter), &unit_name(*target), &what]))
            }
            // Lot M11-M12: mines and replenishment.
            Event::MineLaid { t: at, unit, .. } => {
                if !mine(*unit) { continue; }
                (*at, true, "mines", t("log.mine_laid", &[&unit_name(*unit)]))
            }
            Event::MineFired { t: at, target, miss, .. } => {
                let own = mine(*target);
                if !own && viewer.is_some() && pic.as_ref().and_then(|p| p.track_of(*target)).is_none() { continue; }
                (*at, own, "touche", t("log.mine_fired", &[&unit_name(*target), &format!("{miss:.0}")]))
            }
            Event::MineCleared { t: at, unit, .. } => {
                if !mine(*unit) { continue; }
                (*at, true, "mines", t("log.mine_cleared", &[&unit_name(*unit)]))
            }
            // Point 24.38: a mine imaged by a side-scan sonar.
            Event::MineDetected { t: at, unit, .. } => {
                if !mine(*unit) { continue; }
                (*at, true, "mines", t("log.mine_detected", &[&unit_name(*unit)]))
            }
            Event::Replenished { t: at, unit, tanker, kg } => {
                if !mine(*unit) { continue; }
                (*at, true, "logistique", t("log.replenished", &[&unit_name(*unit), &format!("{:.0}", kg / 1000.0), &unit_name(*tanker)]))
            }
            // Registry 26.18: munitions received at sea.
            Event::Rearmed { t: at, unit, tanker, weapon: w, rounds } => {
                if !mine(*unit) { continue; }
                (*at, true, "logistique", t("log.rearmed", &[&unit_name(*unit), &rounds.to_string(), &weapon(*w), &unit_name(*tanker)]))
            }
            // Lot M30a: the burst point of a mine is told by `MineFired`.
            // Lot P12.7: `Aimed` is bookkeeping of the escalation check, told by its `Launch`.
            // Lot P20: transport of units, told for the viewer's passengers and carriers.
            Event::Carry { t: at, unit, carrier, what } => {
                if !mine(*unit) && !mine(*carrier) { continue; }
                use storm_core::engine::transport::CarryEvent as C;
                let key = match what {
                    C::Embarked => "log.carry_embarked", C::Disembarked => "log.carry_disembarked", C::Dropped => "log.carry_dropped",
                    C::Lost => "log.carry_lost", C::Escaped => "log.carry_escaped", C::NoGround => "log.carry_no_ground",
                };
                (*at, true, "logistique", t(key, &[&unit_name(*unit), &unit_name(*carrier)]))
            }
            Event::Fpv { t: at, unit, target, success } => {
                let own = mine(*unit);
                if !(own || *success && mine(*target)) { continue; }
                let (kind, key) = if *success { ("touche", "log.fpv_hit") } else { ("rate", "log.fpv_miss") };
                (*at, own, kind, t(key, &[&unit_name(*unit), &unit_name(*target)]))
            }
            Event::FpvGone { t: at, unit } => {
                if !mine(*unit) { continue; }
                (*at, true, "refus", t("log.fpv_gone", &[&unit_name(*unit)]))
            }
            Event::Arrival { .. } | Event::LockLost { .. } | Event::MineBurst { .. } | Event::Aimed { .. } => continue,
        };
        // Registry 26.42: the unit the line is about, among the viewer's own (any in Ares mode).
        let unit = { let us = involved(ev, &munition_of); us.into_iter().find(|u| mine(*u)).map(|u| u.0) };
        let burst = burst_key(ev, &aims, &|w| e.weapon_model(w).is_some_and(|m| m.kind == WeaponKind::Gun));
        out.push(Line { burst, unit, tick: at.0, text, own, kind });
    }
    let mut seen = sunk.clone();
    for (at, unit) in lost {
        if !seen.insert(unit) { continue; }
        out.push(Line { burst: None, unit: Some(unit.0), tick: at.0, text: t("log.destroyed", &[&unit_name(unit)]), own: mine(unit), kind: "perte" });
    }
    // Lot P10.98: loads, deliveries and losses of the transport aircraft.
    for sh in &e.logistics().journal {
        if !mine(sh.unit) { continue; }
        use storm_core::engine::logistics::ShipmentKind as K;
        let (kind, key) = match sh.what { K::Loaded => ("logistique", "log.cargo_loaded"), K::Delivered => ("logistique", "log.cargo_delivered"), K::Lost => ("perte", "log.cargo_lost") };
        out.push(Line { burst: None, unit: Some(sh.unit.0), tick: sh.tick.0, text: t(key, &[&unit_name(sh.unit), &sh.rounds.to_string(), &sh.base]), own: true, kind });
    }
    // Registry 27.7a: operator links of the viewer's drones (lost, return, resumed).
    {
        use storm_core::engine::linkloss::{LinkEventKind as L, HOLD_S};
        let mins = format!("{:.0}", HOLD_S / 60.0);
        for ev in e.link_loss().events.iter().filter(|ev| viewer.is_none_or(|v| ev.side == v)) {
            let key = match ev.kind { L::Lost => "log.link_lost", L::Returning => "log.link_returning", L::Resumed => "log.link_resumed", L::Home => "log.link_home", L::Restored => "log.link_restored", L::FiberLimit => "log.fiber_limit" };
            // Registry 27.7b: the fibre length (km) for a drone stopped at the end of its fibre.
            let arg = if ev.kind == L::FiberLimit { format!("{:.1}", e.fiber_length(ev.unit).unwrap_or(0.0) / 1000.0) } else { mins.clone() };
            out.push(Line { burst: None, unit: Some(ev.unit.0), tick: ev.tick.0, text: t(key, &[&unit_name(ev.unit), &arg]), own: true, kind: "auto" });
        }
    }
    // Lot P11.3: adverse intelligence satellites over the theatre, ten minutes ahead of each
    // pass the viewer can foresee (the public catalogue and nothing else); the arbiter sees both.
    // Registry 54.5: over the region chosen in the Space window, if any.
    if e.space_enabled() {
        let sp = e.space();
        let (start, now) = (e.start(), e.now_unix());
        let hm = |u: f64| { let s = u.rem_euclid(86_400.0); format!("{:02}:{:02}", (s / 3600.0) as u32, ((s % 3600.0) / 60.0) as u32) };
        for p in crate::space_view::alert_passes(e, viewer, region) {
            let sat = &sp.sats[p.sat as usize];
            let Some(side) = sat.side else { continue };
            if sat.family() != "isr" || viewer == Some(side) { continue; }
            let at = (p.aos - SPACE_LEAD_S).max(start);
            if at > now { continue; }
            let tick = ((at - start) / storm_core::time::TICK_S).round() as u64;
            let cat = t(&format!("space.cat.{}", sat.category), &[]);
            let key = if viewer.is_none() { if side == 0 { "log.space_pass_blue" } else { "log.space_pass_red" } } else { "log.space_pass" };
            out.push(Line { burst: None, unit: None, tick, text: t(key, &[&sat.name, &cat, &hm(p.aos), &hm(p.los), &format!("{:.0}", p.max_elev / storm_core::math::DEG)]), own: true, kind: "espace" });
        }
        // Lot P11.4: products received, shots lost to the clouds, requests refused or run out.
        use storm_core::engine::intel::{Outcome as Io, ReqState, Sensor, REQUEST_LIFE_S};
        let tick_of = |u: f64| ((u - start).max(0.0) / storm_core::time::TICK_S).round() as u64;
        for p in e.space_products(viewer) {
            if p.ready > now { continue; }
            let sat = &sp.sats[p.sat as usize].name;
            let n = p.objects.len().to_string();
            let text = match (p.sensor, p.outcome) {
                (Sensor::Sigint, _) => t("log.intel_sigint", &[sat, &n]),
                (Sensor::Ocean, _) => t("log.intel_ocean", &[sat, &n]),
                (_, Io::Clouds) => t("log.intel_clouds", &[sat, &(p.request.unwrap_or(0) & 0x00ff_ffff).to_string()]),
                // Lot P11.8: a pass lost to a laser or to jamming, a product without ground station.
                (_, Io::Dazzled) => t("log.intel_dazzled", &[sat, &(p.request.unwrap_or(0) & 0x00ff_ffff).to_string()]),
                (_, Io::Jammed) => t("log.intel_jammed", &[sat, &(p.request.unwrap_or(0) & 0x00ff_ffff).to_string()]),
                (_, Io::NoStation) => t("log.intel_nostation", &[sat, &(p.request.unwrap_or(0) & 0x00ff_ffff).to_string()]),
                _ => t("log.intel_ready", &[&p.id.to_string(), sat, &n]),
            };
            out.push(Line { burst: None, unit: None, tick: tick_of(p.ready), text, own: true, kind: "espace" });
        }
        // The shot itself, as soon as it is taken: the product follows after its delay.
        for p in e.space_intel().products.iter().filter(|p| p.request.is_some() && p.outcome == Io::Ok && p.shot <= now && p.ready > p.shot && viewer.is_none_or(|v| p.side == v)) {
            let sat = &sp.sats[p.sat as usize].name;
            out.push(Line { burst: None, unit: None, tick: tick_of(p.shot), text: t("log.intel_shot", &[sat, &(p.request.unwrap_or(0) & 0x00ff_ffff).to_string(), &p.id.to_string(), &hm(p.ready)]), own: true, kind: "espace" });
        }
        // Lot P11.5.g: navigation of the viewer's drones and ships (lost, regained, doubtful).
        {
            use storm_core::engine::gnss::GnssEventKind as G;
            for ev in e.gnss_jam().events.iter().filter(|ev| viewer.is_none_or(|v| ev.side == v)) {
                let key = match ev.kind { G::Lost => "log.gnss_lost", G::Regained => "log.gnss_regained", G::SpoofNoticed => "log.gnss_doubtful" };
                out.push(Line { burst: None, unit: None, tick: ev.tick.0, text: t(key, &[&unit_name(ev.unit)]), own: true, kind: "espace" });
            }
            // Lot P11.6.g: satellite links of the viewer's drones (lost, returning, regained).
            use storm_core::engine::satcom::SatEventKind as S;
            for ev in e.satcom_jam().events.iter().filter(|ev| viewer.is_none_or(|v| ev.side == v)) {
                let key = match ev.kind { S::Lost => "log.sat_lost", S::Returning => "log.sat_returning", S::Regained => "log.sat_regained", S::Abandoned => "log.sat_abandoned" };
                out.push(Line { burst: None, unit: None, tick: ev.tick.0, text: t(key, &[&unit_name(ev.unit)]), own: true, kind: "espace" });
            }
            // Lot P11.8: counter-space, seen by the shooter's side (and the arbiter); a destroyed
            // satellite is known to everyone.
            use storm_core::engine::counterspace::CsKind;
            for ev in e.counter_space().events.iter() {
                let sat = sp.sats.get(ev.sat as usize).map(|s| s.name.clone()).unwrap_or_default();
                let mine = viewer.is_none_or(|v| v == ev.side);
                let (key, show) = match ev.kind {
                    CsKind::Fired => ("log.cs_fired", mine),
                    CsKind::Destroyed => ("log.cs_destroyed", true),
                    CsKind::Missed => ("log.cs_missed", mine),
                    CsKind::Dazzled => ("log.cs_dazzled", mine),
                    CsKind::Jammed => ("log.cs_jammed", mine),
                };
                if show { out.push(Line { burst: None, unit: None, tick: ev.tick.0, text: t(key, &[&sat, &unit_name(ev.unit)]), own: mine, kind: "espace" }); }
            }
            // Lot P11.7: early warnings of ballistic missile launches given to the viewer's side.
            for w in e.early_warning().warnings.iter().filter(|w| viewer.is_none_or(|v| w.side == v)) {
                let wpn = e.weapon_model(w.weapon).map(|m| m.name.clone()).unwrap_or_default();
                out.push(Line { burst: None, unit: None, tick: w.tick.0, text: t("log.ew_launch", &[&wpn, &format!("{:.0}", w.error / 1000.0), &w.contact.to_string()]), own: true, kind: "espace" });
            }
        }
        for r in e.space_intel().requests.iter().filter(|r| viewer.is_none_or(|v| r.side == v)) {
            let num = (r.id & 0x00ff_ffff).to_string();
            match r.state {
                ReqState::Refused => out.push(Line { burst: None, unit: None, tick: tick_of(r.created), text: t("log.intel_refused", &[&num]), own: true, kind: "espace" }),
                ReqState::Expired => out.push(Line { burst: None, unit: None, tick: tick_of(r.created + REQUEST_LIFE_S), text: t("log.intel_expired", &[&num]), own: true, kind: "espace" }),
                _ => {}
            }
        }
    }
    // Lot P12.1-P12.3: escalation, oversteps, decisions and gauges of the viewer's side; scenario
    // events for everyone.
    if e.geopolitics_enabled() {
        use storm_core::engine::geopol::{decision_key, level_key, GeoKind};
        let g = e.geopolitics();
        for ev in g.events.iter() {
            if ev.kind == GeoKind::Scenario {
                if let Some(se) = g.scenario_events.get(ev.level as usize) && !se.effect.message.is_empty() {
                    out.push(Line { burst: None, unit: None, tick: ev.tick.0, text: se.effect.message.clone(), own: true, kind: "geopolitique" });
                }
                continue;
            }
            if viewer.is_some_and(|v| ev.side != v) { continue; }
            let lv = t(level_key(ev.level), &[]);
            let text = match ev.kind {
                GeoKind::Requested => t("log.geo_requested", &[&lv]),
                GeoKind::Granted => t("log.geo_granted", &[&lv]),
                GeoKind::Refused => t("log.geo_refused", &[&lv]),
                GeoKind::Deescalated => t("log.geo_deescalated", &[&lv]),
                GeoKind::Overstep => t("log.geo_overstep", &[&lv]),
                GeoKind::Neutral => t("log.geo_neutral", &[]),
                GeoKind::Reciprocal => t("log.geo_reciprocal", &[&lv]),
                GeoKind::Decision => t("log.geo_decision", &[&t(decision_key(ev.level), &[])]),
                GeoKind::Defection => t("log.geo_defection", &[]),
                GeoKind::PoliticalDefeat => t("log.geo_political_defeat", &[]),
                GeoKind::Scenario => continue,
            };
            out.push(Line { burst: None, unit: None, tick: ev.tick.0, text, own: true, kind: "geopolitique" });
        }
        // Lot P12.4-P12.5: cyber operations of the viewer's side; intrusions it detected.
        use storm_core::engine::cyber::CyberEventKind as C;
        let cy = e.cyber();
        for ev in cy.events.iter() {
            let Some(op) = cy.ops.iter().find(|o| o.id == ev.op) else { continue };
            let what = [t(op.kind.key(), &[]), unit_name(op.target)];
            let args = [what[0].as_str(), what[1].as_str()];
            if viewer.is_none_or(|v| ev.side == v) {
                let key = match ev.kind { C::Started => "log.cyber_started", C::Succeeded => "log.cyber_succeeded", C::Failed => "log.cyber_failed",
                    C::Ended => "log.cyber_ended", C::Cancelled => "log.cyber_cancelled", C::Void => "log.cyber_void",
                    C::Detected => "log.cyber_detected_own", C::Attributed => "log.cyber_attributed_own" };
                out.push(Line { burst: None, unit: None, tick: ev.tick.0, text: t(key, &args), own: true, kind: "cyber" });
            }
            if viewer.is_some_and(|v| v == op.target_side) && ev.side != op.target_side {
                let key = match ev.kind { C::Detected => "log.cyber_intrusion", C::Attributed => "log.cyber_attributed", _ => continue };
                out.push(Line { burst: None, unit: None, tick: ev.tick.0, text: t(key, &args), own: true, kind: "cyber" });
            }
        }
    }
    out.sort_by_key(|l| l.tick);
    let n = out.len();
    if n > max { out.drain(..n - max); }
    out
}

/// Dictionary key of a round type.
pub fn round_key(r: Round) -> &'static str {
    match r { Round::He => "round.he", Round::Ap => "round.ap", Round::Heat => "round.heat", Round::Sabot => "round.sabot", Round::Missile => "round.missile" }
}

/// Dictionary key of a face of a vehicle.
pub fn face_key(f: u8) -> &'static str {
    ["face.hull_front", "face.hull_side", "face.hull_rear", "face.turret_front", "face.turret_side", "face.turret_rear", "face.roof"].get(f as usize).copied().unwrap_or("?")
}

/// Name of a damaged system.
pub fn system_name(e: &Engine, unit: UnitId, s: SysKind, lang: Lang) -> String {
    match s {
        SysKind::Sensor(i) => e.fits(unit).get(i as usize).and_then(|f| e.sensor_model(f.model)).map(|m| m.name.clone()).unwrap_or_else(|| tr(lang, "sys.sensor", &[])),
        SysKind::Launcher(j) => e.arsenal(unit).and_then(|a| a.launchers.get(j as usize)).and_then(|l| e.weapon_model(l.weapon))
            .map(|m| tr(lang, "sys.launcher_of", &[&m.name])).unwrap_or_else(|| tr(lang, "sys.launcher", &[])),
        SysKind::Propulsion => tr(lang, "sys.propulsion", &[]),
        SysKind::Command => tr(lang, "sys.command", &[]),
        SysKind::Power => tr(lang, "sys.power", &[]),
    }
}

/// Registry 26.42: the units an engagement event is about, in order (shooter, then target); a
/// munition stands for its shooter (`munition_of`).
/// Point 51.10: folding key of a gun burst line, its launch or its miss (an effect with no harm, a
/// failed interception): shooter, weapon and aim of the launch. None for every other line.
fn burst_key(ev: &Event, aims: &BTreeMap<u32, (UnitId, u32, Aim)>, gun: &dyn Fn(u32) -> bool) -> Option<String> {
    let munition = match *ev {
        Event::Launch { munition, .. } => munition,
        Event::Effect { munition, outcome: Outcome::Unharmed, .. } => munition,
        Event::Intercept { munition, kill: false, .. } => munition,
        _ => return None,
    };
    let &(shooter, weapon, aim) = aims.get(&munition)?;
    if !gun(weapon) { return None; }
    let aim = match aim {
        Aim::Contact(c) => format!("c{c}"),
        Aim::Unit(u) => format!("u{}", u.0),
        Aim::Munition(m) => format!("m{m}"),
        Aim::Point { lat, lon, .. } | Aim::Area { lat, lon, .. } => format!("p{lat:.5},{lon:.5}"),
    };
    Some(format!("{}|{weapon}|{aim}", shooter.0))
}

fn involved(ev: &Event, munition_of: &dyn Fn(u32) -> Option<(UnitId, u32)>) -> Vec<UnitId> {
    let by = |m: &u32| munition_of(*m).map(|x| x.0);
    match ev {
        Event::Launch { shooter, .. } => vec![*shooter],
        Event::Arrival { munition, target, .. } | Event::Effect { munition, target, .. } | Event::Blast { munition, target, .. } | Event::Lock { munition, target, .. } =>
            by(munition).into_iter().chain([*target]).collect(),
        Event::Lost { munition, .. } | Event::LockLost { munition, .. } | Event::Seduced { munition, .. } => by(munition).into_iter().collect(),
        Event::Intercept { munition, target, .. } => by(munition).into_iter().chain(by(target)).collect(),
        Event::DirectShot { shooter, target, .. } | Event::DirectResult { shooter, target, .. } => vec![*shooter, *target],
        Event::Fpv { unit, target, .. } | Event::Rammed { unit, target, .. } | Event::Aimed { shooter: unit, target, .. } => vec![*unit, *target],
        Event::Replenished { unit, tanker, .. } | Event::Rearmed { unit, tanker, .. } => vec![*unit, *tanker],
        Event::Carry { unit, carrier, .. } => if unit == carrier { vec![*unit] } else { vec![*unit, *carrier] },
        Event::MineFired { target, .. } | Event::MineBurst { target, .. } => vec![*target],
        Event::FpvGone { unit, .. } | Event::Decoy { unit, .. } | Event::SystemHit { unit, .. } | Event::Sunk { unit, .. } | Event::Refused { unit, .. } | Event::OutOfAction { unit, .. }
        | Event::BackInAction { unit, .. } | Event::MineLaid { unit, .. } | Event::MineCleared { unit, .. } | Event::MineDetected { unit, .. } | Event::OutOfEnvelope { unit, .. } => vec![*unit],
    }
}

/// Requirement F-132: the scenario events fired, oldest first, with their message to the player
/// in the language asked (shown to every side: the scenario speaks to the player).
pub fn event_lines(e: &Engine, lang: Lang) -> Vec<Line> { event_lines_named(e, lang, &|n: &str| n.to_string()) }

/// `event_lines` with the events' names put through `name` (the scenario's own translation of its
/// texts, lot ML1.5: the names are written in the scenario's language).
pub fn event_lines_named(e: &Engine, lang: Lang, name: &dyn Fn(&str) -> String) -> Vec<Line> {
    let s = e.scenario_events();
    s.log.iter().filter_map(|f| {
        let ev = s.events.get(f.event as usize)?;
        let msg = match lang { Lang::Fr => &ev.actions.message_fr, Lang::En => &ev.actions.message_en };
        let n = name(&ev.name);
        let text = if msg.is_empty() { tr(lang, "log.event_fired", &[&n]) } else { tr(lang, "log.event", &[&n, msg]) };
        Some(Line { burst: None, unit: None, tick: f.tick.0, text, own: true, kind: "event" })
    }).collect()
}

/// Requirement F-132: the event that started a mission (its name), when one did.
pub fn activated_by(e: &Engine, mission: u32) -> Option<String> {
    let s = e.scenario_events();
    s.events.iter().find(|ev| ev.fired.is_some() && ev.actions.activate.contains(&mission)).map(|ev| ev.name.clone())
}
