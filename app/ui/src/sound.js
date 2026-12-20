// STORM — sound alerts of the interface (lot P21, sober version decided by P on 17/12/2026).
// A simulator, not a game: eight short alerts, no map sounds, no interface clicks, and a discreet background music (below).
// The alerts are made by Web Audio from oscillators, filtered white noise and envelopes: no audio
// file, no third-party licence. The alerts are derived from the pictures of the world the map already
// receives (which hold only what the player's side knows, and everything in Ares mode); the engine,
// the saves and the replay are untouched.
//
// One family (`alerts`) with an on/off switch and a volume, and a master volume (localStorage
// `storm.sound.*`). Nothing is computed while the sound is off.
//
// Background music (P, 20/12/2026): an audio file looped very low in the map window, never in the
// executable: the player's own file in `Documents/STORM/musique` first, otherwise the one shipped in
// `musique` beside the application (`ambience_track`). On/off and volume of its own
// (`storm.sound.ambience.*`), under the master volume.
'use strict';

const SOUND_FAMILIES = ['alerts'];
const SOUND_DEFAULTS = { master: 60, alerts: 70, ambience: 15 };
/** Fade of the background music in and out (time constant, s). */
const SOUND_AMB_FADE = 1.2;
/** Time compression (achieved speed factor) from which only the important alerts remain. */
const SOUND_FAST_MINOR = 60;
/** Contact domain bit of a submarine (frame of the map: 1 air, 2 surface, 4 subsurface, 8 ground). */
const SOUND_DOM_SUBSURFACE = 4;
/** Munition kinds of the frame (MUN_KIND of main.js): 4 torpedo, 5 decoy. */
const SOUND_MUN_TORPEDO = 4, SOUND_MUN_DECOY = 5;

/** The eight alerts: priority (1 normal, 2 important), per-second ceiling and minimum gap (ms). */
const SOUND_CATALOG = {
  threat: { family: 'alerts', priority: 2, perSec: 1, gap: 1500 },          // missile or torpedo of the enemy detected
  sonar: { family: 'alerts', priority: 2, perSec: 1, gap: 1500 },           // new underwater contact
  contact_hostile: { family: 'alerts', priority: 1, perSec: 1, gap: 1000 }, // new or newly hostile contact
  loss_own: { family: 'alerts', priority: 2, perSec: 1, gap: 1500 },        // unit of the player lost
  stop: { family: 'alerts', priority: 2, perSec: 1, gap: 1000 },            // automatic stop of the time
  message: { family: 'alerts', priority: 1, perSec: 1, gap: 1500 },         // message, report
  order_refused: { family: 'alerts', priority: 1, perSec: 2, gap: 300 },    // order refused by the simulation
  end: { family: 'alerts', priority: 2, perSec: 1, gap: 3000 },             // end of the simulation
};

/** Order of the alerts in the Options window. */
const SOUND_ORDER = ['threat', 'sonar', 'contact_hostile', 'loss_own', 'stop', 'message', 'order_refused', 'end'];

/** Synthesis of each alert: short, plain, not musical. `k` is the kit of a running context. */
const SOUND_VOICES = {
  threat: (k, o) => { const f = o.torpedo ? 520 : 880; for (let i = 0; i < 3; i++) k.tone(f, f, 0.09, 'square', 0.16, { ...o, at: i * 0.16 }); },
  sonar: (k, o) => { k.tone(1450, 1400, 0.5, 'sine', 0.3, o); k.tone(1450, 1400, 0.35, 'sine', 0.06, { ...o, at: 0.55 }); },
  contact_hostile: (k, o) => { k.tone(1000, 1000, 0.07, 'sine', 0.25, o); k.tone(1000, 1000, 0.07, 'sine', 0.25, { ...o, at: 0.12 }); },
  loss_own: (k, o) => { k.tone(330, 220, 0.45, 'triangle', 0.35, o); },
  stop: (k, o) => { k.tone(660, 660, 0.12, 'sine', 0.28, o); k.tone(520, 520, 0.18, 'sine', 0.28, { ...o, at: 0.15 }); },
  message: (k, o) => { k.tone(1200, 1200, 0.04, 'sine', 0.15, o); },
  order_refused: (k, o) => { k.tone(200, 160, 0.1, 'square', 0.18, o); },
  end: (k, o) => { k.tone(523, 523, 0.25, 'sine', 0.25, o); k.tone(392, 392, 0.45, 'sine', 0.25, { ...o, at: 0.28 }); },
};

// ---- Pure logic (tested without any audio) ------------------------------------------------------

/** What a picture of the world must remember for the next comparison. */
function soundSnapshot(f) {
  const units = new Map(), contacts = new Map(), munitions = new Set();
  for (const u of f.units || []) units.set(u.id, { side: u.side, alive: u.alive });
  for (const c of f.contacts || []) contacts.set(c.contact, { posture: c.posture || null });
  for (const m of f.munitions || []) munitions.add(m.id);
  return { tick: f.tick, units, contacts, munitions };
}

/** Alerts between the previous snapshot and a new picture of the world: new underwater contact
 *  (sonar), new or newly hostile contact, munition of the enemy detected (threat; torpedo apart,
 *  decoys ignored), unit of the player (side 0) lost. Nothing on the first picture, and none when the
 *  time went backwards (new world, loaded save): the comparison starts again. */
function soundDiff(prev, f) {
  const out = [];
  if (!prev || f.tick < prev.tick) return out;
  for (const c of f.contacts || []) {
    const was = prev.contacts.get(c.contact);
    if (!was) {
      if ((c.domain & SOUND_DOM_SUBSURFACE) === SOUND_DOM_SUBSURFACE) out.push({ type: 'sonar' });
      else if (c.posture === 'hostile') out.push({ type: 'contact_hostile' });
    } else if (c.posture === 'hostile' && was.posture !== 'hostile') out.push({ type: 'contact_hostile' });
  }
  for (const m of f.munitions || []) {
    if (m.side === 0 || m.kind === SOUND_MUN_DECOY || prev.munitions.has(m.id)) continue;
    out.push({ type: 'threat', torpedo: m.kind === SOUND_MUN_TORPEDO });
  }
  for (const u of f.units || []) {
    const was = prev.units.get(u.id);
    if (u.side === 0 && was && was.alive && !u.alive) out.push({ type: 'loss_own' });
  }
  return out;
}

// ---- The sound engine ----------------------------------------------------------------------------

/** env: AudioContext (constructor), storage, now() in ms, setTimeout/clearTimeout. */
function createSound(env) {
  const store = env.storage || { getItem: () => null, setItem: () => {} };
  const S = { ctx: null, master: null, bus: {}, prefs: null, hist: {}, last: {}, grouped: {}, timers: {}, speed: 1, snap: null, voices: 0,
    amb: { gain: null, src: null, buf: null, loading: false, failed: false } };

  const readNum = (k, d) => { let v = null; try { v = store.getItem(`storm.sound.${k}`); } catch { /* storage unavailable */ } const n = Number(v); return v == null || v === '' || !Number.isFinite(n) ? d : Math.max(0, Math.min(100, n)); };
  const readOn = (k) => { let v = null; try { v = store.getItem(`storm.sound.${k}`); } catch { /* storage unavailable */ } return v !== '0'; };
  function loadPrefs() {
    const p = { master: readNum('master', SOUND_DEFAULTS.master) };
    for (const f of SOUND_FAMILIES) p[f] = { on: readOn(`${f}.on`), vol: readNum(`${f}.vol`, SOUND_DEFAULTS[f]) };
    // Each alert can be turned off on its own (storm.sound.<name>.on, on by default).
    p.sounds = {};
    for (const n of SOUND_ORDER) p.sounds[n] = readOn(`${n}.on`);
    p.ambience = { on: readOn('ambience.on'), vol: readNum('ambience.vol', SOUND_DEFAULTS.ambience) };
    S.prefs = p;
    applyGains();
    return p;
  }
  function save(k, v) { try { store.setItem(`storm.sound.${k}`, String(v)); } catch { /* storage unavailable */ } }
  function enabled(fam) { const p = S.prefs; return !!p[fam] && p.master > 0 && p[fam].on && p[fam].vol > 0; }
  function anyEnabled() { return SOUND_FAMILIES.some(enabled); }
  function applyGains() {
    if (!S.ctx) return;
    S.master.gain.value = S.prefs.master / 100;
    for (const f of SOUND_FAMILIES) S.bus[f].gain.value = enabled(f) ? S.prefs[f].vol / 100 : 0;
    syncAmbience();
  }

  // ---- Background music (map window only: `env.loadAmbience` is given there) ----
  const ambienceOn = () => !!S.prefs && S.prefs.master > 0 && S.prefs.ambience.on && S.prefs.ambience.vol > 0;
  function startAmbience() {
    const a = S.amb, ctx = S.ctx;
    if (!a.buf || a.src || !ambienceOn()) return;
    const src = ctx.createBufferSource();
    src.buffer = a.buf; src.loop = true;
    src.connect(a.gain); src.start();
    a.src = src;
    a.gain.gain.setTargetAtTime(S.prefs.ambience.vol / 100, ctx.currentTime, SOUND_AMB_FADE);
  }
  /** Brings the music in line with the preferences: loads the file once, fades in or out. */
  function syncAmbience() {
    const a = S.amb, ctx = S.ctx;
    if (!ctx || !a.gain || !env.loadAmbience) return;
    if (!ambienceOn()) {
      if (a.src) {
        const src = a.src; a.src = null;
        a.gain.gain.setTargetAtTime(0, ctx.currentTime, SOUND_AMB_FADE / 3);
        try { src.stop(ctx.currentTime + SOUND_AMB_FADE * 3); } catch { /* already stopped */ }
      }
      return;
    }
    if (a.src) { a.gain.gain.setTargetAtTime(S.prefs.ambience.vol / 100, ctx.currentTime, SOUND_AMB_FADE / 3); return; }
    if (a.buf) { startAmbience(); return; }
    if (a.loading || a.failed) return;
    a.loading = true;
    Promise.resolve().then(() => env.loadAmbience())
      .then((bytes) => ctx.decodeAudioData(bytes))
      .then((buf) => { a.buf = buf; a.loading = false; startAmbience(); })
      .catch((e) => { a.loading = false; a.failed = true; if (env.warn) env.warn(`background music: ${e}`); });
  }

  /** Creates the context (once), at the first gesture of the player: browsers refuse before. */
  function unlock() {
    if (S.ctx || !env.AudioContext) { if (S.ctx && S.ctx.state === 'suspended' && S.ctx.resume) S.ctx.resume(); return !!S.ctx; }
    try {
      const ctx = new env.AudioContext();
      S.ctx = ctx;
      S.master = ctx.createGain();
      const lim = ctx.createDynamicsCompressor();
      S.master.connect(lim); lim.connect(ctx.destination);
      for (const f of SOUND_FAMILIES) { S.bus[f] = ctx.createGain(); S.bus[f].connect(S.master); }
      S.amb.gain = ctx.createGain(); S.amb.gain.gain.value = 0; S.amb.gain.connect(S.master);
      applyGains();
      if (ctx.state === 'suspended' && ctx.resume) ctx.resume();
      return true;
    } catch { S.ctx = null; return false; }
  }

  function kitFor(dest, t0) {
    const ctx = S.ctx;
    return {
      tone(f0, f1, dur, type, peak, o) {
        const at = t0 + (o.at || 0), osc = ctx.createOscillator(), g = ctx.createGain();
        osc.type = type; osc.frequency.setValueAtTime(f0, at);
        if (f1 !== f0) osc.frequency.exponentialRampToValueAtTime(Math.max(20, f1), at + dur);
        g.gain.setValueAtTime(0.0001, at);
        g.gain.linearRampToValueAtTime(peak, at + Math.min(0.008, dur / 4));
        g.gain.exponentialRampToValueAtTime(0.0001, at + dur);
        osc.connect(g); g.connect(dest);
        S.voices++; osc.onended = () => { S.voices--; try { g.disconnect(); } catch { /* already gone */ } };
        osc.start(at); osc.stop(at + dur + 0.02);
      },
    };
  }

  /** Plays an alert now (after the limiter). Returns 'played', 'grouped', 'off', 'locked', 'fast' or 'busy'. */
  function play(name, o = {}) {
    const def = SOUND_CATALOG[name];
    if (!def || !enabled(def.family) || S.prefs.sounds[name] === false) return 'off';
    if (!S.ctx) return 'locked';   // before the first gesture of the player
    if (S.speed >= SOUND_FAST_MINOR && def.priority < 2) return 'fast';
    const now = env.now();
    const h = (S.hist[name] = (S.hist[name] || []).filter((t) => now - t < 1000));
    if (h.length >= def.perSec || now - (S.last[name] ?? -1e9) < def.gap) return group(name, def, o);
    h.push(now); S.last[name] = now;
    return voice(name, o);
  }
  /** Beyond the ceiling, the calls of a type are counted and come out once, a second later. */
  function group(name, def, o) {
    S.grouped[name] = o;
    if (!S.timers[name]) {
      S.timers[name] = env.setTimeout(() => {
        S.timers[name] = null;
        const g = S.grouped[name]; S.grouped[name] = null;
        if (!g) return;
        const t = env.now(); (S.hist[name] = S.hist[name] || []).push(t); S.last[name] = t;
        voice(name, g);
      }, Math.max(1000, def.gap));
    }
    return 'grouped';
  }
  function voice(name, o) {
    if (S.voices > 20) return 'busy';
    SOUND_VOICES[name](kitFor(S.bus[SOUND_CATALOG[name].family], S.ctx.currentTime), o);
    if (env.log) env.log.push(name);
    return 'played';
  }

  /** One picture of the world: its alerts. `opts.silent` (replay, camera picture) forgets the previous one. */
  function onFrame(f, _view, opts = {}) {
    if (opts.silent || !S.ctx || !anyEnabled()) { S.snap = null; return; }
    if (f.achieved != null) S.speed = f.paused ? 0 : f.achieved;
    const evs = soundDiff(S.snap, f);
    S.snap = soundSnapshot(f);
    for (const e of evs) play(e.type, e);
  }
  function reset() { S.snap = null; }

  /** An order: only a refusal by the simulation makes a sound. */
  function order(p) { if (enabled('alerts') && p && p.then) p.then(() => {}, () => play('order_refused')); return p; }

  loadPrefs();
  return {
    state: S, SOUND_FAMILIES, unlock, play, onFrame, reset, order, reload: loadPrefs, enabled, anyEnabled,
    prefs: () => S.prefs,
    setMaster(v) { save('master', v); loadPrefs(); },
    setOn(fam, on) { save(`${fam}.on`, on ? '1' : '0'); loadPrefs(); },
    setVolume(fam, v) { save(`${fam}.vol`, v); loadPrefs(); },
    setSoundOn(name, on) { save(`${name}.on`, on ? '1' : '0'); loadPrefs(); },
    setAmbienceOn(on) { save('ambience.on', on ? '1' : '0'); loadPrefs(); },
    setAmbienceVolume(v) { save('ambience.vol', v); loadPrefs(); },
    /** The music of this window: 'playing', 'loading', 'failed' or 'off'. */
    ambienceState() { const a = S.amb; return a.src ? 'playing' : a.loading ? 'loading' : a.failed ? 'failed' : 'off'; },
    /** Plays one alert at once (button « Listen » of the Options window), whatever its switch and the limiter. */
    preview(name = 'contact_hostile') {
      unlock();
      if (!S.ctx || !SOUND_VOICES[name] || S.prefs.master <= 0) return 'off';
      // The threat plays the missile, then the torpedo (lower).
      if (name === 'threat') env.setTimeout(() => voice('threat', { torpedo: true }), 800);
      return voice(name, {});
    },
    SOUND_ORDER,
    setSpeed(x, paused) { S.speed = paused ? 0 : x; },
    flush() { for (const k of Object.keys(S.timers)) if (S.timers[k]) { env.clearTimeout(S.timers[k]); S.timers[k] = null; } },
  };
}

// In the page: one engine, started by the first gesture of the player, preferences shared by all the
// windows through the `storage` event.
const SOUND = (typeof window !== 'undefined' && typeof document !== 'undefined')
  ? createSound({ AudioContext: window.AudioContext || window.webkitAudioContext, storage: window.localStorage, now: () => performance.now(),
    setTimeout: (f, ms) => window.setTimeout(f, ms), clearTimeout: (h) => window.clearTimeout(h),
    // The music plays in the map window only (the panel windows are panel.html?p=…).
    loadAmbience: /panel\.html$/.test(window.location.pathname) ? null : () => window.STORM_TAURI.core.invoke('ambience_track'),
    warn: (m) => { try { window.STORM_TAURI.core.invoke('ui_log', { level: 'warn', window: 'main', text: m }); } catch { /* no log */ } } })
  : null;
if (SOUND) {
  const first = () => { if (SOUND.unlock()) for (const ev of ['pointerdown', 'keydown']) window.removeEventListener(ev, first, true); };
  for (const ev of ['pointerdown', 'keydown']) window.addEventListener(ev, first, true);
  window.addEventListener('storage', (e) => { if (e.key && e.key.startsWith('storm.sound.')) SOUND.reload(); });
}
if (typeof module !== 'undefined') module.exports = { createSound, soundDiff, soundSnapshot, SOUND_CATALOG, SOUND_DEFAULTS, SOUND_FAMILIES, SOUND_ORDER };
