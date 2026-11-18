//! Engine ↔ interface bridge (lot P2.7, ADR-09).
//!
//! The engine runs in the application process, on its own thread. The shell (this file) is the
//! only place that reads the wall clock: it paces the engine through `TimeControl`, which turns
//! elapsed wall time into a number of ticks; the simulation itself only sees ticks.
//!
//! * Engine → UI: a binary frame on a Tauri channel, 20 times per second (format below).
//! * UI → engine: typed commands (`sim_control`, `sim_order`), queued to the engine thread and
//!   submitted to the engine, which applies them at its next tick and journals them.
//!
//! Frame (little-endian): magic "STRM" | version u32 | frame u32 | tick u64 | paused u8 |
//! level u8 | downgraded u8 | reserved u8 | achieved f32 (simulated s per wall s) |
//! last order seq u32 | step time f32 (ms per frame) | units u32, then per unit (24 bytes):
//! id u32 | side u8 | alive u8 | heading u16 (0.01°) | lat f32 (°) | lon f32 (°) | alt f32 (m) | speed f32 (m/s).

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use storm_core::engine::clock::{Level, TimeControl, LEVELS};
use storm_core::engine::{Command, Engine, UnitId};
use storm_core::math::DEG;
use storm_core::time::TICK_S;
use storm_data::Base;
use tauri::ipc::{Channel, InvokeResponseBody};

pub const UNITS: usize = 2000;
const SEED: u64 = 0x5702_2026;
const FRAME: Duration = Duration::from_millis(16);
const PUBLISH: Duration = Duration::from_millis(50);
/// Work budget per frame: beyond it the frame counts as "behind" (TimeControl lowers the level).
const BUDGET: Duration = Duration::from_millis(12);
pub const FRAME_VERSION: u32 = 1;
pub const UNIT_BYTES: usize = 24;
pub const HEADER_BYTES: usize = 40;

/// Wall clock of the shell (pacing only; the engine never sees it).
#[allow(clippy::disallowed_methods)]
fn wall() -> Instant {
    Instant::now()
}

enum Ctl {
    Subscribe(Channel<InvokeResponseBody>),
    Pause(bool),
    Level(usize),
    Order(u32, Command),
    /// Snapshot of the current state (always taken between two ticks).
    Save(Sender<(Vec<u8>, u64)>),
    /// Replace the running engine (loaded save); the simulation is paused.
    Replace(Box<Engine>),
}

#[derive(Clone, serde::Serialize)]
pub struct UnitMeta {
    id: u32,
    side: u8,
    name: String,
    domain: String,
    sidc: String,
}

#[derive(Clone, serde::Serialize)]
pub struct SimInfo {
    ok: bool,
    message: String,
    base: String,
    seed: u64,
    levels: Vec<String>,
    units: Vec<UnitMeta>,
}

pub struct Sim {
    tx: Mutex<Option<Sender<Ctl>>>,
    info: Mutex<SimInfo>,
    base: Option<Arc<Base>>,
    land: Option<Arc<dyn storm_core::ground::Land>>,
}

fn metas(base: &Base, engine: &Engine) -> Vec<UnitMeta> {
    engine.units().iter().map(|u| {
        let p = &base.platforms[u.platform as usize];
        UnitMeta { id: u.id.0, side: u.side, name: p.name.clone(), domain: format!("{:?}", p.domain), sidc: storm_data::app6::sidc(p, u.side == 1) }
    }).collect()
}

/// Save folder: `STORM_SAVES`, else `Documents\STORM\sauvegardes` in the user's profile.
fn saves_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("STORM_SAVES") {
        return PathBuf::from(p);
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default();
    home.join("Documents").join("STORM").join("sauvegardes")
}

/// Equipment base: `STORM_BASE`, else a `storm-base*.bin` next to the executable, else the P0
/// base (format 5) in the STORM pCloud folder (read only; nothing is written or compiled there).
fn base_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("STORM_BASE") {
        return Some(PathBuf::from(p));
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf))
        && let Ok(it) = std::fs::read_dir(&dir)
    {
        let mut v: Vec<PathBuf> = it.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("storm-base") && n.ends_with(".bin")))
            .collect();
        v.sort();
        if let Some(p) = v.pop() {
            return Some(p);
        }
    }
    let p = PathBuf::from(r"P:\Mes projets\claude\STORM\database\storm-base-p0-format5.bin");
    p.is_file().then_some(p)
}

impl Sim {
    pub fn start() -> Sim {
        let fail = |message: String, base: String| Sim {
            tx: Mutex::new(None),
            info: Mutex::new(SimInfo { ok: false, message, base, seed: SEED, levels: vec![], units: vec![] }),
            base: None,
            land: None,
        };
        let Some(path) = base_path() else {
            return fail("equipment base not found (set STORM_BASE)".into(), String::new());
        };
        let shown = path.display().to_string();
        let base = match Base::load(&path) {
            Ok(b) => b,
            Err(e) => return fail(format!("equipment base: {e}"), shown),
        };
        let mut engine = match storm_scenario::build(&base, UNITS, SEED) {
            Ok(e) => e,
            Err(e) => return fail(format!("scenario: {e}"), shown),
        };
        let land = land();
        if let Some(l) = &land { engine.set_land(l.clone()); }
        let units = metas(&base, &engine);
        let levels = LEVELS.iter().map(|l| match l { Level::X(x) => format!("×{x}"), Level::Max => "max".into() }).collect();
        let (tx, rx) = channel();
        std::thread::Builder::new().name("storm-engine".into()).spawn(move || run(engine, rx)).expect("engine thread");
        Sim {
            tx: Mutex::new(Some(tx)),
            info: Mutex::new(SimInfo { ok: true, message: format!("{UNITS} units, reference scenario"), base: shown, seed: SEED, levels, units }),
            base: Some(Arc::new(base)),
            land,
        }
    }

    fn send(&self, c: Ctl) -> Result<(), String> {
        let g = self.tx.lock().map_err(|_| "engine lock poisoned")?;
        g.as_ref().ok_or("engine not running")?.send(c).map_err(|_| "engine thread stopped".into())
    }
}

/// Engine thread: pacing, commands, publication.
fn run(mut engine: Engine, rx: Receiver<Ctl>) {
    let mut tc = TimeControl::default();
    tc.paused = true;
    let mut subscribers: Vec<Channel<InvokeResponseBody>> = Vec::new();
    let mut last_seq = 0u32;
    let (mut frame_no, mut last_publish, mut last) = (0u32, wall(), wall());
    // Achieved compression over a sliding second.
    let (mut window_start, mut window_ticks, mut achieved) = (wall(), 0u64, 0.0f32);
    let mut step_ms = 0.0f32;
    let mut published_seq = 0u32;
    loop {
        for c in rx.try_iter() {
            match c {
                Ctl::Subscribe(ch) => subscribers.push(ch),
                Ctl::Pause(p) => tc.paused = p,
                Ctl::Level(i) => tc.set_level(i),
                Ctl::Order(seq, cmd) => {
                    engine.submit(cmd);
                    last_seq = last_seq.max(seq);
                }
                Ctl::Save(reply) => {
                    let _ = reply.send((engine.snapshot().to_bytes(), engine.tick().0));
                }
                Ctl::Replace(e) => {
                    engine = *e;
                    tc.paused = true;
                    published_seq = u32::MAX;      // publish the loaded state at once
                }
            }
        }
        let now = wall();
        let dt = now.duration_since(last).as_secs_f64();
        last = now;
        let n = tc.ticks_for_frame(dt, u64::MAX);
        let t0 = wall();
        let mut done = 0u64;
        while done < n && t0.elapsed() < BUDGET {
            engine.step();
            done += 1;
        }
        step_ms = 0.9 * step_ms + 0.1 * (t0.elapsed().as_secs_f32() * 1000.0);
        if !tc.paused && tc.level() != Level::Max {
            tc.report_frame(done < n, 30);
        }
        window_ticks += done;
        if window_start.elapsed() >= Duration::from_secs(1) {
            achieved = (window_ticks as f64 * TICK_S / window_start.elapsed().as_secs_f64()) as f32;
            window_start = wall();
            window_ticks = 0;
        }
        // Regular publication, or at once when a new order reached the engine (click → effect delay).
        if (last_publish.elapsed() >= PUBLISH || last_seq != published_seq) && !subscribers.is_empty() {
            published_seq = last_seq;
            last_publish = wall();
            frame_no = frame_no.wrapping_add(1);
            let level = LEVELS.iter().position(|l| *l == tc.level()).unwrap_or(0) as u8;
            let bytes = encode(&engine, frame_no, tc.paused, level, tc.downgraded, achieved, last_seq, step_ms);
            tc.downgraded = false;
            subscribers.retain(|ch| ch.send(InvokeResponseBody::Raw(bytes.clone())).is_ok());
        }
        let spent = now.elapsed();
        if spent < FRAME {
            std::thread::sleep(FRAME - spent);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn encode(engine: &Engine, frame: u32, paused: bool, level: u8, downgraded: bool, achieved: f32, last_seq: u32, step_ms: f32) -> Vec<u8> {
    let units = engine.units();
    let mut b = Vec::with_capacity(HEADER_BYTES + units.len() * UNIT_BYTES);
    b.extend_from_slice(b"STRM");
    b.extend_from_slice(&FRAME_VERSION.to_le_bytes());
    b.extend_from_slice(&frame.to_le_bytes());
    b.extend_from_slice(&engine.tick().0.to_le_bytes());
    b.extend_from_slice(&[paused as u8, level, downgraded as u8, 0]);
    b.extend_from_slice(&achieved.to_le_bytes());
    b.extend_from_slice(&last_seq.to_le_bytes());
    b.extend_from_slice(&step_ms.to_le_bytes());
    b.extend_from_slice(&(units.len() as u32).to_le_bytes());
    for u in &units {
        b.extend_from_slice(&u.id.0.to_le_bytes());
        let hdg = (u.hdg / DEG).rem_euclid(360.0);
        b.extend_from_slice(&[u.side, u.alive as u8]);
        b.extend_from_slice(&((hdg * 100.0) as u16).to_le_bytes());
        for v in [u.lat / DEG, u.lon / DEG, u.alt, u.spd] {
            b.extend_from_slice(&(v as f32).to_le_bytes());
        }
    }
    b
}

#[tauri::command]
pub fn sim_info(sim: tauri::State<'_, Sim>) -> SimInfo {
    sim.info.lock().map(|i| i.clone()).unwrap_or_else(|p| p.into_inner().clone())
}

#[derive(serde::Serialize)]
pub struct SaveEntry {
    name: String,
    bytes: u64,
    /// Seconds since 1970 (file modification time), for sorting and display.
    modified: u64,
}

/// Saves the running simulation (format STORMSAV, lot P1.6) in the save folder. File names come
/// from the simulated clock (`storm-J<day>-<hhmmss>.stormsav`), with a counter if taken.
#[tauri::command]
pub fn sim_save(sim: tauri::State<'_, Sim>) -> Result<SaveEntry, String> {
    let (tx, rx) = channel();
    sim.send(Ctl::Save(tx))?;
    let (bytes, tick) = rx.recv_timeout(Duration::from_secs(10)).map_err(|_| "engine did not answer")?;
    let dir = saves_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let s = tick / 100;
    let stem = format!("storm-J{}-{:02}{:02}{:02}", s / 86400, s / 3600 % 24, s / 60 % 60, s % 60);
    let mut name = format!("{stem}.stormsav");
    let mut k = 2;
    while dir.join(&name).exists() {
        name = format!("{stem}-{k}.stormsav");
        k += 1;
    }
    std::fs::write(dir.join(&name), &bytes).map_err(|e| e.to_string())?;
    Ok(SaveEntry { name, bytes: bytes.len() as u64, modified: 0 })
}

/// Saves in the save folder, most recent first.
#[tauri::command]
pub fn sim_saves() -> Vec<SaveEntry> {
    let mut v: Vec<SaveEntry> = std::fs::read_dir(saves_dir()).into_iter().flatten().filter_map(|e| {
        let e = e.ok()?;
        let name = e.file_name().into_string().ok()?;
        if !name.ends_with(".stormsav") {
            return None;
        }
        let m = e.metadata().ok()?;
        let modified = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        Some(SaveEntry { name, bytes: m.len(), modified })
    }).collect();
    v.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.cmp(&b.name)));
    v
}

/// Land data of the theatre (relief, bare earth, land cover) for ground vehicles, when the
/// geographic folder holds the engine grids (lot P3.5).
fn land() -> Option<Arc<dyn storm_core::ground::Land>> {
    let root = crate::geo::root();
    if !root.join("terrain").is_dir() { return None; }
    storm_geo::land::GeoLand::open(&root, 2048).ok().map(|g| Arc::new(g) as Arc<dyn storm_core::ground::Land>)
}

/// Loads a save by name: the engine is replaced and paused; returns the new unit list.
#[tauri::command]
pub fn sim_load(sim: tauri::State<'_, Sim>, name: String) -> Result<SimInfo, String> {
    if name.contains(['/', '\\']) || !name.ends_with(".stormsav") {
        return Err("invalid save name".into());
    }
    let base = sim.base.as_ref().ok_or("engine not running")?;
    let bytes = std::fs::read(saves_dir().join(&name)).map_err(|e| e.to_string())?;
    let snap = storm_core::engine::save::Snapshot::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let mut engine = Engine::from_snapshot(&snap).map_err(|e| format!("{name}: {e}"))?;
    if let Some(l) = &sim.land { engine.set_land(l.clone()); }
    if engine.units().iter().any(|u| u.platform as usize >= base.platforms.len()) {
        return Err(format!("{name}: made with another equipment base"));
    }
    let units = metas(base, &engine);
    sim.send(Ctl::Replace(Box::new(engine)))?;
    let mut info = sim.info.lock().map_err(|_| "info lock")?;
    info.units = units;
    info.message = format!("loaded {name}");
    Ok(info.clone())
}

#[tauri::command]
pub fn sim_subscribe(sim: tauri::State<'_, Sim>, channel: Channel<InvokeResponseBody>) -> Result<(), String> {
    sim.send(Ctl::Subscribe(channel))
}

/// `paused`: pause or run; `level`: index in the compression levels (×1 … max).
#[tauri::command]
pub fn sim_control(sim: tauri::State<'_, Sim>, paused: Option<bool>, level: Option<usize>) -> Result<(), String> {
    if let Some(p) = paused {
        sim.send(Ctl::Pause(p))?;
    }
    if let Some(l) = level {
        sim.send(Ctl::Level(l))?;
    }
    Ok(())
}

/// Orders from the interface. `kind`: "goto" (lat, lon in degrees, speed in m/s or the unit's
/// maximum) or "stop". `seq` is echoed in the frames once the order has reached the engine.
#[tauri::command]
pub fn sim_order(sim: tauri::State<'_, Sim>, seq: u32, unit: u32, kind: String, lat: Option<f64>, lon: Option<f64>, speed: Option<f64>) -> Result<(), String> {
    let id = UnitId(unit);
    let cmd = match kind.as_str() {
        "goto" => Command::Goto { unit: id, lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG, speed: speed.unwrap_or(f64::INFINITY) },
        "stop" => Command::Stop { unit: id },
        k => return Err(format!("unknown order {k}")),
    };
    sim.send(Ctl::Order(seq, cmd))
}

#[cfg(test)]
mod tests {
    use super::*;
    use storm_core::engine::UnitSpec;

    #[test]
    fn frame_layout() {
        let mut e = Engine::new(1);
        for i in 1..=3u32 {
            e.spawn(UnitSpec { id: UnitId(i), side: (i % 2) as u8, platform: 0, lat: 55.0 * DEG, lon: (20.0 + f64::from(i)) * DEG, alt: 100.0, hdg: 0.0, max_speed: 10.0, motion: storm_core::engine::Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
        }
        let b = encode(&e, 7, true, 3, false, 1.5, 42, 0.25);
        assert_eq!(b.len(), HEADER_BYTES + 3 * UNIT_BYTES);
        assert_eq!(&b[..4], b"STRM");
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()), 7);
        assert_eq!(b[20], 1);
        assert_eq!(b[21], 3);
        assert_eq!(u32::from_le_bytes(b[28..32].try_into().unwrap()), 42);
        assert_eq!(u32::from_le_bytes(b[36..40].try_into().unwrap()), 3);
        let u = &b[HEADER_BYTES + UNIT_BYTES..HEADER_BYTES + 2 * UNIT_BYTES];
        assert_eq!(u32::from_le_bytes(u[0..4].try_into().unwrap()), 2);
        assert!((f32::from_le_bytes(u[12..16].try_into().unwrap()) - 22.0).abs() < 1e-5);
    }
}
