// STORM Editor — headless tests of the interface (lot P18.1, P18.2), run with `node --test tests/editor-ui.test.mjs`
// (npm test). The rendering itself is only seen in the application; here the scripts are loaded
// in order in a bare context (no DOM), the plain functions are checked, and every component is
// expanded once with stub hooks so that each htm template is parsed and its code runs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import vm from 'node:vm';

const here = new URL('..', import.meta.url).pathname;
const UI = `${here}../ui/src/`;
const htm = createRequire(import.meta.url)(`${here}../ui/node_modules/htm/dist/htm.js`);

/** A context with the page's globals: `t` returns the key, Tauri answers empty lists. */
function page(seeds = []) {
  const h = (type, props, ...children) => ({ type, props: { ...(props || {}), children } });
  const calls = [];
  const queue = [...seeds];
  const stubStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
  const ctx = {
    console, structuredClone, Promise, setTimeout: () => 0, clearTimeout: () => {}, Map, Set, JSON, Math, Date, Number, String, Object, Array, RegExp, Error,
    localStorage: stubStorage, sessionStorage: stubStorage, location: { href: 'http://x/index.html', search: '' }, URLSearchParams,
    document: { addEventListener: () => {}, getElementById: () => ({}), querySelectorAll: () => [], documentElement: {} },
    calls, navigator: { language: 'en-GB', languages: ['en-GB'] }, performance: { now: () => 0 },
  };
  ctx.window = ctx;
  ctx.addEventListener = () => {};
  ctx.removeEventListener = () => {};
  ctx.STORM_TAURI = { core: { invoke: (cmd, args) => { calls.push([cmd, args]); return Promise.resolve(cmd === 'editor_status' ? { ready: true } : cmd === 'loadout_templates' ? { list: [], path: '' } : []); }, convertFileSrc: (f) => f },
    event: { listen: () => Promise.resolve(() => {}), emit: () => Promise.resolve() } };
  ctx.htmPreact = { html: htm.bind(h), render: () => {}, useState: (v) => [queue.length ? queue.shift() : (typeof v === 'function' ? v() : v), () => {}], useEffect: () => {}, useRef: () => ({ current: null }) };
  ctx.STORM_THEMES = { THEMES: {}, DEFAULT_THEME: 'x' };
  vm.createContext(ctx);
  const load = (f) => vm.runInContext(readFileSync(f, 'utf8'), ctx, { filename: f });
  for (const f of ['i18n.js', 'photos.js', 'components.js', 'edcat.js', 'edoob.js', 'edcheck.js', 'edwizard.js']) load(UI + f);
  load(UI + 'mapsearch.js');
  for (const f of ['edlogic.js', 'edmission.js', 'edframe.js', 'edevents.js', 'edroute.js', 'edactions.js', 'edmenu.js', 'edmap.js', 'edhelp.js', 'editor.js']) load(`${here}src/${f}`);
  return ctx;
}

/** Expands a component tree: function components are called (stub hooks), templates parsed. */
function expand(v, depth = 0) {
  if (v == null || typeof v !== 'object' || depth > 40) return 0;
  if (Array.isArray(v)) return v.reduce((a, x) => a + expand(x, depth), 0);
  let n = 1;
  if (typeof v.type === 'function') n += expand(v.type(v.props || {}), depth + 1);
  for (const c of (v.props && v.props.children) || []) n += expand(c, depth + 1);
  return n;
}

const scenario = () => ({
  scenario: { name: 'Test', description: '', start: '2027-06-15T06:00:00Z', seed: 1 },
  weather: { wind_from: 270, wind_kt: 10 },
  base: [{ name: 'Gotland', lat: 57.66, lon: 18.35 }, { name: 'Kaliningrad', lat: 54.89, lon: 20.59 }],
  unit: [{ name: 'Visby', platform: 'dbs:surface:visby', side: 'blue', count: 1, lat: 57.0, lon: 18.0, nation: 'SE' },
    { name: 'Su-27', platform: 'dbs:aircraft:su-27', side: 'red', count: 2, base: 'Kaliningrad', lat: 54.89, lon: 20.59, delay_min: 30 }],
  formation: [{ name: '1st tank coy', formation: 'dbs:formation:ru-t-72b3-company', side: 'red', lat: 54.2, lon: 22.9, heading: 180 }],
  mission: [{ side: 'red', name: 'CAP-1', kind: 'patrouille-aerienne', zone: { lat: 55.5, lon: 19.5, radius_km: 30 }, units: ['Su-27 1'] }],
});

test('unit dropped from the catalogue: side from its country, nearest base, unique name', () => {
  const c = page();
  const d = scenario();
  const pnat = (k) => ({ 'dbs:aircraft:su-27': ['RU'] }[k] || null);
  const u = c.xeNewUnit(d, { platform: 'dbs:aircraft:gripen-c', name: 'Gripen C', nations: ['SE'] }, 57.5, 18.0, 'auto', pnat, 0);
  assert.equal(u.side, 'blue');
  assert.equal(u.base, 'Gotland');
  assert.deepEqual([u.lat, u.lon], [57.66, 18.35]);
  const r = c.xeNewUnit(d, { platform: 'dbs:aircraft:su-27', name: 'Su-27', nations: ['RU'] }, 54.0, 21.0, 'auto', pnat, 15);
  assert.equal(r.side, 'red');
  assert.equal(r.name, 'Su-27 2');
  assert.equal(r.delay_min, 15);
  // A country of no side yet: red for the usual adversaries, else blue; a side given wins.
  assert.equal(c.xeSideFor(['BY'], { unit: [] }, () => null), 'red');
  assert.equal(c.xeSideFor(['PL'], { unit: [] }, () => null), 'blue');
  assert.equal(c.xeNewUnit(d, { platform: 'dbs:surface:x', name: 'X', nations: ['RU'] }, 60, 30, 'blue', pnat, 0).side, 'blue');
  // A ship is never given a base; an aircraft far from any base starts where it was dropped.
  assert.equal(c.xeNewUnit(d, { platform: 'dbs:surface:x', name: 'X' }, 57.6, 18.3, 'blue', pnat, 0).base, undefined);
  const far = c.xeNewUnit(d, { platform: 'dbs:aircraft:x', name: 'Y' }, 70.0, 30.0, 'blue', pnat, 0);
  assert.equal(far.base, undefined);
  assert.equal(far.lat, 70);
  assert.deepEqual([...c.xeCountries(d, pnat)], ['RU', 'SE']);
});

test('timeline minute, loadout mass, template applied, checks pill', () => {
  const c = page();
  const d = scenario();
  assert.equal(c.xeTimelineMinute(d, 0), 0);
  const m = c.xeTimelineMinute(d, (150 + (600 - 150 - 26) / 2) / 600);
  assert.ok(m > 0 && m % 5 === 0, String(m));
  const mass = c.xeLoadoutMass([{ weapon: 'a', count: 4 }, { weapon: 'b', count: 2 }, { weapon: 'c', count: 0 }], [{ key: 'a', mass_kg: 112 }, { key: 'b' }]);
  assert.equal(mass.kg, 448);
  assert.deepEqual([...mass.unknown], ['b']);
  const u = { name: 'R', loadout: 'cap', stores: null };
  c.xeApplyTemplate(u, { stores: [{ weapon: 'a', count: 4 }, { weapon: 'b', count: 0 }] });
  assert.equal(u.loadout, undefined);
  assert.deepEqual(JSON.parse(JSON.stringify(u.stores)), [{ weapon: 'a', count: 4 }]);
  assert.equal(c.xeCheckState([], { ok: true, warnings: [], homeless: [] }), 'ok');
  assert.equal(c.xeCheckState([{ sev: 'warn' }], { ok: true }), 'warn');
  assert.equal(c.xeCheckState([], { ok: false }), 'err');
});

test('catalogue drag data goes through the drop unchanged', () => {
  const c = page();
  const store = {};
  const ev = { dataTransfer: { setData: (k, v) => { store[k] = v; }, getData: (k) => store[k] || '' } };
  c.edCatDragStart(ev, { platform: 'dbs:aircraft:rafale-m', name: 'Rafale M', hull: false, nations: ['FR'] });
  assert.equal(ev.dataTransfer.effectAllowed, 'copy');
  assert.deepEqual(JSON.parse(JSON.stringify(c.edCatDropped(ev))), { platform: 'dbs:aircraft:rafale-m', name: 'Rafale M', hull: false, nations: ['FR'] });
  assert.equal(c.edCatDropped({ dataTransfer: { getData: () => '' } }), null);
  const fc = c.xeFeatures(scenario(), { kind: 'unit', i: 1 }, []);
  const units = fc.features.filter((f) => f.properties.k === 'unit' && f.properties.kind === 'unit');
  assert.equal(units.length, 2);
  const fmn = fc.features.filter((f) => f.properties.kind === 'formation');
  assert.equal(fmn.length, 1);
  assert.equal(fmn[0].properties.sel, 0);
  assert.equal(units[1].properties.sel, 1);
  assert.ok(units[1].properties.t.includes('×2') && units[1].properties.t.includes('+30 min'));
  assert.equal(fc.features.filter((f) => f.properties.k === 'zone').length, 1);
});

test('every panel of the window renders its templates', () => {
  const c = page();
  const d = scenario();
  const change = (fn) => fn(structuredClone(d));
  const tpl = { list: [{ name: 'CAP', platform: 'dbs:aircraft:su-27', stores: [{ weapon: 'a', count: 2 }] }], path: '/x', save: () => {} };
  const parts = [
    c.htmPreact.html`<${c.FramePanel} d=${d} change=${change} side=${{ notes: 'n' }} setSide=${() => {}} wizard=${() => {}} />`,
    c.htmPreact.html`<${c.OobPanel} d=${d} sel=${{ kind: 'unit', i: 0 }} select=${() => {}} change=${change} />`,
    c.htmPreact.html`<${c.MissionsPanel} d=${d} sel=${null} select=${() => {}} lay=${() => {}} newSide="blue" setNewSide=${() => {}} />`,
    c.htmPreact.html`<${c.EventsPanel} d=${{ ...d, event: [{ name: 'E', trigger: { type: 'zone_entered', side: 'red', zone: { lat: 55, lon: 19, radius_km: 30 } }, reinforce: ['Visby'] }] }} change=${change} sel=${{ kind: 'event', i: 0 }} select=${() => {}} at=${() => ({ lat: 55, lng: 19 })} />`,
    c.htmPreact.html`<${c.UnitInspector} d=${d} i=${1} change=${change} remove=${() => {}} tpl=${tpl} />`,
    c.htmPreact.html`<${c.MissionInspector} d=${d} i=${0} change=${change} side=${{}} setSide=${() => {}} select=${() => {}} />`,
    c.htmPreact.html`<${c.FormationInspector} d=${d} i=${0} change=${change} remove=${() => {}} />`,
    c.htmPreact.html`<${c.BaseInspector} d=${{ ...d, base: [{ ...d.base[0], stock: [{ weapon: 'dbs:munition:aim-120c', count: 12 }], fuel_kg: 50000 }] }} i=${0} change=${change} remove=${() => {}} />`,
    c.htmPreact.html`<${c.BaseCatalogue} placing=${null} onPlace=${() => {}} />`,
    c.htmPreact.html`<${c.RouteInspector} d=${{ ...d, route: [{ name: 'R1', points: [[55, 18], [55.5, 18.5], [56, 18]] }], unit: [{ ...d.unit[0], patrol: 'R1', speed_kt: 20 }, d.unit[1]] }} i=${0} change=${change} select=${() => {}} remove=${() => {}} />`,
    c.htmPreact.html`<${c.MissionsPanel} d=${{ ...d, route: [{ name: 'R1', points: [[55, 18], [56, 18]] }] }} sel=${{ kind: 'route', i: 0 }} select=${() => {}} lay=${() => {}} newSide="blue" setNewSide=${() => {}} draw=${() => {}} />`,
    c.htmPreact.html`<${c.EdCatalogue} onPlace=${() => {}} placeSide="auto" setPlaceSide=${() => {}} series=${false} setSeries=${() => {}} placing=${null} drag=${true} shortcuts=${['SE', 'RU']} sides=${true} />`,
  ];
  for (const p of parts) assert.ok(expand(p) > 3);
});

test('the whole window renders with a scenario', () => {
  // The first hooks of App: status, then the document; the others take their defaults.
  const c = page([{ ready: true, platforms: 10 }, { id: '', file: 'test.toml', data: scenario() }]);
  const n = expand(c.htmPreact.html`<${c.App} />`);
  assert.ok(n > 50, String(n));
});

test('air base dropped on the map: named after the nearest place, renamed and deleted with its references', () => {
  const c = page();
  const d = scenario();
  assert.deepEqual(JSON.parse(JSON.stringify(c.xeNewBase(d, 54.03612, 19.0381, 'Malbork'))), { name: 'Malbork', lat: 54.0361, lon: 19.0381, elevation_m: 0 });
  assert.equal(c.xeNewBase(d, 56, 16, null).name, 'Base 3');
  assert.equal(c.xeNewBase(d, 57.6, 18.3, 'Gotland').name, 'Gotland 2');
  const x = structuredClone(d);
  x.mission.push({ side: 'red', name: 'Supply', kind: 'resupply', from: 'Kaliningrad', to: 'Gotland' });
  c.xeRenameBase(x, 1, 'Chkalovsk');
  assert.equal(x.unit[1].base, 'Chkalovsk');
  assert.equal(x.mission[1].from, 'Chkalovsk');
  c.xeRenameBase(x, 1, 'Gotland');            // a name already taken is refused
  assert.equal(x.base[1].name, 'Chkalovsk');
  c.xeDeleteBase(x, 1);
  assert.equal(x.base.length, 1);
  assert.equal(x.unit[1].base, undefined);
  // An aircraft dropped near the new base takes it as home base.
  const y = structuredClone(d);
  y.base.push(c.xeNewBase(y, 54.04, 19.04, 'Malbork'));
  assert.equal(c.xeNewUnit(y, { platform: 'dbs:aircraft:f-16c', name: 'F-16C', nations: ['PL'] }, 54.1, 19.1, 'blue', () => null, 0).base, 'Malbork');
});

/** Labels of a menu (separators left out), sub-menus as "Label ▸ a | b". */
const labels = (items) => items.filter((it) => it !== '-').map((it) => (it.sub ? `${it.label} ▸ ${it.sub.filter((s) => s !== '-').map((s) => s.label).join(' | ')}` : it.label));
const find = (items, start) => items.find((it) => it !== '-' && it.label.startsWith(start));

test('right-click menus: the actions of each kind of unit, and their effect through change', () => {
  const c = page();
  const d = scenario();
  d.unit.push({ name: 'Radar', platform: 'dbs:facility:radar-site', side: 'blue', count: 1, lat: 55, lon: 18 });
  d.unit.push({ name: 'Gripen', platform: 'dbs:aircraft:gripen-c', side: 'blue', count: 1, lat: 57.66, lon: 18.35, base: 'Gotland' });
  d.mission.push({ side: 'blue', name: 'CAP-B', kind: 'cap', zone: { lat: 56, lon: 18, radius_km: 20 }, units: [] },
    { side: 'blue', name: 'Patrol-S', kind: 'patrouille-navale', zone: { lat: 56, lon: 18, radius_km: 20 }, units: [] });
  d.route = [{ name: 'North', points: [[57, 18], [58, 19]] }];
  let x = structuredClone(d);
  const ops = { change: (fn) => fn(x), select: () => {}, centre: () => {}, ask: () => 'Renamed', copy: () => {}, tpl: { list: [{ name: 'AA', platform: 'dbs:aircraft:gripen-c', stores: [{ weapon: 'a', count: 2 }] }] },
    published: [{ key: 'cap', name: 'CAP' }] };
  const ship = labels(c.xeUnitActions(d, 0, ops));
  assert.ok(ship.includes('Edit') && ship.includes('Delete') && ship.includes('Duplicate') && ship.includes('Copy') && ship.includes('Centre map here'));
  assert.ok(!ship.some((l) => l.startsWith('Home base') || l.startsWith('Loadout') || l.startsWith('Embark')), ship.join('\n'));
  assert.ok(ship.some((l) => l === 'Assign to mission ▸ Patrol-S (patrouille-navale)'), ship.join('\n'));
  const air = labels(c.xeUnitActions(d, 3, ops));
  assert.ok(air.some((l) => l.startsWith('Home base ▸ ○ None (airborne) | ● Gotland · 0 km | ○ Kaliningrad')), air.join('\n'));
  assert.ok(air.some((l) => l === 'Embark on ship ▸ ○ Visby'));
  assert.ok(air.some((l) => l === 'Loadout ▸ ● Base default | ○ CAP | ★ AA'));
  assert.ok(air.some((l) => l === 'Assign to mission ▸ CAP-B (cap)'));
  assert.ok(air.some((l) => l === 'Route / patrol ▸ ○ Follow North once | ○ Patrol North (loop)'));
  const fixed = labels(c.xeUnitActions(d, 2, ops));
  assert.ok(!fixed.some((l) => l.startsWith('Assign') || l.startsWith('Route')), fixed.join('\n'));
  // Effects.
  find(find(c.xeUnitActions(d, 3, ops), 'Assign to mission').sub, 'CAP-B').run();
  assert.deepEqual([...x.mission[1].units], ['Gripen']);
  find(find(c.xeUnitActions(x, 3, ops), 'Remove from mission').sub, 'CAP-B').run();
  assert.equal(x.mission[1].units.length, 0);
  find(find(c.xeUnitActions(x, 3, ops), 'Embark on ship').sub, '○ Visby').run();
  assert.equal(x.unit[3].ship, 'Visby');
  assert.equal(x.unit[3].base, undefined);
  find(find(c.xeUnitActions(x, 1, ops), 'Side').sub, '○ Blue').run();
  assert.equal(x.unit[1].side, 'blue');
  find(c.xeUnitActions(x, 1, ops), 'Rename').run();
  assert.equal(x.unit[1].name, 'Renamed');
  assert.deepEqual([...x.mission[0].units], ['Renamed 1'], 'the missions follow the new name');
  find(c.xeUnitActions(x, 0, ops), 'Duplicate').run();
  assert.equal(x.unit[1].name, 'Visby 2');
  find(c.xeUnitActions(x, 1, ops), 'Delete').run();
  assert.equal(x.unit.length, 4);
  // Formation, base, mission zone, empty point.
  x = structuredClone(d);
  assert.ok(labels(c.xeFormationActions(d, 0, ops)).includes('Delete'));
  assert.ok(labels(c.xeBaseActions(d, 1, ops)).includes('Aircraft based here: 1'));
  find(c.xeBaseActions(x, 1, ops), 'Rename').run();
  assert.equal(x.unit[1].base, 'Renamed');
  assert.ok(labels(c.xeMissionActions(d, 0, ops)).some((l) => l.startsWith('Kind ▸')));
  const at = [];
  const empty = c.xeMapActions(x, 55, 18, { ...ops, side: 'red', addBaseAt: (a, b) => at.push(['base', a, b]), addPlatformAt: (a, b) => at.push(['platform', a, b]), clip: { name: 'Visby', platform: 'dbs:surface:visby', side: 'blue', base: 'x' } });
  assert.deepEqual([...labels(empty).map((l) => l.split(' ▸')[0])], ['Add platform here…', 'Add air base here', 'Draw route from here', 'New red mission here', 'Paste « Visby » here', 'Centre map here']);
  find(empty, 'Add air base').run();
  find(empty, 'Add platform').run();
  assert.deepEqual(at, [['base', 55, 18], ['platform', 55, 18]]);
  find(find(empty, 'New red mission').sub, 'Strike').run();
  assert.deepEqual(JSON.parse(JSON.stringify(x.mission.at(-1))), { side: 'red', name: 'Strike', kind: 'strike', zone: { lat: 55, lon: 18, radius_km: 20 }, units: [] });
  find(empty, 'Paste').run();
  assert.equal(x.unit.at(-1).name, 'Visby 2');
  assert.equal(x.unit.at(-1).base, undefined);
  assert.equal(c.xeMissionFits('asw', 'subsurface'), true);
  assert.equal(c.xeMissionFits('cap', 'surface'), false);
  assert.equal(c.xeMissionFits('recon', 'ground'), true);
});

test('P18.2 order-of-battle tree: bases, carriers, drops on a side, a base, a ship, before a unit', () => {
  const c = page();
  const d = scenario();
  d.unit.push({ name: 'Gripen', platform: 'dbs:aircraft:gripen-c', side: 'blue', count: 1, base: 'Gotland', lat: 57.66, lon: 18.35 },
    { name: 'Hamina', platform: 'dbs:surface:hamina', side: 'blue', count: 1, lat: 59, lon: 20 });
  const blue = JSON.parse(JSON.stringify(c.xeOobTree(d, 0)));
  assert.deepEqual(blue, [{ kind: 'base', b: 0, kids: [2] }, { kind: 'unit', i: 0, kids: [] }, { kind: 'unit', i: 3, kids: [] }]);
  const red = JSON.parse(JSON.stringify(c.xeOobTree(d, 1)));
  assert.deepEqual(red, [{ kind: 'base', b: 1, kids: [1] }]);
  let x = structuredClone(d);
  // Embark the Gripen on the Hamina (after it in the file): it moves after its carrier.
  let at = c.xeOobDrop(x, 2, { kind: 'ship', name: 'Hamina' });
  assert.equal(x.unit[at].name, 'Gripen');
  assert.equal(x.unit[at].ship, 'Hamina');
  assert.equal(x.unit[at].base, undefined);
  assert.ok(at > x.unit.findIndex((u) => u.name === 'Hamina'));
  assert.deepEqual(JSON.parse(JSON.stringify(c.xeOobTree(x, 0))).find((r) => r.kind === 'unit' && x.unit[r.i].name === 'Hamina').kids, [at]);
  // A ship cannot be embarked nor based; a red ship refuses a blue aircraft.
  assert.equal(c.xeOobDrop(x, 0, { kind: 'base', name: 'Gotland' }), -1);
  assert.equal(c.xeOobDrop(x, 1, { kind: 'ship', name: 'Hamina' }), -1);
  // Back to a base: off the ship, at the base.
  at = c.xeOobDrop(x, at, { kind: 'base', name: 'Kaliningrad' });
  assert.equal(x.unit[at].base, 'Kaliningrad');
  assert.equal(x.unit[at].ship, undefined);
  assert.equal(x.unit[at].lat, 54.89);
  // Side: the Visby goes red; dropped before the Su-27 (red), the Hamina becomes red and moves.
  assert.equal(c.xeOobDrop(x, 0, { kind: 'side', side: 'red' }), 0);
  assert.equal(x.unit[0].side, 'red');
  assert.equal(c.xeOobDrop(x, 0, { kind: 'side', side: 'red' }), -1, 'already red');
  const hi = x.unit.findIndex((u) => u.name === 'Hamina');
  at = c.xeOobDrop(x, hi, { kind: 'before', j: 1 });
  assert.equal(at, 1);
  assert.equal(x.unit[1].name, 'Hamina');
  assert.equal(x.unit[1].side, 'red');
});

test('P18.2 multi-selection: common fields on all at once, duplicates, series, lasso', () => {
  const c = page();
  const d = scenario();
  d.unit.push({ name: 'Gripen', platform: 'dbs:aircraft:gripen-c', side: 'blue', count: 1, lat: 56, lon: 17 });
  const x = structuredClone(d);
  assert.equal(c.xeApplyMany(x, [0, 1, 2], 'roe', 'libres'), 3);
  assert.ok(x.unit.every((u) => u.roe === 'libres'));
  c.xeApplyMany(x, [0, 1, 2], 'roe', 'restreintes');
  assert.ok(x.unit.every((u) => u.roe === undefined));
  assert.equal(c.xeApplyMany(x, [0, 2], 'base', 'Gotland'), 1, 'only the aircraft takes a home base');
  assert.equal(x.unit[2].base, 'Gotland');
  assert.equal(x.unit[0].base, undefined);
  assert.equal(c.xeApplyMany(x, [0, 1, 2], 'template', { platform: 'dbs:aircraft:gripen-c', stores: [{ weapon: 'a', count: 2 }] }), 1);
  assert.equal(x.unit[2].stores.length, 1);
  c.xeApplyMany(x, [0, 1], 'delay_min', 45);
  assert.equal(c.xeCommon(x, [0, 1], 'delay_min'), '45');
  assert.equal(c.xeCommon(x, [0, 2], 'delay_min'), undefined);
  c.xeApplyMany(x, [0, 1], 'delay_min', 0);
  assert.equal(x.unit[1].delay_min, undefined);
  c.xeApplyMany(x, [0, 1], 'side', 'neutral');
  assert.equal(c.xeCommon(x, [0, 1], 'side'), 'neutral');
  const n0 = x.unit.length;
  const added = [...c.xeDuplicateBy(x, [1, 2], 0.5, 0.5)];
  assert.deepEqual(added, [n0, n0 + 1]);
  assert.equal(x.unit[n0].name, 'Su-27 2');
  assert.equal(x.unit[n0 + 1].base, undefined, 'a copy dragged away leaves the base');
  assert.equal(x.unit[n0 + 1].lat, 58.16);
  const pts = JSON.parse(JSON.stringify(c.xeSeriesPoints({ lat: 54, lon: 18 }, { lat: 55, lon: 20 }, 3)));
  assert.deepEqual(pts, [{ lat: 54, lon: 18 }, { lat: 54.5, lon: 19 }, { lat: 55, lon: 20 }]);
  const sq = [[0, 0], [10, 0], [10, 10], [0, 10]];
  assert.equal(c.xeInLasso(sq, 5, 5), true);
  assert.equal(c.xeInLasso(sq, 15, 5), false);
  const many = c.htmPreact.html`<${c.ManyInspector} d=${x} idx=${[0, 1, 2]} change=${() => {}} tpl=${{ list: [{ name: 'AA', platform: 'dbs:aircraft:gripen-c', stores: [] }] }} remove=${() => {}} select=${() => {}} />`;
  assert.ok(expand(many) > 10);
});

test('P18.3 missions: tools lay their shapes, handles move, stretch, reshape and turn them', () => {
  const c = page();
  const d = scenario();
  const J = (x) => JSON.parse(JSON.stringify(x));
  const cap = c.xeNewMission(d, vm.runInContext("XE_MISSION_TOOLS", c)[0], 55, 19, 'blue');
  assert.equal(cap.kind, 'patrouille-aerienne');
  assert.equal(cap.alt, 9000);
  assert.equal(cap.continuous, true);
  assert.equal(cap.on_station, 2, 'registry 37.2: aircraft wanted on station written to the scenario');
  assert.equal(c.xeShapeOf(cap), 'track');
  assert.deepEqual(J(c.xeTrackInfo(cap)), { leg: 60, axis: 45 });
  assert.equal(cap.zone.radius_km, 45);
  assert.ok(Math.abs(cap.zone.lat - 55) < 0.01 && Math.abs(cap.zone.lon - 19) < 0.01);
  // Ends of the racetrack: stretched and turned; the zone follows.
  const h = J(c.xeHandles(cap)).map((x) => x.h);
  assert.deepEqual(h, ['a', 'b', 'c']);
  const b = cap.waypoints[1];
  const [la, lo] = c.xeDest(cap.zone.lat, cap.zone.lon, 90, 50);
  c.xeDragHandle(cap, 'b', { lat: b.lat, lon: b.lon }, { lat: la, lon: lo });
  assert.ok(c.xeTrackInfo(cap).leg > 60, J(c.xeTrackInfo(cap)));
  c.xeDragHandle(cap, 'c', { lat: 55, lon: 19 }, { lat: 56, lon: 19 });
  assert.ok(cap.waypoints.every((w) => w.lat > 55.3), J(cap.waypoints));
  // A strike box: corner, rotation.
  const st = c.xeNewMission({ mission: [cap] }, vm.runInContext("XE_MISSION_TOOLS", c)[1], 54.5, 20, 'red');
  assert.equal(st.name, 'Strike 2');
  assert.equal(st.on_station, undefined);
  assert.equal(c.xeShapeOf(st), 'poly');
  assert.equal(st.zone.polygon.length, 4);
  assert.deepEqual(J(st.domains), ['surface', 'terre']);
  const before = J(st.zone.polygon);
  const rot = c.xeHandles(st).find((x) => x.h === 'rot');
  const [r2a, r2b] = c.xeDest(54.5, 20, 90, 30);
  c.xeDragHandle(st, 'rot', { lat: rot.lat, lon: rot.lon }, { lat: r2a, lon: r2b });
  assert.notDeepEqual(J(st.zone.polygon), before);
  assert.ok(Math.abs(st.zone.lat - 54.5) < 0.02, 'turned around its centre');
  c.xeDragHandle(st, 'v0', { lat: 0, lon: 0 }, { lat: 54.9, lon: 19.5 });
  assert.deepEqual(J(st.zone.polygon[0]), [54.9, 19.5]);
  // A recon circle: radius handle.
  const rc = c.xeNewMission(d, vm.runInContext("XE_MISSION_TOOLS", c)[2], 55, 18, 'blue');
  const r = c.xeHandles(rc).find((x) => x.h === 'r');
  const [ra, rb] = c.xeDest(55, 18, 90, 40);
  c.xeDragHandle(rc, 'r', r, { lat: ra, lon: rb });
  assert.equal(rc.zone.radius_km, 40);
  // Kind: a racetrack kind keeps it, a strike drops it and gets targets; a naval patrol has no altitude.
  c.xeSetKind(cap, 'ravitailleur');
  assert.equal(c.xeShapeOf(cap), 'track');
  c.xeSetKind(cap, 'frappe');
  assert.equal(c.xeShapeOf(cap), 'circle');
  assert.deepEqual(J(cap.domains), ['surface', 'terre']);
  assert.equal(cap.continuous, undefined);
  assert.equal(cap.on_station, undefined);
  c.xeSetKind(cap, 'patrouille-navale');
  assert.equal(cap.alt, undefined);
  assert.ok(c.xeTrackOutline(c.xeNewMission(d, vm.runInContext("XE_MISSION_TOOLS", c)[4], 55, 19, 'blue')).length > 20);
});

test('P18.3 missions: units dropped on a mission take a role (assign, escort, tanker); renames follow', () => {
  const c = page();
  const d = scenario();
  d.unit.push({ name: 'Rafale', platform: 'dbs:aircraft:rafale-c', side: 'red', count: 2, lat: 54.9, lon: 20.6 },
    { name: 'Il-78', platform: 'dbs:aircraft:il-78', side: 'red', count: 1, lat: 54.9, lon: 20.6 });
  d.mission.push(c.xeNewMission(d, vm.runInContext("XE_MISSION_TOOLS", c)[1], 55.5, 18, 'red'));
  const strike = d.mission.length - 1;
  assert.deepEqual([...c.xeDropRoles(d.mission[strike], d.unit[2], false)], ['assign', 'escort']);
  assert.deepEqual([...c.xeDropRoles(d.mission[strike], d.unit[3], true)], ['assign', 'escort', 'tanker']);
  assert.deepEqual([...c.xeDropRoles(d.mission[strike], d.unit[0], false)], [], 'a ship takes no strike');
  const x = structuredClone(d);
  assert.equal(c.xeGiveRole(x, 2, strike, 'assign'), strike);
  assert.deepEqual([...x.mission[strike].units], ['Rafale 1', 'Rafale 2']);
  const e = c.xeGiveRole(x, 1, strike, 'escort');
  assert.equal(x.mission[e].kind, 'escorte');
  assert.equal(x.mission[e].lead, x.mission[strike].name);
  assert.equal(c.xeGiveRole(x, 1, strike, 'escort'), e, 'the same escort mission');
  const t = c.xeGiveRole(x, 3, strike, 'tanker', [55.2, 19.5]);
  assert.equal(x.mission[t].kind, 'ravitailleur');
  assert.equal(c.xeShapeOf(x.mission[t]), 'track');
  assert.ok(Math.abs(x.mission[t].zone.lat - 55.2) < 0.01);
  assert.equal(x.mission[strike].refuel, true);
  const fr = c.xeMissionFriends(x, strike);
  assert.deepEqual([[...fr.escorts], [...fr.tankers]], [[e], [t]]);
  c.xeRenameMission(x, strike, 'Hammer');
  assert.equal(x.mission[e].lead, 'Hammer');
  const panel = c.htmPreact.html`<${c.MissionInspector} d=${x} i=${strike} change=${() => {}} side=${{}} setSide=${() => {}} select=${() => {}} />`;
  assert.ok(expand(panel) > 20);
});

test('P18.4 frame: seasons, daylight, countries of the sides, objectives, fronts', () => {
  const c = page();
  const J = (x) => JSON.parse(JSON.stringify(x));
  const th = { k: 'baltic', lat: 55.5, lon: 19.5, zoom: 6, vis: 20 };
  const w = c.xeSeasonWeather(th, 'summer', 2027);
  assert.equal(w.temperature_c, 17.2, 'July at Klaipėda');
  assert.equal(c.xeSeasonWeather(th, 'winter', 2027).temperature_c, -1.7);
  assert.equal(c.xeSeasonOf('2027-12-03T06:00:00Z'), 'winter');
  assert.equal(c.xeSeasonOf('2027-06-03T06:00:00Z'), 'summer');
  // Sun overhead at (0°, 0°): 90° there, under the horizon on the other side of the earth.
  assert.ok(Math.abs(c.xeSunAlt([0, 0], 0, 0) - 90) < 1e-9);
  assert.equal(c.xeDayPhase(c.xeSunAlt([0, 0], 0, 180)), 'night');
  assert.equal(c.xeDayPhase(-3), 'civil twilight');
  // Countries: defaults from the loader, a neutral one, moves written as add / remove.
  const d = { scenario: { name: 't', start: '2027-06-15T06:00:00Z' }, unit: [] };
  const own = { blue: new Set(['PL', 'SE']), red: new Set(['RU']) };
  assert.deepEqual(J(c.xeCountrySides(d, own, ['FI'])), { blue: ['PL', 'SE'], red: ['RU'], neutral: ['FI'] });
  c.xeSetCountrySide(d, 'FI', 'blue', own);
  c.xeSetCountrySide(d, 'SE', 'neutral', own);
  assert.deepEqual(J(d.geopolitics), { side: [{ side: 'blue', add: ['FI'], remove: ['SE'] }] });
  assert.deepEqual(J(c.xeCountrySides(d, own, [])), { blue: ['FI', 'PL'], red: ['RU'], neutral: ['SE'] });
  c.xeSetCountrySide(d, 'SE', 'red', own);
  assert.deepEqual(J(c.xeCountrySides(d, own, [])), { blue: ['FI', 'PL'], red: ['RU', 'SE'], neutral: [] });
  c.xeSetCountrySide(d, 'SE', 'blue', own);
  c.xeSetCountrySide(d, 'FI', 'neutral', own);
  assert.equal(d.geopolitics, undefined, 'back to the defaults: nothing written');
  // Objectives and their end.
  const o = c.xeNewObjective(d, 'prendre', 'red', 54.6, 20.1);
  assert.deepEqual(J(o), { side: 'red', name: 'Take (red)', kind: 'prendre', value: 1, phase: 1, zone: { lat: 54.6, lon: 20.1, radius_km: 25 } });
  assert.equal(c.xeNewObjective(d, 'durer', 'blue', 0, 0, 600).until_min, 600);
  assert.deepEqual(J(c.xeNewObjective(d, 'interdire', 'blue', 0, 0).domains), ['air']);
  c.xeSetEndObjectives(d, 'any');
  assert.equal(d.end.objectives, 'any');
  c.xeSetEndObjectives(d, '');
  assert.equal(d.end, undefined);
  const h = c.xeHandles(o);
  assert.deepEqual(J(h.map((x) => x.h)), ['c', 'r']);
  // A front: preset of its kind, line across its drift, handles.
  const f = c.xeNewFront({ weather: {} }, 'cold', 55, 19);
  assert.equal(f.kind, 'cold');
  assert.equal(f.line.length, 3);
  assert.equal(f.step[0].precip, 'rain');
  assert.equal(f.drift_to, 75);
  c.xeDragFront(f, 'c', { lat: 55, lon: 19 }, { lat: 56, lon: 19 });
  assert.equal(f.line[1][0], 56);
  c.xeDragFront(f, 'p0', null, { lat: 57, lon: 17 });
  assert.deepEqual(J(f.line[0]), [57, 17]);
  const panel = c.htmPreact.html`<${c.FramePanel} d=${{ ...scenario(), objective: [o], weather: { front: [f] } }} change=${() => {}} side=${{ theatre: 'baltic' }} setSide=${() => {}} wizard=${() => {}}
    own=${own} sun=${[23, 0]} sel=${{ kind: 'objective', i: 0 }} select=${() => {}} centre=${() => {}} />`;
  assert.ok(expand(panel) > 40);
});

test('P18.5 events: builder, reinforcements dropped, time events on the timeline, zone handles', () => {
  const c = page();
  const J = (x) => JSON.parse(JSON.stringify(x));
  const d = scenario();
  const ev = c.xeNewEvent(d, 'zone_entered', 55, 19);
  assert.deepEqual(J(ev), { name: 'Zone entered event', trigger: { type: 'zone_entered', side: 'red', count: 1, zone: { lat: 55, lon: 19, radius_km: 30 } }, message: { en: 'Zone entered event' } });
  d.event = [ev, c.xeNewEvent(d, 'time', 0, 0)];
  assert.equal(d.event[1].trigger.after_min, 60);
  assert.equal(c.xeEventMinute(d, d.event[1]), 60);
  assert.equal(c.xeEventMinute(d, { trigger: { type: 'heure', at: '2027-06-15T08:00:00Z' } }), 120);
  assert.equal(c.xeEventMinute(d, ev), null);
  // A unit dropped on the event: it comes in when the event fires; toggles.
  assert.deepEqual([...c.xeReinforceBy(d, 0, 0)], ['Visby']);
  assert.equal(c.xeEventToggle(d, 0, 'activate', 'CAP-1'), true);
  assert.equal(c.xeEventToggle(d, 0, 'activate', 'CAP-1'), false);
  assert.equal(d.event[0].activate, undefined);
  assert.equal(c.xeEventSummary(d, d.event[0]), 'red enters a zone → message, 1 reinforcements');
  // The time event is a marker of the shared timeline, dragged like the others.
  const rows = c.edTimelineRows(d).filter((r) => r.g === 'events');
  assert.equal(rows.length, 1);
  assert.equal(rows[0].min, 60);
  rows[0].set(d, 95);
  assert.equal(d.event[1].trigger.after_min, 95);
  // Zone of the trigger: handles of a circle.
  const h = c.xeHandles(d.event[0].trigger);
  assert.deepEqual(J(h.map((x) => x.h)), ['c', 'r']);
  c.xeDragHandle(d.event[0].trigger, 'c', { lat: 55, lon: 19 }, { lat: 55.5, lon: 19 });
  assert.equal(d.event[0].trigger.zone.lat, 55.5);
  const fc = c.xeFeatures(d, { kind: 'event', i: 0 }, []);
  assert.equal(fc.features.filter((f) => f.properties.k === 'evzone').length, 1);
  assert.equal(fc.features.filter((f) => f.properties.k === 'handle' && f.properties.o === 'event').length, 2);
  c.xeRenameEvent(d, 1, 'Zone entered event');
  assert.equal(d.event[1].name, 'Time event', 'a name already taken is refused');
});

test('routes drawn on the map: cleaned, reshaped by handles, renamed, reversed and deleted with their units', () => {
  const c = page();
  const d = scenario();
  // A double click leaves the last point twice: it is dropped.
  const pts = c.xeCleanDraft([[55, 18], [55.5, 18.5], [55.5, 18.5], [56, 18]]);
  assert.equal(pts.length, 3);
  d.route = [c.xeNewRoute(d, pts)];
  assert.equal(d.route[0].name, 'Route 1');
  assert.equal(c.xeRouteName(d), 'Route 2');
  const km = c.xeRouteKm(d.route[0]);
  assert.ok(km > 100 && km < 130, String(km));
  assert.equal(c.xeRouteTime(37.04, 20), '1 h 00');
  assert.equal(c.xeRouteTime(18.52, 20), '30 min');
  // Handles: 3 points, 2 rings, the centre.
  const h = c.xeRouteHandles(d.route[0]);
  assert.deepEqual(JSON.parse(JSON.stringify(h.map((x) => x.h))), ['p0', 'p1', 'p2', 'm0', 'm1', 'c']);
  c.xeDragRoute(d.route[0], 'm0', { lat: 55.25, lon: 18.25 }, { lat: 55.2, lon: 18.4 });
  assert.equal(d.route[0].points.length, 4);
  assert.deepEqual(JSON.parse(JSON.stringify(d.route[0].points[1])), [55.2, 18.4]);
  c.xeDragRoute(d.route[0], 'p0', { lat: 55, lon: 18 }, { lat: 54.9, lon: 17.9 });
  assert.deepEqual(JSON.parse(JSON.stringify(d.route[0].points[0])), [54.9, 17.9]);
  c.xeDragRoute(d.route[0], 'c', { lat: 0, lon: 0 }, { lat: 0.1, lon: 0 });
  assert.deepEqual(JSON.parse(JSON.stringify(d.route[0].points[0])), [55, 17.9]);
  c.xeRouteDropPoint(d.route[0], 1);
  assert.equal(d.route[0].points.length, 3);
  c.xeRouteDropPoint(d.route[0], 1); c.xeRouteDropPoint(d.route[0], 0);
  assert.equal(d.route[0].points.length, 2, 'a route keeps two points');
  c.xeReverseRoute(d.route[0]);
  assert.deepEqual(JSON.parse(JSON.stringify(d.route[0].points[1])), [55, 17.9]);
  // Units on it: one way of moving at a time; renames and deletion follow.
  d.unit[0].goto = [56, 19];
  c.xeSetRoute(d, 0, 'Route 1', 'patrol');
  assert.equal(d.unit[0].patrol, 'Route 1'); assert.equal(d.unit[0].goto, undefined);
  c.xeSetRoute(d, 1, 'Route 1', 'route');
  assert.equal(c.xeRouteUsers(d, 'Route 1').length, 2);
  assert.ok(c.xeRenameRoute(d, 0, 'Corridor'));
  assert.equal(d.unit[0].patrol, 'Corridor'); assert.equal(d.unit[1].route, 'Corridor');
  d.route.push({ name: 'Other', points: [[1, 1], [2, 2]] });
  assert.equal(c.xeRenameRoute(d, 0, 'Other'), false, 'no two routes of one name');
  // Menus go through change.
  const change = (fn) => fn(d);
  const ops = { change, select: () => {}, centre: () => {}, ask: () => 'Lane', selectLast: () => {} };
  const items = c.xeRouteActions(d, 0, ops);
  items.find((x) => x.label === 'Rename…').run();
  assert.equal(d.route[0].name, 'Lane'); assert.equal(d.unit[1].route, 'Lane');
  items.find((x) => x.label === 'Duplicate').run();
  assert.equal(d.route.length, 3);
  const drop = c.xeRouteDropItems(d, 1, 1, ops, () => {});
  drop[1].run();
  assert.equal(d.unit[1].patrol, 'Other'); assert.equal(d.unit[1].route, undefined);
  c.xeDeleteRoute(d, 0);
  assert.equal(d.unit[0].patrol, undefined);
  assert.equal(d.route.length, 2);
  // Right click on a point: remove it (disabled at two points).
  assert.equal(c.xeRoutePointActions(d, 0, 0, ops)[1].disabled, true);
  // The map: the selected route has its handles, the rings marked.
  const f = c.xeFeatures(d, { kind: 'route', i: 0 }).features.filter((x) => x.properties.o === 'route');
  assert.equal(f.length, 3);
  assert.equal(f.filter((x) => x.properties.mid === 1).length, 1);
  // Map menu: draw from a point.
  let from = null;
  c.xeMapActions(d, 55, 18, { ...ops, side: 'blue', drawFrom: (a, b) => { from = [a, b]; } }).find((x) => x.label === 'Draw route from here').run();
  assert.deepEqual(JSON.parse(JSON.stringify(from)), [55, 18]);
});

test('P18.7 help: both guides render, their contents list every section, the window expands', () => {
  const c = page();
  for (const lang of ['en', 'fr']) {
    const md = readFileSync(`${here}src/help-${lang}.md`, 'utf8');
    const h = c.xeMdToHtml(md);
    assert.ok(h.includes('<table>') && h.includes('<h2 id="xh-'), lang);
    const toc = c.xeHelpToc(md);
    assert.ok(toc.length >= 9, `${lang}: ${toc.length}`);
    for (const [id] of toc) assert.ok(h.includes(`id="${id}"`), `${lang}: ${id}`);
  }
  c.XE_HELP.text.en = readFileSync(`${here}src/help-en.md`, 'utf8');
  assert.ok(expand(c.htmPreact.html`<${c.HelpWindow} close=${() => {}} />`) > 5);  // On a Mac the shortcuts are written with ⌘ (lot P18.8); elsewhere they stay as written.
  assert.equal(c.xeKeys('`Ctrl+S` saves; Ctrl + click adds', true), '`⌘S` saves; ⌘click adds');
  assert.equal(c.xeKeys('`Ctrl+S`', false), '`Ctrl+S`');
});

test('registry 37.2: more aircraft wanted on station than the assigned keep there is flagged', () => {
  const c = page();
  const d = scenario();
  const base = c.edLint(d).length;
  d.mission[0].on_station = 1;
  assert.equal(c.edLint(d).length, base, 'one aircraft keeps one on station without relief');
  d.mission[0].continuous = true;
  d.mission[0].units = ['Su-27 1', 'Su-27 2'];
  assert.equal(c.edLint(d).length, base, 'two with relief keep one');
  d.mission[0].on_station = 2;
  const extra = c.edLint(d).filter((x) => !c.edLint(scenario()).some((y) => y.msg === x.msg));
  assert.equal(extra.length, 1);
  assert.equal(extra[0].sev, 'warn');
  assert.equal(extra[0].key, 'mission:0');
  assert.equal(c.edckAircraftFor(2, true), 4);
  assert.equal(c.edckAircraftFor(3, false), 3);
  // The light interface (P, 15/12/2026): darker side colours on the light map.
  assert.equal(c.xeLook('jour').map, 'graphite-jour');
  assert.equal(c.xeLook('nuit').map, 'graphite-nuit');
  assert.notEqual(c.xeLook('jour').side[0], c.xeLook('nuit').side[0]);
});

test('resupply of a base by air: laid between two bases, a transport based at the departure, checked', () => {
  const c = page();
  const d = scenario();
  const m = c.xeNewResupply(d, 'red');
  assert.equal(m.kind, 'ravitaillement');
  assert.equal(JSON.stringify([m.from, m.to, m.repeat]), JSON.stringify(['Gotland', 'Kaliningrad', true]));
  d.mission.push(m);
  const mi = d.mission.length - 1;
  assert.ok(c.edLint(d).some((x) => x.key === `mission:${mi}` && x.sev === 'warn'), 'nothing to carry yet');
  d.base[0].stock = [{ weapon: 'dbs:munition:r-77', count: 40 }];
  m.load = [{ weapon: 'dbs:munition:r-77', count: 12 }];
  c.xeGiveResupply(d, 1, mi);
  assert.equal(JSON.stringify(m.units), JSON.stringify(['Su-27 1', 'Su-27 2']));
  assert.equal(d.unit[1].base, 'Gotland');
  assert.ok(!c.edLint(d).some((x) => x.key === `mission:${mi}`));
  const f = c.xeFeatures(d, { kind: 'mission', i: mi }, []).features.filter((x) => x.properties.k === 'supply');
  assert.equal(f.length, 1);
  assert.equal(f[0].properties.sel, 1);
  // The window renders it.
  assert.ok(expand(c.htmPreact.html`<${c.ResupplyInspector} d=${d} i=${mi} change=${() => {}} select=${() => {}} />`) > 10);
  // From a base with a stock: it leaves from there, with a first load the engine accepts.
  d.base[1].stock = [{ weapon: 'dbs:munition:r-27r', count: 8 }];
  d.base[0].stock = [];
  const m2 = c.xeNewResupply(d, 'red');
  assert.equal(m2.from, d.base[1].name);
  assert.equal(JSON.stringify(m2.load), JSON.stringify([{ weapon: 'dbs:munition:r-27r', count: 8 }]));
});

/** Nodes of an expanded tree matching `pred` (function components called with stub hooks). */
function findNodes(v, pred, out = [], depth = 0) {
  if (v == null || typeof v !== 'object' || depth > 40) return out;
  if (Array.isArray(v)) { for (const x of v) findNodes(x, pred, out, depth); return out; }
  if (pred(v)) out.push(v);
  if (typeof v.type === 'function') findNodes(v.type(v.props || {}), pred, out, depth + 1);
  for (const c of (v.props && v.props.children) || []) findNodes(c, pred, out, depth + 1);
  return out;
}

test('registry 50.1: an « interdire » objective takes a tolerance, dropped with its kind', () => {
  const c = page();
  const o = { ...c.xeNewObjective({ unit: [] }, 'interdire', 'blue', 55, 19), allowed: 2 };
  let d = { ...scenario(), objective: [o] };
  const change = (f) => { const x = JSON.parse(JSON.stringify(d)); f(x); d = x; };
  const panel = c.htmPreact.html`<${c.FramePanel} d=${d} change=${change} side=${{ theatre: 'baltic' }} setSide=${() => {}} wizard=${() => {}}
    own=${{ blue: new Set(), red: new Set() }} sun=${[23, 0]} sel=${{ kind: 'objective', i: 0 }} select=${() => {}} centre=${() => {}} />`;
  const [tol] = findNodes(panel, (n) => n.type === 'input' && String(n.props.title || '').startsWith('Achieved while at most'));
  assert.ok(tol, 'the tolerance field is offered');
  assert.equal(tol.props.value, 2);
  tol.props.onChange({ target: { value: '3' } });
  assert.equal(d.objective[0].allowed, 3);
  tol.props.onChange({ target: { value: '0' } });
  assert.equal(d.objective[0].allowed, undefined, 'no tolerance: the field is not written');
  d.objective[0].allowed = 4;
  const kinds = findNodes(c.htmPreact.html`<${c.FramePanel} d=${d} change=${change} side=${{ theatre: 'baltic' }} setSide=${() => {}} wizard=${() => {}}
    own=${{ blue: new Set(), red: new Set() }} sun=${[23, 0]} sel=${{ kind: 'objective', i: 0 }} select=${() => {}} centre=${() => {}} />`,
  (n) => n.type === 'button' && (n.props.children || []).includes('Hold') && String(n.props.class || '').startsWith('chip '));
  assert.ok(kinds.length, 'kind chips of the selected objective');
  kinds[0].props.onClick();
  assert.equal(d.objective[0].kind, 'tenir');
  assert.equal(d.objective[0].allowed, undefined, 'a tolerance is for « interdire » only');
});

test('a placed or routed aircraft is no longer on ground alert (the loader refuses both)', () => {
  const d = { unit: [{ name: 'A', base: 'B', alert: true }, { name: 'C', base: 'B', alert: true, lat: 54, lon: 19 }, { name: 'E', base: 'B', alert: true, route: 'R' }] };
  page().edAlertClear(d);
  assert.equal(d.unit[0].alert, true, 'at its base with no position: kept');
  assert.equal(d.unit[1].alert, undefined, 'placed: cleared');
  assert.equal(d.unit[2].alert, undefined, 'on a route: cleared');
});
