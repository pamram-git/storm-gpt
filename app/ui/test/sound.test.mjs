// STORM sound alerts (lot P21, recorded sounds of lot P21 bis), run with `node --test test/sound.test.mjs` (npm test) in app/ui.
// The synthesis is checked with a fake AudioContext (nodes that record what is asked of them); what
// is heard is judged by ear in the application.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const { createSound, soundDiff, soundSnapshot, soundTakeoff, soundMunition, soundActive, SOUND_CATALOG, SOUND_DOMAINS, SOUND_EVENTS, SOUND_VOICES } = createRequire(import.meta.url)('../src/sound.js');

/** A parameter that accepts every Web Audio call. */
const param = () => ({ value: 0, setValueAtTime() {}, linearRampToValueAtTime() {}, exponentialRampToValueAtTime() {}, setTargetAtTime() {}, cancelScheduledValues() {} });
function fakeAudio() {
  const made = { osc: 0, noise: 0, gains: 0 };
  class Ctx {
    constructor() { this.currentTime = 0; this.sampleRate = 8000; this.state = 'running'; this.destination = {}; }
    createGain() { made.gains++; return { gain: param(), connect() {}, disconnect() {} }; }
    createOscillator() { made.osc++; return { type: '', frequency: param(), connect() {}, start() {}, stop() { if (this.onended) this.onended(); } }; }
    createBufferSource() { made.noise++; return { buffer: null, loop: false, connect() {}, start() {}, stop() { if (this.onended) this.onended(); } }; }
    createBiquadFilter() { return { type: '', frequency: param(), Q: param(), connect() {} }; }
    createDynamicsCompressor() { return { connect() {} }; }
    createStereoPanner() { return { pan: param(), connect() {} }; }
    createBuffer(c, n) { return { getChannelData: () => new Float32Array(n) }; }
  }
  return { Ctx, made };
}
/** An engine on a manual clock, a memory storage and timers run by hand. */
function engine(prefs = {}) {
  const store = new Map(Object.entries(prefs));
  const audio = fakeAudio();
  const timers = [];
  const clock = { t: 1000 };
  const log = [];
  const env = { AudioContext: audio.Ctx, storage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
    now: () => clock.t, setTimeout: (f, ms) => { timers.push({ f, at: clock.t + ms }); return timers.length; }, clearTimeout: () => {}, log };
  const s = createSound(env);
  s.unlock();
  const advance = (ms) => { clock.t += ms; for (const tm of timers.splice(0)) { if (tm.at <= clock.t) tm.f(); else timers.push(tm); } };
  return { s, audio, clock, store, log, advance };
}
const frame = (o = {}) => ({ tick: 0, paused: false, units: [], contacts: [], munitions: [], ...o });


test('defaults are low: master 60 %, alerts 70 %, Standard profile, every domain on', () => {
  const { s } = engine();
  assert.deepEqual(s.SOUND_FAMILIES, ['alerts']);
  const p = s.prefs();
  assert.equal(p.master, 60);
  assert.equal(p.alerts.vol, 70);
  assert.equal(p.alerts.on, true);
  assert.equal(p.profile, 'standard');
  assert.equal(p.custom, false);
  for (const d of SOUND_DOMAINS) assert.deepEqual(p.domains[d], { on: true, vol: 100 });
});

test('the catalogue: 68 sounds in ten domains, 16 critical, 27 necessary, 25 wished, each with a fallback voice', () => {
  assert.equal(SOUND_EVENTS.length, 68);
  assert.equal(new Set(SOUND_EVENTS.map((e) => e[0])).size, 68);
  const n = { C: 0, N: 0, S: 0 };
  for (const [id, l, v] of SOUND_EVENTS) {
    n[l]++;
    assert.ok(SOUND_DOMAINS.includes(id.split('/')[0]), id);
    assert.ok(SOUND_VOICES[v], `${id}: ${v}`);
    assert.match(id, /^[a-z-]+\/[a-z0-9-]+$/);
  }
  assert.deepEqual(n, { C: 16, N: 27, S: 25 });
  assert.equal(SOUND_CATALOG.stop, undefined);   // the generic automatic stop sound is gone (P, 24/12/2026)
});

test('the catalogue matches the shipped files data/sons/<domain>/<event>.mp3', async () => {
  const fs = await import('node:fs');
  const root = new URL('../../../data/sons/', import.meta.url);
  for (const [id] of SOUND_EVENTS) assert.ok(fs.existsSync(new URL(`${id}.mp3`, root)), id);
  let files = 0;
  for (const d of fs.readdirSync(root)) files += fs.readdirSync(new URL(`${d}/`, root)).length;
  assert.equal(files, 68);
});

test('profiles: Sobre keeps the critical sounds, Standard adds the necessary ones, Complet all', () => {
  assert.equal(soundActive('air/avion-abattu', 'sobre', {}), true);
  assert.equal(soundActive('air/carburant', 'sobre', {}), false);
  assert.equal(soundActive('air/carburant', 'standard', {}), true);
  assert.equal(soundActive('air/decollage-chasseur', 'standard', {}), false);
  assert.equal(soundActive('air/decollage-chasseur', 'complet', {}), true);
  assert.equal(soundActive('air/decollage-chasseur', 'standard', { 'air/decollage-chasseur': true }), true);
  assert.equal(soundActive('nothing/here', 'complet', {}), false);
});

test('a sound chosen by hand makes the profile custom; a profile puts every sound back', () => {
  const { s, store, advance } = engine();
  assert.equal(s.play('air/decollage-chasseur'), 'off');
  s.setSoundOn('air/decollage-chasseur', true);
  assert.equal(s.prefs().custom, true);
  assert.equal(store.get('storm.sound.ev.air/decollage-chasseur'), '1');
  assert.equal(s.play('air/decollage-chasseur'), 'played');
  // Back to the profile's own choice: nothing kept.
  s.setSoundOn('air/decollage-chasseur', false);
  assert.equal(s.prefs().custom, false);
  s.setSoundOn('air/avion-abattu', false);
  assert.equal(s.play('air/avion-abattu'), 'off');
  s.setProfile('complet');
  assert.equal(s.prefs().custom, false);
  advance(5000);
  assert.equal(s.play('air/avion-abattu'), 'played');
  assert.equal(s.play('air/decollage-chasseur'), 'played');
});

test('a domain switched off is silent; the others still play', () => {
  const { s } = engine({ 'storm.sound.dom.mer.on': '0' });
  assert.equal(s.play('mer/navire-coule'), 'off');
  assert.equal(s.play('air/avion-abattu'), 'played');
  s.setDomainOn('mer', true);
  assert.equal(s.play('mer/navire-coule'), 'played');
});

test('no sound before the first gesture (no context), and never a throw', () => {
  const store = new Map();
  const s = createSound({ AudioContext: fakeAudio().Ctx, storage: { getItem: (k) => store.get(k) ?? null, setItem: () => {} }, now: () => 0, setTimeout: () => 0, clearTimeout: () => {} });
  assert.equal(s.play('missions/message'), 'off');   // wished: not in the Standard profile
  assert.equal(s.play('missions/mission-accomplie'), 'locked');
  assert.equal(s.unlock(), true);
  assert.equal(s.play('missions/mission-accomplie'), 'played');
});

test('limiter: a salvo gives the sound once, then once more a moment later at most', () => {
  const { s, advance, log } = engine();
  for (let i = 0; i < 20; i++) s.play('munitions/munition-approche');
  assert.equal(log.length, 1);
  advance(2000);
  assert.equal(log.length, 2);
});

test('high time compression keeps only the critical sounds', () => {
  const { s } = engine({ 'storm.sound.profile': 'complet' });
  s.setSpeed(120, false);
  assert.equal(s.play('air/raid-hostile'), 'fast');
  assert.equal(s.play('missions/message'), 'fast');
  assert.equal(s.play('sous-marin/torpille-detectee'), 'played');
});

test('switch off, volume 0 or master 0: nothing plays, nothing is kept', () => {
  for (const prefs of [{ 'storm.sound.alerts.on': '0' }, { 'storm.sound.alerts.vol': '0' }, { 'storm.sound.master': '0' }]) {
    const { s, log } = engine(prefs);
    assert.equal(s.play('munitions/munition-approche'), 'off');
    s.onFrame(frame({ tick: 1 }));
    assert.equal(s.state.snap, null);
    assert.equal(log.length, 0);
  }
});

const META = new Map([[1, { domain: 'Air', side: 0, sidc: 'SFAPMFF---' }], [2, { domain: 'Surface', side: 0 }], [3, { domain: 'Ground', side: 0 }], [4, { domain: 'Subsurface', side: 0 }]]);
const meta = (id) => META.get(id) || null;

test('munitions of the enemy: by kind and by the target the player knows; decoys silent', () => {
  assert.equal(soundMunition({ kind: 4 }, meta), 'sous-marin/torpille-detectee');
  assert.equal(soundMunition({ kind: 5 }, meta), null);
  assert.equal(soundMunition({ kind: 0, target: 1 }, meta), 'air/missile-en-approche');
  assert.equal(soundMunition({ kind: 0, target: 2 }, meta), 'mer/missile-antinavire');
  assert.equal(soundMunition({ kind: 1, target: 3 }, meta), 'terre/artillerie-entrante');
  assert.equal(soundMunition({ kind: 2, target: 3 }, meta), 'terre/artillerie-entrante');
  assert.equal(soundMunition({ kind: 0, target: 3 }, meta), 'munitions/munition-approche');
  assert.equal(soundMunition({ kind: 0, target: 99 }, meta), 'munitions/munition-approche');
  assert.equal(soundMunition({ kind: 0 }, meta), 'munitions/munition-approche');
});

test('take-offs: by the aircraft symbol; a drone is silent; leaving a deck is a catapult launch', () => {
  assert.equal(soundTakeoff('SFAPMFF---', false), 'air/decollage-chasseur');
  assert.equal(soundTakeoff('SFAPMHA---', false), 'air/decollage-helicoptere');
  assert.equal(soundTakeoff('SFAPMHS---', true), 'air/decollage-helicoptere');
  assert.equal(soundTakeoff('SFAPMFB---', false), 'air/decollage-porteur');
  assert.equal(soundTakeoff('SFAPMFC---', false), 'air/decollage-transport');
  assert.equal(soundTakeoff('SFAPMFK---', false), 'air/decollage-transport');
  assert.equal(soundTakeoff('SFAPMFQ---', false), null);
  assert.equal(soundTakeoff('SFAPMFF---', true), 'air/catapultage');
});

test('difference: contacts by domain, munitions, own losses by domain; enemy losses silent', () => {
  const u = (id, alive, o = {}) => ({ id, side: 0, alive, aboard: false, alt: 0, spd: 5, ...o });
  const prev = soundSnapshot(frame({ tick: 1, units: [u(1, true, { alt: 9000, spd: 250 }), u(2, true), u(3, true), u(9, true, { aboard: true }), { id: 50, side: 1, alive: true, alt: 0, spd: 0 }],
    contacts: [{ contact: 5, posture: null, domain: 1, alt: 5000 }] }));
  const evs = soundDiff(prev, frame({ tick: 2, units: [u(1, false, { alt: 9000, spd: 250 }), u(2, false), u(3, true), u(9, false, { aboard: true }), { id: 50, side: 1, alive: false, alt: 0, spd: 0 }],
    contacts: [{ contact: 5, posture: 'hostile', domain: 1, alt: 5000 }, { contact: 6, posture: null, domain: 4 }, { contact: 7, posture: 'hostile', domain: 2 },
      { contact: 8, posture: 'hostile', domain: 8 }, { contact: 9, posture: 'hostile', domain: 1, alt: 120 }, { contact: 10, posture: null, domain: 2 }],
    munitions: [{ id: 10, side: 1, kind: 0, target: 3 }, { id: 11, side: 1, kind: 4 }, { id: 12, side: 1, kind: 5 }, { id: 13, side: 0, kind: 0 }] }), meta);
  assert.deepEqual(evs.map((e) => e.id).sort(), ['air/avion-abattu', 'air/decollage-ennemi', 'air/raid-hostile', 'mer/contact-surface', 'mer/navire-coule',
    'munitions/munition-approche', 'sous-marin/contact-sonar', 'sous-marin/torpille-detectee', 'terre/contact-terrestre'].sort());
});

test('difference: a take-off of the player is heard once, from the ground it stood on', () => {
  let snap = null;
  const step = (tick, alt, spd, aboard = false) => {
    const f = frame({ tick, units: [{ id: 1, side: 0, alive: true, aboard, alt, spd }] });
    const evs = soundDiff(snap, f, meta); snap = soundSnapshot(f, snap); return evs.map((e) => e.id);
  };
  assert.deepEqual(step(1, 420, 0), []);       // parked on a base at 420 m
  assert.deepEqual(step(2, 420, 40), []);      // take-off roll
  assert.deepEqual(step(3, 440, 80), []);      // 20 m up
  assert.deepEqual(step(4, 470, 90), ['air/decollage-chasseur']);
  assert.deepEqual(step(5, 900, 150), []);     // climbing: once only
  assert.deepEqual(step(6, 9000, 250), []);
  // From a deck: a catapult launch.
  snap = null;
  assert.deepEqual(step(10, 20, 0, true), []);
  assert.deepEqual(step(11, 80, 70, false), ['air/catapultage']);
});

test('difference: nothing on the first picture, when time goes back, or when nothing changed', () => {
  const f = frame({ tick: 5, units: [{ id: 2, side: 1, alive: true }], contacts: [{ contact: 1, posture: 'hostile', domain: 1 }] });
  assert.deepEqual(soundDiff(null, f), []);
  assert.deepEqual(soundDiff(soundSnapshot(f), frame({ ...f, tick: 3 })), []);
  assert.deepEqual(soundDiff(soundSnapshot(f), { ...f, tick: 6 }), []);
});

test('onFrame plays the sounds of the difference; a silent picture forgets the previous one', () => {
  const { s, log } = engine();
  s.onFrame(frame({ tick: 1 }));
  s.onFrame(frame({ tick: 2, contacts: [{ contact: 3, posture: null, domain: 4 }] }));
  assert.deepEqual(log, ['sous-marin/contact-sonar']);
  s.onFrame(frame({ tick: 3 }), null, { silent: true });
  assert.equal(s.state.snap, null);
});

test('engine sounds: nothing from before the first ask, each event once, all again after a reset', () => {
  const { s, log, advance } = engine({ 'storm.sound.profile': 'complet' });
  assert.equal(s.engineSince(500), 500);
  s.onEngine([{ tick: 501, id: 'mer/mine-explosion' }, { tick: 400, id: 'mer/navire-coule' }]);
  assert.deepEqual(log, ['mer/mine-explosion']);
  assert.equal(s.engineSince(600), 501);
  advance(5000);
  s.onEngine([{ tick: 501, id: 'mer/mine-explosion' }, { tick: 650, id: 'espace/imagerie-recue' }]);
  assert.deepEqual(log, ['mer/mine-explosion', 'espace/imagerie-recue']);
  s.reset();
  assert.equal(s.engineSince(100), 100);
});

test('an order: only a refusal makes a sound', async () => {
  const { s, log } = engine({ 'storm.sound.profile': 'complet' });
  await s.order(Promise.resolve());
  await s.order(Promise.reject(new Error('no'))).catch(() => {});
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual(log, ['systeme/ordre-refuse']);
});

test('every sound plays with the fake audio: its file when decoded, else its fallback', async () => {
  const { s, advance, audio, log } = engine({ 'storm.sound.profile': 'complet' });
  // The result of an objective waits a moment for that of its mission: played, but not at once.
  for (const [id] of SOUND_EVENTS) { const r = s.play(id); assert.equal(r, id.startsWith('missions/objectif-') ? 'queued' : 'played', id); advance(5000); assert.equal(log.at(-1), id); advance(5000); }
  assert.ok(audio.made.osc > 68);
});

test('a recorded file is asked for, decoded and played in place of the synthesis', async () => {
  const store = new Map([['storm.sound.profile', 'complet']]);
  const audio = fakeAudio();
  audio.Ctx.prototype.decodeAudioData = function decode(b) { return Promise.resolve({ decoded: b }); };
  const asked = [];
  const s = createSound({ AudioContext: audio.Ctx, storage: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) }, now: () => 0,
    setTimeout: () => 0, clearTimeout: () => {}, loadSound: (id) => { asked.push(id); return Promise.resolve(new ArrayBuffer(4)); } });
  s.unlock();
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(asked.length, 68);   // every sound heard is decoded at once
  await new Promise((r) => setTimeout(r, 0));
  const before = audio.made.noise;
  assert.equal(s.play('air/avion-abattu'), 'played');
  assert.equal(audio.made.noise, before + 1);   // a buffer source, no oscillator
});

test('Listen plays one sound at once, whatever its switches', () => {
  const { s, log, advance } = engine({ 'storm.sound.dom.air.on': '0' });
  assert.equal(s.preview('air/decollage-chasseur'), 'played');
  advance(2000);
  assert.deepEqual(log, ['air/decollage-chasseur']);
  assert.equal(s.preview('nothing/here'), 'off');
});

test('background music: on by default at a discreet 15 %, its own switch and volume, under the master', () => {
  const { s } = engine();
  assert.deepEqual(s.prefs().ambience, { on: true, vol: 15 });
  s.setAmbienceVolume(30);
  s.setAmbienceOn(false);
  assert.deepEqual(s.prefs().ambience, { on: false, vol: 30 });
  // Without a file loader (panel windows, tests) nothing is loaded nor played.
  s.setAmbienceOn(true);
  s.unlock();
  assert.equal(s.ambienceState(), 'off');
});

test('every sound and domain has its words in French and English', async () => {
  const fs = await import('node:fs');
  for (const lang of ['fr', 'en']) {
    const txt = fs.readFileSync(new URL(`../../../data/i18n/${lang}.toml`, import.meta.url), 'utf8');
    for (const [id] of SOUND_EVENTS) assert.ok(txt.includes(`"snd.${id.replace('/', '.')}" = `), `${lang}: ${id}`);
    for (const d of SOUND_DOMAINS) assert.ok(txt.includes(`"snd.dom.${d}" = `), `${lang}: ${d}`);
  }
});

test('the spoken results never talk over each other: the mission first, then its objective', () => {
  const { s, log, advance } = engine();
  for (const id of ['missions/objectif-echoue', 'missions/mission-echouee', 'missions/evenement-scenario']) s.state.buf[id] = { duration: 2 };
  assert.equal(s.play('missions/objectif-echoue'), 'queued');
  advance(400);
  assert.equal(s.play('missions/mission-echouee'), 'played');
  assert.equal(s.play('missions/evenement-scenario'), 'queued');
  assert.deepEqual(log, ['missions/mission-echouee']);
  advance(1900); assert.equal(log.length, 1, 'the first one is still talking');
  advance(400); assert.deepEqual(log.slice(1), ['missions/objectif-echoue']);
  advance(1900); assert.equal(log.length, 2);
  advance(400); assert.deepEqual(log.slice(2), ['missions/evenement-scenario']);
});

test('an objective alone is told after a short moment; a danger does not wait for a message', () => {
  const { s, log, advance } = engine();
  s.state.buf['missions/objectif-atteint'] = { duration: 2 };
  s.play('missions/objectif-atteint');
  advance(1050); assert.deepEqual(log, ['missions/objectif-atteint']);
  assert.equal(s.play('munitions/munition-approche'), 'played');
  assert.equal(log.length, 2);
});

test('a waiting message is dropped when it is too old, turned off, or of another world', () => {
  const { s, log, advance } = engine();
  s.state.buf['missions/mission-accomplie'] = { duration: 20 };
  s.play('missions/mission-accomplie'); s.play('missions/evenement-scenario');
  advance(21000); assert.equal(log.length, 1, 'too old');
  s.play('missions/objectif-atteint'); s.setDomainOn('missions', false); advance(1100); assert.equal(log.length, 1, 'turned off');
  s.setDomainOn('missions', true); s.play('missions/objectif-echoue'); s.reset(); advance(1100); assert.equal(log.length, 1, 'another world');
});
