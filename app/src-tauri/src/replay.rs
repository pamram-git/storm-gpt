//! Replay of the simulation by the player (lot V0d, requirements F-05 and F-141).
//!
//! The replay is a separate engine (`storm_core::engine::save::Rewind`) rebuilt from the initial
//! image of the simulation and its journal of orders, on its own thread: the running simulation
//! is paused while the replay is on the map and is never modified by it (it only hands over a copy
//! of its initial image and journal). The thread paces the replay engine (play, pause, speed in
//! simulated seconds per wall second, jump to an instant) and publishes frames in the format of
//! the live map (`sim::encode_view`), in Ares view (the truth) or the view of one side.
//!
//! All the computing is in `Rewind` (tested in storm-core); this file only holds the thread and
//! the commands of the interface.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use storm_core::engine::save::{Dress, Rewind};
use storm_core::engine::{Engine, JournalEntry};
use storm_core::time::Tick;
use tauri::ipc::{Channel, InvokeResponseBody};

use crate::sim::{wall, Sim};

/// What the running simulation hands over for a replay (taken between two ticks).
pub struct Source {
    /// Initial image of the simulation (bytes of a save of its first tick).
    pub origin: Arc<Vec<u8>>,
    pub journal: Vec<JournalEntry>,
    /// Present instant of the simulation: the end of the replay.
    pub tick: Tick,
    pub seed: u64,
    pub land: Arc<dyn storm_core::ground::Land>,
    pub roads: Option<Arc<storm_core::roads::RoadNet>>,
}

/// Speeds offered (simulated seconds per wall second).
pub const SPEEDS: [f64; 9] = [1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0, 600.0];
const FRAME: Duration = Duration::from_millis(16);
const PUBLISH: Duration = Duration::from_millis(50);
/// Work budget per frame of the replay thread.
const BUDGET: Duration = Duration::from_millis(12);

enum RCtl {
    Subscribe(Channel<InvokeResponseBody>),
    Play(bool),
    Speed(f64),
    Seek(u64),
    View(View),
    Close,
}

/// Whose eyes the replay shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View { Ares, Side(u8) }

impl View {
    fn parse(s: &str) -> Option<View> {
        match s { "ares" => Some(View::Ares), "blue" => Some(View::Side(0)), "red" => Some(View::Side(1)), _ => None }
    }
    fn name(self) -> &'static str {
        match self { View::Ares => "ares", View::Side(0) => "blue", View::Side(_) => "red" }
    }
}

/// State of the replay, polled by the map window (time slider, buttons).
#[derive(Clone, serde::Serialize, Default)]
pub struct ReplayState {
    open: bool,
    start: u64,
    end: u64,
    tick: u64,
    /// Instant being reached after a jump (equal to `tick` once there).
    target: u64,
    playing: bool,
    speed: f64,
    speeds: Vec<f64>,
    /// The engine is still computing towards the instant asked (after a jump forward).
    busy: bool,
    view: String,
    seed: u64,
    /// Whether the replay starts at the beginning of the simulation (false: a save made with an
    /// earlier version, replayed from the instant it was made).
    from_start: bool,
    error: String,
}

static TX: Mutex<Option<Sender<RCtl>>> = Mutex::new(None);
static STATE: Mutex<Option<ReplayState>> = Mutex::new(None);
static OPEN: AtomicBool = AtomicBool::new(false);

/// Whether a replay is on the map (orders to the running simulation are then refused).
pub fn is_open() -> bool { OPEN.load(Ordering::Relaxed) }

fn send(c: RCtl) -> Result<(), String> {
    let g = TX.lock().map_err(|_| "replay lock poisoned")?;
    g.as_ref().ok_or("no replay open")?.send(c).map_err(|_| "replay stopped".into())
}

fn set_state(f: impl FnOnce(&mut ReplayState)) {
    if let Ok(mut s) = STATE.lock() { f(s.get_or_insert_with(ReplayState::default)); }
}

/// Closes the replay, if any (also when a new simulation starts or a save is loaded).
pub fn close() {
    if let Ok(mut g) = TX.lock()
        && let Some(tx) = g.take()
    {
        let _ = tx.send(RCtl::Close);
    }
    OPEN.store(false, Ordering::Relaxed);
    set_state(|s| { s.open = false; s.playing = false; });
}

/// A seed typed by the player: decimal, or hexadecimal after `0x` (F-172).
pub fn parse_seed(v: &str) -> Option<u64> {
    let v = v.trim();
    match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) { Some(h) => u64::from_str_radix(h, 16).ok(), None => v.parse().ok() }
}

/// Opens the replay of the running simulation, from its start to the present instant; frames go
/// to `channel`. The running simulation is paused.
#[tauri::command(async)]
pub fn replay_open(sim: tauri::State<'_, Sim>, channel: Channel<InvokeResponseBody>) -> Result<ReplayState, String> {
    close();
    let (tx, rx) = std::sync::mpsc::channel();
    let src = sim.replay_source()?;
    sim.pause()?;
    let from_start = storm_core::engine::save::Snapshot::from_bytes(&src.origin).map(|s| s.tick == Tick(0)).unwrap_or(false);
    // The ocean climatology is not in the images: given again to every engine of the replay.
    let ocean = crate::sim::shared_ocean().map(|(o, _)| o);
    let dress: Option<Dress> = ocean.map(|o| Arc::new(move |e: &mut Engine| crate::sim::attach_ocean(e, &o)) as Dress);
    let orders = src.journal.len();
    let rewind = Rewind::from_bytes(&src.origin, src.journal, src.tick, src.land, src.roads, dress)?;
    let st = ReplayState {
        open: true, start: rewind.start().0, end: rewind.end().0, tick: rewind.tick().0, target: rewind.tick().0, playing: false,
        speed: 60.0, speeds: SPEEDS.to_vec(), busy: false, view: View::Ares.name().into(), seed: src.seed, from_start, error: String::new(),
    };
    crate::diag::log("replay", &format!("open: ticks {} to {}, {orders} orders, from the start {from_start}", st.start, st.end));
    set_state(|s| *s = st.clone());
    std::thread::Builder::new().name("storm-replay".into()).spawn(move || run(rewind, rx, channel)).map_err(|e| e.to_string())?;
    *TX.lock().map_err(|_| "replay lock poisoned")? = Some(tx);
    OPEN.store(true, Ordering::Relaxed);
    Ok(st)
}

/// Controls of the replay: play or pause, speed (simulated s per wall s), jump to an instant
/// (tick), view ("ares", "blue", "red").
#[tauri::command(async)]
pub fn replay_control(play: Option<bool>, speed: Option<f64>, seek: Option<u64>, view: Option<String>) -> Result<(), String> {
    if let Some(v) = view { send(RCtl::View(View::parse(&v).ok_or("unknown view")?))?; }
    if let Some(s) = speed { send(RCtl::Speed(s))?; }
    if let Some(t) = seek { send(RCtl::Seek(t))?; }
    if let Some(p) = play { send(RCtl::Play(p))?; }
    Ok(())
}

/// Adds a frame subscriber (a map window opened again).
#[tauri::command(async)]
pub fn replay_subscribe(channel: Channel<InvokeResponseBody>) -> Result<(), String> { send(RCtl::Subscribe(channel)) }

#[tauri::command]
pub fn replay_state() -> ReplayState { STATE.lock().ok().and_then(|s| s.clone()).unwrap_or_default() }

#[tauri::command(async)]
pub fn replay_close() { close(); crate::diag::log("replay", "closed"); }

/// Replay thread: pacing, controls, publication.
fn run(mut r: Rewind, rx: Receiver<RCtl>, first: Channel<InvokeResponseBody>) {
    let mut subscribers = vec![first];
    let (mut playing, mut speed, mut view) = (false, 60.0f64, View::Ares);
    let mut target = r.tick();
    let mut carry = 0.0;
    let (mut last, mut last_publish) = (wall(), wall());
    let mut frame_no = 0u32;
    let mut dirty = true;
    let mut step_ms = 0.0f32;
    loop {
        for c in rx.try_iter() {
            match c {
                RCtl::Subscribe(ch) => { subscribers.push(ch); dirty = true; }
                RCtl::Play(p) => {
                    // Play at the end starts again from the beginning.
                    if p && r.tick() >= r.end() && let Ok(t) = r.seek(r.start()) { target = t; }
                    playing = p && r.end() > r.start();
                    if playing { carry = 0.0; }
                    dirty = true;
                }
                RCtl::Speed(s) => { speed = s.clamp(0.1, 3600.0); dirty = true; }
                RCtl::View(v) => { view = v; dirty = true; }
                RCtl::Seek(t) => match r.seek(Tick(t)) {
                    Ok(t) => { target = t; carry = 0.0; dirty = true; }
                    Err(e) => set_state(|s| s.error = e),
                },
                RCtl::Close => return,
            }
        }
        let now = wall();
        let dt = now.duration_since(last).as_secs_f64();
        last = now;
        let t0 = wall();
        if playing && r.tick() >= target && target < r.end() {
            target = Tick((r.tick().0 + Rewind::ticks_for(speed, dt, &mut carry)).min(r.end().0));
        }
        // Towards the target within the frame's budget (a long jump forward takes several frames).
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            while r.tick() < target && t0.elapsed() < BUDGET {
                if r.advance(target, 100) { break; }
            }
        })).is_err();
        if failed {
            set_state(|s| { s.error = "replay engine stopped".into(); s.playing = false; });
            crate::diag::log("error", "replay engine failed inside a step");
            return;
        }
        if r.tick() < target { dirty = true; }
        if playing && r.tick() >= r.end() { playing = false; dirty = true; }
        step_ms = 0.9 * step_ms + 0.1 * (t0.elapsed().as_secs_f32() * 1000.0);
        let busy = r.tick() < target && !playing;
        set_state(|s| { s.tick = r.tick().0; s.target = target.0; s.playing = playing; s.speed = speed; s.busy = busy; s.view = view.name().into(); });
        if (dirty || playing) && last_publish.elapsed() >= PUBLISH && !subscribers.is_empty() {
            dirty = false;
            last_publish = wall();
            frame_no = frame_no.wrapping_add(1);
            let (god, viewer) = match view { View::Ares => (true, crate::sim::PLAYER_SIDE), View::Side(s) => (false, s) };
            let achieved = if playing { speed as f32 } else { 0.0 };
            let bytes = crate::sim::encode_view(r.engine(), frame_no, !playing, 0, false, achieved, 0, step_ms, god, viewer);
            subscribers.retain(|ch| ch.send(InvokeResponseBody::Raw(bytes.clone())).is_ok());
        }
        let spent = now.elapsed();
        if spent < FRAME { std::thread::sleep(FRAME - spent); }
    }
}
