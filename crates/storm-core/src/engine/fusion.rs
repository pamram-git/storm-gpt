//! The tactical picture of each side, built from measurements only (lot P4.7).
//!
//! Once a second, after the detections:
//! 1. Every track is predicted one second ahead (estimated velocity) and its error grows; tracks
//!    nobody has seen for `TRACK_DROP_S` are dropped. A track whose object is destroyed passes
//!    to another living object it covers (points 24.31 and 24.39, `reattach`), or is dropped.
//! 2. The detections of one object within the second are put together (a side correlates its
//!    own sensors within a second): an inverse-variance average of the position fixes, and the
//!    bearings.
//! 3. Each such group is associated with the track of the side that is nearest in units of its
//!    gate (4 sigma of the measurement and of the track together), among the tracks of a
//!    compatible domain; none within the gate makes a new contact. Nothing tells the association
//!    which object a measurement comes from: two aircraft in close formation make one contact,
//!    and a contact can pass from one object to another. Only the sensors' own track continuity
//!    is used: the contact fed by the same sensor track lately (two minutes for an aircraft, registry
//!    46.5; half a minute otherwise) is taken first when the
//!    measurement falls well inside its gate.
//! 4. A fix updates the track by an alpha-beta filter (position and velocity).
//! 5. A bearing alone corrects a recently fixed track across the line of sight; otherwise the
//!    track is passive and its position comes from the target motion analysis of the bearings
//!    kept (`tma`): least squares, stationary target over the last two minutes (cross-fixes of
//!    several sensors), or constant velocity over up to twenty minutes once enough bearings
//!    exist. Its error comes from the covariance of the solution, so it shrinks only when the
//!    geometry allows it: several sensors, or an observer that manoeuvres. Without a solution,
//!    the contact sits on its last bearing at a guessed range with a matching error.
//!
//! The sides run in parallel, each on its own picture. Within a side, the prediction, the
//! search for each group's contact (against the picture as predicted for the second) and the
//! updates of distinct contacts run in parallel; new contacts are numbered in group order and
//! each contact applies its groups in their order, so the result does not depend on threads.

use super::sense::{Bearing, Class, Meas, Picture, Pictures, Seen, SensorKind, Track, COVER_MAX, PLANNED_ERROR, TRACK_DROP_S};
use rayon::prelude::*;
use super::UnitId;
use crate::math::{self, sq, sqrt, R_EARTH};
use crate::time::{Tick, TICK_S};
use std::collections::{BTreeMap, BTreeSet};

/// A contact with fewer than three hits is dropped when not seen for this long (s).
const TENTATIVE_S: f64 = 30.0;
/// Lot M30a (point 27.21): hits and time since the first one before a contact's domain is told
/// (class "classified") from mere detections. Hypotheses H.
pub const CLASSIFY_HITS: u32 = 3;
pub const CLASSIFY_S: f64 = 20.0;
/// A contact unseen for longer than this (s) coasts with a fading velocity.
const COAST_S: f64 = 30.0;
/// A contact whose error radius passes this (m) is lost.
const LOST_ERROR: f64 = 100_000.0;
/// Association gate, in standard deviations of the measurement and the track together (a
/// fix falls outside it once in about three thousand).
const GATE: f64 = 4.0;
/// Smallest gate (m) within which an air contact passes to an aircraft it covers (P, 20/12/2026).
const AIR_COVER_GATE_MIN: f64 = 3_000.0;
/// A fix older than this (s) no longer holds the position of a track that is now only heard.
const FIX_HOLD_S: f64 = 120.0;
/// Bearings kept for the motion analysis: at most this many, over at most this long (s), one per
/// observer every `BEARING_EVERY_S` at most.
const BEARINGS_MAX: usize = 80;
const BEARINGS_SPAN_S: f64 = 20.0 * 60.0;
const BEARING_EVERY_S: f64 = 15.0;
/// Cell of the track grid (rad), and the largest error (m) of a track kept in it; wider tracks
/// are checked against every measurement.
const CELL: f64 = 0.5 * math::DEG;
const GRID_ERROR_MAX: f64 = 10_000.0;
/// Least departure (m) of the observers from a straight leg for a constant-velocity solution.
const MANOEUVRE_MIN: f64 = 300.0;

/// Measurements of one object in one second, for one side.
struct Group {
    side: u8,
    src: UnitId,
    domain: u8,
    kinds: u8,
    /// Best classification reached by a passive signature or a look (ESM, optics).
    class: Class,
    fix: Option<(f64, f64, f64, f64)>,
    bearings: Vec<Bearing>,
    reach: f64,
    /// Registry 46.6: the objects measured as one (a raid: aircraft closer together than the
    /// sensors resolve), `src` first; `src` alone otherwise.
    members: Vec<UnitId>,
}

/// Local plane (m, east and north) around a point.
#[derive(Clone, Copy)]
struct Plane { lat0: f64, lon0: f64, k: f64 }
impl Plane {
    fn at(lat0: f64, lon0: f64) -> Plane { Plane { lat0, lon0, k: math::cos(lat0) } }
    fn xy(&self, lat: f64, lon: f64) -> (f64, f64) { (math::wrap_pi(lon - self.lon0) * self.k * R_EARTH, (lat - self.lat0) * R_EARTH) }
    fn ll(&self, x: f64, y: f64) -> (f64, f64) { (self.lat0 + y / R_EARTH, self.lon0 + x / (self.k * R_EARTH).max(1.0)) }
}

fn dist(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let dlon = math::wrap_pi(lon2 - lon1) * math::cos(0.5 * (lat1 + lat2));
    R_EARTH * sqrt(sq(lat2 - lat1) + sq(dlon))
}
fn bearing_to(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    math::wrap_tau(math::atan2(math::wrap_pi(lon2 - lon1) * math::cos(0.5 * (lat1 + lat2)), lat2 - lat1))
}
/// Manoeuvre acceleration (m/s², one sigma) and top speed (m/s) assumed for a domain.
fn accel(domain: u8) -> f64 { if domain == super::sense::AIR { 15.0 } else if domain == super::sense::LAND { 1.5 } else { 0.3 } }
/// Registry 46.6 (P, 19/12/2026, tutorial 1: three MiG-31 turning at 1,500 km/h between two radar
/// looks left their contacts behind, and new ones were opened): a fast aircraft manoeuvres harder,
/// so its contact allows twice the acceleration of the domain above 400 m/s (from 200 m/s up).
fn accel_of(tr: &Track) -> f64 {
    let a = accel(tr.sensed);
    if tr.sensed == super::sense::AIR { a * (1.0 + ((tr.spd - 200.0) / 200.0).clamp(0.0, 1.0)) } else { a }
}
/// Highest speed (m/s) an estimate may reach in a domain.
fn max_speed(domain: u8) -> f64 { if domain == super::sense::AIR { 650.0 } else if domain == super::sense::LAND { 30.0 } else { 20.0 } }
fn top_speed(domain: u8) -> f64 { if domain == super::sense::AIR { 300.0 } else if domain == super::sense::LAND { 20.0 } else { 15.0 } }
fn cell(lat: f64, lon: f64) -> (i32, i32) { ((lat / CELL).floor() as i32, (lon / CELL).floor() as i32) }

/// What the fusion reads of an object (point 24.31): whether it lives, its side, position,
/// domain and platform. Never shown to a side: only used to keep a contact on the objects it
/// already covers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Obj { pub alive: bool, pub side: u8, pub lat: f64, pub lon: f64, pub alt: f64, pub domain: u8, pub platform: u32 }

/// Returns the contacts merged into another this step, as (side, kept number, dropped number):
/// P, 21/12/2026, the missiles aimed at a dropped contact go over to the kept one.
pub(crate) fn update(pics: &mut Pictures, mut seen: Vec<Seen>, t: Tick, objs: &BTreeMap<UnitId, Obj>) -> Vec<(u8, u32, u32)> {
    // TA-06 (P, 28/12/2026: about 380 contact numbers for thirty objects): a report of an object
    // destroyed since it was made (it came through the networks with a delay, `comms::route`)
    // opened a new contact every second, dropped the next one with its object (`predict`): a
    // destroyed radar used up some fifty numbers in a minute. Such reports are left out.
    seen.retain(|x| objs.get(&x.target).is_none_or(|o| o.alive));
    // 2. Groups: by side and object, sensors in a fixed order.
    // Stable sort, in parallel (lot R4): the same order as the sequential stable sort.
    seen.par_sort_by_key(|x| (x.side, x.target, x.kind as u8));
    let mut groups: Vec<Group> = Vec::new();
    let mut fixes: Vec<(f64, f64, f64, f64)> = Vec::new();
    for x in &seen {
        let new = groups.last().is_none_or(|g| (g.side, g.src) != (x.side, x.target));
        if new {
            close_fix(groups.last_mut(), &mut fixes);
            groups.push(Group { side: x.side, src: x.target, domain: x.domain, kinds: 0, class: Class::Detected, fix: None, bearings: Vec::new(), reach: 0.0, members: vec![x.target] });
        }
        let g = groups.last_mut().expect("pushed");
        g.kinds |= x.kind.bit();
        if matches!(x.kind, SensorKind::Esm | SensorKind::Visual | SensorKind::Infrared | SensorKind::Radar) && x.class > g.class { g.class = x.class; }
        match x.meas {
            Meas::Fix { lat, lon, alt, sigma } => fixes.push((lat, lon, alt, sigma)),
            Meas::Bearing { lat, lon, brg, sigma, reach } => {
                g.bearings.push(Bearing { t, lat, lon, brg, sigma, n: 1 });
                g.reach = g.reach.max(reach);
            }
        }
    }
    close_fix(groups.last_mut(), &mut fixes);
    // 1 and 3–5, side by side in parallel (the sides are independent).
    let mut by_side: BTreeMap<u8, Vec<Group>> = BTreeMap::new();
    for g in groups { by_side.entry(g.side).or_default().push(g); }
    for side in by_side.keys() { pics.0.entry(*side).or_default(); }
    let mut merged: Vec<(u8, u32, u32)> = pics.0.par_iter_mut().map(|(side, pic)| {
        predict(pic, *side, t, objs);
        if let Some(gs) = by_side.get(side) {
            let gs = raids(pic, gs, objs);
            associate_all(pic, &gs, t);
        }
        merge_duplicates(pic, t, objs).into_iter().map(|(k, d)| (*side, k, d)).collect::<Vec<_>>()
    }).flatten().collect();
    merged.sort_unstable();
    merged
}

/// Registry 46.6 (P, 19/12/2026, tutorial 1: aircraft flying close together made contacts that
/// split, merged and changed numbers, and ghosts): aircraft closer together than the sensors
/// resolve are one contact, a raid, with the number of aircraft in it. Two aircraft seen by a side
/// in the same second, both located, are measured as one when less than `RAID_JOIN` apart, or less
/// than `RAID_KEEP` when they were already in the same contact (hysteresis: a pair at the edge does
/// not split and join every second). The raid's fix is the inverse-variance mean of theirs; its
/// object (`src`) the lowest id; its class the best of theirs.
pub(crate) const RAID_JOIN: f64 = 1_500.0;
pub(crate) const RAID_KEEP: f64 = 3_000.0;
/// Registry 46.6: an air contact is held by one aircraft (or raid) only while its error is below
/// this (m); a wider one is shared by what falls in its gate, as before.
const OWN_ERROR_MAX: f64 = 5_000.0;

fn raids(pic: &Picture, groups: &[Group], objs: &BTreeMap<UnitId, Obj>) -> Vec<Group> {
    let air = |g: &Group| g.domain == super::sense::AIR && g.fix.is_some() && objs.contains_key(&g.src);
    let cand: Vec<usize> = (0..groups.len()).filter(|&k| air(&groups[k])).collect();
    if cand.len() < 2 { return groups.iter().map(copy_group).collect(); }
    // The contact each object fed last (its covered set), for the hysteresis.
    let mut was: BTreeMap<UnitId, u32> = BTreeMap::new();
    for (c, tr) in &pic.tracks { if tr.sensed == super::sense::AIR { for id in &tr.covered { was.insert(*id, *c); } } }
    // Objects by cell of the grid; pairs within `RAID_KEEP` (cells are much larger).
    let mut grid: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
    for &k in &cand { let o = &objs[&groups[k].src]; grid.entry(cell(o.lat, o.lon)).or_default().push(k); }
    let mut parent: Vec<usize> = (0..groups.len()).collect();
    fn root(p: &mut [usize], mut k: usize) -> usize { while p[k] != k { p[k] = p[p[k]]; k = p[k]; } k }
    for &k in &cand {
        let a = &objs[&groups[k].src];
        let (ca, cb) = cell(a.lat, a.lon);
        for da in -1..=1 {
            for db in -1..=1 {
                for &j in grid.get(&(ca + da, cb + db)).into_iter().flatten() {
                    if j <= k { continue; }
                    let b = &objs[&groups[j].src];
                    let d = sqrt(sq(dist(a.lat, a.lon, b.lat, b.lon)) + sq(a.alt - b.alt));
                    let together = was.get(&groups[k].src).is_some_and(|c| was.get(&groups[j].src) == Some(c));
                    if d <= RAID_JOIN || (together && d <= RAID_KEEP) {
                        let (ra, rb) = (root(&mut parent, k), root(&mut parent, j));
                        if ra != rb { parent[ra.max(rb)] = ra.min(rb); }
                    }
                }
            }
        }
    }
    // One group per raid, at the place of its first member (groups are in object order).
    let mut out: Vec<Group> = Vec::with_capacity(groups.len());
    let mut at: BTreeMap<usize, usize> = BTreeMap::new();
    for (k, g) in groups.iter().enumerate() {
        let r = root(&mut parent, k);
        match at.get(&r) {
            None => { at.insert(r, out.len()); out.push(copy_group(g)); }
            Some(&i) => {
                let h = &mut out[i];
                if let (Some((la, lo, al, sa)), Some((lb, lb2, ab, sb))) = (h.fix, g.fix) {
                    let (wa, wb) = (1.0 / sq(sa), 1.0 / sq(sb));
                    let w = wa + wb;
                    h.fix = Some(((wa * la + wb * lb) / w, lo + wb * math::wrap_pi(lb2 - lo) / w, (wa * al + wb * ab) / w, sqrt(1.0 / w)));
                }
                h.kinds |= g.kinds;
                if g.class > h.class { h.class = g.class; }
                h.bearings.extend(g.bearings.iter().copied());
                h.reach = h.reach.max(g.reach);
                h.members.push(g.src);
            }
        }
    }
    out
}

fn copy_group(g: &Group) -> Group {
    Group { side: g.side, src: g.src, domain: g.domain, kinds: g.kinds, class: g.class, fix: g.fix, bearings: g.bearings.clone(), reach: g.reach, members: g.members.clone() }
}

/// Two located contacts closer than this many standard deviations of their errors together,
/// moving alike, are one object seen twice (lot P10.107).
const MERGE_GATE: f64 = 2.0;
/// Least difference of velocity (m/s) that keeps two close contacts apart, and its part of
/// the faster one's speed.
const MERGE_DV: f64 = 10.0;
const MERGE_DV_SHARE: f64 = 0.25;
/// A contact not updated for this long (s) is coasting (`COAST_S`): it is merged within the
/// association gate (lot P10.108 bis). Shorter gaps are normal (a vehicle masked by the ground, a
/// radar between two looks) and keep the 2-sigma gate.
const MERGE_STALE_S: f64 = COAST_S;
/// Registry 46.6: largest error (m) of a coasting contact merged into a fed one (out to about
/// five minutes of coasting for an aircraft).
const GHOST_ERROR_MAX: f64 = 60_000.0;
/// Registry 46.6: hits below which the velocity of an air contact is not yet settled.
const MERGE_YOUNG_HITS: u32 = 10;

/// Step 6 (lot P10.107): duplicate contacts merged. A fix that falls just outside a contact's
/// gate opens a second contact on the same object; the wider gate of the newer one then draws
/// part of the later fixes, and both live on (P, 25/11/2026: the Karakurt shown twice to the
/// blue side for twenty minutes). Two located contacts of a compatible domain that lie within
/// `MERGE_GATE` sigmas of each other and move alike become one: the one with more hits stays
/// (the lower number on a tie) and takes the better identification of the other. As with the
/// association, nothing tells which object a contact comes from: two ships side by side with
/// small errors stay apart, a tight formation of aircraft makes one contact.
///
/// Lot P10.108 bis (P, 25/11/2026: the Karakurt still shown twice): when the ship turns, the old
/// contact loses its fixes to a new one and coasts on its last velocity; its error grows more
/// slowly than its distance to the ship, so it stayed outside the 2-sigma gate for its thirty
/// minutes of life. A contact not updated for `MERGE_STALE_S` (it coasts) is merged within the association
/// gate (`GATE`, 4 sigma), where any fix of the same object would have been accepted. The
/// number with more hits stays, but the position and velocity are those of the contact updated
/// last.
fn merge_duplicates(pic: &mut Picture, t: Tick, objs: &BTreeMap<UnitId, Obj>) -> Vec<(u32, u32)> {
    let stale = (MERGE_STALE_S / TICK_S) as u64;
    let is_stale = |tr: &Track| t.0.saturating_sub(tr.last.0) > stale;
    let mut grid: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    for (c, tr) in &pic.tracks {
        if tr.solved && !tr.planned() && tr.error <= GRID_ERROR_MAX { grid.entry(cell(tr.lat, tr.lon)).or_default().push(*c); }
    }
    // Lot R4 (performance): the pairs that pass the tests are found in parallel (the tests read
    // the picture only), in the order of the sequential search; then they are taken in that
    // order, skipping the contacts already merged, as before.
    let order: Vec<(u32, &Track)> = pic.tracks.iter().map(|(c, tr)| (*c, tr)).collect();
    let pairs: Vec<Vec<u32>> = order.par_iter().map(|&(c, tr)| {
        let mut out = Vec::new();
        if !tr.solved || tr.planned() || tr.error > GRID_ERROR_MAX { return out; }
        let (a, b) = cell(tr.lat, tr.lon);
        for da in -1..=1 {
            for db in -1..=1 {
                for &o in grid.get(&(a + da, b + db)).into_iter().flatten() {
                    if o <= c { continue; }
                    let u = &pic.tracks[&o];
                    if tr.sensed != 0 && u.sensed != 0 && tr.sensed != u.sensed { continue; }
                    let d = dist(tr.lat, tr.lon, u.lat, u.lon);
                    // Two ground contacts both fed lately are two vehicles side by side (fix of
                    // 04/12/2026): only a coasting duplicate is merged.
                    let ground = tr.sensed == super::sense::LAND || u.sensed == super::sense::LAND;
                    let gate = if is_stale(tr) || is_stale(u) { GATE } else if ground { continue } else { MERGE_GATE };
                    if d > gate * sqrt(sq(0.5 * tr.error) + sq(0.5 * u.error)) { continue; }
                    // Registry 46.6: the velocity of a coasting contact fades (`predict`), so it tells
                    // nothing against the contact now fed: only the position counts then.
                    let dv = sqrt(sq(tr.vn - u.vn) + sq(tr.ve - u.ve));
                    // Nor does that of a contact a few hits old, still settling (`young`).
                    let young = |x: &Track| x.hits < MERGE_YOUNG_HITS && x.sensed == super::sense::AIR;
                    if !(is_stale(tr) || is_stale(u) || young(tr) || young(u)) && dv > MERGE_DV.max(MERGE_DV_SHARE * tr.spd.max(u.spd)) { continue; }
                    out.push(o);
                }
            }
        }
        out
    }).collect();
    let mut gone: BTreeSet<u32> = BTreeSet::new();
    let mut into: Vec<(u32, u32)> = Vec::new();
    for ((c, tr), os) in order.iter().zip(&pairs) {
        let c = *c;
        if gone.contains(&c) { continue; }
        for &o in os {
            if gone.contains(&o) || gone.contains(&c) { continue; }
            let u = &pic.tracks[&o];
            // The one with more hits stays; on a tie the lower number (c < o).
            let (keep, drop) = if u.hits > tr.hits { (o, c) } else { (c, o) };
            gone.insert(drop);
            into.push((keep, drop));
        }
    }
    // Registry 46.6 (P, 19/12/2026, tutorial 1: a MiG-31 lost for a few minutes came back under a
    // new number while its old contact drifted on, so the picture showed twice as many aircraft):
    // a contact coasting with a wide error (out of the grid above) is the same object as the
    // nearest contact opened since it was last fed and fed in the last half-minute. Ghosts in number
    // order, each fed contact taking one ghost a second, nearest first (lower number on a tie).
    // Its velocity faded while it coasted (`predict`), so it fell behind its object: it is
    // compared from where it would be had it kept its course and speed when last fed (`ahead`),
    // within two standard deviations.
    let ahead = |tr: &Track| {
        let k = (t.0.saturating_sub(tr.last.0) as f64 * TICK_S - COAST_S).max(0.0);
        let lost = tr.spd.min(top_speed(tr.sensed)) * (k - (1.0 - math::pow(0.98, k)) / 0.02);
        super::motion::destination(tr.lat, tr.lon, tr.hdg, lost.max(0.0))
    };
    let ghosts: Vec<u32> = order.iter()
        .filter(|(c, tr)| !gone.contains(c) && tr.solved && !tr.planned() && is_stale(tr) && tr.error > GRID_ERROR_MAX && tr.error <= GHOST_ERROR_MAX)
        .map(|(c, _)| *c).collect();
    if !ghosts.is_empty() {
        let mut taken: BTreeSet<u32> = BTreeSet::new();
        for g in ghosts {
            let tr = &pic.tracks[&g];
            let (la, lo) = ahead(tr);
            let best = order.iter()
                .filter(|(o, u)| *o != g && !gone.contains(o) && !taken.contains(o) && u.solved && !u.planned() && !is_stale(u) && u.error <= GRID_ERROR_MAX
                    && u.first >= tr.last
                    && (tr.sensed == 0 || u.sensed == 0 || tr.sensed == u.sensed))
                .map(|(o, u)| (dist(la, lo, u.lat, u.lon) / (MERGE_GATE * sqrt(sq(0.5 * tr.error) + sq(0.5 * u.error))), *o))
                .filter(|(x, _)| *x <= 1.0)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((_, o)) = best {
                let u = &pic.tracks[&o];
                let (keep, drop) = if u.hits > tr.hits { (o, g) } else { (g, o) };
                taken.insert(o);
                gone.insert(drop);
                into.push((keep, drop));
            }
        }
    }
    let mut done = Vec::with_capacity(into.len());
    for (keep, drop) in into {
        let Some(d) = pic.tracks.remove(&drop) else { continue };
        done.push((keep, drop));
        if let Some(k) = pic.tracks.get_mut(&keep) {
            // Registry 46.6: types of the objects that fed each contact last.
            let (kind_k, kind_d) = (objs.get(&k.src).map(|o| o.platform), objs.get(&d.src).map(|o| o.platform));
            let newer = d.last > k.last;
            if newer {
                // The dropped contact is the one being fed: its state goes on under the kept number.
                k.last = d.last;
                k.fix = d.fix;
                (k.lat, k.lon, k.alt, k.hdg, k.spd) = (d.lat, d.lon, d.alt, d.hdg, d.spd);
                (k.vn, k.ve, k.cpv, k.cvv, k.error) = (d.vn, d.ve, d.cpv, d.cvv, d.error);
                k.solved = d.solved;
                k.sensed = d.sensed;
                k.src = d.src;
                k.bearings = d.bearings;
            }
            // Registry 46.6: an identification goes over only between objects of the same type
            // (as in `reattach`); otherwise the contact keeps what the object now feeding it had.
            if kind_k == kind_d { if d.class > k.class { k.class = d.class; } } else if newer { k.class = d.class; }
            // Registry 24.39: the kept contact covers the objects of both (up to `COVER_MAX`).
            for id in d.covered { cover(k, id); }
            k.by |= d.by;
            if k.domain == 0 { k.domain = d.domain; }
            if d.first < k.first { k.first = d.first; }
        }
    }
    done
}

/// Step 1: prediction and ageing of the tracks of one side.
fn predict(pic: &mut Picture, side: u8, t: Tick, objs: &BTreeMap<UnitId, Obj>) {
    let drop = (TRACK_DROP_S / TICK_S) as u64;
    let alive = |id: UnitId| objs.get(&id).is_some_and(|o| o.alive);
    reattach(pic, side, objs);
    {
        // A tentative contact (fewer than three hits) not seen again within half a minute was
        // noise or a duplicate: dropped.
        let tentative = (TENTATIVE_S / TICK_S) as u64;
        pic.tracks.retain(|_, tr| {
            let age = t.0.saturating_sub(tr.last.0);
            (tr.planned() || (age < drop && (tr.hits >= 3 || age < tentative) && tr.error < LOST_ERROR)) && alive(tr.src)
        });
        let coast = (COAST_S / TICK_S) as u64;
        pic.tracks.par_iter_mut().for_each(|(_, tr)| {
            // A planned target is a fixed site: it neither moves nor loses its position.
            if tr.planned() { tr.by = 0; tr.vn = 0.0; tr.ve = 0.0; tr.error = tr.error.min(PLANNED_ERROR); return; }
            // Registry 24.39: destroyed objects no longer count among the covered ones.
            if tr.covered.iter().any(|id| !alive(*id)) { tr.covered.retain(|id| alive(*id)); }
            // A contact nobody sees any more is not dead-reckoned at full speed for ever: its
            // velocity fades (half-life of about half a minute) and its error grows.
            if t.0.saturating_sub(tr.last.0) > coast {
                tr.vn *= 0.98;
                tr.ve *= 0.98;
            }
            tr.lat += tr.vn / R_EARTH;
            tr.lon += tr.ve / (R_EARTH * math::cos(tr.lat)).max(1.0);
            if tr.solved {
                // Kalman prediction over one second, white-noise acceleration of the domain.
                let q = sq(accel_of(tr));
                let ppp = sq(0.5 * tr.error) + 2.0 * tr.cpv + tr.cvv + q / 3.0;
                tr.cpv += tr.cvv + q / 2.0;
                tr.cvv += q;
                tr.error = 2.0 * sqrt(ppp);
            } else {
                tr.error += 1.0;
            }
            tr.by = 0;
            let oldest = t.0.saturating_sub((BEARINGS_SPAN_S / TICK_S) as u64);
            tr.bearings.retain(|b| b.t.0 >= oldest);
        });
    }
}

/// Registry 24.39: a contact whose object is destroyed passes first to the nearest (to its
/// estimate) other living object it covers (`Track::covered`: the objects whose latest measurement
/// of the side was fused into it, as the vehicles of a column in one ground-radar contact) that
/// is not the object of another confirmed contact of the side; there is no gate, since these
/// objects fed the contact. Planned targets (fixed sites) end with their object.
///
/// Point 24.31, only when no covered object is left: a located contact passes to the nearest
/// other living object of another side and of its domain that is within its association gate
/// (`GATE` sigmas of its error) and not the object of another confirmed contact of the side: two
/// vehicles or aircraft close together made one contact, the survivor keeps it (number, hits,
/// estimate). Bearing-only contacts are not carried over by this rule.
///
/// Either way its identification stays only if the new object is of the same type; otherwise the
/// contact is only detected. Nearest first, the lower id on a tie, contacts in number order: the
/// result does not depend on threads.
fn reattach(pic: &mut Picture, side: u8, objs: &BTreeMap<UnitId, Obj>) {
    let alive = |id: &UnitId| objs.get(id).is_some_and(|o| o.alive);
    let dead: Vec<u32> = pic.tracks.iter().filter(|(_, tr)| !tr.planned() && !alive(&tr.src)).map(|(c, _)| *c).collect();
    if dead.is_empty() { return; }
    // Objects of other confirmed contacts; a tentative one (fewer than three hits) does not hold
    // its object, and is merged into the contact carried over if it duplicates it.
    let mut held: BTreeSet<UnitId> = pic.tracks.values().filter(|tr| tr.hits >= 3 && alive(&tr.src)).map(|tr| tr.src).collect();
    for c in dead {
        let Some(tr) = pic.tracks.get_mut(&c) else { continue };
        let was = objs.get(&tr.src).map(|o| o.platform);
        let usable = |id: &UnitId, o: &Obj| o.alive && o.side != side && !held.contains(id) && (tr.sensed == 0 || o.domain & tr.sensed != 0);
        let nearest = |a: &(f64, UnitId, u32), b: &(f64, UnitId, u32)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        // Registry 24.39: one of the objects it covers.
        // P, 20/12/2026 (TA-02): an air contact passes only to a covered aircraft still within its
        // gate; an aircraft that left the raid long ago is not taken back (the contact kept its
        // estimate 10 to 20 km from the aircraft it named, and missiles flew to an empty point).
        let air_gate = (tr.sensed == super::sense::AIR).then_some((GATE * 0.5 * tr.error).max(AIR_COVER_GATE_MIN));
        let mut best = tr.covered.iter()
            .filter_map(|id| objs.get(id).filter(|o| usable(id, o)).map(|o| (dist(tr.lat, tr.lon, o.lat, o.lon), *id, o.platform)))
            .filter(|(d, _, _)| air_gate.is_none_or(|g| *d <= g))
            .min_by(nearest);
        // Point 24.31: the nearest object within the gate of a located contact.
        if best.is_none() && tr.solved && tr.error <= GRID_ERROR_MAX {
            let gate = GATE * 0.5 * tr.error;
            best = objs.iter()
                .filter(|(id, o)| usable(id, o))
                .map(|(id, o)| (dist(tr.lat, tr.lon, o.lat, o.lon), *id, o.platform))
                .filter(|(d, _, _)| *d <= gate)
                .min_by(nearest);
        }
        if let Some((_, id, platform)) = best {
            held.insert(id);
            tr.src = id;
            cover(tr, id);
            if was != Some(platform) { tr.class = Class::Detected; }
        }
    }
}

/// P, 20/12/2026: whether a bearing-only group comes from objects the contact does not cover.
fn objs_differ(covered: &BTreeSet<UnitId>, g: &Group) -> bool { !g.members.iter().any(|id| covered.contains(id)) }

/// Registry 24.39: counts an object among those a contact covers, while there is room
/// (`COVER_MAX`).
fn cover(tr: &mut Track, id: UnitId) {
    if tr.covered.len() < COVER_MAX || tr.covered.contains(&id) { tr.covered.insert(id); }
}

/// Steps 3–5 for one side.
fn associate_all(pic: &mut Picture, groups: &[Group], t: Tick) {
    // Grid of the tracks of this side (positions as predicted), and the wide ones.
    let mut grid: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    let mut wide: Vec<u32> = Vec::new();
    for (c, tr) in &pic.tracks {
        if tr.error > GRID_ERROR_MAX || !tr.solved { wide.push(*c); } else { grid.entry(cell(tr.lat, tr.lon)).or_default().push(*c); }
    }
    // Which contact each object fed last (the sensors' own track continuity).
    // Confirmed contacts only, the one with most hits when two were fed by the same object.
    let mut fed: BTreeMap<UnitId, (u32, u32)> = BTreeMap::new();
    for (c, tr) in &pic.tracks {
        if tr.hits >= 3 && tr.last.0 + continuity(tr.sensed) >= t.0 && fed.get(&tr.src).is_none_or(|&(h, _)| tr.hits > h) { fed.insert(tr.src, (tr.hits, *c)); }
    }
    let fed: BTreeMap<UnitId, u32> = fed.into_iter().map(|(k, (_, c))| (k, c)).collect();
    // TA-06 (P, 28/12/2026): the same continuity for the objects a contact covers (their latest
    // measurement went into it, registry 24.39), not only the one it names: the vehicles of a
    // column lumped by a radar into a few contacts, whose named object changes every second, are
    // measured again into the contact they fed rather than the nearest one, so the contacts opened
    // when sights told them apart keep their vehicles once only the radar sees them.
    let mut fed_cov: BTreeMap<UnitId, (u32, u32)> = BTreeMap::new();
    for (c, tr) in &pic.tracks {
        if tr.hits >= 3 && tr.last.0 + continuity(tr.sensed) >= t.0 {
            for id in tr.covered.iter().chain(std::iter::once(&tr.src)) {
                if fed_cov.get(id).is_none_or(|&(h, _)| tr.hits > h) { fed_cov.insert(*id, (tr.hits, *c)); }
            }
        }
    }
    let fed_cov: BTreeMap<UnitId, u32> = fed.iter().map(|(k, c)| (*k, *c)).chain(fed_cov.into_iter().filter(|(k, _)| !fed.contains_key(k)).map(|(k, (_, c))| (k, c))).collect();
    // Association against the picture as predicted for this second, in parallel (read-only):
    // each group's candidate contacts, best first.
    let cands: Vec<Vec<(f64, u32)>> = groups.par_iter().map(|g| candidates(pic, &grid, &wide, g, fed_cov.get(&g.src).copied(), fed.get(&g.src).copied())).collect();
    let mut found: Vec<Option<u32>> = cands.iter().map(|v| v.first().map(|x| x.1)).collect();
    // Ground vehicles (fix of 04/12/2026, P: one contact for a whole tank company): optical and
    // thermal sights see each vehicle on its own, so a ground contact they feed takes one object
    // per second (a radar image still lumps a column together).
    // Registry 46.6: likewise a located air group (one aircraft, or a raid of aircraft the
    // sensors do not resolve, `raids`): the group with more aircraft keeps the contact (a raid
    // keeps its number when one of its aircraft leaves it), then the nearer.
    // TA-06 (P, 28/12/2026): the contest is one assignment for the second, not one contact per
    // group: the pairs (group, contact within its gate) by aircraft in the group (more first), then
    // distance in units of the gate, then group and contact; each pair whose group and contact are
    // both free is kept. A group that loses its nearest contact takes its next one within the gate
    // instead of opening a new number (vehicles of a column seen by sights 100 m apart traded their
    // contacts and opened new ones every second); one left with none opens its own.
    // A located air contact too uncertain to tell aircraft apart is shared, as before.
    let shared = |g: &Group, c: u32| g.domain == super::sense::AIR && !resolved(g) && pic.tracks[&c].error > OWN_ERROR_MAX;
    let mut pairs: Vec<(usize, f64, usize, u32)> = Vec::new();
    for (k, (g, v)) in groups.iter().zip(&cands).enumerate() {
        if !distinct(g) || v.first().is_none_or(|&(_, c)| shared(g, c)) { continue; }
        for &(x, c) in v { if !shared(g, c) { pairs.push((g.members.len(), x, k, c)); } }
    }
    if !pairs.is_empty() {
        pairs.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
        let mut done: BTreeMap<usize, u32> = BTreeMap::new();
        let mut owned: BTreeSet<u32> = BTreeSet::new();
        for &(_, _, k, c) in &pairs {
            if done.contains_key(&k) || owned.contains(&c) { continue; }
            done.insert(k, c);
            owned.insert(c);
        }
        for (k, (g, v)) in groups.iter().zip(&cands).enumerate() {
            if !distinct(g) || v.first().is_none_or(|&(_, c)| shared(g, c)) { continue; }
            found[k] = done.get(&k).copied();
        }
    }
    // New contacts, in group order: a group left without a contact may join one opened earlier
    // in the same second (two sensors' fixes of one new object fall in separate groups only if
    // they come from two objects, but a formation does that).
    // TA-06: the groups kept on the contact their object fed lately although outside its gate
    // (`lost_lock`): that contact starts again from them.
    // Only when nothing else feeds that contact this second: a contact shared by two aircraft
    // would otherwise jump from one to the other; the group then opens its own, as before.
    let mut restart: Vec<bool> = groups.iter().zip(&found).map(|(g, f)| f.is_some_and(|c| score(&pic.tracks[&c], g).is_none_or(|x| x >= 1.0))).collect();
    let mut feeds: BTreeMap<u32, usize> = BTreeMap::new();
    for c in found.iter().flatten() { *feeds.entry(*c).or_default() += 1; }
    for (f, r) in found.iter_mut().zip(restart.iter_mut()) {
        if *r && f.is_some_and(|c| feeds[&c] > 1) { *f = None; *r = false; }
    }
    let mut fresh: Vec<(u32, &[Bearing])> = Vec::new();
    let mut assign: Vec<u32> = Vec::with_capacity(groups.len());
    for (g, f) in groups.iter().zip(found) {
        let c = match f {
            Some(c) => c,
            None => {
                // A ground vehicle never joins a contact opened by another object this second.
                let near = if distinct(g) { None } else {
                    fresh.iter().filter(|(_, b)| g.fix.is_some() || !heard_apart(b, &g.bearings, g.domain)).filter_map(|&(c, _)| score(&pic.tracks[&c], g).filter(|x| *x < 1.0).map(|x| (x, c))).min_by(|a, b| a.0.total_cmp(&b.0))
                };
                match near {
                    Some((_, c)) => c,
                    None => {
                        let c = provisional(pic);
                        pic.tracks.insert(c, new_track(c, g, t));
                        fresh.push((c, &g.bearings));
                        c
                    }
                }
            }
        };
        assign.push(c);
    }
    // Registry 24.39: an object whose measurement goes to a contact is no longer covered by the
    // others (one object per side has one group a second, so `latest` has one contact per object).
    let latest: BTreeMap<UnitId, u32> = groups.iter().zip(&assign).flat_map(|(g, c)| g.members.iter().map(move |id| (*id, *c))).collect();
    pic.tracks.par_iter_mut().for_each(|(c, tr)| {
        let other = |id: &UnitId| latest.get(id).is_some_and(|k| k != c);
        if tr.covered.iter().any(other) { tr.covered.retain(|id| !other(id)); }
    });
    // Updates: each contact takes its groups in their order; the contacts are independent, so
    // they run in parallel.
    let mut by_contact: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (k, c) in assign.iter().enumerate() { by_contact.entry(*c).or_default().push(k); }
    let mut work: Vec<(&mut Track, &Vec<usize>)> = pic.tracks.iter_mut().filter_map(|(c, tr)| by_contact.get(c).map(|v| (tr, v))).collect();
    work.par_iter_mut().for_each(|(tr, ks)| { for &k in ks.iter() { apply(tr, &groups[k], t, restart[k]); } });
    // TA-06: the contacts confirmed this second take their number, in order of their provisional one.
    let up: Vec<u32> = pic.tracks.range(PROVISIONAL..).filter(|(_, tr)| tr.hits >= 3).map(|(c, _)| *c).collect();
    for c in up {
        let mut tr = pic.tracks.remove(&c).expect("listed");
        pic.next_contact += 1;
        tr.contact = pic.next_contact;
        pic.tracks.insert(tr.contact, tr);
    }
}

/// TA-06 (P, 28/12/2026: some 380 contact numbers for thirty objects): a contact gets its number,
/// the one shown to the player, only when it is confirmed (three hits, `Picture::confirmed`); until
/// then it holds a provisional one from `PROVISIONAL` up, the lowest free, never shown, which a
/// measurement that was noise or a duplicate (dropped or merged within seconds) gives back. The
/// numbers shown then follow one another, one per contact the player could see.
pub const PROVISIONAL: u32 = 1 << 30;
fn provisional(pic: &Picture) -> u32 {
    let mut c = PROVISIONAL;
    for k in pic.tracks.range(PROVISIONAL..).map(|(k, _)| *k) { if k == c { c += 1; } else { break; } }
    c
}

/// How long (ticks) a sensor keeps its own track of an object between two detections, so that the
/// contact it fed takes the next detection first (step 3). Registry 46.5 (request of P,
/// 18/12/2026: a fighter at the edge of an AWACS's range came back under a new number every few
/// minutes): an air-search radar coasts its tracks over several missed sweeps, two minutes for an
/// aircraft (hypothesis H); half a minute for the other domains, as before.
fn continuity(domain: u8) -> u64 { ((if domain == super::sense::AIR { AIR_CONTINUITY_S } else { COAST_S }) / TICK_S) as u64 }

/// Registry 46.5: track continuity of an air-search radar between missed sweeps (s), hypothesis H.
const AIR_CONTINUITY_S: f64 = 120.0;

/// A group that is one object (or one raid) of its own: a ground vehicle seen by sights
/// (`resolved`), or a located air group (registry 46.6).
fn distinct(g: &Group) -> bool { resolved(g) || (g.domain == super::sense::AIR && g.fix.is_some()) }

/// A ground object seen by optical or thermal sights this second: told apart from its neighbours.
fn resolved(g: &Group) -> bool {
    g.domain == super::sense::LAND && g.kinds & (SensorKind::Visual.bit() | SensorKind::Infrared.bit()) != 0
}

/// Inverse-variance average of the fixes of a group.
fn close_fix(g: Option<&mut Group>, fixes: &mut Vec<(f64, f64, f64, f64)>) {
    let Some(g) = g else { fixes.clear(); return };
    if fixes.is_empty() { return; }
    let (mut w, mut la, mut lo, mut al) = (0.0, 0.0, 0.0, 0.0);
    let lon0 = fixes[0].1;
    for &(lat, lon, alt, s) in fixes.iter() {
        let k = 1.0 / sq(s);
        w += k;
        la += k * lat;
        lo += k * math::wrap_pi(lon - lon0);
        al += k * alt;
    }
    g.fix = Some((la / w, lon0 + lo / w, al / w, sqrt(1.0 / w)));
    fixes.clear();
}

/// Tracks within the gate, nearest first in units of the gate (ties to the lower contact number);
/// then the contact the object fed lately if it lost the object (`lost_lock`).
fn candidates(pic: &Picture, grid: &BTreeMap<(i32, i32), Vec<u32>>, wide: &[u32], g: &Group, hint: Option<u32>, named: Option<u32>) -> Vec<(f64, u32)> {
    // Sensor-level continuity: the sensors of a side keep their own track numbers, so the
    // contact fed by the same sensor track last second keeps it while it stays well inside its
    // gate. The full search runs otherwise.
    if let Some(c) = hint && let Some(tr) = pic.tracks.get(&c) && let Some(x) = score(tr, g) && x < 0.5 { return vec![(x, c)]; }
    let mut cands: Vec<u32> = wide.to_vec();
    let mut seen_cells: BTreeSet<(i32, i32)> = BTreeSet::new();
    let mut near = |lat: f64, lon: f64| {
        let (a, b) = cell(lat, lon);
        for da in -1..=1 {
            for db in -1..=1 {
                if seen_cells.insert((a + da, b + db)) && let Some(v) = grid.get(&(a + da, b + db)) { cands.extend(v.iter().copied()); }
            }
        }
    };
    if let Some((lat, lon, _, _)) = g.fix {
        near(lat, lon);
    } else if let Some(b) = g.bearings.first() {
        // Cells along the bearing, out to the reach of the sensor.
        let step = CELL * R_EARTH * math::cos(b.lat).max(0.3);
        let p = Plane::at(b.lat, b.lon);
        let n = ((g.reach.min(600_000.0) / step).ceil() as usize).max(1);
        for k in 0..=n {
            let r = k as f64 * step;
            let (lat, lon) = p.ll(r * math::sin(b.brg), r * math::cos(b.brg));
            near(lat, lon);
        }
    }
    cands.sort_unstable();
    cands.dedup();
    let mut out: Vec<(f64, u32)> = Vec::new();
    for c in cands {
        let Some(score) = score(&pic.tracks[&c], g) else { continue };
        // A confirmed contact is preferred to a tentative one (fewer than three hits).
        let score = if pic.tracks[&c].hits < 3 { 1.5 * score } else { score };
        if score < 1.0 { out.push((score, c)); }
    }
    // Stable sort on the score: equal scores stay in contact order.
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let Some(c) = named && !out.iter().any(|x| x.1 == c) && pic.tracks.get(&c).is_some_and(|tr| lost_lock(tr, g)) { out.push((f64::MAX, c)); }
    out
}

/// TA-06 (P, 28/12/2026: the same objects came back again and again under new numbers): a
/// measurement of an object outside the gate of the contact that object fed lately (`continuity`)
/// stays on that contact, which takes it as a new start (`apply`), instead of opening a new number
/// beside it while the old one coasts and is merged or dropped later: the sensor kept its own track
/// of the object, only the fused estimate lost it (a fighter evading between two radar looks).
/// A fix of the same domain; a bearing only when that contact does not hear another emitter apart
/// from it (two emitters stay two contacts). Planned targets keep their own rule.
fn lost_lock(tr: &Track, g: &Group) -> bool {
    !tr.planned() && (tr.sensed == 0 || tr.sensed == g.domain)
        && (g.fix.is_some() || !heard_apart(&tr.bearings, &g.bearings, g.domain))
}


/// Two passive measurements that cannot be one object: the same sensor hears them in directions
/// further apart than its accuracy and the object's own motion explain (TA-06, 28/12/2026: two
/// radars heard by one RC-135W fed one contact, on a false bearing halfway between the two, since a
/// contact on bearings only has a gate as wide as its guessed range).
fn heard_apart(kept: &[Bearing], new: &[Bearing], domain: u8) -> bool {
    new.iter().any(|b| kept.iter().rev().take_while(|k| b.t.0.saturating_sub(k.t.0) as f64 * TICK_S < BEARING_EVERY_S)
        .find(|k| R_EARTH * (k.lat - b.lat).abs() < APART_SAME_M && dist(k.lat, k.lon, b.lat, b.lon) < APART_SAME_M)
        .is_some_and(|k| {
            let dt = b.t.0.saturating_sub(k.t.0) as f64 * TICK_S;
            let moved = math::atan2(dist(k.lat, k.lon, b.lat, b.lon) + max_speed(domain) * dt, APART_NEAR_M);
            math::wrap_pi(b.brg - k.brg).abs() > GATE * sqrt(sq(b.sigma) + sq(k.sigma)) + moved
        }))
}
/// Two bearings taken within this distance (m) come from the same sensor (an aircraft moves on).
const APART_SAME_M: f64 = 1_000.0;
/// Closest range (m) at which the motion of the object and of the sensor is allowed for.
const APART_NEAR_M: f64 = 20_000.0;

/// Distance of a group from a track in units of the gate (below 1: inside), none if they
/// cannot be the same object (domain, reach, behind the sensor).
fn score(tr: &Track, g: &Group) -> Option<f64> {
    if tr.sensed != 0 && tr.sensed != g.domain { return None; }
    if g.fix.is_none() && heard_apart(&tr.bearings, &g.bearings, g.domain) { return None; }
    let pt = sq(0.5 * tr.error);
    Some(if let Some((lat, lon, _, s)) = g.fix {
        if !tr.solved {
            // A passive track: the fix must lie near one of its last bearings' lines.
            let b = tr.bearings.last()?;
            let r = dist(b.lat, b.lon, lat, lon);
            let off = math::wrap_pi(bearing_to(b.lat, b.lon, lat, lon) - b.brg);
            if math::cos(off) <= 0.0 { return None; }
            (r * math::sin(off)).abs() / (GATE * sqrt(sq(s) + sq(r * b.sigma)))
        } else {
            dist(tr.lat, tr.lon, lat, lon) / (GATE * sqrt(sq(s) + pt))
        }
    } else {
        let b = g.bearings.first().expect("a group has a measurement");
        let r = dist(b.lat, b.lon, tr.lat, tr.lon).max(1.0);
        if r > 1.2 * g.reach { return None; }
        let off = math::wrap_pi(bearing_to(b.lat, b.lon, tr.lat, tr.lon) - b.brg).abs();
        // Angular size of the track's error seen from the sensor (no more than a half-turn).
        let ang = math::atan2(0.5 * tr.error, r);
        off / (GATE * sqrt(sq(b.sigma) + sq(ang)))
    })
}

fn new_track(c: u32, g: &Group, t: Tick) -> Track {
    let (lat, lon, alt, error, solved) = match (g.fix, g.bearings.first()) {
        (Some((lat, lon, alt, s)), _) => (lat, lon, alt, 2.0 * s, true),
        (None, Some(b)) => {
            // On the bearing at a guessed range, the error as large as the guess.
            let r = 0.5 * g.reach.min(100_000.0);
            let (lat, lon) = Plane::at(b.lat, b.lon).ll(r * math::sin(b.brg), r * math::cos(b.brg));
            (lat, lon, 0.0, r, false)
        }
        _ => unreachable!("a group has a measurement"),
    };
    Track { contact: c, first: t, last: t, lat, lon, alt, hdg: 0.0, spd: 0.0, error, class: Class::Detected, domain: 0, by: 0, hits: 0,
            vn: 0.0, ve: 0.0, cpv: 0.0, cvv: sq(top_speed(g.domain)), fix: if solved { t } else { Tick(0) }, solved, sensed: g.domain, bearings: Vec::new(), src: g.src, covered: Default::default() }
}

/// `restart`: the group is outside the contact's gate but its object fed it lately (`lost_lock`):
/// a fix starts the estimate again from itself; a bearing leaves a contact located lately as it is
/// (not refreshed), and puts any other back on that bearing alone.
fn apply(tr: &mut Track, g: &Group, t: Tick, restart: bool) {
    // A planned target is a surveyed fixed site (`predict`): a measurement associated with it
    // refreshes it but neither moves it nor gives it another object (TA-05, 22/12/2026: bearings
    // of S-400 radars dragged the planned headquarters 13 to 60 km away and renamed it, so a
    // stand-off strike found nothing in its zone).
    let pin = tr.planned().then_some((tr.lat, tr.lon, tr.alt, tr.src, tr.sensed));
    let fresh = tr.hits == 0;
    // Registry 26.28 (c): what a lone bearing must not change on a located contact (below).
    let before = (tr.last, tr.src, tr.class, tr.domain, tr.covered.clone());
    tr.src = g.src;
    for id in &g.members { cover(tr, *id); }
    tr.last = t;
    tr.hits += 1;
    tr.by |= g.kinds;
    tr.sensed = g.domain;
    // Classification: the type from a passive signature (ESM) or a look (optics), the domain
    // after a few hits of any sensor.
    // Lot M30a (point 27.21): the domain is told after `CLASSIFY_HITS` hits over at least
    // `CLASSIFY_S` (it was the third hit, the one that shows the contact: "detected" was never seen).
    let level = if g.class > Class::Detected { g.class }
        else if tr.hits >= CLASSIFY_HITS && (t.0.saturating_sub(tr.first.0)) as f64 * TICK_S >= CLASSIFY_S { Class::Classified } else { Class::Detected };
    if level > tr.class { tr.class = level; }
    if tr.class >= Class::Classified { tr.domain = g.domain; }
    // Bearings are kept for the motion analysis: those of one observer over a few seconds are
    // averaged into one (a bearing tracker), whose error falls with the root of their number.
    let mut pushed = false;
    for b in &g.bearings {
        // Kept in time order: only the last few seconds need looking at.
        // Lot R4 (performance): the north-south gap alone already exceeds 200 m for most
        // observers; the exact distance is computed only for the others (same answer).
        let same = tr.bearings.iter_mut().rev().take_while(|k| (t.0 - k.t.0) as f64 * TICK_S < BEARING_EVERY_S)
            .find(|k| R_EARTH * (k.lat - b.lat).abs() * (1.0 - 1e-9) < 200.0 && dist(k.lat, k.lon, b.lat, b.lon) < 200.0);
        match same {
            Some(k) => {
                let n = f64::from(k.n);
                k.brg = math::wrap_tau(k.brg + math::wrap_pi(b.brg - k.brg) / (n + 1.0));
                k.sigma = k.sigma * sqrt(n) / sqrt(n + 1.0);
                k.n += 1;
            }
            None => {
                pushed = true;
                tr.bearings.push(*b);
                if tr.bearings.len() > BEARINGS_MAX { tr.bearings.remove(0); }
            }
        }
    }
    if restart && g.fix.is_none() {
        let held = tr.solved && tr.fix.0 > 0 && (t.0 - tr.fix.0) as f64 * TICK_S < FIX_HOLD_S;
        if held {
            (tr.last, tr.src, tr.class, tr.domain, tr.covered) = before;
        } else {
            // The old solution no longer fits: the motion analysis starts again from this bearing.
            let b = *g.bearings.first().expect("a group has a measurement");
            tr.bearings.retain(|k| k.t == t);
            if tr.bearings.is_empty() { tr.bearings.extend(g.bearings.iter().copied()); }
            let r = dist(b.lat, b.lon, tr.lat, tr.lon).clamp(1_000.0, g.reach.max(1_000.0));
            let (nlat, nlon) = Plane::at(b.lat, b.lon).ll(r * math::sin(b.brg), r * math::cos(b.brg));
            (tr.lat, tr.lon, tr.vn, tr.ve, tr.cpv, tr.cvv) = (nlat, nlon, 0.0, 0.0, 0.0, sq(top_speed(g.domain)));
            tr.error = tr.error.max(0.5 * r);
            tr.solved = false;
        }
    } else if let Some((lat, lon, alt, s)) = g.fix {
        if restart && tr.solved {
            // TA-06: the object found again outside the gate: the position starts again from the
            // fix; the velocity estimate is kept with its uncertainty (reset, poorer fixes of other
            // sensors in the next seconds threw it to the top speed and out of the gate again).
            tr.lat = lat;
            tr.lon = lon;
            tr.error = 2.0 * s;
            tr.cpv = 0.0;
        } else if fresh || !tr.solved || restart {
            // First fix (or the first after a passive phase): position, velocity unknown.
            tr.lat = lat;
            tr.lon = lon;
            tr.error = 2.0 * s;
            if fresh { tr.vn = 0.0; tr.ve = 0.0; }
            tr.cpv = 0.0;
            tr.cvv = sq(top_speed(g.domain));
        } else {
            // Kalman update, the same on both axes (isotropic fix).
            let (ppp, r) = (sq(0.5 * tr.error), sq(s));
            let (kp, kv) = (ppp / (ppp + r), tr.cpv / (ppp + r));
            let plane = Plane::at(tr.lat, tr.lon);
            let (rx, ry) = plane.xy(lat, lon);
            let (nlat, nlon) = plane.ll(kp * rx, kp * ry);
            tr.lat = nlat;
            tr.lon = nlon;
            tr.ve += kv * rx;
            tr.vn += kv * ry;
            tr.cvv -= kv * tr.cpv;
            tr.cpv *= 1.0 - kp;
            tr.error = 2.0 * sqrt((1.0 - kp) * ppp);
        }
        tr.alt = alt;
        tr.fix = t;
        tr.solved = true;
    } else if !g.bearings.is_empty() {
        let held = tr.solved && tr.fix.0 > 0 && (t.0 - tr.fix.0) as f64 * TICK_S < FIX_HOLD_S;
        if held && g.src != before.1 && objs_differ(&before.4, g) {
            // P, 20/12/2026 (TA-02): bearings of another emitter on a located contact (a Su-35
            // behind the Su-34 the contact holds) neither move it nor give it their object: the
            // contact kept its position and took the emitter 10 to 24 km away as its aircraft, and
            // missiles were fired at it on a range that was not the aircraft's.
            (tr.last, tr.src, tr.class, tr.domain, tr.covered) = before;
        } else if held {
            // Correction across the line of sight only.
            for b in &g.bearings {
                let r = dist(b.lat, b.lon, tr.lat, tr.lon).max(1.0);
                let bp = bearing_to(b.lat, b.lon, tr.lat, tr.lon);
                let cross = r * math::wrap_pi(b.brg - bp);
                let p = sq(0.5 * tr.error);
                let k = p / (p + sq(r * b.sigma));
                let (x, y) = (k * cross * math::cos(bp), -k * cross * math::sin(bp));
                let (nlat, nlon) = Plane::at(tr.lat, tr.lon).ll(x, y);
                tr.lat = nlat;
                tr.lon = nlon;
            }
        } else if tr.solved && pushed && tma(&tr.bearings, t, (tr.lat, tr.lon), g.reach)
            .is_none_or(|x| dist(x.0, x.1, tr.lat, tr.lon) > GATE * sqrt(sq(0.5 * x.4) + sq(0.5 * tr.error))) {
            // Registry 46.6 (P, 19/12/2026, tutorial 1): on a located contact, a motion analysis
            // that falls outside its gate (a fast aircraft seen by an ESM between two radar looks)
            // neither moves nor refreshes it: an old contact refreshed by such bearings drifted
            // tens of kilometres off its aircraft, which the radar then found under new numbers.
            (tr.last, tr.src, tr.class, tr.domain, tr.covered) = before;
        } else if !pushed && tr.solved {
            // Nothing new for the motion analysis: the solution runs on (prediction).
            // Registry 26.28 (c): such a bearing says nothing of where the object is, and may come
            // from another emitter on the same line far beyond (a bearing of an S-400 radar kept a
            // contact of a BMP-3 fresh for three hours, 155 km from the radar, under the radar's
            // name). It neither refreshes the contact nor changes its object or type: an old
            // position ages and is dropped as when nothing is seen.
            (tr.last, tr.src, tr.class, tr.domain, tr.covered) = before;
        } else if let Some((lat, lon, vn, ve, err)) = if pushed { tma(&tr.bearings, t, (tr.lat, tr.lon), g.reach) } else { None } {
            tr.lat = lat;
            tr.lon = lon;
            tr.vn = vn;
            tr.ve = ve;
            tr.error = err;
            tr.cpv = 0.0;
            tr.cvv = sq(0.1 * err / 60.0).max(1.0);
            tr.solved = true;
        } else {
            // No solution: the contact stays on the last bearing at its present range.
            let b = *g.bearings.first().expect("not empty");
            let r = dist(b.lat, b.lon, tr.lat, tr.lon).clamp(1_000.0, g.reach.max(1_000.0));
            let (nlat, nlon) = Plane::at(b.lat, b.lon).ll(r * math::sin(b.brg), r * math::cos(b.brg));
            tr.lat = nlat;
            tr.lon = nlon;
            tr.vn = 0.0;
            tr.ve = 0.0;
            tr.error = tr.error.max(0.5 * r);
            tr.solved = false;
        }
    }
    // No estimate beyond what the domain can do (a wrong association can throw the filter).
    let vmax = max_speed(g.domain);
    let v = sqrt(sq(tr.vn) + sq(tr.ve));
    if v > vmax { tr.vn *= vmax / v; tr.ve *= vmax / v; }
    tr.spd = sqrt(sq(tr.vn) + sq(tr.ve));
    tr.hdg = if tr.spd > 0.1 { math::wrap_tau(math::atan2(tr.ve, tr.vn)) } else { tr.hdg };
    if let Some((lat, lon, alt, src, sensed)) = pin {
        (tr.lat, tr.lon, tr.alt, tr.src, tr.sensed) = (lat, lon, alt, src, sensed);
        (tr.vn, tr.ve, tr.spd, tr.cpv, tr.cvv) = (0.0, 0.0, 0.0, 0.0, 0.0);
        tr.error = tr.error.min(PLANNED_ERROR);
        tr.solved = true;
    }
}

/// Target motion analysis of a list of bearings at `t`: position, velocity (north, east) and
/// error radius (2 sigma), or none if the geometry does not fix the target within half its
/// range. Two models:
/// - stationary, on the bearings of the last ten seconds from at least two places a kilometre
///   apart (a cross-fix by several sensors);
/// - constant velocity, on all the bearings kept once they span three minutes.
///
/// Pseudo-linear least squares for a start, then Gauss–Newton on the bearing residuals
/// (maximum likelihood), whose covariance gives the error: a single straight leg leaves the
/// range almost free, and the error says so.
fn tma(bs: &[Bearing], t: Tick, prev: (f64, f64), reach: f64) -> Option<(f64, f64, f64, f64, f64)> {
    let last = bs.last()?;
    let plane = Plane::at(last.lat, last.lon);
    let obs: Vec<(f64, f64, f64, f64, f64)> = bs.iter().map(|b| {
        let (x, y) = plane.xy(b.lat, b.lon);
        (x, y, b.brg, b.sigma, (b.t.0 as f64 - t.0 as f64) * TICK_S)
    }).collect();
    let (px, py) = plane.xy(prev.0, prev.1);
    let span = -obs[0].4;
    let mut best: Option<(f64, f64, f64, f64, f64)> = None;
    for moving in [false, true] {
        let used: Vec<_> = if moving {
            if obs.len() < 6 || span < 180.0 || own_manoeuvre(&obs) < MANOEUVRE_MIN { continue; }
            obs.clone()
        } else {
            let v: Vec<_> = obs.iter().copied().filter(|o| o.4 >= -10.0).collect();
            let spread = v.iter().any(|a| v.iter().any(|b| sq(a.0 - b.0) + sq(a.1 - b.1) > sq(1_000.0)));
            if !spread { continue; }
            v
        };
        let n = if moving { 4 } else { 2 };
        // Pseudo-linear start: cos b (x + vx τ − ox) − sin b (y + vy τ − oy) = 0, weighted by the
        // range of the previous estimate.
        let mut m = [[0.0f64; 4]; 4];
        let mut v = [0.0f64; 4];
        for &(ox, oy, b, s, tau) in &used {
            let (cb, sb) = (math::cos(b), math::sin(b));
            let row = [cb, -sb, cb * tau, -sb * tau];
            let rhs = cb * ox - sb * oy;
            let w = 1.0 / sq(sqrt(sq(px - ox) + sq(py - oy)).max(1_000.0) * s);
            for a in 0..n {
                v[a] += w * row[a] * rhs;
                for c in 0..n { m[a][c] += w * row[a] * row[c]; }
            }
        }
        let Some(inv) = invert(&m, n) else { continue };
        let mut x = [0.0f64; 4];
        for a in 0..n { for c in 0..n { x[a] += inv[a][c] * v[c]; } }
        // Gauss–Newton on the bearings themselves.
        let mut cov = None;
        for _ in 0..8 {
            let mut m = [[0.0f64; 4]; 4];
            let mut g = [0.0f64; 4];
            for &(ox, oy, b, s, tau) in &used {
                let (dx, dy) = (x[0] + x[2] * tau - ox, x[1] + x[3] * tau - oy);
                let r2 = (sq(dx) + sq(dy)).max(1.0);
                let res = math::wrap_pi(b - math::atan2(dx, dy));
                // ∂b/∂x = dy/r², ∂b/∂y = −dx/r²
                let row = [dy / r2, -dx / r2, dy / r2 * tau, -dx / r2 * tau];
                let w = 1.0 / sq(s);
                for a in 0..n {
                    g[a] += w * row[a] * res;
                    for c in 0..n { m[a][c] += w * row[a] * row[c]; }
                }
            }
            let Some(inv) = invert(&m, n) else { cov = None; break };
            let mut d = [0.0f64; 4];
            for a in 0..n { for c in 0..n { d[a] += inv[a][c] * g[c]; } }
            for a in 0..n { x[a] += d[a]; }
            cov = Some(inv);
            if sq(d[0]) + sq(d[1]) < 1.0 { break; }
        }
        let Some(cov) = cov else { continue };
        // The bearings must fit the solution (a false minimum near the observer does not).
        let chi2: f64 = used.iter().map(|&(ox, oy, b, s, tau)| sq(math::wrap_pi(b - math::atan2(x[0] + x[2] * tau - ox, x[1] + x[3] * tau - oy)) / s)).sum();
        if used.len() > n && chi2 / (used.len() - n) as f64 > 4.0 { continue; }
        // In front of the last bearing, within reach, at a sane speed.
        let (dx, dy) = (x[0] - obs.last().expect("not empty").0, x[1] - obs.last().expect("not empty").1);
        let range = sqrt(sq(dx) + sq(dy));
        if dx * math::sin(last.brg) + dy * math::cos(last.brg) <= 0.0 || range > 1.5 * reach.max(1_000.0) { continue; }
        if sqrt(sq(x[2]) + sq(x[3])) > 400.0 { continue; }
        let err = 2.0 * sqrt((cov[0][0] + cov[1][1]).max(0.0));
        if !err.is_finite() || err > 0.3 * range.max(1_000.0) { continue; }
        if best.is_none_or(|b| err < b.4) {
            let (lat, lon) = plane.ll(x[0], x[1]);
            best = Some((lat, lon, x[3], x[2], err));
        }
    }
    best
}

/// How far (m) the observers stray from a single straight leg at constant speed: zero for one
/// ship that holds its course, whose bearings cannot give the range of a moving target (the
/// target could be anywhere along the line of sight with a matching velocity).
fn own_manoeuvre(obs: &[(f64, f64, f64, f64, f64)]) -> f64 {
    let n = obs.len() as f64;
    let (mt, mx, my) = obs.iter().fold((0.0, 0.0, 0.0), |a, o| (a.0 + o.4 / n, a.1 + o.0 / n, a.2 + o.1 / n));
    let stt: f64 = obs.iter().map(|o| sq(o.4 - mt)).sum();
    if stt <= 0.0 { return 0.0; }
    let vx = obs.iter().map(|o| (o.4 - mt) * (o.0 - mx)).sum::<f64>() / stt;
    let vy = obs.iter().map(|o| (o.4 - mt) * (o.1 - my)).sum::<f64>() / stt;
    obs.iter().map(|o| sqrt(sq(o.0 - mx - vx * (o.4 - mt)) + sq(o.1 - my - vy * (o.4 - mt)))).fold(0.0, f64::max)
}

/// Inverse of the leading n×n block (Gauss–Jordan with partial pivoting), none if singular.
fn invert(m: &[[f64; 4]; 4], n: usize) -> Option<[[f64; 4]; 4]> {
    let mut a = *m;
    let mut inv = [[0.0f64; 4]; 4];
    for (i, row) in inv.iter_mut().enumerate().take(n) { row[i] = 1.0; }
    let scale = (0..n).map(|i| a[i][i].abs()).fold(0.0, f64::max);
    if scale <= 0.0 { return None; }
    for col in 0..n {
        let p = (col..n).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))?;
        if a[p][col].abs() < 1e-12 * scale { return None; }
        a.swap(col, p);
        inv.swap(col, p);
        let d = a[col][col];
        for k in 0..n { a[col][k] /= d; inv[col][k] /= d; }
        for r in 0..n {
            if r == col { continue; }
            let f = a[r][col];
            if f == 0.0 { continue; }
            for k in 0..n { a[r][k] -= f * a[col][k]; inv[r][k] -= f * inv[col][k]; }
        }
    }
    Some(inv)
}

#[cfg(test)]
mod merge_tests {
    use super::*;
    use super::super::sense::SURFACE;

    fn track(c: u32, lat: f64, lon: f64, error: f64, last: Tick, hits: u32) -> Track {
        Track { contact: c, first: Tick(0), last, lat, lon, alt: 0.0, hdg: 0.0, spd: 10.0, error, class: Class::Identified, domain: SURFACE,
                by: 0, hits, vn: 0.0, ve: -10.0, cpv: 0.0, cvv: 1.0, fix: last, solved: true, sensed: SURFACE, bearings: Vec::new(), src: UnitId(4), covered: Default::default() }
    }

    /// Lot P10.108 bis: the old contact of a ship that turned coasts 900 m away with a 610 m
    /// error; the new one is fed. One contact remains, under the old number, at the new position.
    #[test]
    fn a_coasting_duplicate_is_merged_into_the_fed_contact() {
        let t = Tick(60_000);
        let lat = 55.55 * math::DEG;
        let lon = 17.6 * math::DEG;
        let off = 900.0 / (R_EARTH * math::cos(lat));
        let mut pic = Picture::default();
        pic.tracks.insert(2, track(2, lat, lon + off, 610.0, Tick(t.0 - 9_200), 329));
        pic.tracks.insert(3, track(3, lat, lon, 42.0, t, 91));
        // P, 21/12/2026: the merge is reported (kept, dropped), for the missiles aimed at 3.
        assert_eq!(merge_duplicates(&mut pic, t, &BTreeMap::new()), vec![(2, 3)]);
        assert_eq!(pic.tracks.len(), 1);
        let k = &pic.tracks[&2];
        assert_eq!(k.last, t);
        assert!((k.lon - lon).abs() < 1e-12 && (k.error - 42.0).abs() < 1e-9);
    }

    /// Two ships fed in the same second, 900 m apart with small errors, stay two contacts.
    #[test]
    fn two_fed_ships_close_together_stay_apart() {
        let t = Tick(60_000);
        let lat = 55.55 * math::DEG;
        let lon = 17.6 * math::DEG;
        let off = 900.0 / (R_EARTH * math::cos(lat));
        let mut pic = Picture::default();
        pic.tracks.insert(2, track(2, lat, lon + off, 610.0, t, 329));
        pic.tracks.insert(3, track(3, lat, lon, 42.0, t, 91));
        merge_duplicates(&mut pic, t, &BTreeMap::new());
        assert_eq!(pic.tracks.len(), 2);
    }
}

#[cfg(test)]
mod cover_tests {
    //! Registry 24.39: the objects a contact covers, and its hand-over when its object dies.
    use super::*;
    use super::super::sense::LAND;

    const LAT: f64 = 55.0 * math::DEG;
    const LON: f64 = 20.0 * math::DEG;
    /// Latitude offset of `m` metres north.
    fn north(m: f64) -> f64 { LAT + m / R_EARTH }

    fn obj(lat: f64, alive: bool) -> Obj { Obj { alive, side: 1, lat, lon: LON, alt: 0.0, domain: LAND, platform: 7 } }
    fn fix(id: u32, lat: f64) -> Seen {
        Seen { side: 0, observer: UnitId(1), target: UnitId(id), kind: SensorKind::Radar, domain: LAND, class: Class::Detected,
               meas: Meas::Fix { lat, lon: LON, alt: 0.0, sigma: 100.0 } }
    }
    fn track(src: u32, error: f64, covered: &[u32]) -> Track {
        Track { contact: 1, first: Tick(0), last: Tick(1000), lat: LAT, lon: LON, alt: 0.0, hdg: 0.0, spd: 0.0, error, class: Class::Classified,
                domain: LAND, by: 0, hits: 20, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 1.0, fix: Tick(1000), solved: true, sensed: LAND,
                bearings: Vec::new(), src: UnitId(src), covered: covered.iter().map(|&i| UnitId(i)).collect() }
    }
    fn picture_with(tr: Track) -> Picture {
        let mut pic = Picture::default();
        pic.tracks.insert(1, tr);
        pic.next_contact = 1;
        pic
    }

    /// A ground radar lumps a column of five vehicles 40 m apart into one contact, which covers
    /// all five; when the vehicle it follows is destroyed it stays on the column.
    #[test]
    fn a_radar_contact_over_a_column_stays_on_it_when_its_vehicle_dies() {
        let mut objs: BTreeMap<UnitId, Obj> = (10..15).map(|i| (UnitId(i), obj(north(40.0 * f64::from(i - 10)), true))).collect();
        let mut pics = Pictures::default();
        for s in 1..=20u64 {
            let seen: Vec<Seen> = objs.iter().map(|(id, o)| fix(id.0, o.lat)).collect();
            update(&mut pics, seen, Tick(100 * s), &objs);
        }
        let pic = &pics.0[&0];
        assert_eq!(pic.tracks.len(), 1, "{pic:?}");
        let (&c, tr) = pic.tracks.iter().next().unwrap();
        assert_eq!(tr.covered, (10..15).map(UnitId).collect::<BTreeSet<_>>());
        let dead = tr.src;
        objs.get_mut(&dead).unwrap().alive = false;
        // The destroyed vehicle is seen no more; one second without any detection.
        update(&mut pics, Vec::new(), Tick(2100), &objs);
        let tr = &pics.0[&0].tracks[&c];
        assert_ne!(tr.src, dead);
        assert!(tr.covered.contains(&tr.src) && !tr.covered.contains(&dead) && tr.covered.len() == 4, "{tr:?}");
        for s in 22..=30u64 {
            let seen: Vec<Seen> = objs.iter().filter(|(_, o)| o.alive).map(|(id, o)| fix(id.0, o.lat)).collect();
            update(&mut pics, seen, Tick(100 * s), &objs);
        }
        assert_eq!(pics.0[&0].tracks.keys().copied().collect::<Vec<_>>(), vec![c]);
    }

    /// The hand-over goes to a covered object even outside the association gate, before a nearer
    /// object it never covered.
    #[test]
    fn a_covered_object_is_taken_before_an_uncovered_one_in_the_gate() {
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, false)), (UnitId(11), obj(north(600.0), true)), (UnitId(20), obj(north(50.0), true))].into();
        let mut pic = picture_with(track(10, 40.0, &[10, 11]));
        reattach(&mut pic, 0, &objs);
        assert_eq!(pic.tracks[&1].src, UnitId(11));
        assert_eq!(pic.tracks[&1].class, Class::Classified);
        // A covered object held by another confirmed contact is left to it: the gate rule applies.
        let mut pic = picture_with(track(10, 40.0, &[10, 11]));
        pic.tracks.insert(2, Track { contact: 2, ..track(11, 40.0, &[11]) });
        reattach(&mut pic, 0, &objs);
        assert_eq!(pic.tracks[&1].src, UnitId(20));
        assert!(pic.tracks[&1].covered.contains(&UnitId(20)));
    }

    /// A contact that covered only its own object behaves as before: passed to a living object
    /// within its gate, or dropped when there is none.
    #[test]
    fn a_lone_target_destroyed_behaves_as_before() {
        let near: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, false)), (UnitId(20), obj(north(50.0), true))].into();
        for covered in [&[10][..], &[]] {
            let mut pic = picture_with(track(10, 40.0, covered));
            reattach(&mut pic, 0, &near);
            assert_eq!(pic.tracks[&1].src, UnitId(20));
        }
        let far: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, false)), (UnitId(20), obj(north(600.0), true))].into();
        let mut pic = picture_with(track(10, 40.0, &[10]));
        predict(&mut pic, 0, Tick(1100), &far);
        assert!(pic.tracks.is_empty());
    }

    /// TA-05 (22/12/2026): a planned target (a surveyed fixed site) keeps its place and its
    /// object when the bearings of another emitter 1.5 km away (a Tor beside a headquarters),
    /// cross-fixed by two listeners 250 km off with a wide error, are associated with it.
    #[test]
    fn a_planned_target_is_not_moved_by_another_emitters_bearings() {
        use super::super::sense::PLANNED_HITS;
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, true)), (UnitId(20), obj(north(1_500.0), true))].into();
        let mut pics = Pictures::default();
        pics.0.insert(0, picture_with(Track { hits: PLANNED_HITS, error: PLANNED_ERROR, fix: Tick(0), class: Class::Identified, ..track(10, 40.0, &[]) }));
        let esm = |observer: u32, lon: f64| {
            let lat = north(-250_000.0);
            let brg = bearing_to(lat, lon, north(1_500.0), LON);
            Seen { side: 0, observer: UnitId(observer), target: UnitId(20), kind: SensorKind::Esm, domain: LAND, class: Class::Detected,
                   meas: Meas::Bearing { lat, lon, brg, sigma: 0.01, reach: 400_000.0 } }
        };
        let east = 20_000.0 / (R_EARTH * math::cos(LAT));
        for s in 1..=30u64 {
            update(&mut pics, vec![esm(1, LON - east), esm(2, LON + east)], Tick(100 * s), &objs);
        }
        let tr = &pics.0[&0].tracks[&1];
        assert!(tr.planned());
        assert_eq!(tr.src, UnitId(10));
        assert!(dist(tr.lat, tr.lon, LAT, LON) < 1.0 && tr.error <= PLANNED_ERROR, "{tr:?}");
    }

    /// TA-06 (28/12/2026): one listening aircraft hears two radars 23° apart: two contacts on their own
    /// bearings, not one halfway; a second aircraft then locates both within a few seconds.
    #[test]
    fn two_emitters_heard_by_one_sensor_make_two_contacts() {
        let east = |m: f64| LON + m / (R_EARTH * math::cos(LAT));
        let at = [(UnitId(10), LAT, LON), (UnitId(11), north(-10_000.0), east(50_000.0))];
        let objs: BTreeMap<UnitId, Obj> = at.iter().map(|&(id, lat, lon)| (id, Obj { alive: true, side: 1, lat, lon, alt: 0.0, domain: LAND, platform: id.0 })).collect();
        let hear = |observer: u32, lon: f64| {
            let lat = north(-120_000.0);
            at.map(|(target, a, o)| Seen { side: 0, observer: UnitId(observer), target, kind: SensorKind::Esm, domain: LAND, class: Class::Identified,
                meas: Meas::Bearing { lat, lon, brg: bearing_to(lat, lon, a, o), sigma: 0.0175, reach: 500_000.0 } })
        };
        let mut pics = Pictures::default();
        for s in 1..=30u64 { update(&mut pics, hear(1, LON).to_vec(), Tick(100 * s), &objs); }
        let pic = &pics.0[&0];
        assert_eq!(pic.tracks.len(), 2);
        for (id, a, o) in at {
            let tr = pic.track_of(id).unwrap();
            let b = tr.bearings.last().unwrap();
            assert!(!tr.solved && (b.brg - bearing_to(b.lat, b.lon, a, o)).abs() < 1e-6, "{tr:?}");
        }
        for s in 31..=60u64 {
            let mut seen = hear(1, LON).to_vec();
            seen.extend(hear(2, east(90_000.0)));
            seen.sort_by_key(|x| x.target);
            update(&mut pics, seen, Tick(100 * s), &objs);
        }
        for (id, a, o) in at {
            let tr = pics.0[&0].track_of(id).unwrap();
            assert!(tr.solved && dist(tr.lat, tr.lon, a, o) < 3_000.0, "{tr:?}");
        }
    }

    /// An object whose measurement goes to another contact leaves the set of the first; the set
    /// never holds more than `COVER_MAX` objects.
    #[test]
    fn the_covered_set_follows_the_association_and_is_bounded() {
        let mut tr = track(0, 40.0, &[]);
        for i in 0..100 { cover(&mut tr, UnitId(i)); }
        assert_eq!(tr.covered.len(), COVER_MAX);
        assert_eq!(tr.covered.iter().next_back(), Some(&UnitId(COVER_MAX as u32 - 1)));
        // Two vehicles 3 km apart: two contacts, each covering its own.
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, true)), (UnitId(11), obj(north(3000.0), true))].into();
        let mut pics = Pictures::default();
        for s in 1..=5u64 { update(&mut pics, vec![fix(10, LAT), fix(11, north(3000.0))], Tick(100 * s), &objs); }
        let pic = &pics.0[&0];
        assert_eq!(pic.tracks.len(), 2);
        assert!(pic.tracks.values().all(|t| t.covered.len() == 1 && t.covered.contains(&t.src)));
        // The second one's measurement now falls on the first contact: it moves into its set.
        let (c1, c2) = (pic.track_of(UnitId(10)).unwrap().contact, pic.track_of(UnitId(11)).unwrap().contact);
        update(&mut pics, vec![fix(10, LAT), fix(11, north(20.0))], Tick(600), &objs);
        let pic = &pics.0[&0];
        assert_eq!(pic.tracks[&c1].covered, [UnitId(10), UnitId(11)].into());
        assert!(pic.tracks[&c2].covered.is_empty());
    }
}

#[cfg(test)]
mod number_tests {
    //! TA-06 (P, 28/12/2026): an object seen again, or by another sensor, keeps its contact number.
    use super::*;
    use super::super::sense::{AIR, LAND};

    const LAT: f64 = 55.0 * math::DEG;
    const LON: f64 = 20.0 * math::DEG;
    fn north(m: f64) -> f64 { LAT + m / R_EARTH }
    fn obj(lat: f64, domain: u8) -> Obj { Obj { alive: true, side: 1, lat, lon: LON, alt: 0.0, domain, platform: 7 } }
    fn seen(id: u32, lat: f64, kind: SensorKind, domain: u8, sigma: f64) -> Seen {
        Seen { side: 0, observer: UnitId(1), target: UnitId(id), kind, domain, class: Class::Detected,
               meas: Meas::Fix { lat, lon: LON, alt: if domain == AIR { 8_000.0 } else { 0.0 }, sigma } }
    }
    fn run(pics: &mut Pictures, from: u64, to: u64, objs: &BTreeMap<UnitId, Obj>, f: &dyn Fn(u64) -> Vec<Seen>) {
        for s in from..=to { update(pics, f(s), Tick(100 * s), objs); }
    }

    /// Reports of an object destroyed since they were made (delayed by the networks) open nothing:
    /// a destroyed radar used up a number a second for a minute.
    #[test]
    fn reports_of_a_destroyed_object_open_no_contact() {
        let mut objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, LAND))].into();
        let mut pics = Pictures::default();
        run(&mut pics, 1, 5, &objs, &|_| vec![seen(10, LAT, SensorKind::Radar, LAND, 100.0)]);
        assert_eq!((pics.0[&0].tracks.len(), pics.0[&0].next_contact), (1, 1));
        objs.get_mut(&UnitId(10)).unwrap().alive = false;
        run(&mut pics, 6, 60, &objs, &|_| vec![seen(10, LAT, SensorKind::Radar, LAND, 100.0)]);
        assert!(pics.0[&0].tracks.is_empty());
        assert_eq!(pics.0[&0].next_contact, 1);
    }

    /// A fighter jinks out of the gate of its contact between two looks of the radar tracking it:
    /// the contact follows it under its number (it opened a new one every few seconds).
    #[test]
    fn an_aircraft_outside_the_gate_of_its_contact_keeps_its_number() {
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, AIR))].into();
        let mut pics = Pictures::default();
        run(&mut pics, 1, 20, &objs, &|_| vec![seen(10, LAT, SensorKind::Radar, AIR, 100.0)]);
        let c = pics.0[&0].track_of(UnitId(10)).unwrap().contact;
        // 15 km away all at once: far outside a gate of a few hundred metres.
        run(&mut pics, 21, 30, &objs, &|_| vec![seen(10, north(15_000.0), SensorKind::Radar, AIR, 100.0)]);
        let pic = &pics.0[&0];
        assert_eq!(pic.tracks.len(), 1, "{pic:?}");
        let tr = &pic.tracks[&c];
        assert!(dist(tr.lat, tr.lon, north(15_000.0), LON) < 500.0, "{tr:?}");
        assert_eq!(pic.next_contact, 1);
    }

    /// Another aircraft appearing outside the gate of a contact it never fed still opens its own.
    #[test]
    fn another_aircraft_outside_the_gate_opens_its_own_contact() {
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, AIR)), (UnitId(11), obj(north(15_000.0), AIR))].into();
        let mut pics = Pictures::default();
        run(&mut pics, 1, 20, &objs, &|_| vec![seen(10, LAT, SensorKind::Radar, AIR, 100.0)]);
        run(&mut pics, 21, 30, &objs, &|_| vec![seen(11, north(15_000.0), SensorKind::Radar, AIR, 100.0)]);
        assert_eq!(pics.0[&0].next_contact, 2);
        assert_ne!(pics.0[&0].track_of(UnitId(11)).unwrap().contact, 1);
    }

    /// Two vehicles 40 m apart, both nearest the same of two contacts within their gates, seen by
    /// sights (each its own contact): the second takes the other contact instead of a new number.
    #[test]
    fn a_vehicle_that_loses_its_nearest_contact_takes_the_next_one() {
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(north(20.0), LAND)), (UnitId(11), obj(north(60.0), LAND)), (UnitId(99), obj(north(90_000.0), LAND))].into();
        let mut pics = Pictures::default();
        let pic = pics.0.entry(0).or_default();
        for (c, m) in [(1u32, 0.0), (2, 200.0)] {
            pic.tracks.insert(c, Track { contact: c, first: Tick(0), last: Tick(100), lat: north(m), lon: LON, alt: 0.0, hdg: 0.0, spd: 0.0, error: 300.0,
                class: Class::Classified, domain: LAND, by: 0, hits: 20, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 1.0, fix: Tick(100), solved: true, sensed: LAND,
                bearings: Vec::new(), src: UnitId(99), covered: Default::default() });
        }
        pic.next_contact = 2;
        update(&mut pics, vec![seen(10, north(20.0), SensorKind::Infrared, LAND, 20.0), seen(11, north(60.0), SensorKind::Infrared, LAND, 20.0)], Tick(200), &objs);
        let pic = &pics.0[&0];
        assert_eq!((pic.tracks.len(), pic.next_contact), (2, 2), "{pic:?}");
        assert_eq!((pic.tracks[&1].src, pic.tracks[&2].src), (UnitId(10), UnitId(11)));
    }

    /// A vehicle whose latest measurement went into a contact that names another vehicle (a radar
    /// lumping a column) is measured again into that contact, not into a nearer one.
    #[test]
    fn a_covered_vehicle_stays_in_the_contact_it_fed() {
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(north(100.0), LAND)), (UnitId(98), obj(north(-90_000.0), LAND)), (UnitId(99), obj(north(90_000.0), LAND))].into();
        let mut pics = Pictures::default();
        let pic = pics.0.entry(0).or_default();
        for (c, m, src) in [(1u32, 0.0, 98), (2, 200.0, 99)] {
            pic.tracks.insert(c, Track { contact: c, first: Tick(0), last: Tick(100), lat: north(m), lon: LON, alt: 0.0, hdg: 0.0, spd: 0.0, error: 600.0,
                class: Class::Classified, domain: LAND, by: 0, hits: 20, vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 1.0, fix: Tick(100), solved: true, sensed: LAND,
                bearings: Vec::new(), src: UnitId(src), covered: if c == 2 { [UnitId(99), UnitId(10)].into() } else { [UnitId(98)].into() } });
        }
        pic.next_contact = 2;
        // Slightly nearer contact 1, well inside the gate of contact 2.
        update(&mut pics, vec![seen(10, north(90.0), SensorKind::Radar, LAND, 100.0)], Tick(200), &objs);
        assert_eq!(pics.0[&0].tracks[&2].src, UnitId(10));
        assert_eq!(pics.0[&0].tracks[&1].src, UnitId(98));
    }

    /// A fix never confirmed (noise, or a duplicate merged within seconds) uses up no number: the
    /// numbers shown follow one another.
    #[test]
    fn a_contact_gets_its_number_when_confirmed() {
        let objs: BTreeMap<UnitId, Obj> = [(UnitId(10), obj(LAT, LAND)), (UnitId(11), obj(north(50_000.0), LAND))].into();
        let mut pics = Pictures::default();
        update(&mut pics, vec![seen(11, north(50_000.0), SensorKind::Radar, LAND, 100.0)], Tick(100), &objs);
        let pic = &pics.0[&0];
        assert_eq!((pic.next_contact, pic.tracks.keys().copied().collect::<Vec<_>>()), (0, vec![PROVISIONAL]));
        assert_eq!(pic.confirmed().count(), 0);
        // Not seen again: dropped after half a minute; the other object is confirmed as number 1.
        run(&mut pics, 2, 40, &objs, &|_| vec![seen(10, LAT, SensorKind::Radar, LAND, 100.0)]);
        let pic = &pics.0[&0];
        assert_eq!(pic.tracks.keys().copied().collect::<Vec<_>>(), vec![1]);
        assert_eq!((pic.tracks[&1].contact, pic.tracks[&1].src, pic.next_contact), (1, UnitId(10), 1));
    }
}
