// STORM — synthesised sound effects of the interface (lot P21).
// Everything is made by Web Audio from oscillators, filtered white noise and envelopes: no audio
// file, no third-party licence. Sounds live in the interface only: they are derived from the
// pictures of the world the map already receives (which hold only what the player's side knows,
// and everything in Ares mode); the engine, the saves and the replay are untouched.
//
// Four families, each with a bus, an on/off switch and a volume (localStorage `storm.sound.*`):
//   alerts   : events found by comparing two pictures of the world (contact, launch, loss…);
//   ui       : order sent or refused, selection, windows, time controls (short, discreet);
//   map      : humming of units near the centre of the camera, impacts and launches on screen;
//   ambience : operations-room background following the tension.
// Nothing is computed while a family (or the master volume) is off.
'use strict';

const SOUND_FAMILIES = ['alerts', 'ui', 'map', 'ambience'];
/** Defaults are low: the sounds must never be a nuisance (master 60 %, ambience 30 %, interface 50 %). */
const SOUND_DEFAULTS = { master: 60, alerts: 70, ui: 50, map: 50, ambience: 30 };
/** Time compression (achieved speed factor) from which the minor alerts, then the map sounds, are cut. */
const SOUND_FAST_MINOR = 60, SOUND_FAST_MAP = 30;
/** Most simultaneous humming voices of the map. */
const SOUND_MAX_HUMS = 8;

/** Sounds: family, priority (0 minor, 1 normal, 2 important), per-second ceiling, minimum gap (ms) and,
 *  for those that have one, the synthesis (`make`) taking (kit, opts) where opts.count > 1 is a grouped burst. */
const SOUND_CATALOG = {
  contact: { family: 'alerts', priority: 1, perSec: 3, gap: 120 },
  contact_hostile: { family: 'alerts', priority: 2, perSec: 2, gap: 200 },
  launch_own: { family: 'alerts', priority: 1, perSec: 3, gap: 120 },
  launch_hostile: { family: 'alerts', priority: 2, perSec: 2, gap: 400 },
  impact: { family: 'map', priority: 1, perSec: 4, gap: 80 },
  loss_own: { family: 'alerts', priority: 2, perSec: 2, gap: 300 },
  kill_enemy: { family: 'alerts', priority: 1, perSec: 2, gap: 200 },
  stop: { family: 'alerts', priority: 2, perSec: 1, gap: 800 },
  message: { family: 'alerts', priority: 0, perSec: 1, gap: 800 },
  end: { family: 'alerts', priority: 2, perSec: 1, gap: 2000 },
  order_ok: { family: 'ui', priority: 1, perSec: 4, gap: 60 },
  order_refused: { family: 'ui', priority: 1, perSec: 3, gap: 100 },
  select: { family: 'ui', priority: 1, perSec: 6, gap: 40 },
  window_open: { family: 'ui', priority: 1, perSec: 3, gap: 100 },
  window_close: { family: 'ui', priority: 1, perSec: 3, gap: 100 },
  speed: { family: 'ui', priority: 1, perSec: 6, gap: 40 },
  pause: { family: 'ui', priority: 1, perSec: 4, gap: 60 },
  click: { family: 'ui', priority: 0, perSec: 8, gap: 30 },
  blip: { family: 'ambience', priority: 0, perSec: 2, gap: 200 },
};

/** Synthesis of each sound. `k` is the kit of a running context: k.tone, k.noise. Times in seconds. */
const SOUND_VOICES = {
  contact: (k, o) => { k.tone(880, 880, 0.09, 'sine', 0.35, o); k.tone(1175, 1175, 0.12, 'sine', 0.3, { ...o, at: 0.1 }); },
  contact_hostile: (k, o) => { for (let i = 0; i < 2; i++) k.tone(660, 660, 0.12, 'triangle', 0.45, { ...o, at: i * 0.17 }); k.tone(990, 990, 0.2, 'triangle', 0.4, { ...o, at: 0.34 }); },
  launch_own: (k, o) => { k.noise(0.35, 'bandpass', 300, 1800, 1.2, 0.35, o); k.tone(110, 70, 0.3, 'sine', 0.3, o); },
  launch_hostile: (k, o) => { for (let i = 0; i < 3; i++) { k.tone(740, 740, 0.13, 'square', 0.22, { ...o, at: i * 0.3 }); k.tone(990, 990, 0.13, 'square', 0.22, { ...o, at: i * 0.3 + 0.15 }); } },
  impact: (k, o) => { k.tone(95, 38, 0.3, 'sine', 0.6, o); k.noise(0.25, 'lowpass', 900, 200, 0.7, 0.5, o); },
  loss_own: (k, o) => { k.tone(440, 196, 0.7, 'triangle', 0.5, o); k.tone(466, 208, 0.7, 'triangle', 0.35, o); k.noise(0.5, 'lowpass', 500, 120, 0.7, 0.2, o); },
  kill_enemy: (k, o) => { k.tone(660, 660, 0.08, 'sine', 0.35, o); k.tone(990, 990, 0.16, 'sine', 0.35, { ...o, at: 0.09 }); },
  stop: (k, o) => { [523, 659, 784].forEach((f, i) => { k.tone(f, f, 0.45, 'sine', 0.4, { ...o, at: i * 0.14 }); k.tone(f * 2, f * 2, 0.3, 'sine', 0.12, { ...o, at: i * 0.14 }); }); },
  message: (k, o) => { k.tone(700, 700, 0.07, 'sine', 0.22, o); },
  end: (k, o) => { [[220, 277, 330], [196, 247, 294]].forEach((ch, j) => ch.forEach((f) => k.tone(f, f, 0.9, 'triangle', 0.25, { ...o, at: j * 0.6 }))); },
  order_ok: (k, o) => { k.tone(520, 780, 0.06, 'triangle', 0.3, o); if (o.count > 1) k.tone(780, 1040, 0.06, 'triangle', 0.3, { ...o, at: 0.07 }); },
  order_refused: (k, o) => { k.tone(190, 140, 0.11, 'square', 0.25, o); },
  select: (k, o) => { k.tone(900, 700, 0.04, 'sine', 0.3, o); },
  window_open: (k, o) => { k.tone(420, 720, 0.09, 'sine', 0.25, o); k.noise(0.08, 'highpass', 2500, 4000, 0.8, 0.08, o); },
  window_close: (k, o) => { k.tone(720, 420, 0.09, 'sine', 0.25, o); },
  speed: (k, o) => { k.tone(380 + 55 * (o.level || 0), 380 + 55 * (o.level || 0), 0.07, 'triangle', 0.3, o); },
  pause: (k, o) => { k.tone(300, 240, 0.08, 'sine', 0.3, o); },
  click: (k, o) => { k.tone(1200, 900, 0.025, 'sine', 0.2, o); },
  blip: (k, o) => { k.tone(1300, 1300, 0.05, 'sine', 0.2, o); k.tone(1300, 1300, 0.05, 'sine', 0.2, { ...o, at: 0.09 }); },
};

// ---- Pure logic (tested without any audio) ------------------------------------------------------

/** What a picture of the world must remember for the next comparison. */
function soundSnapshot(f) {
  const units = new Map(), contacts = new Map(), munitions = new Map();
  for (const u of f.units || []) units.set(u.id, { side: u.side, alive: u.alive, lat: u.lat, lon: u.lon });
  for (const c of f.contacts || []) contacts.set(c.contact, { posture: c.posture || null, lat: c.lat, lon: c.lon });
  for (const m of f.munitions || []) munitions.set(m.id, { side: m.side, lat: m.lat, lon: m.lon });
  return { tick: f.tick, units, contacts, munitions };
}

/** Events between the previous snapshot and a new picture of the world: new contact, contact now
 *  hostile, munition leaving (own) or detected (hostile), munition gone (impact), unit of the
 *  player (side 0) lost, other unit destroyed. Nothing on the first picture, and none when the time
 *  went backwards (new world, loaded save): the comparison starts again. */
function soundDiff(prev, f) {
  const out = [];
  if (!prev || f.tick < prev.tick) return out;
  for (const c of f.contacts || []) {
    const was = prev.contacts.get(c.contact);
    if (!was) out.push({ type: c.posture === 'hostile' ? 'contact_hostile' : 'contact', lat: c.lat, lon: c.lon });
    else if (c.posture === 'hostile' && was.posture !== 'hostile') out.push({ type: 'contact_hostile', lat: c.lat, lon: c.lon });
  }
  const now = new Set();
  for (const m of f.munitions || []) {
    now.add(m.id);
    if (!prev.munitions.has(m.id)) out.push({ type: m.side === 0 ? 'launch_own' : 'launch_hostile', lat: m.lat, lon: m.lon });
  }
  for (const [id, m] of prev.munitions) if (!now.has(id)) out.push({ type: 'impact', lat: m.lat, lon: m.lon, own: m.side === 0 });
  for (const u of f.units || []) {
    const was = prev.units.get(u.id);
    if (was && was.alive && !u.alive) out.push({ type: u.side === 0 ? 'loss_own' : 'kill_enemy', lat: u.lat, lon: u.lon });
  }
  return out;
}

/** Tension of the situation, 0 to 1, from the munitions in flight and the hostile contacts. */
function soundTension(f) {
  let m = 0, h = 0;
  for (const x of f.munitions || []) m += 1;
  for (const c of f.contacts || []) if (c.posture === 'hostile') h += 1;
  return Math.min(1, m / 12 + h / 20);
}

/** The humming voices: the nearest candidates (each {id, dom, near 0..1, pan}) that make a noise
 *  (not submarines), at most `max`. */
function soundPickHums(cands, max = SOUND_MAX_HUMS) {
  return cands.filter((c) => c.dom !== 'Subsurface' && c.dom !== 'Facility').sort((a, b) => b.near - a.near || a.id - b.id).slice(0, max);
}

/** Level of humming from the zoom: nothing in a wide view, full from about the theatre scale. */
function soundZoomGain(zoom) { return Math.max(0, Math.min(1, (zoom - 5) / 5)); }

// ---- The sound engine ----------------------------------------------------------------------------

/** env: AudioContext (constructor), storage, now() in ms, setTimeout/clearTimeout. */
function createSound(env) {
  const store = env.storage || { getItem: () => null, setItem: () => {} };
  const S = { ctx: null, master: null, bus: {}, prefs: null, hist: {}, last: {}, grouped: {}, timers: {}, speed: 1, paused: false,
    snap: null, hums: new Map(), humAt: -1e9, amb: null, ambTimer: null, noiseBuf: null, voices: 0 };

  const readNum = (k, d) => { let v = null; try { v = store.getItem(`storm.sound.${k}`); } catch { /* storage unavailable */ } const n = Number(v); return v == null || v === '' || !Number.isFinite(n) ? d : Math.max(0, Math.min(100, n)); };
  const readOn = (k) => { let v = null; try { v = store.getItem(`storm.sound.${k}`); } catch { /* storage unavailable */ } return v !== '0'; };
  function loadPrefs() {
    const p = { master: readNum('master', SOUND_DEFAULTS.master) };
    for (const f of SOUND_FAMILIES) p[f] = { on: readOn(`${f}.on`), vol: readNum(`${f}.vol`, SOUND_DEFAULTS[f]) };
    S.prefs = p;
    applyGains();
    return p;
  }
  function save(k, v) { try { store.setItem(`storm.sound.${k}`, String(v)); } catch { /* storage unavailable */ } }
  /** A family is audible when the master volume, its switch and its volume are all above zero. */
  function enabled(fam) { const p = S.prefs; return p.master > 0 && p[fam].on && p[fam].vol > 0; }
  function anyEnabled() { return SOUND_FAMILIES.some(enabled); }
  function applyGains() {
    if (!S.ctx) return;
    S.master.gain.value = S.prefs.master / 100;
    for (const f of SOUND_FAMILIES) S.bus[f].gain.value = enabled(f) ? S.prefs[f].vol / 100 : 0;
    if (!enabled('ambience')) stopAmbience();
    if (!enabled('map')) stopHums();
  }

  /** Creates the context (once), at the first gesture of the player: browsers refuse before. */
  function unlock() {
    if (S.ctx || !env.AudioContext) { if (S.ctx && S.ctx.state === 'suspended' && S.ctx.resume) S.ctx.resume(); return !!S.ctx; }
    try {
      const ctx = new env.AudioContext();
      S.ctx = ctx;
      S.master = ctx.createGain();
      // A gentle compressor keeps a burst of sounds from clipping.
      const lim = ctx.createDynamicsCompressor();
      S.master.connect(lim); lim.connect(ctx.destination);
      for (const f of SOUND_FAMILIES) { S.bus[f] = ctx.createGain(); S.bus[f].connect(S.master); }
      applyGains();
      if (ctx.state === 'suspended' && ctx.resume) ctx.resume();
      return true;
    } catch { S.ctx = null; return false; }
  }

  function noiseBuffer() {
    if (S.noiseBuf) return S.noiseBuf;
    const n = Math.floor(S.ctx.sampleRate), b = S.ctx.createBuffer(1, n, S.ctx.sampleRate), d = b.getChannelData(0);
    for (let i = 0; i < n; i++) d[i] = Math.random() * 2 - 1;
    return (S.noiseBuf = b);
  }

  /** Output node of a sound: the family bus, through a panner and a level when asked. */
  function out(fam, o) {
    let node = S.bus[fam];
    if (o.pan != null || o.level != null) {
      const g = S.ctx.createGain(); g.gain.value = o.level == null ? 1 : o.level;
      let tail = g;
      if (o.pan != null && S.ctx.createStereoPanner) { const p = S.ctx.createStereoPanner(); p.pan.value = Math.max(-1, Math.min(1, o.pan)); g.connect(p); tail = p; }
      tail.connect(node);
      node = g;
    }
    return node;
  }
  function kitFor(dest, t0) {
    const ctx = S.ctx;
    const env_ = (g, at, dur, peak) => { // fast attack, exponential release
      g.gain.setValueAtTime(0.0001, at);
      g.gain.linearRampToValueAtTime(peak, at + Math.min(0.008, dur / 4));
      g.gain.exponentialRampToValueAtTime(0.0001, at + dur);
    };
    const done = (src, g) => { S.voices++; src.onended = () => { S.voices--; try { g.disconnect(); } catch { /* already gone */ } }; };
    return {
      tone(f0, f1, dur, type, peak, o) {
        const at = t0 + (o.at || 0), osc = ctx.createOscillator(), g = ctx.createGain();
        osc.type = type; osc.frequency.setValueAtTime(f0, at);
        if (f1 !== f0) osc.frequency.exponentialRampToValueAtTime(Math.max(20, f1), at + dur);
        env_(g, at, dur, peak); osc.connect(g); g.connect(dest);
        done(osc, g); osc.start(at); osc.stop(at + dur + 0.02);
      },
      noise(dur, ftype, f0, f1, q, peak, o) {
        const at = t0 + (o.at || 0), src = ctx.createBufferSource(), flt = ctx.createBiquadFilter(), g = ctx.createGain();
        src.buffer = noiseBuffer(); flt.type = ftype; flt.Q.value = q;
        flt.frequency.setValueAtTime(f0, at); flt.frequency.exponentialRampToValueAtTime(Math.max(20, f1), at + dur);
        env_(g, at, dur, peak); src.connect(flt); flt.connect(g); g.connect(dest);
        done(src, g); src.start(at); src.stop(at + dur + 0.02);
      },
    };
  }

  /** Plays a sound now (after the limiter). Returns 'played', 'grouped', 'off', 'fast' or 'busy'. */
  function play(name, o = {}) {
    const def = SOUND_CATALOG[name];
    if (!def || !enabled(def.family)) return 'off';
    if (!S.ctx) return 'locked';   // before the first gesture of the player
    if (S.speed >= SOUND_FAST_MINOR && def.priority < 2) return 'fast';
    if (def.family === 'map' && S.speed >= SOUND_FAST_MAP) return 'fast';
    const now = env.now();
    const h = (S.hist[name] = (S.hist[name] || []).filter((t) => now - t < 1000));
    if (h.length >= def.perSec || now - (S.last[name] ?? -1e9) < def.gap) { return group(name, def, o, now); }
    h.push(now); S.last[name] = now;
    return voice(name, def, o);
  }
  /** Beyond the ceiling, the calls of a type are counted and come out together as one burst. */
  function group(name, def, o, now) {
    S.grouped[name] = { n: ((S.grouped[name] && S.grouped[name].n) || 0) + 1, o };
    if (!S.timers[name]) {
      S.timers[name] = env.setTimeout(() => {
        S.timers[name] = null;
        const g = S.grouped[name]; S.grouped[name] = null;
        if (!g) return;
        const t = env.now(); (S.hist[name] = S.hist[name] || []).push(t); S.last[name] = t;
        voice(name, def, { ...g.o, count: g.n + 1 });
      }, 1000);
    }
    return 'grouped';
  }
  function voice(name, def, o) {
    if (S.voices > 40 && def.priority < 2) return 'busy';
    const level = o.level == null ? Math.min(1, 1 + 0.2 * Math.log2(o.count || 1)) : o.level;
    const dest = out(def.family, { pan: o.pan, level });
    SOUND_VOICES[name](kitFor(dest, S.ctx.currentTime), { ...o, count: o.count || 1 });
    if (env.log) env.log.push(name);
    return 'played';
  }

  // ---- Alerts and local sounds from the pictures of the world ----
  /** One picture of the world: events, humming, ambience. `view` (optional) gives the camera:
   *  { zoom, w, h, project(lon, lat) → {x, y}, inView(lon, lat), centre: {lon, lat}, candidates() }. */
  function onFrame(f, view, opts = {}) {
    if (opts.silent) { S.snap = null; stopHums(); stopAmbience(); return; }
    if (!S.ctx || !anyEnabled()) { S.snap = null; return; }
    S.paused = !!f.paused;
    if (f.achieved != null) S.speed = f.paused ? 0 : f.achieved;
    const evs = enabled('alerts') || enabled('map') ? soundDiff(S.snap, f) : [];
    S.snap = soundSnapshot(f);
    // The camera is read only when it is needed (a function: nothing is asked of the map otherwise).
    let cam; const getView = () => (cam === undefined ? (cam = (typeof view === 'function' ? view() : view) || null) : cam);
    for (const e of evs) {
      const v = e.type === 'impact' || enabled('alerts') ? getView() : null;
      const place = v && v.project ? placeOf(v, e) : null;
      if (e.type === 'impact') { if (place && place.visible) play('impact', { pan: place.pan, level: 0.4 + 0.6 * soundZoomGain(v.zoom) }); continue; }
      play(e.type, place && place.visible ? { pan: place.pan } : {});
    }
    if (enabled('ambience')) ambience(soundTension(f));
    if (enabled('map') && env.now() - S.humAt >= 400) humming(getView());
  }
  function placeOf(view, e) {
    const p = view.project(e.lon, e.lat);
    const visible = p.x >= 0 && p.x <= view.w && p.y >= 0 && p.y <= view.h;
    return { visible, pan: Math.max(-1, Math.min(1, (p.x - view.w / 2) / (view.w / 2))) };
  }
  function reset() { S.snap = null; }

  // ---- Humming of the units near the camera ----
  function hum(dom) {
    const ctx = S.ctx, g = ctx.createGain(), pan = ctx.createStereoPanner ? ctx.createStereoPanner() : null, flt = ctx.createBiquadFilter();
    const nodes = [];
    const osc = (type, f) => { const o = ctx.createOscillator(); o.type = type; o.frequency.value = f; nodes.push(o); return o; };
    flt.type = 'lowpass';
    const lfo = ctx.createOscillator(), lg = ctx.createGain();
    lfo.type = 'sine'; nodes.push(lfo);
    g.gain.value = 0;
    if (dom === 'Air') { flt.frequency.value = 650; osc('sawtooth', 118).connect(flt); lfo.frequency.value = 14; lg.gain.value = 0.35; }          // rotor, jet whine
    else if (dom === 'Surface') { flt.frequency.value = 190; osc('sawtooth', 55).connect(flt); osc('sawtooth', 55.8).connect(flt); lfo.frequency.value = 4; lg.gain.value = 0.2; }   // diesel, turbine
    else { flt.frequency.value = 240; osc('square', 38).connect(flt); lfo.frequency.value = 9; lg.gain.value = 0.3; }                          // engine, tracks
    lfo.connect(lg); lg.connect(g.gain);
    flt.connect(g); if (pan) { g.connect(pan); pan.connect(S.bus.map); } else g.connect(S.bus.map);
    for (const n of nodes) n.start();
    return { g, pan, nodes, dom, level: 0 };
  }
  function humming(view) {
    S.humAt = env.now();
    if (!view || S.paused || S.speed >= SOUND_FAST_MAP || !view.candidates) { stopHums(); return; }
    const zg = soundZoomGain(view.zoom);
    if (zg <= 0) { stopHums(); return; }
    const picked = soundPickHums(view.candidates(), SOUND_MAX_HUMS);
    const keep = new Set(picked.map((c) => c.id));
    for (const [id, v] of S.hums) if (!keep.has(id)) { fade(v); S.hums.delete(id); }
    for (const c of picked) {
      let v = S.hums.get(c.id);
      if (!v) { v = hum(c.dom); S.hums.set(c.id, v); }
      const target = 0.07 * zg * (0.25 + 0.75 * c.near) * (c.moving ? 1 : 0.4);
      v.g.gain.cancelScheduledValues(S.ctx.currentTime);
      v.g.gain.setTargetAtTime(target, S.ctx.currentTime, 0.25);
      if (v.pan) v.pan.pan.setTargetAtTime(Math.max(-1, Math.min(1, c.pan)), S.ctx.currentTime, 0.1);
    }
  }
  function fade(v) {
    const t = S.ctx.currentTime;
    v.g.gain.cancelScheduledValues(t); v.g.gain.setTargetAtTime(0, t, 0.1);
    for (const n of v.nodes) { try { n.stop(t + 0.6); } catch { /* already stopped */ } }
    v.nodes[0].onended = () => { try { v.g.disconnect(); } catch { /* gone */ } };
  }
  function stopHums() { if (!S.ctx) return; for (const v of S.hums.values()) fade(v); S.hums.clear(); }

  // ---- Operations-room ambience: ventilation, mains hum, radio blips; louder with the tension ----
  function ambience(tension) {
    if (S.paused) { stopAmbience(); return; }
    const ctx = S.ctx;
    if (!S.amb) {
      const g = ctx.createGain(); g.gain.value = 0; g.connect(S.bus.ambience);
      const src = ctx.createBufferSource(); src.buffer = noiseBuffer(); src.loop = true;
      const lp = ctx.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 420;
      const ng = ctx.createGain(); ng.gain.value = 0.16;
      src.connect(lp); lp.connect(ng); ng.connect(g);
      const mains = ctx.createOscillator(), m2 = ctx.createOscillator(), mg = ctx.createGain();
      mains.frequency.value = 50; m2.frequency.value = 100; mg.gain.value = 0.035;
      mains.connect(mg); m2.connect(mg); mg.connect(g);
      // The tension layer: a low drone that grows.
      const dr = ctx.createOscillator(), df = ctx.createBiquadFilter(), dg = ctx.createGain();
      dr.type = 'sawtooth'; dr.frequency.value = 49; df.type = 'lowpass'; df.frequency.value = 160; dg.gain.value = 0;
      dr.connect(df); df.connect(dg); dg.connect(g);
      for (const n of [src, mains, m2, dr]) n.start();
      S.amb = { g, dg, nodes: [src, mains, m2, dr] };
    }
    const t = ctx.currentTime;
    S.amb.g.gain.setTargetAtTime(1, t, 0.8);
    S.amb.dg.gain.setTargetAtTime(0.12 * tension, t, 1.5);
    S.amb.tension = tension;
    if (!S.ambTimer) scheduleBlip();
  }
  function scheduleBlip() {
    const tension = (S.amb && S.amb.tension) || 0;
    const wait = (6000 + Math.random() * 14000) * (1 - 0.6 * tension);
    S.ambTimer = env.setTimeout(() => {
      S.ambTimer = null;
      if (!S.amb || !S.ctx) return;
      const k = kitFor(S.amb.g, S.ctx.currentTime), f = 1100 + Math.floor(Math.random() * 4) * 180, n = 2 + Math.floor(Math.random() * 3);
      k.noise(0.05, 'bandpass', 2400, 2400, 2, 0.05, {});
      for (let i = 0; i < n; i++) k.tone(f, f, 0.05, 'sine', 0.06, { at: 0.07 + i * 0.09 });
      scheduleBlip();
    }, wait);
  }
  function stopAmbience() {
    if (S.ambTimer) { env.clearTimeout(S.ambTimer); S.ambTimer = null; }
    if (!S.amb || !S.ctx) return;
    const a = S.amb, t = S.ctx.currentTime;
    S.amb = null;
    a.g.gain.setTargetAtTime(0, t, 0.3);
    for (const n of a.nodes) { try { n.stop(t + 2); } catch { /* already stopped */ } }
    a.nodes[0].onended = () => { try { a.g.disconnect(); } catch { /* gone */ } };
  }

  // ---- Interface helpers ----
  /** Sound of an order: the promise of the engine's answer (resolved: sent, rejected: refused). */
  function order(p) { if (anyEnabledUi() && p && p.then) p.then(() => play('order_ok'), () => play('order_refused')); return p; }
  function anyEnabledUi() { return enabled('ui'); }

  loadPrefs();
  return {
    state: S, SOUND_FAMILIES, unlock, play, onFrame, reset, order, reload: loadPrefs, enabled, anyEnabled,
    prefs: () => S.prefs,
    setMaster(v) { save('master', v); loadPrefs(); },
    setOn(fam, on) { save(`${fam}.on`, on ? '1' : '0'); loadPrefs(); },
    setVolume(fam, v) { save(`${fam}.vol`, v); loadPrefs(); },
    /** Plays the sample of a family (button of the Options window); the limiter is not bypassed. */
    preview(fam) {
      unlock();
      const name = { alerts: 'contact_hostile', ui: 'order_ok', map: 'impact', ambience: 'blip' }[fam];
      play(name, fam === 'map' ? { pan: 0 } : {});
    },
    /** Time controls: a pause cuts the ambience and the humming at once (no picture comes while paused). */
    setSpeed(x, paused) { S.speed = paused ? 0 : x; S.paused = !!paused; if (paused && S.ctx) { stopHums(); stopAmbience(); } },
    flush() { for (const k of Object.keys(S.timers)) if (S.timers[k]) { env.clearTimeout(S.timers[k]); S.timers[k] = null; } },
  };
}

// In the page: one engine, started by the first gesture of the player, preferences shared by all the
// windows through the `storage` event.
const SOUND = (typeof window !== 'undefined' && typeof document !== 'undefined')
  ? createSound({ AudioContext: window.AudioContext || window.webkitAudioContext, storage: window.localStorage, now: () => performance.now(),
    setTimeout: (f, ms) => window.setTimeout(f, ms), clearTimeout: (h) => window.clearTimeout(h) })
  : null;
if (SOUND) {
  const first = () => { if (SOUND.unlock()) for (const ev of ['pointerdown', 'keydown']) window.removeEventListener(ev, first, true); };
  for (const ev of ['pointerdown', 'keydown']) window.addEventListener(ev, first, true);
  window.addEventListener('storage', (e) => { if (e.key && e.key.startsWith('storm.sound.')) SOUND.reload(); });
}
if (typeof module !== 'undefined') module.exports = { createSound, soundDiff, soundSnapshot, soundTension, soundPickHums, soundZoomGain, SOUND_CATALOG, SOUND_DEFAULTS, SOUND_FAMILIES };
