//! Registry 24.20 (lot blocages 1). Hypothesis H: an ordered FPV attack is a
//! disposable board-game action. One draw at arrival resolves it, with half
//! the daylight chance at night. A success uses the scenario's existing damage
//! equivalent. The aircraft, contact and operator link are ordinary game units.

use super::{Engine, Rate, Task, Unit, UnitId, combat, motion, sense, support, weapons};
use crate::rng::{Stream, uniform};
use crate::time::Tick;

/// Hypothesis H (P, 28/12/2026; 0.4 before): daylight chance to reach the target, the middle of the
/// 20 to 40 % of the RUSI (Tactical Developments During the Third Year, February 2025).
const DAY_SUCCESS: f64 = 0.3;
/// Hypothesis H, lot blocages 1: multiplier in darkness.
const NIGHT_MULTIPLIER: f64 = 0.5;
/// Use the existing contact-action radius to resolve arrival on the map.
const ARRIVAL: f64 = weapons::RAM_RADIUS;
/// Name of the direct-fire model an FPV success uses against an armoured vehicle (the scenario
/// adds it from the RPG-7 of the base); its effects have their own odds (`combat::effect_of_fpv`).
pub const ARMOUR_MODEL: &str = "FPV";

impl Engine {
    fn fpv_charge(&self, unit: UnitId) -> Option<(usize, u32)> {
        self.arsenal(unit)?.launchers.iter().enumerate().find_map(|(i, l)| {
            (l.ready > 0 && self.weapon_model(l.weapon)?.kind == weapons::WeaponKind::Fpv)
                .then_some((i, l.weapon))
        })
    }

    pub(super) fn has_fpv_charge(&self, unit: UnitId) -> bool { self.fpv_charge(unit).is_some() }

    fn fpv_track(&self, u: &Unit, contact: u32) -> Option<&sense::Track> {
        self.world.resource::<sense::Pictures>().0.get(&u.side)?.tracks.get(&contact)
            // P45: only a confirmed contact, the kind the player and the AI are shown (a contact
            // not yet confirmed holds a provisional number that changes at its confirmation).
            .filter(|tr| tr.hits >= 3 && tr.solved && weapons::domain_index(if tr.domain != 0 { tr.domain } else { tr.sensed }) == Some(2))
    }

    pub(super) fn can_order_fpv(&self, unit: UnitId, contact: u32) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive && !u.neutral()) else { return false };
        if self.is_carried(unit) || self.link_loss().is_lost(unit) || self.operator_link_lost(unit) {
            return false;
        }
        let Some(tr) = self.fpv_track(&u, contact) else { return false };
        !self.neutral_track(tr) && self.roe_at_contact(unit, contact) != Some(weapons::RoeLevel::Hold)
    }

    pub(super) fn run_fpv(&mut self, t: Tick) {
        if !Rate::Hz10.due(t) || self.world.resource::<weapons::Attacks>().0.is_empty() { return; }
        let orders: Vec<_> = self.world.resource::<weapons::Attacks>().0.iter().filter_map(|(&id, &contact)| {
            self.fpv_charge(id).map(|charge| (id, contact, charge))
        }).collect();
        for (id, contact, (launcher, weapon)) in orders {
            if !self.can_order_fpv(id, contact) {
                self.world.resource_mut::<weapons::Attacks>().0.remove(&id);
                continue;
            }
            let u = self.unit(id).expect("checked attacker");
            let tr = self.fpv_track(&u, contact).expect("checked track");
            let (lat, lon) = (tr.lat, tr.lon);
            // Same rule as a munition sent at a land contact: at the place of the contact, the unit
            // behind it is found within the radius of a company position (contacts are not exact).
            let there = motion::distance(u.lat, u.lon, lat, lon) <= ARRIVAL;
            let ground_target = self.unit(tr.src).filter(|x| x.alive && x.side != u.side
                && !x.neutral() && !self.is_carried(x.id) && weapons::domain_index(sense::domain_of(x)) == Some(2));
            let gap = ground_target.as_ref().map(|x| motion::distance(u.lat, u.lon, x.lat, x.lon));
            if let (Some(target), Some(gap)) = (ground_target, gap)
                && !matches!(u.task, Task::Grounded { .. })
                && (gap <= ARRIVAL || there && gap <= weapons::LAND_STRIKE_RADIUS)
                && self.fpv_within_fibre(id, &target)
            {
                self.finish_fpv(t, u, target, launcher, weapon);
                continue;
            }
            // Nothing left at the contact: the order ends, the drone stays available.
            if there {
                self.world.resource_mut::<weapons::Attacks>().0.remove(&id);
                self.world.resource_mut::<weapons::EngageLog>().push(weapons::Event::FpvGone { t, unit: id });
                continue;
            }
            // Let the move order and the existing tether handle movement and fibre limits.
            // A stopped drone beyond reach keeps waiting for another player order.
            if t.0.is_multiple_of(100) {
                self.route_fpv(t, u, lat, lon);
            }
        }
    }

    fn fpv_within_fibre(&self, unit: UnitId, target: &Unit) -> bool {
        let Some((used, max)) = self.fiber_reach(unit) else { return true };
        let origin = self.link_loss().drones[&unit].origin;
        used < max && motion::distance(origin.0, origin.1, target.lat, target.lon) < max
    }

    fn route_fpv(&mut self, t: Tick, u: Unit, lat: f64, lon: f64) {
        let goal = super::Command::Goto { unit: u.id, lat, lon, speed: u.max_speed };
        if let Some((_, max)) = self.fiber_reach(u.id) {
            let origin = self.link_loss().drones[&u.id].origin;
            if motion::distance(origin.0, origin.1, lat, lon) >= max
                && matches!(u.task, Task::Idle)
                && motion::distance(origin.0, origin.1, u.lat, u.lon) + ARRIVAL.max(u.max_speed) >= max
            {
                self.world.resource_mut::<weapons::Attacks>().0.remove(&u.id);
                return;
            }
        }
        self.exec(t, goal);
    }

    /// A success against a tank or a carrier: a shaped-charge round that has hit, resolved by the
    /// direct-fire chain with the odds of an FPV drone. False for any other target.
    fn fpv_on_armour(&mut self, t: Tick, u: &Unit, target: &Unit) -> bool {
        let armoured = self.world.resource::<combat::Vehicles>().0.get(&target.id).is_some_and(|v| !matches!(v.class, combat::VClass::Light));
        let model = self.world.resource::<combat::DirectModels>().0.iter().position(|m| m.name == ARMOUR_MODEL);
        let (true, Some(model)) = (armoured, model) else { return false };
        let mut bf = self.world.resource_mut::<combat::Battlefield>();
        let shot = combat::Shot { id: bf.next_shot, shooter: u.id, target: target.id, model: model as u32, round: combat::Round::Heat,
            fired: t, impact: t, p_hit: 1.0, range: 0.0, hull_down: false };
        bf.next_shot += 1;
        bf.shots.push(shot);
        true
    }

    fn finish_fpv(&mut self, t: Tick, u: Unit, target: Unit, launcher: usize, weapon: u32) {
        let day = !support::dark(self.world.resource::<super::Epoch>(), t, target.lat, target.lon);
        let chance = DAY_SUCCESS * if day { 1.0 } else { NIGHT_MULTIPLIER };
        let success = uniform(self.seed(), Stream::Fpv, u64::from(u.id.0), u64::from(target.id.0), 0) < chance;
        if success {
            let model = self.weapon_model(weapon).expect("checked FPV effect");
            let hit = weapons::Hit { target: target.id, radar_hit: false, outcome: weapons::Outcome::Impact,
                explosive: model.explosive, hits: 1, rel: 0.0, below: false, damage: model.damage,
                kind: weapons::WeaponKind::Fpv, miss: 0.0, salt: u.id.0 };
            if !self.fpv_on_armour(t, &u, &target) {
                // The weapon schedule applies the effect later in this same tick.
                self.world.resource_mut::<weapons::PendingEffects>().0.push(hit);
            }
        }
        self.world.resource_mut::<weapons::EngageLog>().push(weapons::Event::Fpv { t, unit: u.id, target: target.id, success });
        self.world.resource_mut::<weapons::Arsenals>().0.get_mut(&u.id).expect("checked arsenal").launchers[launcher].ready = 0;
        self.world.resource_mut::<weapons::Attacks>().0.remove(&u.id);
        let mut unit = self.world.get_mut::<Unit>(self.index[&u.id]).expect("indexed FPV");
        unit.alive = false;
        unit.spd = 0.0;
        unit.cmd_spd = 0.0;
        unit.task = Task::Idle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Command, Motion, UnitSpec, save::Snapshot, tests::{launcher, mover}};
    use crate::math::DEG;

    const FPV: UnitId = UnitId(1);
    const TARGET: UnitId = UnitId(2);
    const CONTACT: u32 = 91;

    fn world(min: f64, max: f64, night: bool, distance: f64) -> Engine {
        let seed = (0..1000).find(|&seed| {
            let roll = uniform(seed, Stream::Fpv, u64::from(FPV.0), u64::from(TARGET.0), 0);
            (min..max).contains(&roll)
        }).unwrap();
        let mut engine = Engine::new(seed);
        engine.set_start(crate::astro::unix_time(2026, 6, 21, if night { 0 } else { 12 }, 0, 0.0));
        engine.spawn(UnitSpec { max_speed: 45.0, ..mover(1, 0, 20.0, 0.0, 60.0, 0.0, 0.0) }).unwrap();
        let ground = engine.add_ground_model(crate::ground::GroundModel::on_foot());
        let (lat, lon) = motion::destination(20.0 * DEG, 0.0, 0.0, distance);
        engine.spawn(UnitSpec { motion: Motion::Ground(ground), lat, lon, ..mover(2, 1, 20.0, 0.0, 0.0, 0.0, 0.0) }).unwrap();
        engine.set_damage_points(TARGET, 50.0).unwrap();
        let w = engine.add_weapon_model(weapons::WeaponModel {
            name: "test FPV".into(), kind: weapons::WeaponKind::Fpv, range_min: [0.0; 4],
            range_max: [0.0; 4], speed: 0.0, explosive: 2.0, pok: [0.0; 4], needs_channel: false,
            kin: None, profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
            stage: None, seeker: None, lethal_radius: 0.0, decoy: None, cep: [0.0; 2], rounds: 1,
            torpedo: None, wire: false, damage: 2.0, rcs: 0.0,
        });
        engine.fit_weapons(FPV, weapons::Arsenal { launchers: vec![launcher(w, 1, 0, 0, 0)], ..Default::default() }).unwrap();
        engine.world.resource_mut::<sense::Pictures>().0.entry(0).or_default().tracks.insert(CONTACT, sense::Track {
            contact: CONTACT, first: Tick(0), last: Tick(0), lat, lon, alt: 0.0, hdg: 0.0, spd: 0.0, error: 0.0,
            class: sense::Class::Identified, domain: sense::LAND, by: 0, hits: sense::PLANNED_HITS,
            vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: Tick(0), solved: true, sensed: sense::LAND,
            bearings: Vec::new(), src: TARGET, covered: Default::default(),
        });
        engine
    }

    fn result(engine: &Engine) -> Vec<bool> {
        engine.engagements().iter().filter_map(|ev| {
            if let weapons::Event::Fpv { unit: FPV, target: TARGET, success, .. } = ev { Some(*success) } else { None }
        }).collect()
    }

    #[test]
    fn fpv_consumes_the_drone_and_uses_the_damage_chain_on_daylight_success() {
        let mut e = world(0.15, 0.3, false, 150.0);
        e.run_until(Tick(200)); // No implicit attack.
        assert!(result(&e).is_empty());
        assert!(e.unit(FPV).unwrap().alive);
        assert!(e.can_attack(FPV, CONTACT));
        e.submit(Command::Attack { unit: FPV, contact: CONTACT });
        e.run_until(Tick(350));
        assert!(e.unit(FPV).unwrap().alive);
        let mut resumed = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
        e.run_until(Tick(1200));
        resumed.run_until(e.tick());
        assert_eq!(result(&e), [true]);
        assert!(!e.unit(FPV).unwrap().alive);
        assert!(e.harm(TARGET).is_some_and(|h| h.hits == 1));
        assert_eq!(e.fingerprint(), resumed.fingerprint());
        assert_eq!(e.engagements(), resumed.engagements());
        let saved_after = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
        assert_eq!(Engine::from_snapshot(&saved_after).unwrap().engagements(), e.engagements());
    }

    #[test]
    fn fpv_night_halves_the_chance_and_a_miss_still_consumes_the_drone() {
        for (min, max, night, hit) in [(0.15, 0.3, true, false), (0.0, 0.15, true, true), (0.3, 1.0, false, false)] {
            let mut e = world(min, max, night, 0.0);
            e.submit(Command::Attack { unit: FPV, contact: CONTACT });
            e.run_until(Tick(300));
            assert_eq!(result(&e), [hit]);
            assert!(!e.unit(FPV).unwrap().alive);
            assert_eq!(e.harm(TARGET).is_some(), hit);
        }
    }

    #[test]
    fn fpv_order_ends_and_the_drone_is_kept_when_nothing_is_left_at_the_contact() {
        let mut e = world(0.0, 0.15, false, 0.0);
        e.world.get_mut::<Unit>(e.index[&TARGET]).unwrap().alive = false;
        e.submit(Command::Attack { unit: FPV, contact: CONTACT });
        e.run_until(Tick(300));
        assert!(result(&e).is_empty());
        assert!(e.engagements().iter().any(|x| matches!(x, weapons::Event::FpvGone { unit: FPV, .. })));
        assert_eq!(e.attack_of(FPV), None);
        assert!(e.unit(FPV).unwrap().alive);
    }

    #[test]
    fn fpv_link_loss_cancels_the_attack_without_spending_the_drone() {
        use crate::engine::comms::{CommFit, CommModel, CommRole};
        let mut e = world(0.0, 0.15, false, 600.0);
        let radio = e.add_comm_model(CommModel { name: "operator".into(), role: CommRole::Voice, family: 1,
            range: 100.0, quality: 1, latency: 2, beyond_los: false, secure: true,
            jam_resistant: false, lpi: false, band: (3e7, 3e8), ground_wave: false });
        let mut model = crate::engine::comms::fpv_radio_link();
        model.range = 100.0;
        let drone_radio = e.add_comm_model(model);
        e.spawn(mover(3, 0, 20.0, 0.0, 60.0, 0.0, 0.0)).unwrap();
        e.fit_comms(UnitId(3), vec![CommFit { model: radio, relay: true }]).unwrap();
        e.fit_comms(FPV, vec![CommFit { model: drone_radio, relay: false }]).unwrap();
        e.set_link_drone(FPV);
        e.submit(Command::Attack { unit: FPV, contact: CONTACT });
        e.run_until(Tick(2400));
        assert!(e.link_loss().is_lost(FPV));
        assert_eq!(e.attack_of(FPV), None);
        assert!(e.unit(FPV).unwrap().alive);
        assert!(result(&e).is_empty());
    }

    #[test]
    fn fpv_fibre_range_blocks_arrival_even_inside_the_game_radius() {
        let mut e = world(0.0, 0.15, false, 207.0);
        let fibre = e.add_comm_model(crate::engine::comms::fiber_link(200.0));
        e.fit_comms(FPV, vec![crate::engine::comms::CommFit { model: fibre, relay: false }]).unwrap();
        e.set_link_drone(FPV);
        e.submit(Command::Attack { unit: FPV, contact: CONTACT });
        e.run_until(Tick(1400));
        assert_eq!(e.attack_of(FPV), None);
        assert!(e.unit(FPV).unwrap().alive);
        assert!(e.fiber_reach(FPV).unwrap().0 <= 200.0);
        assert!(result(&e).is_empty());
    }
}
