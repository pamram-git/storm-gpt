// STORM — sound alerts of the interface.
//
// Lot P21 (17/12/2026): sober synthesized alerts. Lot P21 bis (decisions of P of 24-25/12/2026):
// 68 recorded sounds, one per significant event, sorted by domain and by level:
//
// - The files are not in the executable: they live in the player's folder
//   `Documents/STORM/sons/<domain>/<event>.mp3`, copied there from the shipped set at the first
//   launch, so that a player may replace any of them (`sounds.rs`). A sound without a file is
//   played by its synthesized fallback (the eight voices of lot P21).
// - Each sound has a level: C (critical), N (necessary), S (wished). The profile chooses which
//   levels are heard: Sobre (C), Standard (C + N, by default), Complet (all); a sound turned on or
//   off by hand makes the profile « Personnalisé ».
// - Each domain has its own switch and volume, under the alerts switch and the master volume.
//
// What sets a sound off: the pictures of the world the map already receives (new contacts,
// enemy munitions, take-offs and losses of the player's units: `soundDiff`), the engine's logs
// (`sim_sounds`: kills, hits, mines, missions, space, navigation, cyber, geopolitics) and the
// polls of the map window (automatic stops, messages, end). All hold only what the player's side
// knows (everything in Ares mode). The engine, the saves and the replay are untouched.
//
// Background music (P, 20/12/2026): an audio file looped very low in the map window, the player's
// own in `Documents/STORM/musique` first (`ambience_track`), with its own switch and volume.
'use strict';

const SOUND_FAMILIES = ['alerts'];
const SOUND_DEFAULTS = { master: 60, alerts: 70, ambience: 15, domain: 100 };
/** Fade of the background music in and out (time constant, s). */
const SOUND_AMB_FADE = 1.2;
/** Time compression (achieved speed factor) from which only the critical sounds remain. */
const SOUND_FAST_MINOR = 60;
/** Recorded sounds heard at the same time, at most. */
const SOUND_MAX_VOICES = 4;
/** Messages told one after the other, never over each other (P, 26/12/2026: spoken results), the
 *  first of the list first. The alerts of danger (munitions, losses) do not wait. */
const SOUND_TURNS = ['missions/mission-accomplie', 'missions/mission-echouee', 'missions/objectif-atteint', 'missions/objectif-echoue',
  'missions/evenement-scenario', 'missions/message', 'systeme/fin-simulation', 'systeme/defaite'];
/** Silence between two of them; how long the result of an objective lets that of its mission pass
 *  first (the two come from different polls); age beyond which a waiting message is dropped (ms). */
const SOUND_TURN_GAP = 250, SOUND_TURN_HOLD = 1000, SOUND_TURN_MAX = 15000;
/** Contact domain bits of the frame (1 air, 2 surface, 4 subsurface, 8 ground). */
const SOUND_BIT = { air: 1, surface: 2, subsurface: 4, ground: 8 };
/** Munition kinds of the frame (MUN_KIND of main.js). */
const SOUND_MUN = ['missile', 'shell', 'rocket', 'bomb', 'torpedo', 'decoy', 'munition'];
/** A hostile air contact first seen below this altitude (m) is an enemy take-off. */
const SOUND_LOW_CONTACT_M = 300;

/** Domains, in the order of the tabs of the Sounds window (folder names of the player's folder). */
const SOUND_DOMAINS = ['air', 'mer', 'sous-marin', 'terre', 'espace', 'ge-cyber', 'munitions', 'missions', 'geopolitique', 'systeme'];
/** Levels, from the most important; the profiles keep the levels at or above their threshold. */
const SOUND_LEVELS = { C: 3, N: 2, S: 1 };
const SOUND_PROFILES = { sobre: 3, standard: 2, complet: 1 };

/** The 68 sound events: identifier (domain/event, the file name), level, synthesized fallback. */
const SOUND_EVENTS = [
  ['air/decollage-chasseur', 'S', 'takeoff'], ['air/decollage-helicoptere', 'S', 'takeoff'], ['air/catapultage', 'S', 'takeoff'],
  ['air/decollage-porteur', 'S', 'takeoff'], ['air/decollage-transport', 'S', 'takeoff'], ['air/frappe-partie', 'S', 'message'],
  ['air/frappe-en-retard', 'S', 'stop'], ['air/carburant', 'N', 'stop'], ['air/verrouillage-missile', 'C', 'threat'],
  ['air/missile-en-approche', 'C', 'threat'], ['air/avion-abattu', 'C', 'loss_own'], ['air/avion-ennemi-abattu', 'S', 'confirm'],
  ['air/raid-hostile', 'N', 'contact_hostile'], ['air/decollage-ennemi', 'N', 'contact_hostile'], ['air/parachutage', 'S', 'message'],
  ['air/liaison-drone-perdue', 'S', 'order_refused'],
  ['mer/contact-surface', 'N', 'contact_hostile'], ['mer/missile-antinavire', 'C', 'threat'], ['mer/missile-intercepte', 'S', 'confirm'],
  ['mer/navire-touche', 'N', 'loss_own'], ['mer/incendie-voie-eau', 'N', 'stop'], ['mer/navire-coule', 'C', 'loss_own'],
  ['mer/mine-explosion', 'C', 'loss_own'], ['mer/mine-detectee', 'S', 'sonar'], ['mer/convoi-perdu', 'N', 'loss_own'],
  ['mer/embarquement', 'S', 'message'], ['mer/debarquement-impossible', 'S', 'order_refused'], ['mer/unites-perdues', 'C', 'loss_own'],
  ['sous-marin/contact-sonar', 'N', 'sonar'], ['sous-marin/torpille-detectee', 'C', 'torpedo'], ['sous-marin/pinge-sonar-actif', 'N', 'sonar'],
  ['sous-marin/torpille-lancee', 'S', 'message'], ['sous-marin/sous-marin-touche', 'C', 'loss_own'], ['sous-marin/sous-marin-ennemi-coule', 'S', 'confirm'],
  ['terre/contact-terrestre', 'N', 'contact_hostile'], ['terre/feu-direct', 'N', 'threat'], ['terre/artillerie-entrante', 'N', 'threat'],
  ['terre/vehicule-detruit', 'C', 'loss_own'], ['terre/vehicule-ennemi-detruit', 'S', 'confirm'], ['terre/immobilise', 'S', 'order_refused'],
  ['terre/repli-couverture', 'N', 'stop'], ['terre/riposte-impossible', 'N', 'order_refused'], ['terre/degats-graves', 'N', 'loss_own'],
  ['espace/satellite-ennemi', 'N', 'stop'], ['espace/tir-balistique', 'C', 'threat'], ['espace/imagerie-recue', 'S', 'message'],
  ['espace/antisatellite', 'N', 'stop'],
  ['ge-cyber/gnss-perdu', 'S', 'order_refused'], ['ge-cyber/leurrage-gnss', 'N', 'stop'], ['ge-cyber/intrusion-cyber', 'N', 'stop'],
  ['ge-cyber/cyber-echec', 'S', 'message'],
  ['munitions/munition-approche', 'C', 'threat'], ['munitions/tir-impossible', 'S', 'order_refused'],
  ['missions/mission-accomplie', 'N', 'end'], ['missions/mission-echouee', 'N', 'loss_own'], ['missions/objectif-atteint', 'N', 'end'],
  ['missions/objectif-echoue', 'N', 'loss_own'], ['missions/evenement-scenario', 'N', 'stop'], ['missions/message', 'S', 'message'],
  ['geopolitique/adversaire-franchit', 'C', 'stop'], ['geopolitique/depassement', 'N', 'stop'], ['geopolitique/jauge-critique', 'N', 'stop'],
  ['geopolitique/allies-cessez-le-feu', 'C', 'stop'],
  ['systeme/ordre-refuse', 'S', 'order_refused'], ['systeme/fin-simulation', 'N', 'end'], ['systeme/defaite', 'C', 'end'],
  ['systeme/sauvegarde-echouee', 'S', 'order_refused'], ['systeme/moteur-arrete', 'C', 'stop'],
];
/** By identifier: domain, level, fallback voice, per-second ceiling and minimum gap (ms). */
const SOUND_CATALOG = Object.fromEntries(SOUND_EVENTS.map(([id, level, voice]) => [id, { dom: id.split('/')[0], level, voice, perSec: 1, gap: level === 'C' ? 1500 : 2500 }]));

/** Synthesized fallbacks (lot P21): short, plain, not musical. `k` is the kit of a running context. */
const SOUND_VOICES = {
  threat: (k, o) => { for (let i = 0; i < 3; i++) k.tone(880, 880, 0.09, 'square', 0.16, { ...o, at: i * 0.16 }); },
  torpedo: (k, o) => { for (let i = 0; i < 3; i++) k.tone(520, 520, 0.09, 'square', 0.16, { ...o, at: i * 0.16 }); },
  sonar: (k, o) => { k.tone(1450, 1400, 0.5, 'sine', 0.3, o); k.tone(1450, 1400, 0.35, 'sine', 0.06, { ...o, at: 0.55 }); },
  contact_hostile: (k, o) => { k.tone(1000, 1000, 0.07, 'sine', 0.25, o); k.tone(1000, 1000, 0.07, 'sine', 0.25, { ...o, at: 0.12 }); },
  loss_own: (k, o) => { k.tone(330, 220, 0.45, 'triangle', 0.35, o); },
  stop: (k, o) => { k.tone(660, 660, 0.12, 'sine', 0.28, o); k.tone(520, 520, 0.18, 'sine', 0.28, { ...o, at: 0.15 }); },
  message: (k, o) => { k.tone(1200, 1200, 0.04, 'sine', 0.15, o); },
  order_refused: (k, o) => { k.tone(200, 160, 0.1, 'square', 0.18, o); },
  end: (k, o) => { k.tone(523, 523, 0.25, 'sine', 0.25, o); k.tone(392, 392, 0.45, 'sine', 0.25, { ...o, at: 0.28 }); },
  confirm: (k, o) => { k.tone(784, 784, 0.08, 'sine', 0.2, o); k.tone(1047, 1047, 0.12, 'sine', 0.2, { ...o, at: 0.1 }); },
  takeoff: (k, o) => { k.tone(120, 260, 0.6, 'sawtooth', 0.08, o); },
};

// ---- Pure logic (tested without any audio) ------------------------------------------------------

/** Sound of the loss of a unit of the player, by domain of the unit (SIM.meta). */
const SOUND_OWN_LOSS = { Air: 'air/avion-abattu', Surface: 'mer/navire-coule', Subsurface: 'sous-marin/sous-marin-touche', Ground: 'terre/vehicule-detruit' };

/** Take-off sound of an aircraft of the player from its symbol (APP-6 function, characters 5-10),
 *  none for a drone. `deck`: it left a ship. */
function soundTakeoff(sidc, deck) {
  const fn = String(sidc || '').slice(4, 10).toUpperCase();
  if (fn.startsWith('MH')) return 'air/decollage-helicoptere';
  if (fn.startsWith('MFQ')) return null;
  if (deck) return 'air/catapultage';
  if (fn.startsWith('MFB')) return 'air/decollage-porteur';
  if (fn.startsWith('MFC') || fn.startsWith('MFK')) return 'air/decollage-transport';
  return 'air/decollage-chasseur';
}

/** Sound of a munition of the enemy newly seen, from its kind and its target (when the player
 *  knows it: `meta(id)` gives the domain and side of a unit). Decoys are silent. */
function soundMunition(m, meta) {
  const kind = SOUND_MUN[m.kind] || 'munition';
  if (kind === 'decoy') return null;
  if (kind === 'torpedo') return 'sous-marin/torpille-detectee';
  const tg = m.target ? meta(m.target) : null;
  if (tg && tg.side === 0) {
    if (tg.domain === 'Air') return 'air/missile-en-approche';
    if (tg.domain === 'Surface' && kind === 'missile') return 'mer/missile-antinavire';
    if (tg.domain === 'Subsurface') return 'sous-marin/torpille-detectee';
    if (tg.domain === 'Ground' && kind !== 'missile') return 'terre/artillerie-entrante';
  }
  return 'munitions/munition-approche';
}

/** What a picture of the world must remember for the next comparison. A unit on the ground keeps
 *  the altitude it stands at, to tell its take-off. */
function soundSnapshot(f, prev) {
  const units = new Map(), contacts = new Map(), munitions = new Set();
  for (const u of f.units || []) {
    const was = prev ? prev.units.get(u.id) : null;
    const ground = u.aboard || u.spd < 1;
    const base = ground ? u.alt : was && was.base != null && u.alt - was.base <= 30 ? was.base : null;
    units.set(u.id, { side: u.side, alive: u.alive, aboard: u.aboard, deck: u.aboard || (was ? was.deck && base != null : false), base });
  }
  for (const c of f.contacts || []) contacts.set(c.contact, { posture: c.posture || null });
  for (const m of f.munitions || []) munitions.add(m.id);
  return { tick: f.tick, units, contacts, munitions };
}

/** Sound of a contact newly seen or newly hostile. */
function soundContact(c) {
  if ((c.domain & SOUND_BIT.subsurface) === SOUND_BIT.subsurface) return 'sous-marin/contact-sonar';
  if (c.posture !== 'hostile') return null;
  if (c.domain & SOUND_BIT.air) return c.alt != null && c.alt < SOUND_LOW_CONTACT_M ? 'air/decollage-ennemi' : 'air/raid-hostile';
  if (c.domain & SOUND_BIT.surface) return 'mer/contact-surface';
  if (c.domain & SOUND_BIT.ground) return 'terre/contact-terrestre';
  return null;
}

/** Sounds between the previous snapshot and a new picture of the world: new contacts by domain,
 *  munitions of the enemy by kind and target, take-offs and losses of the player's units (side 0).
 *  Nothing on the first picture, and none when the time went backwards (new world, loaded save).
 *  `meta(id)` gives { domain, sidc, side } of a unit (SIM.meta), or null. */
function soundDiff(prev, f, meta = () => null) {
  const out = [];
  if (!prev || f.tick < prev.tick) return out;
  for (const c of f.contacts || []) {
    const was = prev.contacts.get(c.contact);
    if (!was || (c.posture === 'hostile' && was.posture !== 'hostile' && !((c.domain & SOUND_BIT.subsurface) === SOUND_BIT.subsurface))) {
      const id = soundContact(c);
      if (id) out.push({ id });
    }
  }
  for (const m of f.munitions || []) {
    if (m.side === 0 || prev.munitions.has(m.id)) continue;
    const id = soundMunition(m, meta);
    if (id) out.push({ id });
  }
  for (const u of f.units || []) {
    const was = prev.units.get(u.id);
    if (u.side !== 0 || !was) continue;
    const m = meta(u.id);
    // Lost: a unit carried by another one is told with its carrier (engine sound).
    if (was.alive && !u.alive) { const id = !was.aboard && m && SOUND_OWN_LOSS[m.domain]; if (id) out.push({ id }); continue; }
    // Take-off: an aircraft that leaves its deck or rises 30 m above the ground it stood on.
    if (u.alive && m && m.domain === 'Air' && was.base != null && !u.aboard && (was.aboard || u.alt - was.base > 30) && u.spd >= 1) {
      const id = soundTakeoff(m.sidc, was.deck);
      if (id) out.push({ id });
    }
  }
  return out;
}

/** Whether a sound is heard with a profile and the player's own choices (true / false / absent). */
function soundActive(id, profile, overrides) {
  const def = SOUND_CATALOG[id];
  if (!def) return false;
  if (overrides && typeof overrides[id] === 'boolean') return overrides[id];
  return SOUND_LEVELS[def.level] >= (SOUND_PROFILES[profile] || SOUND_PROFILES.standard);
}

// ---- The sound engine ----------------------------------------------------------------------------

/** env: AudioContext (constructor), storage, now() in ms, setTimeout/clearTimeout, loadSound(id)
 *  and loadAmbience() giving the bytes of a file, meta(id) for the pictures of the world. */
function createSound(env) {
  const store = env.storage || { getItem: () => null, setItem: () => {}, removeItem: () => {} };
  const S = { ctx: null, master: null, bus: {}, dom: {}, prefs: null, hist: {}, last: {}, grouped: {}, timers: {}, speed: 1, snap: null, voices: 0,
    buf: {}, engineTick: null, turns: [], turnEnd: -1e9, turnTimer: null, amb: { gain: null, src: null, buf: null, loading: false, failed: false } };

  const get = (k) => { try { return store.getItem(`storm.sound.${k}`); } catch { return null; } };
  const readNum = (k, d) => { const v = get(k); const n = Number(v); return v == null || v === '' || !Number.isFinite(n) ? d : Math.max(0, Math.min(100, n)); };
  const readOn = (k) => get(k) !== '0';
  function loadPrefs() {
    const p = { master: readNum('master', SOUND_DEFAULTS.master) };
    for (const f of SOUND_FAMILIES) p[f] = { on: readOn(`${f}.on`), vol: readNum(`${f}.vol`, SOUND_DEFAULTS[f]) };
    const prof = get('profile');
    p.profile = SOUND_PROFILES[prof] ? prof : 'standard';
    p.domains = {};
    for (const d of SOUND_DOMAINS) p.domains[d] = { on: readOn(`dom.${d}.on`), vol: readNum(`dom.${d}.vol`, SOUND_DEFAULTS.domain) };
    p.overrides = {};
    for (const id of Object.keys(SOUND_CATALOG)) { const v = get(`ev.${id}`); if (v === '1' || v === '0') p.overrides[id] = v === '1'; }
    p.custom = Object.keys(p.overrides).length > 0;
    p.ambience = { on: readOn('ambience.on'), vol: readNum('ambience.vol', SOUND_DEFAULTS.ambience) };
    S.prefs = p;
    applyGains();
    return p;
  }
  function save(k, v) { try { store.setItem(`storm.sound.${k}`, String(v)); } catch { /* storage unavailable */ } }
  function drop(k) { try { if (store.removeItem) store.removeItem(`storm.sound.${k}`); else store.setItem(`storm.sound.${k}`, ''); } catch { /* storage unavailable */ } }
  function enabled(fam) { const p = S.prefs; return !!p[fam] && p.master > 0 && p[fam].on && p[fam].vol > 0; }
  function anyEnabled() { return SOUND_FAMILIES.some(enabled); }
  /** Whether a sound would be heard now (switches, profile, domain), the limiter aside. */
  function heard(id) {
    const def = SOUND_CATALOG[id], p = S.prefs;
    if (!def || !enabled('alerts')) return false;
    const d = p.domains[def.dom];
    return !!d && d.on && d.vol > 0 && soundActive(id, p.profile, p.overrides);
  }
  function applyGains() {
    if (!S.ctx) return;
    S.master.gain.value = S.prefs.master / 100;
    for (const f of SOUND_FAMILIES) S.bus[f].gain.value = enabled(f) ? S.prefs[f].vol / 100 : 0;
    for (const d of SOUND_DOMAINS) if (S.dom[d]) S.dom[d].gain.value = S.prefs.domains[d].on ? S.prefs.domains[d].vol / 100 : 0;
    syncAmbience();
  }

  // ---- Recorded sounds: decoded once, on demand; a missing file falls back to the synthesis ----
  function loadBuffer(id) {
    if (!S.ctx || !env.loadSound || S.buf[id]) return;
    S.buf[id] = 'loading';
    Promise.resolve().then(() => env.loadSound(id))
      .then((bytes) => S.ctx.decodeAudioData(bytes))
      .then((b) => { S.buf[id] = b; })
      .catch((e) => { S.buf[id] = 'failed'; if (env.warn) env.warn(`sound ${id}: ${e}`); });
  }
  /** Decodes every sound the player hears, so that the first one plays at once. */
  function preload() { for (const id of Object.keys(SOUND_CATALOG)) if (heard(id)) loadBuffer(id); }
  /** Forgets the decoded sounds (the player changed his folder or put the originals back). */
  function refreshFiles() { S.buf = {}; if (S.ctx) preload(); }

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
      for (const d of SOUND_DOMAINS) { S.dom[d] = ctx.createGain(); S.dom[d].connect(S.bus.alerts); }
      S.amb.gain = ctx.createGain(); S.amb.gain.gain.value = 0; S.amb.gain.connect(S.master);
      applyGains();
      if (ctx.state === 'suspended' && ctx.resume) ctx.resume();
      preload();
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

  /** Plays a sound now (after the limiter). Returns 'played', 'queued', 'grouped', 'off', 'locked', 'fast' or 'busy'. */
  function play(id, o = {}) {
    const def = SOUND_CATALOG[id];
    if (!def || !heard(id)) return 'off';
    if (!S.ctx) return 'locked';   // before the first gesture of the player
    if (S.speed >= SOUND_FAST_MINOR && def.level !== 'C') return 'fast';
    const now = env.now();
    const h = (S.hist[id] = (S.hist[id] || []).filter((t) => now - t < 1000));
    if (h.length >= def.perSec || now - (S.last[id] ?? -1e9) < def.gap) return group(id, def, o);
    h.push(now); S.last[id] = now;
    return tell(id, o);
  }
  /** Beyond the ceiling, the calls of a sound are counted and come out once, a moment later. */
  function group(id, def, o) {
    S.grouped[id] = o;
    if (!S.timers[id]) {
      S.timers[id] = env.setTimeout(() => {
        S.timers[id] = null;
        const g = S.grouped[id]; S.grouped[id] = null;
        if (!g) return;
        const t = env.now(); (S.hist[id] = S.hist[id] || []).push(t); S.last[id] = t;
        tell(id, g);
      }, Math.max(1000, def.gap));
    }
    return 'grouped';
  }
  /** A message takes its turn; any other sound is played at once. */
  function tell(id, o) {
    if (!SOUND_TURNS.includes(id)) return voice(id, o);
    const now = env.now();
    if (!S.turns.some((t) => t.id === id)) S.turns.push({ id, o, at: now, from: now + (id.startsWith('missions/objectif-') ? SOUND_TURN_HOLD : 0) });
    return nextTurn() === id ? 'played' : 'queued';
  }
  /** Plays the first message whose turn has come and plans the next one. Returns what was played. */
  function nextTurn() {
    if (S.turnTimer) { env.clearTimeout(S.turnTimer); S.turnTimer = null; }
    const now = env.now();
    S.turns = S.turns.filter((t) => now - t.at <= SOUND_TURN_MAX && heard(t.id));
    let played = null;
    if (now >= S.turnEnd) {
      const t = S.turns.filter((x) => x.from <= now).sort((a, b) => SOUND_TURNS.indexOf(a.id) - SOUND_TURNS.indexOf(b.id))[0];
      if (t) {
        const b = S.buf[t.id];
        if (voice(t.id, t.o) === 'busy') S.turnEnd = now + SOUND_TURN_GAP;   // too many sounds: tried again a moment later
        else {
          played = t.id;
          S.turns.splice(S.turns.indexOf(t), 1);
          S.turnEnd = now + (b && b.duration ? b.duration * 1000 : 800) + SOUND_TURN_GAP;
        }
      }
    }
    if (S.turns.length) {
      const at = Math.max(S.turnEnd, Math.min(...S.turns.map((t) => t.from)));
      S.turnTimer = env.setTimeout(() => { S.turnTimer = null; nextTurn(); }, Math.max(20, at - now));
    }
    return played;
  }
  /** The recorded file when it is decoded, else the synthesized fallback (and the file is asked for). */
  function voice(id, o) {
    if (S.voices > SOUND_MAX_VOICES * 5) return 'busy';
    const def = SOUND_CATALOG[id], dest = S.dom[def.dom] || S.bus.alerts, b = S.buf[id];
    if (b && typeof b === 'object') {
      if (S.voices >= SOUND_MAX_VOICES) return 'busy';
      const src = S.ctx.createBufferSource();
      src.buffer = b; src.connect(dest);
      S.voices++; src.onended = () => { S.voices--; try { src.disconnect(); } catch { /* already gone */ } };
      src.start();
    } else {
      if (!b) loadBuffer(id);
      SOUND_VOICES[def.voice](kitFor(dest, S.ctx.currentTime), o);
    }
    if (env.log) env.log.push(id);
    return 'played';
  }

  /** One picture of the world: its sounds. `opts.silent` (replay, camera picture) forgets the previous one. */
  function onFrame(f, _view, opts = {}) {
    if (opts.silent || !S.ctx || !anyEnabled()) { S.snap = null; return; }
    if (f.achieved != null) S.speed = f.paused ? 0 : f.achieved;
    const evs = soundDiff(S.snap, f, env.meta || (() => null));
    S.snap = soundSnapshot(f, S.snap);
    for (const e of evs) play(e.id, e);
  }
  /** Sound events of the engine (`sim_sounds`), each once: those at or before the last tick seen are left. */
  function onEngine(list) {
    let top = S.engineTick ?? -1;
    for (const e of list || []) { if (e.tick > top) top = e.tick; if (S.engineTick != null && e.tick > S.engineTick) play(e.id); }
    S.engineTick = Math.max(top, S.engineTick ?? -1);
  }
  /** The tick from which the engine's sounds are asked (none before the first answer: none replayed). */
  function engineSince(tick) { if (S.engineTick == null || tick < S.engineTick) S.engineTick = tick; return S.engineTick; }
  function reset() { S.snap = null; S.engineTick = null; S.turns = []; }

  /** An order: only a refusal by the simulation makes a sound. */
  function order(p) { if (enabled('alerts') && p && p.then) p.then(() => {}, () => play('systeme/ordre-refuse')); return p; }

  loadPrefs();
  return {
    state: S, SOUND_FAMILIES, SOUND_DOMAINS, SOUND_EVENTS, unlock, play, onFrame, onEngine, engineSince, reset, order, reload: loadPrefs, enabled, anyEnabled, heard, refreshFiles,
    prefs: () => S.prefs,
    setMaster(v) { save('master', v); loadPrefs(); },
    setOn(fam, on) { save(`${fam}.on`, on ? '1' : '0'); loadPrefs(); },
    setVolume(fam, v) { save(`${fam}.vol`, v); loadPrefs(); },
    setDomainOn(d, on) { save(`dom.${d}.on`, on ? '1' : '0'); loadPrefs(); preload(); },
    setDomainVolume(d, v) { save(`dom.${d}.vol`, v); loadPrefs(); },
    /** A profile puts every sound back to its level (the player's own choices are forgotten). */
    setProfile(name) {
      if (!SOUND_PROFILES[name]) return;
      save('profile', name);
      for (const id of Object.keys(SOUND_CATALOG)) drop(`ev.${id}`);
      loadPrefs(); preload();
    },
    /** One sound turned on or off by hand: kept only when it differs from the profile. */
    setSoundOn(id, on) {
      if (!SOUND_CATALOG[id]) return;
      if (soundActive(id, S.prefs.profile, null) === !!on) drop(`ev.${id}`); else save(`ev.${id}`, on ? '1' : '0');
      loadPrefs(); preload();
    },
    setAmbienceOn(on) { save('ambience.on', on ? '1' : '0'); loadPrefs(); },
    setAmbienceVolume(v) { save('ambience.vol', v); loadPrefs(); },
    /** The music of this window: 'playing', 'loading', 'failed' or 'off'. */
    ambienceState() { const a = S.amb; return a.src ? 'playing' : a.loading ? 'loading' : a.failed ? 'failed' : 'off'; },
    /** Plays one sound at once (button « Écouter »), whatever its switches and the limiter. */
    preview(id) {
      unlock();
      if (!S.ctx || !SOUND_CATALOG[id] || S.prefs.master <= 0) return 'off';
      const b = S.buf[id];
      if (env.loadSound && (!b || b === 'loading')) {
        loadBuffer(id);
        // Wait a little for the file rather than playing the synthesis.
        let n = 0;
        const again = () => { const x = S.buf[id]; if ((x === 'loading' || !x) && n++ < 20) env.setTimeout(again, 50); else voiceNow(id); };
        env.setTimeout(again, 50);
        return 'loading';
      }
      return voiceNow(id);
    },
    setSpeed(x, paused) { S.speed = paused ? 0 : x; },
    flush() { for (const k of Object.keys(S.timers)) if (S.timers[k]) { env.clearTimeout(S.timers[k]); S.timers[k] = null; } if (S.turnTimer) { env.clearTimeout(S.turnTimer); S.turnTimer = null; } S.turns = []; },
  };
  /** Plays one sound through the master only (the preview ignores the switches of its domain). */
  function voiceNow(id) {
    const def = SOUND_CATALOG[id], b = S.buf[id];
    if (b && typeof b === 'object') {
      const src = S.ctx.createBufferSource();
      src.buffer = b; src.connect(S.bus.alerts);
      src.start();
    } else SOUND_VOICES[def.voice](kitFor(S.bus.alerts, S.ctx.currentTime), {});
    if (env.log) env.log.push(id);
    return 'played';
  }
}

// In the page: one engine, started by the first gesture of the player, preferences shared by all the
// windows through the `storage` event.
const SOUND = (typeof window !== 'undefined' && typeof document !== 'undefined')
  ? createSound({ AudioContext: window.AudioContext || window.webkitAudioContext, storage: window.localStorage, now: () => performance.now(),
    setTimeout: (f, ms) => window.setTimeout(f, ms), clearTimeout: (h) => window.clearTimeout(h),
    loadSound: (id) => window.STORM_TAURI.core.invoke('sound_file', { id }),
    // The music plays in the map window only (the panel windows are panel.html?p=…).
    loadAmbience: /panel\.html$/.test(window.location.pathname) ? null : () => window.STORM_TAURI.core.invoke('ambience_track'),
    // The map window gives the units it knows (SIM.meta) to tell domains and aircraft kinds.
    meta: (id) => { const m = window.STORM_SOUND_META ? window.STORM_SOUND_META(id) : null; return m || null; },
    warn: (m) => { try { window.STORM_TAURI.core.invoke('ui_log', { level: 'warn', window: 'main', text: m }); } catch { /* no log */ } } })
  : null;
if (SOUND) {
  const first = () => { if (SOUND.unlock()) for (const ev of ['pointerdown', 'keydown']) window.removeEventListener(ev, first, true); };
  for (const ev of ['pointerdown', 'keydown']) window.addEventListener(ev, first, true);
  window.addEventListener('storage', (e) => {
    if (!e.key || !e.key.startsWith('storm.sound.')) return;
    SOUND.reload();
    // The Sounds window tells the others that the files changed (folder opened, originals put back).
    if (e.key === 'storm.sound.files') SOUND.refreshFiles();
  });
}
if (typeof module !== 'undefined') {
  module.exports = { createSound, soundDiff, soundSnapshot, soundTakeoff, soundMunition, soundContact, soundActive,
    SOUND_CATALOG, SOUND_DEFAULTS, SOUND_FAMILIES, SOUND_DOMAINS, SOUND_EVENTS, SOUND_LEVELS, SOUND_PROFILES, SOUND_VOICES };
}
