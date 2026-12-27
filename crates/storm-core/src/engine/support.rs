//! Air support (P28). Hypothesis H, lot P29: a passive sight is a team
//! ability independent of emission settings. Check terrain at release and
//! arrival only. In between, a living carrier must stay within the game
//! radius. Prefer the shooter, then the lowest friendly unit id.
//! Older catalogues and saves fall back to the historical labels.

use super::{Epoch, Unit, UnitId, ai, sense};
use crate::time::{Tick, TICK_S};

pub const DARK_SHARE: f64 = 0.5;
/// Hypothesis H, lot P29: horizontal game radii in metres.
pub const MARK_DAY: f64 = 15_000.0;
pub const MARK_NIGHT: f64 = MARK_DAY * 0.5;

#[derive(Clone, Copy)]
pub enum Mark<'a> {
    Endpoint(&'a Unit),
    Transit(f64, f64),
}
pub const BURST: u32 = 20;
pub const BURST_CHANCE: f64 = 0.4;
pub const LOW_PASS: f64 = 500.0;
pub const MG_CHANCE: f64 = 0.02;
pub const MG_LIMIT: f64 = 1_000.0;
pub const CLOSE: f64 = 1_500.0;

/// Explicit catalogue capabilities indexed by engine model id.
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LaserFlags {
    pub weapons: std::collections::BTreeMap<u32, bool>,
    pub direct: std::collections::BTreeMap<u32, bool>,
    pub sensors: std::collections::BTreeMap<u32, bool>,
}

impl LaserFlags {
    pub fn is_empty(&self) -> bool {
        self.weapons.is_empty() && self.direct.is_empty() && self.sensors.is_empty()
    }

    pub fn weapon(&self, id: u32, name: &str) -> bool {
        self.weapons.get(&id).copied().unwrap_or_else(|| legacy_guidance(name))
    }

    pub fn direct(&self, id: u32, name: &str) -> bool {
        self.direct.get(&id).copied().unwrap_or_else(|| legacy_guidance(name))
    }

    fn designator(&self, id: u32, name: &str) -> bool {
        self.sensors.get(&id).copied().unwrap_or_else(|| {
            ["Sniper", "AAS-52", "EOTS", "TADS", "(laser)"].iter().any(|label| name.contains(label))
        })
    }
}

// Older bases and saves have no explicit flags.
fn legacy_guidance(name: &str) -> bool {
    matches!(name.split_whitespace().next(), Some("GBU-12" | "AGM-65E" | "AGM-114" | "AGM-114R" | "AGM-114K"))
}

pub fn dark(epoch: &Epoch, t: Tick, lat: f64, lon: f64) -> bool {
    crate::astro::sun_moon_altitudes(lat, lon, epoch.unix_start + t.0 as f64 * TICK_S).0 <= 0.0
}

pub fn note(log: &mut ai::AiData, tick: Tick, u: &Unit, key: &str, value: &str) {
    let text = format!("@mis.p28_{key}|{}|{}", u.id.0, value.replace('|', "/"));
    if key == "blocked" && log.log.iter().rev().take_while(|d| tick.0.saturating_sub(d.tick.0) < 3000)
        .any(|d| d.side == u.side && d.text == text) { return; }
    log.log.push(ai::Decision { tick, side: u.side, level: ai::Level::Tactical, text });
}

pub struct Markers<'a> {
    pub laser: &'a LaserFlags,
    pub fits: &'a sense::Fits,
    pub models: &'a sense::SensorModels,
    pub land: &'a dyn crate::ground::Land,
    pub memo: &'a sense::LosMemo,
}

impl Markers<'_> {
    pub fn provider<'a>(&self, units: impl Iterator<Item=&'a Unit>, shooter: &Unit, mark: Mark<'_>, night: bool) -> Option<UnitId> {
        let (lat, lon) = match mark { Mark::Endpoint(t) => (t.lat, t.lon), Mark::Transit(lat, lon) => (lat, lon) };
        let limit = if night { MARK_NIGHT } else { MARK_DAY };
        units.filter(|u| u.alive && u.side == shooter.side && sense::domain_of(u) == sense::AIR)
            .filter(|u| self.fits.0.get(&u.id).is_some_and(|fs| fs.iter()
                .filter_map(|f| self.models.0.get(f.model as usize).map(|s| (f.model, s))).any(|(id, s)| {
                    matches!(s.kind, sense::SensorKind::Visual | sense::SensorKind::Infrared)
                        && (!night || s.kind == sense::SensorKind::Infrared)
                        && self.laser.designator(id, &s.name)
                })))
            .filter(|u| super::motion::distance(u.lat, u.lon, lat, lon) <= limit)
            .filter(|u| match mark {
                Mark::Endpoint(target) => !sense::ground_masked(self.land, self.memo, u, target, 0.0, 1.0),
                Mark::Transit(..) => true,
            })
            .map(|u| u.id).min_by_key(|&id| (id != shooter.id, id))
    }
}

/// Hypothesis H, P33: a fighter uses a full P28 burst inside LOW_PASS
/// (slant metres). Slow air targets include one-way drones and decoys.
pub const SLOW_AIR: f64 = 100.0;
/// P, 25/12/2026 (TA-09): lowered from 0.6, the fighters downed 94 % of the drones; a pass at
/// night against a small slow target stays hard (half of it, DARK_SHARE).
pub const AIR_BURST_CHANCE: f64 = 0.25;

/// P34c, point 51.10 (P, 26/12/2026; gameplay simplification, hypothesis H, not a model of any
/// real gun): the burst of a ground air-defence gun (Biała, Gepard, Pantsir…) at a slow
/// (< `SLOW_AIR`), low (< `GROUND_AA_LOW`) air target, drone, decoy or slow aircraft, kills it
/// with this flat chance within `CLOSE` (slant), falling as the square of the distance beyond.
/// The ballistic burst model gave some 1.4 % per burst against the TA-09 drones: hundreds of
/// bursts for almost nothing. No night halving: these guns aim by radar or thermal sight.
pub const GROUND_AA_CHANCE: f64 = 0.10;
/// Height (m) under which an air target counts as low for `GROUND_AA_CHANCE`.
pub const GROUND_AA_LOW: f64 = 1_000.0;

/// Kill chance of one ground air-defence gun burst at a slow, low air target `slant` metres away
/// (`GROUND_AA_CHANCE` within `CLOSE`, times (CLOSE / slant)² beyond).
pub fn ground_aa_chance(slant: f64) -> f64 {
    if slant <= CLOSE { GROUND_AA_CHANCE } else { GROUND_AA_CHANCE * (CLOSE / slant) * (CLOSE / slant) }
}

/// Whether the P34c flat rule applies: a gun burst of a ground unit at an air target slower than
/// `SLOW_AIR` and lower than `GROUND_AA_LOW`. A tank's machine gun keeps its own rule (MG_CHANCE).
pub fn ground_aa_rule(shooter_ground: bool, tank_mg: bool, target_spd: f64, target_alt: f64) -> bool {
    shooter_ground && !tank_mg && target_spd < SLOW_AIR && target_alt < GROUND_AA_LOW
}

/// Use the fitted air-to-air missile mount as the fighter role, even
/// when empty. No new platform metadata is needed in saved games.
pub fn fighter_gun(a: &super::weapons::Arsenal, models: &super::weapons::WeaponModels) -> Option<usize> {
    use super::weapons::WeaponKind;
    let gun = a.launchers.iter().position(|l| l.ready >= BURST && models.0.get(l.weapon as usize)
        .is_some_and(|w| w.kind == WeaponKind::Gun && w.range_max[0] > 0.0))?;
    a.launchers.iter().any(|l| models.0.get(l.weapon as usize)
        .is_some_and(|w| w.kind == WeaponKind::Missile && w.range_max[0] > 0.0)).then_some(gun)
}

/// Registry 52.3 (P, 26/12/2026; gameplay simplification): a fighter that still has gun bursts
/// (`has_gun`, `fighter_gun`) keeps a slow air contact for its gun and fires no air-to-air missile
/// at it; once out of rounds it may again. The speed is that of the aircraft the contact names
/// (`behind_spd`: its speed, or its top speed once it is shot down), else the track's
/// (`track_spd`). In TA-09 bis a contact over a group of Gerbera decoys whose named decoy had just
/// been shot down (track speed estimate jumping to 116-120 m/s for 44 m/s decoys) drew five
/// AIM-120C in twelve seconds from a fighter with gun rounds left. Fast aircraft keep missiles.
pub fn gun_first(has_gun: bool, air_contact: bool, behind_spd: Option<f64>, track_spd: f64) -> bool {
    has_gun && air_contact && behind_spd.unwrap_or(track_spd) < SLOW_AIR
}

/// Check catalogue speed too: a cruise missile just launched may still be slow.
pub fn slow_drone(m: &super::weapons::Munition, models: &super::weapons::WeaponModels) -> bool {
    m.alt < super::weapons::AIR_INTERCEPT_ALT && slow_one_way(m, models)
}

pub fn slow_one_way(m: &super::weapons::Munition, models: &super::weapons::WeaponModels) -> bool {
    m.spd < SLOW_AIR && m.domain != 0
        && !matches!(m.aim, super::weapons::Aim::Munition(_))
        && models.0.get(m.weapon as usize).is_some_and(|w| w.kind == super::weapons::WeaponKind::Missile && w.speed < SLOW_AIR)
}

/// P33 (H): an on-station patrol closes on the nearest detected slow
/// target inside its zone. Stable iteration breaks ties, drones first.
pub fn gun_pass(e: &super::Engine, u: &Unit, zone: &super::missions::Zone, t: Tick) -> Option<(f64, f64, f64)> {
    use super::weapons::{self, RoeLevel};
    let models = e.world.resource::<weapons::WeaponModels>();
    fighter_gun(e.arsenal(u.id)?, models)?;
    let drones = e.world.resource::<weapons::Munitions>().live.values()
        .filter(|m| m.side != u.side && slow_drone(m, models) && e.threat_seen(u.side, m.id)
            && !e.world.resource::<super::early_warning::EarlyWarning>().ballistic.contains(&m.weapon))
        .map(|m| (m.lat, m.lon, m.alt));
    let contacts = e.world.resource::<sense::Pictures>().0.get(&u.side).into_iter().flat_map(|p| p.confirmed())
        .filter(|tr| tr.located(t) && tr.error <= weapons::AIR_SHOT_MAX_ERROR
            && e.unit(tr.src).is_some_and(|o| o.alive && !o.neutral() && o.side != u.side && sense::domain_of(&o) == sense::AIR && o.spd < SLOW_AIR)
            && weapons::auto_allowed(e.roe_at_contact(u.id, tr.contact).unwrap_or(RoeLevel::Hold), e.posture(u.side, tr.contact),
                tr.class == sense::Class::Identified || sense::iff_hostile(tr, t)))
        .map(|tr| (tr.lat, tr.lon, tr.alt));
    drones.chain(contacts).filter(|&(la, lo, _)| zone.contains(la, lo))
        .min_by_key(|&(la, lo, _)| super::motion::distance(u.lat, u.lon, la, lo).to_bits())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P34c (point 51.10): a ground air-defence gun burst at a slow, low target succeeds some 10 %
    /// of the time within CLOSE, less beyond; tank machine guns, fast or high targets keep their rules.
    /// Registry 52.3: gun first at slow air contacts while bursts remain, whatever aircraft the
    /// contact names; missiles at fast aircraft and once the gun is empty.
    #[test]
    fn fighter_keeps_slow_air_contacts_for_its_gun() {
        assert!(gun_first(true, true, Some(44.0), 44.0), "a decoy drone: gun");
        assert!(gun_first(true, true, Some(44.44), 120.0), "named decoy shot down (top speed), track estimate jumped: still gun");
        assert!(gun_first(true, true, None, 44.0), "no aircraft named: the track's speed");
        assert!(!gun_first(false, true, Some(44.0), 44.0), "gun empty: missiles again");
        assert!(!gun_first(true, true, Some(250.0), 44.0), "a fast aircraft behind a slow-looking track: missile");
        assert!(!gun_first(true, true, None, 250.0), "a fast track: missile");
        assert!(!gun_first(true, false, Some(5.0), 5.0), "not an air contact: unchanged");
    }

    #[test]
    fn ground_aa_burst_rule() {
        assert!(ground_aa_rule(true, false, 50.0, 300.0));
        assert!(!ground_aa_rule(false, false, 50.0, 300.0), "air shooters keep AIR_BURST_CHANCE");
        assert!(!ground_aa_rule(true, true, 50.0, 300.0), "tank machine guns keep MG_CHANCE");
        assert!(!ground_aa_rule(true, false, 250.0, 300.0), "fast targets keep the ballistic burst");
        assert!(!ground_aa_rule(true, false, 50.0, 2_000.0), "high targets keep the ballistic burst");
        assert_eq!(ground_aa_chance(800.0), GROUND_AA_CHANCE);
        assert_eq!(ground_aa_chance(CLOSE), GROUND_AA_CHANCE);
        assert!((ground_aa_chance(2.0 * CLOSE) - GROUND_AA_CHANCE / 4.0).abs() < 1e-12);
        assert!((0.08..=0.12).contains(&GROUND_AA_CHANCE));
        let n = 20_000u64;
        let kills = (0..n).filter(|&i| crate::rng::uniform(7, crate::rng::Stream::GroundAirBurst, i, 3, 0) < ground_aa_chance(1_000.0)).count();
        let share = kills as f64 / n as f64;
        assert!((0.09..0.11).contains(&share), "share {share}");
    }
}
