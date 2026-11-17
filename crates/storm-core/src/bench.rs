//! Reference scenario (from the E12 proof of concept): two sides converging over the
//! Baltic with fighters, AEW, ships and ground units; 1 Hz sensors, 10 Hz platforms,
//! 100 Hz weapons. Used for performance budgets and the cross-platform determinism test.

use crate::math::{self, DEG, R_EARTH, sq};
use crate::rng::{uniform, Fingerprint, Stream};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::SingleThreadedExecutor;
use rayon::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Fighter, Aew, Ship, Ground }

#[derive(Component, Clone, Copy)]
pub struct Unit { pub id: u32, pub side: u8, pub kind: Kind }
#[derive(Component, Clone, Copy)]
pub struct Geo { pub lat: f64, pub lon: f64, pub alt: f64, pub hdg: f64, pub spd: f64 }
#[derive(Component)]
pub struct Health(pub i32);
#[derive(Component)]
pub struct Ammo(pub u32);
#[derive(Component)]
pub struct Missile { id: u32, target: u32, x: f64, y: f64, z: f64, speed: f64, life: f64 }

#[derive(Resource)]
struct Sim { seed: u64, tick: Tick, next_missile: u32, cap: usize, combat: bool, launches: u64, hits: u64, detections: u64 }
#[derive(Resource, Default)]
struct Contacts { by_side: [BTreeMap<u32, f64>; 2] }
#[derive(Resource, Default)]
struct Snapshot { pos: Vec<(f64, f64, f64)>, alive: Vec<bool> }

/// Parameters of a reference run.
#[derive(Clone, Copy, Debug)]
pub struct BenchConfig { pub units: usize, pub combat: bool, pub missile_cap: usize, pub seed: u64 }
impl Default for BenchConfig {
    fn default() -> Self { BenchConfig { units: 2000, combat: true, missile_cap: 200, seed: 0x5702_2026 } }
}

/// Counters after a run.
#[derive(Clone, Copy, Debug)]
pub struct BenchReport { pub launches: u64, pub hits: u64, pub detections: u64, pub alive: usize, pub missiles_in_flight: usize, pub hash: u64 }

fn ecef(lat: f64, lon: f64, alt: f64) -> (f64, f64, f64) {
    let r = R_EARTH + alt;
    let cl = math::cos(lat);
    (r * cl * math::cos(lon), r * cl * math::sin(lon), r * math::sin(lat))
}
fn haversine(a: &Geo, b: &Geo) -> f64 {
    let s = sq(math::sin((b.lat - a.lat) / 2.0)) + math::cos(a.lat) * math::cos(b.lat) * sq(math::sin((b.lon - a.lon) / 2.0));
    2.0 * R_EARTH * math::asin(math::sqrt(s))
}
/// Radar horizon with standard refraction (m).
fn horizon(h1: f64, h2: f64) -> f64 { 4120.0 * (math::sqrt(h1.max(1.0)) + math::sqrt(h2.max(1.0))) }
/// (reference detection range, weapon range) in metres.
fn sensor(k: Kind) -> (f64, f64) {
    match k { Kind::Fighter => (150e3, 80e3), Kind::Aew => (400e3, 0.0), Kind::Ship => (200e3, 150e3), Kind::Ground => (5e3, 4e3) }
}
/// Sensor domain: an air-search radar does not see tanks, etc.
fn sees(s: Kind, t: Kind) -> bool {
    let air = matches!(t, Kind::Fighter | Kind::Aew);
    match s { Kind::Fighter | Kind::Aew | Kind::Ship => air || t == Kind::Ship, Kind::Ground => t == Kind::Ground || air }
}

fn move_platforms(mut q: Query<(&Unit, &mut Geo, &Health)>) {
    let dt = TICK_S * 10.0;
    let mut v: Vec<Mut<Geo>> = q.iter_mut().filter(|(_, _, h)| h.0 > 0).map(|(_, g, _)| g).collect();
    v.par_iter_mut().for_each(|g| {
        let d = g.spd * dt / R_EARTH;
        let (sl, cl, sd, cd) = (math::sin(g.lat), math::cos(g.lat), math::sin(d), math::cos(d));
        let lat2 = math::asin(sl * cd + cl * sd * math::cos(g.hdg));
        let lon2 = g.lon + math::atan2(math::sin(g.hdg) * sd * cl, cd - sl * math::sin(lat2));
        g.lat = lat2;
        g.lon = lon2;
        if g.lon < 13.0 * DEG || g.lon > 23.0 * DEG || g.lat < 53.5 * DEG || g.lat > 58.0 * DEG {
            g.hdg = math::fmod(g.hdg + math::PI, math::TAU);
        }
    });
}

fn snapshot(q: Query<(&Unit, &Geo, &Health)>, mut s: ResMut<Snapshot>) {
    for (u, g, h) in q.iter() {
        let i = u.id as usize;
        s.pos[i] = ecef(g.lat, g.lon, g.alt);
        s.alive[i] = h.0 > 0;
    }
}

fn sensors(q: Query<(&Unit, &Geo, &Health)>, mut c: ResMut<Contacts>, mut sim: ResMut<Sim>) {
    let mut all: Vec<(Unit, Geo)> = q.iter().filter(|(_, _, h)| h.0 > 0).map(|(u, g, _)| (*u, *g)).collect();
    all.sort_by_key(|(u, _)| u.id);
    let cell = |g: &Geo| ((g.lat / DEG / 0.5) as i32, (g.lon / DEG / 0.8) as i32);
    let mut grid: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
    for (i, (_, g)) in all.iter().enumerate() { grid.entry(cell(g)).or_default().push(i); }
    let (seed, tick) = (sim.seed, sim.tick.0);
    let found: Vec<(u8, u32, f64)> = all.par_iter().flat_map_iter(|(su, sg)| {
        let (r0, _) = sensor(su.kind);
        let reach = (r0 / 55_000.0).ceil() as i32;
        let (ci, cj) = cell(sg);
        let mut out = Vec::new();
        for di in -reach..=reach {
            for dj in -reach..=reach {
                let Some(list) = grid.get(&(ci + di, cj + dj)) else { continue };
                for &k in list {
                    let (tu, tg) = &all[k];
                    if tu.side == su.side || !sees(su.kind, tu.kind) { continue; }
                    let r = haversine(sg, tg);
                    if r > r0 * 1.3 || r > horizon(sg.alt, tg.alt) { continue; }
                    let x = sq(sq(r0 / r.max(1.0)));
                    let pd = x / (1.0 + x);
                    if uniform(seed, Stream::Detection, tick, su.id as u64, tu.id as u64) < pd { out.push((su.side, tu.id, pd)); }
                }
            }
        }
        out
    }).collect();
    for s in c.by_side.iter_mut() { s.clear(); }
    sim.detections += found.len() as u64;
    for (side, id, q) in found {
        let e = c.by_side[side as usize].entry(id).or_insert(0.0);
        if q > *e { *e = q; }
    }
}

fn fire(mut cmd: Commands, mut q: Query<(&Unit, &Geo, &Health, &mut Ammo)>, c: Res<Contacts>, mut sim: ResMut<Sim>, snap: Res<Snapshot>, inflight: Query<&Missile>) {
    if !sim.combat { return; }
    let mut n = inflight.iter().count();
    let mut shooters: Vec<_> = q.iter_mut().filter(|(u, _, h, a)| h.0 > 0 && a.0 > 0 && sensor(u.kind).1 > 0.0).collect();
    shooters.sort_by_key(|(u, ..)| u.id);
    for (u, g, _, mut a) in shooters {
        if n >= sim.cap { break; }
        let range = sensor(u.kind).1;
        let me = ecef(g.lat, g.lon, g.alt);
        let mut best: Option<(f64, u32)> = None;
        for &tid in c.by_side[u.side as usize].keys() {
            let p = snap.pos[tid as usize];
            let d = math::sqrt(sq(p.0 - me.0) + sq(p.1 - me.1) + sq(p.2 - me.2));
            if d < range && best.is_none_or(|b| d < b.0) { best = Some((d, tid)); }
        }
        if let Some((_, tid)) = best {
            let id = sim.next_missile;
            sim.next_missile += 1;
            cmd.spawn(Missile { id, target: tid, x: me.0, y: me.1, z: me.2, speed: 1000.0, life: 180.0 });
            a.0 -= 1;
            n += 1;
            sim.launches += 1;
        }
    }
}

fn missiles(mut cmd: Commands, mut q: Query<(Entity, &mut Missile)>, snap: Res<Snapshot>, mut hp: Query<(&Unit, &mut Health)>, mut sim: ResMut<Sim>) {
    let mut v: Vec<(Entity, Mut<Missile>)> = q.iter_mut().collect();
    v.sort_by_key(|(_, m)| m.id);
    let res: Vec<Option<bool>> = v.par_iter_mut().map(|(_, m)| {
        let t = snap.pos[m.target as usize];
        let (dx, dy, dz) = (t.0 - m.x, t.1 - m.y, t.2 - m.z);
        let d = math::sqrt(dx * dx + dy * dy + dz * dz);
        let step = m.speed * TICK_S;
        m.life -= TICK_S;
        if !snap.alive[m.target as usize] || m.life <= 0.0 { return Some(false); }
        if d <= step { return Some(true); }
        m.x += dx / d * step;
        m.y += dy / d * step;
        m.z += dz / d * step;
        None
    }).collect();
    let seed = sim.seed;
    let mut kills: Vec<u32> = Vec::new();
    for ((e, m), r) in v.iter().zip(res) {
        if let Some(hit) = r {
            if hit && uniform(seed, Stream::Kill, m.id as u64, m.target as u64, 0) < 0.7 { kills.push(m.target); }
            cmd.entity(*e).despawn();
        }
    }
    kills.sort_unstable();
    if !kills.is_empty() {
        for (u, mut h) in hp.iter_mut() {
            if kills.binary_search(&u.id).is_ok() { h.0 -= 1; sim.hits += 1; }
        }
    }
}

/// The reference simulation.
pub struct Bench { world: World, fast: Schedule, plat: Schedule, slow: Schedule, tick: Tick }

impl Bench {
    pub fn new(cfg: BenchConfig) -> Bench {
        let mut world = World::new();
        world.insert_resource(Sim { seed: cfg.seed, tick: Tick(0), next_missile: 0, cap: cfg.missile_cap, combat: cfg.combat, launches: 0, hits: 0, detections: 0 });
        world.insert_resource(Contacts::default());
        let mut id = 0u32;
        let mix_n = [(Kind::Fighter, 0.30), (Kind::Aew, 0.01), (Kind::Ship, 0.19), (Kind::Ground, 0.50)];
        for side in 0..2u8 {
            for &(k, f) in &mix_n {
                let cnt = ((cfg.units as f64) * f / 2.0).round() as u32;
                for _ in 0..cnt {
                    let r = |s: u64| uniform(cfg.seed, Stream::Setup, id as u64, s, 0);
                    let lon0 = if side == 0 { 14.0 } else { 19.0 };
                    let (alt, spd) = match k { Kind::Fighter => (8000.0, 250.0), Kind::Aew => (9000.0, 150.0), Kind::Ship => (20.0, 8.0), Kind::Ground => (2.0, 8.0) };
                    let hdg = if side == 0 { 90.0 } else { 270.0 } * DEG + (r(3) - 0.5);
                    let ammo = match k { Kind::Fighter => 6, Kind::Ship => 16, Kind::Ground => 4, Kind::Aew => 0 };
                    world.spawn((Unit { id, side, kind: k },
                        Geo { lat: (54.0 + 3.5 * r(1)) * DEG, lon: (lon0 + 3.0 * r(2)) * DEG, alt, hdg, spd },
                        Health(2), Ammo(ammo)));
                    id += 1;
                }
            }
        }
        world.insert_resource(Snapshot { pos: vec![(0.0, 0.0, 0.0); id as usize], alive: vec![false; id as usize] });
        let mk = || { let mut s = Schedule::default(); s.set_executor(SingleThreadedExecutor::new()); s };
        let mut fast = mk();
        fast.add_systems((snapshot, missiles).chain());
        let mut plat = mk();
        plat.add_systems(move_platforms);
        let mut slow = mk();
        slow.add_systems((sensors, fire).chain());
        Bench { world, fast, plat, slow, tick: Tick(0) }
    }

    /// Advance one tick (10 ms of simulated time).
    pub fn step(&mut self) {
        self.world.resource_mut::<Sim>().tick = self.tick;
        if self.tick.every(10) { self.plat.run(&mut self.world); }
        if self.tick.every(100) { self.slow.run(&mut self.world); }
        self.fast.run(&mut self.world);
        self.tick.0 += 1;
    }

    pub fn tick(&self) -> Tick { self.tick }

    /// Fingerprint of the full state, independent of ECS storage order.
    pub fn report(&mut self) -> BenchReport {
        let mut v: Vec<(u32, u64, u64, u64, i32)> = self.world.query::<(&Unit, &Geo, &Health)>().iter(&self.world)
            .map(|(u, g, h)| (u.id, g.lat.to_bits(), g.lon.to_bits(), g.hdg.to_bits(), h.0)).collect();
        v.sort_unstable();
        let mut f = Fingerprint::default();
        for (a, b, c, d, e) in &v { for x in [*a as u64, *b, *c, *d, *e as u64] { f.add(x); } }
        let alive = v.iter().filter(|t| t.4 > 0).count();
        let missiles_in_flight = self.world.query::<&Missile>().iter(&self.world).count();
        let s = self.world.resource::<Sim>();
        BenchReport { launches: s.launches, hits: s.hits, detections: s.detections, alive, missiles_in_flight, hash: f.value() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(units: usize, ticks: u64) -> BenchReport {
        let mut b = Bench::new(BenchConfig { units, ..Default::default() });
        for _ in 0..ticks { b.step(); }
        b.report()
    }

    #[test]
    fn same_seed_same_state() {
        assert_eq!(run(300, 3000).hash, run(300, 3000).hash);
    }

    #[test]
    fn thread_count_does_not_change_state() {
        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap().install(|| run(300, 3000));
        let four = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap().install(|| run(300, 3000));
        assert_eq!(one.hash, four.hash);
    }
}
