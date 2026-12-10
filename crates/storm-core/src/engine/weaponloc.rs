//! Weapon-locating (counter-battery) radars (lot M26, point 26.22; decisions of P, 05/12/2026).
//!
//! A radar of the base marked as weapon-locating (`weapon_locating_range` in storm-dbs, kind
//! suffix `-wl<m>`, `-wls<m>` for gun shells) sees the shells, rockets and missiles of indirect
//! fire in flight and computes where they were fired from:
//! - triggered by the launch, no scan: `DETECT_S` after a launch, every radar of another side
//!   that is switched on (radiating: emission control allows it, so its own emissions can be
//!   picked up by the enemy) and within reach of the firing unit locates it;
//! - reach: the published locating range for rockets and missiles; for gun shells (indirect
//!   weapons reaching at most `SHELL_REACH` on land) the published shell range, else
//!   `SHELL_SHARE` of the range (H: Zoopark-1M, 23 km for 155 mm shells against 45 km for rockets);
//! - the firing point is located with an error of `ERROR_SHARE` of the distance per axis (at
//!   least `ERROR_MIN`), drawn on its own stream: a land contact of the side's picture, classified,
//!   at the estimated point (a contact already following the firing unit takes the new estimate);
//! - the side's contacts so located are kept `LOCATED_KEEP`, for the counter-battery of the AI
//!   and the player's map (`SideView::located_batteries`).
//!
//! No line of sight (the radar sees the projectile high above the ground), no sector (the radar is
//! taken as covering all round). Everything is saved (format 46) and in the fingerprint (tag 27) once
//! there is a radar.

use super::sense::{self, Pictures};
use super::weapons::{Munitions, WeaponKind, WeaponModels};
use super::{Engine, UnitId};
use crate::math;
use crate::rng::{uniform, Stream};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Time from the launch to the located firing point (s, H): a few seconds of track of the projectile.
pub const DETECT_S: f64 = 5.0;
/// Gun shells: indirect weapons reaching at most this far on land (m, H).
pub const SHELL_REACH: f64 = 40_000.0;
/// Share of the locating range for gun shells without a published shell range (H, Zoopark-1M 23 / 45).
pub const SHELL_SHARE: f64 = 0.5;
/// Error of the located firing point per axis, share of the distance (H: 0.3 % to 0.5 % of the range
/// is the order of magnitude given for counter-battery radars).
pub const ERROR_SHARE: f64 = 0.004;
/// Smallest error per axis (m, H).
pub const ERROR_MIN: f64 = 30.0;
/// A located firing point is kept this long for the counter-battery (s, H).
pub const LOCATED_KEEP: f64 = 600.0;

/// Locating ranges of a radar model (m): rockets and missiles, gun shells.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Locator { pub range: f64, pub shell: f64 }

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WeaponLocating {
    /// Weapon-locating radar models, by sensor model index.
    pub models: BTreeMap<u32, Locator>,
    /// Firing points located, by (side, contact): when.
    pub located: BTreeMap<(u8, u32), Tick>,
}

impl WeaponLocating {
    pub fn is_empty(&self) -> bool { self.models.is_empty() && self.located.is_empty() }
}

impl Engine {
    /// Mark a sensor model as a weapon-locating radar (lot M26): locating range for rockets and
    /// missiles, and for gun shells (0: `SHELL_SHARE` of the first).
    pub fn set_weapon_locator(&mut self, model: u32, range: f64, shell: f64) {
        let shell = if shell > 0.0 { shell } else { SHELL_SHARE * range };
        self.world.resource_mut::<WeaponLocating>().models.insert(model, Locator { range, shell });
    }

    pub fn weapon_locating(&self) -> &WeaponLocating { self.world.resource::<WeaponLocating>() }

    /// Contacts of a side located as firing points less than `LOCATED_KEEP` ago, in order.
    pub fn located_batteries(&self, side: u8) -> Vec<u32> {
        let t = self.tick();
        self.world.resource::<WeaponLocating>().located.iter()
            .filter(|((s, _), at)| *s == side && t.0.saturating_sub(at.0) as f64 * TICK_S <= LOCATED_KEEP)
            .map(|((_, c), _)| *c).collect()
    }

    /// Every second: launches of indirect fire `DETECT_S` ago located by the radars in reach.
    pub(crate) fn run_weapon_locating(&mut self, t: Tick) {
        if t.0 % 100 != 70 || self.world.resource::<WeaponLocating>().models.is_empty() { return; }
        let delay = (DETECT_S / TICK_S) as u64;
        let (from, to) = (t.0.saturating_sub(delay + 100), t.0.saturating_sub(delay));
        // Launches of the window: (munition, weapon, shooter, side), in munition order.
        let launches: Vec<(u32, u32, UnitId, u8)> = {
            let models = &self.world.resource::<WeaponModels>().0;
            self.world.resource::<Munitions>().live.values()
                .filter(|m| m.launched.0 > from && m.launched.0 <= to)
                .filter(|m| models.get(m.weapon as usize).is_some_and(|w| w.kind == WeaponKind::Indirect))
                .map(|m| (m.id, m.weapon, m.shooter, m.side)).collect()
        };
        // Old located points forgotten.
        let keep = (LOCATED_KEEP / TICK_S) as u64;
        self.world.resource_mut::<WeaponLocating>().located.retain(|_, at| t.0.saturating_sub(at.0) <= keep);
        if launches.is_empty() { return; }
        // Radars switched on: (unit, side, lat, lon, locator), in unit order.
        let radars: Vec<(UnitId, u8, f64, f64, Locator)> = {
            let wl = self.world.resource::<WeaponLocating>();
            let fits = &self.world.resource::<sense::Fits>().0;
            let mut out = Vec::new();
            for (id, v) in fits {
                let Some(loc) = v.iter().filter(|f| f.on).find_map(|f| wl.models.get(&f.model).copied()) else { continue };
                let Some(u) = self.unit(*id) else { continue };
                out.push((*id, u.side, u.lat, u.lon, loc));
            }
            out
        };
        if radars.is_empty() { return; }
        for (mid, weapon, shooter, side) in launches {
            let Some((slat, slon)) = self.unit(shooter).map(|u| (u.lat, u.lon)) else { continue };
            let shell = self.world.resource::<WeaponModels>().0.get(weapon as usize).is_some_and(|w| w.range_max[2] <= SHELL_REACH);
            // The nearest radar of each other side that reaches the firing unit.
            let mut by_side: BTreeMap<u8, (f64, UnitId)> = BTreeMap::new();
            for (rid, rside, rlat, rlon, loc) in &radars {
                if *rside == side { continue; }
                let d = super::motion::distance(*rlat, *rlon, slat, slon);
                if d > if shell { loc.shell } else { loc.range } { continue; }
                let e = by_side.entry(*rside).or_insert((d, *rid));
                if d < e.0 { *e = (d, *rid); }
            }
            for (rside, (d, rid)) in by_side {
                let c = self.locate_firing_point(rside, rid, mid, shooter, slat, slon, d, t);
                self.world.resource_mut::<WeaponLocating>().located.insert((rside, c), t);
            }
        }
    }

    /// The firing point located by a side's radar at `d` m (rad), as a contact of its picture.
    #[allow(clippy::too_many_arguments)]
    fn locate_firing_point(&mut self, side: u8, radar: UnitId, munition: u32, shooter: UnitId, lat: f64, lon: f64, d: f64, t: Tick) -> u32 {
        let seed = self.seed();
        let key = (u64::from(munition) << 8) | u64::from(side);
        let u1 = uniform(seed, Stream::WeaponLocating, u64::from(radar.0), key, 1).max(1e-12);
        let u2 = uniform(seed, Stream::WeaponLocating, u64::from(radar.0), key, 2);
        let sigma = (ERROR_SHARE * d).max(ERROR_MIN);
        let (r, a) = (math::sqrt(-2.0 * math::ln(u1)), math::TAU * u2);
        let (dn, de) = (r * math::cos(a) * sigma, r * math::sin(a) * sigma);
        let elat = lat + dn / 6_371_000.0;
        let elon = lon + de / (6_371_000.0 * math::cos(lat).max(0.05));
        let error = 2.0 * sigma;
        let mut pics = self.world.resource_mut::<Pictures>();
        let pic = pics.0.entry(side).or_default();
        if let Some(tr) = pic.tracks.values_mut().find(|tr| tr.src == shooter && !tr.planned()) {
            if error < tr.error || t.0.saturating_sub(tr.last.0) as f64 * TICK_S > 60.0 {
                tr.lat = elat; tr.lon = elon; tr.error = error; tr.fix = t; tr.solved = true;
                tr.vn = 0.0; tr.ve = 0.0; tr.spd = 0.0;
            }
            tr.last = t;
            tr.hits = tr.hits.max(3);
            if tr.domain == 0 { tr.domain = sense::LAND; }
            return tr.contact;
        }
        pic.next_contact += 1;
        let c = pic.next_contact;
        pic.tracks.insert(c, sense::Track { contact: c, first: t, last: t, lat: elat, lon: elon, alt: 0.0, hdg: 0.0, spd: 0.0,
            error, class: sense::Class::Classified, domain: sense::LAND, by: 0, hits: 3,
            vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: t, solved: true, sensed: sense::LAND, bearings: Vec::new(), src: shooter, covered: Default::default() });
        c
    }
}
