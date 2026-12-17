// STORM interface sounds (lot P21), run with `node --test test/sound.test.mjs` (npm test) in app/ui.
// The synthesis is checked with a fake AudioContext (nodes that record what is asked of them); what
// is heard is judged by ear in the application.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const { createSound, soundDiff, soundSnapshot, soundTension, soundPickHums, soundZoomGain, SOUND_CATALOG } = createRequire(import.meta.url)('../src/sound.js');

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
  const env = { AudioContext: audio.Ctx, storage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)) },
    now: () => clock.t, setTimeout: (f, ms) => { timers.push({ f, at: clock.t + ms }); return timers.length; }, clearTimeout: () => {}, log };
  const s = createSound(env);
  s.unlock();
  const advance = (ms) => { clock.t += ms; for (const tm of timers.splice(0)) { if (tm.at <= clock.t) tm.f(); else timers.push(tm); } };
  return { s, audio, clock, store, log, advance };
}
const frame = (o = {}) => ({ tick: 0, paused: false, units: [], contacts: [], munitions: [], ...o });

test('defaults are low and every family starts on', () => {
  const { s } = engine();
  const p = s.prefs();
  assert.equal(p.master, 60);
  assert.equal(p.ambience.vol, 30);
  assert.equal(p.ui.vol, 50);
  for (const f of s.SOUND_FAMILIES) assert.equal(p[f].on, true);
});

test('no sound before the first gesture (no context), and never a throw', () => {
  const store = new Map();
  const s = createSound({ AudioContext: fakeAudio().Ctx, storage: { getItem: (k) => store.get(k) ?? null, setItem: () => {} }, now: () => 0, setTimeout: () => 0, clearTimeout: () => {} });
  assert.equal(s.play('select'), 'locked');
  assert.equal(s.unlock(), true);
  assert.equal(s.play('select'), 'played');
});

test('limiter: beyond the per-second ceiling the calls are grouped into one burst', () => {
  const { s, clock, advance, log } = engine();
  const max = SOUND_CATALOG.contact.perSec;
  const results = [];
  for (let i = 0; i < max + 5; i++) { results.push(s.play('contact')); clock.t += SOUND_CATALOG.contact.gap + 1; }
  assert.deepEqual(results.slice(0, max), Array(max).fill('played'));
  assert.deepEqual(results.slice(max), Array(5).fill('grouped'));
  const before = log.length;
  advance(1200);
  assert.equal(log.length, before + 1, 'one grouped sound comes out, not five');
});

test('limiter: two calls closer than the minimum gap are grouped', () => {
  const { s, clock } = engine();
  assert.equal(s.play('select'), 'played');
  clock.t += 5;
  assert.equal(s.play('select'), 'grouped');
  clock.t += 500;
  assert.equal(s.play('select'), 'played');
});

test('high time compression lets only the important alerts through', () => {
  const { s } = engine();
  s.setSpeed(120, false);
  assert.equal(s.play('contact'), 'fast');       // priority 1
  assert.equal(s.play('select'), 'fast');
  assert.equal(s.play('launch_hostile'), 'played');   // priority 2
  assert.equal(s.play('loss_own'), 'played');
  s.setSpeed(40, false);
  assert.equal(s.play('impact'), 'fast');         // map sounds are cut from x30
  assert.equal(s.play('contact'), 'played');
});

test('the on/off switch and the volume stop a family; nothing is played or kept for it', () => {
  const { s, store, log } = engine();
  s.setOn('alerts', false);
  assert.equal(store.get('storm.sound.alerts.on'), '0');
  assert.equal(s.play('contact'), 'off');
  assert.equal(s.play('select'), 'played');   // the others go on
  s.setOn('alerts', true); s.setVolume('ui', 0);
  assert.equal(s.play('select'), 'off');
  assert.equal(s.play('contact'), 'played');
  s.setMaster(0);
  assert.equal(s.play('contact'), 'off');
  assert.equal(s.anyEnabled(), false);
  assert.ok(log.length >= 2);
});

test('preferences are read from storm.sound.* and follow a reload', () => {
  const { s, store } = engine({ 'storm.sound.master': '25', 'storm.sound.map.on': '0', 'storm.sound.ambience.vol': '80' });
  assert.equal(s.prefs().master, 25);
  assert.equal(s.enabled('map'), false);
  assert.equal(s.prefs().ambience.vol, 80);
  store.set('storm.sound.map.on', '1');
  s.reload();
  assert.equal(s.enabled('map'), true);
});

test('with every family off, a picture of the world costs nothing: no snapshot, no node', () => {
  const { s, audio } = engine({ 'storm.sound.master': '0' });
  const gains = audio.made.gains;
  s.onFrame(frame({ tick: 10, contacts: [{ contact: 1, posture: 'hostile' }] }));
  assert.equal(s.state.snap, null);
  assert.equal(audio.made.gains, gains);
  assert.equal(audio.made.osc, 0);
});

test('difference of two pictures: new contact, hostile contact, munition leaving, detected, gone', () => {
  const a = soundSnapshot(frame({ tick: 100, units: [{ id: 1, side: 0, alive: true, lat: 0, lon: 0 }, { id: 2, side: 1, alive: true, lat: 0, lon: 0 }],
    contacts: [{ contact: 7, posture: null, lat: 1, lon: 1 }], munitions: [{ id: 50, side: 0, lat: 2, lon: 2 }] }));
  const b = frame({ tick: 200, units: [{ id: 1, side: 0, alive: false, lat: 0, lon: 0 }, { id: 2, side: 1, alive: false, lat: 3, lon: 3 }],
    contacts: [{ contact: 7, posture: 'hostile', lat: 1, lon: 1 }, { contact: 8, posture: null, lat: 4, lon: 4 }],
    munitions: [{ id: 60, side: 0, lat: 5, lon: 5 }, { id: 61, side: 1, lat: 6, lon: 6 }] });
  const types = soundDiff(a, b).map((e) => e.type).sort();
  assert.deepEqual(types, ['contact', 'contact_hostile', 'impact', 'kill_enemy', 'launch_hostile', 'launch_own', 'loss_own']);
  const imp = soundDiff(a, b).find((e) => e.type === 'impact');
  assert.deepEqual([imp.lat, imp.lon, imp.own], [2, 2, true]);
});

test('difference: nothing on the first picture, nothing when time goes back, nothing when nothing changed', () => {
  const f = frame({ tick: 500, contacts: [{ contact: 1, posture: null }], munitions: [{ id: 9, side: 1, lat: 0, lon: 0 }] });
  assert.deepEqual(soundDiff(null, f), []);
  assert.deepEqual(soundDiff(soundSnapshot(f), f), []);
  const old = frame({ tick: 100 });
  assert.deepEqual(soundDiff(soundSnapshot(f), old), []);   // loaded save: the comparison starts again
});

test('a unit that was already dead, or a contact already known, makes no sound', () => {
  const a = soundSnapshot(frame({ tick: 1, units: [{ id: 1, side: 0, alive: false }], contacts: [{ contact: 3, posture: 'hostile' }] }));
  const b = frame({ tick: 2, units: [{ id: 1, side: 0, alive: false }], contacts: [{ contact: 3, posture: 'hostile' }] });
  assert.deepEqual(soundDiff(a, b), []);
});

test('onFrame plays the events of the difference, once, and only visible impacts', () => {
  const { s, log, clock } = engine();
  const view = { w: 1000, h: 600, zoom: 8, project: (lon) => ({ x: lon * 100, y: 300 }) };
  s.onFrame(frame({ tick: 1, munitions: [{ id: 1, side: 0, lat: 0, lon: 5 }, { id: 2, side: 0, lat: 0, lon: 50 }] }), view);
  assert.deepEqual(log, []);
  clock.t += 2000;
  s.onFrame(frame({ tick: 2, contacts: [{ contact: 4, posture: 'hostile', lat: 0, lon: 5 }] }), view);
  // contact_hostile, then the impact of munition 1 (x=500, visible) but not of munition 2 (x=5000, off screen)
  assert.deepEqual(log, ['contact_hostile', 'impact']);
  clock.t += 2000;
  s.onFrame(frame({ tick: 3, contacts: [{ contact: 4, posture: 'hostile', lat: 0, lon: 5 }] }), view);
  assert.deepEqual(log, ['contact_hostile', 'impact']);
});

test('replay and camera pictures: a silent picture plays nothing and forgets the previous one', () => {
  const { s, log } = engine();
  s.onFrame(frame({ tick: 1 }), null);
  s.onFrame(frame({ tick: 2, contacts: [{ contact: 1, posture: null }] }), null, { silent: true });
  assert.deepEqual(log, []);
  assert.equal(s.state.snap, null);
});

test('an order: accepted and refused answers have their own sounds', async () => {
  const { s, log, clock } = engine();
  await s.order(Promise.resolve({}));
  clock.t += 500;
  await s.order(Promise.reject(new Error('refused')).catch((e) => { throw e; })).catch(() => {});
  assert.deepEqual(log, ['order_ok', 'order_refused']);
});

test('humming: the nearest eight, no submarines, silent in a wide view, in pause and at high speed', () => {
  assert.equal(soundZoomGain(3), 0);
  assert.equal(soundZoomGain(10), 1);
  const cands = Array.from({ length: 12 }, (_, i) => ({ id: i + 1, dom: i === 0 ? 'Subsurface' : 'Air', near: 1 - i / 20, pan: 0 }));
  const picked = soundPickHums(cands);
  assert.equal(picked.length, 8);
  assert.ok(!picked.some((c) => c.dom === 'Subsurface'));
  assert.equal(picked[0].id, 2);

  const { s, clock } = engine();
  const view = { zoom: 9, candidates: () => cands };
  s.onFrame(frame({ tick: 1 }), view);
  assert.equal(s.state.hums.size, 8);
  clock.t += 1000; s.onFrame(frame({ tick: 2, paused: true }), view);
  assert.equal(s.state.hums.size, 0, 'paused: no humming');
  clock.t += 1000; s.onFrame(frame({ tick: 3, achieved: 600 }), view);
  assert.equal(s.state.hums.size, 0, 'fast time: no humming');
  clock.t += 1000; s.onFrame(frame({ tick: 4, achieved: 1 }), { zoom: 3, candidates: () => cands });
  assert.equal(s.state.hums.size, 0, 'wide view: no humming');
});

test('ambience follows the tension and stops in pause', () => {
  const calm = frame({ tick: 1 });
  const hot = frame({ tick: 2, munitions: Array.from({ length: 6 }, (_, i) => ({ id: i })), contacts: [{ contact: 1, posture: 'hostile' }, { contact: 2, posture: 'hostile' }] });
  assert.equal(soundTension(calm), 0);
  assert.ok(soundTension(hot) > 0.5 && soundTension(hot) <= 1);
  assert.equal(soundTension(frame({ munitions: Array.from({ length: 99 }, (_, i) => ({ id: i })) })), 1);
  const { s, clock } = engine();
  s.onFrame(calm, null);
  assert.ok(s.state.amb);
  clock.t += 1000; s.onFrame(frame({ tick: 3, paused: true }), null);
  assert.equal(s.state.amb, null);
  s.setOn('ambience', false);
  s.onFrame(calm, null);
  assert.equal(s.state.amb, null);
});

test('every sound of the catalogue plays with the fake audio', () => {
  const { s, clock } = engine();
  for (const name of Object.keys(SOUND_CATALOG)) { clock.t += 5000; assert.equal(s.play(name, { level: 1 }), 'played', name); }
});
