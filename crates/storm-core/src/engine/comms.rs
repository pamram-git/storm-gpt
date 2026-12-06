//! Command networks and the transmitted tactical picture (lot P7.2 to P7.4).
//!
//! **Networks** (P7.2), recomputed every `NET_EVERY_S` seconds. Two units of a side are linked
//! when they share a means of the same family (voice radios together, each tactical data link
//! with itself, satellite terminals together) and the link holds:
//! - a line-of-sight means (VHF, UHF, SHF, most data links): within the shorter of the two ranges,
//!   within the radio horizon (4/3 earth, same formula as the radar) and, between two ground
//!   units, not masked by the relief and the cover;
//! - a ground-wave means (combat net radio in low VHF whose published planning range already
//!   reaches past the geometric radio horizon by diffraction, lot P10 lot 66): within the
//!   shorter of the two ranges, without horizon or relief test, when both ends carry one;
//! - an HF means (beyond the line of sight) or a satellite terminal: every unit carrying it is
//!   reached through a hub of the side, without distance limit. A submarine talks only at the
//!   surface or at periscope depth (above 20 m).
//! - the radars, launchers and command post of one air-defence battery are always linked to each
//!   other within 40 km (cable or fire-control radio; decision G5 of P7).
//!
//! A link keeps the lower quality and the longer latency of its two ends. The side network is the
//! largest connected group; its *root* is the member with the best means (then a relay, then the
//! lowest id). Each member gets the best quality of a path to the root, then the shortest delay
//! at that quality (sum of the latencies of the hops). A side without any means fitted is not
//! networked and keeps the perfect sharing of lot P4.
//!
//! **Transmitted picture** (P7.3, decision 2a). A detection made by a member of the side network
//! reaches the side picture after the delay of its path, its error grown by the distance the
//! object may have moved meanwhile; a link that passes only a general location (voice) widens a
//! fix to at least 1 km. A detection made by a unit outside the network stays local: the unit
//! remembers what it saw itself for `LOCAL_KEEP_S`.
//!
//! **Engagement** (P7.3, P7.4): a networked unit engages a contact it saw itself recently, or one
//! it receives over a link passing a tactical picture; a missile that needs a fire-control channel
//! fires on a remote contact only over a link of off-board air-defence quality (CEC), otherwise on
//! a target held by its own battery. A missile with a command datalink is updated in flight only
//! while its launcher lives and holds the link (range and horizon); a missile known to have none
//! flies to the point it was fired at and searches there.

use super::sense::{self, Seen, LAND, SUBSURFACE};
use super::{Unit, UnitId};
use crate::math::{self, R_EARTH};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The networks are recomputed every this many seconds.
pub const NET_EVERY_S: u64 = 5;
/// A unit remembers its own detections this long (s): its local picture.
pub const LOCAL_KEEP_S: f64 = 30.0;
/// Members of one battery are linked within this distance (m).
pub const BATTERY_LINK: f64 = 40_000.0;
/// Antenna height of a ground unit (m) for the radio horizon and the masking.
const GROUND_ANTENNA: f64 = 3.0;
/// Largest height of a partner considered when searching the neighbours of a unit (m).
const PARTNER_MAX_HEIGHT: f64 = 12_000.0;
/// Grid cell used to find the partners of a unit (rad, about 55 km).
const CELL: f64 = 0.5 * math::DEG;

/// What a communication means is for (copy of the base's role, lot P7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CommRole { Voice, TacticalLink, Satcom, WeaponLink, Sonobuoy, Other }

/// Quality grades (imported comm quality code): 0 none, 1 general location, 2 tactical picture,
/// 3 off-board air defence (CEC), 4 remote ballistic-missile defence, 5 full-motion video.
pub const Q_GENERAL: u8 = 1;
pub const Q_PICTURE: u8 = 2;
pub const Q_AAW: u8 = 3;

/// Delay of one hop (s) by latency grade (imported comm latency code): none, slow, normal (voice
/// report), fast (Link 11 cycle), near-instant (Link 16, CEC), ballistic-missile defence.
/// Lot M30a (point 27.22): grade "none" is no latency (it was the normal 60 s); the compiled base
/// gives every means the normal grade, so nothing changes in play.
pub fn hop_delay(latency: u8) -> f64 { [0.0, 300.0, 60.0, 12.0, 4.0, 1.0][latency.min(5) as usize] }

/// Family of the operator link of a drone (lot P10.104, decision of P, 24/11/2026): a drone that
/// carries no means of its own in the base talks to its operator, whose ground data terminal stands
/// with the friendly forces. The link joins the drone to any unit of its side carrying a networking
/// means, in line of sight within `OPERATOR_RANGE`, and to the other drones on the same terms.
pub const OPERATOR_FAMILY: u32 = u32::MAX;
/// Range of the operator link (m): line of sight to the ground terminal, "< 300 km" published for
/// the Bayraktar TB2 (lot P10.104).
pub const OPERATOR_RANGE: f64 = 300_000.0;

/// The operator link of a drone (lot P10.104): a tactical data link passing the picture and the
/// video at once (quality 2, near-instant), C band, encrypted.
pub fn operator_link() -> CommModel {
    CommModel { name: "Liaison de l'opérateur (drone)".into(), role: CommRole::TacticalLink, family: OPERATOR_FAMILY, range: OPERATOR_RANGE,
        quality: Q_PICTURE, latency: 4, beyond_los: false, secure: true, jam_resistant: false, lpi: false, band: (4.4e9, 5.85e9), ground_wave: false }
}

/// Family of the military satellite terminals (lot P11.6.c): they reach the side's hub only
/// under the coverage of a communications satellite of the side (lot P11.6.b). The commercial
/// terminals (Starlink, family 2) keep their link (statistical coverage in P11.6.d).
pub const MILSATCOM_FAMILY: u32 = 3;

/// Family of the satellite operator link of a drone (lot P10.112, decision of P, 25/11/2026): a
/// drone steered through a satellite constellation (the Magura V5 by Starlink) stays joined to its
/// side wherever it is, through a hub that its ground control station reaches.
pub const OPERATOR_SAT_FAMILY: u32 = u32::MAX - 1;

/// The satellite operator link of a drone (lot P10.112): picture and video at once (quality 2),
/// no distance limit, through the side's ground control station.
pub fn operator_satellite_link() -> CommModel {
    CommModel { name: "Liaison satellite de l'opérateur (drone)".into(), role: CommRole::Satcom, family: OPERATOR_SAT_FAMILY, range: 0.0,
        quality: Q_PICTURE, latency: 4, beyond_los: false, secure: true, jam_resistant: false, lpi: false, band: (1.07e10, 1.27e10), ground_wave: false }
}

/// Family of the military satellite operator link of a drone (lot P11.6.f): a drone whose only
/// means are military satellite terminals (MQ-9A, Akinci) is steered through them, under the
/// coverage of its side's communications satellites.
pub const OPERATOR_MILSAT_FAMILY: u32 = u32::MAX - 2;

/// The military satellite operator link of a drone (lot P11.6.f): as the Starlink one, X band.
pub fn operator_milsat_link() -> CommModel {
    CommModel { name: "Liaison satellite militaire de l'opérateur (drone)".into(), role: CommRole::Satcom, family: OPERATOR_MILSAT_FAMILY, range: 0.0,
        quality: Q_PICTURE, latency: 4, beyond_los: false, secure: true, jam_resistant: false, lpi: false, band: (7.25e9, 8.4e9), ground_wave: false }
}

/// Family of the radio control link of an FPV drone (lot P17, point 24.19): the operator steers it
/// over a radio in the 0.9 GHz band (868 and 915 MHz control links), with the video in return; an
/// operator link (it joins the drone to the units of its side carrying a networking means, its
/// ground station standing with them), in line of sight, jammable, of short range.
pub const OPERATOR_FPV_FAMILY: u32 = u32::MAX - 3;
/// Range of the FPV radio link (m): about 10 km (RUSI, 2024; 4 to 8 km on the GUR sheets of the
/// Russian FPV drones).
pub const FPV_RADIO_RANGE: f64 = 10_000.0;
/// Radiated power of an FPV control radio (W): 1 W, the top setting of the usual control links
/// (hypothesis), against the 200 W assumed for a data link terminal.
pub const FPV_RADIO_TX: f64 = 1.0;
/// Family of the fibre-optic control link of a drone (lot P17, point 24.19): the drone unspools an
/// optical fibre to its operator. Not jammable, not heard by ESM, no line of sight needed; the
/// length of the fibre bounds its range.
pub const OPERATOR_FIBER_FAMILY: u32 = u32::MAX - 4;
/// Fibre length (m) of a drone that publishes none: 10 km, the range RUSI gave in 2024 (the
/// Atlantic Council reports more than 30 km since; spools of 10 to 40 km).
pub const FIBER_LENGTH_DEFAULT: f64 = 10_000.0;

/// An operator link (radio, FPV radio or fibre): it joins a drone to any unit of its side carrying
/// a networking means.
pub fn is_operator(family: u32) -> bool { matches!(family, OPERATOR_FAMILY | OPERATOR_FPV_FAMILY | OPERATOR_FIBER_FAMILY) }
/// A wired means: it radiates nothing (no jamming, no interception, no horizon).
pub fn is_wired(family: u32) -> bool { family == OPERATOR_FIBER_FAMILY }

/// The radio control link of an FPV drone (lot P17, point 24.19): video and steering (quality 2),
/// near-instant, not encrypted, not jam resistant.
pub fn fpv_radio_link() -> CommModel {
    CommModel { name: "Liaison radio FPV (drone)".into(), role: CommRole::TacticalLink, family: OPERATOR_FPV_FAMILY, range: FPV_RADIO_RANGE,
        quality: Q_PICTURE, latency: 4, beyond_los: false, secure: false, jam_resistant: false, lpi: false, band: (8.6e8, 9.3e8), ground_wave: false }
}

/// The fibre-optic control link of a drone (lot P17, point 24.19), `length` metres of fibre; the
/// band is the optical carrier (1 550 nm), which no radio jammer or receiver reaches.
pub fn fiber_link(length: f64) -> CommModel {
    CommModel { name: "Liaison par fibre optique (drone)".into(), role: CommRole::TacticalLink, family: OPERATOR_FIBER_FAMILY, range: length,
        quality: Q_PICTURE, latency: 4, beyond_los: false, secure: true, jam_resistant: true, lpi: true, band: (1.93e14, 1.94e14), ground_wave: false }
}

/// One communication means, as the engine uses it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommModel {
    pub name: String,
    pub role: CommRole,
    /// Means of the same family talk together: 1 voice radios, 2 satellite terminals, the imported
    /// type for a data link (Link 16 with Link 16, TKS-2 with TKS-2).
    pub family: u32,
    /// Range (m); 0: no distance limit.
    pub range: f64,
    pub quality: u8,
    pub latency: u8,
    /// Beyond the line of sight (HF band without the line-of-sight limit), reached through a hub.
    pub beyond_los: bool,
    pub secure: bool,
    pub jam_resistant: bool,
    pub lpi: bool,
    /// Carrier band (Hz): for jamming (overlap with the jammer's) and for the ESM that hear it.
    pub band: (f64, f64),
    /// Ground wave (combat net radio below 300 MHz without the line-of-sight limit): its range is
    /// a planning range over terrain, kept past the radio horizon and the relief.
    #[serde(default)]
    pub ground_wave: bool,
}

/// Radiated power (W, isotropic) assumed for a means of this kind (the imported source gives none): tactical
/// voice radio 50 W, data link terminal 200 W, HF set 400 W (lot P7.5).
pub fn tx_power(m: &CommModel) -> f64 {
    if is_wired(m.family) { return 0.0; }
    if m.family == OPERATOR_FPV_FAMILY { return FPV_RADIO_TX; }
    if m.beyond_los { 400.0 } else if m.role == CommRole::TacticalLink { 200.0 } else { 50.0 }
}
/// Processing gain against jamming of a jam-resistant means (frequency hopping, spreading): 20 dB.
pub const JAM_RESIST: f64 = 100.0;
/// Jamming-to-signal ratio (after the processing gain) above which a link is cut, and above which
/// it is degraded (one quality grade less, delay doubled).
pub const JAM_CUT: f64 = 1.0;
pub const JAM_DEGRADE: f64 = 0.1;
/// Delay (s) of a report from a group outside the main network, passed on by the higher echelons
/// (lot P10.83): a voice report relayed once by a headquarters. 30 s, value set by P (author's
/// decision, 23/11/2026).
pub const BRIDGE_DELAY_S: f64 = 30.0;

/// Distance (m) at which an HF link is reckoned for jamming (HF reaches across the theatre).
const HF_REFERENCE: f64 = 300_000.0;
/// Antenna height (m) of a ground jammer (telescopic mast).
const JAMMER_MAST: f64 = 15.0;

/// A communications jammer fitted to a unit (lot P7.5): effective radiated power (W) and band
/// (Hz; (0, 0): every band). Switched by the same order as the radar jammers.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommJammer { pub erp: f64, pub band: (f64, f64), pub on: bool }

/// How long order delays are (lot P7.6, decision 3 of P7): none (the default), the transmission
/// delay of the path to the unit, or that delay plus the time an echelon takes to act on an order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderDelays { #[default] None, Simplified, Realistic }

/// Realism of the networks (lot P9.9, decision 3 of lot P9), fixed at the start of a simulation:
/// - `Full`: lot P7 as built (relief between ground units, interception of communications,
///   networks recomputed every `NET_EVERY_S` s);
/// - `Simplified`: range and radio horizon only, no interception, recomputed every
///   `NET_SIMPLE_S` s; weapon datalinks and CEC kept;
/// - `Off`: perfect sharing of the picture in each side and orders without delay, as before P7.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NetMode { #[default] Full, Simplified, Off }

/// Realism settings saved with the world (format 13).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Realism { pub nets: NetMode }

/// Recomputation period of the simplified networks (s).
pub const NET_SIMPLE_S: u64 = 30;

/// A unit has transmitted within this time (s): its radio can be heard (lot P7.7).
pub const TALK_WINDOW_S: u64 = 10;
/// Power reduction (dB) of a low-probability-of-intercept means as heard by an ESM.
pub const LPI_DB: f64 = 20.0;

fn overlap(a: (f64, f64), b: (f64, f64)) -> bool { b == (0.0, 0.0) || a == (0.0, 0.0) || (a.0 <= b.1 && b.0 <= a.1) }

impl CommModel {
    fn networks(&self) -> bool { matches!(self.role, CommRole::Voice | CommRole::TacticalLink | CommRole::Satcom) }
    fn hub(&self) -> bool { self.role == CommRole::Satcom || self.beyond_los }
}

/// A means fitted to a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommFit { pub model: u32, pub relay: bool }

/// How a member of the side network reaches its root.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    /// Best quality of a path to the root.
    pub quality: u8,
    /// Delay of that path (s).
    pub delay: f64,
    pub hops: u8,
    /// Next unit towards the root (`None` for the root, or through a hub).
    pub via: Option<UnitId>,
}

/// The network of one side at the last computation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SideNet {
    pub root: Option<UnitId>,
    pub reach: BTreeMap<UnitId, Reach>,
    /// Units carrying a means but outside the side network.
    pub isolated: Vec<UnitId>,
}


/// Means, fits, networks, detections in transit and local memories (lot P7).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Comms {
    pub models: Vec<CommModel>,
    pub fits: BTreeMap<UnitId, Vec<CommFit>>,
    /// Range (m) of the command datalink of a weapon model; 0: the weapon has none. A weapon
    /// absent from this map is updated in flight as before lot P7 (no data).
    pub weapon_links: BTreeMap<u32, f64>,
    /// Sides with at least one means fitted (the others share their picture perfectly).
    pub networked: BTreeSet<u8>,
    pub nets: BTreeMap<u8, SideNet>,
    pub computed: Option<Tick>,
    /// Detections on their way to the side pictures, by tick of arrival.
    pub transit: BTreeMap<Tick, Vec<Seen>>,
    /// Own detections: observer → object → last tick seen.
    pub local: BTreeMap<UnitId, BTreeMap<UnitId, Tick>>,
    /// Communications jammers (lot P7.5).
    pub jammers: BTreeMap<UnitId, Vec<CommJammer>>,
    /// Units keeping radio silence: they receive, never transmit nor relay (lot P7.7).
    pub silent: BTreeSet<UnitId>,
    /// Last tick each unit transmitted (a report or a relay): heard by enemy ESM (lot P7.7).
    pub talking: BTreeMap<UnitId, Tick>,
    /// Band (Hz) of the ESM sensor models able to hear communications; the others hear radars only.
    pub esm_bands: BTreeMap<u32, (f64, f64)>,
    /// Command post of each side (lot P7.6): the root of its network while it lives.
    pub posts: BTreeMap<u8, UnitId>,
    pub delays: OrderDelays,
    /// Orders waiting for their unit to join the network (sequence number, order).
    pub held: Vec<(u64, super::Command)>,
}

impl Comms {
    pub fn is_empty(&self) -> bool { self.fits.is_empty() && self.weapon_links.is_empty() }
    /// How `unit` reaches the network of its side, if it does.
    pub fn reach(&self, side: u8, unit: UnitId) -> Option<&Reach> { self.nets.get(&side)?.reach.get(&unit) }
    /// `unit` saw `target` itself within the local memory.
    pub fn saw(&self, unit: UnitId, target: UnitId, t: Tick) -> bool {
        self.local.get(&unit).and_then(|m| m.get(&target)).is_some_and(|&s| (t.0.saturating_sub(s.0)) as f64 * TICK_S <= LOCAL_KEEP_S)
    }
    /// `unit` may act on the contact of object `target` with a link of quality `q` at least
    /// (or on what it saw itself). Always true for a side that is not networked.
    pub fn knows(&self, side: u8, unit: UnitId, target: UnitId, q: u8, t: Tick) -> bool {
        !self.networked.contains(&side) || self.saw(unit, target, t) || self.reach(side, unit).is_some_and(|r| r.quality >= q)
    }
}

fn dist3(a: &Unit, b: &Unit) -> f64 {
    let d = super::motion::distance(a.lat, a.lon, b.lat, b.lon);
    math::sqrt(d * d + (a.alt - b.alt) * (a.alt - b.alt))
}

/// Antenna height (m) for the radio horizon.
fn antenna(u: &Unit, dom: u8) -> f64 { if dom == LAND { GROUND_ANTENNA } else { sense::height_of(u, dom) } }

/// Usable for communications now: alive, and a submarine only near the surface.
fn can_talk(u: &Unit, dom: u8) -> bool { u.alive && !(dom == SUBSURFACE && !sense::at_mast_depth(u)) }

/// What a unit brings to the line-of-sight links, computed once per recomputation: position
/// (m, earth-centred), horizon term 4120·√h (m), and its best means by family.
struct Node { p: [f64; 3], horizon: f64, ground: bool, reach: f64, relay: bool, gw: bool, links: Vec<NodeLink> }
/// Best means of a family at a node: range (m), quality, hop delay (s), jamming power received
/// in its band (W/m² up to a constant), transmit power (W), processing gain.
#[derive(Clone, Copy)]
struct NodeLink { family: u32, range: f64, q: u8, delay: f64, jam: f64, tx: f64, gain: f64, gw: bool }
impl NodeLink { fn wired(&self) -> bool { is_wired(self.family) } }

/// Active jammer: side, position (earth-centred, m), horizon term, ERP, band.
struct Jam { side: u8, p: [f64; 3], horizon: f64, erp: f64, band: (f64, f64) }

fn ecef(u: &Unit) -> [f64; 3] {
    let r = R_EARTH + u.alt.max(0.0);
    let (cl, sl, co, so) = (math::cos(u.lat), math::sin(u.lat), math::cos(u.lon), math::sin(u.lon));
    [r * cl * co, r * cl * so, r * sl]
}
fn d2(a: &[f64; 3], b: &[f64; 3]) -> f64 { (a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]) + (a[2] - b[2]) * (a[2] - b[2]) }

/// Jamming received at `p` (horizon term `h`) from the enemies of `side` in `band`: Σ ERP/d².
fn jam_at(jams: &[Jam], side: u8, p: &[f64; 3], h: f64, band: (f64, f64)) -> f64 {
    jams.iter().filter(|j| j.side != side && overlap(j.band, band)).map(|j| {
        let dd = d2(&j.p, p);
        if dd > (j.horizon + h) * (j.horizon + h) { 0.0 } else { j.erp / dd.max(1.0) }
    }).sum()
}

/// Jamming margin of a link: J/S after the processing gain, S = P/d².
pub fn jam_margin(jam: f64, tx: f64, gain: f64, d: f64) -> f64 { jam * d * d / (tx * gain).max(1e-9) }

/// Quality and delay of a link once jammed, or `None` when cut.
fn jammed(q: u8, delay: f64, margin: f64) -> Option<(u8, f64)> {
    if margin >= JAM_CUT { None } else if margin >= JAM_DEGRADE { Some((q.saturating_sub(1).max(Q_GENERAL), 2.0 * delay)) } else { Some((q, delay)) }
}

fn node(u: &Unit, dom: u8, fits: &[CommFit], models: &[CommModel], jams: &[Jam], silent: bool) -> Node {
    let p = ecef(u);
    let h = antenna(u, dom);
    let horizon = 4120.0 * math::sqrt(h.max(0.0));
    // Best means of each family: highest quality, then shortest delay, then longest range.
    let mut links: Vec<NodeLink> = Vec::new();
    for f in fits {
        let Some(m) = models.get(f.model as usize) else { continue };
        if !m.networks() || m.hub() { continue; }
        let range = if m.range > 0.0 { m.range } else { f64::INFINITY };
        let jam = if is_wired(m.family) { 0.0 } else { jam_at(jams, u.side, &p, horizon, m.band) };
        let x = NodeLink { family: m.family, range, q: m.quality, delay: hop_delay(m.latency), jam,
                           tx: tx_power(m), gain: if m.jam_resistant { JAM_RESIST } else { 1.0 }, gw: m.ground_wave };
        match links.iter_mut().find(|l| l.family == m.family) {
            Some(l) => if (x.q, -x.delay, x.range) > (l.q, -l.delay, l.range) { *l = x; },
            None => links.push(x),
        }
    }
    links.sort_by_key(|l| l.family);
    let far = horizon + 4120.0 * math::sqrt(PARTNER_MAX_HEIGHT);
    let reach = links.iter().map(|l| l.range.min(far)).fold(0.0, f64::max);
    let gw = links.iter().any(|l| l.gw);
    Node { p, horizon, ground: dom == LAND, reach, relay: !silent, gw, links }
}

/// Best link between two units, if any: (quality, delay of the hop). Distance by the chord
/// (within 0.1 % of the arc below 500 km); the relief is checked between two ground units only.
fn link(a: &Node, b: &Node, ua: &Unit, ub: &Unit, land: &dyn crate::ground::Land, memo: &sense::LosMemo, relief: bool) -> Option<(u8, f64)> {
    let dd = d2(&a.p, &b.p);
    let h = a.horizon + b.horizon;
    let over = dd > h * h;
    // Lot P17, point 24.19: an operator link of a drone, and the other end able to take it.
    let op = |n: &Node| n.links.iter().find(|l| is_operator(l.family)).copied();
    let other = |n: &Node| n.links.iter().any(|l| !is_operator(l.family));
    let operator = match (op(a), op(b)) { (Some(x), _) if other(b) => Some(x), (_, Some(y)) if other(a) => Some(y), _ => None };
    // A fibre needs no line of sight.
    let wired = operator.is_some_and(|x| x.wired());
    if over && !(a.gw && b.gw) && !wired { return None; }
    let d = math::sqrt(dd);
    // Line-of-sight links (horizon, then relief) and ground-wave links (range only), kept apart.
    let mut best: Option<(u8, f64)> = None;
    let mut best_gw: Option<(u8, f64)> = None;
    let (mut i, mut j) = (0, 0);
    while i < a.links.len() && j < b.links.len() {
        let (x, y) = (a.links[i], b.links[j]);
        if x.family < y.family { i += 1; continue; }
        if y.family < x.family { j += 1; continue; }
        // Lot P17: the FPV radio and the fibre join a drone to its operator, never two drones together.
        if matches!(x.family, OPERATOR_FPV_FAMILY | OPERATOR_FIBER_FAMILY) { i += 1; j += 1; continue; }
        let gw = x.gw && y.gw;
        if d <= x.range.min(y.range) && (gw || !over) {
            // Jamming at either end (lot P7.5): the weaker transmitter and processing gain count.
            let margin = jam_margin(x.jam.max(y.jam), x.tx.min(y.tx), x.gain.min(y.gain), d);
            let slot = if gw { &mut best_gw } else { &mut best };
            if let Some(c) = jammed(x.q.min(y.q), x.delay.max(y.delay), margin)
                && slot.is_none_or(|(bq, bd)| (c.0, -c.1) > (bq, -bd)) { *slot = Some(c); }
        }
        i += 1;
        j += 1;
    }
    // Lot P10.104: a drone's operator link reaches any unit carrying a networking means (its
    // ground terminal stands with them), in line of sight within the link's range.
    // Lot P17: the FPV radio link the same way (short range, weak transmitter); the fibre-optic
    // link within the length of its fibre, without line of sight or jamming.
    if best.is_none() && (!over || wired) && let Some(x) = operator && d <= x.range {
        best = if x.wired() { Some((x.q, x.delay)) } else {
            let margin = jam_margin(a.links.iter().chain(&b.links).filter(|l| !l.wired()).map(|l| l.jam).fold(0.0, f64::max), x.tx, x.gain, d);
            jammed(x.q, x.delay, margin)
        };
    }
    if relief && best.is_some() && a.ground && b.ground && sense::ground_masked(land, memo, ua, ub, GROUND_ANTENNA, GROUND_ANTENNA) { best = None; }
    match (best, best_gw) {
        (Some(x), Some(y)) => Some(if (y.0, -y.1) > (x.0, -x.1) { y } else { x }),
        (x, y) => x.or(y),
    }
}

/// Recompute the networks of every side (every `NET_EVERY_S` seconds, before the detections).
#[allow(clippy::too_many_arguments)]
pub(crate) fn networks(q: Query<&Unit>, clock: Res<super::Clock>, land: Res<super::LandData>, memo: Res<sense::LosMemo>,
                       bats: Res<super::weapons::Batteries>, realism: Res<Realism>, mut comms: ResMut<Comms>, structs: Res<super::damage::Structures>,
                       space: Res<super::space::Space>, grid: Res<super::gnss::GnssGrid>,
                       satj: Res<super::satcom::SatcomJam>, cyber: Res<super::cyber::Cyber>) {
    if comms.fits.is_empty() { return; }
    let t = clock.tick;
    // Lot P9.9: no network at all (perfect sharing), or no interception of communications.
    if realism.nets == NetMode::Off {
        if !comms.networked.is_empty() || !comms.nets.is_empty() || !comms.talking.is_empty() || !comms.local.is_empty() {
            comms.networked.clear(); comms.nets.clear(); comms.talking.clear(); comms.local.clear();
        }
        comms.computed = Some(t);
        return;
    }
    if realism.nets == NetMode::Simplified && !comms.talking.is_empty() { comms.talking.clear(); }
    let every = if realism.nets == NetMode::Simplified { NET_SIMPLE_S } else { NET_EVERY_S };
    let relief = realism.nets == NetMode::Full;
    let second = t.0 / 100;
    if comms.computed.is_some_and(|c| c == t) || (comms.computed.is_some() && !second.is_multiple_of(every)) { return; }
    // Jammers radiating now (lot P7.5).
    let mut jams: Vec<Jam> = Vec::new();
    if !comms.jammers.is_empty() {
        let mut all: Vec<&Unit> = q.iter().filter(|u| u.alive && comms.jammers.get(&u.id).is_some_and(|v| v.iter().any(|j| j.on))).collect();
        all.sort_by_key(|u| u.id);
        for u in all {
            let dom = sense::domain_of(u);
            let h = if dom == LAND { JAMMER_MAST } else { sense::height_of(u, dom) };
            for j in comms.jammers[&u.id].iter().filter(|j| j.on) {
                jams.push(Jam { side: u.side, p: ecef(u), horizon: 4120.0 * math::sqrt(h), erp: j.erp, band: j.band });
            }
        }
    }
    // A unit out of action (lot P10.95: a command bunker hit) is off the network until repaired.
    let mut units: Vec<&Unit> = q.iter().filter(|u| comms.fits.contains_key(&u.id) && !structs.out.contains_key(&u.id)).collect();
    units.sort_by_key(|u| u.id);
    let sides: BTreeSet<u8> = units.iter().map(|u| u.side).collect();
    let models = comms.models.clone();
    let mut relays: Vec<UnitId> = Vec::new();
    let mut nets = BTreeMap::new();
    for &side in &sides {
        let members: Vec<(&Unit, u8)> = units.iter().filter(|u| u.side == side).map(|u| (*u, sense::domain_of(u))).filter(|(u, d)| can_talk(u, *d)).collect();
        // Graph: real units by index, hubs after them (one per family of beyond-the-horizon means).
        let n = members.len();
        let mut adj: Vec<Vec<(usize, u8, f64)>> = vec![Vec::new(); n];
        let mut hubs: BTreeMap<u32, usize> = BTreeMap::new();
        let add = |adj: &mut Vec<Vec<(usize, u8, f64)>>, i: usize, j: usize, q: u8, d: f64| {
            while adj.len() <= i.max(j) { adj.push(Vec::new()); }
            adj[i].push((j, q, d));
            adj[j].push((i, q, d));
        };
        // Lot P12.4: network families of the side cut by a cyber operation.
        let cut = cyber.cut_families(side);
        let fits_of = |id: UnitId| -> Vec<CommFit> {
            comms.fits[&id].iter().filter(|f| cut.is_empty() || models.get(f.model as usize).is_none_or(|m| !cut.contains(&m.family))).copied().collect()
        };
        let nodes: Vec<Node> = members.iter().map(|(u, d)| node(u, *d, &fits_of(u.id), &models, &jams, comms.silent.contains(&u.id))).collect();
        for (i, (u, _)) in members.iter().enumerate() {
            for f in &fits_of(u.id) {
                let Some(m) = models.get(f.model as usize) else { continue };
                if !m.networks() || !m.hub() { continue; }
                // A military satellite terminal needs a communications satellite of its side in view
                // (lot P11.6.c); out of coverage, the unit keeps its other means.
                // Lot P11.6.e/f: neutralised satellites, jammers near the terminal, military drones.
                if (m.family == MILSATCOM_FAMILY || m.family == OPERATOR_MILSAT_FAMILY) && !super::satcom::milsat_link(&space, &grid, &satj, u.side, u.lat, u.lon) { continue; }
                // Starlink terminals and drones: jammed only with the scenario's Starlink option.
                if (m.family == 2 || m.family == OPERATOR_SAT_FAMILY) && !super::satcom::starlink_link(&satj, u.lat, u.lon) { continue; }
                // HF is jammed like any radio (reckoned at 300 km); satellite links are not (lot P7.5).
                let (q, d) = if m.role == CommRole::Satcom { (m.quality.max(Q_GENERAL), hop_delay(m.latency)) } else {
                    let jam = jam_at(&jams, u.side, &nodes[i].p, nodes[i].horizon.max(4120.0 * math::sqrt(PARTNER_MAX_HEIGHT)), m.band);
                    let margin = jam_margin(jam, tx_power(m), if m.jam_resistant { JAM_RESIST } else { 1.0 }, HF_REFERENCE);
                    let Some(x) = jammed(m.quality, hop_delay(m.latency), margin) else { continue };
                    x
                };
                let next = n + hubs.len();
                let h = *hubs.entry(m.family).or_insert(next);
                // Half the hop delay on each side of the hub.
                add(&mut adj, i, h, q, 0.5 * d);
            }
        }
        // Lot P10.112: the satellite operator hub reaches the drones' ground control station, the
        // land unit of the side (else any unit) carrying a networking means, lowest id first.
        // Lot P11.6.f: the same for the military satellite operator hub.
        for (fam, m) in [(OPERATOR_SAT_FAMILY, operator_satellite_link()), (OPERATOR_MILSAT_FAMILY, operator_milsat_link())] {
            let Some(&h) = hubs.get(&fam) else { continue };
            let station = |land: bool| (0..n).filter(|&i| (!land || members[i].1 == LAND)
                    && nodes[i].links.iter().any(|l| !is_operator(l.family))).min_by_key(|&i| members[i].0.id);
            if let Some(s) = station(true).or_else(|| station(false)) {
                add(&mut adj, s, h, m.quality, 0.5 * hop_delay(m.latency));
            }
        }
        // Line-of-sight links, searched in a grid.
        // Dense grid over the members' extent (cells of 0.5°), so that a long-reach node (an
        // aircraft sees 400 km) visits its window without a map lookup per cell.
        let cell = |u: &Unit| ((u.lat / CELL).floor() as i32, (u.lon / CELL).floor() as i32);
        let cells: Vec<(i32, i32)> = members.iter().map(|(u, _)| cell(u)).collect();
        let (y0, y1) = cells.iter().fold((i32::MAX, i32::MIN), |a, c| (a.0.min(c.0), a.1.max(c.0)));
        let (x0, x1) = cells.iter().fold((i32::MAX, i32::MIN), |a, c| (a.0.min(c.1), a.1.max(c.1)));
        let (w, hgt) = if n == 0 { (0, 0) } else { ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize) };
        let mut grid: Vec<Vec<usize>> = vec![Vec::new(); w * hgt];
        for (i, c) in cells.iter().enumerate() { if !nodes[i].links.is_empty() { grid[(c.0 - y0) as usize * w + (c.1 - x0) as usize].push(i); } }
        let pairs: Vec<Vec<(usize, u8, f64)>> = {
            use rayon::prelude::*;
            (0..n).into_par_iter().map(|i| {
                let mut out = Vec::new();
                let r = nodes[i].reach;
                if r <= 0.0 { return out; }
                let (a, _) = members[i];
                let ny = (r / (R_EARTH * CELL)).ceil() as i32;
                let nx = (r / (R_EARTH * CELL * math::cos(a.lat).max(0.1))).ceil() as i32;
                let (cy, cx) = cells[i];
                for y in (cy - ny).max(y0)..=(cy + ny).min(y1) {
                    for x in (cx - nx).max(x0)..=(cx + nx).min(x1) {
                        for &j in &grid[(y - y0) as usize * w + (x - x0) as usize] {
                            if j <= i { continue; }
                            if let Some((q, dl)) = link(&nodes[i], &nodes[j], a, members[j].0, land.0.as_ref(), &memo, relief) { out.push((j, q, dl)); }
                        }
                    }
                }
                out.sort_by_key(|x| x.0);
                out
            }).collect()
        };
        for (i, list) in pairs.into_iter().enumerate() { for (j, q, d) in list { add(&mut adj, i, j, q, d); } }
        // Batteries: members linked to each other within 40 km (G5).
        let pos: BTreeMap<UnitId, usize> = members.iter().enumerate().map(|(i, (u, _))| (u.id, i)).collect();
        for b in &bats.0 {
            let ids: Vec<usize> = b.members.iter().chain(b.cp.iter()).filter_map(|id| pos.get(id).copied()).collect();
            for (k, &i) in ids.iter().enumerate() {
                for &j in &ids[k + 1..] {
                    if dist3(members[i].0, members[j].0) <= BATTERY_LINK { add(&mut adj, i, j, Q_AAW, hop_delay(4)); }
                }
            }
        }
        // Largest connected group, by real units (ties: the one holding the lowest id).
        let total = adj.len();
        let mut comp = vec![usize::MAX; total];
        let mut sizes: Vec<(usize, usize)> = Vec::new();
        for s in 0..n {
            if comp[s] != usize::MAX { continue; }
            let c = sizes.len();
            let (mut stack, mut size) = (vec![s], 0);
            comp[s] = c;
            while let Some(v) = stack.pop() {
                if v < n { size += 1; }
                for &(w, _, _) in &adj[v] { if comp[w] == usize::MAX { comp[w] = c; stack.push(w); } }
            }
            sizes.push((size, s));
        }
        let mut net = SideNet::default();
        // Root: best means, then a relay, then the lowest id.
        let score = |i: usize| {
            let fits = &comms.fits[&members[i].0.id];
            let q = fits.iter().filter_map(|f| models.get(f.model as usize)).filter(|m| m.networks()).map(|m| m.quality).max().unwrap_or(0);
            (q, fits.iter().any(|f| f.relay))
        };
        let Some(&(_, first)) = sizes.iter().max_by(|x, y| x.0.cmp(&y.0).then(y.1.cmp(&x.1))) else { nets.insert(side, net); continue };
        let main = comp[first];
        // The side's command post while it lives and talks (lot P7.6); else the best-equipped member
        // of the largest group (radio-silent members last).
        let post = comms.posts.get(&side).and_then(|p| members.iter().position(|(u, _)| u.id == *p)).filter(|&i| nodes[i].relay);
        let main = post.map(|i| comp[i]).unwrap_or(main);
        let root = post.unwrap_or_else(|| (0..n).filter(|&i| comp[i] == main)
            .max_by(|&x, &y| (nodes[x].relay, score(x)).cmp(&(nodes[y].relay, score(y))).then(y.cmp(&x))).expect("main group not empty"));
        net.root = Some(members[root].0.id);
        // Widest path (quality), then shortest delay at that quality: one label-setting pass,
        // since extending a path never raises its quality nor shortens its delay.
        let mut got: Vec<Option<Hop>> = vec![None; total];
        let mut best: Vec<(u8, u64)> = vec![(0, u64::MAX); total];
        let mut heap: BTreeSet<(u8, u64, usize)> = BTreeSet::new(); // (255 − quality, delay in ms, node)
        best[root] = (5, 0);
        got[root] = Some((5, 0.0, 0, None));
        heap.insert((255 - 5, 0, root));
        // The other groups of two units or more (lot P10.83): a company on its voice net, a pair of
        // aircraft on their data link out of reach of the main group. Their reports reach the side
        // through the higher echelons (not modelled link by link), one bridge hop and
        // `BRIDGE_DELAY_S` late. Before the radios of the ground vehicles, those groups did not
        // exist; with them, the largest group could be a tank company and the aircraft and ships
        // were cut off from the picture.
        let mut roots = vec![root];
        for (c, &(size, _)) in sizes.iter().enumerate() {
            if c == main || size < 2 { continue; }
            let Some(r) = (0..n).filter(|&i| comp[i] == c)
                .max_by(|&x, &y| (nodes[x].relay, score(x)).cmp(&(nodes[y].relay, score(y))).then(y.cmp(&x))) else { continue };
            if !nodes[r].relay { continue; }
            let d = (BRIDGE_DELAY_S * 1000.0) as u64;
            best[r] = (5, d);
            got[r] = Some((5, BRIDGE_DELAY_S, 1, None));
            heap.insert((255 - 5, d, r));
            roots.push(r);
        }
        let mut done = vec![false; total];
        while let Some((_, _, v)) = heap.pop_first() {
            if done[v] { continue; }
            done[v] = true;
            // A radio-silent unit receives but relays nothing (lot P7.7).
            if v < n && !roots.contains(&v) && !nodes[v].relay { continue; }
            let (vq, vd, vh, _) = got[v].expect("labelled");
            for &(w, q, d) in &adj[v] {
                if done[w] { continue; }
                let (nq, nd) = (vq.min(q), vd + d);
                let key = (nq, (nd * 1000.0) as u64);
                if key.0 > best[w].0 || (key.0 == best[w].0 && key.1 < best[w].1) {
                    best[w] = key;
                    got[w] = Some((nq, nd, vh.saturating_add(1), Some(v)));
                    heap.insert((255 - nq, key.1, w));
                }
            }
        }
        // Units relaying for others transmit (heard by enemy ESM, lot P7.7).
        for v in got.iter().flatten().filter_map(|g| g.3) { if v < n { relays.push(members[v].0.id); } }
        for (i, (u, _)) in members.iter().enumerate() {
            match got[i] {
                Some((q, d, h, p)) => { net.reach.insert(u.id, Reach { quality: q, delay: d, hops: h, via: p.filter(|&p| p < n).map(|p| members[p].0.id) }); }
                None => net.isolated.push(u.id),
            }
        }
        // Each root reaches itself at the best quality it carries.
        for &rt in &roots { if let Some(r) = net.reach.get_mut(&members[rt].0.id) { r.quality = score(rt).0.max(Q_GENERAL); } }
        nets.insert(side, net);
    }
    comms.networked = sides;
    comms.nets = nets;
    comms.computed = Some(t);
    relays.sort();
    relays.dedup();
    for r in relays { comms.talking.insert(r, t); }
    let window = TALK_WINDOW_S * 100;
    comms.talking.retain(|_, s| t.0.saturating_sub(s.0) <= window);
    // Local memories: forget what is too old.
    let keep = (LOCAL_KEEP_S / TICK_S) as u64;
    for m in comms.local.values_mut() { m.retain(|_, s| t.0.saturating_sub(s.0) <= keep); }
    comms.local.retain(|_, m| !m.is_empty());
}

/// Path found to the root: quality, delay (s), hops, previous node.
type Hop = (u8, f64, u8, Option<usize>);

/// Speed (m/s) used to grow the error of a contact reported late, by domain.
fn drift_speed(domain: u8) -> f64 { if domain == sense::AIR { 250.0 } else if domain == LAND { 10.0 } else { 8.0 } }

/// Route this second's detections (P7.3): to the side picture after the delay of the observer's
/// path, or nowhere when the observer is outside the network; detections due now are released.
pub(crate) fn route(comms: &mut Comms, seen: Vec<Seen>, t: Tick) -> Vec<Seen> {
    if comms.networked.is_empty() && comms.transit.is_empty() { return seen; }
    let mut now = Vec::with_capacity(seen.len());
    for x in seen {
        // Lot M30a (point 27.21): a unit without any means of communication reports as before
        // lot P7, as it takes its orders (it reported nothing while its orders came at once).
        if !comms.networked.contains(&x.side) || !comms.fits.contains_key(&x.observer) { now.push(x); continue; }
        comms.local.entry(x.observer).or_default().insert(x.target, t);
        if comms.silent.contains(&x.observer) { continue; }
        let Some(r) = comms.reach(x.side, x.observer).copied() else { continue };
        comms.talking.insert(x.observer, t);
        let mut y = x;
        let grow = 0.5 * drift_speed(y.domain) * r.delay;
        y.meas = match y.meas {
            sense::Meas::Fix { lat, lon, alt, sigma } => {
                let s = if r.quality <= Q_GENERAL { sigma.max(1000.0) } else { sigma };
                sense::Meas::Fix { lat, lon, alt, sigma: s + grow }
            }
            sense::Meas::Bearing { lat, lon, brg, sigma, reach } => sense::Meas::Bearing { lat, lon, brg, sigma: if r.quality <= Q_GENERAL { 2.0 * sigma } else { sigma }, reach },
        };
        let wait = (r.delay / TICK_S).round() as u64;
        if wait < 100 { now.push(y); } else { comms.transit.entry(Tick(t.0 + wait)).or_default().push(y); }
    }
    while comms.transit.first_key_value().is_some_and(|(due, _)| *due <= t) {
        let (_, v) = comms.transit.pop_first().expect("checked");
        now.extend(v);
    }
    now
}

/// A missile with a command datalink is updated only while its launcher lives and holds the
/// link; one known to have none is not updated after launch (P7.4).
pub(crate) fn guided(comms: &Comms, weapon: u32, shooter: Option<&Unit>, mlat: f64, mlon: f64, malt: f64) -> bool {
    let Some(&range) = comms.weapon_links.get(&weapon) else { return true };
    if range <= 0.0 { return false; }
    let Some(s) = shooter.filter(|s| s.alive) else { return false };
    let d = super::motion::distance(s.lat, s.lon, mlat, mlon);
    let d = math::sqrt(d * d + (s.alt - malt) * (s.alt - malt));
    let ds = sense::domain_of(s);
    d <= range && d <= sense::horizon(antenna(s, ds), malt.max(0.0))
}
