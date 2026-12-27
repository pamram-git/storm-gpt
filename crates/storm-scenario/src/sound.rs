//! Sound events of the interface (lot P21 bis, decisions of P of 24-25/12/2026).
//!
//! The interface plays a recorded sound for each significant event the player's side knows of
//! (all of them in Ares mode). This module reads the engine's own logs (engagements, missions,
//! strikes, land missions, drone links, navigation, space, geopolitics, cyber) and gives, after a
//! tick, the identifier of each sound event: `<domain>/<event>`, the path of its file in the
//! player's sound folder without the extension (`air/verrouillage-missile`).
//!
//! The events seen in the pictures of the world (new contacts, take-offs, munitions inbound,
//! losses of the player's units) are found by the interface itself (`ui/src/sound.js`); the
//! polled ones (missions ended, automatic stops, end of the simulation) by the map window. Nothing
//! here changes the engine: the sounds are not in the state, the fingerprints nor the replay.

use std::collections::BTreeMap;
use storm_core::engine::combat::{Effect, HitResult};
use storm_core::engine::weapons::{Event, Outcome, WeaponKind};
use storm_core::engine::{Engine, UnitId};
use storm_data::Domain;

use crate::log::SPACE_LEAD_S;

/// One sound event: engine tick and identifier of the sound.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SoundEvent { pub tick: u64, pub id: &'static str }

/// Sound of the loss of a unit of the player, by domain.
pub fn own_loss(d: Domain) -> Option<&'static str> {
    match d {
        Domain::Air => Some("air/avion-abattu"),
        Domain::Surface => Some("mer/navire-coule"),
        Domain::Subsurface => Some("sous-marin/sous-marin-touche"),
        Domain::Ground => Some("terre/vehicule-detruit"),
        Domain::Facility => None,
    }
}

/// Sound of an enemy unit destroyed by the player's side (confirmed), by domain. A ship of the
/// enemy sunk has none (decision of P).
fn enemy_kill(d: Domain) -> Option<&'static str> {
    match d {
        Domain::Air => Some("air/avion-ennemi-abattu"),
        Domain::Subsurface => Some("sous-marin/sous-marin-ennemi-coule"),
        Domain::Ground => Some("terre/vehicule-ennemi-detruit"),
        Domain::Surface | Domain::Facility => None,
    }
}

/// Sound of a hit taken by a unit of the player that survives it, by domain.
fn own_hit(d: Domain) -> Option<&'static str> {
    match d {
        Domain::Surface => Some("mer/navire-touche"),
        Domain::Ground => Some("terre/feu-direct"),
        _ => None,
    }
}

/// The sound events of `viewer` (all sides when `None`) after the tick `since`, oldest first.
/// The losses of the viewer's units are left to the pictures of the world (one sound per unit,
/// with its domain), except those of units carried aboard another.
pub fn events(e: &Engine, domain_of: &dyn Fn(UnitId) -> Option<Domain>, viewer: Option<u8>, since: u64) -> Vec<SoundEvent> {
    events_over(e, domain_of, viewer, None, since)
}

/// Same, the adverse passes alerted over the region `region` of the Space window (registry 54.5,
/// by name; `space_view::alert_passes`), over the theatre's reference point without one.
pub fn events_over(e: &Engine, domain_of: &dyn Fn(UnitId) -> Option<Domain>, viewer: Option<u8>, region: Option<&str>, since: u64) -> Vec<SoundEvent> {
    let side_of = |id: UnitId| e.unit(id).map(|u| u.side);
    let mine = |id: UnitId| viewer.is_none_or(|v| side_of(id) == Some(v));
    let pic = viewer.map(|v| e.picture(v));
    let seen = |id: UnitId| viewer.is_none() || mine(id) || pic.as_ref().and_then(|p| p.track_of(id)).is_some();
    let log = e.engagements();
    let mut launched: BTreeMap<u32, (UnitId, u32)> = BTreeMap::new();
    for ev in log { if let Event::Launch { munition, shooter, weapon, .. } = ev { launched.insert(*munition, (*shooter, *weapon)); } }
    let shooter = |m: u32| launched.get(&m).map(|x| x.0);
    let (threats, killer) = crate::log::enemy_munitions(e, viewer);
    let mut out: Vec<SoundEvent> = Vec::new();
    fn add(out: &mut Vec<SoundEvent>, since: u64, tick: u64, id: Option<&'static str>) { if let Some(id) = id && tick > since { out.push(SoundEvent { tick, id }); } }
    macro_rules! push { ($tick:expr, $id:expr) => { add(&mut out, since, $tick, $id) }; }
    // A unit killed by the viewer's side, once (an outright kill may be followed by `Sunk`).
    let mut killed: std::collections::BTreeSet<UnitId> = std::collections::BTreeSet::new();
    macro_rules! kill { ($tick:expr, $by_us:expr, $target:expr) => {
        if $by_us && !mine($target) && seen($target) && killed.insert($target) { push!($tick, domain_of($target).and_then(enemy_kill)); }
    }; }
    for ev in log {
        match ev {
            Event::Launch { t, shooter: s, weapon, .. } => {
                if mine(*s) && e.weapon_model(*weapon).is_some_and(|m| m.kind == WeaponKind::Torpedo) { push!(t.0, Some("sous-marin/torpille-lancee")); }
            }
            Event::Lock { t, munition, target } => {
                if mine(*target) && shooter(*munition).is_some_and(|s| !mine(s)) && domain_of(*target) == Some(Domain::Air) { push!(t.0, Some("air/verrouillage-missile")); }
            }
            Event::Effect { t, munition, target, outcome, .. } => {
                let by_us = shooter(*munition).is_some_and(mine);
                match outcome {
                    Outcome::Killed => kill!(t.0, by_us, *target),
                    Outcome::Damaged | Outcome::Impact if mine(*target) && !by_us => push!(t.0, domain_of(*target).and_then(own_hit)),
                    _ => {}
                }
            }
            Event::Blast { t, munition, target, effect, .. } => {
                let by_us = shooter(*munition).is_some_and(mine);
                match effect {
                    Effect::Killed | Effect::Exploded => kill!(t.0, by_us, *target),
                    Effect::Damaged if mine(*target) && !by_us => push!(t.0, domain_of(*target).and_then(own_hit)),
                    _ => {}
                }
            }
            Event::DirectResult { t, shooter: s, target, result, .. } => {
                if let HitResult::Hit { effect, .. } = result {
                    match effect {
                        Effect::Killed | Effect::Exploded => kill!(t.0, mine(*s), *target),
                        _ if mine(*target) && !mine(*s) => push!(t.0, domain_of(*target).and_then(own_hit)),
                        _ => {}
                    }
                } else if mine(*target) && !mine(*s) {
                    push!(t.0, domain_of(*target).and_then(own_hit));
                }
            }
            Event::Sunk { t, unit } => {
                // Who sank it is not told: a sunk enemy submarine the side follows counts as its kill.
                if !mine(*unit) && seen(*unit) && domain_of(*unit) == Some(Domain::Subsurface) && killed.insert(*unit) { push!(t.0, Some("sous-marin/sous-marin-ennemi-coule")); }
            }
            Event::Intercept { t, munition, target, kill: true, .. } => {
                // Registry 45.2: also a munition aimed at the viewer's units shot down by another
                // side's interceptor (same sound); once per munition.
                let ours = shooter(*munition).is_some_and(mine);
                let for_us = !ours && threats.contains(target) && killer.get(target) == Some(munition);
                if ours || for_us { push!(t.0, Some("mer/missile-intercepte")); }
            }
            Event::SystemHit { t, unit, destroyed, .. } => {
                if !mine(*unit) { continue; }
                match domain_of(*unit) {
                    Some(Domain::Surface | Domain::Subsurface) => push!(t.0, Some("mer/incendie-voie-eau")),
                    Some(Domain::Ground) if *destroyed => push!(t.0, Some("terre/immobilise")),
                    _ => {}
                }
            }
            Event::MineFired { t, target, .. } => { if mine(*target) { push!(t.0, Some("mer/mine-explosion")); } }
            Event::MineDetected { t, unit, .. } => { if mine(*unit) { push!(t.0, Some("mer/mine-detectee")); } }
            Event::OutOfEnvelope { t, unit, .. } => { if mine(*unit) { push!(t.0, Some("munitions/tir-impossible")); } }
            Event::Carry { t, unit, carrier, what } => {
                if !mine(*unit) && !mine(*carrier) { continue; }
                use storm_core::engine::transport::CarryEvent as C;
                push!(t.0, Some(match what {
                    C::Embarked | C::Disembarked => "mer/embarquement",
                    C::NoGround => "mer/debarquement-impossible",
                    C::Lost => "mer/unites-perdues",
                    C::Dropped => "air/parachutage",
                    C::Escaped => continue,
                }));
            }
            _ => {}
        }
    }
    // Missions of the viewer: strikes off and late, screens falling back, convoys and objectives.
    let ms = e.missions();
    let ours = |m: u32| ms.get(&m).is_some_and(|m| viewer.is_none_or(|v| m.side == v));
    {
        use storm_core::engine::strikes::StrikeEventKind as K;
        for ev in e.strike_events().iter().filter(|ev| ours(ev.mission)) {
            match ev.kind {
                K::Launched { .. } => push!(ev.tick.0, Some("air/frappe-partie")),
                K::Late { .. } => push!(ev.tick.0, Some("air/frappe-en-retard")),
                _ => {}
            }
        }
    }
    {
        use storm_core::engine::landmis::LandEventKind as K;
        for ev in e.land_events().iter().filter(|ev| ours(ev.mission)) {
            if let K::FellBack { .. } = ev.kind { push!(ev.tick.0, Some("terre/repli-couverture")); }
        }
    }
    {
        use storm_core::engine::missions::MissionEventKind as K;
        for ev in e.mission_events().iter().filter(|ev| ours(ev.mission)) {
            match ev.kind {
                K::ConvoyEnded { arrived: 0, .. } => push!(ev.tick.0, Some("mer/convoi-perdu")),
                K::ObjectiveEnded { achieved, .. } => push!(ev.tick.0, Some(if achieved { "missions/objectif-atteint" } else { "missions/objectif-echoue" })),
                _ => {}
            }
        }
    }
    // Operator links of the drones, navigation.
    {
        use storm_core::engine::linkloss::LinkEventKind as L;
        for ev in e.link_loss().events.iter().filter(|ev| viewer.is_none_or(|v| ev.side == v)) {
            if matches!(ev.kind, L::Lost) { push!(ev.tick.0, Some("air/liaison-drone-perdue")); }
        }
    }
    {
        use storm_core::engine::gnss::GnssEventKind as G;
        for ev in e.gnss_jam().events.iter().filter(|ev| viewer.is_none_or(|v| ev.side == v)) {
            match ev.kind {
                G::Lost => push!(ev.tick.0, Some("ge-cyber/gnss-perdu")),
                G::SpoofNoticed => push!(ev.tick.0, Some("ge-cyber/leurrage-gnss")),
                G::Regained => {}
            }
        }
    }
    // Space: adverse passes ten minutes ahead, products received, counter-space, early warning.
    if e.space_enabled() {
        let sp = e.space();
        let (start, now) = (e.start(), e.now_unix());
        let tick_of = |u: f64| ((u - start).max(0.0) / storm_core::time::TICK_S).round() as u64;
        for p in crate::space_view::alert_passes(e, viewer, region) {
            let sat = &sp.sats[p.sat as usize];
            let Some(side) = sat.side else { continue };
            if sat.family() != "isr" || viewer == Some(side) { continue; }
            let at = (p.aos - SPACE_LEAD_S).max(start);
            if at <= now { push!(tick_of(at), Some("espace/satellite-ennemi")); }
        }
        use storm_core::engine::intel::{Outcome as Io, Sensor};
        for p in e.space_products(viewer) {
            if p.ready > now || p.outcome != Io::Ok || matches!(p.sensor, Sensor::Sigint | Sensor::Ocean) { continue; }
            push!(tick_of(p.ready), Some("espace/imagerie-recue"));
        }
        use storm_core::engine::counterspace::CsKind;
        for ev in e.counter_space().events.iter() {
            let mine = viewer.is_none_or(|v| v == ev.side);
            if (matches!(ev.kind, CsKind::Fired) && mine) || matches!(ev.kind, CsKind::Destroyed) { push!(ev.tick.0, Some("espace/antisatellite")); }
        }
        for w in e.early_warning().warnings.iter().filter(|w| viewer.is_none_or(|v| w.side == v)) {
            push!(w.tick.0, Some("espace/tir-balistique"));
        }
    }
    // Geopolitics and cyber of the viewer's side.
    if e.geopolitics_enabled() {
        use storm_core::engine::geopol::GeoKind;
        for ev in e.geopolitics().events.iter() {
            let own = viewer.is_none_or(|v| ev.side == v);
            let id = match ev.kind {
                GeoKind::Granted if !own => Some("geopolitique/adversaire-franchit"),
                GeoKind::Overstep if own => Some("geopolitique/depassement"),
                GeoKind::Defection if own => Some("geopolitique/allies-cessez-le-feu"),
                GeoKind::PoliticalDefeat if own => Some("systeme/defaite"),
                _ => None,
            };
            push!(ev.tick.0, id);
        }
        use storm_core::engine::cyber::CyberEventKind as C;
        let cy = e.cyber();
        for ev in cy.events.iter() {
            let Some(op) = cy.ops.iter().find(|o| o.id == ev.op) else { continue };
            if viewer.is_none_or(|v| ev.side == v) && matches!(ev.kind, C::Succeeded | C::Failed) { push!(ev.tick.0, Some("ge-cyber/cyber-echec")); }
            if viewer.is_some_and(|v| v == op.target_side) && ev.side != op.target_side && matches!(ev.kind, C::Detected) { push!(ev.tick.0, Some("ge-cyber/intrusion-cyber")); }
        }
    }
    out.sort_by_key(|s| s.tick);
    out
}

#[cfg(test)]
mod tests {
    /// Every sound named here is one of the shipped files (`data/sons/<domain>/<event>.mp3`).
    #[test]
    fn every_sound_has_its_file() {
        let src = include_str!("sound.rs");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sons");
        let mut n = 0;
        for part in src.split('"').skip(1).step_by(2) {
            let ok = part.split('/').count() == 2 && part.bytes().all(|b| b.is_ascii_lowercase() || b == b'-' || b == b'/');
            if !ok || part.starts_with('/') || part.ends_with('/') { continue; }
            assert!(root.join(format!("{part}.mp3")).is_file(), "no file for {part}");
            n += 1;
        }
        assert!(n >= 40, "{n} sounds found");
    }

    #[test]
    fn own_losses_by_domain() {
        use storm_data::Domain;
        assert_eq!(super::own_loss(Domain::Air), Some("air/avion-abattu"));
        assert_eq!(super::own_loss(Domain::Facility), None);
    }
}
