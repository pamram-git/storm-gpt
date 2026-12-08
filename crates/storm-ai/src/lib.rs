//! STORM AI (lot P8, study E10): the commander of a side played by the computer.
//!
//! Three levels over a shared situation map: theatre (objectives, effort, reserve), operational
//! (missions, repair) and tactical (the reflexes, in the engine, shared with the player's units).
//! The commander sees only what its side knows (`SideView`), gives the player's orders, and is
//! deterministic: same seed, same decisions. Difficulty changes only the quality of decisions.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use storm_core::time::Tick;

pub mod artillery;
pub mod doctrine;
pub mod geo;
pub mod maneuver;
pub mod naval;
pub mod plan;
pub mod situation;
pub mod space;
pub mod subdepth;
pub mod tanker;
use storm_core::engine::ai::{Commander, Level, SideView, Thought};

/// National doctrine (E10 §5.1): how a task is carried out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Doctrine { Nato, Russia }

/// Command profile (E10 §5.2), set by the scenario.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Profile { Aggressive, Cautious, Methodical, Opportunist }

/// Difficulty (E10 §6): quality of decision only, never more means or information.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty { Recruit, Veteran, Expert }

/// Settings of one AI side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config { pub doctrine: Doctrine, pub profile: Profile, pub difficulty: Difficulty }

impl Config {
    /// From the scenario's words (French or English).
    pub fn parse(doctrine: &str, profile: &str, difficulty: &str) -> Result<Config, String> {
        let doctrine = match doctrine { "nato" | "otan" => Doctrine::Nato, "russia" | "russie" => Doctrine::Russia,
            x => return Err(format!("ai: unknown doctrine {x:?} (otan, russie)")) };
        let profile = match profile { "aggressive" | "agressif" => Profile::Aggressive, "cautious" | "prudent" => Profile::Cautious,
            "methodical" | "methodique" | "méthodique" => Profile::Methodical, "opportunist" | "opportuniste" => Profile::Opportunist,
            x => return Err(format!("ai: unknown profile {x:?} (agressif, prudent, methodique, opportuniste)")) };
        let difficulty = match difficulty { "recruit" | "recrue" => Difficulty::Recruit, "veteran" | "vétéran" => Difficulty::Veteran,
            "expert" => Difficulty::Expert, x => return Err(format!("ai: unknown difficulty {x:?} (recrue, veteran, expert)")) };
        Ok(Config { doctrine, profile, difficulty })
    }

    /// Message arguments naming the doctrine, profile and difficulty (dictionary keys).
    pub fn describe(&self) -> [&'static str; 3] {
        let d = match self.doctrine { Doctrine::Nato => "~ai.doctrine.nato", Doctrine::Russia => "~ai.doctrine.russia" };
        let p = match self.profile { Profile::Aggressive => "~ai.profile.aggressive", Profile::Cautious => "~ai.profile.cautious",
                                     Profile::Methodical => "~ai.profile.methodical", Profile::Opportunist => "~ai.profile.opportunist" };
        let l = match self.difficulty { Difficulty::Recruit => "~ai.difficulty.recruit", Difficulty::Veteran => "~ai.difficulty.veteran", Difficulty::Expert => "~ai.difficulty.expert" };
        [d, p, l]
    }
}

/// The commander of one side. Its whole state is serialised with the world (`Serialize` below).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Brain {
    pub side: u8,
    pub cfg: Config,
    /// Calls so far (one a simulated second).
    pub calls: u64,
    /// Enemies seen and remembered (situation map, P8.3).
    pub memory: situation::Memory,
    /// Theatre plan and missions (P8.5, P8.6).
    pub staff: plan::Staff,
    /// Space: discretion, pictures, anti-satellite (lot P11.9).
    pub space: space::SpaceAi,
    /// Geopolitics: escalation, decisions, cyber (lot P12.7).
    pub geo: geo::GeoAi,
    /// Point 7.8: tick from which each contact of the picture enters the situation (reaction
    /// delay of the difficulty); contacts of the picture handed over at take-over at tick 0.
    pub noticed: BTreeMap<u32, Tick>,
    /// Point 26.3: depths ordered to the side's submarines.
    pub subs: subdepth::SubAi,
    /// Lot M22: naval tasks under way. Left out of the saved state while empty (the state of a
    /// commander without naval tasks keeps its bytes, hence the scenarios their fingerprints); a
    /// state without it is read as `BrainV5`.
    #[serde(default)]
    pub naval: naval::NavalAi,
    /// Lot M27 (point 7.6): operational manoeuvre of the ground forces. Left out of the saved state
    /// while empty, like the naval state (which is then written, even empty, before it); a state
    /// without it is read as `BrainV6` (or older).
    #[serde(default)]
    pub maneuver: maneuver::ManeuverAi,
    /// Tests only: a change of the doctrine applied at each call (behaviours switched off). Not
    /// saved: a commander rebuilt from a save has none.
    #[serde(skip)]
    pub tune: Option<Tune>,
}

/// A change of the doctrine for tests (not part of the commander's state: always equal).
#[derive(Clone, Copy)]
pub struct Tune(pub fn(&mut doctrine::Tuning));
impl PartialEq for Tune { fn eq(&self, _: &Tune) -> bool { true } }
impl std::fmt::Debug for Tune { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("Tune") } }

/// Bincode carries no field names: the trailing optional states are written only when they are
/// not empty, the naval one whenever the manoeuvre's is written (states of earlier lots keep
/// their bytes, hence the scenarios their fingerprints).
impl Serialize for Brain {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let man = !self.maneuver.is_empty();
        let nav = man || !self.naval.is_empty();
        let mut st = s.serialize_struct("Brain", 9 + usize::from(nav) + usize::from(man))?;
        st.serialize_field("side", &self.side)?;
        st.serialize_field("cfg", &self.cfg)?;
        st.serialize_field("calls", &self.calls)?;
        st.serialize_field("memory", &self.memory)?;
        st.serialize_field("staff", &self.staff)?;
        st.serialize_field("space", &self.space)?;
        st.serialize_field("geo", &self.geo)?;
        st.serialize_field("noticed", &self.noticed)?;
        st.serialize_field("subs", &self.subs)?;
        if nav { st.serialize_field("naval", &self.naval)?; } else { st.skip_field("naval")?; }
        if man { st.serialize_field("maneuver", &self.maneuver)?; } else { st.skip_field("maneuver")?; }
        st.end()
    }
}

/// Commander saved with the manoeuvre's state of lot M27 (before registry 26.35), read and converted.
#[derive(Deserialize)]
struct BrainV7 { side: u8, cfg: Config, calls: u64, memory: situation::Memory, staff: plan::Staff, space: space::SpaceAi, geo: geo::GeoAi, noticed: BTreeMap<u32, Tick>, subs: subdepth::SubAi, naval: naval::NavalAi, maneuver: maneuver::ManeuverV1 }

/// Commander saved before lot M27 (no manoeuvre state), with naval tasks, read and converted.
#[derive(Deserialize)]
struct BrainV6 { side: u8, cfg: Config, calls: u64, memory: situation::Memory, staff: plan::Staff, space: space::SpaceAi, geo: geo::GeoAi, noticed: BTreeMap<u32, Tick>, subs: subdepth::SubAi, naval: naval::NavalAi }

/// Commander saved before lot P11.9 (no space state), read and converted.
#[derive(Deserialize)]
struct BrainV1 { side: u8, cfg: Config, calls: u64, memory: situation::Memory, staff: plan::Staff }

/// Commander saved before lot P12.7 (no geopolitical state), read and converted.
#[derive(Deserialize)]
struct BrainV2 { side: u8, cfg: Config, calls: u64, memory: situation::Memory, staff: plan::Staff, space: space::SpaceAi }

/// Commander saved before point 7.8 (no reaction delays), read and converted: every contact it
/// remembers is taken as noticed.
#[derive(Deserialize)]
struct BrainV3 { side: u8, cfg: Config, calls: u64, memory: situation::Memory, staff: plan::Staff, space: space::SpaceAi, geo: geo::GeoAi }

/// Commander without naval tasks (lot M22: the naval state is left out while empty, and in the
/// states saved before), read and converted.
#[derive(Deserialize)]
struct BrainV5 { side: u8, cfg: Config, calls: u64, memory: situation::Memory, staff: plan::Staff, space: space::SpaceAi, geo: geo::GeoAi, noticed: BTreeMap<u32, Tick>, subs: subdepth::SubAi }

/// Commander saved before point 26.3 (no submarine depths), read and converted.
#[derive(Deserialize)]
struct BrainV4 { side: u8, cfg: Config, calls: u64, memory: situation::Memory, staff: plan::Staff, space: space::SpaceAi, geo: geo::GeoAi, noticed: BTreeMap<u32, Tick> }

impl Brain {
    pub fn new(side: u8, cfg: Config) -> Brain { Brain { side, cfg, calls: 0, memory: situation::Memory::default(), staff: plan::Staff::default(), space: space::SpaceAi::default(), geo: geo::GeoAi::default(), noticed: BTreeMap::new(), subs: subdepth::SubAi::default(), naval: naval::NavalAi::default(), maneuver: maneuver::ManeuverAi::default(), tune: None } }

    /// Initial intelligence of the scenario: estimated enemy groups, remembered as if seen at
    /// the start, `count` units each at the centre, with `error` (m) of uncertainty.
    pub fn with_intel(mut self, intel: &[Intel]) -> Brain {
        let mut n = INTEL_CONTACTS;
        for i in intel {
            for _ in 0..i.count.max(1) {
                self.memory.enemies.insert(n, situation::Estimate { contact: n, lat: i.lat, lon: i.lon, domain: i.domain, platform: None,
                    seen: storm_core::time::Tick(0), error: i.error, live: false });
                n += 1;
            }
        }
        self
    }
}

pub use situation::INTEL_CONTACTS;

/// An estimated enemy group (scenario intelligence): position (rad), domain bit, units, error (m).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Intel { pub lat: f64, pub lon: f64, pub domain: u8, pub count: u32, pub error: f64 }

impl Commander for Brain {
    fn side(&self) -> u8 { self.side }

    fn think(&mut self, view: &SideView) -> Thought {
        let mut th = Thought::default();
        let mut tu = doctrine::tuning(&self.cfg);
        if let Some(Tune(f)) = self.tune { f(&mut tu); }
        if self.calls == 0 {
            let own = view.own();
            let [d, p, l] = self.cfg.describe();
            th.decisions.push((Level::Theatre, msg("ai.take_command", &[&own.len(), &d, &p, &l])));
            // Weapons free for the side, except for a cautious commander.
            if self.cfg.profile != Profile::Cautious {
                th.orders.push(storm_core::engine::Command::SetSideRoe { side: self.side, level: storm_core::engine::weapons::RoeLevel::Free });
            }
            // Point 7.2: air tactics the doctrine switches off (the engine has them all on).
            use storm_core::engine::airtactics as at;
            for (k, on) in tu.d.air_tactics().into_iter().enumerate() {
                // Point 27.24: a setting of the scenario for the side wins over the doctrine.
                let code = view.air_tactic_code(k);
                if code != 0 {
                    if (code == 1) != on { th.decisions.push((Level::Theatre, msg("ai.scenario_setting", &[&format!("~air.tactic.{}", at::NAMES[k])]))); }
                    continue;
                }
                if on == at::DEFAULTS[k] { continue; }
                th.orders.push(storm_core::engine::Command::SetAirTactic { side: self.side, unit: None, tactic: k as u8, on: Some(on) });
                th.decisions.push((Level::Theatre, msg("ai.air_tactic_off", &[&format!("~air.tactic.{}", at::NAMES[k])])));
            }
            // Lot M31d (point 26.22): shoot and scoot of the artillery, when the doctrine sets it
            // otherwise than the engine (a setting already made for the side wins), for a side
            // that has field or rocket artillery.
            if !view.fire_units().is_empty() {
                let on = tu.d.artillery_shoot_scoot;
                let code = view.shoot_scoot_code();
                if code != 0 {
                    if (code == 1) != on { th.decisions.push((Level::Theatre, msg("ai.scenario_setting", &[&"~ai.shoot_scoot_name"]))); }
                } else if on != storm_core::engine::emplace::DEFAULT {
                    th.orders.push(storm_core::engine::Command::SetShootScoot { side: self.side, unit: None, on: Some(on) });
                    th.decisions.push((Level::Theatre, msg(if on { "ai.shoot_scoot_on" } else { "ai.shoot_scoot_off" }, &[])));
                }
            }
            // Point 7.4 (IA2.4): air logistics the doctrine sets otherwise than the engine.
            use storm_core::engine::airlog as al;
            for (k, on) in tu.d.air_logistics().into_iter().enumerate() {
                // Point 27.24: a setting of the scenario for the side (`relief`, `relief_pool`…) wins
                // over the doctrine (which overwrote it).
                let code = view.air_logistics_code(k);
                if code != 0 {
                    if (code == 1) != on { th.decisions.push((Level::Theatre, msg("ai.scenario_setting", &[&format!("~air.log.{}", al::NAMES[k])]))); }
                    continue;
                }
                if on == al::DEFAULTS[k] { continue; }
                th.orders.push(storm_core::engine::Command::SetAirLogistics { side: self.side, mission: None, option: k as u8, on: Some(on) });
                th.decisions.push((Level::Theatre, msg(if on { "ai.air_logistics_on" } else { "ai.air_logistics_off" }, &[&format!("~air.log.{}", al::NAMES[k])])));
            }
        }
        let first_call = self.calls == 0;
        self.calls += 1;
        let relinked = self.memory.update(view);
        let t = view.tick();
        // Point 27.23: a lost enemy found again keeps the moment the commander noticed it.
        for (old, new) in relinked {
            if let Some(n) = self.noticed.remove(&old) { self.noticed.entry(new).or_insert(n); }
        }
        // Point 7.8: reaction delay of the difficulty. A contact first seen now enters the
        // situation after a drawn delay; the picture handed over at take-over is known at once.
        for k in self.memory.enemies.keys() {
            if *k >= INTEL_CONTACTS || self.noticed.contains_key(k) { continue; }
            let at = if first_call { Tick(0) } else { Tick(t.0 + (doctrine::reaction_delay(&tu, view.seed(), self.side, *k) / storm_core::time::TICK_S).round() as u64) };
            self.noticed.insert(*k, at);
        }
        let memory = &self.memory;
        self.noticed.retain(|k, _| memory.enemies.contains_key(k));
        // Estimate quality of the difficulty: older memories are ignored. Point 27.23: not the
        // scenario's initial intelligence (a recruit forgot it after 30 min), dropped only when
        // the picture finds the enemy it estimated, or after `situation::forget_after`.
        let mut mem = self.memory.clone();
        mem.enemies.retain(|k, e| in_estimates(*k, e, t, tu.memory_s));
        mem.enemies.retain(|k, _| *k >= INTEL_CONTACTS || self.noticed.get(k).is_some_and(|n| *n <= t));
        let sit = situation::Situation::build(view, &mem);
        let prev_ops = self.staff.last_ops;
        // Lot M22: naval tasks first; their units stay out of the plan's missions.
        let ours: std::collections::BTreeSet<u32> = self.staff.tasks.values().copied().collect();
        let reserved = self.naval.think(view, &sit, &tu, &ours, &mut th);
        self.staff.think(view, &sit, &tu, &reserved, &mut self.maneuver, &mut th);
        // Logged once an operational cycle: contacts that entered the situation since the last one.
        if self.staff.last_ops == Some(t) {
            let since = prev_ops.unwrap_or(Tick(0));
            let fresh = self.noticed.values().filter(|n| **n > since && **n <= t).count();
            if fresh > 0 {
                let [_, _, l] = self.cfg.describe();
                th.decisions.push((Level::Operational, msg("ai.react", &[&fresh, &format!("{:.0}", tu.react_s), &l])));
            }
        }
        gnss_jammers(view, &mut th);
        satcom_jammers(view, &mut th);
        radar_comm_jammers(view, &mut th);
        counter_battery(view, &mut th);
        // Lot M23 (point 7.5): the side's field and rocket artillery.
        let ours: std::collections::BTreeSet<u32> = self.staff.tasks.values().copied().collect();
        artillery::think(view, &sit, &tu, &ours, self.staff.last_ops == Some(t), &mut th);
        self.subs.think();
        self.space.think(view, self.cfg.difficulty, &mut self.memory, &mut th);
        self.geo.think(view, self.cfg.profile, self.cfg.difficulty, &mut th);
        th
    }

    fn save(&self) -> Vec<u8> { bincode::serialize(self).expect("brain serialisation cannot fail") }
}

/// GNSS jammers (lot P11.5.i): a jammer jams its own side too, so the AI switches it on only
/// while an enemy contact is known within 1.5 times its airborne radius (aircraft, drones,
/// munitions, or forces that could call guided fire on it), and off once none is left.
/// End of P11.5: while its own drones fly or its own strikes run within the airborne radius, it
/// stays silent, unless the threat is in the air (an airborne contact within reach).
fn gnss_jammers(view: &SideView, th: &mut Thought) {
    use storm_core::engine::motion::distance;
    use storm_core::engine::missions::{MissionKind, MissionState};
    use storm_core::engine::{Command, Motion};
    let contacts = view.contacts();
    let own = view.own();
    let missions = view.missions();
    for u in &own {
        let Some((on, air)) = view.gnss_jammer(u.id) else { continue };
        if air <= 0.0 || !view.reachable(u.id) { continue; }
        let reach = 1.5 * air;
        let near: Vec<_> = contacts.iter().filter(|c| distance(u.lat, u.lon, c.lat, c.lon) <= reach).collect();
        let air_threat = near.iter().any(|c| c.domain == storm_core::engine::sense::AIR);
        let drones = own.iter().any(|d| matches!(d.motion, Motion::Air(_)) && view.domain(d) != 0 && view.gnss_drone(d.id) && distance(u.lat, u.lon, d.lat, d.lon) <= air);
        let strikes = missions.iter().any(|m| m.state == MissionState::Active && matches!(m.kind, MissionKind::Strike { .. } | MissionKind::Sead { .. })
            && m.kind.zone().is_some_and(|z| distance(u.lat, u.lon, z.lat, z.lon) <= air));
        let hold = (drones || strikes) && !air_threat;
        let want = !near.is_empty() && !hold;
        if want != on {
            // Lot M30a (point 27.22): this jammer only (it switched every jammer of the unit).
            th.orders.push(Command::SetJammer { unit: u.id, kind: storm_core::engine::JAM_GNSS, on: want });
            let km = format!("{:.0}", reach / 1000.0);
            let key = if want { "ai.gnss_on" } else if hold { "ai.gnss_hold" } else { "ai.gnss_off" };
            th.decisions.push((Level::Tactical, msg(key, &[&km])));
        }
    }
}

/// Satellite communications jammers (lot P11.6.h): like the GNSS jammers, on while an enemy
/// contact is known within 1.5 times the radius, off once none is left; silent while the side's
/// own drones steered by satellite operate within the radius (the jammer cuts every terminal
/// near it), unless the threat is in the air.
fn satcom_jammers(view: &SideView, th: &mut Thought) {
    use storm_core::engine::motion::distance;
    use storm_core::engine::Command;
    let contacts = view.contacts();
    let own = view.own();
    for u in &own {
        let Some((on, range)) = view.satcom_jammer(u.id) else { continue };
        if range <= 0.0 || !view.reachable(u.id) { continue; }
        let reach = 1.5 * range;
        let near: Vec<_> = contacts.iter().filter(|c| distance(u.lat, u.lon, c.lat, c.lon) <= reach).collect();
        let air_threat = near.iter().any(|c| c.domain == storm_core::engine::sense::AIR);
        let drones = own.iter().any(|d| view.sat_drone(d.id) && distance(u.lat, u.lon, d.lat, d.lon) <= range);
        let hold = drones && !air_threat;
        // Lot P12.7: jamming the imaging satellites is an act of level 2: never above the allowed level.
        let capped = view.geo_on() && view.geo_allowed() < 2;
        let want = !near.is_empty() && !hold && !capped;
        // Lot M30a (point 27.22): each kind of jammer has its own switch now.
        if want != on {
            th.orders.push(Command::SetJammer { unit: u.id, kind: storm_core::engine::JAM_SATCOM, on: want });
            let km = format!("{:.0}", reach / 1000.0);
            let key = if want { "ai.satcom_on" } else if hold { "ai.satcom_hold" } else { "ai.satcom_off" };
            th.decisions.push((Level::Tactical, msg(key, &[&km])));
        }
    }
}

/// Lot M30a (point 27.22): radar and communications jammers, which the AI never switched on by
/// themselves (they came on with a GNSS jammer of the same unit). A radar jammer (self-protection
/// or escort) is on while an enemy aircraft or ship is known within `RADAR_JAM_REACH`; a communications jammer while an enemy ground or surface contact is
/// known within `COMM_JAM_REACH` (it spares its own side's radios). Both off when the threat is
/// gone; a jammer radiates and gives the unit away to the enemy radar detectors. Hypotheses H.
pub const RADAR_JAM_REACH: f64 = 100_000.0;
pub const COMM_JAM_REACH: f64 = 30_000.0;
fn radar_comm_jammers(view: &SideView, th: &mut Thought) {
    use storm_core::engine::motion::distance;
    use storm_core::engine::sense::{AIR, LAND, SURFACE};
    use storm_core::engine::Command;
    let contacts = view.contacts();
    let own = view.own();
    for u in &own {
        if !view.reachable(u.id) { continue; }
        // Lot M31d (point 26.10): a jammer run by its escort mission is left to it.
        // Lot V0d: so are the jammers of an electronic support mission's aircraft.
        let ews = view.ew_support_jamming(u.id);
        if let Some(on) = view.radar_jammer(u.id).filter(|_| !ews && !view.escort_jamming(u.id)) {
            let threat = contacts.iter().any(|c| c.domain & (AIR | SURFACE) != 0 && distance(u.lat, u.lon, c.lat, c.lon) <= RADAR_JAM_REACH);
            if threat != on {
                th.orders.push(Command::SetJammer { unit: u.id, kind: storm_core::engine::JAM_RADAR, on: threat });
                th.decisions.push((Level::Tactical, msg(if threat { "ai.radar_jam_on" } else { "ai.radar_jam_off" }, &[&format!("{:.0}", RADAR_JAM_REACH / 1000.0)])));
            }
        }
        if let Some(on) = view.comm_jammer(u.id).filter(|_| !ews) {
            let enemy = contacts.iter().any(|c| c.domain & (LAND | SURFACE) != 0 && distance(u.lat, u.lon, c.lat, c.lon) <= COMM_JAM_REACH);
            let want = enemy;
            if want != on {
                th.orders.push(Command::SetJammer { unit: u.id, kind: storm_core::engine::JAM_COMMS, on: want });
                let key = if want { "ai.comm_jam_on" } else { "ai.comm_jam_off" };
                th.decisions.push((Level::Tactical, msg(key, &[&format!("{:.0}", COMM_JAM_REACH / 1000.0)])));
            }
        }
    }
}

/// Counter-battery on an early warning (lot P11.7, decision of P, 29/11/2026): the launch point of
/// a ballistic missile located by the side's satellites is struck by the nearest own ground unit
/// that can reach it (artillery, rockets, missiles) and has no attack order yet.
fn counter_battery(view: &SideView, th: &mut Thought) {
    use storm_core::engine::motion::distance;
    use storm_core::engine::Command;
    let warnings = view.fresh_warnings();
    if warnings.is_empty() { return; }
    let own = view.own();
    let mut busy: Vec<storm_core::engine::UnitId> = Vec::new();
    for w in warnings {
        let pick = own.iter().filter(|u| view.is_ground(u) && view.reachable(u.id) && !view.attacking(u.id) && !busy.contains(&u.id) && view.can_attack(u.id, w.contact))
            .min_by(|a, b| distance(a.lat, a.lon, w.lat, w.lon).total_cmp(&distance(b.lat, b.lon, w.lat, w.lon)).then(a.id.cmp(&b.id)));
        if let Some(u) = pick {
            th.orders.push(Command::Attack { unit: u.id, contact: w.contact });
            busy.push(u.id);
            let km = format!("{:.0}", distance(u.lat, u.lon, w.lat, w.lon) / 1000.0);
            th.decisions.push((Level::Tactical, msg("ai.counter_battery", &[&w.contact, &km])));
        }
    }
}

/// Whether a remembered enemy enters the commander's estimates now (difficulty: memories older
/// than `memory_s` are ignored, point 27.23: never the scenario's initial intelligence).
pub(crate) fn in_estimates(k: u32, e: &situation::Estimate, t: Tick, memory_s: f64) -> bool {
    k >= INTEL_CONTACTS || e.live || (t.0.saturating_sub(e.seen.0)) as f64 * storm_core::time::TICK_S <= memory_s
}

/// Every contact remembered, noticed from the start (states saved before point 7.8).
fn all_noticed(m: &situation::Memory) -> BTreeMap<u32, Tick> { m.enemies.keys().filter(|k| **k < INTEL_CONTACTS).map(|k| (*k, Tick(0))).collect() }

fn rebuild(side: u8, state: &[u8]) -> Result<Box<dyn Commander>, String> {
    let b: Brain = match bincode::deserialize::<Brain>(state) {
        Ok(b) => b,
        // States older than point 26.3 (no submarine depths) and 7.8 (what was remembered counts as noticed).
        Err(e) => match bincode::deserialize::<BrainV7>(state).map(|o| Brain { side: o.side, cfg: o.cfg, calls: o.calls, memory: o.memory, staff: o.staff, space: o.space, geo: o.geo, noticed: o.noticed, subs: o.subs, naval: o.naval, maneuver: o.maneuver.into(), tune: None })
            .or_else(|_| bincode::deserialize::<BrainV6>(state).map(|o| Brain { side: o.side, cfg: o.cfg, calls: o.calls, memory: o.memory, staff: o.staff, space: o.space, geo: o.geo, noticed: o.noticed, subs: o.subs, naval: o.naval, maneuver: Default::default(), tune: None }))
            .or_else(|_| bincode::deserialize::<BrainV5>(state).map(|o| Brain { side: o.side, cfg: o.cfg, calls: o.calls, memory: o.memory, staff: o.staff, space: o.space, geo: o.geo, noticed: o.noticed, subs: o.subs, naval: Default::default(), maneuver: Default::default(), tune: None }))
            .or_else(|_| bincode::deserialize::<BrainV4>(state).map(|o| Brain { side: o.side, cfg: o.cfg, calls: o.calls, memory: o.memory, staff: o.staff, space: o.space, geo: o.geo, noticed: o.noticed, subs: Default::default(), naval: Default::default(), maneuver: Default::default(), tune: None }))
            .or_else(|_| bincode::deserialize::<BrainV3>(state).map(|o| Brain { side: o.side, cfg: o.cfg, calls: o.calls, noticed: all_noticed(&o.memory), memory: o.memory, staff: o.staff, space: o.space, geo: o.geo, subs: Default::default(), naval: Default::default(), maneuver: Default::default(), tune: None }))
            .or_else(|_| bincode::deserialize::<BrainV2>(state).map(|o| Brain { side: o.side, cfg: o.cfg, calls: o.calls, noticed: all_noticed(&o.memory), memory: o.memory, staff: o.staff, space: o.space, geo: geo::GeoAi::default(), subs: Default::default(), naval: Default::default(), maneuver: Default::default(), tune: None })) {
            Ok(b) => b,
            Err(_) => {
                let o: BrainV1 = bincode::deserialize(state).map_err(|_| format!("AI state of side {side}: {e}"))?;
                Brain { side: o.side, cfg: o.cfg, calls: o.calls, noticed: all_noticed(&o.memory), memory: o.memory, staff: o.staff, space: space::SpaceAi::default(), geo: geo::GeoAi::default(), subs: Default::default(), naval: Default::default(), maneuver: Default::default(), tune: None }
            }
        },
    };
    if b.side != side { return Err(format!("AI state of side {side} belongs to side {}", b.side)); }
    Ok(Box::new(b))
}

/// Lets the engine rebuild the commanders of a save or a replay, and make those of a delegation
/// (`Command::Delegate`, registry 26.32). Call once at start-up.
pub fn install() { storm_core::engine::ai::install(rebuild); storm_core::engine::ai::install_maker(make); }

impl Config {
    /// Registry 26.32: the settings as `Command::Delegate` carries them (doctrine, profile,
    /// difficulty, in the order of their enums).
    pub fn code(&self) -> [u8; 3] { [self.doctrine as u8, self.profile as u8, self.difficulty as u8] }
    /// Back from `code`; out-of-range numbers give NATO, methodical, veteran (the defaults).
    pub fn from_code(c: [u8; 3]) -> Config {
        Config {
            doctrine: if c[0] == 1 { Doctrine::Russia } else { Doctrine::Nato },
            profile: match c[1] { 0 => Profile::Aggressive, 1 => Profile::Cautious, 3 => Profile::Opportunist, _ => Profile::Methodical },
            difficulty: match c[2] { 0 => Difficulty::Recruit, 2 => Difficulty::Expert, _ => Difficulty::Veteran },
        }
    }
}

/// The settings of a delegated commander by default (point 7.7): NATO, methodical, veteran.
pub const DELEGATE_DEFAULT: Config = Config { doctrine: Doctrine::Nato, profile: Profile::Methodical, difficulty: Difficulty::Veteran };

fn make(side: u8, cfg: [u8; 3]) -> Box<dyn Commander> { Box::new(Brain::new(side, Config::from_code(cfg))) }

/// Give `side` of `engine` to a new commander.
pub fn attach(engine: &mut storm_core::engine::Engine, side: u8, cfg: Config) { attach_with(engine, side, cfg, &[]); }

/// Same, with initial intelligence on the enemy.
pub fn attach_with(engine: &mut storm_core::engine::Engine, side: u8, cfg: Config, intel: &[Intel]) {
    install();
    engine.attach_commander(Box::new(Brain::new(side, cfg).with_intel(intel)));
}

/// Tests: give `side` to a new commander whose doctrine is changed by `tune` at each call.
pub fn attach_tuned(engine: &mut storm_core::engine::Engine, side: u8, cfg: Config, tune: fn(&mut doctrine::Tuning)) {
    install();
    engine.attach_commander(Box::new(Brain { tune: Some(Tune(tune)), ..Brain::new(side, cfg) }));
}

#[cfg(test)]
mod tests;

/// A message for the decision log, `@key|arg…`, put into words when shown
/// (`storm_scenario::i18n`; an argument starting with `~` is itself a key).
pub(crate) fn msg(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}
