// STORM sound alerts (lot P21, sober version), run with `node --test test/sound.test.mjs` (npm test) in app/ui.
// The synthesis is checked with a fake AudioContext (nodes that record what is asked of them); what
// is heard is judged by ear in the application.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const { createSound, soundDiff, soundSnapshot, SOUND_CATALOG } = createRequire(import.meta.url)('../src/sound.js');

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

test('defaults are low: master 60 %, alerts 70 %, one family only', () => {
  const { s } = engine();
  assert.deepEqual(s.SOUND_FAMILIES, ['alerts']);
  const p = s.prefs();
  assert.equal(p.master, 60);
  assert.equal(p.alerts.vol, 70);
  assert.equal(p.alerts.on, true);
});

test('only the eight alerts exist: no map, ambience or interface sounds', () => {
  assert.deepEqual(Object.keys(SOUND_CATALOG).sort(), ['contact_hostile', 'end', 'loss_own', 'message', 'order_refused', 'sonar', 'stop', 'threat']);
  const { s } = engine();
  for (const gone of ['select', 'window_open', 'speed', 'pause', 'click', 'impact', 'blip', 'launch_own', 'kill_enemy', 'contact']) assert.equal(s.play(gone), 'off');
});

test('no sound before the first gesture (no context), and never a throw', () => {
  const store = new Map();
  const s = createSound({ AudioContext: fakeAudio().Ctx, storage: { getItem: (k) => store.get(k) ?? null, setItem: () => {} }, now: () => 0, setTimeout: () => 0, clearTimeout: () => {} });
  assert.equal(s.play('message'), 'locked');
  assert.equal(s.unlock(), true);
  assert.equal(s.play('message'), 'played');
});

test('limiter: a salvo gives the alert once, then once more a moment later at most', () => {
  const { s, advance, log } = engine();
  for (let i = 0; i < 20; i++) s.play('threat');
  assert.equal(log.filter((n) => n === 'threat').length, 1);
  advance(2000);
  assert.equal(log.filter((n) => n === 'threat').length, 2);
});

test('high time compression keeps only the important alerts', () => {
  const { s } = engine();
  s.setSpeed(120, false);
  assert.equal(s.play('contact_hostile'), 'fast');
  assert.equal(s.play('message'), 'fast');
  assert.equal(s.play('threat'), 'played');
  assert.equal(s.play('sonar'), 'played');
});

test('switch off, volume 0 or master 0: nothing plays, nothing is kept', () => {
  for (const prefs of [{ 'storm.sound.alerts.on': '0' }, { 'storm.sound.alerts.vol': '0' }, { 'storm.sound.master': '0' }]) {
    const { s, log } = engine(prefs);
    assert.equal(s.play('threat'), 'off');
    s.onFrame(frame({ tick: 1 }));
    assert.equal(s.state.snap, null);
    assert.equal(log.length, 0);
  }
});

test('difference: sonar for a new underwater contact, hostile contact, enemy munition, torpedo apart, decoys ignored', () => {
  const prev = soundSnapshot(frame({ tick: 1, units: [{ id: 1, side: 0, alive: true }], contacts: [{ contact: 5, posture: null, domain: 1 }] }));
  const evs = soundDiff(prev, frame({ tick: 2, units: [{ id: 1, side: 0, alive: false }],
    contacts: [{ contact: 5, posture: 'hostile', domain: 1 }, { contact: 6, posture: null, domain: 4 }, { contact: 7, posture: 'hostile', domain: 2 }],
    munitions: [{ id: 10, side: 1, kind: 0 }, { id: 11, side: 1, kind: 4 }, { id: 12, side: 1, kind: 5 }, { id: 13, side: 0, kind: 0 }] }));
  const types = evs.map((e) => e.type + (e.torpedo ? '+t' : ''));
  assert.deepEqual(types.sort(), ['contact_hostile', 'contact_hostile', 'loss_own', 'sonar', 'threat', 'threat+t'].sort());
});

test('difference: nothing on the first picture, when time goes back, or when nothing changed; enemy losses are silent', () => {
  const f = frame({ tick: 5, units: [{ id: 2, side: 1, alive: true }], contacts: [{ contact: 1, posture: 'hostile', domain: 1 }] });
  assert.deepEqual(soundDiff(null, f), []);
  assert.deepEqual(soundDiff(soundSnapshot(f), frame({ ...f, tick: 3 })), []);
  assert.deepEqual(soundDiff(soundSnapshot(f), { ...f, tick: 6 }), []);
  assert.deepEqual(soundDiff(soundSnapshot(f), frame({ tick: 6, units: [{ id: 2, side: 1, alive: false }], contacts: f.contacts })), []);
});

test('onFrame plays the alerts of the difference; a silent picture forgets the previous one', () => {
  const { s, log } = engine();
  s.onFrame(frame({ tick: 1 }));
  s.onFrame(frame({ tick: 2, contacts: [{ contact: 3, posture: null, domain: 4 }] }));
  assert.deepEqual(log, ['sonar']);
  s.onFrame(frame({ tick: 3 }), null, { silent: true });
  assert.equal(s.state.snap, null);
});

test('an order: only a refusal makes a sound', async () => {
  const { s, log } = engine();
  await s.order(Promise.resolve());
  await s.order(Promise.reject(new Error('no'))).catch(() => {});
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual(log, ['order_refused']);
});

test('every alert of the catalogue plays with the fake audio', () => {
  const { s, advance } = engine();
  for (const name of Object.keys(SOUND_CATALOG)) { assert.equal(s.play(name, { torpedo: true }), 'played'); advance(5000); }
});

test('each alert has its own switch (storm.sound.<name>.on), on by default', () => {
  const { s } = engine({ 'storm.sound.sonar.on': '0' });
  assert.equal(s.prefs().sounds.sonar, false);
  assert.equal(s.prefs().sounds.threat, true);
  assert.equal(s.play('sonar'), 'off');
  assert.equal(s.play('threat'), 'played');
  s.setSoundOn('sonar', true);
  assert.equal(s.play('sonar'), 'played');
});

test('Listen plays one alert at once; the threat plays the missile then the torpedo', () => {
  const { s, log, advance } = engine();
  assert.equal(s.preview('stop'), 'played');
  s.preview('threat');
  advance(1000);
  assert.deepEqual(log, ['stop', 'threat', 'threat']);
  assert.deepEqual(s.SOUND_ORDER.length, 8);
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
