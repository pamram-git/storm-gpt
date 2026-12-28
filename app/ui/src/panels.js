// STORM — panel windows (lot P9.1): unit card, contacts, engagement journal, AI decisions, each
// in a window of its own (panel.html?p=…), moved and resized at will. The map window publishes
// its selection and the Ares mode (`ui` event); a panel asks the engine through the same commands
// as the map, and sends its orders the same way.
const tauri = window.STORM_TAURI;
const { html, render, useState, useEffect, useRef } = window.htmPreact;
const PANEL = window.STORM_PANEL || new URLSearchParams(location.search).get('p');
const invoke = (cmd, args) => {
  const p = tauri.core.invoke(cmd, args);
  if (cmd === 'sim_order' && SOUND) SOUND.order(p);   // lot P21: the sound of an order sent or refused
  return p;
};
// Lot P21: a panel window closing makes the soft closing sound of the interface.
const esc = escapeHtml;   // i18n.js (lot D1)

// Lot M30a (point 27.10): "periscope" depth of a submarine (m, positive): its snorkel depth, the
// deepest depth where its diesels still run, as on the unit card; a boat without a diesel plant
// (nuclear, battery only) gets the usual periscope depth (same helper in main.js and panels.js).
const PERISCOPE_DEFAULT_M = 18;
const periscopeDepth = (snorkel) => (snorkel < -1 ? -snorkel : PERISCOPE_DEFAULT_M);
/** Lot P16.6: domain of each base formation seen by the editor (Air, Surface, Ground). */
const FTREE = new Map();   // base formation → its composition (point 21.1)
/** Lot P18.2: loadout templates of the file shared with STORM Editor, read once. */
const EDLOTPL = { list: null, path: '', asked: false };
const FDOM = new Map();
const ST = { info: null, meta: new Map(), formations: new Map(), ui: { selected: [], formation: null, ares: false }, subs: [] };
const CLASS_KEYS = ['cls.detected', 'cls.classified', 'cls.identified'];
const SENSOR_KEYS = ['sensor.radar', 'sensor.esm', 'sensor.visual', 'sensor.ir', 'sensor.sonar_passive', 'sensor.sonar_active'];
const DOMAIN_KEYS = { 1: 'dom.air', 2: 'dom.surface', 4: 'dom.subsurface', 8: 'dom.ground' };
const cls = (c) => (CLASS_KEYS[c] ? t(CLASS_KEYS[c]) : '');
const side = (n) => t(n === 1 ? 'side.red' : n === 3 ? 'lg.unknown' : n >= 2 ? 'side.neutral' : 'side.blue');
const n0 = (x) => fmtNum(x, 0);

function report(what, e) { console.error(what, e); diagLog('error', `${what}: ${(e && (e.stack || e.message)) || e}`); document.title = `STORM · ${t('ui.error')} ${what}`; }
window.addEventListener('error', (e) => report('script', e.error || e.message));

// Window colours follow the interface theme (proposal E: graphite night or day).
const panelTheme = (k) => (k === 'jour' ? 'jour' : 'nuit');
try { document.body.dataset.theme = panelTheme(localStorage.getItem('storm.uitheme')); } catch { document.body.dataset.theme = 'nuit'; }
// The theme follows the map window's choice (localStorage is shared between the windows).
window.addEventListener('storage', (e) => { if (e.key === 'storm.uitheme') document.body.dataset.theme = panelTheme(e.newValue); });
// Compact windows (P, 21/11/2026), followed live.
try { document.body.dataset.compact = localStorage.getItem('storm.compact') === '1' ? '1' : ''; } catch { /* storage unavailable */ }
window.addEventListener('storage', (e) => { if (e.key === 'storm.compact') document.body.dataset.compact = e.newValue === '1' ? '1' : ''; });

function fmtClock(tick) {
  if (ST.info && ST.info.start > 0) {
    const { d } = simTime(ST.info.start + tick / 100), p2 = (n) => String(n).padStart(2, '0');
    return `${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}:${p2(d.getUTCSeconds())}`;
  }
  const s = Math.floor(tick / 100);
  return `${String(Math.floor(s / 3600) % 24).padStart(2, '0')}:${String(Math.floor(s / 60) % 60).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
}

/** Re-render a component every `ms` and when the shared state changes. */
function useTick(ms) {
  const [n, set] = useState(0);
  useEffect(() => {
    const timer = setInterval(() => set((x) => x + 1), ms);
    const f = () => set((x) => x + 1);
    ST.subs.push(f);
    return () => { clearInterval(timer); ST.subs = ST.subs.filter((g) => g !== f); };
  }, []);
  return n;
}

/** Poll a command; `args` is computed at each call. */
function usePoll(cmd, args, ms) {
  const [data, setData] = useState(null);
  useEffect(() => {
    let live = true, timer = null;
    const go = () => invoke(cmd, args()).then((d) => { if (live) setData(d); }).catch((e) => report(cmd, e))
      .finally(() => { if (live) timer = setTimeout(go, ms); });
    go();
    const f = () => { clearTimeout(timer); go(); };
    ST.subs.push(f);
    return () => { live = false; clearTimeout(timer); ST.subs = ST.subs.filter((g) => g !== f); };
  }, []);
  return data;
}

// ---- Engagement journal ---------------------------------------------------------------------
// Lot P9.6: the journal filtered by what happened, the player's losses pinned at the top.
const LOG_FILTERS = { all: null, losses: ['perte'], hits: ['touche', 'avarie', 'perte'], fire: ['tir', 'guidage', 'leurre', 'rate', 'refus', 'perdu'], space: ['espace'], geo: ['geopolitique', 'cyber'], auto: ['auto'] };
/** Lot P9.6: repeated messages folded into one line (same kind and wording, the miss distance
 *  and hit chance aside, less than two minutes apart): "×4" and the first and last times. */
function foldLines(lines) {
  const key = (l) => `${l.kind}|${l.own ? 1 : 0}|${l.text.replace(/\s*\((?:passage|pass)[^)]*\)/g, '').replace(/\d+ %/g, '#')}`;
  const out = [];
  // Point 51.10: the gun bursts of one shooter at one aim (launch and miss lines share `burst`)
  // fold into one line, the launch's, counting the bursts (the misses when no launch is shown),
  // even with other lines in between, as long as two bursts are less than two minutes apart.
  const open = new Map();
  for (const l of lines) {
    if (l.burst) {
      const g = open.get(l.burst);
      const launch = l.kind === 'tir';
      if (g && l.tick - g.tick <= 12000) {
        g.tick = l.tick;
        if (launch) { g.n += 1; g.text = l.text; g.kind = l.kind; } else g.m += 1;
        // The folded line stands where its latest burst is.
        out.splice(out.indexOf(g), 1); out.push(g);
        continue;
      }
      const ng = { ...l, k: `burst|${l.burst}`, n: launch ? 1 : 0, m: launch ? 0 : 1, first: l.tick };
      open.set(l.burst, ng);
      out.push(ng);
      continue;
    }
    const k = key(l), last = out[out.length - 1];
    if (last && last.k === k && l.tick - last.tick <= 12000) { last.n += 1; last.tick = l.tick; last.text = l.text; }
    else out.push({ ...l, k, n: 1, first: l.tick });
  }
  for (const g of out) if (g.n === 0) g.n = g.m;
  return out;
}
/** Point 27.62: a click on a journal line goes to what it names: registry 26.42: the unit the line
 *  carries (selected and centred); else the player's unit (the longest of its units' names found
 *  in the text), else the contact « C12 » (centred where its track is). */
function journalGo(text, unit) {
  if (unit != null && ST.meta.has(unit)) { selectUnits([unit]); centre([unit]); return; }
  let best = null;
  for (const [id, m] of ST.meta) if (m.side === 0 && m.name && m.name.length > (best ? best[1].length : 2) && text.includes(m.name)) best = [id, m.name];
  if (best) { selectUnits([best[0]]); centre([best[0]]); return; }
  const c = /\bC(\d+)\b/.exec(text);
  if (c) invoke('sim_contacts', {}).then((l) => { const x = l.find((y) => y.contact === Number(c[1])); if (x) tauri.event.emit('focus', { lon: x.lon, lat: x.lat }); }).catch(() => {});
}
function Journal() {
  const lines = usePoll('sim_log', () => ({ god: ST.ui.ares, max: 400 }), 1000);
  const [filter, setFilter] = useState('all');
  const [mine, setMine] = useState(false);
  const [fold, setFold] = useState(true);
  if (!lines) return html`<div class="pane"></div>`;
  const kinds = LOG_FILTERS[filter];
  const kept = lines.filter((l) => (!kinds || kinds.includes(l.kind)) && (!mine || l.own));
  const shown = fold ? foldLines(kept) : kept;
  // Pinned: the last three losses of the player's own units.
  const pinned = lines.filter((l) => l.kind === 'perte' && l.own).slice(-3).reverse();
  return html`<div class="pane" id="englog"><div class="hd"><b>${t('log.title')}</b><span>${kept.length} / ${lines.length}</span>${ST.ui.ares ? html`<span>· ${t('ui.ares_mode')}</span>` : ''}</div>
    <div class="tools"><span class="seg">${Object.keys(LOG_FILTERS).map((k) => html`<button class=${filter === k ? 'on' : ''} onClick=${() => setFilter(k)}>${t(`log.filter.${k}`)}</button>`)}</span>
      <label><input type="checkbox" checked=${mine} onChange=${(e) => setMine(e.target.checked)} /> ${t('log.mine')}</label>
      <label><input type="checkbox" checked=${fold} onChange=${(e) => setFold(e.target.checked)} /> ${t('log.fold')}</label></div>
    ${pinned.length ? html`<div class="pinned">${pinned.map((l) => html`<div class=${`l ${l.kind} own`} onClick=${() => journalGo(l.text, l.unit)}><span>${fmtClock(l.tick)}</span> ${l.text}</div>`)}</div>` : ''}
    ${shown.length ? shown.slice().reverse().map((l) => html`<div class=${`l ${l.kind}${l.own ? ' own' : ''}`} title=${t('log.click_tip')} onClick=${() => journalGo(l.text, l.unit)}><span>${l.n > 1 ? `${fmtClock(l.first)} → ${fmtClock(l.tick)}` : fmtClock(l.tick)}</span> ${l.text}${l.n > 1 ? html` <b class="times">×${l.n}</b>` : ''}</div>`)
      : html`<div class="empty">${t('log.none')}</div>`}</div>`;
}

// ---- AI decisions -----------------------------------------------------------------------------
function AiLog() {
  const v = usePoll('sim_ai', () => ({ god: ST.ui.ares }), 2000);
  // Point 27.62: a filter by level of the AI (theatre, operational, tactical), as in the debriefing.
  const [lvl, setLvl] = useState('all');
  if (!v) return html`<div class="pane"></div>`;
  // Off in normal play (the player must not read the enemy's mind); one click switches Ares on (P, 21/11/2026).
  const ares = () => tauri.event.emitTo('main', 'menu', 'view:ares_on').catch(() => {});
  const leave = () => tauri.event.emitTo('main', 'menu', 'view:ares_off').catch(() => {});
  if (!ST.ui.ares) return html`<div class="pane" id="ailog"><div class="hd"><b>${t('panel.ai')}</b></div><div class="empty">${t('ai.hidden')}</div>
    <div class="tools"><button onClick=${ares}>${t('ai.ares_on')}</button></div></div>`;
  const ds = v.decisions.filter((d) => lvl === 'all' || d.level.toLowerCase() === lvl);
  return html`<div class="pane" id="ailog"><div class="hd"><b>${t('panel.ai')}</b><span>${ds.length} / ${v.decisions.length}</span><button class="mini leave" onClick=${leave}>${t('ai.ares_off')}</button></div>
    <div class="tools"><span class="seg">${[['all', 'deb.lvl_all'], ['theatre', 'deb.lvl_theatre'], ['operational', 'deb.lvl_operational'], ['tactical', 'deb.lvl_tactical']]
      .map(([k, lab]) => html`<button class=${lvl === k ? 'on' : ''} onClick=${() => setLvl(k)}>${t(lab)}</button>`)}</span></div>
    ${ds.length ? ds.slice().reverse().map((d) => html`<div class=${`l ${d.level}`}><span>${fmtClock(d.tick)} ${side(d.side)}</span> ${d.text}</div>`)
      : html`<div class="empty">${t('ai.none')}</div>`}</div>`;
}

// ---- Contacts -----------------------------------------------------------------------------------
/** F-34: postures the player may set on a contact (engine names), and the order setting one. */
const POSTURE_KEYS = ['hostile', 'neutral', 'friend', 'ignore'];
const setPosture = (contact, posture) => invoke('sim_posture', { seq: 0, contact, posture: posture === 'none' ? null : posture }).catch((e) => report('posture', e));
const postureSelect = (c) => html`<select class="posture" value=${c.posture || 'none'} onClick=${(e) => e.stopPropagation()} onChange=${(e) => setPosture(c.contact, e.target.value)}>
  <option value="none">${t('posture.none')}</option>${POSTURE_KEYS.map((k) => html`<option value=${k}>${t(`posture.${k}`)}</option>`)}</select>`;
function Contacts() {
  const list = usePoll('sim_contacts', () => ({}), 1000);
  if (!list) return html`<div class="pane"></div>`;
  const focus = (c) => tauri.event.emit('focus', { lon: c.lon, lat: c.lat });
  const cols = [
    { key: 'contact', label: t('col.number'), sort: (c) => c.contact, cell: (c) => `C${c.contact}` },
    { key: 'type', label: t('col.type'), cell: (c) => (c.platform || (c.cls > 0 && c.domain ? (DOMAIN_KEYS[c.domain] ? t(DOMAIN_KEYS[c.domain]) : '?') : t('contact.unknown'))) + (c.neutral ? ` (${t('side.neutral')})` : '') + raidText(c) },
    { key: 'cls', label: t('col.class'), sort: (c) => -c.cls, cell: (c) => cls(c.cls) },
    { key: 'kin', label: t('col.speed_heading'), cell: (c) => (c.passive || c.spd < 0.5 ? '—' : `${fmtSpd(c.spd, c.domain === 8)} · ${String(Math.round(c.hdg) % 360).padStart(3, '0')}°`) },
    { key: 'error', label: t('col.error'), sort: (c) => c.error, cell: (c) => (c.passive ? t('contact.bearing_only') : fmtDist(c.error)) },
    { key: 'by', label: t('col.sensors'), cell: (c) => SENSOR_KEYS.filter((_, i) => c.by & (1 << i)).map((k) => t(k)).join(', ') || '—' },
    { key: 'age', label: t('col.age'), sort: (c) => c.age, cell: (c) => (c.age < 5 ? t('contact.live') : c.age < 120 ? t('unit.s', Math.round(c.age)) : t('unit.min', Math.round(c.age / 60))) },
    { key: 'posture', label: t('col.posture'), sort: (c) => c.posture || '', cell: postureSelect },
  ];
  return html`<div class="pane" id="contactlist"><div class="hd"><b>${t('panel.contacts')}</b><span>${list.length}</span></div>
    <${STORM_UI.SortableTable} cols=${cols} rows=${list} rowKey=${(c) => c.contact} onRow=${focus} empty=${t('contact.none')}
      rowClass=${(c) => `c${c.cls}${c.age > 60 ? ' old' : ''}`} /></div>`;
}

// ---- Order of battle, table view, "To do" (lot P9.3) -------------------------------------------
const DOM_ORDER = ['Air', 'Surface', 'Subsurface', 'Ground', 'Facility'];
const DOM_KEY = { Air: 'dom.air', Surface: 'dom.surface', Subsurface: 'dom.subsurface', Ground: 'dom.ground', Facility: 'dom.facility' };
const pct = (x) => `${Math.round(x * 100)} %`;
/** Speed in knots at sea and in the air, km/h on land. */
const speedTxt = (r) => fmtSpd(r.spd, r.domain === 'Ground');
const selectUnits = (ids, formation = null) => invoke('ui_select', { ids, formation }).catch((e) => report('select', e));
const centre = (ids) => tauri.event.emit('centre', { ids }).catch(() => {});

/** Order of battle (P-02): domain → formation → unit, with search; a click selects on the map,
 *  a double click also centres the map on it. */
function Oob() {
  useTick(1000);
  const rows = usePoll('sim_roster', () => ({}), 2000);
  const [q, setQ] = useState('');
  const [alive, setAlive] = useState(false);
  const [shut, setShut] = useState(() => new Set());
  if (!rows) return html`<div class="pane"></div>`;
  const needle = q.trim().toLowerCase();
  const keep = (r) => (!alive || r.alive) && (!needle || r.name.toLowerCase().includes(needle) || r.platform.toLowerCase().includes(needle));
  const sel = new Set(ST.ui.selected);
  // Registry 46.18 (P, 19/12/2026, tutorial 1): Shift+click (or Cmd/Ctrl+click) adds a unit to the
  // selection or takes it out, as on the map.
  const addTo = (e, id) => {
    if (!(e.shiftKey || e.metaKey || e.ctrlKey)) return [id];
    const n = new Set(sel); if (n.has(id)) n.delete(id); else n.add(id);
    return [...n];
  };
  const toggle = (k) => { const n = new Set(shut); if (n.has(k)) n.delete(k); else n.add(k); setShut(n); };
  const unitRow = (r, depth) => html`<div key=${`u${r.id}`} class=${`node unit d${depth}${sel.has(r.id) ? ' sel' : ''}${r.alive ? '' : ' dead'}`}
      onClick=${(e) => selectUnits(addTo(e, r.id))} onDblClick=${() => { selectUnits([r.id]); centre([r.id]); }}>
      <span class="nm">${r.name}</span><span class="pl">${r.name.includes(r.platform) ? '' : r.platform}</span>${r.alive ? '' : html`<span class="tag">${t('task.destroyed')}</span>`}</div>`;
  const groups = DOM_ORDER.map((d) => [d, rows.filter((r) => r.domain === d)]).filter(([, l]) => l.length);
  const out = [];
  for (const [d, list] of groups) {
    const shown = list.filter(keep);
    if (!shown.length) continue;
    const k = `d:${d}`, open = !shut.has(k) || !!needle;
    out.push(html`<div key=${k} class="node dom" onClick=${() => toggle(k)}><span class="tw">${open ? '▾' : '▸'}</span><span class="nm">${t(DOM_KEY[d] || d)}</span>
      <span class="ct">${list.filter((r) => r.alive).length} / ${list.length}</span></div>`);
    if (!open) continue;
    const byF = new Map();
    for (const r of shown) { const f = r.formation ?? -1; if (!byF.has(f)) byF.set(f, []); byF.get(f).push(r); }
    for (const [f, members] of [...byF].sort((a, b) => a[0] - b[0])) {
      if (f < 0) { members.forEach((r) => out.push(unitRow(r, 1))); continue; }
      const fm = ST.formations.get(f), fk = `f:${f}`, fopen = !shut.has(fk) || !!needle;
      const all = fm ? fm.units : members.map((r) => r.id);
      const fsel = ST.ui.formation === f;
      out.push(html`<div key=${fk} class=${`node form d1${fsel ? ' sel' : ''}`} onClick=${() => selectUnits(all, f)} onDblClick=${() => { selectUnits(all, f); centre(all); }}>
        <span class="tw" onClick=${(e) => { e.stopPropagation(); toggle(fk); }}>${fopen ? '▾' : '▸'}</span><span class="nm">${fm ? fm.name : `#${f}`}</span>
        <span class="ct">${members.filter((r) => r.alive).length} / ${all.length}</span></div>`);
      if (fopen) members.forEach((r) => out.push(unitRow(r, 2)));
    }
  }
  return html`<div class="pane" id="oob"><div class="hd"><b>${t('panel.oob')}</b><span>${rows.filter((r) => r.alive).length} / ${rows.length}</span></div>
    <div class="tools"><input type="search" placeholder=${t('oob.search')} value=${q} onInput=${(e) => setQ(e.target.value)} />
      <label><input type="checkbox" checked=${alive} onChange=${(e) => setAlive(e.target.checked)} /> ${t('oob.alive_only')}</label></div>
    <div class="tree">${out.length ? out : html`<div class="empty">${t('oob.none')}</div>`}</div>
    <div class="foot">${t('oob.hint')}</div></div>`;
}

/** Orders given to every unit of the selection (table view toolbar). */
function orderSelection(args) {
  if (ST.ui.formation != null && args.kind !== 'emcon') { invoke('sim_order', { seq: 0, unit: ST.ui.formation, ...args, kind: `formation_${args.kind}` }).catch((e) => report('order', e)); return; }
  for (const unit of ST.ui.selected) invoke('sim_order', { seq: 0, unit, ...args }).catch(() => { /* a unit may refuse (no smoke, no sensors) */ });
}

/** Table view of the selection (P-11): one row per unit, sortable; orders to all of it. */
function TableView() {
  useTick(1000);
  const rows = usePoll('sim_roster', () => ({ ids: ST.ui.selected }), 1000);
  if (!rows) return html`<div class="pane"></div>`;
  const ids = new Set(ST.ui.selected);
  const list = rows.filter((r) => ids.has(r.id));
  const cols = [
    { key: 'name', label: t('col.unit'), sort: (r) => r.name, cell: (r) => r.name },
    { key: 'platform', label: t('col.platform'), sort: (r) => r.platform, cell: (r) => r.platform },
    { key: 'task', label: t('col.task'), sort: (r) => t(r.task), cell: (r) => (r.attack != null ? t('table.attacking', r.attack) : t(r.task)) + (r.mission ? ` · ${r.mission}` : '') },
    { key: 'spd', label: t('col.speed'), sort: (r) => r.spd, cell: (r) => (r.alive ? speedTxt(r) : '—') },
    { key: 'alt', label: t('col.alt'), sort: (r) => r.alt, cell: (r) => (r.domain === 'Air' || r.domain === 'Subsurface' ? fmtAlt(r.alt) : '—') },
    { key: 'fuel', label: t('col.fuel'), sort: (r) => r.fuel ?? 2, cell: (r) => (r.fuel == null ? '—' : html`<span class=${r.fuel_low ? 'warn' : ''} title=${r.electric ? t('card.battery') : t('card.fuel')}>${pct(r.fuel)}${r.electric ? ` ${t('col.battery_mark')}` : ''}</span>`) },
    { key: 'ammo', label: t('col.ammo'), sort: (r) => r.ammo ?? 1e9, cell: (r) => (r.ammo == null ? '—' : html`<span class=${r.ammo === 0 ? 'warn' : ''}>${r.ammo}</span>`) },
    { key: 'damage', label: t('col.damage'), sort: (r) => -r.damage - (r.damaged ? 0.001 : 0), cell: (r) => (!r.alive ? t('task.destroyed') : r.damage > 0 || r.damaged ? html`<span class="warn">${pct(r.damage)}</span>` : '—') },
    { key: 'roe', label: t('col.roe'), sort: (r) => r.roe, cell: (r) => (r.roe ? t(r.roe) : '—') },
    { key: 'emcon', label: t('col.emcon'), sort: (r) => r.emcon, cell: (r) => (r.emcon ? t(r.emcon) : '—') },
  ];
  // Orders to the whole selection: rules, stop, speed as a share of each unit's top speed,
  // altitude for its aircraft and depth for its submarines, cancel the attacks (lot P9.3 bis).
  const each = (pred, args) => { for (const r of list) if (r.alive && pred(r)) invoke('sim_order', { seq: 0, unit: r.id, ...(typeof args === 'function' ? args(r) : args) }).catch(() => {}); };
  const anyAir = list.some((r) => r.alive && r.domain === 'Air'), anySub = list.some((r) => r.alive && r.domain === 'Subsurface');
  const attacking = list.filter((r) => r.attack != null);
  const bar = list.length ? html`<div class="tools">
      <span class="lab">${t('card.roe')}</span><span class="seg">${ROE_BUTTONS.map(([k, , b]) => html`<button onClick=${() => orderSelection({ kind: 'roe', level: k })}>${t(b)}</button>`)}</span>
      <span class="seg"><button onClick=${() => orderSelection({ kind: 'stop' })}>${t('btn.stop')}</button></span>
      ${attacking.length ? html`<span class="seg"><button onClick=${() => each((r) => r.attack != null, { kind: 'cancel_attack' })}>${t('btn.cancel_attacks', attacking.length)}</button></span>` : ''}</div>
    <div class="tools">
      <span class="lab">${t('card.ordered_speed')}</span><span class="seg">${[[0.25, '¼'], [0.5, '½'], [0.75, '¾'], [1, t('btn.max')]].map(([k, l]) => html`<button onClick=${() => each(() => true, { kind: 'speed_share', speed: k })}>${l}</button>`)}</span>
      ${anyAir ? html`<span class="lab">${t('table.air_alt')}</span><span class="seg">${[150, 1000, 3000, 6000, 9000].map((a) => html`<button onClick=${() => each((r) => r.domain === 'Air', { kind: 'altitude', alt: a })}>${n0(a)}\u00a0m</button>`)}</span>` : ''}
      ${anySub ? html`<span class="lab">${t('table.sub_depth')}</span><span class="seg">${[[0, t('btn.surface')], [null, t('btn.periscope')], [100, '100 m'], [200, '200 m']].map(([d, l]) => html`<button onClick=${() => each((r) => r.domain === 'Subsurface', (r) => ({ kind: 'altitude', alt: -(d ?? periscopeDepth(r.snorkel)) }))}>${l}</button>`)}</span>` : ''}
    </div>` : '';
  return html`<div class="pane gridpane" id="tableview"><div class="hd"><b>${t('panel.table')}</b><span>${list.length}</span></div>${bar}
    <${STORM_UI.SortableTable} cols=${cols} rows=${list} rowKey=${(r) => r.id} empty=${t('table.none')}
      onRow=${(r) => { selectUnits([r.id]); centre([r.id]); }} rowClass=${(r) => (r.alive ? '' : 'dead')} /></div>`;
}

/** What needs the player (E9 "To do"): fuel at its threshold, rounds spent, damage, units
 *  doing nothing; a click selects the unit and centres the map on it. */
const TODO_KINDS = [['damage', 0], ['nomeans', 1], ['fuel', 2], ['ammo', 3], ['idle', 4]];
function Todo() {
  const rows = usePoll('sim_roster', () => ({}), 2000);
  const plans = usePoll('sim_plans', () => ({}), 3000);
  if (!rows) return html`<div class="pane"></div>`;
  const items = [];
  // A mission of the player with no unit left, or never manned (lot P9.4).
  // Point 7.4: a waiting mission is not unmanned (its units may come from the mission it waits
  // for); only one whose trigger can no longer fire needs the player.
  for (const m of (plans ? plans.missions : []).filter((x) => x.state === 'active' && !x.units.length)) {
    // Registry 50.6 (P, 24/12/2026): units on their way to it (scenario delay) are not a lack of means.
    const text = m.arriving && !m.had ? t('todo.mission_arriving', `T+${Math.round(m.arriving[0] * 0.01 / 60)}`, m.arriving[1])
      : t(m.had ? 'todo.mission_lost' : 'todo.mission_empty');
    items.push({ r: { id: -m.id, name: m.name, mission: m }, k: 'nomeans', text });
  }
  for (const m of (plans ? plans.missions : []).filter((x) => x.state === 'waiting' && !x.can_fire)) {
    items.push({ r: { id: -m.id, name: m.name, mission: m }, k: 'nomeans', text: t('todo.mission_dead') });
  }
  for (const r of rows) {
    if (!r.alive) continue;
    if (r.damage > 0 || r.damaged) items.push({ r, k: 'damage', text: t('todo.damage', pct(r.damage)) });
    if (r.fuel_low) items.push({ r, k: 'fuel', text: t(r.electric ? 'todo.battery' : 'todo.fuel', pct(r.fuel || 0)) });
    if (r.ammo === 0) items.push({ r, k: 'ammo', text: t('todo.ammo') });
    if (r.immobile) items.push({ r, k: 'damage', text: t('todo.immobile') });
    if (r.radar_out) items.push({ r, k: 'damage', text: t('todo.radar_out') });
    // Idle: aircraft and ships without an order or a mission (a ground vehicle holding its
    // position, or a facility, is not idle in that sense).
    if (r.task === 'task.idle' && !r.mission && r.attack == null && ['Air', 'Surface', 'Subsurface'].includes(r.domain)) items.push({ r, k: 'idle', text: t('todo.idle') });
  }
  const rank = Object.fromEntries(TODO_KINDS);
  items.sort((a, b) => rank[a.k] - rank[b.k] || a.r.name.localeCompare(b.r.name));
  const counts = TODO_KINDS.map(([k]) => [k, items.filter((i) => i.k === k).length]).filter(([, n]) => n);
  return html`<div class="pane" id="todo"><div class="hd"><b>${t('panel.todo')}</b><span>${items.length}</span>
      ${counts.map(([k, n]) => html`<span class=${`chip ${k}`}>${t(`todo.kind.${k}`)} ${n}</span>`)}</div>
    ${items.length ? items.map((i) => html`<div key=${`${i.k}${i.r.id}`} class=${`item ${i.k}`} onClick=${() => {
        if (i.r.mission) { tauri.event.emit('focus', { lon: i.r.mission.lon, lat: i.r.mission.lat }).catch(() => {}); return; }
        selectUnits([i.r.id]); centre([i.r.id]); }}>
        <span class="nm">${i.r.name}</span><span class="what">${i.text}</span></div>`)
      : html`<div class="empty">${t('todo.none')}</div>`}</div>`;
}

// ---- Missions and objectives of the player (lot P9.4) -------------------------------------------
const MISSION_KINDS = [['air_patrol', 'air'], ['sweep', 'air'], ['strike', 'air'], ['sead', 'air'], ['escort', 'air'], ['aew', 'air'], ['tanker', 'air'], ['ew_support', 'air'], ['recon', 'any'],
  ['sea_patrol', 'sea'], ['asw_patrol', 'sea'], ['mine_lay', 'sea'], ['mine_hunt', 'sea'], ['mine_sweep', 'sea'], ['convoy', 'sea'],
  ['ground_attack', 'ground'], ['ground_defend', 'ground'], ['ground_delay', 'ground'], ['screen', 'ground'], ['support', 'ground'], ['resupply', 'log']];
/** Requirement F-30: progress of a naval mission (mines laid, lanes searched, ships of a convoy). */
function navText(m) {
  const p = m.naval;
  if (!p) return '';
  if (m.kind === 'mk.mine_lay') return t('nav.laid', p.laid, p.count);
  if (m.kind === 'mk.convoy') return t('nav.convoy', p.ships - p.lost, p.ships, p.lost);
  return t('nav.lanes', p.lanes, p.total);
}
// Lot P9.4: objectives the player defines (zone ones are drawn on the map).
const PLAYER_OBJ_KINDS = [['hold', true], ['take', true], ['deny', true], ['destroy', true], ['neutralize', true], ['protect', false], ['endure', false]];
const OBJ_DOMS = [['air', 'dom.air'], ['surface', 'dom.surface'], ['subsurface', 'dom.subsurface'], ['land', 'dom.ground']];
const AIR_ALTS = [150, 1000, 3000, 6000, 9000];
const STRIKE_ALTS = [150, 300, 1000, 3000, 6000, 9000];
const STRIKE_ALT = 3000;           // default of a strike and a SEAD (P, 22/12/2026)
const STATE_KEY = { active: 'mission.active', done: 'mission.done', failed: 'mission.failed', cancelled: 'mission.cancelled', waiting: 'mission.waiting' };
const LINK_ONS = ['done', 'failed', 'ended'];
const live = (m) => m.state === 'active' || m.state === 'waiting';

/** Point 7.4: what a waiting mission waits for, in words. */
function waitText(m, all) {
  if (!m.after) return '';
  const a = all.find((x) => x.id === m.after.mission);
  const nm = a ? a.name : `#${m.after.mission}`;
  if (!m.can_fire) return t('link.dead', nm);
  return t('link.waits', nm, t(`link.on.${m.after.on}`)) + (m.after.delay_min > 0 ? t('link.then_min', fmtNum(m.after.delay_min, 0)) : '');
}

/** Point 7.4: badges of a mission's links: → the missions chained after it, ⇄ its group, ✕ if A. */
function linkBadges(m, all) {
  const next = all.filter((x) => x.after && x.after.mission === m.id && live(x));
  const cw = m.cancel_with != null ? all.find((x) => x.id === m.cancel_with) : null;
  return html`${next.map((x) => html`<span class="lk next" title=${t('link.tip_next')}>→ ${x.name}</span>`)}${m.coord ? html`<span class="lk grp" title=${t('link.tip_group')}>⇄ ${m.coord}</span>` : ''}${m.cancel_with != null ? html`<span class="lk cw" title=${t('link.tip_cancel')}>${t('link.badge_cancel', cw ? cw.name : `#${m.cancel_with}`)}</span>` : ''}`;
}

/** Lot P22: debounced sending of a field still being typed; a pending send is not lost when the
 *  form goes away (another mission selected). */
function useDebounced(ms = 600) {
  const ref = useRef({ timer: null, fn: null });
  const flush = () => { const r = ref.current; clearTimeout(r.timer); const f = r.fn; r.fn = null; if (f) f(); };
  useEffect(() => flush, []);
  return (fn, now = false) => { const r = ref.current; clearTimeout(r.timer); r.fn = fn; if (now) flush(); else r.timer = setTimeout(flush, ms); };
}

/** Point 7.4: link editing of one of the player's missions (chain, linked cancellation, group);
 *  lot P22: each change is sent at once (the delay once typing stops). */
function LinkEdit({ m, all, groups }) {
  const of = () => ({ after: m.after ? m.after.mission : null, on: m.after ? m.after.on : 'done', delay: m.after ? m.after.delay_min : 0,
    take: m.after ? m.after.take_units : false, cw: m.cancel_with, coord: m.coord || '' });
  const [f, setF] = useState(of);
  const [err, setErr] = useState('');
  const debounce = useDebounced();
  // A mission under way that has or had units cannot start waiting for another (engine rule).
  const fixed = m.state === 'active' && (m.units.length > 0 || m.had > 0);
  const others = all.filter((x) => x.id !== m.id && (live(x) || x.id === f.after || x.id === f.cw));
  const send = (links) => invoke('sim_mission_links', { seq: 0, id: m.id, ...links })
    .then(() => setErr(t('link.applied', m.name))).catch((e) => { setErr(String(e)); setF(of()); });
  const change = (patch, later = false) => {
    const n = { ...f, ...patch };
    setF(n);
    debounce(() => send({ after: fixed ? (m.after ? m.after.mission : null) : n.after, on: fixed ? (m.after ? m.after.on : null) : n.on, delayMin: fixed ? (m.after ? m.after.delay_min : 0) : n.delay,
      takeUnits: fixed ? (m.after ? m.after.take_units : false) : n.take, cancelWith: n.cw, coord: n.coord.trim() || null }), !later);
  };
  const clear = () => { setF({ ...f, after: null, cw: null, coord: '' }); debounce(() => send({ after: null, on: null, delayMin: null, takeUnits: null, cancelWith: null, coord: null }), true); };
  const opt = (x) => html`<option value=${x.id}>${x.name}${x.state === 'active' || x.state === 'waiting' ? '' : ` (${t(STATE_KEY[x.state])})`}</option>`;
  const dl = `lkg${m.id}`;
  return html`<div class="links"><div class="lab">${t('link.title')}</div>
    <div class="row"><span class="k">${t('link.after')}</span><select disabled=${fixed} value=${f.after ?? ''} onChange=${(e) => change({ after: e.target.value === '' ? null : Number(e.target.value) })}>
      <option value="">${t('link.none')}</option>${others.map(opt)}</select></div>
    ${f.after != null ? html`<div class="row"><span class="k">${t('link.on')}</span><span class="seg">${LINK_ONS.map((k) => html`<button disabled=${fixed} class=${f.on === k ? 'on' : ''} title=${t(`link.on.${k}`)} onClick=${() => change({ on: k })}>${t(`link.on.${k}`).replace(/ \(.*\)$/, '')}</button>`)}</span></div>
      <div class="row"><span class="k">${t('link.delay')}</span><input type="number" min="0" step="5" disabled=${fixed} value=${f.delay} onInput=${(e) => change({ delay: Math.max(0, Number(e.target.value) || 0) }, true)} /></div>
      <div class="row"><label><input type="checkbox" disabled=${fixed} checked=${f.take} onChange=${(e) => change({ take: e.target.checked })} /> ${t('link.take_units')}</label></div>` : ''}
    <div class="row"><span class="k" title=${t('link.cancel_hint')}>${t('link.cancel_with')}</span><select value=${f.cw ?? ''} onChange=${(e) => change({ cw: e.target.value === '' ? null : Number(e.target.value) })}>
      <option value="">${t('link.none')}</option>${others.map(opt)}</select></div>
    <div class="row"><span class="k" title=${t('link.coord_hint')}>${t('link.coord')}</span><input list=${dl} value=${f.coord} placeholder=${t('link.none')} onInput=${(e) => setF({ ...f, coord: e.target.value })} onChange=${(e) => change({ coord: e.target.value })} />
      <datalist id=${dl}>${(groups || []).map((g) => html`<option value=${g} />`)}</datalist></div>
    ${fixed ? html`<div class="row"><span class="hint">${t('link.active_note')}</span></div>` : ''}
    <div class="row"><span class="seg"><button onClick=${clear}>${t('link.clear')}</button></span>${err ? html`<span class="hint">${err}</span>` : ''}</div></div>`;
}
// ---- Series 1: strike planning (points 7.14, 7.15, 7.16) ------------------------------------------
const p2 = (n) => String(n).padStart(2, '0');
/** Military date-time group of a tick, as the clock of the map window writes it (15·1542Z SEP 27). */
function fmtDtg(tick) {
  if (tick == null) return '—';
  if (ST.info && ST.info.start > 0) {
    const { d, z } = simTime(ST.info.start + tick / 100);
    const mon = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'][d.getUTCMonth()];
    return `${p2(d.getUTCDate())}·${p2(d.getUTCHours())}${p2(d.getUTCMinutes())}${z} ${mon} ${p2(d.getUTCFullYear() % 100)}`;
  }
  const s = Math.floor(tick / 100);
  return `${t('time.day', Math.floor(s / 86400))} ${p2(Math.floor(s / 3600) % 24)}:${p2(Math.floor(s / 60) % 60)}`;
}
/** Short time of a tick (hours, minutes, zone letter), for the time axis and the badges. */
function fmtHm(tick) {
  if (tick == null) return '—';
  if (ST.info && ST.info.start > 0) { const { d, z } = simTime(ST.info.start + tick / 100); return `${p2(d.getUTCHours())}${p2(d.getUTCMinutes())}${z}`; }
  const s = Math.floor(tick / 100);
  return `${p2(Math.floor(s / 3600) % 24)}:${p2(Math.floor(s / 60) % 60)}`;
}
/** A lateness or a delay in ticks: "3 min 20 s". */
const fmtLate = (tk) => { const s = Math.round(tk / 100); return s >= 60 ? `${Math.floor(s / 60)} min ${p2(s % 60)} s` : `${s} s`; };
const AIR_MK = /^mk\.(air_patrol|sweep|strike|sead|escort|recon|aew|tanker|ew_support)$/;

// Point 26.12: air logistics options (engine names, dictionary keys, default), in the engine's order.
const AIR_LOG = [['loadout', 'al.loadout', true], ['relief', 'al.relief', false], ['aar', 'al.aar', true], ['relief_pool', 'al.relief_pool', false]];

/** The configuration imposed on a platform of a mission's aircraft. */
function LoadoutSelect({ p, onPick }) {
  return html`<select value=${p.imposed == null ? '' : String(p.imposed)} onChange=${(e) => onPick(e.target.value)}>
    <option value="">${t('al.free')}</option>${p.loadouts.map((n, i) => {
      // Point 26.15: a configuration of another nation is greyed out (barred to every aircraft of
      // the platform in the mission) or marked (barred to some of them).
      const b = (p.barred || [])[i] || 0;
      return html`<option value=${String(i)} disabled=${b === 2 && p.imposed !== i} title=${b ? t(b === 2 ? 'al.barred_all' : 'al.barred_some') : ''}>${n}${b === 2 ? ` (${t('al.barred_tag')})` : b === 1 ? ` (${t('al.barred_some_tag')})` : ''}</option>`;
    })}</select>`;
}

/** Registry 48.4: altitude of a mission under way (m), applied on Enter (`sim_mission_area`). */
function AreaAltEdit({ m, onDone }) {
  const [val, setVal] = useState(String(Math.round(m.alt)));
  useEffect(() => setVal(String(Math.round(m.alt))), [m.id, m.alt]);
  const apply = () => {
    const a = Number(val);
    if (val.trim() === '' || !Number.isFinite(a)) { setVal(String(Math.round(m.alt))); return; }
    invoke('sim_mission_area', { seq: 0, id: m.id, lat: null, lon: null, radiusKm: null, alt: a })
      .then(() => onDone(t('mw.alt_set', m.name), false)).catch((e) => onDone(String(e), true));
  };
  return html`<span class="mw-alt"><input type="number" min="30" max="20000" step="100" value=${val} title=${t('mw.alt_tip')} aria-label=${t('card.ordered_alt')}
    onInput=${(e) => setVal(e.target.value)} onKeyDown=${(e) => { if (e.key === 'Enter') { e.preventDefault(); apply(); } else if (e.key === 'Escape') setVal(String(Math.round(m.alt))); }} /> m</span>`;
}

/** Point 26.12: air logistics of one of the player's missions: options inherit/on/off with the
 *  state in force, and the published configuration imposed per platform of its aircraft. */
function AirLogEdit({ m, noLoadouts = false }) {
  const a = m.airlog;
  const [msg, setMsg] = useState('');
  const setOpt = (option, on) => invoke('sim_air_logistics', { seq: 0, scope: 'mission', id: m.id, option, on }).then(() => setMsg(t('al.applied', m.name))).catch((e) => setMsg(String(e)));
  const setLo = (platform, v) => invoke('sim_mission_loadout', { seq: 0, id: m.id, platform, loadout: v === '' ? null : Number(v) }).then(() => setMsg(t('al.applied', m.name))).catch((e) => setMsg(String(e)));
  const opts = AIR_LOG.map((x, i) => [x, i]).filter(([[k]]) => (k !== 'relief' && k !== 'relief_pool') || a.standing);
  return html`<div class="airlog"><div class="lab">${t('al.title')}</div>
    <div class="ddom">${opts.map(([[k, l], i]) => html`<label class=${a.own[i] ? 'own' : ''} title=${t(`${l}_hint`)}><span>${t(l)}</span><b>${t(a.on[i] ? 'tac.is_on' : 'tac.is_off')}</b>
      <select value=${['inherit', 'on', 'off'][a.own[i]]} onChange=${(e) => setOpt(k, e.target.value)}>
        <option value="inherit">${t('al.inherit')}</option><option value="on">${t('tac.on')}</option><option value="off">${t('tac.off')}</option></select></label>`)}</div>
    ${a.standing && a.planned != null ? html`<div class="row"><span class="hint">${t('al.planned', a.planned, a.on_station)}</span></div>` : ''}
    ${noLoadouts ? '' : a.platforms.length ? html`<div class="lab">${t('al.imposed')}</div>${a.platforms.map((p) => html`<div class="row"><span class="k">${p.name}</span>
      <${LoadoutSelect} p=${p} onPick=${(v) => setLo(p.platform, v)} /></div>`)}`
      : html`<div class="row"><span class="hint">${t('al.no_catalog')}</span></div>`}
    ${msg ? html`<div class="row"><span class="hint">${msg}</span></div>` : ''}</div>`;
}

/** Point 7.12: flight plan of one of the player's air missions: one row per point (departure,
 *  initial point, transit, target or station points, egress, return) with the altitude, speed and
 *  throttle of the leg that starts from it, its length and time; edition on the map (move,
 *  insert, delete) and back to the plan the engine generates. */
const FP_THROTTLE = ['loiter', 'cruise', 'mil', 'ab'];
let FP_EDITING = null;
function FlightPlanEdit({ m, all }) {
  const p = m.fplan;
  const [msg, setMsg] = useState('');
  // Lot M31d (point 26.24 b): tanker missions a refuelling point may name.
  const tankers = (all || []).filter((x) => x.kind === 'mk.tanker' && (x.state === 'active' || x.state === 'waiting'));
  const [tk, setTk] = useState(null);
  const [editing, setEditing] = useState(FP_EDITING);
  useEffect(() => {
    if (!tauri) return undefined;
    const un = tauri.event.listen('fp_editing', (e) => { FP_EDITING = e.payload ? e.payload.id : null; setEditing(FP_EDITING); });
    return () => { un.then((f) => f()).catch(() => {}); };
  }, []);
  const send = (args) => invoke('sim_flight_plan', { seq: 0, id: m.id, ...args }).then(() => setMsg(t('fp.applied', m.name))).catch((e) => setMsg(String(e)));
  const setLeg = (w, i, alt, kt) => send({ op: 'leg', at: i, alt: alt == null ? null : Math.max(0, alt), speed: Math.max(1, kt) / KT });
  const toggle = () => tauri.event.emitTo('main', 'fp_edit', { id: m.id }).catch(() => {});
  const total = p.wps.reduce((a, w) => a + (w.kind === 'return' ? 0 : (w.leg_s || 0)), 0);
  const on = editing === m.id;
  return html`<div class="fplan"><div class="lab">${t('fp.title')} <span class=${`lk${p.custom ? ' chosen' : ''}`}>${t(p.custom ? 'fp.custom' : 'fp.generated')}</span></div>
    <table class="fpt"><thead><tr><th>#</th><th>${t('fp.point')}</th><th>${t('fp.pos')}</th><th>${t('fp.alt')}</th><th>${t('fp.speed')}</th><th>${t('fp.throttle')}</th><th>${t('fp.leg')}</th></tr></thead>
    <tbody>${p.wps.map((w, i) => {
      const last = w.kind === 'return';
      const dis = !p.editable || last;
      return html`<tr class=${w.movable ? 'mv' : ''}><td>${i}</td><td>${t(`fp.k.${w.kind}`)}${w.tanker ? html`<br /><small>${w.tanker[1]}</small>` : ''}</td>
        <td class="pos">${w.lat != null ? `${w.lat.toFixed(2)} ${w.lon.toFixed(2)}` : '—'}</td>
        <td>${last ? '—' : html`<input type="number" min="0" max="25000" step="100" disabled=${dis} placeholder=${t('fp.keep')} value=${w.alt == null ? '' : Math.round(w.alt)}
          onChange=${(e) => setLeg(w, i, e.target.value === '' ? null : Number(e.target.value), (w.speed || 0) * KT)} />`}</td>
        <td>${last ? '—' : html`<input type="number" min="20" max="2300" step="10" disabled=${dis} value=${Math.round((w.speed || 0) * KT)}
          onChange=${(e) => setLeg(w, i, w.alt, Number(e.target.value) || 1)} />`}</td>
        <td>${last || !w.bands ? (w.throttle ? t(`fp.th.${w.throttle}`) : '—') : html`<select disabled=${dis} value=${w.throttle} onChange=${(e) => setLeg(w, i, w.alt, w.bands[FP_THROTTLE.indexOf(e.target.value)] * KT)}>
          ${FP_THROTTLE.map((k, j) => html`<option value=${k}>${t(`fp.th.${k}`)} (${Math.round(w.bands[j] * KT)} ${t('fp.kt')})</option>`)}</select>`}</td>
        <td class="leg">${w.leg_km != null && !last ? `${Math.round(w.leg_km)} km · ${fmtLate(Math.round((w.leg_s || 0) * 100))}` : '—'}</td></tr>`;
    })}</tbody></table>
    <div class="row"><span class="hint">${t('fp.total', fmtLate(Math.round(total * 100)))}</span></div>
    ${p.timing ? (() => {
      // Lot M31d (point 26.24 a): the time on target the edits keep, or by how much it moved.
      const [planned, ref] = p.timing, shift = planned - ref;
      return Math.abs(shift) <= 30
        ? html`<div class="row"><span class="hint">${t('fp.timing_ok', fmtLate(Math.round(ref * 100)))}</span></div>`
        : html`<div class="row"><span class="warn">${t('fp.timing_off', `${shift > 0 ? '+' : '−'}${fmtLate(Math.round(Math.abs(shift) * 100))}`, fmtLate(Math.round(planned * 100)), fmtLate(Math.round(ref * 100)))}</span></div>`;
    })() : ''}
    ${p.editable ? html`<div class="row"><span class="seg"><button class=${on ? 'on' : ''} onClick=${toggle}>${t(on ? 'fp.edit_stop' : 'fp.edit_map')}</button>
      <button disabled=${!p.custom} onClick=${() => send({ op: 'reset' })}>${t('fp.reset')}</button></span></div>
      <div class="row"><span class="hint">${t(on ? 'fp.edit_hint' : 'fp.hint')} ${t('fp.timing_hint')}</span></div>
      ${p.refuel_at != null ? html`<div class="row">${tankers.length
        ? html`<span class="cut"><button onClick=${() => send({ op: 'refuel', at: p.refuel_at, tanker: tk ?? tankers[0].id })}>${t('fp.refuel_add')}</button></span>
          <span class="k">${t('fp.refuel_on')}</span><select value=${tk ?? tankers[0].id} onChange=${(e) => setTk(Number(e.target.value))}>${tankers.map((x) => html`<option value=${x.id}>${x.name}</option>`)}</select>`
        : html`<span class="hint">${t('fp.refuel_none')}</span>`}</div>
        ${tankers.length ? html`<div class="row"><span class="hint">${t('fp.refuel_hint')}</span></div>` : ''}` : ''}`
    : html`<div class="row"><span class="hint">${t('fp.escort')}</span></div>`}
    ${m.escort_jam != null ? html`<div class="row"><label title=${t('fp.escort_jam_hint')}><input type="checkbox" checked=${m.escort_jam}
        onChange=${(e) => invoke('sim_escort_jam', { seq: 0, id: m.id, on: e.target.checked }).then(() => setMsg(t('fp.applied', m.name))).catch((x) => setMsg(String(x)))} /> ${t('fp.escort_jam')}</label></div>
      <div class="row"><span class="hint">${t('fp.escort_jam_hint')}</span></div>` : ''}
    ${msg ? html`<div class="row"><span class="hint">${msg}</span></div>` : ''}</div>`;
}

/** Time picker in simulated time (point 7.14): date and time in the zone of the clock (Zulu or
 *  local, Options › Time), shown back as a date-time group; quick choices from now. Without a
 *  dated scenario, minutes from the start. `value` and `onChange`: ticks or null. */
function TotPicker({ value, now, onChange, disabled }) {
  const dated = ST.info && ST.info.start > 0;
  const toInput = (tk) => { const { d } = simTime(ST.info.start + tk / 100); return d.toISOString().slice(0, 16); };
  const fromInput = (s) => {
    const shifted = Date.parse(`${s}:00Z`) / 1000;
    if (!Number.isFinite(shifted)) return null;
    const unix = shifted - simTime(shifted).off * 60;
    return Math.max(0, Math.round((unix - ST.info.start) * 100));
  };
  const quick = (min) => onChange(Math.ceil((now + min * 6000) / 6000) * 6000);
  return html`<span class="totp">
    <label><input type="checkbox" disabled=${disabled} checked=${value != null} onChange=${(e) => onChange(e.target.checked ? Math.ceil((now + 60 * 6000) / 6000) * 6000 : null)} /> ${t('sp.tot_choose')}</label>
    ${value != null ? html`${dated
        ? html`<input type="datetime-local" step="60" disabled=${disabled} value=${toInput(value)} onChange=${(e) => { const x = fromInput(e.target.value); if (x != null) onChange(x); }} />`
        : html`<input type="number" min="0" step="5" disabled=${disabled} value=${Math.round(value / 6000)} onChange=${(e) => onChange(Math.max(0, Number(e.target.value) || 0) * 6000)} />`}
      <span class="seg">${[30, 60, 120].map((n) => html`<button disabled=${disabled} onClick=${() => quick(n)}>${t('sp.plus', n)}</button>`)}</span>
      <b class=${`dtg${value < now ? ' past' : ''}`}>${fmtDtg(value)}</b>` : ''}</span>`;
}

/** Badges of a mission's planning in its header: time on target, lateness, aircraft missing, flights. */
function planBadges(m) {
  const p = m.plan;
  if (!p) return '';
  return html`${p.tot_force != null ? html`<span class=${`lk tot${p.tot_chosen ? ' chosen' : ''}`} title=${`${t('sp.badge_tot_tip')} · ${t(p.tot_chosen ? 'sp.chosen' : 'sp.computed')}`}>${t('sp.badge_tot', fmtHm(p.tot_force))}</span>` : ''}${p.late != null ? html`<span class="lk late" title=${t('sp.late_tip')}>⚠ ${t('sp.late', fmtLate(p.late))}</span>` : ''}${p.missing > 0 ? html`<span class="lk miss">${t('sp.missing', p.missing)}</span>` : ''}${p.flight_size > 0 ? html`<span class="lk">${t('sp.badge_flights', p.flight_size)}</span>` : ''}${(m.launcher_units || []).length ? html`<span class="lk">${t('pl.launchers')} ${m.launcher_units.length}</span>` : ''}`;
}
/** Lot V0d: an electronic support's speed, times, links and jammers, after its kind. */
function ewText(ew) {
  const parts = [];
  if (ew.speed != null) parts.push(fmtSpd(ew.speed));
  if (ew.start != null) parts.push(t('ews.on_at', fmtHm(ew.start)));
  if (ew.stop != null) parts.push(t('ews.end_at', fmtHm(ew.stop)));
  if (ew.linked.length) parts.push(t('ews.linked', ew.linked.join(', ')));
  if (ew.jamming > 0) parts.push(t('ews.jamming', ew.jamming));
  return parts.length ? ` · ${parts.join(' · ')}` : '';
}
const hasPlanBadge = (m) => m.plan && (m.plan.tot_force != null || m.plan.late != null || m.plan.missing > 0 || m.plan.flight_size > 0 || (m.launcher_units || []).length > 0);

/** Planning of one of the player's missions (series 1): flights, launch threshold, chosen time on
 *  target of the mission and of its coordination group, launchers and their planned fire. */
function StrikePlanEdit({ m, v }) {
  const p = m.plan;
  const [fs, setFs] = useState(p.flight_size);
  const [ml, setMl] = useState(p.min_launch);
  const [tot, setTot] = useState(p.tot);
  const g = m.coord ? (v.group_tots || []).find((x) => x.name === m.coord) : null;
  const [gtot, setGtot] = useState(g ? g.tot : null);
  const [msg, setMsg] = useState('');
  const now = v.tick || 0;
  const air = AIR_MK.test(m.kind);
  const send = (args) => invoke('sim_strike_plan', { seq: 0, id: m.id, ...args }).then(() => setMsg(t('sp.applied', m.name))).catch((e) => setMsg(String(e)));
  // Lot P22: no Apply button; a change is sent once typing stops.
  const own = useDebounced(), group = useDebounced();
  const change = (patch) => {
    const n = { flightSize: fs, minLaunch: ml, tot, ...patch };
    setFs(n.flightSize); setMl(n.minLaunch); setTot(n.tot);
    own(() => send({ flightSize: n.flightSize, minLaunch: n.minLaunch, tot: m.strike ? n.tot : null }));
  };
  const clear = () => { setFs(0); setMl(0); setTot(null); own(() => send({ flightSize: 0, minLaunch: 0, tot: null }), true); };
  const sendGroup = (x) => invoke('sim_group_tot', { seq: 0, group: m.coord, tot: x }).then(() => setMsg(t('sp.group_applied', m.coord))).catch((e) => setMsg(String(e)));
  const changeGroup = (x) => { setGtot(x); group(() => sendGroup(x)); };
  const name = (id) => { const u = ST.meta.get(id); return u ? u.name : `#${id}`; };
  const byUnit = new Map();
  for (const l of m.launches || []) { if (!byUnit.has(l.unit)) byUnit.set(l.unit, []); byUnit.get(l.unit).push(l); }
  const launchers = [...new Set([...(m.launcher_units || []), ...byUnit.keys()])];
  return html`<div class="splan"><div class="lab">${t('sp.title')}</div>
    ${air ? html`<div class="row"><span class="k" title=${t('sp.flight_hint')}>${t('sp.flight_size')}</span><input type="number" min="0" max="48" step="1" value=${fs} onInput=${(e) => change({ flightSize: Math.max(0, Math.min(48, Math.round(Number(e.target.value) || 0))) })} /><span class="hint">${fs > 0 ? '' : t('sp.flight_hint')}</span></div>
      <div class="row"><span class="k" title=${t('sp.min_hint')}>${t('sp.min_launch')}</span><input type="number" min="0" max="96" step="1" value=${ml} onInput=${(e) => change({ minLaunch: Math.max(0, Math.min(96, Math.round(Number(e.target.value) || 0))) })} /><span class="hint">${ml > 0 ? '' : t('sp.min_hint')}</span></div>` : ''}
    ${m.strike ? html`<div class="row"><span class="k" title=${t('sp.tot_hint')}>${t('sp.tot')}</span><${TotPicker} value=${tot} now=${now} onChange=${(x) => change({ tot: x })} /></div>` : ''}
    ${m.strike ? html`<div class="row"><span class="k"></span><span class="hint">${p.tot_force != null ? t('sp.in_force', fmtDtg(p.tot_force), t(p.tot_chosen ? 'sp.chosen' : 'sp.computed')) : t('sp.none_yet')}</span>
      ${p.late != null ? html`<span class="lk late" title=${t('sp.late_tip')}>⚠ ${t('sp.late', fmtLate(p.late))}</span>` : ''}</div>` : ''}
    <div class="row"><span class="seg"><button onClick=${clear}>${t('sp.clear')}</button></span></div>
    ${m.standoff ? html`<${StandoffEdit} m=${m} setMsg=${setMsg} />` : ''}
    ${m.strike && m.coord ? html`<div class="row"><span class="k" title=${t('sp.group_hint')}>${t('sp.group_tot', m.coord)}</span><${TotPicker} value=${gtot} now=${now} onChange=${changeGroup} /></div>
      <div class="row"><span class="k"></span><span class="seg"><button onClick=${() => { setGtot(null); group(() => sendGroup(null), true); }}>${t('sp.clear')}</button></span><span class="hint">${t('sp.group_hint')}</span></div>` : ''}
    ${msg ? html`<div class="row"><span class="hint">${msg}</span></div>` : ''}
    ${launchers.length ? html`<div class="lab">${t('sp.launchers')}</div><ul class="lchs">${launchers.map((u) => {
      const ls = byUnit.get(u) || [];
      return html`<li><b onClick=${() => { selectUnits([u]); centre([u]); }}>${name(u)}</b>${ls.length ? ls.map((l) => html`<span class=${`fp${l.fired ? ' fired' : ''}${l.refused ? ' refused' : ''}`}>
          ${l.weapon} × ${l.rounds} → C${l.contact} · ${l.refused ? t('sp.refused') : l.fire_at != null ? `${l.fired ? `${t('sp.fired')} ${fmtHm(l.fire_at)}` : t('sp.fire_at', fmtHm(l.fire_at))} · ${t('sp.arrive', fmtHm(l.arrive))}` : t('sp.wait_tot')}</span>`)
        : html`<span class="fp none">${t('sp.no_launch')}</span>`}</li>`;
    })}</ul>` : ''}</div>`;
}
/** Lot P26: stand-off release of a strike mission: on or off, release distance (km) and the
 *  declared flight time of the munitions (minutes, optional, schedule only); sent at once (the
 *  numbers once typing stops), no Apply button. The aircraft fly to the release line, release
 *  there and turn home (strict policy). */
function StandoffEdit({ m, setMsg }) {
  const s0 = m.standoff;
  const [on, setOn] = useState(s0.on);
  const [km, setKm] = useState(s0.distance_km != null ? Math.round(s0.distance_km * 10) / 10 : Math.max(20, Math.round((m.radius_km || 0) * 3)));
  const [mn, setMn] = useState(s0.transit_min ? Math.round(s0.transit_min * 10) / 10 : null);
  const later = useDebounced();
  const send = (n) => invoke('sim_standoff', { seq: 0, id: m.id, on: n.on, distanceKm: n.on ? n.km : null, transitMin: n.on ? n.mn : null, policy: 'strict' })
    .then(() => setMsg(t(n.on ? 'so.applied' : 'so.removed', m.name))).catch((e) => setMsg(String(e)));
  const change = (patch, now = false) => {
    const n = { on, km, mn, ...patch };
    setOn(n.on); setKm(n.km); setMn(n.mn);
    if (n.on && !(n.km > 0)) { setMsg(t('so.err_distance')); return; }
    later(() => send(n), now);
  };
  return html`<div class="row"><span class="k" title=${t('so.hint')}>${t('so.title')}</span>
      <label><input type="checkbox" checked=${on} onChange=${(e) => change({ on: e.target.checked }, true)} /> ${t(on ? 'so.on' : 'so.off')}</label></div>
    ${on ? html`<div class="row"><span class="k">${t('so.distance')}</span><input type="number" min="1" max="2000" step="1" value=${km}
        onInput=${(e) => change({ km: Number(e.target.value) })} /></div>
      <div class="row"><span class="k" title=${t('so.transit_hint')}>${t('so.transit')}</span><input type="number" min="0" max="600" step="0.5" placeholder="—" value=${mn ?? ''}
        onInput=${(e) => change({ mn: e.target.value === '' ? null : Math.max(0, Number(e.target.value) || 0) })} /><span class="hint">${t('so.transit_hint')}</span></div>` : ''}
    <div class="row"><span class="k"></span><span class="hint">${t('so.hint')}</span></div>`;
}

/** Lot V0d (F-41): objective of the player's side a mission works towards, and whether it stops
 *  once that objective is decided (achieved: done; failed: cancelled) or continues. */
function ObjectiveEdit({ m, objectives }) {
  const [obj, setObj] = useState(m.objective);
  const [stop, setStop] = useState(m.objective_stop);
  const [msg, setMsg] = useState('');
  const send = (o, st) => invoke('sim_mission_objective', { seq: 0, id: m.id, objective: o, stop: st }).then(() => setMsg(t('mobj.applied', m.name))).catch((e) => setMsg(String(e)));
  return html`<div class="links"><div class="lab">${t('mobj.objective')}</div>
    <div class="row"><span class="k">${t('mobj.objective')}</span><select value=${obj ?? ''} onChange=${(e) => { const o = e.target.value === '' ? null : Number(e.target.value); setObj(o); send(o, stop); }}>
      <option value="">${t('mobj.none')}</option>${objectives.map((o) => html`<option value=${o.id}>${o.name}</option>`)}</select></div>
    ${obj != null ? html`<div class="row"><span class="k">${t('mobj.on_decided')}</span><span class="seg">
      <button class=${stop ? '' : 'on'} onClick=${() => { setStop(false); send(obj, false); }}>${t('mobj.continue')}</button>
      <button class=${stop ? 'on' : ''} onClick=${() => { setStop(true); send(obj, true); }}>${t('mobj.stop')}</button></span></div>` : ''}
    <div class="row"><span class="hint">${msg || t('mobj.hint')}</span></div></div>`;
}
const OBJ_STATUS = { pending: 'obj.pending', achieved: 'obj.achieved', failed: 'obj.failed' };

// ---- Missions and objectives window (lot P22): objectives | missions | the selected mission ------
const MW = { key: null };                    // shortcuts of the window, set while it is drawn
const MW_PENDING = 'storm.mw.pending';       // hand-off from the map window
const MW_AIR = ['air', 'any', 'log'];
const mkKey = (m) => m.kind.replace(/^mk\./, '');
const mkDomain = (kind) => (MISSION_KINDS.find((k) => k[0] === kind) || [])[1];
/** Does a mission kind pass the header filter (all, air, sea, ground)? */
const inDomain = (kind, f) => { const d = mkDomain(kind); return f === 'all' || d === 'any' || d === f || (d === 'log' && f === 'air'); };
/** "F-35A" out of "F-35A Lightning II"; a name without a digit is kept whole. */
const shortPlatform = (p) => { const w = String(p || '').split(' ')[0]; return /\d/.test(w) ? w : String(p || ''); };
function unitsText(ids) {
  const us = ids.map((id) => ST.meta.get(id) || {});
  const one = ids.length && us[0].domain === 'Air' && us.every((u) => u.platform === us[0].platform);
  return one ? `${ids.length} ${shortPlatform(us[0].platform)}` : t('mission.units', ids.length);
}
/** Lot P22b: state of an aircraft with no mission, from its activity in the roster: 'air', 'ready'
 *  (on the ground, on alert), 'turn' (turnaround) or 'base'. Before the first tick the orders that
 *  hold aircraft on the ground are not applied yet: one still at its base is only said to be there. */
function airState(r, at, tick) {
  if (r.task === 'task.awaiting_short') return 'ready';
  if (r.task === 'task.grounded_short') return 'turn';
  if (!tick && r.task === 'task.idle' && at && kmBetween([r.lat, r.lon], [at.lat, at.lon]) < 0.5) return 'base';
  return 'air';
}
/** Minutes before each aircraft in turnaround is ready: the roster has no time, the activity of the
 *  unit card gives it ("take-off in 12 min"); asked every 5 s. */
function useReadyMinutes(ids) {
  const [min, setMin] = useState({});
  const key = ids.join(',');
  useEffect(() => {
    if (!key) return undefined;
    let on = true;
    const ask = () => Promise.all(key.split(',').map(Number).map((id) => invoke('sim_unit', { id })
      .then((c) => { const x = c && /\d+/.exec(c.task); return [id, x ? Number(x[0]) : null]; }).catch(() => [id, null])))
      .then((list) => { if (on) setMin(Object.fromEntries(list)); });
    ask();
    const h = setInterval(ask, 5000);
    return () => { on = false; clearInterval(h); };
  }, [key]);
  return min;
}
/** Small drawing of a family of missions. */
function mkIcon(kind) {
  const d = mkDomain(kind);
  const shape = kind === 'strike' || kind === 'sead' ? html`<path d="M7 1L13 7L7 13L1 7Z" /><circle cx="7" cy="7" r="1.4" />`
    : kind === 'recon' ? html`<path d="M1 7C4 2 10 2 13 7C10 12 4 12 1 7Z" /><circle cx="7" cy="7" r="1.6" />`
    : kind === 'aew' || kind === 'tanker' || kind === 'ew_support' ? html`<path d="M2 10A6 6 0 0 1 12 10M7 10V4" />`
    : kind.startsWith('mine_') ? html`<circle cx="7" cy="7" r="3.5" /><path d="M7 1v2.5M7 10.5V13M1 7h2.5M10.5 7H13" />`
    : d === 'sea' ? html`<path d="M1 8H13L11 12H3ZM7 8V2L11 6H7" />`
    : d === 'ground' ? html`<path d="M1.5 3.5h11v7h-11zM1.5 3.5l11 7M12.5 3.5l-11 7" />`
    : d === 'log' ? html`<path d="M2 4h10v8H2zM2 7h10" />`
    : html`<ellipse cx="7" cy="7" rx="6" ry="3.5" />`;
  return html`<svg class="mw-ic" width="13" height="13" viewBox="0 0 14 14" aria-hidden="true">${shape}</svg>`;
}
const lockIcon = () => html`<svg class="mw-lock" width="10" height="11" viewBox="0 0 11 12" role="img" aria-label=${t('mw.scenario_obj')}><rect x="1" y="5" width="9" height="6.5" rx="1.5" /><path d="M3 5V3.5a2.5 2.5 0 0 1 5 0V5" /></svg>`;
const focusAt = (lat, lon) => tauri.event.emit('focus', { lat, lon }).catch(() => {});
const abortMission = (m) => { if (window.confirm(t('mission.cancel_confirm', m.name))) invoke('sim_mission_cancel', { seq: 0, id: m.id }).catch((e) => report('cancel', e)); };
/** A `sim_mission_new` of the window itself (no zone drawn on the map): every argument named. */
const missionNew = (args) => invoke('sim_mission_new', { seq: 0, lat: 0, lon: 0, radiusKm: 1, alt: null, domains: null, lead: null, fallbackLat: null, fallbackLon: null,
  lineLat: null, lineLon: null, depthM: null, ratio: null, shapeFrom: null, ...args });
function readPending(raw) {
  try {
    const p = JSON.parse(raw);
    return p && p.action && Date.now() - p.t < 10000 ? p : null;
  } catch { return null; }
}
/** A point in degrees and minutes ("54°36′N 018°12′E"). */
function fmtLatLon(lat, lon) {
  const dm = (v, w, p, n) => { const a = Math.abs(v); let d = Math.floor(a), m = Math.round((a - d) * 60); if (m === 60) { d += 1; m = 0; } return `${String(d).padStart(w, '0')}°${String(m).padStart(2, '0')}′${v >= 0 ? p : n}`; };
  return `${dm(lat, 2, 'N', 'S')} ${dm(lon, 3, 'E', 'W')}`;
}
function kmBetween(a, b) {
  const R = Math.PI / 180, dl = (b[0] - a[0]) * R, dn = (b[1] - a[1]) * R;
  const h = Math.sin(dl / 2) ** 2 + Math.cos(a[0] * R) * Math.cos(b[0] * R) * Math.sin(dn / 2) ** 2;
  return 12742 * Math.asin(Math.sqrt(h));
}

// ---- Package planner as a timeline (registry 48.10, mock-up B) -----------------------------------
// The middle column of the Missions and objectives window seen as a time axis: packages
// (coordination groups) as folding headers with their missions, standing missions apart, each
// mission a bar from its start to its end or time on target (dashed while waiting for aircraft or
// still on the ground). The diamond of a strike or SEAD is dragged by steps of 5 minutes to change
// its time on target, never before the earliest its aircraft can hold (hollow diamond); the
// diamond of a package moves all its missions together.
const TL_STEP = 30000;                       // 5 minutes in ticks
const TL_SPANS = [2, 4, 8, 12, 24];          // hours, besides automatic
const TL_STANDING = new Set(['air_patrol', 'aew', 'tanker', 'ew_support', 'recon', 'sea_patrol', 'asw_patrol', 'ground_defend', 'screen']);
const tlUp = (tk) => Math.ceil(tk / TL_STEP) * TL_STEP;
const tlRound = (tk) => Math.round(tk / TL_STEP) * TL_STEP;
function MissionTimeline({ v, missions, chosen, select, say }) {
  const sc = usePoll('sim_schedule', () => ({ god: false }), 2000);
  const [span, setSpan] = useState(0);       // 0: automatic
  const [shut, setShut] = useState({});      // folded packages
  const [drag, setDrag] = useState(null);    // { mid | group, at }
  const now = v.tick || 0;
  const sched = new Map(((sc && sc.missions) || []).map((s) => [s.id, s]));
  const gtot = (g) => { const x = (v.group_tots || []).find((y) => y.name === g); return x ? x.tot : null; };
  const strikeOf = (m) => live(m) && m.strike && m.plan;
  // Times of a mission: start, end (open when unknown), time on target, return, on the ground until.
  const times = (m) => {
    const s = sched.get(m.id), fl = s ? s.flights : [];
    const deps = fl.map((f) => f.depart).filter((x) => x != null);
    const backs = fl.map((f) => f.back).filter((x) => x != null);
    const tot = m.plan ? m.plan.tot_force : null;
    const start = m.started ?? (deps.length ? Math.min(...deps) : null);
    const ground = fl.length && !fl.some((f) => f.departed) && deps.length ? Math.min(...deps) : null;
    const until = s && s.tankers && s.tankers.length ? Math.max(...s.tankers.map((k) => k.until ?? 0)) || null : null;
    const end = m.strike ? tot ?? (backs.length ? Math.max(...backs) : null) : until ?? (backs.length ? Math.max(...backs) : null);
    const wait = m.state === 'waiting' || (m.plan && m.plan.missing > 0) || !m.units.length;
    return { start, ground, end, tot, back: m.strike && backs.length ? Math.max(...backs) : null, wait };
  };
  const shown = missions.filter(live);
  // Scale: the smallest span holding the times on target, earliest times and returns.
  const far = Math.max(0, ...shown.flatMap((m) => { const x = times(m); return [x.tot, x.back, m.plan && m.plan.earliest, m.strike ? x.end : null]; }).filter((x) => x != null).map((x) => x - now));
  const hours = span || TL_SPANS.find((h) => h * 360000 >= far * 1.12) || 24;
  const spanT = hours * 360000, t0 = Math.max(0, now - spanT * 0.04);
  const pc = (tk) => `${Math.round(Math.max(0, Math.min(1, (tk - t0) / spanT)) * 10000) / 100}%`;
  const step = [15, 30, 60, 120, 240].map((x) => x * 6000).find((x) => spanT / x <= 8) || 480 * 6000;
  const marks = [];
  for (let k = Math.ceil(t0 / step) * step; k <= t0 + spanT; k += step) marks.push(k);

  // Earliest acceptable time on target of a mission (not before now) and of a package.
  const floorOf = (m) => Math.max(now, (m.plan && m.plan.earliest) || 0);
  const pkgStrikes = (g) => shown.filter((m) => m.coord === g && strikeOf(m) && m.plan.tot_force != null);
  const pkgAnchor = (g) => gtot(g) ?? (pkgStrikes(g).length ? Math.min(...pkgStrikes(g).map((m) => m.plan.tot_force)) : null);
  // Apply a dragged time on target; a mission of a package whose time on target is chosen for the
  // package moves the package (the package's time on target is the one in force).
  const apply = (d) => {
    const err = (e) => say(String(e));
    if (d.group != null || (d.mid != null && gtot((missions.find((m) => m.id === d.mid) || {}).coord) != null)) {
      const g = d.group ?? missions.find((m) => m.id === d.mid).coord;
      const list = pkgStrikes(g), anchor = pkgAnchor(g);
      if (anchor == null) return;
      if (gtot(g) != null) {
        const min = tlUp(Math.max(now, ...list.map(floorOf)));
        const at = Math.max(d.at, min);
        if (at > d.at) say(t('mw.tl_snapped', fmtHm(at)));
        invoke('sim_group_tot', { seq: 0, group: g, tot: at }).catch(err);
        return;
      }
      const minDelta = Math.max(...list.map((m) => floorOf(m) - m.plan.tot_force));
      const at = Math.max(d.at, tlUp(anchor + minDelta)), delta = at - anchor;
      if (at > d.at) say(t('mw.tl_snapped', fmtHm(at)));
      Promise.all(list.map((m) => invoke('sim_strike_plan', { seq: 0, id: m.id, flightSize: m.plan.flight_size, minLaunch: m.plan.min_launch, tot: m.plan.tot_force + delta })))
        .catch(err);
      return;
    }
    const m = missions.find((x) => x.id === d.mid);
    if (!m || !strikeOf(m)) return;
    const min = tlUp(floorOf(m)), at = Math.max(d.at, min);
    if (at > d.at) say(t('mw.tl_snapped', fmtHm(at)));
    invoke('sim_strike_plan', { seq: 0, id: m.id, flightSize: m.plan.flight_size, minLaunch: m.plan.min_launch, tot: at })
      .catch(err);
  };
  const press = (e, what, from) => {
    if (e.button !== 0) return;
    e.preventDefault(); e.stopPropagation();
    const track = e.currentTarget.closest('.tl-track');
    if (!track) return;
    const r = track.getBoundingClientRect(), a = t0, sp = spanT;
    const tickAt = (x) => tlRound(a + ((x - r.left) / Math.max(1, r.width)) * sp);
    let last = { ...what, at: tlRound(from), moved: false };
    setDrag(last);
    const move = (ev) => { last = { ...what, at: tickAt(ev.clientX), moved: true }; setDrag(last); };
    const up = () => {
      window.removeEventListener('mousemove', move); window.removeEventListener('mouseup', up);
      setDrag(null);
      if (last.moved && last.at !== tlRound(from)) apply(last);
    };
    window.addEventListener('mousemove', move); window.addEventListener('mouseup', up);
  };
  // Time on target shown while a drag is under way (the package moves its missions together).
  const shownTot = (m) => {
    const tot = m.plan ? m.plan.tot_force : null;
    if (!drag || tot == null) return tot;
    if (drag.mid === m.id) return drag.at;
    const g = drag.group ?? (drag.mid != null && gtot((missions.find((x) => x.id === drag.mid) || {}).coord) != null ? missions.find((x) => x.id === drag.mid).coord : null);
    if (g != null && m.coord === g && strikeOf(m)) { const a = pkgAnchor(g); return a != null ? tot + drag.at - a : tot; }
    return tot;
  };

  const row = (m) => {
    const x = times(m), tot = shownTot(m), late = m.plan && m.plan.late != null;
    const a = Math.max(t0, x.start ?? now), mid = x.ground != null ? Math.max(a, x.ground) : a;
    const b = tot ?? x.end;
    const segs = [];
    if (x.wait) segs.push(html`<i class="tl-bar dash" style=${`left:${pc(a)};right:${b != null ? `calc(100% - ${pc(b)})` : '0'}`}></i>`);
    else {
      if (mid > a) segs.push(html`<i class="tl-bar dash" style=${`left:${pc(a)};width:calc(${pc(mid)} - ${pc(a)})`}></i>`);
      segs.push(html`<i class=${`tl-bar${b == null ? ' open' : ''}`} style=${`left:${pc(mid)};right:${b != null ? `calc(100% - ${pc(b)})` : '0'}`}></i>`);
    }
    if (m.strike && x.back != null && tot != null && x.back > tot) segs.push(html`<i class="tl-back" style=${`left:${pc(tot)};width:calc(${pc(x.back)} - ${pc(tot)})`}></i>`);
    const early = strikeOf(m) ? m.plan.earliest : null;
    const dragging = drag && shownTot(m) !== (m.plan && m.plan.tot_force);
    const tip = `${m.name} · ${t(m.kind)}${x.start != null ? ` · ${t('mw.started', fmtHm(x.start))}` : ''}${tot != null ? ` · ◆${fmtHm(tot)}` : ''}${early != null ? ` · ${t('mw.tl_earliest', fmtHm(early))}` : ''}${x.wait ? ` · ${t('mw.tl_waiting')}` : ''}`;
    return html`<div key=${m.id} data-mid=${m.id} class=${`tl-row${chosen === m.id ? ' sel' : ''}`} title=${tip} onClick=${() => select(m.id)}>
      <span class="tl-name">${mkIcon(mkKey(m))}<span>${m.name}</span></span>
      <span class="tl-track">${segs}
        ${early != null && early >= t0 && early <= t0 + spanT ? html`<i class=${`tl-early${dragging ? ' on' : ''}`} style=${`left:${pc(early)}`} title=${t('mw.tl_earliest', fmtHm(early))}></i>` : ''}
        ${tot != null && tot >= t0 && tot <= t0 + spanT ? html`<i class=${`tl-tot${late ? ' late' : ''}${strikeOf(m) ? ' drag' : ''}${dragging ? ' moving' : ''}`} style=${`left:${pc(tot)}`}
          title=${strikeOf(m) ? t('mw.tl_drag_tip') : ''} onMouseDown=${strikeOf(m) ? (e) => press(e, { mid: m.id }, m.plan.tot_force) : null}></i>` : ''}
        ${dragging && drag.mid === m.id ? html`<b class="tl-lab" style=${`left:${pc(tot)}`}>◆${fmtHm(tot)}</b>` : ''}</span></div>`;
  };
  const groups = [...new Set(shown.map((m) => m.coord).filter(Boolean))].sort();
  const pack = (g) => {
    const list = shown.filter((m) => m.coord === g);
    const anchor = pkgAnchor(g), at = drag && drag.group === g ? drag.at : anchor;
    const floor = pkgStrikes(g).length ? Math.max(...pkgStrikes(g).map((m) => m.plan.earliest || 0)) : 0;
    const open = !shut[g];
    return html`<div class="tl-pkg" key=${`g${g}`}>
      <div class="tl-row tl-head" onClick=${() => setShut({ ...shut, [g]: open })}>
        <span class="tl-name"><b>${open ? '▾' : '▸'}</b><span>⇄ ${t('mw.package', g)} · ${list.length}</span></span>
        <span class="tl-track">${at != null && at >= t0 && at <= t0 + spanT ? html`<i class=${`tl-tot pkg drag${drag && drag.group === g ? ' moving' : ''}`} style=${`left:${pc(at)}`} title=${t('mw.tl_pkg_tip')}
            onMouseDown=${(e) => press(e, { group: g }, anchor)} onClick=${(e) => e.stopPropagation()}></i>` : ''}
          ${drag && drag.group === g ? html`<b class="tl-lab" style=${`left:${pc(at)}`}>◆${fmtHm(at)}</b>` : ''}
          ${floor && drag && drag.group === g ? html`<i class="tl-early on" style=${`left:${pc(floor)}`}></i>` : ''}</span></div>
      ${open ? list.map(row) : ''}</div>`;
  };
  const standing = shown.filter((m) => !m.coord && TL_STANDING.has(mkKey(m)));
  const other = shown.filter((m) => !m.coord && !TL_STANDING.has(mkKey(m)));
  const sect = (key, list) => (list.length ? html`<div class="tl-pkg" key=${key}><div class="tl-row tl-head plain"><span class="tl-name"><span>${t(key)} · ${list.length}</span></span><span></span></div>${list.map(row)}</div>` : '');
  return html`<div class="tl">
    <div class="tl-tools"><span class="seg"><button class=${span === 0 ? 'on' : ''} onClick=${() => setSpan(0)}>${t('mw.tl_auto')}</button>${TL_SPANS.map((h) => html`<button class=${span === h ? 'on' : ''} onClick=${() => setSpan(h)}>${h} h</button>`)}</span></div>
    <div class="tl-row tl-axis"><span></span><span class="tl-track">${marks.map((k) => html`<i style=${`left:${pc(k)}`}>${fmtHm(k)}</i>`)}<b class="tl-nowl" style=${`left:${pc(now)}`}>${t('pl.now')}</b></span></div>
    <div class="tl-body"><div class="tl-grid"><span></span><span class="tl-track">${marks.map((k) => html`<i style=${`left:${pc(k)}`}></i>`)}<b style=${`left:${pc(now)}`}></b></span></div>
      ${groups.map(pack)}${sect('mw.tl_other', other)}${sect('mw.tl_standing', standing)}
      ${shown.length ? '' : html`<div class="empty">${t('mw.tl_none')}</div>`}</div>
    <div class="mw-note">${t('mw.tl_hint')}</div></div>`;
}

/** What is wrong with a mission, in words (empty: nothing). */
function missionAlerts(m, all) {
  const out = [];
  if (!live(m)) return out;
  if (m.plan && m.plan.late != null) out.push(t('sp.late', fmtLate(m.plan.late)));
  if (m.plan && m.plan.missing > 0) out.push(t('sp.missing', m.plan.missing));
  if (m.state === 'waiting' && !m.can_fire) out.push(waitText(m, all));
  if (m.state === 'active' && !m.units.length) out.push(t('mission.no_units'));
  return out;
}

function Missions() {
  useTick(1000);
  const v = usePoll('sim_plans', () => ({}), 1500);
  // P, 20/12/2026: a mission ordered while paused only exists at the next tick; say so.
  const clock = usePoll('sim_clock', () => ({}), 1000);
  const roster = usePoll('sim_roster', () => ({}), 2000);
  const bases = usePoll('sim_bases', () => ({ god: false }), 3000);
  const [refused, setRefused] = useState('');
  useEffect(() => { if (!refused) return undefined; const h = setTimeout(() => setRefused(''), 8000); return () => clearTimeout(h); }, [refused]);
  // The window: search, domain filter, objective filter, selected mission, popover ('m' or 'o').
  const [q, setQ] = useState('');
  const [fdom, setFdom] = useState('all');
  const [fobj, setFobj] = useState(null);
  const [chosen, setChosen] = useState(null);
  const [pop, setPop] = useState(null);
  const [showOld, setShowOld] = useState(false);
  const [phases, setPhases] = useState({});
  const [status, setStatus] = useState(false);
  const [pending, setPending] = useState(null);
  // Registry 48.10: the middle column as a list or as a timeline (kept between sessions).
  const [tlView, setTlView] = useState(() => { try { return localStorage.getItem('storm.mw.view') === 'timeline'; } catch { return false; } });
  const pickView = (x) => { setTlView(x); try { localStorage.setItem('storm.mw.view', x ? 'timeline' : 'list'); } catch { /* storage unavailable */ } };
  const scroll = useRef(false);
  const linkNext = useRef(null);             // objective to attach the next mission drawn to
  // Mission creation.
  const [kind, setKind] = useState('air_patrol');
  const [forObj, setForObj] = useState(null);
  // Registry 48.8: the point of the map the new mission was asked for (radial menu, point menu):
  // the zone drawn is centred there.
  const [at, setAt] = useState(null);
  const [alt, setAlt] = useState(6000);
  const [dom, setDom] = useState({ surface: true, land: true });
  const [assign, setAssign] = useState(true);
  const [lead, setLead] = useState(null);
  // Objective creation.
  const [okind, setOkind] = useState('hold');
  const [oval, setOval] = useState(100);
  const [ophase, setOphase] = useState(0);
  const [odom, setOdom] = useState({ air: true, surface: true, subsurface: true, land: true });
  const [omin, setOmin] = useState(120);
  // Registry 50.1: tolerance of « interdire » (enemy units allowed in the zone).
  const [otol, setOtol] = useState(0);
  // Registry 48.2: the objective being edited (fields of its form), or null.
  const [oedit, setOedit] = useState(null);
  const [over, setOver] = useState(null);
  // Lot V0d: electronic support form (station drawn as a zone or an axis, speed, times).
  const [ewAxis, setEwAxis] = useState(false);
  const [ewSpeed, setEwSpeed] = useState('');
  const [ewStart, setEwStart] = useState('');
  const [ewEnd, setEwEnd] = useState('');
  // Lot P10.98: resupply form (bases by index, rounds by weapon, rotations).
  const [rfrom, setRfrom] = useState(null);
  const [rto, setRto] = useState(null);
  const [rload, setRload] = useState({});
  const [rrep, setRrep] = useState(false);
  // Requirement F-30: mines and spacing of a minelaying mission, speed and loss threshold of a convoy.
  const [mcount, setMcount] = useState(20);
  const [mspace, setMspace] = useState(150);
  const [cspeed, setCspeed] = useState(10);
  const [closs, setCloss] = useState(50);
  // Requirement F-31: depth and ratio of a screen, mission a fire support supports.
  const [sdepth, setSdepth] = useState(2000);
  const [sratio, setSratio] = useState(3);
  const [sup, setSup] = useState(null);

  const sel = ST.ui.selected.filter((id) => { const m = ST.meta.get(id); return m && m.side === 0; });
  // Domains of the selected units: only the kinds they can fly or carry out are offered when the
  // selection is to be assigned (nothing selected: all).
  const selDomains = new Set(sel.map((id) => ({ Air: 'air', Surface: 'sea', Subsurface: 'sea', Ground: 'ground' })[ST.meta.get(id).domain]).filter(Boolean));
  const fits = (k) => {
    const d = mkDomain(k);
    if (!assign || !selDomains.size || d === 'any') return true;
    if (selDomains.has('air') && (MW_AIR.includes(d) || k === 'mine_lay')) return true;   // aircraft carry mines too
    return selDomains.has(d);
  };
  // Point 27.58: the altitude a mission is given is the one lit (strike and SEAD: 3,000 m by default).
  const pickKind = (k) => {
    const low = (x) => x === 'strike' || x === 'sead';
    setKind(k);
    if (k === 'aew' || k === 'ew_support') setAlt(9000); else if (low(k)) setAlt(STRIKE_ALT); else if (low(kind) && alt === STRIKE_ALT) setAlt(6000);
  };
  const kindNow = fits(kind) ? kind : MISSION_KINDS.map((k) => k[0]).find(fits) || kind;
  const openMission = (k = null, obj = null, point = null) => {
    linkNext.current = null;
    pickKind(k && fits(k) ? k : MISSION_KINDS.map((x) => x[0]).find((x) => (k ? x === k : fits(x))) || kindNow);
    if (k && !fits(k)) setAssign(false);
    setForObj(obj); setAt(point); setPop('m');
  };
  const openObjective = () => { setOphase(v ? v.phase : 0); setPop('o'); };

  MW.key = (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return false;
    if (e.key === 'Escape') { if (!pop) return false; setPop(null); return true; }
    const k = e.key.toLowerCase();
    if (k === 'n') { openMission(); return true; }
    if (k === 'o') { openObjective(); return true; }
    return false;
  };
  useEffect(() => () => { MW.key = null; }, []);

  const select = (id) => { setChosen(id); setStatus(false); };
  const reveal = (id) => { setQ(''); setFdom('all'); setFobj(null); select(id); scroll.current = true; };

  // Hand-off from the map window (lot P22).
  useEffect(() => {
    const take = (raw) => { const p = raw && readPending(raw); if (p) setPending(p); };
    try { take(localStorage.getItem(MW_PENDING)); } catch { /* storage unavailable */ }
    const f = (e) => { if (e.key === MW_PENDING) take(e.newValue); };
    window.addEventListener('storage', f);
    return () => window.removeEventListener('storage', f);
  }, []);

  /** A new strike on the zone of a mission (or at the point given); the engine names it. */
  const reattack = async (m, lat, lon) => {
    const la = lat ?? (m && m.lat), lo = lon ?? (m && m.lon);
    if (la == null || lo == null) return;
    try {
      // Registry 48.5: the zone of the mission repeated, its polygon and its target domains.
      const doms = m && m.domains && m.domains.length ? m.domains : null;
      const id = await missionNew({ kind: 'strike', lat: la, lon: lo, radiusKm: (m && m.radius_km) || 20, alt: m && m.alt != null ? m.alt : STRIKE_ALT,
        domains: doms, shapeFrom: m && m.poly && Math.abs(la - m.lat) + Math.abs(lo - m.lon) < 1e-6 ? m.id : null });
      if (m && m.objective != null) await invoke('sim_mission_objective', { seq: 0, id, objective: m.objective, stop: m.objective_stop });
      reveal(id);
    } catch (e) { setRefused(String(e)); report('mission', e); }
  };

  useEffect(() => {
    if (!pending || !v) return;
    const p = pending, m = p.id != null ? v.missions.find((x) => x.id === p.id) : null;
    setPending(null);
    if (p.action === 'edit' && p.id != null) { if (m && !live(m)) setShowOld(true); setPop(null); reveal(p.id); }
    else if (p.action === 'reattack') reattack(m, p.lat, p.lon);
    else if (p.action === 'new_mission') openMission(p.kind, null, p.lat != null && p.lon != null ? { lat: p.lat, lon: p.lon } : null);
    else if (p.action === 'new_objective') openObjective();
    try { localStorage.removeItem(MW_PENDING); } catch { /* storage unavailable */ }
  }, [pending, v]);

  // "Plan mission" (registry 48.5): the map window sends back the number of the mission drawn
  // with the ticket of the request (`mission_created`); that mission is attached to the objective.
  useEffect(() => {
    if (!tauri) return undefined;
    const un = tauri.event.listen('mission_created', (e) => {
      const l = linkNext.current, p = e.payload || {};
      if (!l || p.ticket !== l.ticket || p.id == null) return;
      linkNext.current = null;
      invoke('sim_mission_objective', { seq: 0, id: p.id, objective: l.obj, stop: false }).catch((x) => setRefused(String(x)));
      reveal(p.id);
    });
    return () => { un.then((f) => f()).catch(() => {}); };
  }, []);

  // Lot P22b: an escort or a fire support joins the package of the mission it follows. The link can
  // only be sent once the new mission exists (next tick).
  const joinNext = useRef([]);
  useEffect(() => {
    if (!v || !joinNext.current.length) return;
    joinNext.current = joinNext.current.filter(({ id, lead: l }) => {
      if (!v.missions.some((m) => m.id === id)) return true;
      const L = v.missions.find((m) => m.id === l);
      if (L && L.coord) invoke('sim_mission_links', { seq: 0, id, after: null, on: null, delayMin: null, takeUnits: null, cancelWith: null, coord: L.coord }).catch((e) => setRefused(String(e)));
      return false;
    });
  }, [v]);

  const missions = v ? v.missions : [];
  const current = missions.find((m) => m.id === chosen) || missions.find(live) || null;
  // The mission shown stays shown when others are created.
  useEffect(() => { if (chosen == null && current) setChosen(current.id); }, [chosen, current && current.id]);
  useEffect(() => {
    if (!scroll.current) return;
    const el = document.querySelector(`#missions .mw-row[data-mid="${chosen}"]`);
    if (el) { el.scrollIntoView({ block: 'nearest' }); scroll.current = false; }
  });

  // Aircraft with no mission, with their base and state.
  const busy = new Set(v ? v.missions.filter(live).flatMap((m) => m.units) : []);
  const baseOf = new Map();
  for (const b of bases || []) for (const a of b.aircraft) if (!baseOf.has(a.id)) baseOf.set(a.id, { base: b.name, lat: b.lat, lon: b.lon });
  const spare = (v ? roster || [] : []).filter((r) => r.domain === 'Air' && r.alive && !busy.has(r.id) && r.carried_by == null)
    .map((r) => ({ r, at: baseOf.get(r.id), state: airState(r, baseOf.get(r.id), v.tick) }));
  const readyIn = useReadyMinutes(spare.filter((x) => x.state === 'turn').slice(0, 60).map((x) => x.r.id));

  if (!v) return html`<div class="pane" id="missions"></div>`;
  const name = (id) => { const m = ST.meta.get(id); return m ? m.name : `#${id}`; };
  // P, 20/12/2026: an order the simulation refuses says why (ground mission to an aircraft…).
  // Lot P32 (P, TA-09): a unit has one mission; one assigned elsewhere leaves the one it had, said here.
  const missionOf = (id) => v.missions.find((m) => live(m) && m.units.includes(id));
  const movedFrom = (ids, mid) => ids.map((id) => [id, missionOf(id)]).filter(([, m]) => m && m.id !== mid);
  const each = (ids, args) => {
    if (args.kind === 'assign') {
      const to = v.missions.find((m) => m.id === args.mission);
      const moved = movedFrom(ids, args.mission);
      if (moved.length) setRefused(moved.slice(0, 3).map(([id, m]) => t('mission.reassigned', name(id), m.name, to ? to.name : `#${args.mission}`)).join(' · ') + (moved.length > 3 ? ' …' : ''));
    }
    for (const unit of ids) invoke('sim_order', { seq: 0, unit, ...args }).catch((e) => setRefused(String(e)));
  };
  // Drag and drop (lot P9.4): units onto a mission. Pointer events rather than HTML drag and drop,
  // which the web views of Windows and Linux treat differently: press on a chip, move over a
  // mission, release. A press without a move selects the units.
  const dragIds = (e, ids) => {
    if (e.button !== 0) return;
    e.preventDefault();
    const x0 = e.clientX, y0 = e.clientY;
    let moved = false, ghost = null;
    const at = (ev) => { const el = document.elementFromPoint(ev.clientX, ev.clientY); const m = el && el.closest('[data-mid]'); return m ? Number(m.dataset.mid) : null; };
    const move = (ev) => {
      if (!moved && Math.hypot(ev.clientX - x0, ev.clientY - y0) < 4) return;
      moved = true;
      if (!ghost) {
        ghost = document.createElement('div'); ghost.className = 'dragghost';
        // Lot P32: the missions the dragged units would leave.
        const from = [...new Set(ids.map((id) => missionOf(id)).filter(Boolean).map((m) => m.name))];
        ghost.textContent = (ids.length > 1 ? t('mission.drag_all', ids.length) : name(ids[0])) + (from.length ? ` · ${t('mission.drag_from', from.join(', '))}` : '');
        document.body.appendChild(ghost);
      }
      ghost.style.left = `${ev.clientX + 12}px`; ghost.style.top = `${ev.clientY + 8}px`; setOver(at(ev));
    };
    const up = (ev) => {
      window.removeEventListener('mousemove', move); window.removeEventListener('mouseup', up);
      if (ghost) ghost.remove();
      setOver(null);
      if (!moved) { selectUnits(ids); return; }
      const mid = at(ev);
      const m = mid != null && v.missions.find((x) => x.id === mid);
      if (m && live(m)) { each(ids, { kind: 'assign', mission: mid }); select(mid); }
    };
    window.addEventListener('mousemove', move); window.addEventListener('mouseup', up);
  };
  const assignLater = (id) => { if (assign && sel.length) setTimeout(() => each(sel, { kind: 'assign', mission: id }), 300); };
  const created = async (id) => {
    assignLater(id);
    if (forObj != null) await invoke('sim_mission_objective', { seq: 0, id, objective: forObj, stop: false }).catch((e) => setRefused(String(e)));
    setPop(null); reveal(id);
  };

  // ---- creation of a mission ----
  const air = mkDomain(kindNow) === 'air' && kindNow !== 'escort';
  const draw = () => {
    const k = kindNow;
    const spec = { kind: k, assign, alt: air ? alt : null, domains: k === 'strike' ? Object.keys(dom).filter((d) => dom[d]) : null,
      count: k === 'mine_lay' ? mcount : null, spacing: k === 'mine_lay' ? mspace : null, speedKt: k === 'convoy' ? cspeed : null, lossPct: k === 'convoy' ? closs : null,
      depthM: k === 'screen' ? sdepth : null, ratio: k === 'screen' ? sratio : null, at, ticket: null };
    if (k === 'ew_support') {
      const num = (x) => (x === '' || !Number.isFinite(Number(x)) ? null : Number(x));
      Object.assign(spec, { axis: ewAxis, speedKt: num(ewSpeed), startInMin: num(ewStart), endInMin: num(ewEnd) });
    }
    spec.ticket = `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
    linkNext.current = forObj == null ? null : { obj: forObj, ticket: spec.ticket };
    tauri.event.emitTo('main', 'draw_mission', spec).catch((e) => report('draw', e));
    invoke('ui_focus_main').catch(() => {});
    setPop(null);
  };
  // Escort (lot P9.4): no zone, it follows the aircraft of the mission it escorts.
  const leads = v.missions.filter((m) => m.state === 'active' && m.lead == null && /^mk\.(air_patrol|sweep|strike|sead|recon|aew|tanker|ew_support)$/.test(m.kind));
  // Requirement F-31: a fire support follows a mission of the side (not another support).
  const supported = v.missions.filter((m) => live(m) && m.kind !== 'mk.support');
  const follow = async (k, l) => {
    if (l == null) return;
    try {
      const id = await missionNew({ kind: k, lead: l });
      joinNext.current.push({ id, lead: l });
      await created(id);
    } catch (e) { setRefused(String(e)); report('mission', e); }
  };
  // Lot P10.98: resupply.
  const rbases = v.bases || [];
  const from = rfrom ?? (rbases[0] && rbases[0].index);
  const to = rto != null && rto !== from ? rto : (rbases.find((b) => b.index !== from) || {}).index;
  const src = rbases.find((b) => b.index === from) || { stock: [] };
  const items = Object.entries(rload).map(([w, n]) => [Number(w), n]).filter(([w, n]) => n > 0 && src.stock.some((r) => r.weapon === w));
  const resupply = async () => {
    try {
      const id = await invoke('sim_resupply_new', { seq: 0, from, to, items, repeat: rrep });
      setRload({});
      await created(id);
    } catch (e) { setRefused(String(e)); report('resupply', e); }
  };
  const resupplyForm = () => {
    if (rbases.length < 2) return html`<div class="row"><span class="hint">${t('log.need_two_bases')}</span></div>`;
    return html`<div class="row"><span class="k">${t('log.from')}</span><select value=${from} onChange=${(e) => { setRfrom(Number(e.target.value)); setRload({}); }}>${rbases.map((b) => html`<option value=${b.index}>${b.name}</option>`)}</select>
        <span class="k">${t('log.to')}</span><select value=${to} onChange=${(e) => setRto(Number(e.target.value))}>${rbases.filter((b) => b.index !== from).map((b) => html`<option value=${b.index}>${b.name}</option>`)}</select></div>
      ${src.stock.length ? html`<table class="stock">${src.stock.map((r) => html`<tr><td>${r.name}</td><td class="n">${n0(r.count)}</td>
          <td><input type="number" min="0" max=${r.count} step="1" value=${rload[r.weapon] || 0} onInput=${(e) => setRload({ ...rload, [r.weapon]: Math.max(0, Math.min(r.count, Number(e.target.value) || 0)) })} /></td></tr>`)}</table>`
        : html`<div class="row"><span class="hint">${t('log.empty_stock')}</span></div>`}
      <div class="row"><label><input type="checkbox" checked=${rrep} onChange=${(e) => setRrep(e.target.checked)} /> ${t('log.repeat')}</label></div>
      <div class="row"><span class="hint">${t('log.how')}</span></div>`;
  };
  const kindForm = () => {
    const k = kindNow;
    return html`
      ${air ? html`<div class="row"><span class="k">${t('card.ordered_alt')}</span><span class="seg">${(k === 'strike' ? STRIKE_ALTS : AIR_ALTS).map((a) => html`<button class=${alt === a ? 'on' : ''} onClick=${() => setAlt(a)}>${n0(a)}\u00a0m</button>`)}</span></div>` : ''}
      ${k === 'strike' ? html`<div class="row"><span class="k">${t('mission.targets')}</span>
        <label><input type="checkbox" checked=${dom.surface} onChange=${(e) => setDom({ ...dom, surface: e.target.checked })} /> ${t('dom.surface')}</label>
        <label><input type="checkbox" checked=${dom.land} onChange=${(e) => setDom({ ...dom, land: e.target.checked })} /> ${t('dom.ground')}</label></div>` : ''}
      ${k === 'mine_lay' ? html`<div class="row"><span class="k">${t('nav.count')}</span><input type="number" min="1" max="500" step="1" value=${mcount} onInput=${(e) => setMcount(Math.max(1, Math.min(500, Number(e.target.value) || 1)))} />
        <span class="k">${t('nav.spacing')}</span><input type="number" min="50" max="2000" step="50" value=${mspace} onInput=${(e) => setMspace(Math.max(50, Math.min(2000, Number(e.target.value) || 150)))} /></div>` : ''}
      ${k === 'convoy' ? html`<div class="row"><span class="k">${t('nav.speed')}</span><input type="number" min="1" max="40" step="1" value=${cspeed} onInput=${(e) => setCspeed(Math.max(1, Math.min(40, Number(e.target.value) || 10)))} />
        <span class="k" title=${t('nav.loss_hint')}>${t('nav.loss')}</span><input type="number" min="0" max="100" step="5" value=${closs} onInput=${(e) => setCloss(Math.max(0, Math.min(100, Number(e.target.value) || 0)))} /></div>` : ''}
      ${k === 'mine_hunt' || k === 'mine_sweep' || k === 'convoy' || k === 'mine_lay' ? html`<div class="row"><span class="hint">${t(`nav.how_${k}`)}</span></div>` : ''}
      ${k === 'ew_support' ? html`<div class="row"><span class="k">${t('ews.shape')}</span><span class="seg"><button class=${ewAxis ? '' : 'on'} onClick=${() => setEwAxis(false)}>${t('ews.zone')}</button><button class=${ewAxis ? 'on' : ''} onClick=${() => setEwAxis(true)}>${t('ews.axis')}</button></span></div>
        <div class="row"><span class="k">${t('ews.speed')}</span><input type="number" min="0" max="800" step="10" placeholder="—" title=${t('ews.speed_hint')} value=${ewSpeed} onInput=${(e) => setEwSpeed(e.target.value)} /></div>
        <div class="row"><span class="k">${t('ews.start')}</span><input type="number" min="0" step="5" placeholder="—" value=${ewStart} onInput=${(e) => setEwStart(e.target.value)} />
          <span class="k">${t('ews.end')}</span><input type="number" min="0" step="15" placeholder="—" value=${ewEnd} onInput=${(e) => setEwEnd(e.target.value)} /></div>
        <div class="row"><span class="hint">${t('ews.times_hint')}</span></div>` : ''}
      ${k === 'screen' ? html`<div class="row"><span class="k" title=${t('land.depth_hint')}>${t('land.depth')}</span><input type="number" min="0" max="20000" step="500" value=${sdepth} onInput=${(e) => setSdepth(Math.max(0, Math.min(20000, Number(e.target.value) || 0)))} />
        <span class="k" title=${t('land.ratio_hint')}>${t('land.ratio')}</span><input type="number" min="0.5" max="20" step="0.5" value=${sratio} onInput=${(e) => setSratio(Math.max(0.5, Math.min(20, Number(e.target.value) || 3)))} /></div>` : ''}
      ${k === 'resupply' ? resupplyForm() : k === 'support' ? html`<div class="row"><span class="k">${t('land.supported')}</span>${supported.length
          ? html`<select value=${sup ?? supported[0].id} onChange=${(e) => setSup(Number(e.target.value))}>${supported.map((m) => html`<option value=${m.id}>${m.name}</option>`)}</select>`
          : html`<span class="hint">${t('land.no_supported')}</span>`}</div>
          <div class="row"><span class="hint">${t('land.how_support')}</span></div>`
        : k === 'escort' ? html`<div class="row"><span class="k">${t('mission.escorted')}</span>${leads.length
          ? html`<select value=${lead ?? leads[0].id} onChange=${(e) => setLead(Number(e.target.value))}>${leads.map((m) => html`<option value=${m.id}>${m.name}</option>`)}</select>`
          : html`<span class="hint">${t('mission.no_lead')}</span>`}</div>`
        : html`<div class="row"><span class="hint">${t(k === 'ground_delay' ? 'mission.draw_how_delay' : k === 'convoy' ? 'mission.draw_how_convoy' : k === 'screen' ? 'land.draw_how_screen' : k === 'ew_support' && ewAxis ? 'ews.draw_axis_how' : 'mission.draw_how')}</span></div>`}`;
  };
  const missionPop = () => {
    const main = kindNow === 'resupply' ? html`<button class="mw-gold" disabled=${!items.length || items.length > 4} onClick=${resupply}>${t('log.create')}</button>`
      : kindNow === 'support' ? html`<button class="mw-gold" disabled=${!supported.length} onClick=${() => follow('support', sup ?? (supported[0] && supported[0].id))}>${t('land.create_support')}</button>`
      : kindNow === 'escort' ? html`<button class="mw-gold" disabled=${!leads.length} onClick=${() => follow('escort', lead ?? (leads[0] && leads[0].id))}>${t('mission.create_escort')}</button>`
      : html`<button class="mw-gold" disabled=${!fits(kindNow)} onClick=${draw}>${t('mission.draw')}</button>`;
    const target = forObj != null && v.objectives.find((o) => o.id === forObj);
    return html`<div class="mw-pop mw-popm">
      <div class="mw-pophd"><b>${t('mission.new')}</b>${target ? html`<span>◎ ${target.name}</span>` : ''}${at ? html`<span class="mw-at" title=${t('mission.at_hint')}>⌖ ${fmtLatLon(at.lat, at.lon)}
        <button class="mw-ico" title=${t('mission.at_clear')} aria-label=${t('mission.at_clear')} onClick=${() => setAt(null)}>✕</button></span>` : ''}</div>
      <div class="mw-kinds">${[['mw.dom.air', ['air', 'any']], ['mw.dom.sea', ['sea']], ['mw.dom.land', ['ground', 'log']]].map(([label, ds]) => html`
        <div class="mw-kgrp">${t(label)}</div>${MISSION_KINDS.filter(([, d]) => ds.includes(d)).map(([k]) => html`<button class=${kindNow === k ? 'on' : ''} disabled=${!fits(k)} onClick=${() => pickKind(k)}>${t(`mk.${k}`)}</button>`)}`)}</div>
      <div class="mw-form">${kindForm()}</div>
      <div class="mw-popft"><label><input type="checkbox" checked=${assign} onChange=${(e) => setAssign(e.target.checked)} /> ${t('mission.assign_selection', sel.length)}</label>
        <div>${main}<button class="mw-btn" onClick=${() => setPop(null)}>${t('mw.cancel')}</button></div></div></div>`;
  };

  // ---- objectives ----
  // Objectives (lot P9.4): a zone drawn on the map, the selection to protect, or a duration.
  const zoneObj = (PLAYER_OBJ_KINDS.find((k) => k[0] === okind) || [])[1];
  const newObjective = () => {
    const base = { seq: 0, kind: okind, value: oval, phase: ophase, domains: okind === 'deny' ? Object.keys(odom).filter((k) => odom[k]) : null, allowed: okind === 'deny' ? otol : null };
    if (zoneObj) {
      tauri.event.emitTo('main', 'draw_objective', { objective: okind, value: oval, phase: ophase, domains: base.domains, allowed: base.allowed }).catch((e) => report('draw', e));
      invoke('ui_focus_main').catch(() => {});
    } else if (okind === 'protect') for (const unit of sel) invoke('sim_objective_new', { ...base, lat: null, lon: null, radiusKm: null, unit, minutes: null }).catch((e) => setRefused(String(e)));
    else invoke('sim_objective_new', { ...base, lat: null, lon: null, radiusKm: null, unit: null, minutes: omin }).catch((e) => setRefused(String(e)));
    setPop(null);
  };
  const objectivePop = () => html`<div class="mw-pop mw-popo">
    <div class="mw-pophd"><b>${t('obj.new')}</b></div>
    <div class="mw-okinds">${PLAYER_OBJ_KINDS.map(([k]) => html`<button class=${okind === k ? 'on' : ''} onClick=${() => setOkind(k)}>${t(`obj.${k}`)}</button>`)}</div>
    <div class="row"><span>${t('obj.value_k')}</span><input type="number" min="0" max="1000" step="10" value=${oval} onInput=${(e) => setOval(Number(e.target.value) || 0)} />
      <span>${t('obj.phase_k')}</span><input type="number" min="0" max="9" value=${ophase} onInput=${(e) => setOphase(Math.max(0, Number(e.target.value) || 0))} /></div>
    <div class="mw-ospec">${okind === 'deny' ? html`${OBJ_DOMS.map(([k, l]) => html`<label><input type="checkbox" checked=${odom[k]} onChange=${(e) => setOdom({ ...odom, [k]: e.target.checked })} /> ${t(l)}</label>`)}
        <label title=${t('obj.allowed_hint')}>${t('obj.allowed')} <input type="number" min="0" max="1000" step="1" value=${otol} onInput=${(e) => setOtol(Math.max(0, Math.min(1000, Math.round(Number(e.target.value) || 0))))} /></label>`
      : okind === 'endure' ? html`<label>${t('obj.minutes')} <input type="number" min="1" step="15" value=${omin} onInput=${(e) => setOmin(Math.max(1, Number(e.target.value) || 1))} /></label>`
      : html`<span class="hint">${t(`mw.obj_desc.${okind}`)}</span>`}</div>
    <div class="mw-popft"><div><button class="mw-gold" disabled=${okind === 'protect' && !sel.length} onClick=${newObjective}>${t(zoneObj ? 'obj.draw' : okind === 'protect' ? 'obj.protect_sel' : 'obj.create', sel.length)}</button>
      <button class="mw-btn" onClick=${() => setPop(null)}>${t('mw.cancel')}</button></div></div></div>`;

  const needle = q.trim().toLowerCase();
  const hit = (x) => !needle || x.name.toLowerCase().includes(needle);
  const served = (o) => (o.missions || []).map((id) => v.missions.find((x) => x.id === id)).filter(Boolean);
  // Registry 48.2: edit an objective (value, phase, zone or unit, tolerance, duration); it keeps
  // its kind. The zone is redrawn on the map, or its radius changed here.
  const startEdit = (o) => setOedit({ id: o.id, value: o.value, phase: o.phase, radius: o.zone ? Math.round(o.zone[2] * 10) / 10 : null, /* registry 53.11: shown to 0.1 km */ allowed: o.allowed, minutes: o.minutes != null ? Math.max(1, Math.round(o.minutes)) : null, unit: null });
  const editArgs = (o, f) => ({ seq: 0, id: o.id, value: f.value, phase: f.phase,
    ...(o.zone && f.radius != null && Math.abs(f.radius - Math.round(o.zone[2] * 10) / 10) > 1e-6 ? { lat: o.zone[0], lon: o.zone[1], radiusKm: f.radius } : { lat: null, lon: null, radiusKm: null }),
    unit: f.unit, allowed: o.allowed != null && f.allowed !== o.allowed ? f.allowed : null,
    minutes: o.minutes != null && f.minutes !== Math.max(1, Math.round(o.minutes)) ? f.minutes : null });
  const applyEdit = (o) => { invoke('sim_objective_edit', editArgs(o, oedit)).then(() => setOedit(null)).catch((x) => setRefused(String(x))); };
  const redrawZone = (o) => {
    const f = oedit;
    tauri.event.emitTo('main', 'draw_objective', { objective: o.kind.replace(/^obj\./, ''), reedit: { id: o.id, value: f.value, phase: f.phase, allowed: o.allowed != null && f.allowed !== o.allowed ? f.allowed : null } }).catch((e) => report('draw', e));
    invoke('ui_focus_main').catch(() => {});
    setOedit(null);
  };
  const editForm = (o) => {
    const f = oedit, set = (x) => setOedit({ ...f, ...x });
    const num = (e, lo, hi, d) => Math.max(lo, Math.min(hi, Number(e.target.value) || d));
    const one = sel.length === 1 ? sel[0] : null;
    return html`<div class="mw-oedit" onClick=${(e) => e.stopPropagation()}>
      <div class="row"><span>${t('obj.value_k')}</span><input type="number" min="0" max="1000" step="10" value=${f.value} onInput=${(e) => set({ value: num(e, 0, 1000, 0) })} />
        <span>${t('obj.phase_k')}</span><input type="number" min="0" max="9" value=${f.phase} onInput=${(e) => set({ phase: Math.round(num(e, 0, 99, 0)) })} /></div>
      ${f.radius != null ? html`<div class="row"><span>${t('obj.radius_k')}</span><input type="number" min="0.5" max="500" step="0.5" value=${f.radius} onInput=${(e) => set({ radius: num(e, 0.5, 500, 0.5) })} />
        <button class="mw-btn" onClick=${() => redrawZone(o)}>${t('obj.redraw')}</button></div>` : ''}
      ${f.allowed != null ? html`<div class="row"><span title=${t('obj.allowed_hint')}>${t('obj.allowed')}</span><input type="number" min="0" max="1000" step="1" value=${f.allowed} onInput=${(e) => set({ allowed: Math.round(num(e, 0, 1000, 0)) })} /></div>` : ''}
      ${f.minutes != null ? html`<div class="row"><span>${t('obj.minutes_left')}</span><input type="number" min="1" step="15" value=${f.minutes} onInput=${(e) => set({ minutes: Math.round(num(e, 1, 10080, 1)) })} /></div>` : ''}
      ${o.unit != null ? html`<div class="row"><label><input type="checkbox" disabled=${one == null || one === o.unit} checked=${f.unit != null} onChange=${(e) => set({ unit: e.target.checked ? one : null })} /> ${t('obj.protect_this')}</label></div>` : ''}
      <div class="row"><i></i><button class="mw-gold sm" onClick=${() => applyEdit(o)}>${t('obj.apply')}</button><button class="mw-btn" onClick=${() => setOedit(null)}>${t('mw.cancel')}</button></div></div>`;
  };
  const objRow = (o) => {
    const ms = served(o);
    const orphan = o.status === 'pending' && !(o.served ?? ms.some(live));
    return html`<div key=${o.id} class=${`mw-obj ${o.status}${fobj === o.id ? ' filter' : ''}${current && current.objective === o.id ? ' hl' : ''}`}
        onClick=${() => setFobj(fobj === o.id ? null : o.id)} title=${t('mw.filter_hint')}>
      <div class="mw-line">${o.own ? '' : lockIcon()}<b>${o.name}</b>${o.own ? html`<span class="mw-pill mine">${t('mw.mine')}</span>` : ''}<i></i>
        ${o.zone ? html`<button class="mw-ico" title=${t('mw.locate')} aria-label=${t('mw.locate')} onClick=${(e) => { e.stopPropagation(); focusAt(o.zone[0], o.zone[1]); }}>⌖</button>` : ''}
        ${o.own ? html`<button class="mw-ico" title=${t('obj.edit')} aria-label=${t('obj.edit')} onClick=${(e) => { e.stopPropagation(); if (oedit && oedit.id === o.id) setOedit(null); else startEdit(o); }}>✎</button>` : ''}
        ${o.own ? html`<button class="mw-ico rm" title=${t('obj.remove')} aria-label=${t('obj.remove')} onClick=${(e) => { e.stopPropagation(); invoke('sim_objective_remove', { seq: 0, id: o.id }).catch((x) => setRefused(String(x))); if (fobj === o.id) setFobj(null); }}>✕</button>` : ''}</div>
      <div class="mw-sub">${t(o.kind)} · ${t('obj.value', n0(o.value))} · <span class=${`st ${o.status}`}>${t(OBJ_STATUS[o.status])}</span></div>
      ${objProgress(o) ? html`<div class="mw-sub mw-prog">${objProgress(o)}</div>` : ''}
      ${oedit && oedit.id === o.id ? editForm(o) : ''}
      ${ms.length ? html`<div class="mw-sub">${ms.map((m) => html`<button class=${`mw-ref${live(m) ? '' : ' ended'}`} onClick=${(e) => { e.stopPropagation(); if (!live(m)) setShowOld(true); reveal(m.id); }}>${m.name}${m.objective_stop ? ' ⏹' : ''}</button>`)}</div>` : ''}
      ${orphan ? html`<div class="mw-line mw-orphan"><span>⚠ ${t('mw.no_mission_serves')}</span><i></i>
        <button class="mw-gold sm" onClick=${(e) => { e.stopPropagation(); openMission('strike', o.id); }}>${t('mw.plan_mission')}</button></div>` : ''}</div>`;
  };
  const objs = v.objectives.filter(hit);
  const phaseList = [...new Set(objs.map((o) => o.phase))].sort((a, b) => a - b);
  const openPhase = phaseList.includes(v.phase) ? v.phase : phaseList[0];
  const objectives = html`<div class="mw-col mw-cobj">
    <div class="mw-colhd"><span>${t('mission.objectives')} · ${objs.length}</span><button class="mw-gold sm" title=${t('mw.key_o')} onClick=${openObjective}>${t('mw.add_objective')}</button></div>
    ${phaseList.length ? phaseList.map((p) => {
      const list = objs.filter((o) => o.phase === p);
      const open = !!needle || (phases[p] ?? p === openPhase) || list.some((o) => current && current.objective === o.id);
      return html`<div class="mw-box" key=${p}><div class="mw-boxhd click" onClick=${() => setPhases({ ...phases, [p]: !open })}>
          <span>${t('mission.phase', p)}${p === v.phase ? ` · ${t('mw.current')}` : ''}${open ? '' : ` · ${list.length}`}</span><i></i><span>${open ? '▾' : '▸'}</span></div>
        ${open ? list.map(objRow) : ''}</div>`;
    }) : html`<div class="empty">${t('obj.none')}</div>`}
    ${v.objectives.length ? html`<div class="mw-note">${t('mw.filter_hint')}</div>` : ''}</div>`;

  // ---- missions ----
  const shown = v.missions.filter((m) => hit(m) && inDomain(mkKey(m), fdom) && (fobj == null || m.objective === fobj));
  const running = shown.filter(live);
  const ended = shown.filter((m) => !live(m));
  const groups = [...new Set(running.map((m) => m.coord).filter(Boolean))].sort();
  const lone = running.filter((m) => !m.coord);
  const now = v.tick || 0;
  const row = (m) => {
    const tot = m.plan && m.plan.tot_force;
    const alerts = missionAlerts(m, v.missions);
    const done = tot != null && m.started != null && tot > m.started ? Math.max(0, Math.min(1, ((m.ended ?? now) - m.started) / (tot - m.started))) : null;
    return html`<div key=${m.id} data-mid=${m.id} class=${`mw-row ${m.state}${current && current.id === m.id ? ' sel' : ''}${over === m.id ? ' dropping' : ''}`}
        title=${`${t(m.kind)}${m.state === 'waiting' ? ` · ${waitText(m, v.missions)}` : ''}${alerts.length ? ` · ${alerts.join(' · ')}` : ''}`} onClick=${() => select(m.id)}>
      ${mkIcon(mkKey(m))}<span class="nm">${m.name}</span>
      <span class=${`mw-pill ${m.state}${alerts.length ? ' alert' : ''}`}>${t(STATE_KEY[m.state])}</span>
      <span class="un" title=${unitsText(m.units)}>${unitsText(m.units)}</span>
      <span class="tm">${live(m) ? html`${m.started != null ? fmtHm(m.started) : ''}${tot != null ? html`${m.started != null ? ' · ' : ''}<b title=${t('sp.tot')}>◆${fmtHm(tot)}</b>` : ''}` : m.ended != null ? fmtHm(m.ended) : ''}</span>
      <span class="bar">${done != null ? html`<i style=${`width:${Math.round(done * 100)}%`}></i>` : ''}</span>
      <span class="qa"><button class="mw-btn" onClick=${(e) => { e.stopPropagation(); focusAt(m.lat, m.lon); }}>${t('mw.locate')}</button>
        ${live(m) ? html`<button class="mw-btn danger" onClick=${(e) => { e.stopPropagation(); abortMission(m); }}>${t('mw.abort')}</button>` : ''}</span></div>`;
  };
  const pack = (g) => {
    const list = running.filter((m) => m.coord === g);
    const gt = (v.group_tots || []).find((x) => x.name === g);
    const late = Math.max(0, ...list.map((m) => (m.plan && m.plan.late) || 0));
    return html`<div class="mw-box" key=${`g${g}`}><div class="mw-boxhd"><span>⇄ ${t('mw.package', g)}</span><i></i>
        ${gt && gt.tot != null ? html`<span>${t('sp.badge_tot', fmtHm(gt.tot))}</span>` : ''}${late ? html`<span class="mw-pill alert" title=${t('sp.late_tip')}>+${fmtLate(late).replace(/ 00 s$/, '')}</span>` : ''}</div>${list.map(row)}</div>`;
  };

  // ---- available aircraft ----
  const free = new Map();       // base → "platform|state|minutes" → ids
  for (const { r, at, state } of spare) {
    const base = at ? at.base : t('mw.no_base');
    if (!free.has(base)) free.set(base, new Map());
    const min = state === 'turn' ? readyIn[r.id] ?? null : null;
    const k = `${shortPlatform(r.platform)}|${state === 'turn' && min === 0 ? 'ready' : state}|${min || ''}`;
    if (!free.get(base).has(k)) free.get(base).set(k, []);
    free.get(base).get(k).push(r.id);
  }
  const stateText = (state, min) => (state === 'air' ? t('mw.airborne') : state === 'ready' ? t('mw.ready') : state === 'base' ? t('mw.at_base')
    : min ? t('mw.ready_in', min) : t('mw.on_ground'));
  const chip = (ids, label, cls = '') => html`<span class=${`mw-chip ${cls}`} title=${ids.map(name).join(', ')} onMouseDown=${(e) => dragIds(e, ids)}>⠿ ${label}</span>`;
  const available = html`<div class="mw-box mw-avail"><div class="mw-boxhd"><span>${t('mw.available')}</span><i></i><span class="mw-dim">${t('mw.drag_onto')}</span></div>
    ${sel.length ? html`<div class="mw-arow"><span class="mw-base">${t('mw.selection')}</span><span class="mw-chips">${chip(sel, t('mission.drag_all', sel.length), 'all')}
      ${sel.slice(0, 6).map((id) => chip([id], name(id)))}${sel.length > 6 ? html`<span class="mw-dim">+${sel.length - 6}</span>` : ''}</span></div>` : ''}
    ${[...free].sort((a, b) => a[0].localeCompare(b[0])).map(([base, kinds]) => html`<div class="mw-arow" key=${base}><span class="mw-base">${base}</span><span class="mw-chips">${[...kinds].map(([k, ids]) => {
      const [p, state, min] = k.split('|');
      return chip(ids, `${ids.length} ${p} · ${stateText(state, Number(min))}`, state === 'air' ? 'air' : state === 'turn' ? 'turn' : '');
    })}</span></div>`)}
    ${!free.size && !sel.length ? html`<div class="mw-arow mw-dim">${t('mw.none_available')}</div>` : ''}</div>`;

  const fo = fobj != null && v.objectives.find((o) => o.id === fobj);
  const viewSeg = html`<span class="mw-doms mw-view">${[[false, 'mw.view_list'], [true, 'mw.view_timeline']].map(([k, l]) => html`<button class=${tlView === k ? 'on' : ''} aria-pressed=${tlView === k} onClick=${() => pickView(k)}>${t(l)}</button>`)}</span>`;
  const list = tlView ? html`<div class="mw-col mw-cmis mw-ctl">
    <div class="mw-colhd"><span>${t('mission.list')} · ${running.length}</span>${viewSeg}${fo ? html`<button class="mw-filter" title=${t('mw.clear_filter')} onClick=${() => setFobj(null)}>◎ ${fo.name} ✕</button>` : ''}</div>
    <${MissionTimeline} v=${v} missions=${shown} chosen=${current && current.id} select=${select} say=${setRefused} />
    ${available}</div>` : html`<div class="mw-col mw-cmis">
    <div class="mw-colhd"><span>${t('mission.list')} · ${shown.length}</span>${viewSeg}${fo ? html`<button class="mw-filter" title=${t('mw.clear_filter')} onClick=${() => setFobj(null)}>◎ ${fo.name} ✕</button>` : ''}</div>
    ${groups.map(pack)}
    ${lone.length || ended.length ? html`<div class="mw-box">${lone.length ? html`${groups.length ? html`<div class="mw-boxhd"><span>${t('mw.no_package')}</span></div>` : ''}${lone.map(row)}` : ''}
      ${ended.length ? html`<div class="mw-boxhd click" onClick=${() => setShowOld(!showOld)}><span>${showOld ? '▾' : '▸'} ${t('mw.completed', ended.length)}</span></div>${showOld ? ended.map(row) : ''}` : ''}</div>` : ''}
    ${shown.length ? '' : html`<div class="empty">${t(v.missions.length ? 'mw.no_match' : 'mw.no_mission')}</div>`}
    ${available}</div>`;

  // ---- the selected mission ----
  const detail = () => {
    const m = current;
    if (!m) return html`<div class="mw-col mw-detail"><div class="empty">${t('mw.no_selection')}</div></div>`;
    const on = live(m);
    const alerts = missionAlerts(m, v.missions);
    const obj = m.objective != null && v.objectives.find((o) => o.id === m.objective);
    const tot = m.plan && m.plan.tot_force;
    const leadName = m.lead != null ? (v.missions.find((x) => x.id === m.lead) || {}).name : null;
    const launchSel = m.strike ? sel.filter((id) => (v.launchers || []).includes(id)).length : 0;
    const info = [m.state === 'waiting' ? waitText(m, v.missions) : '', m.naval ? navText(m) : '', m.screen ? t('land.reported', m.screen.reported) : '',
      m.ew ? ewText(m.ew).replace(/^ · /, '') : ''].filter(Boolean);
    const badges = m.after || m.coord || m.cancel_with != null || hasPlanBadge(m) || v.missions.some((x) => x.after && x.after.mission === m.id);
    const tag = (k) => html`<span class=${`mw-when ${k}`}>${t(`mw.when.${k}`)}</span>`;
    // Registry 48.4: the zone and altitude of a mission under way can be changed.
    const areaDone = (msg, bad) => setRefused(bad ? msg : '');
    const redrawZone = (x) => {
      tauri.event.emitTo('main', 'redraw_mission', { id: x.id, name: x.name }).catch((e) => report('draw', e));
      invoke('ui_focus_main').catch(() => {});
    };
    const setLo = (platform, val) => invoke('sim_mission_loadout', { seq: 0, id: m.id, platform, loadout: val === '' ? null : Number(val) }).catch((e) => setRefused(String(e)));
    const sec = (key, title, body, open = false) => html`<details class="mw-sec" key=${`${key}${m.id}`} open=${open}><summary>${title}</summary>${body}</details>`;
    const rows = (roster || []).filter((r) => m.units.includes(r.id));
    const t0 = m.started, t1 = tot != null ? Math.max(tot, now) : null;
    const at = (x) => `left:${Math.round(Math.max(0, Math.min(1, (x - t0) / Math.max(1, (t1 - t0) * 1.15))) * 1000) / 10}%`;
    return html`<div class="mw-col mw-detail" data-mid=${on ? m.id : undefined}>
      <div class="mw-dhd"><b>${m.name}</b><span class=${`mw-pill ${m.state}${alerts.length ? ' alert' : ''}`}>${t(STATE_KEY[m.state])}</span>
        ${obj ? html`<button class="mw-ref obj" title=${t(m.objective_stop ? 'mobj.tip_stop' : 'mobj.tip_continue')} onClick=${() => setFobj(obj.id)}>◎ ${obj.name}${m.objective_stop ? ' ⏹' : ''}</button>` : ''}
        <i></i><button class="mw-btn" onClick=${() => focusAt(m.lat, m.lon)}>${t('mw.locate')}</button></div>
      <div class="mw-dbody" key=${`b${m.id}`}>
        ${on && t0 != null && tot != null ? html`<div class="mw-tl"><div class="track"><i class="now" style=${at(now)}></i><i class="tot" style=${at(tot)}></i></div>
          <div class="labs"><span>${t('mw.started', fmtHm(t0))}</span><span>${t('mw.now', fmtHm(now))}</span><span>${t('sp.badge_tot', fmtHm(tot))}</span></div></div>` : ''}
        <div class="mw-set">
          <span class="k">${t('mw.kind')}</span><span>${t(m.kind)}${leadName ? ` · ${leadName}` : ''}</span><span></span>
          ${m.alt != null ? html`<span class="k">${t('card.ordered_alt')}</span>${on ? html`<${AreaAltEdit} key=${`alt${m.id}`} m=${m} onDone=${areaDone} /><span></span>` : html`<span>${fmtAlt(m.alt)}</span><span></span>`}` : ''}
          ${m.radius_km > 0 ? html`<span class="k">${t('mw.zone')}</span><span>${t('mw.radius', fmtNum(m.radius_km, m.radius_km < 10 ? 1 : 0))}</span>${on && m.zone_movable
            ? html`<button class="mw-btn mw-redraw" title=${t('mw.redraw_tip')} onClick=${() => redrawZone(m)}>${t('mw.redraw')}</button>` : on ? tag('fixed') : html`<span></span>`}` : ''}
          ${on && m.airlog ? m.airlog.platforms.map((p) => html`<span class="k" title=${p.name}>${t('mw.loadout', shortPlatform(p.name))}</span><${LoadoutSelect} p=${p} onPick=${(val) => setLo(p.platform, val)} />${tag('landing')}`) : ''}
        </div>
        <button class=${`mw-status ${!on ? 'ended' : alerts.length ? 'bad' : 'ok'}`} aria-expanded=${status} onClick=${() => setStatus(!status)}>
          <span>${!on ? `${t(STATE_KEY[m.state])}${m.ended != null ? ` · ${fmtHm(m.ended)}` : ''}` : alerts.length ? `⚠ ${alerts.join(' · ')}` : `● ${m.state === 'waiting' ? waitText(m, v.missions) : t('mw.plan_ok')}`}</span><i></i><span>${status ? '▴' : '▾'}</span></button>
        ${status ? html`<div class="mw-details">${info.map((x) => html`<div>${x}</div>`)}
          ${tot != null ? html`<div>${t('sp.in_force', fmtDtg(tot), t(m.plan.tot_chosen ? 'sp.chosen' : 'sp.computed'))}</div>` : ''}
          ${badges ? html`<div class="lks">${linkBadges(m, v.missions)}${planBadges(m)}</div>` : ''}
          ${launchSel && on ? html`<div>${t('sp.sel_launchers', launchSel)}</div>` : ''}
          ${m.started != null ? html`<div>${t('mw.started', fmtDtg(m.started))}</div>` : ''}</div>` : ''}
        ${on && m.plan && (m.strike || AIR_MK.test(m.kind)) ? sec('sp', t('sp.title'), html`<${StrikePlanEdit} key=${`sp${m.id}`} m=${m} v=${v} />`) : ''}
        ${on && m.airlog ? sec('al', t('al.title'), html`<${AirLogEdit} key=${`al${m.id}`} m=${m} noLoadouts=${true} />`) : ''}
        ${on && m.fplan ? sec('fp', t('fp.title'), html`<${FlightPlanEdit} key=${`fp${m.id}`} m=${m} all=${v.missions} />`) : ''}
        ${on ? sec('lk', t('link.title'), html`<${LinkEdit} key=${`lk${m.id}`} m=${m} all=${v.missions} groups=${v.groups} />`) : ''}
        ${on ? sec('ob', t('mobj.objective'), html`<${ObjectiveEdit} key=${`ob${m.id}`} m=${m} objectives=${v.objectives} />`) : ''}
        ${sec('un', `${t('mw.units')} · ${m.units.length}`, html`
          ${on ? html`<div class="row"><span class="seg"><button disabled=${!sel.length} onClick=${() => each(sel, { kind: 'assign', mission: m.id })}>${t('mission.add_selection', sel.length)}</button>
            <button disabled=${!m.units.length} onClick=${() => selectUnits(m.units)}>${t('mission.select_units')}</button></span></div>` : ''}
          ${m.units.length ? html`<table class="mw-units"><thead><tr><th>${t('col.unit')}</th><th>${t('col.fuel')}</th><th>${t('col.ammo')}</th><th>${t('col.task')}</th></tr></thead>
            <tbody>${m.units.map((id) => { const r = rows.find((x) => x.id === id); return html`<tr key=${id} onClick=${() => { selectUnits([id]); centre([id]); }}><td>${name(id)}</td>
              <td class=${r && r.fuel_low ? 'warn' : ''}>${r && r.fuel != null ? pct(r.fuel) : '—'}</td><td class=${r && r.ammo === 0 ? 'warn' : ''}>${r && r.ammo != null ? r.ammo : '—'}</td><td>${r ? t(r.task) : ''}</td></tr>`; })}</tbody></table>`
            : html`<div class="empty">${t('mission.no_units')}</div>`}`, true)}
      </div>
      ${on || m.strike ? html`<div class="mw-dft">${on ? html`<button class="mw-btn danger" onClick=${() => abortMission(m)}>${t('mw.abort_mission')}</button>${tag('now')}` : ''}<i></i>
        ${m.kind === 'mk.strike' || m.kind === 'mk.sead' ? html`<button class="mw-gold" title=${t('mw.reattack_hint')} onClick=${() => reattack(m)}>${t('mw.reattack')}</button>` : ''}</div>` : ''}</div>`;
  };

  return html`<div class="pane" id="missions">
    <div class="mw-top"><b>${t('panel.missions')}</b><span class="mw-dim">${clock ? `${fmtClock(clock.tick)} · ` : ''}${t('mission.phase', v.phase)}</span><i></i>
      <input type="search" class="mw-search" aria-label=${t('mw.search')} placeholder=${t('mw.search')} value=${q} onInput=${(e) => setQ(e.target.value)} />
      <span class="mw-doms">${[['all', 'mw.dom.all'], ['air', 'mw.dom.air'], ['sea', 'mw.dom.sea'], ['ground', 'mw.dom.land']].map(([k, l]) => html`<button class=${fdom === k ? 'on' : ''} aria-pressed=${fdom === k} onClick=${() => setFdom(k)}>${t(l)}</button>`)}</span>
      <button class="mw-gold" title=${t('mw.key_n')} onClick=${() => openMission()}>${t('mw.add_mission')}</button></div>
    <div class=${`mw-main${tlView ? ' tlmode' : ''}`}>${objectives}${list}${detail()}</div>
    <div class="mw-bar">${refused ? html`<span class="refused">${refused}</span>` : html`<span>${t('mw.live_note')}</span>`}
      <i></i><span>${t('mw.keys')}</span></div>
    ${pop === 'm' ? missionPop() : pop === 'o' ? objectivePop() : ''}
  </div>`;
}

// ---- "Unit reasoning" window, formerly "Why?" (lot P9.6): the reasons of each unit of the selection ----------------------
function Why() {
  const tick = useTick(1000);
  const [data, setData] = useState({ key: '', rows: [] });
  const ids = ST.ui.selected.filter((id) => { const m = ST.meta.get(id); return m && m.side === 0; }).slice(0, 12);
  const key = ids.join(',');
  // Asked again each second and when the selection changes. Without this list the request ran
  // after every redraw and its answer caused the next redraw, without end, until the library's
  // queue overflowed (P, 25/11/2026: "Invalid array length").
  useEffect(() => {
    let live = true;
    Promise.all(ids.map((id) => invoke('sim_why', { id }).then((w) => ({ id, w })).catch(() => ({ id, w: [] }))))
      .then((rows) => { if (live) setData({ key, rows }); });
    return () => { live = false; };
  }, [key, tick]);
  const name = (id) => { const m = ST.meta.get(id); return m ? m.name : `#${id}`; };
  return html`<div class="pane" id="why"><div class="hd"><b>${t('panel.why')}</b><span>${ids.length}</span></div>
    ${ids.length ? data.rows.map((r) => html`<div class="whyunit" key=${r.id}><b onClick=${() => centre([r.id])}>${name(r.id)}</b>
        <ul class="why">${r.w.map((x) => html`<li class=${x.level}>${x.text}</li>`)}</ul></div>`)
      : html`<div class="empty">${t('why.select')}</div>`}
    ${ST.ui.selected.length > 12 ? html`<div class="empty">${t('why.first12')}</div>` : ''}</div>`;
}

// ---- Doctrine and rules of engagement by level (lot P9.5) -----------------------------------------
const DOM_ROE = [['air', 'dom.air'], ['surface', 'dom.surface'], ['subsurface', 'dom.subsurface'], ['land', 'dom.ground']];
// Point 26.2: air tactics (engine names, dictionary keys), in the engine's order.
const AIR_TACTICS = [['crank', 'tac.crank'], ['notch', 'tac.notch'], ['emcon', 'tac.emcon'], ['profile', 'tac.profile']];
// Registry 53.2: game rules of the air tactics (48.15, 48.17), same command, off by default.
const AIR_RULES = [['radar_battery', 'tac.radar_battery'], ['plan_first', 'tac.plan_first']];
/** Registry 53.6: ticks an order of the Doctrine window may take before the engine's view shows
 *  it: a setting of the side (or of a mission, a formation) is applied at the next tick; a unit's
 *  own setting goes through the order delays of the network (here up to 10 simulated minutes). */
const WAIT_SIDE = 2, WAIT_UNIT = 60000;
const DOC_LEVELS = [['inherit', 'doc.inherit'], ['free', 'btn.roe_free'], ['tight', 'btn.roe_tight'], ['hold', 'btn.roe_hold']];
function Doctrine() {
  useTick(1000);
  const v = usePoll('sim_doctrine', () => ({}), 1500);
  // F-34: zones of engagement of the side.
  const zones = usePoll('sim_roe_zones', () => ({}), 2000) || [];
  const [economyUnit, setEconomyUnit] = useState('');
  const [overwrite, setOverwrite] = useState(false);
  const [zlevel, setZlevel] = useState('hold');
  // Registry 53.6: the orders of this window wait for the next tick (the clock may be stopped):
  // the setting asked is shown at once, marked "pending", until the engine's view shows it (or
  // the engine has passed its tick without following it, or refused it).
  const [pend, setPend] = useState({});
  const seen = useRef({});
  seen.current = {};
  useEffect(() => {
    if (!v) return;
    const done = Object.entries(pend).filter(([k, p]) => seen.current[k] === p.want || (p.at != null && v.tick > p.at + p.wait)).map(([k]) => k);
    if (done.length) setPend((p) => { const q = { ...p }; for (const k of done) if (q[k] === pend[k]) delete q[k]; return q; });
  }, [v, pend]);
  if (!v) return html`<div class="pane"></div>`;
  /** The value shown for setting `key`: the one asked while its order waits, else the engine's. */
  const val = (key, now) => { seen.current[key] = String(now); return key in pend ? pend[key].want : String(now); };
  const pc = (key, base = '') => `${base}${key in pend ? `${base ? ' ' : ''}pending` : ''}`;
  const ptitle = (key, title = '') => (key in pend ? `${title ? `${title}\n` : ''}${t('doc.pending_hint')}` : title);
  /** Sends an order of the window, keeping `want` shown for `key` until the engine shows it. */
  const ask = (key, want, wait, call) => {
    const w = String(want);
    setPend((p) => ({ ...p, [key]: { want: w, at: null, wait } }));
    const forget = () => setPend((p) => { if (!p[key] || p[key].want !== w) return p; const q = { ...p }; delete q[key]; return q; });
    call().then(() => invoke('sim_doctrine', {}))
      .then((d) => setPend((p) => (p[key] && p[key].want === w && p[key].at == null ? { ...p, [key]: { ...p[key], at: d.tick } } : p)))
      .catch((e) => { forget(); report('doctrine', e); });
  };
  const npend = Object.keys(pend).length;
  const drawZone = (shape) => tauri.event.emitTo('main', 'draw_roe_zone', { level: zlevel, shape }).catch((e) => report('draw', e));
  const zoneLevel = (z, level) => ask(`zone:${z.id}`, level, WAIT_SIDE, () => invoke('sim_roe_zone_set', { seq: 0, id: z.id, level, lat: z.lat, lon: z.lon, radiusKm: z.radius_km, polygon: z.polygon }));
  const zoneRemove = (z) => ask(`zdel:${z.id}`, 'gone', WAIT_SIDE, () => invoke('sim_roe_zone_remove', { seq: 0, id: z.id }));
  const zrow = (z) => {
    const kz = `zone:${z.id}`, cur = val(kz, (z.roe || '').replace(/^roe\./, '')), kd = `zdel:${z.id}`, gone = val(kd, 'present') === 'gone';
    return html`<div class=${pc(kd, 'drow')} key=${`z${z.id}`} title=${ptitle(kd)}><b>${z.name || t('rz.zone_n', z.id)}</b>
    <span class="n">${z.polygon.length >= 3 ? t('rz.polygon_n', z.polygon.length) : t('rz.circle_km', fmtNum(z.radius_km, 0))}</span>
    <span class=${pc(kz, 'seg')} title=${ptitle(kz)}>${DOC_LEVELS.slice(1).map(([k, l]) => html`<button class=${cur === k ? 'on' : ''} disabled=${gone} onClick=${() => zoneLevel(z, k)}>${t(l)}</button>`)}</span>
    <button class="mini" title=${t('rad.centre')} onClick=${() => tauri.event.emit('focus', { lon: z.lon, lat: z.lat })}>◎</button>
    <button class="mini" title=${t('rz.remove')} disabled=${gone} onClick=${() => zoneRemove(z)}>✕</button></div>`;
  };
  const set = (scope, id, level) => ask(`roe:${scope}:${id}`, level, WAIT_SIDE, () => invoke('sim_doctrine_set', { seq: 0, scope, id, level, overwrite }));
  const setDom = (scope, id, domain, level) => ask(`dom:${scope}:${id}:${domain}`, level, WAIT_SIDE, () => invoke('sim_doctrine_domain', { seq: 0, scope, id, domain, level }));
  // Lot P9.5: emission posture kept by the level (applied to its units now, and to units that
  // join the mission later); 'inherit' removes a mission's or formation's posture.
  const setEmc = (scope, id, emcon) => ask(`emc:${scope}:${id}`, emcon, WAIT_SIDE, () => invoke('sim_doctrine_emcon', { seq: 0, scope, id, emcon }));
  const emc = (scope, id, cur0) => {
    const key = `emc:${scope}:${id}`, cur = val(key, (cur0 || 'emcon.inherit').replace(/^emcon\./, ''));
    return html`<span class=${pc(key, 'seg emc')} title=${ptitle(key)}><span class="k">${t('card.emissions')}</span>${[...(scope === 'side' ? [] : [['inherit', 'doc.inherit']]), ['silent', 'btn.emcon_silent'], ['navigation', 'btn.emcon_nav'], ['radars', 'btn.emcon_radars'], ['active', 'btn.emcon_active']]
      .map(([k, l]) => html`<button class=${cur === k ? 'on' : ''} onClick=${() => setEmc(scope, id, k)}>${t(l)}</button>`)}</span>`;
  };
  // Lot P9.5: rules by domain of contact at this level (inherit: the general rules of the line).
  const doms = (scope, id, codes) => html`<div class="ddom">${DOM_ROE.map(([k, l], i) => {
    const key = `dom:${scope}:${id}:${k}`, cur = val(key, ['inherit', 'free', 'tight', 'hold'][codes[i]]);
    return html`<label class=${pc(key, cur !== 'inherit' ? 'own' : '')} title=${ptitle(key)}><span>${t(l)}</span>
    <select value=${cur} onChange=${(e) => setDom(scope, id, k, e.target.value)}>${[['inherit', 'doc.inherit'], ['free', 'btn.roe_free'], ['tight', 'btn.roe_tight'], ['hold', 'btn.roe_hold']].map(([v, lb]) => html`<option value=${v}>${t(lb)}</option>`)}</select></label>`;
  })}</div>`;
  // Point 7.1 (03/12/2026): weapon employment of the side by target domain: rounds per target
  // and firing distance (share of the weapon's reach); "default" keeps the engine's values.
  const W_DOMS = [['air', 'dom.air', 2, 85], ['surface', 'dom.surface', 4, 90], ['land', 'dom.ground', 1, 90], ['subsurface', 'dom.subsurface', 1, 90]];
  const setW = (domain, rounds, pct) => ask(`w:${domain}`, `${rounds}/${pct}`, WAIT_SIDE, () => invoke('sim_doctrine_weapons', { seq: 0, domain, rounds, rangePct: pct }));
  const wrow = ([k, l, r0, p0], i) => {
    const [r0v, p0v] = (v.weapons || [])[i] || [0, 0];
    const key = `w:${k}`, [r, p] = val(key, `${r0v}/${p0v}`).split('/').map(Number);
    return html`<label class=${pc(key, r || p ? 'own' : '')} title=${ptitle(key)}><span>${t(l)}</span>
      <select title=${t('doc.w_rounds')} value=${String(r)} onChange=${(e) => setW(k, Number(e.target.value), p)}>
        <option value="0">${t('doc.w_default', r0)}</option>${[1, 2, 3, 4, 5, 6, 7, 8].map((n) => html`<option value=${String(n)}>${t('doc.w_rounds_n', n)}</option>`)}</select>
      <select title=${t('doc.w_range')} value=${String(p)} onChange=${(e) => setW(k, r, Number(e.target.value))}>
        <option value="0">${t('doc.w_default_pct', p0)}</option>${[100, 90, 80, 70, 60, 50, 40, 30].map((n) => html`<option value=${String(n)}>${n} %</option>`)}</select></label>`;
  };
  const setEconomy = (unit, on) => ask(unit == null ? 'eco:side' : `eco:${unit}`, on ?? '', unit == null ? WAIT_SIDE : WAIT_UNIT, () => invoke('sim_ammo_economy', { seq: 0, unit, on }));
  const economyUnits = v.ammo_economy_units || [];
  const selectedEconomyUnit = economyUnits.find(([id]) => String(id) === economyUnit);
  const ecoSide = val('eco:side', !!v.ammo_economy) === 'true';
  const ecoUnitKey = selectedEconomyUnit ? `eco:${selectedEconomyUnit[0]}` : '';
  const ecoUnit = selectedEconomyUnit ? val(ecoUnitKey, selectedEconomyUnit[2] ?? '') : '';
  // Point 26.2: air tactics of the side (default: all on); an aircraft's own setting wins.
  const setTac = (tactic, on) => ask(`tac:${tactic}`, on, WAIT_SIDE, () => invoke('sim_air_tactic', { seq: 0, scope: 'side', id: 0, tactic, on }));
  const tacsel = (k, l, code, def) => {
    const key = `tac:${k}`, cur = val(key, ['inherit', 'on', 'off'][code]);
    return html`<label class=${pc(key, cur !== 'inherit' ? 'own' : '')} title=${ptitle(key, t(`${l}_hint`))}><span>${t(l)}</span>
      <select value=${cur} onChange=${(e) => setTac(k, e.target.value)}>
        <option value="inherit">${t(def)}</option><option value="on">${t('tac.on')}</option><option value="off">${t('tac.off')}</option></select></label>`;
  };
  const tacrow = ([k, l], i) => tacsel(k, l, (v.air_tactics || [])[i] || 0, 'tac.default_on');
  // Registry 53.2: game rules of the air tactics (48.15, 48.17), off by default.
  const rulerow = ([k, l], i) => tacsel(k, l, (v.air_rules || [])[i] || 0, 'al.default_off');
  // Point 26.14: depth reflex of the side's submarines (default: on); a submarine's own setting
  // (unit card) wins, and a depth order switches it off for that submarine.
  const setSub = (on) => ask('sub', on, WAIT_SIDE, () => invoke('sim_sub_reflex', { seq: 0, scope: 'side', id: 0, on }));
  const subrow = () => {
    const cur = val('sub', ['inherit', 'on', 'off'][v.sub_reflex || 0]);
    return html`<label class=${pc('sub', cur !== 'inherit' ? 'own' : '')} title=${ptitle('sub', t('sub.reflex_hint'))}><span>${t('sub.reflex')}</span>
      <select value=${cur} onChange=${(e) => setSub(e.target.value)}>
        <option value="inherit">${t('tac.default_on')}</option><option value="on">${t('tac.on')}</option><option value="off">${t('tac.off')}</option></select></label>`;
  };
  // Lot M31d (point 26.22): shoot and scoot of the side's artillery (default: off); a unit's own
  // setting (unit card) wins.
  const setScoot = (on) => ask('scoot', on, WAIT_SIDE, () => invoke('sim_shoot_scoot', { seq: 0, scope: 'side', id: 0, on }));
  const scootrow = () => {
    const cur = val('scoot', ['inherit', 'on', 'off'][v.shoot_scoot || 0]);
    return html`<label class=${pc('scoot', cur !== 'inherit' ? 'own' : '')} title=${ptitle('scoot', t('art.scoot_hint'))}><span>${t('art.scoot')}</span>
      <select value=${cur} onChange=${(e) => setScoot(e.target.value)}>
        <option value="inherit">${t('al.default_off')}</option><option value="on">${t('tac.on')}</option><option value="off">${t('tac.off')}</option></select></label>`;
  };
  // Point 26.12: air logistics of the side (default: loadout and refuelling on, relief off); a
  // mission's own setting (Missions window) wins.
  const setAl = (option, on) => ask(`al:${option}`, on, WAIT_SIDE, () => invoke('sim_air_logistics', { seq: 0, scope: 'side', id: 0, option, on }));
  const alrow = ([k, l, def], i) => {
    const key = `al:${k}`, cur = val(key, ['inherit', 'on', 'off'][(v.air_logistics || [])[i] || 0]);
    return html`<label class=${pc(key, cur !== 'inherit' ? 'own' : '')} title=${ptitle(key, t(`${l}_hint`))}><span>${t(l)}</span>
      <select value=${cur} onChange=${(e) => setAl(k, e.target.value)}>
        <option value="inherit">${t(def ? 'tac.default_on' : 'al.default_off')}</option><option value="on">${t('tac.on')}</option><option value="off">${t('tac.off')}</option></select></label>`;
  };
  const row = (scope, r) => {
    const key = `roe:${scope}:${r.id}`, cur = val(key, (r.roe || 'roe.inherit').replace(/^roe\./, ''));
    return html`<div class="drow" key=${`${scope}${r.id}`}><b>${r.name}</b><span class="n">${t('mission.units', r.units)}</span>
    <span class=${pc(key, 'seg')} title=${ptitle(key)}>${DOC_LEVELS.map(([k, l]) => html`<button class=${cur === k ? 'on' : ''} onClick=${() => set(scope, r.id, k)}>${t(l)}</button>`)}</span></div>
    ${doms(scope, r.id, r.dom)}<div class="ddom">${emc(scope, r.id, r.emcon)}</div>`;
  };
  const sideRoe = val('roe:side:0', (v.side || '').replace(/^roe\./, ''));
  return html`<div class="pane" id="doctrine"><div class="hd"><b>${t('panel.doctrine')}</b><span>${npend ? html`<span class="pendn" title=${t('doc.pending_hint')}>${t('doc.pending_n', npend)}</span> · ` : ''}${t('doc.own_n', v.own)}</span></div>
    <div class="tools"><label><input type="checkbox" checked=${overwrite} onChange=${(e) => setOverwrite(e.target.checked)} /> ${t('doc.overwrite')}</label></div>
    <div class="note">${t('doc.rule')}</div>
    <div class="lab sect">${t('doc.side')}</div>
    <div class="drow"><b>${t('doc.side_name')}</b><span class=${pc('roe:side:0', 'seg')} title=${ptitle('roe:side:0')}>${DOC_LEVELS.slice(1).map(([k, l]) => html`<button class=${sideRoe === k ? 'on' : ''} onClick=${() => set('side', 0, k)}>${t(l)}</button>`)}</span></div>
    ${doms('side', 0, v.side_dom)}<div class="ddom">${emc('side', 0, v.side_emcon)}</div>
    <div class="lab sect">${t('rz.title')}</div>
    <div class="note">${t('rz.note')}</div>
    <div class="tools"><span class="seg">${DOC_LEVELS.slice(1).map(([k, l]) => html`<button class=${zlevel === k ? 'on' : ''} onClick=${() => setZlevel(k)}>${t(l)}</button>`)}</span>
      <button onClick=${() => drawZone('circle')}>${t('rz.draw_circle_btn')}</button><button onClick=${() => drawZone('polygon')}>${t('rz.draw_polygon_btn')}</button></div>
    ${zones.length ? zones.map(zrow) : html`<div class="empty">${t('rz.none')}</div>`}
    <div class="lab sect">${t('doc.weapons')}</div>
    <div class="note">${t('doc.weapons_note')}</div>
    <div class="ddom wdoc">${W_DOMS.map(wrow)}</div>
    <div class="lab sect">${t('doc.ammo_economy')}</div>
    <div class="note">${t('doc.ammo_economy_hint')}</div>
    <div class="ddom"><label class=${pc('eco:side')} title=${ptitle('eco:side')}><input type="checkbox" checked=${ecoSide}
      onChange=${(e) => setEconomy(null, e.target.checked)} /> ${t('doc.from_side')}</label>
      <label>${t('doc.ammo_economy_unit')}
        <select value=${selectedEconomyUnit ? economyUnit : ''} onChange=${(e) => setEconomyUnit(e.target.value)}>
          <option value="">—</option>
          ${economyUnits.map(([id, name]) => html`<option value=${String(id)}>${name}</option>`)}
        </select>
        ${selectedEconomyUnit && html`<select class=${pc(ecoUnitKey)} title=${ptitle(ecoUnitKey)} aria-label=${t('doc.ammo_economy')} value=${ecoUnit}
          onChange=${(e) => setEconomy(selectedEconomyUnit[0], e.target.value === '' ? null : e.target.value === 'true')}>
          <option value="">${t('doc.inherit')}</option><option value="true">${t('tac.on')}</option>
          <option value="false">${t('tac.off')}</option>
        </select>`}
      </label>
    </div>
    <div class="lab sect">${t('tac.title')}</div>
    <div class="note">${t('tac.note')}</div>
    <div class="ddom">${AIR_TACTICS.map(tacrow)}</div>
    <div class="note">${t('tac.rules_note')}</div>
    <div class="ddom">${AIR_RULES.map(rulerow)}</div>
    <div class="lab sect">${t('sub.title')}</div>
    <div class="ddom">${subrow()}</div>
    <div class="lab sect">${t('art.title')}</div>
    <div class="ddom">${scootrow()}</div>
    <div class="lab sect">${t('al.title')}</div>
    <div class="note">${t('al.note')}</div>
    <div class="ddom">${AIR_LOG.map(alrow)}</div>
    <div class="lab sect">${t('doc.missions')}</div>
    ${v.missions.length ? v.missions.map((r) => row('mission', r)) : html`<div class="empty">${t('mission.none')}</div>`}
    <div class="lab sect">${t('doc.formations')}</div>
    ${v.formations.length ? v.formations.map((r) => row('formation', r)) : html`<div class="empty">${t('doc.no_formation')}</div>`}
  </div>`;
}

// ---- Losses summary (lot P9.6 bis, step 2): received, inflicted, rounds spent ------------------
function Losses() {
  useTick(1000);
  const v = usePoll('sim_losses', () => ({}), 3000);
  const [tab, setTab] = useState('received');
  if (!v) return html`<div class="pane"></div>`;
  const go = (r) => { if (r.id != null) { selectUnits([r.id]); centre([r.id]); } else tauri.event.emit('focus', { lon: r.lon, lat: r.lat }).catch(() => {}); };
  const rows = tab === 'received' ? v.received : v.inflicted;
  const lvl = { destroyed: t('bda.destroyed'), damaged: t('bda.damaged'), hit: t('bda.hit') };
  return html`<div class="pane" id="losses"><div class="hd"><b>${t('panel.losses')}</b></div>
    <div class="sums">
      <div class="sum own"><span>${t('loss.received')}</span><b>${v.own_lost}</b><small>${t('loss.destroyed_n', v.own_lost)} · ${t('loss.damaged_n', v.own_damaged)}</small></div>
      <div class="sum foe"><span>${t('loss.inflicted')}</span><b>${v.foe_destroyed}</b><small>${t('loss.destroyed_n', v.foe_destroyed)} · ${t('loss.damaged_n', v.foe_damaged)} · ${t('loss.hit_n', v.foe_hit)}</small></div>
    </div>
    <div class="tools"><span class="seg">${[['received', 'loss.received'], ['inflicted', 'loss.inflicted'], ['spent', 'loss.spent']].map(([k, l]) => html`<button class=${tab === k ? 'on' : ''} onClick=${() => setTab(k)}>${t(l)}</button>`)}</span></div>
    ${tab === 'spent'
      ? (v.spent.length ? v.spent.map((x) => html`<div class="lrow"><span class="nm">${x.name}</span><span class="n">${x.rounds}</span></div>`) : html`<div class="empty">${t('loss.none_spent')}</div>`)
      : (rows.length ? rows.map((r) => html`<div class=${`lrow ${r.level}`} onClick=${() => go(r)}><span class="nm">${r.name}</span><span class="what">${r.what}</span>
          <span class="lv">${lvl[r.level]}</span><span class="tm">${r.tick ? fmtClock(r.tick) : ''}</span></div>`)
        : html`<div class="empty">${t(tab === 'received' ? 'loss.none_received' : 'loss.none_inflicted')}</div>`)}
    <div class="foot">${t('loss.note')}</div></div>`;
}

// ---- Space (lot P11.3) ---------------------------------------------------------------------------
// Satellites known to the player (all in Ares), the 24-hour timeline of their passes over the
// theatre and the families drawn on the map (shared with the map window through localStorage).
const SP_FAMS = ['isr', 'warning', 'nav', 'comms', 'other'];
const spFams = () => { try { const v = JSON.parse(localStorage.getItem('storm.space_fams') || 'null'); if (Array.isArray(v)) return v; } catch { /* default */ } return ['isr', 'warning']; };
const SP_C = ['#4fb3ff', '#ff5a4a'];
function spHm(unix) { const d = new Date(unix * 1000), p2 = (n) => String(n).padStart(2, '0'); return `${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}`; }
function spIn(sec) { const m = Math.round(sec / 60); return m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, '0')}`; }

function SpacePanel() {
  const [tab, setTab] = useState(() => OPTS.read('space_tab', 'sats'));
  const pick = (k) => { setTab(k); OPTS.write('space_tab', k); };
  const tabs = html`<div class="tabs">${[['sats', 'space.tab.sats'], ['intel', 'space.tab.intel']].map(([k, l]) => html`<button class=${tab === k ? 'on' : ''} onClick=${() => pick(k)}>${t(l)}</button>`)}</div>`;
  return html`<div class="pane" id="space">${tabs}${tab === 'intel' ? html`<${IntelTab} />` : html`<${SatsTab} />`}</div>`;
}

// ---- Space intelligence (lot P11.4) ----------------------------------------------------------
const INTEL_PRI = ['intel.pri.0', 'intel.pri.1', 'intel.pri.2'];
function openProduct(id) { OPTS.write('intel_product', String(id)); invoke('open_panel', { name: 'product' }).catch(() => {}); }
function IntelTab() {
  useTick(2000);
  const v = usePoll('sim_intel', () => ({ god: ST.ui.ares }), 2000);
  const [pri, setPri] = useState(() => Number(OPTS.read('intel_pri', '1')));
  const [allSig, setAllSig] = useState(false);
  if (!v) return html`<div></div>`;
  if (!v.enabled) return html`<div class="empty">${t('space.off')}</div>`;
  const draw = () => { OPTS.write('intel_pri', String(pri)); tauri.event.emitTo('main', 'draw_intel', { priority: pri }).catch((e) => report('draw', e)); };
  const cancel = (r) => invoke('sim_space_cancel', { seq: 0, id: r.id }).catch((e) => report('cancel', e));
  // Electronic intelligence comes at every pass: the latest two, unless all are asked.
  const auto = { sigint: 0, ocean: 0 };
  const prods = v.products.filter((p) => !(p.sensor in auto) || allSig || auto[p.sensor]++ < 2);
  const reqState = (r) => {
    if (r.state === 'pending') return r.sat ? t('intel.planned', r.sat, spHm(r.at), r.night ? t('intel.night') : '') : t('intel.waiting');
    if (r.state === 'done' && r.ready != null && r.ready > v.now) return t('intel.state.processing', r.product, spHm(r.ready));
    return t(`intel.state.${r.state}`, r.product ?? '');
  };
  return html`<div class="intel">
    <div class="tools">${v.can_request ? html`<span class="seg">${INTEL_PRI.map((k, i) => html`<button class=${pri === i ? 'on' : ''} title=${t('intel.delay', Math.round(v.delays[i] / 60))} onClick=${() => setPri(i)}>${t(k)}</button>`)}</span>
      <button onClick=${draw}>${t('intel.new')}</button>` : html`<span class="empty">${t('intel.none')}</span>`}</div>
    <div class="hint">${t('intel.hint')}</div>
    <div class="lab">${t('intel.requests')}</div>
    ${v.requests.length ? html`<table class="tbl"><thead><tr><th>${t('intel.col.num')}</th><th>${t('intel.col.zone')}</th><th>${t('intel.col.pri')}</th><th>${t('intel.col.state')}</th><th></th></tr></thead>
      <tbody>${v.requests.map((r) => html`<tr onClick=${() => (r.product != null ? openProduct(r.product) : null)}><td class="num">${r.num}${ST.ui.ares ? html` <small>${side(r.side)}</small>` : ''}</td>
        <td>${fmtNum(r.lat, 3)}° ${fmtNum(r.lon, 3)}° · ${fmtNum(r.radius_km, 1)} km</td><td>${t(INTEL_PRI[r.priority])}</td>
        <td>${reqState(r)}${r.clouded ? html`<br/><small>${t('intel.clouded', r.clouded)}</small>` : ''}</td>
        <td>${r.state === 'pending' ? html`<button class="mini" onClick=${(e) => { e.stopPropagation(); cancel(r); }}>${t('intel.cancel')}</button>` : ''}</td></tr>`)}</tbody></table>` : html`<div class="empty">${t('intel.no_request')}</div>`}
    <div class="lab">${t('intel.products')} <label class="sub"><input type="checkbox" checked=${allSig} onChange=${(e) => setAllSig(e.target.checked)} /> ${t('intel.all_sigint')}</label></div>
    ${prods.length ? html`<table class="tbl"><thead><tr><th>${t('intel.col.num')}</th><th>${t('intel.col.sat')}</th><th>${t('intel.col.shot')}</th><th>${t('intel.col.objects')}</th></tr></thead>
      <tbody>${prods.map((p) => html`<tr onClick=${() => openProduct(p.id)}><td class="num">${p.id}</td><td>${p.sat}<br/><small>${t(`intel.sensor.${p.sensor}`)}${p.night ? ` · ${t('intel.ir')}` : ''}</small></td>
        <td>${spHm(p.shot)}<br/><small>${t('intel.received', spHm(p.ready))}</small></td>
        <td>${p.outcome !== 'ok' ? t('intel.' + p.outcome) : p.sensor === 'sigint' ? t('intel.emitters', p.objects.length) : p.sensor === 'ocean' ? t('intel.ships', p.objects.length) : t('intel.counts', p.counts[0], p.counts[1], p.counts[2])}</td></tr>`)}</tbody></table>` : html`<div class="empty">${t('intel.no_product')}</div>`}
  </div>`;
}

/** Window of one space product (lot P11.4): report, objects, composed image of the scene. */
function ProductPanel() {
  useTick(3000);
  const [id, setId] = useState(() => Number(OPTS.read('intel_product', '-1')));
  useEffect(() => {
    const f = (e) => { if (e.key === 'storm.intel_product') setId(Number(e.newValue)); };
    window.addEventListener('storage', f);
    return () => window.removeEventListener('storage', f);
  }, []);
  const v = usePoll('sim_intel', () => ({ god: ST.ui.ares }), 3000);
  const p = v && v.products.find((x) => x.id === id);
  // Shot taken, product not yet received: say when it comes (P, 28/11/2026).
  const wait = !p && v && v.requests.find((r) => r.product === id && r.ready != null);
  if (wait) return html`<div class="pane" id="product"><div class="hd"><b>${t('intel.product', id)}</b><span>${wait.sat || ''}</span></div><div class="empty">${t('intel.processing', id, spHm(wait.at), wait.sat || '', spHm(wait.ready))}</div></div>`;
  if (!p) return html`<div class="pane" id="product"><div class="empty">${t('intel.pick_product')}</div></div>`;
  const centre = () => tauri.event.emitTo('main', 'menu', `intel:goto:${p.lon}:${p.lat}:${p.radius_km}`).catch(() => {});
  return html`<div class="pane" id="product"><div class="hd"><b>${t('intel.product', p.id)}</b><span>${p.sat} · ${p.system}</span></div>
    <div class="rep"><table class="kv">
      <tr><th>${t('intel.k.sensor')}</th><td>${t(`intel.sensor.${p.sensor}`)}${p.night ? ` · ${t('intel.ir')}` : ''}</td></tr>
      <tr><th>${t('intel.k.shot')}</th><td>${spHm(p.shot)} UTC · ${t('intel.received', spHm(p.ready))}${p.request != null ? ` · ${t('intel.k.request', p.request)}` : ''}</td></tr>
      <tr><th>${t('intel.k.scene')}</th><td>${fmtNum(p.lat, 3)}° ${fmtNum(p.lon, 3)}° · ${p.sensor === 'sigint' ? t('intel.reach', n0(p.radius_km)) : p.sensor === 'ocean' ? t('intel.ocean_swath', n0(2 * p.radius_km)) : t('intel.radius', fmtNum(p.radius_km, 1), fmtNum(p.asked_km, 1))}</td></tr>
      ${p.sensor === 'sigint' ? html`<tr><th>${t('intel.k.res')}</th><td>${t('intel.sigint_error', n0(p.resolution / 1000))}</td></tr>` : p.sensor === 'ocean' ? html`<tr><th>${t('intel.k.res')}</th><td>${t('intel.ocean_error', n0(p.resolution))}</td></tr>` : html`<tr><th>${t('intel.k.res')}</th><td>${fmtNum(p.resolution, 2)} m · ${t('intel.elev', Math.round(p.elev))} · ${t('intel.cloud', Math.round(p.cloud * 100))}</td></tr>`}
      <tr><th>${t('intel.k.result')}</th><td>${p.outcome !== 'ok' ? t('intel.' + p.outcome + '_long') : p.sensor === 'sigint' ? t('intel.emitters', p.objects.length) : p.sensor === 'ocean' ? t('intel.ships', p.objects.length) : t('intel.counts', p.counts[0], p.counts[1], p.counts[2])}</td></tr>
    </table><button class="mini" onClick=${centre}>${t('intel.centre')}</button></div>
    ${p.sensor === 'optical' || p.sensor === 'radar' ? html`<${Imagery} p=${p} />` : ''}
    ${p.objects.length ? html`<table class="tbl"><thead><tr><th>${t('intel.col.what')}</th><th>${t('intel.col.class')}</th><th>${t('intel.col.pos')}</th><th>${t('intel.col.err')}</th></tr></thead>
      <tbody>${p.objects.map((o) => html`<tr><td>${o.label}${o.moving ? html` <small>${t('intel.moving')}</small>` : ''}</td><td>${t(`intel.cls.${o.class}`)}</td><td>${fmtNum(o.lat, 4)}° ${fmtNum(o.lon, 4)}°</td><td class="num">${n0(o.error_m)} m</td></tr>`)}</tbody></table>` : ''}
  </div>`;
}

/** Composed image of a scene (lot P11.4): the map of the theatre drawn like a satellite picture
 *  (land use, water, relief, roads, buildings), the objects of the product as shapes, blurred to
 *  the resolution of the shot; grey and grainy for a radar, white-hot for infrared. Drawn by the
 *  interface outside the engine (method of the prototype: land cover, relief, OpenStreetMap). */
function Imagery({ p }) {
  const [el, setEl] = useState(null);
  const [notes, setNotes] = useState(true);
  useEffect(() => { if (el) return STORM_IMAGERY.mount(el, p, notes); return undefined; }, [el, p.id, notes]);
  return html`<div class="imagery"><div class="img-tools"><label><input type="checkbox" checked=${notes} onChange=${(e) => setNotes(e.target.checked)} /> ${t('intel.notes')}</label>
    <small>${t('intel.img_note')}</small></div><div class=${`img ${p.sensor} ${p.night ? 'night' : ''} ${p.outcome}`} ref=${setEl}></div></div>`;
}

// ---- Geopolitics and cyber (lot P12.6) -------------------------------------------------------
/** A duration in seconds, as "1 h 20" or "15 min". */
const geoDur = (s) => { const m = Math.round(s / 60); return m >= 60 ? `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, '0')}` : `${m} min`; };
const GEO_GAUGES = ['geo.g.legitimacy', 'geo.g.opinion', 'geo.g.cohesion'];

/** Window "Geopolitics": escalation and gauges, cyber operations (two tabs, as the Space window). */
function GeoPanel() {
  const [tab, setTab] = useState(() => OPTS.read('geo_tab', 'escalation'));
  const pick = (k) => { setTab(k); OPTS.write('geo_tab', k); };
  const v = usePoll('sim_geo', () => ({ god: ST.ui.ares }), 1500);
  if (!v) return html`<div class="empty">…</div>`;
  if (!v.enabled) return html`<div class="pane" id="geo"><div class="hd"><b>${t('panel.geo')}</b></div><div class="empty">${t('geo.off')}</div></div>`;
  const tabs = html`<div class="tabs">${[['escalation', 'geo.tab.escalation'], ['cyber', 'geo.tab.cyber']].map(([k, l]) => html`<button class=${tab === k ? 'on' : ''} onClick=${() => pick(k)}>${t(l)}</button>`)}</div>`;
  return html`<div class="pane" id="geo">${tabs}${tab === 'cyber' ? html`<${CyberTab} v=${v} />` : html`<${EscalationTab} v=${v} />`}</div>`;
}

function EscalationTab({ v }) {
  const own = v.allowed[v.side], foe = v.allowed[1 - v.side];
  const ask = (up) => invoke('sim_geo_escalate', { seq: 0, up }).catch((e) => report('geo', e));
  const decide = (kind) => invoke('sim_geo_decision', { seq: 0, kind }).catch((e) => report('geo', e));
  const ladder = v.level_names.map((n, i) => {
    const l = i + 1;
    return html`<div class=${`geo-rung${l <= own ? ' on' : ''}${l === own ? ' cur' : ''}`}><span class="num">${l}</span><span>${n}</span>
      ${l === foe ? html`<small class="foe">${t('geo.foe_here')}</small>` : ''}${v.request && v.request[0] === l ? html`<small class="ask">${t('geo.asked', geoDur(v.request[1]))}</small>` : ''}</div>`;
  });
  const gauge = (i) => {
    const x = v.gauges[i], low = i === 0 ? v.legitimacy_min : i === 1 ? 15 : 30;
    return html`<div class="geo-gauge" title=${t(`${GEO_GAUGES[i]}_tip`)}><span>${t(GEO_GAUGES[i])}</span>
      <div class="bar"><div class=${`fill${x < low ? ' bad' : x < low + 10 ? ' warn' : ''}`} style=${`width:${Math.max(0, Math.min(100, x))}%`}></div><div class="mark" style=${`left:${low}%`}></div></div>
      <b class="num">${n0(x)}</b><small>${x > v.start[i] + 0.5 ? '▲' : x < v.start[i] - 0.5 ? '▼' : ''}</small></div>`;
  };
  return html`<div>
    <div class="hd"><b>${t('geo.ladder')}</b><span>${t('geo.allowed', v.level_names[own - 1])}</span>${ST.ui.ares ? html`<span>· ${t('ui.ares_mode')}</span>` : ''}</div>
    <div class="geo-ladder">${ladder.slice().reverse()}</div>
    <div class="tools"><button disabled=${!!v.request || own >= 4} title=${t('geo.up_tip')} onClick=${() => ask(true)}>${t('geo.up')}</button>
      <button disabled=${!v.request && own <= 1} title=${t('geo.down_tip')} onClick=${() => ask(false)}>${v.request ? t('geo.withdraw') : t('geo.down')}</button>
      ${v.oversteps ? html`<small class="warn">${t('geo.oversteps', v.oversteps)}</small>` : ''}${v.neutral_strikes ? html`<small class="warn">${t('geo.neutrals', v.neutral_strikes)}</small>` : ''}</div>
    <div class="lab sect">${t('geo.gauges')}</div>
    ${[0, 1, 2].map(gauge)}
    ${v.scores ? html`<p class="small">${t('geo.scores', n0(v.scores[0]), n0(v.scores[1]))}</p>` : ''}
    <div class="lab sect">${t('geo.decisions')}</div>
    <table class="tbl"><tbody>${v.decisions.map((d) => html`<tr><td>${d.name}</td><td><small>${d.effect.map((x, i) => (x ? `${t(GEO_GAUGES[i])} +${x}` : '')).filter(Boolean).join(', ')}${d.delay_h ? ` · ${t('geo.after', d.delay_h)}` : ''}</small></td>
      <td>${d.ready_in_s > 0 ? html`<small>${t('geo.reload', geoDur(d.ready_in_s))}</small>` : html`<button class="mini" onClick=${() => decide(d.kind)}>${t('geo.take')}</button>`}</td></tr>`)}</tbody></table>
    <div class="foot"><small>${t('geo.territory', v.countries[0].join(' '), v.countries[1].join(' '))}</small></div></div>`;
}

function CyberTab({ v }) {
  const posture = (level) => invoke('sim_cyber_posture', { seq: 0, level }).catch((e) => report('cyber', e));
  const cancel = (id) => invoke('sim_cyber_cancel', { seq: 0, id }).catch((e) => report('cyber', e));
  return html`<div>
    <div class="hd"><b>${t('geo.tab.cyber')}</b><span>${t('cyber.teams', v.teams - v.busy, v.teams)}</span></div>
    <div class="tools"><span title=${t('cyber.posture_tip')}>${t('cyber.posture')}</span>
      <span class="seg">${['cyber.p0', 'cyber.p1', 'cyber.p2'].map((k, i) => html`<button class=${v.posture === i ? 'on' : ''} onClick=${() => posture(i)}>${t(k)}</button>`)}</span></div>
    <p class="small">${t('cyber.how')}</p>
    <div class="lab sect">${t('cyber.ops')}</div>
    ${v.ops.length ? html`<table class="tbl"><thead><tr><th>${t('cyber.col.op')}</th><th>${t('cyber.col.target')}</th><th>${t('cyber.col.state')}</th><th></th></tr></thead><tbody>
      ${v.ops.map((o) => html`<tr><td>${o.name}<br/><small>${t('cyber.chance', n0(o.chance * 100))}</small></td><td>${o.target}</td>
        <td>${t(`cyber.state.${o.state}`)}${o.left_s > 0 ? html` <small>(${geoDur(o.left_s)})</small>` : ''}${o.detected ? html`<br/><small class="warn">${o.attributed ? t('cyber.attributed') : t('cyber.detected')}</small>` : ''}</td>
        <td>${o.state === 'preparing' ? html`<button class="mini" onClick=${() => cancel(o.id)}>${t('cyber.cancel')}</button>` : ''}</td></tr>`)}</tbody></table>` : html`<div class="empty">${t('cyber.none')}</div>`}
    <div class="lab sect">${t('cyber.intrusions')}</div>
    ${v.intrusions.length ? v.intrusions.map((x) => html`<div class="tools"><small>${fmtClock(x.at_s * 100)} · ${x.name} · ${x.target}${x.attributed ? ` · ${t('cyber.attributed_foe')}` : ''}</small></div>`) : html`<div class="empty">${t('cyber.no_intrusion')}</div>`}
  </div>`;
}

// Lot P11.8: counter-space of the player's side: rule "space weapons", anti-satellite launchers.
function CounterSpace({ v }) {
  const [aim, setAim] = useState({});
  const setRoe = (level) => invoke('sim_space_roe', { seq: 0, level }).catch((e) => report('roe', e));
  const targets = v.sats.filter((s) => s.side >= 0 && s.side !== v.viewer).sort((a, b) => a.name.localeCompare(b.name));
  const fire = (a) => { const sat = Number(aim[a.unit] ?? (targets[0] && targets[0].i)); if (Number.isFinite(sat)) invoke('sim_asat_target', { seq: 0, unit: a.unit, sat }).catch((e) => report('asat', e)); };
  const cancel = (o) => invoke('sim_asat_cancel', { seq: 0, id: o.id }).catch((e) => report('asat', e));
  return html`<div class="cs"><div class="lab">${t('cs.title')}</div>
    <div class="tools"><span title=${t('cs.roe_tip')}>${t('cs.roe')}</span>
      <span class="seg">${['cs.roe0', 'cs.roe1', 'cs.roe2'].map((k, i) => html`<button class=${v.roe === i ? 'on' : ''} onClick=${() => setRoe(i)}>${t(k)}</button>`)}</span></div>
    ${v.asats.map((a) => html`<div class="tools"><b>${a.name}</b><small>${t('cs.rounds', a.rounds)}</small>
      ${a.rounds > 0 ? html`<select value=${aim[a.unit] ?? ''} onChange=${(e) => setAim({ ...aim, [a.unit]: e.target.value })}>${targets.map((s) => html`<option value=${s.i}>${s.name} (${n0(s.alt / 1000)} km)</option>`)}</select>
        <button class="mini" title=${t('cs.fire_tip')} onClick=${() => fire(a)}>${t('cs.fire')}</button>` : ''}</div>`)}
    ${v.orders.map((o) => html`<div class="tools"><small>${t('cs.order', o.id, o.sat_name)} : ${t(`cs.state.${o.state}`)}${o.state === 'flying' ? ` (${spHm(o.hit_at)})` : ''}</small>
      ${o.state === 'waiting' ? html`<button class="mini" onClick=${() => cancel(o)}>${t('cs.cancel')}</button>` : ''}</div>`)}
    ${v.destroyed.length ? html`<div class="warn">${t('cs.destroyed', v.destroyed.join(', '))}</div>` : ''}</div>`;
}

/** Registry 26.44: region of the passes chosen in the Space window, by the name of the objective
 * (registry 54.5: kept in the options, '' for the reference point; the main window passes it on
 * to the engine for the log, the automatic stop and the sounds). */
function SatsTab() {
  useTick(2000);
  // Registry 26.44: the passes over a region of the theatre (an objective's zone) or its reference point.
  const [region, setRegionS] = useState(() => OPTS.read('space_region', ''));
  const setRegion = (name) => { OPTS.write('space_region', name); setRegionS(name); invoke('sim_space_region', { name: name || null }).catch(() => {}); };
  const v = usePoll('sim_space', () => ({ god: ST.ui.ares, families: [], tracks: false, selected: null, region: OPTS.read('space_region', '') || null }), 2000);
  const [fams, setFams] = useState(spFams());
  const [sideF, setSideF] = useState('all');
  const [open, setOpen] = useState(false);
  const [onMap, setOnMap] = useState(() => { try { return localStorage.getItem('storm.space_onmap') !== '0'; } catch { return true; } });
  if (!v) return html`<div></div>`;
  const setMapOnly = (x) => { setOnMap(x); try { localStorage.setItem('storm.space_onmap', x ? '1' : '0'); } catch { /* storage unavailable */ } };
  const help = () => { OPTS.write('helptopic', 'espace'); invoke('open_panel', { name: 'help' }).catch(() => {}); };
  if (!v.enabled) return html`<div><div class="hd"><b>${t('panel.space')}</b></div><div class="empty">${t('space.off')}</div></div>`;
  const toggle = (f) => {
    const next = fams.includes(f) ? fams.filter((x) => x !== f) : [...fams, f];
    setFams(next);
    try { localStorage.setItem('storm.space_fams', JSON.stringify(next)); } catch { /* storage unavailable */ }
  };
  // "On the map only" (P, 27/11/2026): the satellites whose ground seen above 10° meets the
  // map in view (published by the map window), and the selected one.
  let bounds = null;
  try { bounds = JSON.parse(localStorage.getItem('storm.map_bounds') || 'null'); } catch { /* none */ }
  const covers = (s) => {
    if (!onMap || !bounds) return true;
    const [w, so, e, n] = bounds;
    if (e - w >= 300) return true;
    let x = s.lon; while (x < w - 180) x += 360; while (x > e + 180) x -= 360;
    const cx = Math.min(Math.max(x, w), e), cy = Math.min(Math.max(s.lat, so), n), r = Math.PI / 180;
    const d = 6371 * Math.acos(Math.min(1, Math.sin(s.lat * r) * Math.sin(cy * r) + Math.cos(s.lat * r) * Math.cos(cy * r) * Math.cos((cx - x) * r)));
    return d <= s.reach_km;
  };
  const sats = v.sats.filter((s) => fams.includes(s.family) && (sideF === 'all' || String(s.side) === sideF) && covers(s));
  const ids = new Set(sats.map((s) => s.i));
  const passes = v.passes.filter((p) => ids.has(p.sat));
  const next = new Map();
  for (const p of passes) { if (p.los >= v.now && (!next.has(p.sat) || p.aos < next.get(p.sat).aos)) next.set(p.sat, p); }
  const rows = sats.slice().sort((a, b) => (next.get(a.i)?.aos ?? 1e15) - (next.get(b.i)?.aos ?? 1e15));
  // Timeline: one hour back, 24 hours ahead.
  const t0 = v.now - 3600, t1 = v.now + 86400, W = 520, LW = 150, RH = 12;
  const x = (u) => LW + ((Math.min(Math.max(u, t0), t1) - t0) / (t1 - t0)) * W;
  const lineRows = rows.filter((s) => passes.some((p) => p.sat === s.i)).slice(0, 80);
  const hours = [];
  for (let h = Math.ceil(t0 / 3600) * 3600; h <= t1; h += 3 * 3600) hours.push(h);
  const H = lineRows.length * RH + 18;
  const pick = (s) => tauri.event.emitTo('main', 'menu', `space:sel:${s.i}`).catch(() => {});
  const col = (s) => (s.side === 0 || s.side === 1 ? SP_C[s.side] : '#a7adb5');
  const up = v.upcoming.length;
  return html`<div><div class="hd"><b>${t('panel.space')}</b><span>${t('space.count', sats.length, v.sats.length)}</span>${ST.ui.ares ? html`<span>· ${t('ui.ares_mode')}</span>` : ''}</div>
    <div class="tools"><span class="seg">${SP_FAMS.map((f) => html`<button class=${fams.includes(f) ? 'on' : ''} onClick=${() => toggle(f)}>${t(`space.fam.${f}`)}</button>`)}</span>
      <span class="seg">${[['all', 'space.side_all'], ['0', 'side.blue'], ['1', 'side.red']].map(([k, l]) => html`<button class=${sideF === k ? 'on' : ''} onClick=${() => setSideF(k)}>${t(l)}</button>`)}</span>
      <label title=${t('space.onmap_tip')}><input type="checkbox" checked=${onMap} onChange=${(e) => setMapOnly(e.target.checked)} /> ${t('space.onmap')}</label>
      ${v.regions && v.regions.length ? html`<label title=${t('space.region_tip')}>${t('space.region')} <select onChange=${(e) => setRegion(e.target.value)}>
        <option value="" selected=${!v.regions.some((r) => r.name === region)}>${t('space.region_theatre')}</option>
        ${v.regions.map((r) => html`<option value=${r.name} selected=${region === r.name}>${r.name}</option>`)}</select></label>` : ''}
      <button class="mini" onClick=${help}>?</button></div>
    ${up ? html`<div class="warn">${t('space.upcoming', up)}</div>` : ''}
    <${CounterSpace} v=${v} />
    <div class="lab">${v.regions && v.regions.some((r) => r.name === region) ? t('space.timeline_zone', region) : t('space.timeline')}</div>
    <svg class="frise" width=${LW + W + 6} height=${H}>
      ${hours.map((h) => html`<line x1=${x(h)} x2=${x(h)} y1="0" y2=${H - 12} class="grid" /><text x=${x(h)} y=${H - 2} class="hr" text-anchor="middle">${spHm(h)}</text>`)}
      ${lineRows.map((s, k) => html`<g onClick=${() => pick(s)} class="row"><text x="2" y=${k * RH + 9} class="nm" fill=${col(s)}>${s.name.length > 24 ? `${s.name.slice(0, 23)}…` : s.name}</text>
        ${passes.filter((p) => p.sat === s.i).map((p) => html`<rect x=${x(p.aos)} y=${k * RH + 2} width=${Math.max(2, x(p.los) - x(p.aos))} height=${RH - 4} fill=${col(s)} opacity=${p.los < v.now ? 0.35 : 0.85}><title>${s.name} · ${spHm(p.aos)}–${spHm(p.los)} UTC · ${Math.round(p.max_elev)}°</title></rect>`)}</g>`)}
      <line x1=${x(v.now)} x2=${x(v.now)} y1="0" y2=${H - 12} class="now" />
    </svg>
    <div class="lab">${t('space.list')}</div>
    <table class="tbl"><thead><tr><th>${t('space.col.name')}</th><th>${t('space.col.system')}</th><th>${t('space.col.side')}</th><th>${t('space.col.alt')}</th><th>${t('space.col.next')}</th><th>${t('space.col.elev')}</th></tr></thead>
      <tbody>${rows.map((s) => { const p = next.get(s.i); return html`<tr class=${s.above ? 'up' : ''} onClick=${() => pick(s)}>
        <td style=${`color:${col(s)}`}>${s.name}${s.public ? '' : html` <small title=${t('space.classified_tip')}>◆</small>`}</td><td>${s.system_name}<br/><small>${t(`space.cat.${s.category}`)}</small></td>
        <td>${s.side === 0 || s.side === 1 ? side(s.side) : '—'}</td><td class="num">${n0(s.alt / 1000)} km</td>
        <td>${p ? (p.aos <= v.now ? (p.open ? t('space.always') : t('space.now_until', spHm(p.los))) : `${spHm(p.aos)} (${spIn(p.aos - v.now)})`) : '—'}</td><td class="num">${p ? `${Math.round(p.max_elev)}°` : ''}</td></tr>`; })}</tbody></table>
    <div class="foot"><a onClick=${() => setOpen(!open)}>${v.elements_date ? t('space.notes', v.elements_date) : t('space.notes_ref')}</a>${open ? html`<ul>${v.notes.map((n) => html`<li>${n}</li>`)}</ul>` : ''}</div></div>`;
}

// ---- Briefing and debriefing (lot P9.8, screens S-03 and S-05) ----------------------------------
const OBJ_KIND = (k) => t(k);
function fmtStartP(sec) {
  const local = OPTS.time === 'local';
  return new Date(sec * 1000).toLocaleString(I18N.lang === 'fr' ? 'fr-FR' : 'en-GB', { dateStyle: 'long', timeStyle: 'short', ...(local ? {} : { timeZone: 'UTC' }) }) + (local ? '' : ' Z');
}
function fmtSpan(ticks) {
  const m = Math.floor(ticks / 6000), h = Math.floor(m / 60);
  return h ? `${h} h ${String(m % 60).padStart(2, '0')} min` : `${m} min`;
}

/** Lot P22c: **bold** of a briefing written in the scenario file, shown as bold (it showed the stars). */
const boldText = (text) => String(text).split(/\*\*(.+?)\*\*/g).map((x, i) => (i % 2 ? html`<b>${x}</b>` : x));

function Briefing() {
  const [b, setB] = useState(null);
  const plans = usePoll('sim_plans', () => ({}), 3000);
  const [real, setReal] = useState(null);
  useEffect(() => { invoke('sim_briefing').then(setB).catch((e) => report('briefing', e)); invoke('sim_realism').then(setReal).catch(() => {}); }, []);
  if (!b) return html`<div class="pane"></div>`;
  const s = b.summary;
  const dom = [['dom.air', b.own[0]], ['dom.surface', b.own[1]], ['dom.subsurface', b.own[2]], ['dom.ground', b.own[3]], ['brief.facilities', b.own[4] || 0]].filter((x) => x[1] > 0);
  const w = s && s.weather;
  const objs = plans ? plans.objectives : [];
  // The clock as the engine sees it, so the button shows what it did (P, 21/11/2026: « rien ne se passe »).
  const clock = usePoll('sim_clock', () => ({}), 500);
  const [msg, setMsg] = useState('');
  const run = () => {
    setMsg(t('brief.starting'));
    invoke('sim_control', { paused: false })
      .then(() => tauri.event.emitTo('main', 'menu', 'time:run').catch(() => {}))
      // Once the engine confirms the clock runs, the briefing closes itself and the map takes
      // the keyboard (P, 26/11/2026); if it did not start, the window stays open and says why.
      .then(() => new Promise((ok) => setTimeout(ok, 300)))
      .then(() => invoke('sim_clock'))
      .then((c) => (c.paused ? setMsg(t('brief.still_paused')) : invoke('close_panel', { name: 'briefing' })))
      .catch((e) => setMsg(`${t('ui.error')} ${e}`));
  };
  const missions = () => invoke('open_panel', { name: 'missions' }).catch((e) => setMsg(`${t('ui.error')} ${e}`));
  const running = clock && !clock.paused;
  return html`<div class="pane" id="briefing"><div class="hd"><b>${t('panel.briefing')}</b></div>
    <h2>${s ? s.name : (ST.info && ST.info.scenario)}</h2>
    ${s ? html`<div class="when">${fmtStartP(s.start)}</div><p class="desc">${s.description}</p>` : null}
    ${(b.orders || []).map(([sd, text]) => html`<div class="lab sect">${b.orders.length > 1 ? t('brief.orders_side', side(sd)) : t('brief.orders')}</div><p class="orders">${boldText(text)}</p>`)}
    <div class="lab sect">${t('brief.forces')}</div>
    <div class="kv">${dom.map(([k, n]) => html`<span>${t(k)}</span><b>${n}</b>`)}</div>
    ${s && s.ai.length ? html`<div class="lab sect">${t('brief.enemy')}</div>
      ${s.ai.map(([sd, doc, prof, diff]) => html`<p>${t('home.ai_line', side(sd), ...aiWords(doc, prof, diff))}</p>`)}` : null}
    ${w ? html`<div class="lab sect">${t('home.weather_h')}</div><p>${t('home.weather', w[0] != null ? String(Math.round(w[0])).padStart(3, '0') : '—', w[1] != null ? Math.round(w[1]) : '—',
      w[2] != null ? Math.round(w[2] * 8) : '—', w[3] != null ? fmtNum(w[3]) : '—', w[4] != null ? Math.round(w[4]) : '—')}</p>` : null}
    ${ST.info && ST.info.seed != null ? html`<p class="small">${t('brief.seed', String(ST.info.seed))}</p>` : null}
    ${real ? html`<div class="lab sect">${t('brief.realism')}</div><p>${t('opt.current', t(`opt.nets_${real.nets}`), t(`opt.delays_${real.delays}`), t(real.reflexes ? 'opt.on' : 'opt.off'), t(real.space ? 'opt.on' : 'opt.off'), t(real.intel_delay === 'none' ? 'opt.intel_delay_none' : 'opt.intel_delay_priority'), t(real.geopolitics ? 'opt.on' : 'opt.off')).replace(/^[^:]*:\s*/, '')}</p>` : null}
    <div class="lab sect">${t('home.objectives')}</div>
    ${objs.length ? objs.map((o) => html`<div class="lrow"><span class="nm">${o.name}</span><span class="what">${OBJ_KIND(o.kind)}</span><span class=${`lv ${o.status}`}>${t(OBJ_STATUS[o.status])}</span></div>`)
      : html`<div class="empty">${t('brief.no_objective')}</div>`}
    <div class="lab sect">${t('brief.howto')}</div>
    <p class="small">${t('brief.howto_text')}</p>
    <div class="tools end"><span class="clock">${msg || (clock ? (running ? t('brief.running', fmtClock(clock.tick)) : t('brief.paused', fmtClock(clock.tick))) : '')}</span>
      ${b.guide ? html`<button title=${t('brief.guide_hint')} onClick=${() => invoke('sim_open_guide').catch((e) => setMsg(`${t('ui.error')} ${e}`))}>${t('brief.guide')}</button>` : null}
      <button onClick=${missions}>${t('brief.missions')}</button>
      <button class="prim" disabled=${running} onClick=${run}>${running ? t('brief.run_on') : t('brief.run')}</button></div></div>`;
}

const DEB_TABS = [['result', 'deb.result'], ['losses', 'deb.losses'], ['chrono', 'deb.chrono'], ['ai', 'deb.ai']];
function Debrief() {
  const v = usePoll('sim_debrief', () => ({ god: ST.ui.ares }), 5000);
  const l = usePoll('sim_losses', () => ({}), 5000);
  const [tab, setTab] = useState('result');
  const [lvl, setLvl] = useState('all');
  if (!v) return html`<div class="pane"></div>`;
  const status = { achieved: t('obj.achieved'), failed: t('obj.failed'), pending: t('obj.pending') };
  const objRows = (sd) => {
    const list = v.objectives.filter((o) => o.side === sd);
    return list.length ? list.map((o) => html`<div class="lrow"><span class="nm">${o.name}</span><span class="what">${OBJ_KIND(o.kind)} · ${t('deb.value', fmtNum(o.value))}</span><span class=${`lv ${o.status}`}>${status[o.status]}</span></div>`)
      : html`<div class="empty">${t('home.no_objective')}</div>`;
  };
  // Share of units lost, [start, alive] (verdict without objectives: by the losses, lot 131).
  const lossPct = ([all, alive]) => (all ? Math.round(100 * (all - alive) / all) : 0);
  let body;
  if (tab === 'result') {
    const [b, r] = v.score;
    // Lot 131: the end reached (reason, time, verdict), or the end planned and its conditions.
    const e = v.end, sideName = (x) => t(x === 0 ? 'end.side.blue' : 'end.side.red');
    const verdictText = e.winner == null ? t('end.verdict.draw') : t(e.decisive ? 'end.verdict.decisive' : 'end.verdict.win', sideName(e.winner));
    const planned = e.at != null ? t(e.safety ? 'end.planned_safety' : 'end.planned', fmtClock(e.at), fmtSpan(e.at)) : t('end.planned_none');
    const rules = e.rules.map(([k, val]) => t(k, k === 'end.rule.objectives' ? t(`end.rule.side_${val}`) : fmtNum(Number(val), Number(val) % 1 ? 1 : 0)));
    // Point 27.26: before the end without Ares mode, the enemy's side stays hidden (no verdict).
    const verdict = e.ended != null || v.hidden ? null : (v.objectives.length ? (b > r ? 'deb.blue_ahead' : b < r ? 'deb.red_ahead' : 'deb.even') : 'deb.no_score');
    const foeSum = (label, val, u) => (v.hidden ? html`<div class="sum foe"><span>${side(1)} · ${label}</span><b>—</b><small>${t('deb.foe_hidden')}</small></div>`
      : html`<div class="sum foe"><span>${side(1)} · ${label}</span><b>${val}</b><small>${t('deb.alive', u[1], u[0])}</small></div>`);
    body = html`${e.ended != null
        ? html`<div class="endbox"><b>${t('end.title')}</b> · ${fmtClock(e.ended)} · ${e.side != null ? t(e.reason, sideName(e.side)) : t(e.reason)}<div class="vd">${verdictText}</div></div>`
        : html`<p class="small">${planned}${rules.length ? ` · ${t('end.rules')} ${rules.join(' ; ')}` : ''}</p>`}
      ${v.objectives.length ? html`<div class="sums">
        <div class="sum own"><span>${side(0)} · ${t('deb.score')}</span><b>${fmtNum(b)}</b><small>${t('deb.alive', v.units[0][1], v.units[0][0])}</small></div>
        ${foeSum(t('deb.score'), fmtNum(r), v.units[1])}</div>`
      : html`<div class="sums">
        <div class="sum own"><span>${side(0)} · ${t('deb.loss_share')}</span><b>${lossPct(v.units[0])} %</b><small>${t('deb.alive', v.units[0][1], v.units[0][0])}</small></div>
        ${foeSum(t('deb.loss_share'), `${lossPct(v.units[1])} %`, v.units[1])}</div>
        <p class="small">${t('deb.by_losses')}</p>`}
      ${verdict ? html`<p class="verdict">${t(verdict)}</p>` : null}
      ${e.political ? html`<p class="small">${t('deb.political', n0(e.political[0]), n0(e.political[1]))}</p>` : null}
      <div class="lab sect">${t('deb.obj_side', side(0))}</div>${objRows(0)}
      <div class="lab sect">${t('deb.obj_side', side(1))}</div>${v.hidden ? html`<div class="empty">${t('deb.foe_hidden')}</div>` : objRows(1)}`;
  } else if (tab === 'losses') {
    body = l ? html`<div class="sums">
        <div class="sum own"><span>${t('loss.received')}</span><b>${l.own_lost}</b><small>${t('loss.destroyed_n', l.own_lost)} · ${t('loss.damaged_n', l.own_damaged)}</small></div>
        <div class="sum foe"><span>${t('loss.inflicted')}</span><b>${l.foe_destroyed}</b><small>${t('loss.destroyed_n', l.foe_destroyed)} · ${t('loss.damaged_n', l.foe_damaged)}</small></div></div>
      <div class="lab sect">${t('loss.received')}</div>
      ${l.received.length ? l.received.map((r) => html`<div class=${`lrow ${r.level}`}><span class="nm">${r.name}</span><span class="what">${r.what}</span><span class="lv">${t('bda.' + r.level)}</span><span class="tm">${r.tick ? fmtClock(r.tick) : ''}</span></div>`) : html`<div class="empty">${t('loss.none_received')}</div>`}
      <div class="lab sect">${t('loss.inflicted')}</div>
      ${l.inflicted.length ? l.inflicted.map((r) => html`<div class=${`lrow ${r.level}`}><span class="nm">${r.name}</span><span class="what">${r.what}</span><span class="lv">${t('bda.' + r.level)}</span><span class="tm">${r.tick ? fmtClock(r.tick) : ''}</span></div>`) : html`<div class="empty">${t('loss.none_inflicted')}</div>`}
      <div class="lab sect">${t('loss.spent')}</div>
      ${l.spent.length ? l.spent.map((x) => html`<div class="lrow"><span class="nm">${x.name}</span><span class="n">${x.rounds}</span></div>`) : html`<div class="empty">${t('loss.none_spent')}</div>`}` : null;
  } else if (tab === 'chrono') {
    body = v.chronology.length ? v.chronology.map((x) => html`<div class=${`l ${x.kind}`}><span>${x.tick >= 1e15 ? '—' : fmtClock(x.tick)}</span> ${x.text}</div>`)
      : html`<div class="empty">${t('deb.no_event')}</div>`;
  } else {
    const ds = v.ai.filter((d) => lvl === 'all' || d.level === lvl);
    body = html`<div class="tools"><span class="seg">${[['all', 'deb.lvl_all'], ['theatre', 'deb.lvl_theatre'], ['operational', 'deb.lvl_operational'], ['tactical', 'deb.lvl_tactical']]
        .map(([k, lab]) => html`<button class=${lvl === k ? 'on' : ''} onClick=${() => setLvl(k)}>${t(lab)}</button>`)}</span></div>
      ${ds.length ? ds.map((d) => html`<div class=${`l ${d.level}`}><span>${fmtClock(d.tick)} ${side(d.side)}</span> ${d.text}</div>`) : html`<div class="empty">${t(v.hidden ? 'deb.ai_hidden' : 'deb.no_ai')}</div>`}`;
  }
  // Lot V0d (F-05, F-141): the replay of the simulation opens on the map.
  const replay = () => tauri.event.emitTo('main', 'menu', 'game:replay').then(() => invoke('ui_focus_main')).catch((e) => report('replay', e));
  return html`<div class="pane" id="debrief"><div class="hd"><b>${t('panel.debrief')}</b><span>${v.title} · ${t('deb.elapsed', fmtSpan(v.tick))}</span></div>
    <div class="tools"><span class="seg">${DEB_TABS.map(([k, lab]) => html`<button class=${tab === k ? 'on' : ''} onClick=${() => setTab(k)}>${t(lab)}</button>`)}</span>
      <button class="prim" title=${t('deb.replay_tip')} onClick=${replay}>${t('deb.replay')}</button>
      ${ST.info && ST.info.seed != null ? html`<span class="small">${t('brief.seed', String(ST.info.seed))}</span>` : null}</div>
    <div class="debody">${body}</div>
    <div class="foot">${t(tab === 'losses' ? 'deb.note_losses' : v.hidden ? 'deb.hidden_note' : 'deb.note')}</div></div>`;
}

// ---- Plan of the missions (point 7.17, read only) -----------------------------------------------
// A time axis (now to +6 h by default, zoomable) with one row per mission of the player's side
// (every side in Ares mode): wait on the ground, each flight's departure, transit, time on target
// and return, launches of the launchers and arrivals of their rounds, chains between missions,
// coordination groups by colour, lateness in amber, aircraft planned twice in red.
const PL_SPANS = [1, 3, 6, 12, 24];
// Muted colours apart from the side's blue, the amber of lateness and the red of conflicts.
const PL_GROUP_C = ['#93ae84', '#b39bc8', '#7fb8b0', '#9fb0d6', '#c2b49a', '#a8c7a0'];
const plGroupColour = (name) => { let h = 0; for (const c of String(name)) h = (h * 31 + c.charCodeAt(0)) >>> 0; return PL_GROUP_C[h % PL_GROUP_C.length]; };
const PL_LABEL = 190, PL_HEAD = 22, PL_LANE = 16, PL_AXIS = 28;
/** Station time over the zone assumed by the engine's schedule (STATION_S, 5 min), in ticks. */
const PL_STATION = 30000;

function Plan() {
  const v = usePoll('sim_schedule', () => ({ god: ST.ui.ares }), 2000);
  useTick(2000);
  const [span, setSpan] = useState(6);
  const [from, setFrom] = useState(null);      // null: follow the clock
  const [w, setW] = useState(1000);
  const box = useRef(null);
  useEffect(() => {
    const f = () => { if (box.current) setW(Math.max(560, box.current.clientWidth)); };
    f(); window.addEventListener('resize', f);
    return () => window.removeEventListener('resize', f);
  }, []);
  if (!v) return html`<div class="pane" id="plan" ref=${box}></div>`;
  const now = v.tick, spanT = span * 360000;
  const t0 = from ?? Math.max(0, now - spanT * 0.04), t1 = t0 + spanT;
  const plotW = w - PL_LABEL - 12;
  const x = (tk) => PL_LABEL + ((tk - t0) / spanT) * plotW;
  const xc = (tk) => Math.max(PL_LABEL, Math.min(PL_LABEL + plotW, x(tk)));
  const byId = new Map(v.missions.map((m) => [m.id, m]));
  // End of a mission as planned: the last return of its flights, else the last arrival of its
  // rounds, else its time on target plus the station time.
  const endOf = (m) => {
    // Point 7.17: a tanker mission ends when its last tanker leaves its racetrack.
    const ends = (m.tankers || []).map((k) => k.until).filter((u) => u != null);
    if (ends.length) return Math.max(...ends);
    const backs = m.flights.map((f) => f.back).filter((b) => b != null);
    if (backs.length) return Math.max(...backs);
    const arr = m.launches.map((l) => l.arrive).filter((a) => a != null);
    if (arr.length) return Math.max(...arr);
    return m.tot != null ? m.tot + PL_STATION : null;
  };
  // Estimated start of a waiting mission: the end of the mission it waits for, plus the delay.
  const startOf = (m, depth = 0) => {
    if (m.state !== 'waiting' || m.after == null || depth > 8) return null;
    const a = byId.get(m.after);
    if (!a) return null;
    const e = a.state === 'waiting' ? (() => { const s = startOf(a, depth + 1); const d = endOf(a); return d ?? (s != null ? s + PL_STATION : null); })() : endOf(a);
    return e != null ? Math.max(now, e) + m.after_delay : null;
  };
  // Rows: one lane per flight, one for the launches, at least one.
  let y = PL_AXIS;
  const rows = v.missions.map((m) => {
    const tk = (m.tankers || []).length > 0;
    const lanes = Math.max(1, (tk ? m.tankers.length : m.flights.length) + (m.launches.length ? 1 : 0));
    const r = { m, y, h: PL_HEAD + lanes * PL_LANE + 6, start: startOf(m), end: endOf(m) };
    y += r.h;
    return r;
  });
  const H = y + 8;
  const rowOf = new Map(rows.map((r) => [r.m.id, r]));
  const conflictOf = new Map();
  for (const c of v.conflicts) for (const id of [c.a, c.b]) { if (!conflictOf.has(id)) conflictOf.set(id, []); conflictOf.get(id).push(c); }
  // Time axis: a step that gives five to twelve marks.
  const step = [600, 1800, 3600, 7200, 14400].map((s) => s * 100).find((s) => spanT / s <= 12) || 14400 * 100;
  const marks = [];
  for (let k = Math.ceil(t0 / step) * step; k <= t1; k += step) marks.push(k);
  const zoom = (f) => { const i = PL_SPANS.indexOf(span); const j = Math.max(0, Math.min(PL_SPANS.length - 1, i + f)); setSpan(PL_SPANS[j]); };
  const shift = (f) => setFrom(Math.max(0, t0 + f * spanT / 4));
  const wheel = (e) => {
    if (e.ctrlKey) { e.preventDefault(); zoom(e.deltaY > 0 ? 1 : -1); } else if (e.shiftKey) { e.preventDefault(); shift(e.deltaY > 0 ? 1 : -1); }
  };
  const sideC = (s) => (s === 1 ? 'var(--ho)' : 'var(--fr)');
  const flightC = (m) => (m.coord ? plGroupColour(m.coord) : sideC(m.side));
  const mname = (id) => (byId.get(id) || {}).name || `#${id}`;
  const rowSvg = (r, i) => {
    const m = r.m, c = flightC(m), out = [], lab = [];
    lab.push(html`<rect class=${`pl-row${i % 2 ? ' odd' : ''}${conflictOf.has(m.id) ? ' bad' : ''}`} x="0" y=${r.y} width=${w} height=${r.h} />`);
    if (ST.ui.ares) lab.push(html`<rect x="0" y=${r.y + 2} width="3" height=${r.h - 4} style=${`fill:${sideC(m.side)}`} />`);
    if (m.coord) lab.push(html`<rect x="8" y=${r.y + 6} width="10" height="10" style=${`fill:${plGroupColour(m.coord)}`}><title>${t('link.coord')} : ${m.coord}</title></rect>`);
    lab.push(html`<text class="pl-name" x=${m.coord ? 24 : 8} y=${r.y + 15}>${m.name}</text>`);
    lab.push(html`<text class="pl-kind" x="8" y=${r.y + PL_HEAD + PL_LANE / 2 + 4}>${t(m.kind)}</text>`);
    const lane = (k) => r.y + PL_HEAD + k * PL_LANE + PL_LANE / 2;
    // A waiting mission: its wait until the estimated trigger (to the edge when unknown).
    if (m.state === 'waiting') {
      const end = r.start ?? t1;
      out.push(html`<rect class="pl-wait" x=${xc(now)} y=${r.y + PL_HEAD - 9} width=${Math.max(0, xc(end) - xc(now))} height="7"><title>${m.after != null ? t('pl.waiting_for', mname(m.after)) : t('pl.waiting')}</title></rect>`);
      out.push(html`<text class="pl-note" x=${xc(now) + 4} y=${r.y + 11}>${m.after != null ? `${t('pl.waiting_for', mname(m.after))}${r.start != null ? ` (${t('pl.est')} ${fmtHm(r.start)})` : ''}` : t('pl.waiting')}</text>`);
    }
    // Point 7.17: a tanker mission, one lane per tanker: transit, time on its racetrack (until its
    // fuel above bingo is burnt), fuel it can give, and the rendezvous of its receivers.
    const tankers = m.tankers || [];
    tankers.forEach((k, j) => {
      const yy = lane(j);
      const tip = t('pl.tk_tip', k.name, m.track_km != null ? Math.round(m.track_km) : '—', m.track_alt != null ? Math.round(m.track_alt) : '—', fmtNum(k.offload_kg / 1000, 1));
      lab.push(html`<text class="pl-lane" x=${PL_LABEL - 8} y=${yy + 4} text-anchor="end">${k.name}</text>`);
      const f = m.flights.find((x) => x.units.includes(k.unit));
      if (k.from == null) {
        if (m.state !== 'waiting') out.push(html`<rect class="pl-wait" x=${xc(now)} y=${yy - 4} width=${Math.max(0, xc(t1) - xc(now))} height="8"><title>${tip}</title></rect>`);
        return;
      }
      const dep = f && f.depart != null ? Math.min(f.depart, k.from) : null;
      if (!k.on_station && dep != null) out.push(html`<rect class="pl-transit" x=${xc(dep)} y=${yy - 4} width=${Math.max(1, xc(k.from) - xc(dep))} height="8" style=${`fill:${c}`}><title>${t('pl.lg.transit')} ${fmtHm(dep)} → ${fmtHm(k.from)} · ${tip}</title></rect>`);
      const end = k.until ?? t1;
      out.push(html`<rect class="pl-station" x=${xc(k.from)} y=${yy - 5} width=${Math.max(1, xc(end) - xc(k.from))} height="10" style=${`stroke:${c}`}><title>${t('pl.lg.station')} ${fmtHm(k.from)} → ${fmtHm(k.until)} · ${tip}</title></rect>`);
      out.push(html`<text class="pl-note" x=${xc(k.from) + 4} y=${yy - 7}>${t('pl.tk_note', fmtNum(k.offload_kg / 1000, 1))}</text>`);
      for (const r of (m.rendezvous || []).filter((x) => x.tanker === k.unit)) {
        const rt = t(r.contact ? 'pl.rdv_contact' : 'pl.rdv_go', r.name, r.mission || '—', fmtHm(r.since), fmtHm(r.meet));
        if (r.meet < t0 || r.meet > t1) continue;
        out.push(html`<g class=${`pl-rdv${r.contact ? ' contact' : ''}`}><title>${rt}</title><circle cx=${x(r.meet)} cy=${yy} r="4.5" /></g>`);
      }
    });
    if (tankers.length === 0) m.flights.forEach((f0, k) => {
      const yy = lane(k), tip = t('pl.flight_tip', f0.flight + 1, f0.names.join(', '));
      lab.push(html`<text class="pl-lane" x=${PL_LABEL - 8} y=${yy + 4} text-anchor="end">${t('pl.flight', f0.flight + 1)} · ${f0.units.length}</text>`);
      let f = f0;
      // A flight already gone whose departure the engine did not keep: from the start of the mission.
      if (f.depart == null && f.departed) f = { ...f, depart: Math.min(now, m.started ?? now) };
      // A waiting mission: its flights projected from the estimated trigger, paler.
      if (m.state === 'waiting') {
        if (r.start == null || f.depart == null || f.arrive == null) return;
        const d = r.start - f.depart;
        const g = html`<g class="pl-proj"><title>${t('pl.est')} · ${tip}</title>
          <rect class="pl-transit" x=${xc(f.depart + d)} y=${yy - 4} width=${Math.max(1, xc(f.arrive + d) - xc(f.depart + d))} height="8" style=${`fill:${c}`} />
          ${f.back != null ? html`<rect class="pl-back" x=${xc(f.arrive + d)} y=${yy - 2} width=${Math.max(0, xc(f.back + d) - xc(f.arrive + d))} height="4" style=${`fill:${c}`} />` : ''}</g>`;
        out.push(g);
        return;
      }
      if (f.depart == null) {
        out.push(html`<rect class="pl-wait" x=${xc(now)} y=${yy - 4} width=${Math.max(0, xc(t1) - xc(now))} height="8"><title>${tip}</title></rect>`);
        if (m.missing > 0 && k === 0) out.push(html`<text class="pl-note warn" x=${xc(now) + 4} y=${yy - 6}>${t('pl.missing', m.missing)}</text>`);
        return;
      }
      if (!f.departed && f.depart > now) out.push(html`<rect class="pl-ground" x=${xc(now)} y=${yy - 3} width=${Math.max(0, xc(f.depart) - xc(now))} height="6"><title>${t('pl.lg.ground')} · ${tip}</title></rect>`);
      if (f.arrive != null) {
        out.push(html`<rect class="pl-transit" x=${xc(f.depart)} y=${yy - 4} width=${Math.max(1, xc(f.arrive) - xc(f.depart))} height="8" style=${`fill:${c}`}><title>${t('pl.lg.transit')} ${fmtHm(f.depart)} → ${fmtHm(f.arrive)} · ${tip}</title></rect>`);
        if (f.back != null) out.push(html`<rect class="pl-back" x=${xc(f.arrive)} y=${yy - 2} width=${Math.max(0, xc(f.back) - xc(f.arrive))} height="4" style=${`fill:${c}`}><title>${t('pl.lg.back')} → ${fmtHm(f.back)} · ${tip}</title></rect>`);
        if (f.arrive >= t0 && f.arrive <= t1) out.push(html`<path class=${`pl-tot${m.late != null ? ' late' : ''}`} d=${`M${x(f.arrive)} ${yy - 6} l5 6 l-5 6 l-5 -6 z`}><title>${t('pl.lg.tot')} ${fmtDtg(f.arrive)}</title></path>`);
      }
      if (f.depart >= t0 && f.depart <= t1) out.push(html`<line class="pl-dep" x1=${x(f.depart)} x2=${x(f.depart)} y1=${yy - 6} y2=${yy + 6} />`);
    });
    // Lot M31d (point 26.24 b): refuellings planned in the flight plans (square, dashed): this
    // mission's on its first lane, a tanker mission's receivers to come on its first tanker's lane.
    for (const pr of [...(m.planned_rdv || []).map((x) => ({ ...x, tip: t('pl.rdv_planned', x.name, x.tanker_name, fmtHm(x.at)) })),
      ...(m.planned_in || []).map((x) => ({ ...x, tip: t('pl.rdv_planned_in', x.name, fmtHm(x.at)) }))]) {
      if (pr.at == null || pr.at < t0 || pr.at > t1) continue;
      const yy = lane(0);
      out.push(html`<g class="pl-rdvp"><title>${pr.tip}</title><rect x=${x(pr.at) - 4} y=${yy - 4} width="8" height="8" /></g>`);
    }
    if (m.launches.length) {
      const yy = lane(tankers.length || m.flights.length);
      lab.push(html`<text class="pl-lane" x=${PL_LABEL - 8} y=${yy + 4} text-anchor="end">${t('pl.launchers')} · ${new Set(m.launches.map((l) => l.unit)).size}</text>`);
      for (const l of m.launches) {
        const tip = t('pl.launch_tip', l.name, l.weapon, l.rounds, l.contact, fmtHm(l.fire_at), fmtHm(l.arrive));
        if (l.fire_at == null) { out.push(html`<text class="pl-note" x=${xc(now) + 4} y=${yy + 4}>${l.name} · ${t('sp.wait_tot')}<title>${tip}</title></text>`); continue; }
        const xa = xc(l.fire_at), xb = l.arrive != null ? xc(l.arrive) : xa;
        out.push(html`<g class=${`pl-fire${l.fired ? ' fired' : ''}${l.refused ? ' refused' : ''}`}><title>${tip}</title>
          <line x1=${xa} x2=${xb} y1=${yy} y2=${yy} /><path d=${`M${xa - 4} ${yy + 4} L${xa} ${yy - 4} L${xa + 4} ${yy + 4} z`} /><circle cx=${xb} cy=${yy} r="3.5" /></g>`);
      }
    }
    // Time on target in force across the row, amber when late.
    if (m.tot != null && m.tot >= t0 && m.tot <= t1) {
      out.push(html`<line class=${`pl-totl${m.late != null ? ' late' : ''}`} x1=${x(m.tot)} x2=${x(m.tot)} y1=${r.y + 2} y2=${r.y + r.h - 2} />`);
      out.push(html`<text class=${`pl-note${m.late != null ? ' late' : ''}`} x=${x(m.tot) + 4} y=${r.y + 12}>${t('sp.badge_tot', fmtHm(m.tot))}${m.tot_chosen ? '' : ` (${t('sp.computed')})`}${m.late != null ? ` · ${t('pl.late', fmtLate(m.late))}` : ''}</text>`);
    }
    if (m.others > 0) lab.push(html`<text class="pl-lane" x="8" y=${r.y + r.h - 6}>${t('pl.others', m.others)}</text>`);
    for (const cf of conflictOf.get(m.id) || []) out.push(html`<rect class="pl-conflict" x=${xc(cf.from)} y=${r.y + 2} width=${Math.max(2, xc(cf.to) - xc(cf.from))} height=${r.h - 4}><title>${t('pl.conflict', cf.name, mname(cf.a), mname(cf.b), fmtHm(cf.from), fmtHm(cf.to))}</title></rect>`);
    return { lab, plot: out };
  };
  // Chain arrows: from the planned end of A to the (estimated) start of B.
  const chains = rows.filter((r) => r.m.after != null && rowOf.has(r.m.after)).map((r) => {
    const a = rowOf.get(r.m.after);
    const xa = xc(a.end ?? now), xb = xc(r.start ?? r.m.started ?? a.end ?? now);
    const ya = a.y + a.h / 2, yb = r.y + PL_HEAD / 2 + 4;
    const mid = (ya + yb) / 2;
    return html`<path class="pl-chain" marker-end="url(#plArrow)" d=${`M${xa} ${ya} C${xa + 30} ${mid} ${xb - 30} ${mid} ${xb} ${yb}`}><title>${a.m.name} → ${r.m.name} (${t(`link.on.${r.m.after_on}`)})</title></path>`;
  });
  const drawn = rows.map(rowSvg);
  const legend = [['pl-lg wait', 'pl.waiting'], ['pl-lg ground', 'pl.lg.ground'], ['pl-lg transit', 'pl.lg.transit'], ['pl-lg tot', 'pl.lg.tot'], ['pl-lg back', 'pl.lg.back'], ['pl-lg station', 'pl.lg.station'], ['pl-lg rdv', 'pl.lg.rdv'], ['pl-lg rdvp', 'pl.lg.rdv_plan'], ['pl-lg fire', 'pl.lg.fire'], ['pl-lg chain', 'pl.lg.chain'], ['pl-lg late', 'pl.lg.late'], ['pl-lg conflict', 'pl.lg.conflict']];
  return html`<div class="pane" id="plan" ref=${box}>
    <div class="hd"><b>${t('panel.plan')}</b><span>${ST.ui.ares ? t('pl.ares') : t('pl.own')} · ${fmtDtg(now)}</span></div>
    <div class="tools"><span class="lab">${t('pl.span')}</span><span class="seg">${PL_SPANS.map((s) => html`<button class=${span === s ? 'on' : ''} onClick=${() => setSpan(s)}>${s} h</button>`)}</span>
      <span class="seg"><button onClick=${() => shift(-1)} title=${t('pl.earlier')}>◀</button><button class=${from == null ? 'on' : ''} onClick=${() => setFrom(null)}>${t('pl.now')}</button><button onClick=${() => shift(1)} title=${t('pl.later')}>▶</button></span>
      <span class="hint">${t('pl.zoom_hint')}</span></div>
    ${v.missions.length ? html`<svg class="plsvg" width=${w} height=${H} onWheel=${wheel}>
      <defs><pattern id="plHatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="6" height="6" class="pl-hbg" /><line x1="0" y1="0" x2="0" y2="6" class="pl-hl" /></pattern>
        <marker id="plArrow" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L8 4 L0 8 z" class="pl-arrowhead" /></marker>
        <clipPath id="plClip"><rect x=${PL_LABEL} y="0" width=${plotW} height=${H} /></clipPath></defs>
      ${drawn.map((d) => html`<g>${d.lab}</g>`)}
      <g clip-path="url(#plClip)">
        ${marks.map((k) => html`<line class="pl-grid" x1=${x(k)} x2=${x(k)} y1=${PL_AXIS - 6} y2=${H} />`)}
        ${drawn.map((d) => html`<g>${d.plot}</g>`)}
        ${chains}
        ${now >= t0 && now <= t1 ? html`<line class="pl-now" x1=${x(now)} x2=${x(now)} y1=${PL_AXIS - 8} y2=${H} />` : ''}
      </g>
      <line class="pl-sep" x1=${PL_LABEL} x2=${PL_LABEL} y1="0" y2=${H} />
      ${marks.map((k) => html`<text class="pl-axis" x=${x(k)} y="16" text-anchor="middle">${fmtHm(k)}</text>`)}
      ${now >= t0 && now <= t1 ? html`<text class="pl-axis now" x=${x(now) + 3} y=${PL_AXIS - 1}>${t('pl.now')}</text>` : ''}
      <text class="pl-axis" x="8" y="16">${t('pl.mission')}</text>
    </svg>` : html`<div class="empty">${t('pl.none')}</div>`}
    <div class="plfoot">
      <div class="plleg">${legend.map(([c, k]) => html`<span><i class=${c}></i>${t(k)}</span>`)}</div>
      <div class="lab">${t('pl.conflicts')}</div>
      ${v.conflicts.length ? v.conflicts.map((c) => html`<div class="plc">${t('pl.conflict', c.name, mname(c.a), mname(c.b), fmtHm(c.from), fmtHm(c.to))}</div>`) : html`<div class="hint">${t('pl.no_conflict')}</div>`}
      ${(() => { const rv = v.missions.flatMap((m) => (m.rendezvous || []).map((r) => ({ ...r, m: m.name }))); return html`<div class="lab">${t('pl.rdv_title')}</div>
        ${rv.length ? rv.map((r) => html`<div class="plc rdv">${t(r.contact ? 'pl.rdv_contact' : 'pl.rdv_go', r.name, r.mission || '—', fmtHm(r.since), fmtHm(r.meet))} · ${r.tanker_name} (${r.m})</div>`) : html`<div class="hint">${t('pl.rdv_none')}</div>`}`; })()}
      ${(() => { const pv = v.missions.flatMap((m) => m.planned_rdv || []); return pv.length ? html`<div class="lab">${t('pl.rdv_planned_title')}</div>
        ${pv.map((r) => html`<div class="plc rdv">${t('pl.rdv_planned', r.name, r.tanker_name, fmtHm(r.at))}</div>`)}` : ''; })()}
    </div></div>`;
}

// ---- Options (lot P9.9, screen S-08) -----------------------------------------------------------
const OPT_KEYS = ['view:ares', 'time:play', 'time:faster', 'time:slower', 'game:save', 'game:load', 'help:palette', 'panel:dbsheet', 'panel:card', 'panel:contacts', 'panel:journal',
  'panel:ai', 'panel:oob', 'panel:table', 'panel:todo', 'panel:missions', 'cmd:mission', 'panel:why', 'panel:doctrine', 'panel:losses',
  // Lot P9.7: orders and map actions.
  'act:attack', 'act:attack_with', 'act:card_weapons', 'act:card_mounts', 'act:card_sensors', 'act:card_state', 'act:oob_contacts',
  'act:roe_hold', 'act:roe_hold_all', 'act:cancel_attack', 'act:cancel_attack_all', 'act:stop', 'act:stop_all', 'act:leave_mission',
  'act:goto', 'act:track', 'act:next_unit', 'act:prev_unit', 'act:labels', 'act:zoom_in', 'act:zoom_out', 'act:ruler', 'act:sight',
  'view:map_theme_next', 'view:map_theme_prev', 'view:ui_theme_next', 'view:ui_theme_prev'];
function Options() {
  const [, bump] = useState(0);
  const redraw = () => bump((x) => x + 1);
  const [cur, setCur] = useState(null);
  const [grab, setGrab] = useState(null);
  useEffect(() => { invoke('sim_realism').then(setCur).catch(() => {}); }, []);
  // Lot D2: geographic data and log folders (saved by the application, applied at the next start).
  const [paths, setPaths] = useState(null);
  useEffect(() => { invoke('paths_info').then(setPaths).catch((e) => report('paths_info', e)); }, []);
  useEffect(() => {
    if (!grab) return undefined;
    const f = (e) => {
      e.preventDefault(); e.stopPropagation();
      if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
      if (e.key === 'Escape') { setGrab(null); return; }
      KEYS.set(grab, e.key === 'Delete' || e.key === 'Backspace' ? '' : KEYS.of(e));
      setGrab(null);
      tauri.event.emitTo('main', 'menu', 'opt:keys_changed').catch(() => {});
    };
    window.addEventListener('keydown', f, true);
    return () => window.removeEventListener('keydown', f, true);
  }, [grab]);
  const seg = (k, def, opts, after) => {
    const v = OPTS.read(k, def);
    return html`<span class="seg">${opts.map(([val, lab]) => html`<button class=${v === val ? 'on' : ''} onClick=${() => { OPTS.write(k, val); if (after) after(val); redraw(); }}>${t(lab)}</button>`)}</span>`;
  };
  const row = (label, ctl, note) => html`<div class="orow"><span class="ol">${t(label)}</span><span class="oc">${ctl}${note ? html`<small>${note}</small>` : null}</span></div>`;
  const realism = cur ? t('opt.current', t(`opt.nets_${cur.nets}`), t(`opt.delays_${cur.delays}`), t(cur.reflexes ? 'opt.on' : 'opt.off'), t(cur.space ? 'opt.on' : 'opt.off'), t(cur.intel_delay === 'none' ? 'opt.intel_delay_none' : 'opt.intel_delay_priority'), t(cur.geopolitics ? 'opt.on' : 'opt.off')) : '';
  const radial = Number(OPTS.read('radialms', '600')) || 600;
  const keys = KEYS.map();
  const sample = `${fmtDist(37000)} · ${fmtAlt(6000)} · ${fmtSpd(250, false)} · ${fmtSpd(12, true)}`;
  return html`<div class="pane" id="options"><div class="hd"><b>${t('panel.options')}</b></div><div class="obody">
    <div class="lab sect">${t('opt.realism')}</div>
    ${row('opt.nets', seg('realism.nets', 'full', [['full', 'opt.nets_full'], ['simplified', 'opt.nets_simplified'], ['off', 'opt.nets_off']]), t('opt.nets_note'))}
    ${row('opt.delays', seg('realism.delays', 'scenario', [['scenario', 'opt.delays_scenario'], ['none', 'opt.delays_none'], ['simplified', 'opt.delays_simplified'], ['realistic', 'opt.delays_realistic']]))}
    ${row('opt.reflexes', seg('realism.reflexes', 'on', [['on', 'opt.on'], ['off', 'opt.off']]), t('opt.reflexes_note'))}
    ${row('opt.space', seg('realism.space', 'on', [['on', 'opt.on'], ['off', 'opt.off']]), t('opt.space_note'))}
    ${row('opt.geopolitics', seg('realism.geopolitics', 'on', [['on', 'opt.on'], ['off', 'opt.off']]), t('opt.geopolitics_note'))}
    ${row('opt.intel_delay', seg('realism.intel_delay', 'priority', [['priority', 'opt.intel_delay_priority'], ['none', 'opt.intel_delay_none']]), t('opt.intel_delay_note'))}
    <p class="note">${t('opt.realism_note')} ${realism}</p>
    <${OptOrbits} />
    <div class="lab sect">${t('opt.display')}</div>
    ${row('opt.ranges', seg('rangekinds', 'both', [['both', 'opt.ranges_both'], ['weapons', 'opt.ranges_weapons'], ['sensors', 'opt.ranges_sensors']]))}
    ${row('opt.compact', seg('compact', '0', [['1', 'opt.on'], ['0', 'opt.off']], (v) => { document.body.dataset.compact = v === '1' ? '1' : ''; }))}
    ${row('opt.flashes', seg('flashes', '1', [['1', 'opt.on'], ['0', 'opt.off']]))}
    ${row('opt.munlink', seg('munlink', '1', [['1', 'opt.on'], ['0', 'opt.off']]), t('opt.munlink_note'))}
    ${row('opt.click_move', seg('clickmove', '0', [['1', 'opt.on'], ['0', 'opt.off']]), t('opt.click_move_note'))}
    ${row('opt.altstalk', seg('altstalk', '1', [['1', 'opt.on'], ['0', 'opt.off']]), t('opt.altstalk_note'))}
    ${row('opt.radial', html`<input type="range" min="300" max="1500" step="100" value=${radial} onInput=${(e) => { OPTS.write('radialms', e.target.value); redraw(); }} /><b class="num">${fmtNum(radial / 1000, 1)} s</b>`)}
    <div class="lab sect">${t('opt.stops')}</div>
    ${row('opt.stops_all', seg('autostop', '1', [['1', 'opt.on'], ['0', 'opt.off']]), t('opt.stops_note'))}
    ${(() => {
      // Kinds of event, stored together as in the Time menu (storm.stops).
      const d = { contact: true, inbound: true, loss: true, severe: true, mission: true, mission_started: true, fuel: true, satellite: false, ballistic: true, escalation: true, intrusion: true, gauge: true, geo_event: true, roe: true };
      let on = d; try { on = { ...d, ...(JSON.parse(OPTS.read('stops', 'null')) || {}) }; } catch { /* default */ }
      const off = OPTS.read('autostop', '1') === '0';
      const set = (k, v) => { OPTS.write('stops', JSON.stringify({ ...on, [k]: v })); redraw(); };
      // Point 27.55: the same list as the Time menu (ballistic launch included).
      return ['contact', 'inbound', 'loss', 'severe', 'mission', 'mission_started', 'fuel', 'satellite', 'ballistic', 'escalation', 'intrusion', 'gauge', 'geo_event', 'roe'].map((k) => html`<div class=${`orow${off ? ' dim' : ''}`}><span class="ol sub">${t(`stop.kind.${k}`)}</span><span class="oc"><span class="seg">
        <button class=${on[k] ? 'on' : ''} disabled=${off} onClick=${() => set(k, true)}>${t('opt.on')}</button><button class=${on[k] ? '' : 'on'} disabled=${off} onClick=${() => set(k, false)}>${t('opt.off')}</button></span></span></div>`);
    })()}
    <div class="lab sect">${t('opt.end')}</div>
    ${row('opt.maxhours', html`<input type="number" min="0" max="2000" step="12" value=${OPTS.read('maxhours', '96')} onChange=${(e) => { const n = Math.max(0, Math.round(Number(e.target.value) || 0)); OPTS.write('maxhours', String(n)); redraw(); }} /><b class="num">h</b>`, t('opt.maxhours_note'))}
    ${row('opt.autosave', html`<input type="number" min="0" max="1440" step="5" value=${OPTS.read('autosave', '15')} onChange=${(e) => { const n = Math.min(1440, Math.max(0, Math.round(Number(e.target.value) || 0))); OPTS.write('autosave', String(n)); redraw(); }} /><b class="num">min</b>`, t('opt.autosave_note'))}
    <div class="lab sect">${t('opt.units')}</div>
    ${row('opt.units_sys', seg('units', 'mixed', [['mixed', 'opt.units_mixed'], ['metric', 'opt.units_metric'], ['nautical', 'opt.units_nautical'], ['imperial', 'opt.units_imperial']]), sample)}
    ${row('opt.time', seg('time', 'zulu', [['zulu', 'opt.time_zulu'], ['local', 'opt.time_local']]), t('opt.time_note'))}
    ${row('opt.lang', html`<span class="seg">${[['fr', 'Français'], ['en', 'English']].map(([l, lab]) => html`<button class=${I18N.lang === l ? 'on' : ''} onClick=${() => invoke('ui_lang', { lang: l }).catch((e) => report('lang', e))}>${lab}</button>`)}</span>`)}
    ${paths ? optFolders(paths, setPaths) : null}
    <div class="lab sect">${t('opt.sound')}</div>
    ${soundRows(row, redraw)}
    <div class="lab sect">${t('opt.keys')}<button class="mini" onClick=${() => { KEYS.reset(); tauri.event.emitTo('main', 'menu', 'opt:keys_changed').catch(() => {}); redraw(); }}>${t('opt.keys_reset')}</button></div>
    ${row('opt.keyset', html`<span class="seg">${[['wargame', 'opt.keyset_wargame'], ['storm', 'opt.keyset_storm']].map(([k, l]) => html`<button class=${KEYS.set_name === k ? 'on' : ''} onClick=${() => { KEYS.use(k); tauri.event.emitTo('main', 'menu', 'opt:keys_changed').catch(() => {}); redraw(); }}>${t(l)}</button>`)}</span>`, t('opt.keyset_note'))}
    <p class="note">${t('opt.keys_note')}</p>
    <div class="keys">${OPT_KEYS.map((id) => html`<div class="krow"><span>${t(`menu.${id.replace(/:/g, '.')}`)}</span>
      <button class=${grab === id ? 'grab' : ''} onClick=${() => setGrab(id)}>${grab === id ? t('opt.keys_press') : (KEYS.label(keys[id]) || t('opt.keys_none'))}</button></div>`)}</div>
  </div></div>`;
}

/** Lot P21: the « Sound » section of the options: master volume (0, 25, 50, 75, 100 %), background
 *  music, the alerts switch and volume, and (lot P21 bis) the button of the Sounds window, where
 *  each sound is chosen by domain. Kept as storm.sound.* (the other windows follow through the
 *  storage event). */
function soundRows(row, redraw) {
  if (!SOUND) return null;
  const p = SOUND.prefs();
  const pct = (v) => html`<b class="num">${v} %</b>`;
  const onOff = (on, set) => html`<span class="seg"><button class=${on ? 'on' : ''} onClick=${() => { SOUND.unlock(); set(true); redraw(); }}>${t('opt.on')}</button><button class=${on ? '' : 'on'} onClick=${() => { set(false); redraw(); }}>${t('opt.off')}</button></span>`;
  const master = row('opt.sound_master', html`<span class="seg">${[0, 25, 50, 75, 100].map((v) => html`<button class=${p.master === v ? 'on' : ''} onClick=${() => { SOUND.unlock(); SOUND.setMaster(v); redraw(); }}>${v} %</button>`)}</span>${p.master !== 0 && ![25, 50, 75, 100].includes(p.master) ? pct(p.master) : null}`, t('opt.sound_master_note'));
  const q = p.alerts;
  const alerts = row('opt.sound_alerts', html`${onOff(q.on, (on) => SOUND.setOn('alerts', on))}
    <input type="range" min="0" max="100" step="5" value=${q.vol} disabled=${!q.on} onInput=${(e) => { SOUND.setVolume('alerts', Number(e.target.value)); redraw(); }} />${pct(q.vol)}`, t('opt.sound_alerts_note'));
  const prof = p.custom ? t('snd.profile.perso') : t(`snd.profile.${p.profile}`);
  const detail = row('opt.sound_detail', html`<button class="mini" onClick=${() => invoke('open_panel', { name: 'sounds' }).catch((e) => report('open_panel', e))}>${t('opt.sound_open')}</button>`, t('opt.sound_detail_note', prof));
  // P, 20/12/2026: background music, looped very low by the map window (its own file, never in the executable).
  const m = p.ambience;
  const ambience = row('opt.sound_ambience', html`${onOff(m.on, (on) => SOUND.setAmbienceOn(on))}
    <input type="range" min="0" max="100" step="5" value=${m.vol} disabled=${!m.on} onInput=${(e) => { SOUND.setAmbienceVolume(Number(e.target.value)); redraw(); }} />${pct(m.vol)}`, html`<${AmbienceNote} />`);
  return html`${master}${ambience}${alerts}${detail}`;
}

/** Lot P21 bis (decisions of P of 24-25/12/2026): the Sounds window. A tab per domain with its
 *  switch and volume, a profile (Sobre, Standard, Complet; « Personnalisé » once a sound is chosen
 *  by hand), the list of the sounds of the domain (switch, level, file, listen), a filter by level,
 *  and a matrix of every domain by level. The files are in the player's folder
 *  (Documents/STORM/sons), which this window opens; « Sons d'origine » puts STORM's back. */
function SoundsPanel() {
  const [, bump] = useState(0);
  const redraw = () => bump((x) => x + 1);
  const [dom, setDom] = useState(() => OPTS.read('sounds.tab', 'air'));
  const [lvl, setLvl] = useState('all');
  const [view, setView] = useState(() => OPTS.read('sounds.view', 'list'));
  const [info, setInfo] = useState(null);
  const [msg, setMsg] = useState('');
  useEffect(() => { invoke('sounds_info').then(setInfo).catch((e) => setMsg(`${t('ui.error')} ${e}`)); }, []);
  useEffect(() => { const f = (e) => { if (e.key && e.key.startsWith('storm.sound.')) redraw(); }; window.addEventListener('storage', f); return () => window.removeEventListener('storage', f); }, []);
  if (!SOUND) return null;
  const p = SOUND.prefs();
  const LV = { C: 'crit', N: 'need', S: 'wish' };
  const evs = SOUND.SOUND_EVENTS;
  const of = (d) => evs.filter(([id]) => id.startsWith(`${d}/`));
  const custom = new Set(info ? info.custom : []);
  const files = new Set(info ? info.files : []);
  const pickTab = (d) => { setDom(d); OPTS.write('sounds.tab', d); };
  const pickView = (v) => { setView(v); OPTS.write('sounds.view', v); };
  const changed = () => { try { localStorage.setItem('storm.sound.files', String(Date.now())); } catch { /* storage unavailable */ } SOUND.refreshFiles(); };
  const restore = () => invoke('sounds_restore').then((i) => { setInfo(i); changed(); setMsg(t('snd.restored')); }).catch((e) => setMsg(`${t('ui.error')} ${e}`));
  const open = () => invoke('sounds_open').then(() => setMsg(t('snd.opened'))).catch((e) => setMsg(`${t('ui.error')} ${e}`));
  const reread = () => invoke('sounds_info').then((i) => { setInfo(i); changed(); setMsg(t('snd.reread')); }).catch((e) => setMsg(`${t('ui.error')} ${e}`));
  const d = p.domains[dom] || { on: true, vol: 100 };
  const rows = of(dom).filter(([, l]) => lvl === 'all' || l === lvl);
  const nOn = of(dom).filter(([id]) => soundActive(id, p.profile, p.overrides)).length;
  const label = (id) => t(`snd.${id.replace('/', '.')}`);
  const profiles = ['sobre', 'standard', 'complet'];
  const tabs = html`<div class="stabs" role="tablist">${SOUND.SOUND_DOMAINS.map((k) => html`<button role="tab" class=${`${k === dom && view === 'list' ? 'on' : ''}${p.domains[k].on ? '' : ' off'}`} onClick=${() => { pickTab(k); pickView('list'); }}>${t(`snd.dom.${k}`)}<i>${of(k).length}</i></button>`)}
    <button role="tab" class=${`mx${view === 'matrix' ? ' on' : ''}`} onClick=${() => pickView('matrix')}>${t('snd.matrix')}</button></div>`;
  const list = html`
    <div class="sdom">
      <button class=${`sw${d.on ? ' on' : ''}`} aria-label=${t('snd.domain_switch')} onClick=${() => { SOUND.unlock(); SOUND.setDomainOn(dom, !d.on); redraw(); }}><span></span></button>
      <b>${t('snd.domain_all', t(`snd.dom.${dom}`))}</b><small>${d.on ? t('snd.domain_count', nOn, of(dom).length) : t('snd.domain_off')}</small>
      <span class="grow"></span>
      <small>${t('snd.domain_vol')}</small><input type="range" min="0" max="100" step="5" value=${d.vol} disabled=${!d.on} onInput=${(e) => { SOUND.setDomainVolume(dom, Number(e.target.value)); redraw(); }} /><b class="num">${d.vol} %</b>
      <span class="seg">${[['all', 'snd.level.all'], ['C', 'snd.level.C'], ['N', 'snd.level.N'], ['S', 'snd.level.S']].map(([k, l]) => html`<button class=${lvl === k ? 'on' : ''} onClick=${() => setLvl(k)}>${t(l)}</button>`)}</span>
    </div>
    <div class=${`stable${d.on ? '' : ' dim'}`}>
      <div class="sh"><span>${t('snd.col.on')}</span><span>${t('snd.col.event')}</span><span>${t('snd.col.level')}</span><span>${t('snd.col.file')}</span><span></span></div>
      ${rows.map(([id, l]) => { const on = soundActive(id, p.profile, p.overrides); return html`<div class=${`sr${on ? '' : ' mute'}`}>
        <span><input type="checkbox" checked=${on} aria-label=${t('snd.col.on')} onChange=${(e) => { SOUND.unlock(); SOUND.setSoundOn(id, e.target.checked); redraw(); }} /></span>
        <span class="ev" title=${label(id)}>${label(id)}</span>
        <span><span class=${`chip ${LV[l]}`}>${t(`snd.level.${l}`)}</span></span>
        <span class="file" title=${info ? `${info.folder}/${id}` : id}>${id}${custom.has(id) ? html` <em>${t('snd.own')}</em>` : files.has(id) || !info ? null : html` <em class="miss">${t('snd.missing')}</em>`}</span>
        <span><button class="play" aria-label=${t('opt.sound_test')} title=${t('opt.sound_test')} onClick=${() => SOUND.preview(id)}><svg width="10" height="12" viewBox="0 0 10 12" aria-hidden="true"><path d="M1 1l8 5-8 5z" fill="currentColor"/></svg></button></span>
      </div>`; })}
    </div>`;
  const matrix = html`<div class="smatrix">
      <div class="mh"><span>${t('snd.col.domain')}</span><span>${t('snd.col.switch')}</span>${['C', 'N', 'S'].map((l) => html`<span><span class=${`chip ${LV[l]}`}>${t(`snd.level.${l}`)}</span></span>`)}<span>${t('snd.col.heard')}</span></div>
      ${SOUND.SOUND_DOMAINS.map((k) => { const xs = of(k); const dd = p.domains[k]; const heard = xs.filter(([id]) => SOUND.heard(id)).length; return html`<div class=${`mr${dd.on ? '' : ' dim'}`}>
        <span><a href="#" onClick=${(e) => { e.preventDefault(); pickTab(k); pickView('list'); }}>${t(`snd.dom.${k}`)}</a></span>
        <span><button class=${`sw${dd.on ? ' on' : ''}`} aria-label=${t('snd.domain_switch')} onClick=${() => { SOUND.setDomainOn(k, !dd.on); redraw(); }}><span></span></button></span>
        ${['C', 'N', 'S'].map((l) => { const ys = xs.filter(([, x]) => x === l); const n = ys.filter(([id]) => soundActive(id, p.profile, p.overrides)).length; return html`<span class="num">${ys.length ? `${n} / ${ys.length}` : '—'}</span>`; })}
        <span class="num">${heard} / ${xs.length}</span></div>`; })}
    </div>`;
  return html`<div class="pane" id="sounds"><div class="hd"><b>${t('panel.sounds')}</b></div><div class="sbody">
    <p class="note">${t('snd.intro')}</p>
    <div class="sbar">
      <div class="sbox"><span class="lab">${t('snd.profile')}</span><span class="seg">${profiles.map((k) => html`<button class=${!p.custom && p.profile === k ? 'on' : ''} title=${t(`snd.profile.${k}_tip`)} onClick=${() => { SOUND.unlock(); SOUND.setProfile(k); redraw(); }}>${t(`snd.profile.${k}`)}</button>`)}<button class=${p.custom ? 'on' : ''} disabled title=${t('snd.profile.perso_tip')}>${t('snd.profile.perso')}</button></span></div>
      <div class="sbox"><span class="lab">${t('opt.sound_master')}</span><input type="range" min="0" max="100" step="5" value=${p.master} onInput=${(e) => { SOUND.setMaster(Number(e.target.value)); redraw(); }} /><b class="num">${p.master} %</b></div>
    </div>
    <div class="sbar">
      <div class="sbox grow"><span class="path" title=${info ? info.folder : ''}>${info ? info.folder : '…'}</span>
        <button onClick=${open}>${t('snd.open_folder')}</button><button onClick=${reread}>${t('snd.reread_btn')}</button><button class="quiet" onClick=${restore}>${t('snd.restore')}</button></div>
    </div>
    ${!p.alerts.on || p.master === 0 ? html`<p class="warn">${t('snd.all_off')}</p>` : null}
    ${tabs}
    ${view === 'matrix' ? matrix : list}
    <div class="slegend"><span><i class="crit"></i><b>${t('snd.level.C')}</b> ${t('snd.level.C_note')}</span><span><i class="need"></i><b>${t('snd.level.N')}</b> ${t('snd.level.N_note')}</span><span><i class="wish"></i><b>${t('snd.level.S')}</b> ${t('snd.level.S_note')}</span></div>
    <p class="note">${t('snd.folder_note')}</p>
    ${msg ? html`<p class="note">${msg}</p>` : null}
  </div></div>`;
}

/** Which music plays, and where the player puts his own (P, 20/12/2026). */
function AmbienceNote() {
  const [i, setI] = useState(null);
  useEffect(() => { invoke('ambience_info').then(setI).catch(() => {}); }, []);
  if (!i) return t('opt.sound_ambience_note', '…', '…');
  return i.file ? t(i.own ? 'opt.sound_ambience_own' : 'opt.sound_ambience_note', i.file, i.folder) : t('opt.sound_ambience_none', i.folder);
}

/** Lot diffusion 2: the « Space » section of the options: the orbit file in use (CelesTrak of a
 *  date, or STORM's reference orbits) and the button that downloads the orbits again, with its
 *  progress and result. The two-hour rule of CelesTrak is checked by the application. */
function OptOrbits() {
  const [info, setInfo] = useState(null);
  const [msg, setMsg] = useState({ text: '', bad: false });
  const [busy, setBusy] = useState(false);
  const load = () => invoke('orbits_info').then((i) => { setInfo(i); setBusy(i.busy); }).catch((e) => report('orbits_info', e));
  useEffect(() => {
    load();
    const subs = [
      tauri.event.listen('orbits_progress', (e) => { setBusy(true); setMsg({ text: ORBITS_TEXT.progress(e.payload), bad: false }); }),
      tauri.event.listen('orbits_done', (e) => { setBusy(false); setMsg({ text: ORBITS_TEXT.done(e.payload), bad: !e.payload.ok }); load(); }),
    ];
    return () => subs.forEach((p) => p.then((u) => u()).catch(() => {}));
  }, []);
  const update = () => {
    setBusy(true); setMsg({ text: '', bad: false });
    invoke('orbits_download').catch((e) => { setBusy(false); setMsg({ text: ORBITS_TEXT.refused(e), bad: true }); });
  };
  if (!info) return null;
  return html`<div class="lab sect">${t('opt.space_sect')}</div>
    <div class="orow"><span class="ol">${t('opt.orbits')}</span><span class="oc">
      <b>${ORBITS_TEXT.state(info)}</b>
      <button class="mini" disabled=${busy} onClick=${update}>${t('opt.orbits_update')}</button>
      ${msg.text ? html`<small class=${msg.bad ? 'warn' : ''}>${msg.text}</small>` : null}</span></div>
    <p class="note">${t('opt.orbits_note', info.dir)}</p>`;
}

/** Lot D2: the « Folders » section of the options: geographic data folder and log folder, each
 *  typed or chosen with the system's folder picker; empty goes back to the default. Saved in
 *  Documents/STORM/options.toml and applied at the next start; an environment variable
 *  (STORM_GEO, STORM_LOGS) still wins. */
function optFolders(paths, setPaths) {
  const set = (kind, path) => invoke('paths_set', { kind, path }).then(setPaths).catch((e) => report('paths_set', e));
  const pick = (kind, f) => invoke('paths_pick', { start: f.chosen || f.next || null })
    .then((p) => { if (p) set(kind, p); }).catch((e) => report('paths_pick', e));
  const one = (kind, label, f) => {
    const state = kind === 'geo' ? t(f.found ? 'opt.geo_found' : 'opt.geo_missing', f.next) : t('opt.logs_next', f.next);
    const notes = [state];
    if (f.env) notes.push(t('opt.folder_env', f.env));
    else if (f.next !== f.current) notes.push(t('opt.folder_restart', f.current));
    return html`<div class="orow"><span class="ol">${t(label)}</span><span class="oc">
      <input class="ofolder" type="text" value=${f.chosen} placeholder=${f.default} spellcheck="false"
        onChange=${(e) => set(kind, e.target.value)} />
      <button class="mini" onClick=${() => pick(kind, f)}>${t('opt.folder_pick')}</button>
      <button class="mini" disabled=${!f.chosen} onClick=${() => set(kind, '')}>${t('opt.folder_default')}</button>
      ${notes.map((n) => html`<small class=${kind === 'geo' && !f.found && n === state ? 'warn' : ''}>${n}</small>`)}</span></div>`;
  };
  return html`<div class="lab sect">${t('opt.folders')}</div>
    ${one('geo', 'opt.geo_dir', paths.geo)}
    ${one('logs', 'opt.log_dir', paths.logs)}
    <p class="note">${t('opt.folders_note', paths.file)}</p>`;
}

// ---- Scenario editor (lot P9.10, screen S-06) ---------------------------------------------------
/** Point 7.4: links of a scenario mission (keys after, after_on, after_delay_min, take_units,
 *  cancel_with, coord). An absent or default value takes its key off, so that the file keeps
 *  only what was set (the scenario reader accepts the French conditions too). */
function edLinks(d, m, i, change, nbr, sel) {
  const same = (d.mission || []).filter((x, j) => j !== i && sideOf(x.side) === sideOf(m.side) && x.name).map((x) => [x.name, x.name]);
  const keep = (n) => (n && !same.some(([k]) => k === n) ? [[n, `${n} ?`]] : []);
  const set = (k, v) => change((x) => { const y = x.mission[i]; if (v == null || v === '' || v === false || v === 0) delete y[k]; else y[k] = v; });
  const ON = { reussie: 'done', 'réussie': 'done', echouee: 'failed', 'échouée': 'failed', terminee: 'ended', 'terminée': 'ended' };
  const on = ON[m.after_on] || m.after_on || 'done';
  const groups = [...new Set((d.mission || []).filter((x) => sideOf(x.side) === sideOf(m.side) && x.coord).map((x) => x.coord))];
  const dl = `edg${i}`;
  return html`<div class="lab sect wide">${t('ed.links')}</div>
    ${sel('link.after', m.after || '', [['', t('link.none')], ...keep(m.after), ...same], (v) => change((x) => {
      const y = x.mission[i];
      if (v) y.after = v; else { delete y.after; delete y.after_on; delete y.after_delay_min; delete y.take_units; }
    }))}
    ${m.after ? sel('link.on', on, ['done', 'failed', 'ended'].map((k) => [k, t(`link.on.${k}`)]), (v) => set('after_on', v === 'done' && !m.after_on ? null : v)) : null}
    ${m.after ? nbr('link.delay', m.after_delay_min || null, (v) => set('after_delay_min', v > 0 ? v : null)) : null}
    ${m.after ? html`<label class="ck wide"><input type="checkbox" checked=${!!m.take_units} onChange=${(e) => set('take_units', e.target.checked)} />${t('link.take_units')}</label>` : null}
    ${sel('link.cancel_with', m.cancel_with || '', [['', t('link.none')], ...keep(m.cancel_with), ...same], (v) => set('cancel_with', v))}
    <label class="f" title=${t('link.coord_hint')}><span>${t('link.coord')}</span><input list=${dl} value=${m.coord || ''} onChange=${(e) => set('coord', e.target.value.trim())} />
      <datalist id=${dl}>${groups.map((g) => html`<option value=${g} />`)}</datalist></label>
    ${edObjective(d, m, i, change, sel)}`;
}

/** Lot V0d (F-41): objective of the mission's side it works towards (key `objective`) and what it
 *  does once that objective is decided (key `on_objective`, absent: continue). */
function edObjective(d, m, i, change, sel) {
  const objs = (d.objective || []).filter((o) => sideOf(o.side) === sideOf(m.side) && o.name).map((o) => [o.name, o.name]);
  const keep = m.objective && !objs.some(([k]) => k === m.objective) ? [[m.objective, `${m.objective} ?`]] : [];
  const stop = m.on_objective === 'stop' || m.on_objective === 'arreter' || m.on_objective === 'arrêter';
  return html`${sel('mobj.objective', m.objective || '', [['', t('mobj.none')], ...keep, ...objs], (v) => change((x) => {
      const y = x.mission[i];
      if (v) y.objective = v; else { delete y.objective; delete y.on_objective; }
    }))}
    ${m.objective ? sel('mobj.on_decided', stop ? 'stop' : 'continue', [['continue', t('mobj.continue')], ['stop', t('mobj.stop')]], (v) => change((x) => {
      const y = x.mission[i];
      if (v === 'stop') y.on_objective = 'stop'; else delete y.on_objective;
    })) : null}`;
}

/** Series 1: planning of a scenario mission (keys flight_size, min_launch, tot_min). Zero or
 *  empty takes the key off; a negative value is kept so that the live checks show it. */
const ED_STRIKE = ['frappe', 'suppression'];
function edPlan(m, i, change, nbr) {
  const set = (k, v) => change((x) => { const y = x.mission[i]; if (v == null || v === 0 || Number.isNaN(v)) delete y[k]; else y[k] = k === 'tot_min' ? v : Math.round(v); });
  const mk = edMisKind(m.kind);
  const air = MIS_AIR.includes(mk) || mk === 'reconnaissance';
  const strike = ED_STRIKE.includes(mk);
  if (!air && m.flight_size == null && m.min_launch == null && m.tot_min == null) return null;
  return html`<div class="lab sect wide">${t('ed.strike_plan')}</div>
    ${air || m.flight_size != null ? nbr('ed.flight_size', m.flight_size ?? null, (v) => set('flight_size', v)) : null}
    ${air || m.min_launch != null ? nbr('ed.min_launch', m.min_launch ?? null, (v) => set('min_launch', v)) : null}
    ${strike || m.tot_min != null ? html`<label class="f" title=${t('sp.tot_hint')}><span>${t('ed.tot_min')}</span><input type="number" step="1" value=${m.tot_min ?? ''} onChange=${(e) => { const v = e.target.value === '' ? null : Number(e.target.value); change((x) => { if (v == null || Number.isNaN(v)) delete x.mission[i].tot_min; else x.mission[i].tot_min = v; }); }} /></label>` : null}`;
}

/** Series 1: coordination groups with a chosen time on target ([[coord_group]] side, name, tot_min). */
function edGroups(d, change, sel) {
  const list = d.coord_group || [];
  const names = (side) => [...new Set((d.mission || []).filter((x) => sideOf(x.side) === side && x.coord).map((x) => x.coord))];
  const setG = (i, f) => change((x) => { f(x.coord_group[i]); });
  return html`<div class="lab sect">${t('ed.coord_groups')}<button class="mini" onClick=${() => change((x) => { const used = names(0).filter((n) => !(x.coord_group || []).some((g) => g.name === n)); (x.coord_group ||= []).push({ side: 'blue', name: used[0] || 'alpha', tot_min: 60 }); })}>${t('ed.add')}</button></div>
    <p class="hint edg-hint">${t('ed.group_hint')}</p>
    ${list.length ? list.map((g, i) => html`<div class="grid edgroup">
        ${sel('ed.side', sideOf(g.side) ? 'red' : 'blue', [['blue', t('side.blue')], ['red', t('side.red')]], (v) => setG(i, (y) => { y.side = v; }))}
        <label class="f"><span>${t('ed.group_name')}</span><input list=${`edgg${i}`} value=${g.name || ''} onChange=${(e) => setG(i, (y) => { y.name = e.target.value.trim(); })} />
          <datalist id=${`edgg${i}`}>${names(sideOf(g.side)).map((n) => html`<option value=${n} />`)}</datalist></label>
        <label class="f"><span>${t('ed.group_tot')}</span><input type="number" step="1" value=${g.tot_min ?? ''} onChange=${(e) => setG(i, (y) => { y.tot_min = Number(e.target.value) || 0; })} /></label>
        <button class="mini del" title=${t('ed.delete')} onClick=${() => change((x) => { x.coord_group.splice(i, 1); if (!x.coord_group.length) delete x.coord_group; })}>✕</button></div>`)
      : html`<div class="empty">${t('ed.no_group')}</div>`}`;
}

/** Registry 26.41 (first step): air-defence batteries ([[battery]] name, command post, members)
 *  and planned targets ([[planned_target]] side, units) as forms, instead of TOML text only.
 *  Members and targets are ticked among the units the scenario names ("Sokol 1"… when count > 1). */
function edLabelsWhere(d, side, keep) {
  const out = [];
  for (const u of d.unit || []) {
    if (sideOf(u.side) !== side || !keep(u)) continue;
    const n = u.count || 1;
    if (n > 1) for (let k = 1; k <= n; k++) out.push(`${u.name} ${k}`); else out.push(u.name);
  }
  return out;
}
function EdBattery({ d, b, i, change, sel }) {
  const all = [0, 1].map((s) => unitLabels(d, s));
  const guess = (b.members || []).length && all[1].includes(b.members[0]) ? 1 : 0;
  const [side, setSide] = useState(guess);
  // Ground units only (the launchers, radars and command posts of a battery), plus any member
  // already listed that is not one (kept visible so that it can be unticked).
  const cands = [...new Set([...edLabelsWhere(d, side, (u) => String(u.platform || '').startsWith('dbs:ground:')), ...(b.members || []).filter((n) => all[side].includes(n))])];
  const setB = (f) => change((x) => { f(x.battery[i]); });
  return html`<div class="grid edgroup">
    <label class="f"><span>${t('ed.battery_name')}</span><input value=${b.name || ''} onChange=${(e) => setB((y) => { y.name = e.target.value.trim(); })} /></label>
    ${sel('ed.side', side ? 'red' : 'blue', [['blue', t('side.blue')], ['red', t('side.red')]], (v) => setSide(sideOf(v)))}
    ${sel('ed.battery_cp', b.cp || '', [['', t('ed.battery_cp_none')], ...(b.cp && !cands.includes(b.cp) ? [[b.cp, `${b.cp} ?`]] : []), ...cands.map((n) => [n, n])], (v) => setB((y) => { if (v) y.cp = v; else delete y.cp; }))}
    <button class="mini del" title=${t('ed.delete')} onClick=${() => change((x) => { x.battery.splice(i, 1); if (!x.battery.length) delete x.battery; })}>✕</button>
    <span class="f wide"><span>${t('ed.battery_members')}</span><span class="row wrap">${cands.length ? cands.map((n) => html`<label class="ck"><input type="checkbox" checked=${(b.members || []).includes(n)} onChange=${(e) => setB((y) => { const l = new Set(y.members || []); if (e.target.checked) l.add(n); else l.delete(n); y.members = [...l]; })} />${n}</label>`) : html`<small>${t('ed.battery_no_unit')}</small>`}</span></span>
    ${(b.members || []).filter((n) => !all[0].includes(n) && !all[1].includes(n)).length ? html`<p class="bad wide">${t('ed.battery_unknown', (b.members || []).filter((n) => !all[0].includes(n) && !all[1].includes(n)).join(', '))}</p>` : null}
  </div>`;
}
function edBatteries(d, change, sel) {
  const list = d.battery || [];
  return html`<div class="lab sect">${t('ed.batteries')}<button class="mini" onClick=${() => change((x) => { (x.battery ||= []).push({ name: `Batterie ${(x.battery || []).length + 1}`, members: [] }); })}>${t('ed.add')}</button></div>
    <p class="hint edg-hint">${t('ed.battery_hint')}</p>
    ${list.length ? list.map((b, i) => html`<${EdBattery} key=${`edb${i}`} d=${d} b=${b} i=${i} change=${change} sel=${sel} />`) : html`<div class="empty">${t('ed.no_battery')}</div>`}`;
}
function edPlanned(d, change, sel) {
  const list = d.planned_target || [];
  const setP = (i, f) => change((x) => { f(x.planned_target[i]); });
  return html`<div class="lab sect">${t('ed.planned')}<button class="mini" onClick=${() => change((x) => { (x.planned_target ||= []).push({ side: 'blue', units: [] }); })}>${t('ed.add')}</button></div>
    <p class="hint edg-hint">${t('ed.planned_hint')}</p>
    ${list.length ? list.map((p, i) => {
      const side = sideOf(p.side);
      // The targets are units of the other side.
      const cands = [...new Set([...unitLabels(d, 1 - side), ...(p.units || [])])];
      return html`<div class="grid edgroup">
        ${sel('ed.side', side ? 'red' : 'blue', [['blue', t('side.blue')], ['red', t('side.red')]], (v) => setP(i, (y) => { y.side = v; }))}
        <button class="mini del" title=${t('ed.delete')} onClick=${() => change((x) => { x.planned_target.splice(i, 1); if (!x.planned_target.length) delete x.planned_target; })}>✕</button>
        <span class="f wide"><span>${t('ed.planned_units')}</span><span class="row wrap">${cands.map((n) => html`<label class="ck"><input type="checkbox" checked=${(p.units || []).includes(n)} onChange=${(e) => setP(i, (y) => { const l = new Set(y.units || []); if (e.target.checked) l.add(n); else l.delete(n); y.units = [...l]; })} />${n}</label>`)}</span></span>
      </div>`;
    }) : html`<div class="empty">${t('ed.no_planned')}</div>`}`;
}

/** Registry 26.41 (second step): weapon employment doctrine ([[weapon_doctrine]]), air tactics
 *  ([[air_tactics]]) and the submarines' dive reflex ([[sub_reflex]]) as forms: one line per side,
 *  or per unit of it; an empty field keeps the side's value or the engine's default. */
const ED_WD_DOMS = ['air', 'surface', 'land', 'subsurface'];
const ED_AT_KEYS = ['crank', 'notch', 'emcon', 'profile'];
function edDoctrineLine(d, change, sel, key, x, i, body) {
  const side = sideOf(x.side);
  const units = unitLabels(d, side);
  const setL = (f) => change((c) => { f(c[key][i]); });
  return html`<div class="grid edgroup">
    ${sel('ed.side', side ? 'red' : 'blue', [['blue', t('side.blue')], ['red', t('side.red')]], (v) => setL((y) => { y.side = v; if (y.unit && !unitLabels(d, sideOf(v)).includes(y.unit)) delete y.unit; }))}
    ${sel('ed.doc_unit', x.unit || '', [['', t('ed.doc_whole_side')], ...(x.unit && !units.includes(x.unit) ? [[x.unit, `${x.unit} ?`]] : []), ...units.map((n) => [n, n])], (v) => setL((y) => { if (v) y.unit = v; else delete y.unit; }))}
    ${body(setL)}
    <button class="mini del" title=${t('ed.delete')} onClick=${() => change((c) => { c[key].splice(i, 1); if (!c[key].length) delete c[key]; })}>✕</button>
  </div>`;
}
function edTri(sel, label, v, set) {
  return sel(label, v == null ? '' : v ? 'on' : 'off', [['', t('ed.doc_default')], ['on', t('ed.doc_on')], ['off', t('ed.doc_off')]], (x) => set(x == null ? null : x === 'on'));
}
function edDoctrines(d, change, sel, nbr) {
  const wd = d.weapon_doctrine || [], at = d.air_tactics || [], sr = d.sub_reflex || [];
  const opt = (y, k, v) => { if (v == null || v === '' || Number.isNaN(v)) delete y[k]; else y[k] = v; };
  return html`<div class="lab sect">${t('ed.wd')}<button class="mini" onClick=${() => change((c) => { (c.weapon_doctrine ||= []).push({ side: 'blue', domain: 'air' }); })}>${t('ed.add')}</button></div>
    <p class="hint edg-hint">${t('ed.wd_hint')}</p>
    ${wd.length ? wd.map((x, i) => edDoctrineLine(d, change, sel, 'weapon_doctrine', x, i, (setL) => html`
      ${sel('ed.wd_domain', x.domain || 'air', ED_WD_DOMS.map((k) => [k, t(`ed.wd_dom_${k}`)]), (v) => setL((y) => { y.domain = v || 'air'; }))}
      ${nbr('ed.wd_rounds', x.rounds ?? null, (v) => setL((y) => opt(y, 'rounds', v == null ? null : Math.max(1, Math.min(8, Math.round(v))))))}
      ${nbr('ed.wd_range', x.range_pct ?? null, (v) => setL((y) => opt(y, 'range_pct', v == null ? null : Math.max(30, Math.min(100, Math.round(v))))))}`)) : html`<div class="empty">${t('ed.no_wd')}</div>`}
    <div class="lab sect">${t('ed.at')}<button class="mini" onClick=${() => change((c) => { (c.air_tactics ||= []).push({ side: 'blue' }); })}>${t('ed.add')}</button></div>
    <p class="hint edg-hint">${t('ed.at_hint')}</p>
    ${at.length ? at.map((x, i) => edDoctrineLine(d, change, sel, 'air_tactics', x, i, (setL) => ED_AT_KEYS.map((k) => {
      // Point 27.25: the doctrines' names are read too; the form writes the short one.
      const v = x[k] ?? (k === 'emcon' ? x.emcon_threat : k === 'profile' ? x.attack_profile : undefined);
      return edTri(sel, `ed.at_${k}`, v, (b) => setL((y) => { delete y.emcon_threat; delete y.attack_profile; opt(y, k, b); }));
    }))) : html`<div class="empty">${t('ed.no_at')}</div>`}
    <div class="lab sect">${t('ed.sr')}<button class="mini" onClick=${() => change((c) => { (c.sub_reflex ||= []).push({ side: 'blue', depth: false }); })}>${t('ed.add')}</button></div>
    <p class="hint edg-hint">${t('ed.sr_hint')}</p>
    ${sr.length ? sr.map((x, i) => edDoctrineLine(d, change, sel, 'sub_reflex', x, i, (setL) =>
      sel('ed.sr_depth', x.depth ? 'on' : 'off', [['on', t('ed.doc_on')], ['off', t('ed.doc_off')]], (v) => setL((y) => { y.depth = v === 'on'; })))) : html`<div class="empty">${t('ed.no_sr')}</div>`}`;
}

/** Registry 26.41: geopolitics ([geopolitics]) as a form: the section on or off, political
 *  delay, legitimacy threshold, the territories' box, and for each side its starting level,
 *  gauges, cyber teams, countries added or removed and areas drawn on the map; then the
 *  geopolitical events (triggers and effects). */
const ED_GEO_LEVELS = [[1, 'geo.crisis'], [2, 'geo.limited'], [3, 'geo.open'], [4, 'geo.deep']];
const ED_GEO_NAMES = { 'crise': 1, 'crisis': 1, 'conflit limité': 2, 'conflit limite': 2, 'limited': 2, 'limited conflict': 2, 'conflit ouvert': 3, 'open': 3, 'open conflict': 3, 'frappes en profondeur': 4, 'deep': 4, 'deep strikes': 4 };
const edGeoLevel = (l) => (typeof l === 'number' ? l : l == null ? null : ED_GEO_NAMES[String(l).toLowerCase()] ?? (Number(l) || null));
function edGeopolitics(d, change, sel, nbr, txt, pick) {
  const g = d.geopolitics;
  const setG = (f) => change((x) => { const c = (x.geopolitics ||= {}); f(c); });
  const opt = (o, k, v) => { if (v == null || v === '' || Number.isNaN(v)) delete o[k]; else o[k] = v; };
  const head = html`<div class="lab sect">${t('ed.geo')}</div>
    <label class="ck"><input type="checkbox" checked=${!!g && g.enabled !== false} onChange=${(e) => change((x) => { if (e.target.checked) { x.geopolitics ||= {}; delete x.geopolitics.enabled; } else if (x.geopolitics && Object.keys(x.geopolitics).some((k) => k !== 'enabled')) x.geopolitics.enabled = false; else delete x.geopolitics; })} />${t('ed.geo_on')}</label>
    <p class="hint edg-hint">${t('ed.geo_hint')}</p>`;
  if (!g || g.enabled === false) return head;
  const sides = g.side || [];
  const sideRow = (sd) => {
    const k = sides.findIndex((y) => sideOf(y.side) === sd);
    const y = k >= 0 ? sides[k] : { side: sd ? 'red' : 'blue' };
    const setS = (f) => setG((c) => { const l = (c.side ||= []); let j = l.findIndex((z) => sideOf(z.side) === sd); if (j < 0) { l.push({ side: sd ? 'red' : 'blue' }); j = l.length - 1; } f(l[j]); if (Object.keys(l[j]).length === 1) l.splice(j, 1); if (!l.length) delete c.side; });
    const list = (v) => v.split(/[\s,;]+/).map((z) => z.trim().toUpperCase()).filter(Boolean);
    const lvl = edGeoLevel(y.level);
    return html`<div class="grid edgroup">
      <span class="f"><span>${t('ed.side')}</span><b>${t(sd ? 'side.red' : 'side.blue')}</b></span>
      ${sel('ed.geo_level', lvl ?? '', [['', t('ed.doc_default')], ...ED_GEO_LEVELS.map(([n, l]) => [String(n), t(l)])], (v) => setS((z) => { if (v) z.level = Number(v); else delete z.level; }))}
      ${nbr('ed.geo_legitimacy', y.legitimacy ?? null, (v) => setS((z) => opt(z, 'legitimacy', v == null ? null : Math.max(0, Math.min(100, v)))))}
      ${nbr('ed.geo_opinion', y.opinion ?? null, (v) => setS((z) => opt(z, 'opinion', v == null ? null : Math.max(0, Math.min(100, v)))))}
      ${nbr('ed.geo_cohesion', y.cohesion ?? null, (v) => setS((z) => opt(z, 'cohesion', v == null ? null : Math.max(0, Math.min(100, v)))))}
      ${nbr('ed.geo_cyber', (g.cyber || {})[sd ? 'red' : 'blue'] ?? null, (v) => setG((c) => { const cy = (c.cyber ||= {}); const key = sd ? 'red' : 'blue'; for (const o of Object.keys(cy)) if (sideOf(o) === sd) delete cy[o]; if (v != null && !Number.isNaN(v)) cy[key] = Math.max(0, Math.min(10, Math.round(v))); if (!Object.keys(cy).length) delete c.cyber; }))}
      <label class="f" title=${t('ed.geo_iso_hint')}><span>${t('ed.geo_add')}</span><input value=${(y.add || []).join(', ')} onChange=${(e) => setS((z) => { const l = list(e.target.value); if (l.length) z.add = l; else delete z.add; })} /></label>
      <label class="f" title=${t('ed.geo_iso_hint')}><span>${t('ed.geo_remove')}</span><input value=${(y.remove || []).join(', ')} onChange=${(e) => setS((z) => { const l = list(e.target.value); if (l.length) z.remove = l; else delete z.remove; })} /></label>
      <span class="f wide"><span>${t('ed.geo_areas')}</span><span class="row"><button onClick=${() => pick(`geoter:${sd}:zpoly`, 'polygon')}>${t('ed.geo_area_add')}</button>
        <small>${t('ed.geo_area_n', (y.territory || []).length + (y.polygon || []).length)}</small>
        ${(y.territory || []).length || (y.polygon || []).length ? html`<button class="mini del" title=${t('ed.geo_area_clear')} onClick=${() => setS((z) => { delete z.territory; delete z.polygon; })}>✕</button>` : null}</span></span>
    </div>`;
  };
  // Registry 26.41: the box the territories are clipped to (south, west, north, east), and the
  // geopolitical events (lot P12.3).
  const bx = g.bounds || (g.area ? { west: g.area[0], south: g.area[1], east: g.area[2], north: g.area[3] } : {});
  const setBox = (k, v) => setG((c) => { const b = c.bounds ? { ...c.bounds } : (c.area ? { west: c.area[0], south: c.area[1], east: c.area[2], north: c.area[3] } : {}); delete c.area; if (v == null || Number.isNaN(v)) delete b[k]; else b[k] = v; if (['south', 'west', 'north', 'east'].every((q) => b[q] != null)) c.bounds = b; else if (Object.keys(b).length) c.bounds = b; else delete c.bounds; });
  const gauges = [['legitimite', 'ed.geo_g_legitimite'], ['opinion', 'ed.geo_g_opinion'], ['cohesion', 'ed.geo_g_cohesion']];
  const gnorm = (k) => ({ 'légitimité': 'legitimite', legitimacy: 'legitimite', 'cohésion': 'cohesion' })[k] || k;
  const lvls = [['', t('ed.doc_default')], ...ED_GEO_LEVELS.map(([n, l]) => [String(n), t(l)])];
  const evs = (g.event || []).map((ev, i) => {
    const setV = (f) => setG((c) => { f(c.event[i]); });
    const mode = ev.below != null ? 'below' : 'above';
    return html`<div class="grid edgroup">
      ${txt('ed.name', ev.name, (v) => setV((z) => { z.name = v; }))}
      ${sel('ed.side', ev.side ? (sideOf(ev.side) ? 'red' : 'blue') : '', [['', '—'], ['blue', t('side.blue')], ['red', t('side.red')]], (v) => setV((z) => opt(z, 'side', v)))}
      <button class="mini del" title=${t('ed.delete')} onClick=${() => setG((c) => { c.event.splice(i, 1); if (!c.event.length) delete c.event; })}>✕</button>
      ${nbr('ed.geo_ev_at', ev.at_h ?? null, (v) => setV((z) => opt(z, 'at_h', v == null ? null : Math.max(0, v))), 0.5)}
      ${sel('ed.geo_ev_gauge', ev.gauge ? gnorm(ev.gauge) : '', [['', '—'], ...gauges.map(([k, l]) => [k, t(l)])], (v) => setV((z) => { if (v) { z.gauge = v; if (z.below == null && z.above == null) z.below = 40; } else { delete z.gauge; delete z.below; delete z.above; } }))}
      ${ev.gauge ? html`${sel('ed.geo_ev_when', mode, [['below', t('ed.geo_ev_below')], ['above', t('ed.geo_ev_above')]], (v) => setV((z) => { const x = z.below ?? z.above ?? 40; delete z.below; delete z.above; z[v || 'below'] = x; }))}
        ${nbr('ed.geo_ev_value', ev.below ?? ev.above ?? null, (v) => setV((z) => { z[mode] = Math.max(0, Math.min(100, v ?? 0)); }))}` : null}
      ${sel('ed.geo_ev_level_at_least', String(edGeoLevel(ev.level_at_least) ?? ''), lvls, (v) => setV((z) => { if (v) z.level_at_least = Number(v); else delete z.level_at_least; }))}
      <label class="f wide"><span>${t('ed.geo_ev_message')}</span><input value=${ev.message || ''} onChange=${(e) => setV((z) => opt(z, 'message', e.target.value.trim()))} /></label>
      ${gauges.map(([k, l]) => nbr(`ed.geo_ev_change_${k}`, (ev.change || {})[k] ?? (ev.change || {})[{ legitimite: 'légitimité', cohesion: 'cohésion' }[k]] ?? null, (v) => setV((z) => { const c2 = (z.change ||= {}); for (const q of Object.keys(c2)) if (gnorm(q) === k) delete c2[q]; if (v != null && !Number.isNaN(v) && v !== 0) c2[k] = v; if (!Object.keys(c2).length) delete z.change; })))}
      ${sel('ed.geo_ev_set_level', String(edGeoLevel(ev.set_level) ?? ''), lvls, (v) => setV((z) => { if (v) z.set_level = Number(v); else delete z.set_level; }))}
      <label class="f" title=${t('ed.geo_iso_hint')}><span>${t('ed.geo_ev_join')}</span><input value=${ev.join || ''} onChange=${(e) => setV((z) => opt(z, 'join', e.target.value.trim().toUpperCase()))} /></label>
      <label class="f wide"><span>${t('ed.geo_ev_reinforce')}</span><input value=${(ev.reinforce || []).join(', ')} onChange=${(e) => setV((z) => { const l = e.target.value.split(',').map((q) => q.trim()).filter(Boolean); if (l.length) z.reinforce = l; else delete z.reinforce; })} /></label>
      ${sel('ed.ev_end', ev.end ? ({ bleu: 'blue', rouge: 'red', nul: 'draw' })[ev.end] || ev.end : '', [['', t('ed.ev_end_none')], ['blue', t('ed.ev_end_blue')], ['red', t('ed.ev_end_red')], ['draw', t('ed.ev_end_draw')]], (v) => setV((z) => opt(z, 'end', v)))}
    </div>`;
  });
  return html`${head}
    <div class="grid">
      ${nbr('ed.geo_delay', g.delay_h ?? null, (v) => setG((c) => opt(c, 'delay_h', v == null ? null : Math.max(0, v))), 0.5)}
      ${nbr('ed.geo_legit_min', g.legitimacy_min ?? null, (v) => setG((c) => opt(c, 'legitimacy_min', v == null ? null : Math.max(0, Math.min(100, v)))))}
    </div>
    ${sideRow(0)}${sideRow(1)}
    <div class="grid">
      ${['south', 'west', 'north', 'east'].map((k) => nbr(`ed.geo_box_${k}`, bx[k] ?? null, (v) => setBox(k, v), 0.5))}
    </div>
    <p class="hint edg-hint">${t('ed.geo_box_hint')}</p>
    <div class="lab sect">${t('ed.geo_events')}<button class="mini" onClick=${() => setG((c) => { const l = (c.event ||= []); l.push({ name: `${t('ed.ev_new')} ${l.length + 1}`, at_h: 1 }); })}>${t('ed.add')}</button></div>
    <p class="hint edg-hint">${t('ed.geo_events_hint')}</p>
    ${evs.length ? evs : html`<div class="empty">${t('ed.no_event')}</div>`}`;
}

/** Registry 26.41 (fourth step): the rest of [space] as fields: reference point of the passes,
 *  and for each side its rule for space weapons and the satellite systems added or removed. */
function edSpaceMore(d, change, sel, nbr) {
  const sp = d.space || {};
  const setSp = (f) => change((x) => { f((x.space ||= {})); });
  const area = sp.area || [null, null];
  const setArea = (k, v) => setSp((c) => { const a = c.area ? [...c.area] : [null, null]; a[k] = v; if (a[0] == null && a[1] == null) delete c.area; else c.area = [a[0] ?? 0, a[1] ?? 0]; });
  const list = (v) => v.split(/[\s,;]+/).map((z) => z.trim()).filter(Boolean);
  const row = (sd) => {
    const key = sd ? 'red' : 'blue';
    const roeKey = Object.keys(sp.roe || {}).find((k) => sideOf(k) === sd);
    const roe = roeKey ? sp.roe[roeKey] : '';
    const ss = (sp.side || []).find((y) => sideOf(y.side) === sd) || {};
    const setS = (f) => setSp((c) => { const l = (c.side ||= []); let j = l.findIndex((z) => sideOf(z.side) === sd); if (j < 0) { l.push({ side: key }); j = l.length - 1; } f(l[j]); if (!(l[j].add || []).length && !(l[j].remove || []).length) l.splice(j, 1); if (!l.length) delete c.side; });
    return html`<div class="grid edgroup">
      <span class="f"><span>${t('ed.side')}</span><b>${t(sd ? 'side.red' : 'side.blue')}</b></span>
      ${sel('ed.space_roe', roe === 'réversibles' || roe === 'reversible' ? 'reversibles' : roe === 'forbidden' ? 'interdites' : roe === 'all' ? 'tout' : roe, [['', t('ed.doc_default')], ['interdites', t('cs.roe0')], ['reversibles', t('cs.roe1')], ['tout', t('cs.roe2')]], (v) => setSp((c) => { const r = (c.roe ||= {}); for (const k of Object.keys(r)) if (sideOf(k) === sd) delete r[k]; if (v) r[key] = v; if (!Object.keys(r).length) delete c.roe; }))}
      <label class="f wide" title=${t('ed.space_sys_hint')}><span>${t('ed.space_add')}</span><input value=${(ss.add || []).join(', ')} onChange=${(e) => setS((z) => { const l = list(e.target.value); if (l.length) z.add = l; else delete z.add; })} /></label>
      <label class="f wide" title=${t('ed.space_sys_hint')}><span>${t('ed.space_remove')}</span><input value=${(ss.remove || []).join(', ')} onChange=${(e) => setS((z) => { const l = list(e.target.value); if (l.length) z.remove = l; else delete z.remove; })} /></label>
    </div>`;
  };
  return html`<div class="grid">
      ${nbr('ed.space_area_lat', area[0], (v) => setArea(0, v), 0.1)}
      ${nbr('ed.space_area_lon', area[1], (v) => setArea(1, v), 0.1)}
    </div>
    <p class="hint edg-hint">${t('ed.space_area_hint')}</p>
    ${row(0)}${row(1)}`;
}

/** Registry 26.41 (last step): scenario events ([[event]], requirement F-132) as forms: a
 *  trigger and conditions (time, units lost, side losses, zone entered, objective), then the
 *  actions (message, missions cancelled or activated, reinforcements, rules of engagement, end). */
const ED_EV_KINDS = ['time', 'units_lost', 'side_losses', 'zone_entered', 'objective'];
const ED_EV_KIND_OF = { heure: 'time', unit_lost: 'units_lost', unites_perdues: 'units_lost', 'unités_perdues': 'units_lost', unite_perdue: 'units_lost', pertes: 'side_losses', zone: 'zone_entered', objectif: 'objective' };
function edEvents(d, change, ctx) {
  const { sel, nbr, txt, zoneBtns, head, open } = ctx;
  const list = d.event || [];
  const sides = [['blue', t('side.blue')], ['red', t('side.red')]];
  const names = [...new Set([...(d.unit || []).map((u) => u.name), ...(d.formation || []).map((f) => f.name), ...unitLabels(d, null)])];
  const missions = (d.mission || []).map((m) => m.name);
  const checks = (all, cur, set) => html`<span class="row wrap">${[...new Set([...all, ...(cur || [])])].map((n) => html`<label class="ck"><input type="checkbox" checked=${(cur || []).includes(n)} onChange=${(e) => set((l) => { const s2 = new Set(l || []); if (e.target.checked) s2.add(n); else s2.delete(n); return [...s2]; })} />${all.includes(n) ? n : `${n} ?`}</label>`)}</span>`;
  const setE = (i, f) => change((x) => { f(x.event[i]); });
  const cond = (i, k, c) => {
    const kind = ED_EV_KIND_OF[c.type] || c.type || 'time';
    const setC = (f) => setE(i, (ev) => { f(k < 0 ? ev.trigger : ev.condition[k]); });
    const opt = (o, key, v) => { if (v == null || v === '' || Number.isNaN(v)) delete o[key]; else o[key] = v; };
    const doms = (c.domains || []);
    const domRow = html`<span class="f wide"><span>${t('ed.ev_domains')}</span><span class="row">${DOMS.map((x) => html`<label class="ck"><input type="checkbox" checked=${doms.includes(x)} onChange=${(e) => setC((o) => { const l = new Set(o.domains || []); if (e.target.checked) l.add(x); else l.delete(x); o.domains = DOMS.filter((z) => l.has(z)); if (!o.domains.length) delete o.domains; })} />${t(`ed.dom_${x}`)}</label>`)}</span></span>`;
    return html`<div class="grid edgroup">
      ${sel(k < 0 ? 'ed.ev_trigger' : 'ed.ev_condition', kind, ED_EV_KINDS.map((x) => [x, t(`ed.ev_k_${x}`)]), (v) => setC((o) => { for (const key of Object.keys(o)) delete o[key]; o.type = v || 'time'; if (v === 'time') o.after_min = 60; if (v === 'side_losses' || v === 'zone_entered') o.side = 'blue'; }))}
      ${k >= 0 ? html`<button class="mini del" title=${t('ed.delete')} onClick=${() => setE(i, (ev) => { ev.condition.splice(k, 1); if (!ev.condition.length) delete ev.condition; })}>✕</button>` : null}
      ${kind === 'time' ? html`${c.at ? txt('ed.ev_at', c.at, (v) => setC((o) => { if (v) o.at = v; else { delete o.at; o.after_min = 0; } })) : nbr('ed.ev_after', c.after_min ?? null, (v) => setC((o) => { o.after_min = Math.max(0, v || 0); }))}` : null}
      ${kind === 'units_lost' ? html`${nbr('ed.ev_count', c.count ?? null, (v) => setC((o) => opt(o, 'count', v == null ? null : Math.max(1, Math.round(v)))))}
        <span class="f wide"><span>${t('ed.ev_units')}</span>${checks(names, c.units, (fn) => setC((o) => { o.units = fn(o.units); }))}</span>` : null}
      ${kind === 'side_losses' || kind === 'zone_entered' ? html`${sel('ed.side', sideOf(c.side) ? 'red' : 'blue', sides, (v) => setC((o) => { o.side = v; }))}
        ${nbr('ed.ev_count', c.count ?? null, (v) => setC((o) => opt(o, 'count', v == null ? null : Math.max(1, Math.round(v)))))}
        ${kind === 'zone_entered' ? zoneBtns(`evz:${i}_${k}:zone`, c.zone) : null}
        ${domRow}` : null}
      ${kind === 'objective' ? html`${sel('ed.ev_objective', c.objective || '', [['', '—'], ...[...new Set((d.objective || []).map((o) => o.name))].map((n) => [n, n])], (v) => setC((o) => opt(o, 'objective', v)))}
        ${sel('ed.ev_obj_side', c.side ? (sideOf(c.side) ? 'red' : 'blue') : '', [['', t('ed.ev_any_side')], ...sides], (v) => setC((o) => opt(o, 'side', v)))}
        ${sel('ed.ev_outcome', ({ atteint: 'achieved', reussi: 'achieved', 'réussi': 'achieved', echoue: 'failed', 'échoué': 'failed' })[c.outcome] || (c.outcome === 'achieved' || c.outcome === 'failed' ? c.outcome : ''), [['', t('ed.ev_decided')], ['achieved', t('ed.ev_achieved')], ['failed', t('ed.ev_failed')]], (v) => setC((o) => opt(o, 'outcome', v)))}` : null}
    </div>`;
  };
  const rows = list.map((ev, i) => {
    const key = `event:${i}`;
    const tr = ev.trigger || { type: 'time', after_min: 60 };
    const kind = ED_EV_KIND_OF[tr.type] || tr.type;
    const msg = ev.message || {};
    const setMsg = (lang, v) => setE(i, (e2) => { const m = (e2.message ||= {}); if (v) m[lang] = v; else delete m[lang]; if (!m.fr && !m.en) delete e2.message; });
    return html`${head(key, ev.name, `${t(`ed.ev_k_${kind}`)}${kind === 'time' && tr.after_min != null ? ` T+${fmtNum(tr.after_min, 0)} min` : ''}`, () => change((x) => { x.event.splice(i, 1); if (!x.event.length) delete x.event; }))}
      ${open === key ? html`<div class="body">
        <div class="grid">${txt('ed.name', ev.name, (v) => setE(i, (e2) => { e2.name = v; }))}</div>
        ${cond(i, -1, tr)}
        ${(ev.condition || []).map((c, k) => cond(i, k, c))}
        <div class="tools"><button onClick=${() => setE(i, (e2) => { (e2.condition ||= []).push({ type: 'time', after_min: 60 }); })}>${t('ed.ev_add_cond')}</button></div>
        <div class="lab sect">${t('ed.ev_actions')}</div>
        <div class="grid">
          <label class="f wide"><span>${t('ed.ev_msg_fr')}</span><input value=${msg.fr || ''} onChange=${(e) => setMsg('fr', e.target.value.trim())} /></label>
          <label class="f wide"><span>${t('ed.ev_msg_en')}</span><input value=${msg.en || ''} onChange=${(e) => setMsg('en', e.target.value.trim())} /></label>
          <span class="f wide"><span>${t('ed.ev_activate')}</span>${missions.length || (ev.activate || []).length ? checks(missions, ev.activate, (fn) => setE(i, (e2) => { e2.activate = fn(e2.activate); if (!e2.activate.length) delete e2.activate; })) : html`<small>${t('ed.no_mission')}</small>`}</span>
          <span class="f wide"><span>${t('ed.ev_cancel')}</span>${missions.length || (ev.cancel || []).length ? checks(missions, ev.cancel, (fn) => setE(i, (e2) => { e2.cancel = fn(e2.cancel); if (!e2.cancel.length) delete e2.cancel; })) : html`<small>${t('ed.no_mission')}</small>`}</span>
          <span class="f wide"><span>${t('ed.ev_reinforce')}</span>${checks((d.unit || []).map((u) => u.name).concat((d.formation || []).map((f) => f.name)), ev.reinforce, (fn) => setE(i, (e2) => { e2.reinforce = fn(e2.reinforce); if (!e2.reinforce.length) delete e2.reinforce; }))}</span>
          ${sel('ed.ev_roe_side', ev.roe ? (sideOf(ev.roe.side) ? 'red' : 'blue') : '', [['', t('ed.ev_roe_none')], ...sides], (v) => setE(i, (e2) => { if (v) e2.roe = { side: v, level: (e2.roe && e2.roe.level) || 'libres' }; else delete e2.roe; }))}
          ${ev.roe ? sel('ed.ev_roe_level', ev.roe.level, [['libres', t('ed.ev_roe_free')], ['restreintes', t('ed.ev_roe_tight')], ['tenues', t('ed.ev_roe_hold')]], (v) => setE(i, (e2) => { e2.roe.level = v || 'libres'; })) : null}
          ${sel('ed.ev_end', ev.end ? ({ bleu: 'blue', rouge: 'red', nul: 'draw' })[ev.end] || ev.end : '', [['', t('ed.ev_end_none')], ['blue', t('ed.ev_end_blue')], ['red', t('ed.ev_end_red')], ['draw', t('ed.ev_end_draw')]], (v) => setE(i, (e2) => { if (v) e2.end = v; else delete e2.end; }))}
        </div>
        <p class="note">${t('ed.ev_note')}</p>
      </div>` : null}`;
  });
  return html`<div class="lab sect">${t('ed.events')}<button class="mini" onClick=${() => change((x) => { const l = (x.event ||= []); let n = l.length + 1; while (l.some((e2) => e2.name === `${t('ed.ev_new')} ${n}`)) n += 1; l.push({ name: `${t('ed.ev_new')} ${n}`, trigger: { type: 'time', after_min: 60 } }); })}>${t('ed.add')}</button></div>
    ${rows.length ? rows : html`<div class="empty">${t('ed.no_event')}</div>`}`;
}

/** Point 27.48: waypoints of an air mission's flight plan ([[mission.waypoints]]), drawn on the
 *  map as a line, then each given its kind, altitude and speed (empty: the engine's). */
const ED_WP_KINDS = ['transit', 'ip', 'station', 'egress'];
/** Lot P42: the axis of an electronic support (`axis`, two [lat, lon] points, 10 km at least),
 *  drawn on the map as a line (its first and last points are kept); it replaces the zone. */
function edAxis(m, i, change, pick) {
  const a = m.axis || [];
  const ok = a.length === 2;
  const km = ok ? distKm(a[0][0], a[0][1], a[1][0], a[1][1]) : 0;
  return html`<span class="f pos wide" title=${t('ed.ews_axis_tip')}><span>${t('ed.ews_axis')}</span>
    <button onClick=${() => pick(`mission:${i}:axis`, 'line')}>${t('ed.ews_axis_draw')}</button>
    <small class=${ok && km < 10 ? 'warn' : ''}>${ok ? `${fmtNum(a[0][0], 3)}° ${fmtNum(a[0][1], 3)}° → ${fmtNum(a[1][0], 3)}° ${fmtNum(a[1][1], 3)}° · ${fmtNum(km, 1)} km` : a.length ? t('ed.ews_axis_bad', a.length) : t('ed.none')}</small>
    ${a.length ? html`<button class="mini del" title=${t('ed.clear_pos')} onClick=${() => change((x) => { delete x.mission[i].axis; })}>✕</button>` : null}</span>`;
}

/** Lot P42: stand-off release of a strike (`standoff`, `release_distance_km`, `release_policy`,
 *  `munition_transit_min`): the fields show when the box is ticked; unticking takes all off. */
const ED_STANDOFF_KEYS = ['standoff', 'release_distance_km', 'release_policy', 'munition_transit_min'];
const ED_STANDING = ['patrouille-aerienne', 'guet-aerien', 'ravitailleur'];
function edStandoff(m, i, change, nbrTip, sel) {
  const on = m.standoff === true;
  const set = (k, v) => change((x) => { if (v == null || v === '') delete x.mission[i][k]; else x.mission[i][k] = v; });
  const pol = m.release_policy || '';
  return html`<label class="ck wide" title=${t('ed.standoff_tip')}><input type="checkbox" checked=${on} onChange=${(e) => change((x) => {
      const y = x.mission[i];
      if (e.target.checked) y.standoff = true; else for (const k of ED_STANDOFF_KEYS) delete y[k];
    })} /> ${t('ed.standoff')}</label>
    ${on ? html`${nbrTip('ed.release_km', 'ed.release_km_tip', m.release_distance_km, (v) => set('release_distance_km', v != null && v > 0 ? v : null), { step: 5, min: 0, ph: 'ed.required' })}
      ${nbrTip('ed.munition_transit', 'ed.munition_transit_tip', m.munition_transit_min, (v) => set('munition_transit_min', v != null && v > 0 ? Math.min(600, v) : null), { step: 1, min: 0, max: 600, ph: 'ed.zero' })}
      ${sel('ed.release_policy', pol, [['', t('ed.release_strict_default')], ['strict', t('ed.release_strict')], ...(pol && pol !== 'strict' ? [[pol, `${pol} ?`]] : [])], (v) => set('release_policy', v))}` : null}`;
}

function edWaypoints(m, i, change, pick) {
  const wps = m.waypoints || [];
  const setW = (k, f, v) => change((x) => { const w = x.mission[i].waypoints[k]; if (v == null || v === '' || (f === 'kind' && v === 'transit')) delete w[f]; else w[f] = v; });
  const num = (v) => (v === '' || Number.isNaN(Number(v)) ? null : Number(v));
  return html`<div class="lab sect wide">${t('ed.waypoints')}</div>
    <span class="f pos wide"><span>${t('ed.waypoints_line')}</span><span class="row"><button onClick=${() => pick(`mission:${i}:wps`, 'line')}>${t('ed.pick')}</button>
      ${wps.length ? html`<button onClick=${() => change((x) => { delete x.mission[i].waypoints; })}>${t('ed.clear_pos')}</button>` : null}</span>
      <small>${wps.length ? t('ed.wx_points', wps.length) : t('ed.waypoints_none')}</small></span>
    ${wps.map((w, k) => html`<span class="f wide"><span>${k + 1}. ${fmtNum(w.lat, 3)}° ${fmtNum(w.lon, 3)}°</span><span class="row">
      <select value=${w.kind || 'transit'} onChange=${(e) => setW(k, 'kind', e.target.value)}>${ED_WP_KINDS.map((x) => html`<option value=${x}>${t(`ed.wp_${x}`)}</option>`)}</select>
      <input type="number" step="100" placeholder=${t('ed.wp_alt')} title=${t('ed.wp_alt')} value=${w.alt_m ?? ''} onChange=${(e) => setW(k, 'alt_m', num(e.target.value))} />
      <input type="number" step="10" placeholder=${t('ed.wp_speed')} title=${t('ed.wp_speed')} value=${w.speed_kt ?? ''} onChange=${(e) => setW(k, 'speed_kt', num(e.target.value))} />
      <button class="del" title=${t('ed.delete')} onClick=${() => change((x) => { x.mission[i].waypoints.splice(k, 1); if (!x.mission[i].waypoints.length) delete x.mission[i].waypoints; })}>✕</button></span></span>`)}
    ${wps.length ? html`<p class="note wide">${t('ed.waypoints_note')}</p>` : null}`;
}

/** Requirement F-30: keys of the naval missions in the editor: mines and spacing of a minelaying
 *  mission; sweeping, or a channel instead of a zone, for a mine clearance; ends, itinerary,
 *  speed, loss threshold and escorts (among its units) of a convoy. */
function edNaval(m, i, change, nbr, posBtn, pick) {
  const setK = (k, v) => change((x) => { if (v == null || v === '' || v === false) delete x.mission[i][k]; else x.mission[i][k] = v; });
  if (m.kind === 'minage') return html`${nbr('nav.count', m.count ?? null, (v) => setK('count', v > 0 ? Math.round(v) : null), 1)}
    ${nbr('nav.spacing', m.spacing_m ?? null, (v) => setK('spacing_m', v > 0 ? v : null), 50)}`;
  if (m.kind === 'deminage') {
    const ch = m.channel || [];
    return html`<label class="ck" title=${t('nav.sweep_hint')}><input type="checkbox" checked=${!!m.sweep} onChange=${(e) => setK('sweep', e.target.checked)} /> ${t('nav.sweep')}</label>
      <span class="f pos wide"><span>${t('nav.channel')}</span><span class="row"><button onClick=${() => pick(`mission:${i}:channel`, 'line')}>${t('ed.pick')}</button>
        ${ch.length ? html`<button onClick=${() => change((x) => { delete x.mission[i].channel; delete x.mission[i].channel_width_m; })}>${t('ed.clear_pos')}</button>` : null}</span>
        <small>${ch.length ? t('ed.wx_points', ch.length) : t('nav.channel_none')}</small></span>
      ${ch.length ? nbr('nav.channel_width', m.channel_width_m ?? null, (v) => setK('channel_width_m', v > 0 ? v : null), 100) : null}`;
  }
  if (m.kind !== 'convoi') return null;
  const rt = m.route || [];
  return html`${posBtn(`mission:${i}:start`, m.start ? m.start.lat : null, m.start ? m.start.lon : null, 'point', 'nav.start')}
    ${posBtn(`mission:${i}:destination`, m.destination ? m.destination.lat : null, m.destination ? m.destination.lon : null, 'point', 'nav.destination')}
    <span class="f pos wide"><span>${t('nav.route')}</span><span class="row"><button onClick=${() => pick(`mission:${i}:route`, 'line')}>${t('ed.pick')}</button>
      ${rt.length ? html`<button onClick=${() => change((x) => { delete x.mission[i].route; })}>${t('ed.clear_pos')}</button>` : null}</span>
      <small>${rt.length ? t('ed.wx_points', rt.length) : t('nav.route_none')}</small></span>
    ${nbr('nav.speed', m.speed_kt ?? null, (v) => setK('speed_kt', v > 0 ? v : null), 1)}
    ${nbr('nav.loss', m.loss_pct ?? null, (v) => setK('loss_pct', v != null && v >= 0 ? Math.min(100, Math.round(v)) : null), 5)}
    <span class="f wide"><span>${t('nav.escorts')}</span><span class="row wrap">${(m.units || []).map((n) => html`<label class="ck"><input type="checkbox" checked=${(m.escorts || []).includes(n)} onChange=${(e) => change((x) => { const l = new Set(x.mission[i].escorts || []); if (e.target.checked) l.add(n); else l.delete(n); if (l.size) x.mission[i].escorts = [...l]; else delete x.mission[i].escorts; })} />${n}</label>`)}</span></span>`;
}

/** Requirement F-31: keys of the ground missions in the editor: a screen's line (two points),
 *  fallback point, depth and ratio; the mission a fire support supports. */
function edLand(m, i, change, nbr, posBtn, pick, sel, others, fallbackBtns) {
  const setK = (k, v) => change((x) => { if (v == null || v === '') delete x.mission[i][k]; else x.mission[i][k] = v; });
  if (m.kind === 'soutien') return html`${sel('land.supported', m.supported || '', [['', '—'], ...others], (v) => setK('supported', v || null))}
    <span class="hint wide">${t('land.how_support')}</span>`;
  const ln = m.line || [];
  return html`<span class="f pos wide"><span>${t('land.line')}</span><span class="row"><button onClick=${() => pick(`mission:${i}:line`, 'line')}>${t('ed.pick')}</button>
      ${ln.length ? html`<button onClick=${() => change((x) => { delete x.mission[i].line; })}>${t('ed.clear_pos')}</button>` : null}</span>
      <small>${ln.length ? t('ed.wx_points', ln.length) : t('land.line_none')}</small></span>
    ${fallbackBtns(i, m.fallback)}
    ${nbr('land.depth', m.depth_m ?? null, (v) => setK('depth_m', v != null && v >= 0 ? v : null), 500)}
    ${nbr('land.ratio', m.ratio ?? null, (v) => setK('ratio', v > 0 ? v : null), 0.5)}`;
}

const ED_TABS = [['general', 'ed.tab_general'], ['forces', 'ed.tab_forces'], ['map', 'ed.tab_map'], ['objectives', 'ed.tab_objectives'], ['missions', 'ed.tab_missions'], ['timeline', 'ed.tab_timeline'], ['command', 'ed.tab_command'], ['file', 'ed.tab_file']];
const OBJ_KINDS = ['tenir', 'prendre', 'interdire', 'detruire', 'proteger', 'durer', 'neutraliser'];
const MIS_KINDS = ['patrouille-aerienne', 'balayage', 'frappe', 'escorte', 'suppression', 'guet-aerien', 'ravitailleur', 'soutien-electronique', 'patrouille-navale', 'anti-sous-marine', 'minage', 'deminage', 'convoi', 'attaque', 'defense', 'freinage', 'couverture', 'soutien', 'reconnaissance', 'ravitaillement'];
// Requirement F-31: ground missions without a zone (a screen holds a line, a support follows a mission).
const MIS_LAND = ['couverture', 'soutien'];
const MIS_AIR = ['patrouille-aerienne', 'balayage', 'frappe', 'escorte', 'suppression', 'guet-aerien', 'ravitailleur', 'soutien-electronique'];
// Point 26.12: missions flying a racetrack that can be kept continuously (key `continuous`).
const MIS_STANDING = ['patrouille-aerienne', 'guet-aerien', 'ravitailleur', 'soutien-electronique'];
// Point 26.12: air logistics keys of a mission ([[mission]]) and of a side ([[air_logistics]]).
const ED_AL_MISSION = [['auto_loadout', 'al.loadout'], ['continuous', 'al.relief'], ['relief_pool', 'al.relief_pool'], ['refuel', 'al.aar']];
const ED_AL_SIDE = [['loadout', 'al.loadout', true], ['relief', 'al.relief', false], ['aar', 'al.aar', true], ['relief_pool', 'al.relief_pool', false]];
const triVal = (v) => (v === true ? 'true' : v === false ? 'false' : '');
const triSet = (o, k, v) => { if (v === 'true') o[k] = true; else if (v === 'false') o[k] = false; else delete o[k]; };

/** Point 26.12: air logistics keys of a mission in the editor (inherit / on / off) and the
 *  published configuration it imposes (its key, among those of its aircraft's platforms). */
function EdAirLog({ d, m, i, change }) {
  const [choices, setChoices] = useState([]);
  const labels = new Set(m.units || []);
  // Point 26.15: the mission's units with their platform and nation (none: chosen by the side).
  const crews = (d.unit || []).filter((u) => u.platform && sideOf(u.side) === sideOf(m.side) && (u.count > 1 ? Array.from({ length: u.count }, (_, k) => `${u.name} ${k + 1}`) : [u.name]).some((n) => labels.has(n)));
  const pfs = [...new Set(crews.map((u) => u.platform))];
  const pkey = pfs.join('|');
  useEffect(() => {
    let gone = false;
    Promise.all(pfs.map((p) => invoke('editor_loadouts', { platform: p }).catch(() => []))).then((ls) => {
      if (gone) return;
      const seen = new Map();
      ls.forEach((list, k) => { for (const l of list) { const c = seen.get(l.key) || { name: l.name, by: [] }; c.by.push([pfs[k], l.nations || []]); seen.set(l.key, c); } });
      setChoices([...seen].map(([key, c]) => [key, c.name, c.by]));
    });
    return () => { gone = true; };
  }, [pkey]);
  // Point 26.16: a unit without a nation gets one at load (the one weighing most on its side
  // among its platform's, lot P16.8); the engine computes it (read-only command), asked again
  // when the mission's crews change.
  const [nats, setNats] = useState({});
  const need = crews.filter((u) => !u.nation).map((u) => `${u.name}|${u.platform}|${u.side}`).join(',');
  useEffect(() => {
    if (!need) { setNats({}); return undefined; }
    let gone = false;
    const h = setTimeout(() => invoke('editor_unit_nations', { data: d }).then((n) => { if (!gone) setNats(n || {}); }).catch(() => {}), 400);
    return () => { gone = true; clearTimeout(h); };
  }, [need]);
  const natOf = (u) => u.nation || nats[u.name];
  // Same rule as the loader (lot P16.8, point 7.4): a configuration limited to some nations is
  // barred to a unit of another nation (its own, or the one computed at load); a unit whose
  // nation is still unknown only gets the configuration marked with its nations.
  const natState = (by) => {
    const lim = new Map(by);
    const users = crews.filter((u) => lim.has(u.platform));
    const nats2 = [...new Set(by.flatMap(([, n]) => n))];
    const barred = (u) => (lim.get(u.platform) || []).length > 0 && natOf(u) && !lim.get(u.platform).includes(natOf(u));
    const n = users.filter(barred).length;
    return { all: users.length > 0 && n === users.length, some: n > 0 && n < users.length, tag: nats2.length && users.some((u) => !natOf(u)) ? nats2.join(', ') : '' };
  };
  const standing = MIS_STANDING.includes(edMisKind(m.kind));
  const tri = (k, l) => html`<label class="f" title=${t(`${l}_hint`)}><span>${t(l)}</span><select value=${triVal(m[k])} onChange=${(e) => change((x) => triSet(x.mission[i], k, e.target.value))}>
    <option value="">${t('al.inherit')}</option><option value="true">${t('tac.on')}</option><option value="false">${t('tac.off')}</option></select></label>`;
  const known = choices.some(([k]) => k === m.loadout);
  return html`<div class="lab sect wide">${t('al.title')}</div>
    ${ED_AL_MISSION.filter(([k]) => (k !== 'continuous' && k !== 'relief_pool') || standing || m[k] != null).map(([k, l]) => tri(k, l))}
    <label class="f" title=${t('al.imposed_hint')}><span>${t('al.imposed')}</span><select value=${m.loadout || ''} onChange=${(e) => change((x) => { if (e.target.value) x.mission[i].loadout = e.target.value; else delete x.mission[i].loadout; })}>
      <option value="">${t('al.free')}</option>${choices.map(([k, n, by]) => {
        const st = natState(by);
        const tags = [st.all ? t('al.barred_tag') : st.some ? t('al.barred_some_tag') : '', st.tag].filter(Boolean).join(' · ');
        return html`<option value=${k} disabled=${st.all && m.loadout !== k} title=${st.all ? t('al.barred_all') : st.some ? t('al.barred_some') : ''}>${n}${tags ? ` (${tags})` : ''}</option>`;
      })}${m.loadout && !known ? html`<option value=${m.loadout}>${m.loadout}</option>` : null}</select></label>`;
}

/** Point 26.12: air logistics of the two sides ([[air_logistics]]), in the Command tab. */
function edSideAirLog(d, change) {
  const of = (side) => (d.air_logistics || []).find((a) => sideOf(a.side) === side) || {};
  const set = (side, k, v) => change((x) => {
    x.air_logistics ||= [];
    let a = x.air_logistics.find((y) => sideOf(y.side) === side);
    if (!a) { a = { side: side ? 'red' : 'blue' }; x.air_logistics.push(a); }
    triSet(a, k, v);
    x.air_logistics = x.air_logistics.filter((y) => ED_AL_SIDE.some(([kk]) => y[kk] != null));
    if (!x.air_logistics.length) delete x.air_logistics;
  });
  return html`<div class="lab sect">${t('al.title')}</div><p class="note">${t('al.note_editor')}</p>
    ${[0, 1].map((side) => html`<div class="grid"><span class="f"><span>${t(side ? 'side.red' : 'side.blue')}</span></span>
      ${ED_AL_SIDE.map(([k, l, def]) => html`<label class="f" title=${t(`${l}_hint`)}><span>${t(l)}</span><select value=${triVal(of(side)[k])} onChange=${(e) => set(side, k, e.target.value)}>
        <option value="">${t(def ? 'tac.default_on' : 'al.default_off')}</option><option value="true">${t('tac.on')}</option><option value="false">${t('tac.off')}</option></select></label>`)}</div>`)}`;
}
const DOMS = ['air', 'surface', 'sous-marin', 'terre'];
const r4 = (x) => Math.round(x * 1e4) / 1e4;
const sideOf = (s) => (s === 'red' || s === 'rouge' ? 1 : 0);

/** Labels of the units of a side as the scenario names them ("Sokol 1"… when count > 1). */
function unitLabels(d, side) {
  const out = [];
  for (const u of d.unit || []) {
    if (side != null && sideOf(u.side) !== side) continue;
    const n = u.count || 1;
    if (n > 1) for (let k = 1; k <= n; k++) out.push(`${u.name} ${k}`); else out.push(u.name);
  }
  return out;
}

/** What the editor shows on the map (sent to the map window). */
// Weather presets (WX_FRONT_PRESETS, WX_ZONE_PRESETS, applyWxPreset): edwizard.js, shared with STORM Editor (lot P18.4).

/** Weather fronts and zones of the editor (lot P15.3b): drawn on the map, preset, touched up. */
function weatherFields(d, ctx) {
  const { change, nbr, sel, txt, pick, head, open, setOpen } = ctx;
  const w = d.weather || {};
  const kinds = ['cold', 'warm', 'occluded', 'stationary'];
  const setZ = (arr, i, fn) => change((x) => { fn(x.weather[arr][i]); });
  // Registry 26.41: every step of the zone or front (`at_min` after the start), not only the first.
  const setCj = (arr, i, k, v, j = 0) => change((x) => { const z = x.weather[arr][i]; z.step = z.step && z.step.length ? z.step : [{ at_min: 0 }]; z.step[j][k] = v; });
  const steps = (arr, i, z) => {
    const list = z.step && z.step.length ? z.step : [{ at_min: 0 }];
    const setS = (fn) => change((x) => { const q = x.weather[arr][i]; q.step = q.step && q.step.length ? q.step : [{ at_min: 0 }]; fn(q.step); });
    return html`${list.map((_, j) => html`${j ? html`<div class="lab sect wide">${t('ed.wx_step', j + 1)}
        <button class="mini del" title=${t('ed.delete')} onClick=${() => setS((l) => { l.splice(j, 1); })}>✕</button></div>
      ${nbr('ed.wx_step_at', list[j].at_min, (v) => setS((l) => { l[j].at_min = Math.max(1, Math.round(v || 1)); l.sort((a, b) => (a.at_min || 0) - (b.at_min || 0)); }))}` : null}
      ${conds(arr, i, z, j)}`)}
      <span class="f wide"><button onClick=${() => setS((l) => { const last = l[l.length - 1]; l.push({ ...last, at_min: (last.at_min || 0) + 60 }); })}>${t('ed.wx_step_add')}</button><small>${t('ed.wx_step_hint')}</small></span>`;
  };
  const conds = (arr, i, z, j = 0) => {
    const c = (z.step && z.step[j]) || {};
    const setC = (a, b, k, v) => setCj(a, b, k, v, j);
    return html`
      ${sel('ed.precip', c.precip || '', [['', t('ed.precip_none')], ['rain', t('ed.precip_rain')], ['snow', t('ed.precip_snow')]], (v) => setC(arr, i, 'precip', v || 'none'))}
      ${nbr('ed.wx_rate', c.precip_mm_h, (v) => setC(arr, i, 'precip_mm_h', v), 0.5)}
      ${nbr('ed.visibility', c.visibility_km, (v) => setC(arr, i, 'visibility_km', v), 0.1)}
      ${nbr('ed.cloud', c.cloud_cover != null ? Math.round(c.cloud_cover * 8) : null, (v) => setC(arr, i, 'cloud_cover', v == null ? null : Math.min(8, Math.max(0, v)) / 8))}
      ${nbr('ed.cloud_base', c.cloud_base_m, (v) => setC(arr, i, 'cloud_base_m', v), 100)}
      ${nbr('ed.cloud_top', c.cloud_top_m, (v) => setC(arr, i, 'cloud_top_m', v), 100)}
      ${nbr('ed.wind_from', c.wind_from, (v) => setC(arr, i, 'wind_from', v))}
      ${nbr('ed.wind_kt', c.wind_kt, (v) => setC(arr, i, 'wind_kt', v))}
      ${nbr('ed.temperature', c.temperature_c, (v) => setC(arr, i, 'temperature_c', v))}`;
  };
  const shape = (arr, i, z) => html`
    ${nbr('ed.wx_drift_to', z.drift_to, (v) => setZ(arr, i, (q) => {
      // Registry 26.41: direction and speed go together (the engine refuses one alone): a
      // direction without a speed gets 10 kt, a cleared direction clears the speed.
      if (v == null || Number.isNaN(v)) { delete q.drift_to; delete q.drift_kt; return; }
      q.drift_to = ((v % 360) + 360) % 360; if (q.drift_kt == null) q.drift_kt = 10;
    }))}
    ${nbr('ed.wx_drift_kt', z.drift_kt, (v) => setZ(arr, i, (q) => {
      // A speed without a direction moves east (90°); no speed (or 0) leaves the area in place.
      if (v == null || Number.isNaN(v) || v <= 0) { delete q.drift_to; delete q.drift_kt; return; }
      q.drift_kt = v; if (q.drift_to == null) q.drift_to = 90;
    }))}
    ${nbr('ed.wx_edge', z.edge_km, (v) => setZ(arr, i, (q) => { q.edge_km = v; }), 5)}
    ${nbr('ed.wx_showers', z.showers, (v) => setZ(arr, i, (q) => { q.showers = v == null ? null : Math.min(1, Math.max(0, v)); }), 0.1)}
    ${z.showers > 0 || z.cell_km != null ? nbr('ed.wx_cell', z.cell_km, (v) => setZ(arr, i, (q) => { if (v == null || v <= 0) delete q.cell_km; else q.cell_km = v; }), 5) : null}`;
  const del = (arr, i) => () => change((x) => { x.weather[arr].splice(i, 1); if (!x.weather[arr].length) delete x.weather[arr]; });
  const fronts = (w.front || []).map((z, i) => {
    const key = `front:${i}`, n = (z.line || []).length;
    return html`${head(key, z.name, `${t(`wx.front.${z.kind}`)} · ${n ? t('ed.wx_points', n) : t('ed.none')}`, del('front', i))}
      ${open === key ? html`<div class="grid">
        ${txt('ed.name', z.name, (v) => setZ('front', i, (q) => { q.name = v; }))}
        ${sel('ed.wx_kind', z.kind, kinds.map((k) => [k, t(`wx.front.${k}`)]), (v) => setZ('front', i, (q) => { q.kind = v; applyWxPreset(q, WX_FRONT_PRESETS[v]); delete q.behind_km; delete q.ahead_km; }))}
        <span class="f pos"><span>${t('ed.wx_line')}</span><button onClick=${() => pick(`weather.front:${i}:line`, 'line')}>${t('ed.pick')}</button><small>${n ? t('ed.wx_points', n) : t('ed.none')}</small></span>
        ${nbr('ed.wx_behind', z.behind_km, (v) => setZ('front', i, (q) => { q.behind_km = v; }), 10)}
        ${nbr('ed.wx_ahead', z.ahead_km, (v) => setZ('front', i, (q) => { q.ahead_km = v; }), 10)}
        ${shape('front', i, z)}
        ${steps('front', i, z)}
      </div>` : null}`;
  });
  const zones = (w.zone || []).map((z, i) => {
    const key = `wzone:${i}`, n = (z.polygon || []).length;
    return html`${head(key, z.name, n ? t('ed.wx_points', n) : t('ed.none'), del('zone', i))}
      ${open === key ? html`<div class="grid">
        ${txt('ed.name', z.name, (v) => setZ('zone', i, (q) => { q.name = v; }))}
        ${sel('ed.wx_preset', '', [['', t('ed.wx_preset_keep')], ...Object.keys(WX_ZONE_PRESETS).map((k) => [k, t(`ed.wx_zone_${k}`)])], (v) => { if (v) setZ('zone', i, (q) => applyWxPreset(q, WX_ZONE_PRESETS[v])); })}
        <span class="f pos"><span>${t('ed.wx_polygon')}</span><button onClick=${() => pick(`weather.zone:${i}:polygon`, 'polygon')}>${t('ed.pick')}</button><small>${n ? t('ed.wx_points', n) : t('ed.none')}</small></span>
        ${shape('zone', i, z)}
        ${steps('zone', i, z)}
      </div>` : null}`;
  });
  const addFront = () => change((x) => { const q = { name: t('ed.wx_new_front'), kind: 'cold', line: [] }; applyWxPreset(q, WX_FRONT_PRESETS.cold); ((x.weather ||= {}).front ||= []).push(q); setOpen(`front:${x.weather.front.length - 1}`); });
  const addZone = () => change((x) => { const q = { name: t('ed.wx_new_zone'), polygon: [] }; applyWxPreset(q, WX_ZONE_PRESETS.showers); ((x.weather ||= {}).zone ||= []).push(q); setOpen(`wzone:${x.weather.zone.length - 1}`); });
  return html`<div class="lab sect">${t('ed.wx_fronts')}<button class="mini" onClick=${addFront}>${t('ed.add')}</button></div>${fronts}
    <div class="lab sect">${t('ed.wx_zones')}<button class="mini" onClick=${addZone}>${t('ed.add')}</button></div>${zones}
    <p class="note">${t('ed.wx_note')}</p>`;
}

function editorOverlay(d, sel) {
  const f = [];
  const pt = (lon, lat, props) => f.push({ type: 'Feature', properties: props, geometry: { type: 'Point', coordinates: [lon, lat] } });
  const zone = (z, props) => {
    if (!z) return;
    // Lot ED3 bis: a polygon zone is drawn as drawn.
    if ((z.polygon || []).length >= 3) { f.push({ type: 'Feature', properties: props, geometry: { type: 'Polygon', coordinates: [[...z.polygon, z.polygon[0]].map(([la, lo]) => [lo, la])] } }); return; }
    f.push({ type: 'Feature', properties: props, geometry: { type: 'Polygon', coordinates: [ringDeg(z.lon, z.lat, z.radius_km * 1000)] } });
  };
  // Lot ED1: each point names what it is (`a`, `i`) so that the map can select it and move it,
  // and a unit or formation with a destination draws its route.
  const route = (from, to, s) => { if (to) f.push({ type: 'Feature', properties: { k: 'route', t: '', s }, geometry: { type: 'LineString', coordinates: [[from.lon, from.lat], [to[1], to[0]]] } }); };
  (d.base || []).forEach((b, i) => pt(b.lon, b.lat, { k: 'base', t: b.name, s: 2, a: 'base', i }));
  (d.unit || []).forEach((u, i) => {
    if (u.lat != null && u.lon != null) { route(u, u.goto, sideOf(u.side)); pt(u.lon, u.lat, { k: 'unit', t: u.name, s: sideOf(u.side), a: 'unit', i, on: sel && sel.has(i) ? 1 : 0 }); return; }
    // Point 27.32: an aircraft parked at its base is shown there.
    const b = u.base && (d.base || []).find((x) => x.name === u.base);
    if (b) pt(b.lon, b.lat, { k: 'unit', t: u.name, s: sideOf(u.side), a: 'unit', i, on: sel && sel.has(i) ? 1 : 0 });
  });
  (d.formation || []).forEach((x, i) => { route(x, x.goto, sideOf(x.side)); pt(x.lon, x.lat, { k: 'formation', t: x.name, s: sideOf(x.side), a: 'formation', i }); });
  for (const o of d.objective || []) zone(o.zone, { k: 'objective', t: o.name, s: sideOf(o.side) });
  // Lot ED3: routes, minefields and jamming zones drawn in the editor.
  for (const r of d.route || []) if ((r.points || []).length >= 2) f.push({ type: 'Feature', properties: { k: 'path', t: r.name, s: 3 }, geometry: { type: 'LineString', coordinates: r.points.map(([la, lo]) => [lo, la]) } });
  for (const m of d.minefield || []) if (m.lat != null && m.radius_km > 0) zone(m, { k: 'mine', t: `⚠ ${t('ed.minefield')} (${m.count || 0})`, s: sideOf(m.side) });
  // Registry 26.41: the channels through the mines, as lines.
  for (const m of d.mine_channel || []) if ((m.points || []).length >= 2) f.push({ type: 'Feature', properties: { k: 'path', t: `${t('ed.channel')} · ${fmtNum(m.width_m || 0, 0)} m`, s: sideOf(m.side) }, geometry: { type: 'LineString', coordinates: m.points.map(([la, lo]) => [lo, la]) } });
  const sp = d.space || {};
  for (const z of sp.gnss_zone || []) if (z.center) zone({ lat: z.center[0], lon: z.center[1], radius_km: z.radius_ground_km || 1 }, { k: 'jam', t: `GNSS · ${z.name}`, s: 2 });
  for (const z of sp.satcom_zone || []) if (z.center) zone({ lat: z.center[0], lon: z.center[1], radius_km: z.radius_km || 1 }, { k: 'jam', t: `SATCOM · ${z.name}`, s: 2 });
  for (const m of d.mission || []) {
    zone(m.zone, { k: 'mission', t: m.name, s: sideOf(m.side) });
    // Point 27.48: the waypoints of its flight plan.
    if ((m.axis || []).length === 2) f.push({ type: 'Feature', properties: { k: 'path', t: `${m.name} · ${t('ed.ews_axis')}`, s: sideOf(m.side) }, geometry: { type: 'LineString', coordinates: m.axis.map(([la, lo]) => [lo, la]) } });
    if ((m.waypoints || []).length >= 2) f.push({ type: 'Feature', properties: { k: 'path', t: `${m.name} · ${t('ed.waypoints')}`, s: sideOf(m.side) }, geometry: { type: 'LineString', coordinates: m.waypoints.map((w) => [w.lon, w.lat]) } });
  }
  // Weather (lot P15.3b): fronts as lines, zones as outlines, at their place at the start.
  const w = d.weather || {};
  for (const z of w.zone || []) if ((z.polygon || []).length >= 3) f.push({ type: 'Feature', properties: { k: 'weather', t: z.name, s: 3 }, geometry: { type: 'Polygon', coordinates: [[...z.polygon, z.polygon[0]].map(([la, lo]) => [lo, la])] } });
  for (const z of w.front || []) if ((z.line || []).length >= 2) f.push({ type: 'Feature', properties: { k: 'front', t: `${z.name} (${t(`wx.front.${z.kind}`)})`, s: 3 }, geometry: { type: 'LineString', coordinates: z.line.map(([la, lo]) => [lo, la]) } });
  return f;
}
function ringDeg(lon, lat, r) {
  const out = [];
  for (let k = 0; k <= 64; k++) { const p = destination(lat, lon, k * 360 / 64, r / 1000); out.push([p[1], p[0]]); }
  return out;
}

/** End of the scenario in the editor (lot 131): end time, then the optional conditions; an
 *  empty [end] is removed from the file (the safety limit of the Options applies). */
function endFields(d, change, nbr, sel) {
  const e = d.end || {};
  const setEnd = (fn) => change((x) => {
    const c = x.end || {};
    fn(c);
    for (const k of Object.keys(c)) if (c[k] == null || c[k] === '' || (Array.isArray(c[k]) && !c[k].length)) delete c[k];
    if (Object.keys(c).length) x.end = c; else delete x.end;
  });
  const start = d.scenario.start || '2027-06-15T06:00:00Z';
  // An end given in hours is shown as its date and time, and saved as such once touched.
  const at = e.at || (e.hours ? new Date(Date.parse(start) + e.hours * 3600e3).toISOString().replace(/\.\d{3}Z$/, 'Z') : null);
  const [day, time] = at ? at.replace('Z', '').split('T') : ['', ''];
  const hours = at ? (Date.parse(at) - Date.parse(start)) / 3600e3 : null;
  const setAt = (dd, tt) => setEnd((c) => { delete c.hours; c.at = dd ? `${dd}T${(tt || '00:00').slice(0, 5)}:00Z` : null; });
  const none = !at && !e.objectives && e.score_margin == null && e.attrition_pct == null && e.quiet_hours == null;
  // Point 27.48: one or several domains count for the attrition (none: every unit).
  const doms = e.attrition_domains || [];
  return html`<div class="lab sect">${t('ed.end')}</div>
    <div class="grid">${at ? html`
      <label class="f"><span>${t('ed.end_date')}</span><input type="date" value=${day} onChange=${(ev) => setAt(ev.target.value, time)} /></label>
      <label class="f"><span>${t('ed.time_utc')}</span><input type="time" step="60" value=${time.slice(0, 5)} onChange=${(ev) => setAt(day, ev.target.value)} /></label>
      <span class="f"><span>${t('ed.end_span')}</span><small>${hours > 0 ? t('ed.end_hours', fmtNum(hours, hours % 1 ? 1 : 0)) : t('ed.end_before')}</small>
        <button onClick=${() => setAt(null)}>${t('ed.end_clear')}</button></span>` : html`
      <span class="f"><span>${t('ed.end_date')}</span><small>${t('ed.end_no_time')}</small>
        <button onClick=${() => { const x = new Date(Date.parse(start) + 12 * 3600e3).toISOString(); setAt(x.slice(0, 10), x.slice(11, 16)); }}>${t('ed.end_set')}</button></span>`}
    </div>
    <div class="grid">
      ${sel('ed.end_objectives', e.objectives || '', [['', t('ed.end_off')], ['blue', t('end.rule.side_blue')], ['red', t('end.rule.side_red')], ['any', t('end.rule.side_any')], ['both', t('end.rule.side_both')]], (v) => setEnd((c) => { c.objectives = v; }))}
      ${nbr('ed.end_margin', e.score_margin, (v) => setEnd((c) => { c.score_margin = v != null && v > 0 ? v : null; }))}
      ${nbr('ed.end_attrition', e.attrition_pct, (v) => setEnd((c) => { c.attrition_pct = v != null && v > 0 ? Math.min(100, v) : null; }))}
      <span class="f wide" title=${t('ed.end_attrition_dom_hint')}><span>${t('ed.end_attrition_dom')}</span><span class="row">${DOMS.map((k) => html`<label class="ck"><input type="checkbox" checked=${doms.includes(k)} onChange=${(ev) => setEnd((c) => { const l = new Set(c.attrition_domains || []); if (ev.target.checked) l.add(k); else l.delete(k); c.attrition_domains = DOMS.filter((x) => l.has(x)); })} />${t(`ed.dom_${k}`)}</label>`)}</span></span>
      ${nbr('ed.end_quiet', e.quiet_hours, (v) => setEnd((c) => { c.quiet_hours = v != null && v > 0 ? v : null; }), 0.5)}
    </div>
    <p class="note">${none ? t('ed.end_none_note', OPTS.read('maxhours', '96')) : t('ed.end_note')}</p>`;
}

/** Point 27.48: the sections the editor has no fields for, edited as TOML text (batteries,
 *  planned targets, mine channels, weapon doctrine, air tactics, submarine reflex, geopolitics,
 *  and the whole of space, weather, command and AI for what their fields do not show). The live
 *  check says at once what the engine thinks of it. */
/** Typographic quotes the system may substitute while typing (macOS smart quotes, French « »)
 * back to the straight quotes of TOML (seen on P's Mac, 27/12/2026). Applied when the field
 * loses focus and before parsing, never while typing: rewriting the value mid-typing made
 * WebKit drop the keystrokes that followed. */
const straightQuotes = (s) => s.replace(/«[\u00a0\u202f ]?/g, '"').replace(/[\u00a0\u202f ]?»/g, '"').replace(/[“”„‟″]/g, '"').replace(/[‘’‚‛′]/g, "'");
const ED_SECTIONS = ['battery', 'planned_target', 'mine_channel', 'weapon_doctrine', 'fire_reserve', 'ammo_economy', 'air_tactics', 'sub_reflex', 'roe_zone', 'geopolitics', 'space', 'weather', 'command', 'ai', 'event'];
function EdSections({ d, change }) {
  const [key, setKey] = useState(ED_SECTIONS[0]);
  const [text, setText] = useState('');
  const [err, setErr] = useState('');
  const [touched, setTouched] = useState(false);
  const cur = d[key];
  const curJson = JSON.stringify(cur ?? null);
  useEffect(() => {
    let gone = false;
    invoke('editor_section_toml', { key, value: cur ?? null }).then((x) => { if (!gone) { setText(x); setErr(''); setTouched(false); } }).catch((e) => { if (!gone) setErr(String(e)); });
    return () => { gone = true; };
  }, [key, curJson]);
  const present = (k) => { const v = d[k]; return v != null && !(Array.isArray(v) && !v.length); };
  const apply = () => invoke('editor_section_parse', { key, text: straightQuotes(text) }).then((v) => {
    change((x) => { if (v == null || (Array.isArray(v) && !v.length)) delete x[key]; else x[key] = v; });
    setErr(''); setTouched(false);
  }).catch((e) => setErr(String(e)));
  return html`<div class="lab sect">${t('ed.sections')}</div>
    <p class="note">${t('ed.sections_note')}</p>
    <div class="tools wrap"><select value=${key} onChange=${(e) => setKey(e.target.value)}>${ED_SECTIONS.map((k) => html`<option value=${k}>${t(`ed.sec_${k}`)}${present(k) ? ' •' : ''}</option>`)}</select>
      <button class="prim" disabled=${!touched} onClick=${apply}>${t('ed.sections_apply')}</button>
      <button disabled=${!touched} onClick=${() => { setKey(key); setTouched(false); setErr(''); invoke('editor_section_toml', { key, value: cur ?? null }).then(setText).catch(() => {}); }}>${t('ed.sections_revert')}</button></div>
    <textarea class="ed-toml" rows="12" spellcheck="false" autocorrect="off" autocapitalize="off" autocomplete="off" placeholder=${`[[${key}]]`} value=${text} onInput=${(e) => { setText(e.target.value); setTouched(true); }} onBlur=${(e) => { const v = straightQuotes(e.target.value); if (v !== e.target.value) setText(v); }}></textarea>
    ${err ? html`<p class="bad">${err}</p>` : null}`;
}

/** Point 27.50: AI settings of a side given back to the player, kept to be restored. */
const EDAI_STASH = {};
function Editor() {
  const [doc, setDoc] = useState(null);
  const [tab, setTab] = useState(OPTS.read('edtab', 'general'));
  const [msg, setMsg] = useState('');
  const [check, setCheck] = useState(null);
  const [dirty, setDirty] = useState(false);
  const [found, setFound] = useState({ what: null, list: [] });
  const [stores, setStores] = useState({ platform: null, list: [] });
  const [open, setOpen] = useState(null);   // "unit:3", "objective:0"…
  const [scen, setScen] = useState(null);
  // Lot ED1: the catalogue places units on the map (side of the next units, one or several).
  const [placeSide, setPlaceSide] = useState('blue');
  const [series, setSeries] = useState(false);
  const [placing, setPlacing] = useState(null);
  const [, redrawPh] = useState(0);
  // Lot ED2: units selected together (indices), folded groups of the order of battle, history.
  const [chosen, setSelS] = useState(() => new Set());
  const setSel = (s) => { EDSEL.set = s; setSelS(s); };
  const [fold, setFold] = useState({});
  const [tplName, setTplName] = useState(null);
  const [, bumpTpl] = useState(0);
  const [, histTick] = useState(0);
  // Lot ED3: live check (engine), range circles, ten-minute trial.
  const [live, setLive] = useState(null);
  const [ckOpen, setCkOpen] = useState(false);
  const [showRange, setShowRange] = useState(() => OPTS.read('ed_ranges', '0') === '1');
  const [reachTick, setReachTick] = useState(0);
  const [trial, setTrial] = useState(null);
  const [trialBusy, setTrialBusy] = useState(false);
  const [showTrial, setShowTrial] = useState(true);
  // Lot M15 (point 15.9): number of runs (one seed each) and the player's side given to the AI.
  const [trialRuns, setTrialRuns] = useState(() => Number(OPTS.read('ed_trial_runs', '5')) || 5);
  const [trialAi, setTrialAi] = useState(() => OPTS.read('ed_trial_ai', '0') === '1');
  // Point 25.8: doctrine and profile of the AI that plays the player's side in the trial.
  const [trialDoc, setTrialDoc] = useState(() => OPTS.read('ed_trial_ai_doc', 'otan'));
  const [trialProf, setTrialProf] = useState(() => OPTS.read('ed_trial_ai_prof', 'prudent'));
  // Lot ED4: the assistant of a new scenario.
  const [wizard, setWizard] = useState(false);
  // Registry 15.10: scenario templates of the editor's templates folder.
  const [tpls, setTpls] = useState([]);
  const refreshTpls = () => invoke('editor_template_list').then(setTpls).catch(() => setTpls([]));
  useEffect(() => { refreshTpls(); }, []);
  const d = doc ? doc.data : null;
  const fromTemplate = (id) => invoke('editor_template_open', { id }).then((x) => { delete EDAI_STASH[0]; delete EDAI_STASH[1]; setDoc(x); setDirty(true); setCheck(null); setOpen(null); setMsg(t('ed.from_template', x.file)); edHistReset(); setSel(new Set()); histTick((n) => n + 1); }).catch((e) => setMsg(`${t('ui.error')} ${e}`));
  const load = (id) => invoke('editor_open', { id: id || null }).then((x) => { delete EDAI_STASH[0]; delete EDAI_STASH[1]; setDoc(x); setDirty(false); setCheck(null); setOpen(null); setMsg(''); edHistReset(); setSel(new Set()); histTick((n) => n + 1); }).catch((e) => setMsg(`${t('ui.error')} ${e}`));
  // Every change of the data is kept for undo (lot ED2).
  const edit = (fn) => setDoc((x) => { const c = structuredClone(x); if (fn(c.data, x.data) === false) return x; edHistPush(x.data); return c; });
  const undo = () => { setDoc((x) => { if (!x || !EDHIST.past.length) return x; EDHIST.future.push(x.data); return { ...x, data: EDHIST.past.pop() }; }); setSel(new Set()); setOpen(null); setDirty(true); setCheck(null); histTick((n) => n + 1); };
  const redo = () => { setDoc((x) => { if (!x || !EDHIST.future.length) return x; EDHIST.past.push(x.data); return { ...x, data: EDHIST.future.pop() }; }); setSel(new Set()); setOpen(null); setDirty(true); setCheck(null); histTick((n) => n + 1); };
  // Asked from the home window or the STORM menu (P, 29/11/2026): 'new', a built-in id or a file.
  const asked = () => { const v = OPTS.read('edopen', ''); if (!v) return undefined; try { localStorage.removeItem('storm.edopen'); } catch { /* none */ } const k = v.split('|')[0]; return k === 'new' ? null : k; };
  useEffect(() => { const isNew = OPTS.read('edopen', '').split('|')[0] === 'new'; const k = asked(); load(k === undefined ? null : k); if (isNew) setWizard(true); invoke('sim_scenarios').then(setScen).catch(() => {}); }, []);
  // Lot ED3: the group templates live in a file (Documents/STORM/modeles-groupes.toml); those of
  // the application's storage (lot ED2) move into it the first time.
  useEffect(() => {
    EDTPL.save = (list) => invoke('editor_templates_save', { list }).then((path) => setMsg(t('ed.tpl_file', path))).catch((e) => setMsg(`${t('ui.error')} ${e}`));
    invoke('editor_templates').then((list) => {
      const old = edStore.get('edtpl', []);
      if (!list.length && old.length) { edTemplatesSet(old); try { localStorage.removeItem('storm.edtpl'); } catch { /* none */ } }
      else EDTPL.list = list;
      bumpTpl((n) => n + 1);
    }).catch((e) => setMsg(`${t('ui.error')} ${e}`));
  }, []);
  useEffect(() => {
    const f = (e) => {
      if (e.key !== 'storm.edopen' || !e.newValue) return;
      const isNew = e.newValue.split('|')[0] === 'new';
      const k = asked();
      if (k === undefined) return;
      setDirty((dt) => { if (dt) setMsg(t('ed.unsaved_open')); else { load(k); if (isNew) setWizard(true); } return dt; });
      invoke('sim_scenarios').then(setScen).catch(() => {});
    };
    window.addEventListener('storage', f); return () => window.removeEventListener('storage', f);
  }, []);
  // Editors menu: the window opens (or comes to the front) on the tab asked for.
  useEffect(() => { const f = (e) => { if (e.key === 'storm.edtab' && e.newValue) setTab(e.newValue); }; window.addEventListener('storage', f); return () => window.removeEventListener('storage', f); }, []);
  // The map window shows the scenario being edited; points and zones come back from it.
  useEffect(() => {
    if (!d) return;
    // Range circles of the selected units, or of every placed unit when none is selected.
    const idx = chosen.size ? [...chosen] : (d.unit || []).map((_, i) => i);
    const extra = [...(showRange ? edRangeFeatures(d, idx, invoke, () => setReachTick((n) => n + 1)) : []), ...(trial && showTrial ? edTrialFeatures(trial) : [])];
    tauri.event.emitTo('main', 'editor_overlay', [...extra, ...editorOverlay(d, chosen)]).catch(() => {});
  }, [doc, chosen, showRange, reachTick, trial, showTrial]);
  // Lot ED3: the engine checks the scenario half a second after the last change.
  useEffect(() => {
    if (!d) return undefined;
    const h = setTimeout(() => invoke('editor_check', { data: d }).then(setLive).catch((e) => setLive({ ok: false, message: String(e), homeless: [] })), 600);
    return () => clearTimeout(h);
  }, [doc]);
  useEffect(() => {
    const un = tauri.event.listen('editor_picked', (e) => {
      const p = e.payload, [arr, i, field] = p.tag.split(':');
      // Lot ED1: a click on the map places the platform or ship chosen in the catalogue.
      if (arr === 'new') {
        const it = EDPLACE.item;
        if (!it) return;
        const last = !(it.series && !it.hull);
        setDoc((x) => {
          edHistPush(x.data);
          const c = structuredClone(x), units = (c.data.unit ||= []);
          const names = new Set(units.map((u) => u.name));
          let name = it.name;
          if (!it.hull && names.has(name)) { let n = 2; while (names.has(`${it.name} ${n}`)) n += 1; name = `${it.name} ${n}`; }
          units.push({ name, platform: it.platform, side: it.side, count: 1, delay_min: 0, lat: r4(p.lat), lon: r4(p.lon) });
          // The card of the last unit placed opens (after this update).
          if (last) { const k = `unit:${units.length - 1}`; setTimeout(() => { setTab('forces'); setOpen(k); }, 0); }
          return c;
        });
        setDirty(true); setCheck(null);
        if (it.series && !it.hull) { tauri.event.emitTo('main', 'editor_pick', { tag: 'new:0:pos', mode: 'point' }).catch(() => {}); return; }
        EDPLACE.item = null; setPlacing(null);
        return;
      }
      // Lot ED2: the clipboard or a template comes where the map was clicked; the selection
      // moves there.
      if (arr === 'clip' || arr === 'tpl' || arr === 'sel') {
        const what = EDPASTE.what;
        EDPASTE.what = null; setPlacing(null);
        let made = null;
        setDoc((x) => {
          const c = structuredClone(x);
          if (arr === 'sel') edMoveTo(c.data, [...EDSEL.set], p.lat, p.lon);
          else if (what && what.units && what.units.length) made = edUnpack(c.data, what.units, p.lat, p.lon, what.side);
          else return x;
          edHistPush(x.data);
          return c;
        });
        if (made) setSel(new Set(made));
        setDirty(true); setCheck(null); histTick((n) => n + 1);
        return;
      }
      // Registry 26.41: an area drawn on the map added to a side's territory ('geoter:<side>:zpoly').
      if (arr === 'geoter') {
        if (!p.points || p.points.length < 3) return;
        const sd = Number(i);
        setDoc((x) => {
          edHistPush(x.data);
          const c = structuredClone(x);
          const g = (c.data.geopolitics ||= {});
          const l = (g.side ||= []);
          let y = l.find((z) => sideOf(z.side) === sd);
          if (!y) { y = { side: sd ? 'red' : 'blue' }; l.push(y); }
          (y.territory ||= []).push(p.points.map(([la, lo]) => [r4(la), r4(lo)]));
          return c;
        });
        setDirty(true); histTick((n) => n + 1);
        return;
      }
      // Registry 26.41: zone of an event's trigger or condition ('evz:<event>_<k>:zone' or ':zpoly',
      // k = -1 for the trigger).
      if (arr === 'evz') {
        const [ei, k] = i.split('_').map(Number);
        setDoc((x) => {
          const ev = (x.data.event || [])[ei];
          if (!ev) return x;
          edHistPush(x.data);
          const c = structuredClone(x);
          const e2 = c.data.event[ei];
          const cnd = k < 0 ? e2.trigger : (e2.condition || [])[k];
          if (!cnd) return x;
          if (p.points && field === 'zpoly') {
            const pts = p.points.map(([la, lo]) => [r4(la), r4(lo)]);
            if (pts.length < 3) return x;
            const la = pts.reduce((a, q) => a + q[0], 0) / pts.length, lo = pts.reduce((a, q) => a + q[1], 0) / pts.length;
            cnd.zone = { lat: r4(la), lon: r4(lo), radius_km: Math.round(Math.max(...pts.map((q) => distKm(la, lo, q[0], q[1]))) * 10) / 10, polygon: pts };
          } else cnd.zone = { lat: r4(p.lat), lon: r4(p.lon), radius_km: Math.round((p.radius_km || 20) * 10) / 10 };
          return c;
        });
        setDirty(true); histTick((n) => n + 1);
        return;
      }
      // Point 27.48: position of an estimated enemy group of an AI side ('intel:<side>_<k>:pos').
      if (arr === 'intel') {
        const [sd, k] = i.split('_').map(Number);
        setDoc((x) => {
          const a = (x.data.ai || []).find((y) => sideOf(y.side) === sd);
          if (!a || !(a.intel || [])[k]) return x;
          edHistPush(x.data);
          const c = structuredClone(x);
          const g = c.data.ai.find((y) => sideOf(y.side) === sd).intel[k];
          g.lat = r4(p.lat); g.lon = r4(p.lon);
          return c;
        });
        setDirty(true); histTick((n) => n + 1);
        return;
      }
      setDoc((x) => {
        edHistPush(x.data);
        const c = structuredClone(x);
        // Weather fronts and zones (lot P15.3b) live under [weather], jamming zones (lot ED3)
        // under [space].
        const [a0, a1] = arr.split('.');
        const list = a1 ? ((c.data[a0] || {})[a1] || []) : (c.data[arr] || []);
        const it = list[Number(i)];
        if (!it) return x;
        if (p.points && (field === 'zpoly' || field === 'fbpoly')) {
          // Lot ED3 bis: a polygon zone; its centre and radius (enclosing circle) are kept for display.
          // Registry 15.7: the fallback zone of a delaying action or of a screen too ('fbpoly').
          const pts = p.points.map(([la, lo]) => [r4(la), r4(lo)]);
          if (pts.length < 3) return x;
          const la = pts.reduce((a, q) => a + q[0], 0) / pts.length, lo = pts.reduce((a, q) => a + q[1], 0) / pts.length;
          const rad = Math.max(...pts.map((q) => distKm(la, lo, q[0], q[1])));
          it[field === 'zpoly' ? 'zone' : 'fallback'] = { lat: r4(la), lon: r4(lo), radius_km: Math.round(rad * 10) / 10, polygon: pts };
          if (field === 'zpoly' && arr === 'mission') delete it.axis;
          return c;
        }
        // Point 27.48: waypoints of a mission's flight plan, drawn as a line; what was set on the
        // points already there (kind, altitude, speed) stays with them in order.
        // Lot P42: the axis of an electronic support, its first and last points; it replaces the zone.
        if (p.points && field === 'axis') {
          if (p.points.length < 2) return x;
          const q = [p.points[0], p.points[p.points.length - 1]];
          it.axis = q.map(([la, lo]) => [r4(la), r4(lo)]);
          delete it.zone;
          return c;
        }
        if (p.points && field === 'wps') {
          const old = it.waypoints || [];
          it.waypoints = p.points.map(([la, lo], k) => ({ ...(old[k] || {}), lat: r4(la), lon: r4(lo) }));
          return c;
        }
        if (p.points) { it[field] = p.points.map(([la, lo]) => [r4(la), r4(lo)]); return c; }
        if (field === 'pos') {
          // Lot ED2: dragging one of the selected units on the map moves the whole selection.
          if (arr === 'unit' && EDSEL.set.has(Number(i)) && EDSEL.set.size > 1 && it.lat != null) {
            edShift([...EDSEL.set].map((k) => list[k]).filter((u) => u && u !== it), r4(p.lat) - it.lat, r4(p.lon) - it.lon);
          }
          it.lat = r4(p.lat); it.lon = r4(p.lon);
        }
        else if (field === 'goto') it.goto = [r4(p.lat), r4(p.lon)];
        else if (field === 'zone' || field === 'fallback') { it[field] = { lat: r4(p.lat), lon: r4(p.lon), radius_km: Math.round((p.radius_km || 20) * 10) / 10 }; if (field === 'zone' && arr === 'mission') delete it.axis; }
        // Lot P42: the set-down or drop point of a carrier, one or the other.
        else if (field === 'disembark_at' || field === 'airdrop_at') { it[field] = [r4(p.lat), r4(p.lon)]; delete it[field === 'disembark_at' ? 'airdrop_at' : 'disembark_at']; }
        // Requirement F-30: the two ends of a convoy (points).
        else if (field === 'start' || field === 'destination') it[field] = { lat: r4(p.lat), lon: r4(p.lon) };
        else if (field === 'disc') {
          // Lot ED3: a minefield (centre and radius in the item) or a jamming zone ([lat, lon] centre).
          const rad = Math.round((p.radius_km || 20) * 10) / 10;
          if (a1) { it.center = [r4(p.lat), r4(p.lon)]; if ('radius_ground_km' in it) it.radius_ground_km = rad; else it.radius_km = rad; }
          else { it.lat = r4(p.lat); it.lon = r4(p.lon); it.radius_km = rad; }
        }
        return c;
      });
      setDirty(true); histTick((n) => n + 1);
    });
    // Lot ED1: a click on a unit, formation or base of the map opens it here; Escape on the map
    // ends a placement. Lot ED2: a click with Shift adds the unit to the selection or takes it out.
    const sel2 = tauri.event.listen('editor_select', (e) => {
      const { arr, i, add } = e.payload;
      setTab('forces');
      // Point 15.5 (03/12/2026): formations and bases join the selection too ('f:i', 'b:i').
      if (arr === 'unit' || arr === 'formation' || arr === 'base') {
        const k = arr === 'unit' ? i : `${arr[0]}:${i}`;
        const s = add ? new Set(EDSEL.set) : new Set([k]);
        if (add && EDSEL.set.has(k)) s.delete(k); else s.add(k);
        setSel(s);
        if (add) return;
      }
      setOpen(`${arr}:${i}`);
    });
    const stop = tauri.event.listen('editor_pick_cancelled', () => { EDPLACE.item = null; EDPASTE.what = null; setPlacing(null); });
    const clear = () => tauri.event.emitTo('main', 'editor_overlay', []).catch(() => {});
    window.addEventListener('beforeunload', clear);
    return () => { un.then((f) => f()); sel2.then((f) => f()); stop.then((f) => f()); window.removeEventListener('beforeunload', clear); clear(); };
  }, []);
  // Lot ED2: keyboard shortcuts of the editor (not while typing in a field).
  useEffect(() => {
    const f = (e) => {
      const tg = e.target, typing = tg && (tg.tagName === 'INPUT' || tg.tagName === 'TEXTAREA' || tg.tagName === 'SELECT' || tg.isContentEditable);
      if (!typing && EDKEYS.fn) EDKEYS.fn(e);
    };
    window.addEventListener('keydown', f); return () => window.removeEventListener('keydown', f);
  }, []);
  if (!d) return html`<div class="pane" id="editor"><div class="empty">${msg}</div></div>`;

  const change = (fn) => { edit((c) => { fn(c); }); setDirty(true); setCheck(null); histTick((n) => n + 1); };
  // Point 27.33: a unit line renamed or recounted carries its labels in missions and objectives.
  const relabel = (x, i, fn) => { const before = { ...x.unit[i] }; fn(x.unit[i]); edRelabel(x, before, x.unit[i]); };
  const pick = (tag, mode) => tauri.event.emitTo('main', 'editor_pick', { tag, mode }).catch(() => {});
  // Lot ED2: actions on the selected units.
  const selIdx = [...chosen].filter((i) => typeof i === 'number' && i < (d.unit || []).length).sort((a, b) => a - b);
  const selOth = edSelOthers(chosen).filter(([arr, i]) => i < (d[arr] || []).length);
  const selAll = selIdx.length + selOth.length;
  const clip = edClipGet();
  const act = {
    del: () => { if (!selAll) return; change((x) => { edDeleteOthers(x, [...chosen]); edDelete(x, selIdx); }); setSel(new Set()); setOpen(null); },
    dup: () => { if (!selIdx.length) return; let made = []; edit((c) => { made = edDuplicate(c, selIdx); }); setDirty(true); setCheck(null); setSel(new Set(made)); setOpen(null); histTick((n) => n + 1); },
    copy: () => { if (!selIdx.length) return; edClipSet(edPack(selIdx.map((i) => d.unit[i]))); setMsg(t('ed.copied', selIdx.length)); },
    paste: (units, side) => { const u = units || edClipGet(); if (!u || !u.length) return; EDPASTE.what = { units: u, side }; EDPLACE.item = null; setPlacing({ name: t('ed.paste_n', u.length), paste: true }); pick('clip:0:pos', 'point'); },
    move: () => { if (!selAll) return; EDPLACE.item = null; setPlacing({ name: t('ed.move_n', selAll), paste: true }); pick('sel:0:pos', 'point'); },
    all: () => setSel(new Set((d.unit || []).map((_, i) => i))),
    none: () => setSel(new Set()),
  };
  EDKEYS.fn = (e) => {
    const k = e.key.toLowerCase(), mod = e.ctrlKey || e.metaKey;
    if (mod && k === 'z' && !e.shiftKey) { e.preventDefault(); undo(); }
    else if (mod && (k === 'y' || (k === 'z' && e.shiftKey))) { e.preventDefault(); redo(); }
    else if (mod && k === 'c') { e.preventDefault(); act.copy(); }
    else if (mod && k === 'v') { e.preventDefault(); act.paste(); }
    else if (mod && k === 'd') { e.preventDefault(); act.dup(); }
    else if (mod && k === 'a' && tab === 'forces') { e.preventDefault(); act.all(); }
    else if (k === 'delete' && selAll) { e.preventDefault(); act.del(); }
    else if (k === 'escape' && selAll) act.none();
  };
  const num = (v) => (v === '' || v == null || Number.isNaN(Number(v)) ? null : Number(v));
  // Small field makers, writing into `obj` through `set`.
  const txt = (label, v, set, wide) => html`<label class=${wide ? 'f wide' : 'f'}><span>${t(label)}</span><input value=${v ?? ''} onChange=${(e) => set(e.target.value)} /></label>`;
  const nbr = (label, v, set, step = 1) => html`<label class="f"><span>${t(label)}</span><input type="number" step=${step} value=${v ?? ''} onChange=${(e) => set(num(e.target.value))} /></label>`;
  const sel = (label, v, opts, set) => html`<label class="f"><span>${t(label)}</span><select value=${v ?? ''} onChange=${(e) => set(e.target.value || null)}>${opts.map(([k, l]) => html`<option value=${k}>${l}</option>`)}</select></label>`;
  // Lot P42: a number with a tooltip, bounds and a placeholder (empty: the key is taken off).
  const nbrTip = (label, tip, v, set, { step = 1, min, max, ph } = {}) => html`<label class="f" title=${tip ? t(tip) : ''}><span>${t(label)}</span><input type="number" step=${step} min=${min} max=${max} placeholder=${ph ? t(ph) : ''} value=${v ?? ''} onChange=${(e) => set(num(e.target.value))} /></label>`;
  const sideSel = (v, set) => sel('ed.side', sideOf(v) ? 'red' : 'blue', [['blue', t('side.blue')], ['red', t('side.red')]], set);
  // Defect D9 of the manual: the radius field keeps its place before the zone is drawn (greyed out).
  const radius = (zone, set) => (zone ? nbr('ed.radius', zone.radius_km, set)
    : html`<label class="f"><span>${t('ed.radius')}</span><input type="number" disabled value="" placeholder="—" /></label>`);
  // Point 27.32: a position or a destination can be taken off (`onClear`).
  const posBtn = (tag, lat, lon, mode = 'point', label, onClear, tip) => html`<span class="f pos" title=${tip ? t(tip) : ''}><span>${t(label || (mode === 'point' ? 'ed.position' : 'ed.zone'))}</span>
    <button onClick=${() => pick(tag, mode)}>${t('ed.pick')}</button><small>${lat != null ? `${fmtNum(lat, 3)}° ${fmtNum(lon, 3)}°` : t('ed.none')}</small>
    ${onClear && lat != null ? html`<button class="mini del" title=${t('ed.clear_pos')} onClick=${onClear}>✕</button>` : null}</span>`;
  // Lot ED3 bis: a zone drawn as a circle (click, drag for the radius) or as a polygon (points,
  // double-click to close).
  const zoneBtns = (tag, z) => {
    const poly = z && (z.polygon || []).length >= 3;
    return html`<span class="f pos wide"><span>${t('ed.zone')}</span>
      <span class="row zbtns"><button onClick=${() => pick(tag, 'zone')}>${t('ed.zone_circle')}</button><button onClick=${() => pick(tag.replace(/:zone$/, ':zpoly'), 'polygon')}>${t('ed.zone_polygon')}</button></span>
      <small>${!z ? t('ed.none') : poly ? t('ed.zone_poly_n', z.polygon.length) : `${fmtNum(z.lat, 3)}° ${fmtNum(z.lon, 3)}° · ${fmtNum(z.radius_km, 1)} km`}</small></span>`;
  };
  // Registry 15.7: the fallback zone of a delaying action or of a screen, a circle or a polygon
  // (the units fall back to its centre, or to a point inside the polygon).
  const fallbackBtns = (i, z) => {
    const poly = z && (z.polygon || []).length >= 3;
    return html`<span class="f pos wide"><span>${t('ed.fallback')}</span>
      <span class="row zbtns"><button onClick=${() => pick(`mission:${i}:fallback`, 'zone')}>${t('ed.zone_circle')}</button><button onClick=${() => pick(`mission:${i}:fbpoly`, 'polygon')}>${t('ed.zone_polygon')}</button></span>
      <small>${!z ? t('ed.none') : poly ? t('ed.zone_poly_n', z.polygon.length) : `${fmtNum(z.lat, 3)}° ${fmtNum(z.lon, 3)}°`}</small></span>`;
  };
  const circleOf = (z) => (z && !(z.polygon || []).length ? z : null);
  const head = (key, title, sub, onDel) => html`<div class=${`it ${open === key ? 'open' : ''}`}><button class="ith" onClick=${() => setOpen(open === key ? null : key)}><b>${title || t('ed.unnamed')}</b><small>${sub}</small></button>
    <button class="del" title=${t('ed.delete')} onClick=${onDel}>✕</button></div>`;
  const search = (what, domain) => (q) => invoke('editor_search', { what, query: q, domain: domain || null }).then((list) => setFound({ what, list })).catch(() => {});

  let body;
  // Lot ED4: the assistant (a new scenario in four steps, or a model to start from).
  const models = scen ? scen.entries.filter((e) => e.summary).map((e) => ({ id: e.id, name: e.summary.name, detail: e.builtin ? t('wiz.builtin', e.summary.units[0] + e.summary.units[1]) : e.file })) : [];
  const wizDone = ({ data, view }) => {
    const slug = (data.scenario.name || 'scenario').normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'scenario';
    setDoc({ id: '', file: `${slug}.toml`, data }); edHistReset(); setSel(new Set()); setOpen(null); setDirty(true); setCheck(null); setTrial(null);
    setWizard(false); setTab('forces'); histTick((n) => n + 1);
    tauri.event.emitTo('main', 'editor_view', view).catch(() => {});
  };
  if (wizard) {
    body = html`<${EdWizard} onDone=${wizDone} onCancel=${() => setWizard(false)} onModel=${(id) => { setWizard(false); load(id); }} models=${models} />`;
  } else if (tab === 'timeline') {
    body = html`<${EdTimeline} d=${d} change=${change} go=${(tb, key) => { setTab(tb); setOpen(key); }} />
      ${edEvents(d, change, { sel, nbr, txt, zoneBtns, head, open })}`;
  } else if (tab === 'general') {
    const sc = d.scenario, [day, time] = (sc.start || '2027-06-15T06:00:00Z').replace('Z', '').split('T');
    const w = d.weather || (d.weather = {});
    const sp = d.space || {};
    body = html`<div class="grid">
      ${txt('ed.name', sc.name, (v) => change((x) => { x.scenario.name = v; }), true)}
      <label class="f wide"><span>${t('ed.description')}</span><textarea rows="3" value=${sc.description || ''} onChange=${(e) => change((x) => { x.scenario.description = e.target.value; })}></textarea></label>
      <label class="f"><span>${t('ed.date')}</span><input type="date" value=${day} onChange=${(e) => change((x) => { x.scenario.start = `${e.target.value}T${time}Z`; })} /></label>
      <label class="f"><span>${t('ed.time_utc')}</span><input type="time" step="60" value=${time.slice(0, 5)} onChange=${(e) => change((x) => { x.scenario.start = `${day}T${e.target.value}:00Z`; })} /></label>
      ${nbr('ed.seed', sc.seed, (v) => change((x) => { x.scenario.seed = v ?? 1; }))}
    </div>
    <div class="lab sect">${t('ed.briefing_h')}</div>
    <div class="grid">
      ${[['blue', 'fr'], ['blue', 'en'], ['red', 'fr'], ['red', 'en']].map(([s, l]) => html`<label class="f wide" title=${t('ed.briefing_tip')}><span>${t(`ed.briefing_${s}_${l}`)}</span>
        <textarea rows="4" value=${((d.briefing || {})[s] || {})[l] || ''} onChange=${(e) => change((x) => {
          // Lot P42: [briefing.blue] / [briefing.red], keys fr and en; empty texts and tables are taken off.
          const v = e.target.value, b = (x.briefing ||= {}), y = (b[s] ||= {});
          if (v.trim()) y[l] = v; else delete y[l];
          if (!Object.keys(y).length) delete b[s];
          if (!Object.keys(b).length) delete x.briefing;
        })}></textarea></label>`)}
    </div>
    <p class="note">${t('ed.briefing_note')}</p>
    <div class="lab sect">${t('home.weather_h')}</div>
    <div class="grid">
      ${nbr('ed.wind_from', w.wind_from, (v) => change((x) => { (x.weather ||= {}).wind_from = v; }))}
      ${nbr('ed.wind_kt', w.wind_kt, (v) => change((x) => { (x.weather ||= {}).wind_kt = v; }))}
      ${nbr('ed.cloud', w.cloud_cover != null ? Math.round(w.cloud_cover * 8) : null, (v) => change((x) => { (x.weather ||= {}).cloud_cover = v == null ? null : Math.min(8, Math.max(0, v)) / 8; }))}
      ${nbr('ed.cloud_base', w.cloud_base_m, (v) => change((x) => { (x.weather ||= {}).cloud_base_m = v; }), 100)}
      ${nbr('ed.cloud_top', w.cloud_top_m, (v) => change((x) => { (x.weather ||= {}).cloud_top_m = v; }), 100)}
      ${nbr('ed.visibility', w.visibility_km, (v) => change((x) => { (x.weather ||= {}).visibility_km = v; }))}
      ${nbr('ed.temperature', w.temperature_c, (v) => change((x) => { (x.weather ||= {}).temperature_c = v; }))}
      ${sel('ed.precip', w.precip || '', [['', t('ed.precip_none')], ['rain', t('ed.precip_rain')], ['snow', t('ed.precip_snow')]], (v) => change((x) => { (x.weather ||= {}).precip = v; }))}
    </div>
    ${weatherFields(d, { change, nbr, sel, txt, pick, head, open, setOpen })}
    <div class="lab sect">${t('ed.space_h')}</div>
    <div class="grid">
      ${sel('ed.space_enabled', sp.enabled == null ? '' : sp.enabled ? 'on' : 'off', [['', t('ed.space_default')], ['on', t('ed.space_on')], ['off', t('ed.space_off')]],
        (v) => change((x) => { (x.space ||= {}).enabled = v === '' ? null : v === 'on'; }))}
      ${sel('ed.gnss_kaliningrad', sp.gnss_kaliningrad ? 'on' : '', [['', t('ed.gnss_kalin_off')], ['on', t('ed.gnss_kalin_on')]],
        (v) => change((x) => { (x.space ||= {}).gnss_kaliningrad = v === 'on' ? true : null; }))}
      ${sel('ed.starlink', sp.starlink ? 'on' : '', [['', t('ed.starlink_off')], ['on', t('ed.starlink_on')]],
        (v) => change((x) => { (x.space ||= {}).starlink = v === 'on' ? true : null; }))}
    </div>
    ${edSpaceMore(d, change, sel, nbr)}
    <p class="note">${t('ed.space_note', (sp.gnss_zone || []).length)}</p>
    ${endFields(d, change, nbr, sel)}`;
  } else if (tab === 'forces') {
    const bases = (d.base || []).map((b) => [b.name, b.name]);
    // Loadout (lot P10.3): on the reconstructed base, number of each compatible store, the base's
  // default until the player changes one; on the old base, the named loadout.
  const storeRows = (u, i) => {
    if (u.platform && stores.platform !== u.platform) {
      setStores({ platform: u.platform, list: [], loadouts: [], hulls: [], nations: [] });
      Promise.all([invoke('editor_stores', { platform: u.platform }), invoke('editor_loadouts', { platform: u.platform }).catch(() => []),
        invoke('editor_hulls', { platform: u.platform }).catch(() => []), invoke('editor_platform_nations', { platform: u.platform }).catch(() => [])])
        .then(([list, loadouts, hulls, nations]) => setStores({ platform: u.platform, list, loadouts, hulls, nations })).catch(() => {});
    }
    // Lot P16.8: stores and configurations used by some nations only follow the unit's nation;
    // without one (chosen by the side), they are all offered, marked with their nations.
    const natOk = (x) => !u.nation || !(x.nations || []).length || x.nations.includes(u.nation);
    const natTag = (x) => (!u.nation && (x.nations || []).length ? ` (${x.nations.join(', ')})` : '');
    const list = (stores.platform === u.platform ? stores.list : []).filter(natOk).map((x) => ({ ...x, name: x.name + natTag(x) }));
    const pubs = (stores.platform === u.platform ? (stores.loadouts || []) : []).filter(natOk).map((x) => ({ ...x, name: x.name + natTag(x) }));
    const nats = stores.platform === u.platform ? (stores.nations || []) : [];
    const natSel = nats.length > 1 ? sel('ed.nation', u.nation || '', [['', t('ed.nation_auto')], ...nats.map((c) => [c, c])],
      (v) => change((x) => { if (v) x.unit[i].nation = v; else delete x.unit[i].nation; delete x.unit[i].stores; delete x.unit[i].loadout; })) : null;
    if (!list.length) return html`${natSel}${edDomain(u.platform) === 'aircraft' ? txt('ed.loadout', u.loadout, (v) => change((x) => { x.unit[i].loadout = v || null; })) : null}`;
    // Lot P10.107: a published configuration fixes the numbers; changing one number leaves it.
    const pub = !u.stores && u.loadout ? pubs.find((l) => l.key === u.loadout) : null;
    const countOf = (k) => { if (pub) { const it = pub.items.find((x) => x[0] === k); return it ? it[1] : 0; } const s = (u.stores || []).find((x) => x.weapon === k); return s ? s.count : (u.stores ? 0 : list.find((x) => x.key === k).default); };
    const setCount = (k, v) => change((x) => {
      const cur = list.map((s) => ({ weapon: s.key, count: countOf(s.key) }));
      const it = list.find((s) => s.key === k);
      // Shared launchers or magazines: the members together never exceed the published capacity.
      const room = it.group ? it.capacity - cur.filter((s) => s.weapon !== k && list.find((x) => x.key === s.weapon).group === it.group).reduce((a, s) => a + s.count, 0) : Infinity;
      cur.find((s) => s.weapon === k).count = Math.min(Math.max(0, v ?? 0), Math.max(0, room));
      x.unit[i].stores = cur.filter((s) => s.count > 0);
      delete x.unit[i].loadout;
    });
    const pubSel = pubs.length ? sel('ed.loadout_pub', pub ? pub.key : '', [['', t('ed.loadout_none')], ...pubs.map((l) => [l.key, l.name])],
      (v) => change((x) => { delete x.unit[i].stores; if (v) x.unit[i].loadout = v; else delete x.unit[i].loadout; })) : null;
    // Lot P18.2: loadout templates of the file shared with STORM Editor (Documents/STORM/
    // gabarits-emports.toml): applying one writes its stores on the unit.
    if (EDLOTPL.list == null && !EDLOTPL.asked) {
      EDLOTPL.asked = true;
      invoke('loadout_templates').then((r) => { EDLOTPL.list = r.list; EDLOTPL.path = r.path; setStores((x) => ({ ...x })); }).catch(() => { EDLOTPL.list = []; });
    }
    const mine = (EDLOTPL.list || []).filter((x) => x.platform === u.platform);
    const tplSel = edDomain(u.platform) === 'aircraft' ? html`${mine.length ? sel('ed.lo_tpl', '', [['', t('ed.lo_tpl_none')], ...mine.map((x) => [x.name, x.name])],
      (v) => { const g = mine.find((x) => x.name === v); if (g) change((x) => { x.unit[i].stores = g.stores.filter((st) => st.count > 0).map((st) => ({ weapon: st.weapon, count: st.count })); delete x.unit[i].loadout; }); }) : null}
      <div class="wide"><button class="mini" title=${EDLOTPL.path || ''} onClick=${() => {
        const name = window.prompt(t('ed.lo_tpl_name'), u.name);
        if (!name) return;
        const cur = list.map((st) => ({ weapon: st.key, count: countOf(st.key) })).filter((st) => st.count > 0);
        invoke('loadout_templates_save', { template: { name, platform: u.platform, stores: cur } })
          .then((r) => { EDLOTPL.list = r.list; EDLOTPL.path = r.path; setStores((x) => ({ ...x })); }).catch((e) => window.alert(String(e)));
      }}>${t('ed.lo_tpl_save')}</button></div>` : null;
    return html`${natSel}<div class="lab sect wide">${t('ed.stores')}${u.stores || pub ? html`<button class="mini" onClick=${() => change((x) => { delete x.unit[i].stores; delete x.unit[i].loadout; })}>${t('ed.stores_default')}</button>` : null}</div>
      ${pubSel}
      ${tplSel}
      ${list.map((s) => nbr(s.group ? `${s.name} · ${s.group} ≤ ${s.capacity}` : s.name, countOf(s.key), (v) => setCount(s.key, v)))}`;
  };
  // Lot P16.7: a named ship or submarine of the class (Le Terrible of the Triomphant class) gives
  // the unit its name, one ship at a time; the published state is shown beside its name.
  const hullSel = (u, i) => {
    const hulls = stores.platform === u.platform ? (stores.hulls || []) : [];
    if (!hulls.length) return null;
    const cur = hulls.some((h) => h.name === u.name) ? u.name : '';
    const label = (h) => [h.name, h.pennant, h.commissioned || '', h.status && h.status !== 'active' ? t(`ed.hull_${h.status}`) : ''].filter((s) => s !== '' && s != null).join(' · ');
    return sel('ed.hull', cur, [['', t('ed.hull_none')], ...hulls.map((h) => [h.name, label(h)])],
      (v) => change((x) => { if (v) relabel(x, i, (y) => { y.name = v; y.count = 1; }); }));
  };
  // Lot ED1: the unit card shows only what applies to its domain (altitude and home base for an
  // aircraft, depth for a submarine, no movement for an installation), with its picture.
  // Lot P10.98: the munition stock of a base, weapon by weapon (aircraft based there rearm
  // from it; transport aircraft carry it from base to base).
  const stockRows = (b, i, arr = 'base', title = 'ed.stock') => html`<div class="lab sect wide">${t(title)}</div>
    ${(b.stock || []).map((st, j) => html`<label class="f"><span>${st.weapon.replace('dbs:munition:', '').replace('dbs:weapon:', '')}</span>
      <span class="row"><input type="number" min="0" step="1" value=${st.count} onChange=${(e) => change((x) => { x[arr][i].stock[j].count = Math.max(0, num(e.target.value) || 0); })} />
      <button class="del" title=${t('ed.delete')} onClick=${() => change((x) => { x[arr][i].stock.splice(j, 1); if (!x[arr][i].stock.length && arr === 'unit') delete x[arr][i].stock; })}>✕</button></span></label>`)}
    <label class="f wide"><span>${t('ed.stock_add')}</span><input class="q" placeholder=${t('ed.search')} onInput=${(e) => search('weapon')(e.target.value)} /></label>
    ${found.what === 'weapon' && found.list.length && open === `${arr}:${i}` ? html`<div class="found wide">${found.list.map((w) => html`<button onClick=${() => { change((x) => { const s2 = (x[arr][i].stock ||= []); if (!s2.some((y) => y.weapon === w.key)) s2.push({ weapon: w.key, count: 10 }); }); setFound({ what: null, list: [] }); }}><b>${w.name}</b><small>${w.detail} · ${w.key}</small></button>`)}</div>` : null}`;
  // Surface ships given before unit i in the file (the loader needs the carrier first).
  const carriers = (i) => (d.unit || []).slice(0, i).filter((y) => edDomain(y.platform) === 'surface' && (y.count || 1) === 1 && sideOf(y.side) === sideOf(d.unit[i].side)).map((y) => [y.name, y.name]);
  // Lot P42: troops aboard at the start (`embarked_in`, on a single ground unit: carriers are the
  // single ground, surface or air units of its side), and the carrier's set-down point
  // (`disembark_at`) or drop point (`airdrop_at`, an aircraft), one or the other.
  const transportRows = (u, i, dk) => {
    const single = (u.count || 1) === 1;
    const units = d.unit || [];
    let embark = null;
    if (dk === 'ground' && (single || u.embarked_in)) {
      const porters = units.filter((y, k) => k !== i && (y.count || 1) === 1 && ['ground', 'surface', 'aircraft'].includes(edDomain(y.platform))
        && sideOf(y.side) === sideOf(u.side) && y.embarked_in !== u.name).map((y) => [y.name, y.name]);
      if (u.embarked_in && !porters.some(([n]) => n === u.embarked_in)) porters.push([u.embarked_in, `${u.embarked_in} ?`]);
      embark = porters.length ? html`<label class="f" title=${t('ed.embarked_in_tip')}><span>${t('ed.embarked_in')}</span><select value=${u.embarked_in || ''} onChange=${(e) => change((x) => {
        const y = x.unit[i], v = e.target.value;
        if (!v) { delete y.embarked_in; return; }
        y.embarked_in = v;
        // Its position is its carrier's: the editor puts it there (as STORM Editor does).
        const k = (x.unit || []).find((z) => z.name === v);
        if (k && k.lat != null) { y.lat = k.lat; y.lon = k.lon; }
      })}>${[['', t('ed.not_embarked')], ...porters].map(([k, l]) => html`<option value=${k}>${l}</option>`)}</select></label>` : null;
    }
    const aboard = units.filter((y) => y.embarked_in === u.name).map((y) => y.name);
    if (!aboard.length && !u.disembark_at && !u.airdrop_at) return embark;
    const air = dk === 'aircraft';
    const pt = (k, label, tip) => posBtn(`unit:${i}:${k}`, u[k] ? u[k][0] : null, u[k] ? u[k][1] : null, 'point', label, () => change((x) => { delete x.unit[i][k]; }), tip);
    return html`${embark}<div class="lab sect wide">${t('ed.transport_h')}</div>
      <p class="note wide">${aboard.length ? t('ed.aboard', aboard.join(', ')) : t('ed.aboard_none')}</p>
      ${pt('disembark_at', 'ed.disembark_at', air ? 'ed.disembark_at_air_tip' : 'ed.disembark_at_tip')}
      ${air ? pt('airdrop_at', 'ed.airdrop_at', 'ed.airdrop_at_tip') : null}
      ${!u.goto && !u.route && !u.patrol && (u.disembark_at || u.airdrop_at) ? html`<p class="note wide">${t('ed.drop_needs_way')}</p>` : null}`;
  };
  const unitFields = (u, i) => {
    const dk = edDomain(u.platform);
    if (!u.platform) return html`<p class="note wide">${t('ed.choose_platform')}</p>`;
    const air = dk === 'aircraft', sub = dk === 'subsurface', fixed = dk === 'facility';
    const ph = PHOTO.get(u.platform, () => redrawPh((n) => n + 1));
    return html`${ph ? html`<div class="f wide ed-ph"><img class="ed-photo photo-open" data-photo=${u.platform} src=${PHOTO.src(ph)} alt="" draggable="false" /></div>` : null}
      ${nbr('ed.count', u.count ?? 1, (v) => change((x) => relabel(x, i, (y) => { y.count = Math.max(1, v || 1); })))}
      ${air ? sel('ed.base', u.base || '', [['', t('ed.no_base')], ...bases], (v) => change((x) => {
        // Point 27.32: an aircraft given a base starts parked there, not in flight where it was clicked.
        const y = x.unit[i];
        if (v) { y.base = v; delete y.lat; delete y.lon; delete y.alt_m; } else delete y.base;
      })) : null}
      ${sub && carriers(i).length ? sel('ed.carrier_uuv', u.ship || '', [['', t('ed.no_carrier')], ...carriers(i)], (v) => change((x) => {
        // Registry 24.29: an underwater drone carried by a ship (named before it) starts on board.
        const y = x.unit[i];
        if (v) { y.ship = v; delete y.lat; delete y.lon; delete y.depth_m; } else delete y.ship;
      })) : null}
      ${air && carriers(i).length ? sel('ed.carrier', u.ship || '', [['', t('ed.no_carrier')], ...carriers(i)], (v) => change((x) => {
        // Point 27.48: an aircraft on a carrier's deck (named before it in the file) starts there.
        const y = x.unit[i];
        if (v) { y.ship = v; delete y.lat; delete y.lon; delete y.alt_m; } else delete y.ship;
      })) : null}
      ${!fixed && (d.route || []).length ? sel('ed.patrol', u.patrol || '', [['', t('ed.no_patrol')], ...(d.route || []).map((r) => [r.name, r.name])], (v) => change((x) => { if (v) { x.unit[i].patrol = v; delete x.unit[i].route; delete x.unit[i].goto; } else delete x.unit[i].patrol; })) : null}
      ${!fixed && (d.route || []).length ? sel('ed.follow', u.route || '', [['', t('ed.no_patrol')], ...(d.route || []).map((r) => [r.name, r.name])], (v) => change((x) => { if (v) { x.unit[i].route = v; delete x.unit[i].patrol; delete x.unit[i].goto; } else delete x.unit[i].route; })) : null}
      ${posBtn(`unit:${i}:pos`, u.lat, u.lon, 'point', null, () => change((x) => { delete x.unit[i].lat; delete x.unit[i].lon; }))}
      ${air && u.base && u.lat != null ? html`<p class="note wide">${t('ed.air_start_flight', u.base)}</p>` : null}
      ${air && (!u.base || u.lat != null) ? nbr('ed.alt', u.alt_m, (v) => change((x) => { x.unit[i].alt_m = v; }), 100) : null}
      ${sub ? nbr('ed.depth', u.depth_m, (v) => change((x) => { x.unit[i].depth_m = v; }), 10) : null}
      ${fixed ? null : nbr('ed.speed_kt', u.speed_kt, (v) => change((x) => { x.unit[i].speed_kt = v; }))}
      ${fixed ? null : posBtn(`unit:${i}:goto`, u.goto ? u.goto[0] : null, u.goto ? u.goto[1] : null, 'point', 'ed.goto', () => change((x) => { delete x.unit[i].goto; }))}
      ${nbr('ed.delay', u.delay_min, (v) => change((x) => { x.unit[i].delay_min = v ?? 0; }))}
      ${sel('ed.roe', u.roe || '', [['', t('ed.default')], ['libres', t('btn.roe_free')], ['restreintes', t('btn.roe_tight')], ['tenues', t('btn.roe_hold')]], (v) => change((x) => { x.unit[i].roe = v; }))}
      ${sel('ed.emcon', u.emcon || '', [['', t('ed.default')], ['silence', 'silence'], ['navigation', 'navigation'], ['radars', 'radars'], ['actif', 'actif']], (v) => change((x) => { x.unit[i].emcon = v; }))}
      ${fixed || air ? null : nbr('ed.heading', u.heading, (v) => change((x) => { if (v == null) delete x.unit[i].heading; else x.unit[i].heading = ((v % 360) + 360) % 360; }))}
      ${air && (u.base || u.alert) ? html`<label class="ck wide" title=${t('ed.alert_tip')}><input type="checkbox" checked=${!!u.alert} onChange=${(e) => change((x) => {
        // Lot P42: ground alert at the base (`alert`): no position, patrol, route or destination.
        const y = x.unit[i];
        if (e.target.checked) { y.alert = true; for (const k of ['lat', 'lon', 'patrol', 'route', 'goto']) delete y[k]; } else delete y.alert;
      })} /> ${t('ed.alert')}</label>` : null}
      ${transportRows(u, i, dk)}
      ${storeRows(u, i)}
      ${dk === 'surface' && (u.count || 1) === 1 ? stockRows(u, i, 'unit', 'ed.deck_stock') : null}`;
  };
  const onPlace = (item) => {
    EDPLACE.item = { ...item, side: placeSide, series };
    setPlacing(item);
    tauri.event.emitTo('main', 'editor_pick', { tag: 'new:0:pos', mode: 'point' }).catch(() => {});
  };
  const unitRow = (u, i) => {
      const key = `unit:${i}`;
      const ck = html`<input type="checkbox" class="oob-ck" title=${t('ed.select')} checked=${chosen.has(i)} onChange=${(e) => { const s2 = new Set(chosen); if (e.target.checked) s2.add(i); else s2.delete(i); setSel(s2); }} />`;
      return html`<div class=${`oob-u ${chosen.has(i) ? 'sel' : ''}`}>${ck}${head(key, u.name, `${t(sideOf(u.side) ? 'side.red' : 'side.blue')} · ${u.platform}${(u.count || 1) > 1 ? ` ×${u.count}` : ''}`, () => { change((x) => edDelete(x, [i])); setSel(new Set()); })}
        ${open === key ? html`<div class="grid body">
          ${txt('ed.name', u.name, (v) => change((x) => relabel(x, i, (y) => { y.name = v; })))}
          ${sideSel(u.side, (v) => change((x) => { x.unit[i].side = v; }))}
          <label class="f wide"><span>${t('ed.platform')}</span><span class="row"><input value=${u.platform} onChange=${(e) => change((x) => { x.unit[i].platform = e.target.value; })} />
            <input class="q" placeholder=${t('ed.search')} onInput=${(e) => search('platform')(e.target.value)} /></span></label>
          ${found.what === 'platform' && found.list.length ? html`<div class="found wide">${found.list.map((p) => html`<button onClick=${() => { change((x) => relabel(x, i, (y) => { y.platform = p.key; if (p.hull) { y.name = p.hull; y.count = 1; } else if (!y.name || y.name === t('ed.new_unit')) y.name = p.name; })); setFound({ what: null, list: [] }); }}><b>${p.hull ? `${p.name} ⚓` : p.name}</b><small>${t(DOM_KEY[p.domain] || p.domain)} · ${p.detail} · ${p.key}</small></button>`)}</div>` : null}
          ${hullSel(u, i)}
          ${unitFields(u, i)}
        </div>` : null}</div>`;
    };
    // Lot ED2: the order of battle, side by side then domain by domain, each group folded or not
    // and selected as a whole.
    const units = d.unit || [];
    const oob = [['blue', 0], ['red', 1]].map(([sk, sv]) => {
      const mine = units.map((u, i) => [u, i]).filter(([u]) => sideOf(u.side) === sv);
      const groups = EDOOB_GROUPS.map(([g, label]) => [g, label, mine.filter(([u]) => edGroupOf(u) === g)]).filter((x) => x[2].length);
      const count = (l) => l.reduce((a, [u]) => a + (u.count || 1), 0);
      const fk = (g) => `${sk}:${g}`;
      return html`<div class=${`oob-side ${sk}`}><div class="oob-sh">${t(`side.${sk}`)} <small>${t('ed.oob_count', mine.length, count(mine))}</small></div>
        ${groups.length ? groups.map(([g, label, list]) => {
          const all = list.every(([, i]) => chosen.has(i));
          return html`<div class="oob-g">
            <div class="oob-gh"><input type="checkbox" class="oob-ck" title=${t('ed.select_group')} checked=${all} onChange=${(e) => { const s2 = new Set(chosen); for (const [, i] of list) { if (e.target.checked) s2.add(i); else s2.delete(i); } setSel(s2); }} />
              <button class="oob-fold" onClick=${() => setFold({ ...fold, [fk(g)]: !fold[fk(g)] })}>${fold[fk(g)] ? '▸' : '▾'} ${t(label)} <small>${t('ed.oob_count', list.length, count(list))}</small></button></div>
            ${fold[fk(g)] ? null : list.map(([u, i]) => unitRow(u, i))}</div>`;
        }) : html`<p class="note">${t('ed.oob_empty')}</p>`}</div>`;
    });
    // The selection bar: what applies to all the selected units at once.
    const sameOf = (f) => { const v = selIdx.map((i) => units[i][f] ?? ''); return v.every((x) => x === v[0]) ? v[0] : '*'; };
    const setAll = (f, v) => change((x) => { for (const i of selIdx) { if (v == null || v === '') delete x.unit[i][f]; else x.unit[i][f] = v; } });
    const selBar = selAll ? html`<div class="oob-bar">
      <div class="oob-bh"><b>${t('ed.selected_n', selAll)}</b><button class="mini" onClick=${act.none}>${t('ed.select_none')}</button></div>
      <div class="tools wrap">
        <button onClick=${act.move} title=${t('ed.move_tip')}>${t('ed.move')}</button>
        <button disabled=${!selIdx.length} onClick=${act.dup} title="Ctrl+D">${t('ed.duplicate')}</button>
        <button disabled=${!selIdx.length} onClick=${act.copy} title="Ctrl+C">${t('ed.copy')}</button>
        <button disabled=${!selIdx.length} onClick=${() => setTplName(tplName == null ? '' : null)}>${t('ed.tpl_save')}</button>
        <button class="danger" onClick=${act.del} title=${t('ed.delete_key')}>${t('ed.delete_n', selAll)}</button>
      </div>
      ${tplName != null ? html`<div class="tools"><input class="q" placeholder=${t('ed.tpl_name')} value=${tplName} onInput=${(e) => setTplName(e.target.value)} />
        <button class="prim" disabled=${!tplName.trim()} onClick=${() => { const l = edTemplates().filter((x) => x.name !== tplName.trim()); l.push({ name: tplName.trim(), units: edPack(selIdx.map((i) => units[i])) }); l.sort((a, b) => a.name.localeCompare(b.name)); edTemplatesSet(l); setTplName(null); bumpTpl((n) => n + 1); setMsg(t('ed.tpl_saved', tplName.trim())); }}>${t('ed.save')}</button></div>` : null}
      ${selIdx.length ? html`<div class="grid">
        ${sel('ed.side', sameOf('side') === '*' ? '' : (sideOf(sameOf('side')) ? 'red' : 'blue'), [...(sameOf('side') === '*' ? [['', t('ed.mixed')]] : []), ['blue', t('side.blue')], ['red', t('side.red')]], (v) => { if (v) setAll('side', v); })}
        ${nbr('ed.delay', sameOf('delay_min') === '*' ? null : sameOf('delay_min'), (v) => setAll('delay_min', v ?? 0))}
        ${sel('ed.roe', sameOf('roe') === '*' ? '*' : sameOf('roe'), [...(sameOf('roe') === '*' ? [['*', t('ed.mixed')]] : []), ['', t('ed.default')], ['libres', t('btn.roe_free')], ['restreintes', t('btn.roe_tight')], ['tenues', t('btn.roe_hold')]], (v) => { if (v !== '*') setAll('roe', v); })}
        ${sel('ed.emcon', sameOf('emcon') === '*' ? '*' : sameOf('emcon'), [...(sameOf('emcon') === '*' ? [['*', t('ed.mixed')]] : []), ['', t('ed.default')], ['silence', 'silence'], ['navigation', 'navigation'], ['radars', 'radars'], ['actif', 'actif']], (v) => { if (v !== '*') setAll('emcon', v); })}
      </div>` : null}</div>` : null;
    // Templates of groups (kept in the application, for every scenario) and the clipboard.
    const tpls = edTemplates();
    const tplBox = html`<div class="lab sect">${t('ed.templates')}</div>
      ${tpls.length ? tpls.map((x, k) => html`<div class="ed-tpl"><b>${x.name}</b><small>${t('ed.units_n', x.units.length)}</small>
        <button class="mini" onClick=${() => act.paste(x.units, placeSide)} title=${t('ed.tpl_place_tip')}>${t('ed.place')}</button>
        <button class="del" title=${t('ed.delete')} onClick=${() => { edTemplatesSet(tpls.filter((_, j) => j !== k)); bumpTpl((n) => n + 1); }}>✕</button></div>`)
        : html`<p class="note">${t('ed.tpl_none')}</p>`}
      <p class="note">${t('ed.tpl_where')}</p>
      ${clip && clip.length ? html`<div class="tools"><button onClick=${() => act.paste()} title="Ctrl+V">${t('ed.paste_n', clip.length)}</button></div>` : null}`;
    // Lot P16.6: the domain of a base formation, asked once (a squadron takes a base or a
    // carrier and an altitude).
    const fdom = (k) => {
      if (!k) return null;
      if (!FDOM.has(k)) { FDOM.set(k, null); invoke('editor_search', { what: 'formation', query: k, domain: null }).then((l) => { const r = l.find((x) => x.key === k); FDOM.set(k, r ? r.domain : 'Ground'); redrawPh((n) => n + 1); }).catch(() => {}); }
      return FDOM.get(k);
    };
    // Point 21.1 (03/12/2026): the composition of the base formation, sub-formations unfolded.
    const ftree = (k) => {
      if (!k) return null;
      if (!FTREE.has(k)) { FTREE.set(k, null); invoke('editor_formation_tree', { key: k }).then((l) => { FTREE.set(k, l); redrawPh((n) => n + 1); }).catch(() => FTREE.set(k, [])); }
      const l = FTREE.get(k);
      if (!l || !l.length) return null;
      const line = (x, lvl) => html`<div class=${`ftree-l${x.sub ? ' sub' : ''}`} style=${`padding-left:${lvl * 14}px`}><b>${x.count} ×</b> ${x.sub ? '▸ ' : ''}${x.name}</div>${x.lines.map((y) => line(y, lvl + 1))}`;
      return html`<div class="ftree wide"><div class="lab">${t('ed.composition')}</div>${l.map((x) => line(x, 0))}</div>`;
    };
    // Point 15.5: a check box selects a formation or a base with the units.
    const selCk = (k) => html`<input type="checkbox" class="oob-ck" title=${t('ed.select')} checked=${chosen.has(k)} onChange=${(e) => { const s2 = new Set(chosen); if (e.target.checked) s2.add(k); else s2.delete(k); setSel(s2); }} />`;
    const formRows = (d.formation || []).map((f, i) => {
      const key = `formation:${i}`;
      const sq = fdom(f.formation) === 'Air';
      const ships = (d.unit || []).filter((u) => edDomain(u.platform) === 'surface').map((u) => [u.name, u.name]);
      return html`<div class=${`oob-u ${chosen.has(`f:${i}`) ? 'sel' : ''}`}>${selCk(`f:${i}`)}${head(key, f.name, `${t(sideOf(f.side) ? 'side.red' : 'side.blue')} · ${f.formation}`, () => { change((x) => { x.formation.splice(i, 1); }); setSel(new Set()); })}</div>
        ${open === key ? html`<div class="grid body">
          ${txt('ed.name', f.name, (v) => change((x) => { x.formation[i].name = v; }))}
          ${sideSel(f.side, (v) => change((x) => { x.formation[i].side = v; }))}
          <label class="f wide"><span>${t('ed.formation')}</span><span class="row"><input value=${f.formation} onChange=${(e) => change((x) => { x.formation[i].formation = e.target.value; })} />
            <input class="q" placeholder=${t('ed.search')} onInput=${(e) => search('formation')(e.target.value)} /></span></label>
          ${found.what === 'formation' && found.list.length ? html`<div class="found wide">${found.list.map((p) => html`<button onClick=${() => { FDOM.set(p.key, p.domain); change((x) => { x.formation[i].formation = p.key; if (p.domain !== 'Air') { delete x.formation[i].base; delete x.formation[i].ship; delete x.formation[i].alt_m; } }); setFound({ what: null, list: [] }); }}><b>${p.name}</b><small>${p.detail}</small></button>`)}</div>` : null}
          ${sq ? sel('ed.base', f.base || '', [['', t('ed.no_base')], ...bases], (v) => change((x) => { if (v) { x.formation[i].base = v; delete x.formation[i].ship; } else delete x.formation[i].base; })) : null}
          ${sq && ships.length ? sel('ed.carrier', f.ship || '', [['', t('ed.no_carrier')], ...ships], (v) => change((x) => { if (v) { x.formation[i].ship = v; delete x.formation[i].base; } else delete x.formation[i].ship; })) : null}
          ${ftree(f.formation)}
          ${posBtn(`formation:${i}:pos`, f.lat, f.lon)}
          ${sq && !f.base && !f.ship ? nbr('ed.alt', f.alt_m, (v) => change((x) => { x.formation[i].alt_m = v; }), 100) : null}
          ${nbr('ed.heading', f.heading, (v) => change((x) => { x.formation[i].heading = v ?? 0; }))}
          ${posBtn(`formation:${i}:goto`, f.goto ? f.goto[0] : null, f.goto ? f.goto[1] : null, 'point', 'ed.goto', () => change((x) => { delete x.formation[i].goto; }))}
          ${nbr('ed.speed_kt', f.speed_kt, (v) => change((x) => { x.formation[i].speed_kt = v; }))}
          ${nbr('ed.delay', f.delay_min, (v) => change((x) => { x.formation[i].delay_min = v ?? 0; }))}
          ${sel('ed.roe', f.roe || '', [['', t('ed.default')], ['libres', t('btn.roe_free')], ['restreintes', t('btn.roe_tight')], ['tenues', t('btn.roe_hold')]], (v) => change((x) => { x.formation[i].roe = v; }))}
          ${sel('ed.emcon', f.emcon || '', [['', t('ed.default')], ['silence', 'silence'], ['navigation', 'navigation'], ['radars', 'radars'], ['actif', 'actif']], (v) => change((x) => { x.formation[i].emcon = v; }))}
          <label class="f" title=${t('ed.fnation_hint')}><span>${t('ed.nation')}</span><input value=${f.nation || ''} placeholder="FR, GB, RU…" onChange=${(e) => change((x) => { const v = e.target.value.trim().toUpperCase(); if (v) x.formation[i].nation = v; else delete x.formation[i].nation; })} /></label>
          <div class="lab sect wide">${t('ed.replace')}<button class="mini" onClick=${() => change((x) => { (x.formation[i].replace ||= []).push(['', '']); })}>${t('ed.add')}</button></div>
          ${(f.replace || []).map((r, j) => html`<span class="f wide"><span>${t('ed.replace_pair')}</span><span class="row">
            <input value=${r[0]} placeholder=${t('ed.replace_from')} onChange=${(e) => change((x) => { x.formation[i].replace[j][0] = e.target.value.trim(); })} />
            <input value=${r[1]} placeholder=${t('ed.replace_to')} onChange=${(e) => change((x) => { x.formation[i].replace[j][1] = e.target.value.trim(); })} />
            <button class="del" title=${t('ed.delete')} onClick=${() => change((x) => { x.formation[i].replace.splice(j, 1); })}>✕</button></span></span>`)}
        </div>` : null}`;
    });
    const baseRows = (d.base || []).map((b, i) => {
      const key = `base:${i}`;
      return html`<div class=${`oob-u ${chosen.has(`b:${i}`) ? 'sel' : ''}`}>${selCk(`b:${i}`)}${head(key, b.name, `${fmtNum(b.lat, 3)}° ${fmtNum(b.lon, 3)}°`, () => { change((x) => { x.base.splice(i, 1); }); setSel(new Set()); })}</div>
        ${open === key ? html`<div class="grid body">${txt('ed.name', b.name, (v) => change((x) => { x.base[i].name = v; }))}${posBtn(`base:${i}:pos`, b.lat, b.lon)}
          ${nbr('ed.elevation', b.elevation_m, (v) => change((x) => { x.base[i].elevation_m = v ?? 0; }))}
          ${nbrTip('ed.fuel_kg', 'ed.fuel_kg_tip', b.fuel_kg, (v) => change((x) => { if (v == null || v < 0) delete x.base[i].fuel_kg; else x.base[i].fuel_kg = v; }), { step: 1000, min: 0, ph: 'ed.fuel_kg_default' })}
          ${stockRows(b, i)}</div>` : null}`;
    });
    const add = (arr, item) => change((x) => { (x[arr] ||= []).push(item); setOpen(`${arr}:${x[arr].length - 1}`); });
    const setSer = (v) => { setSeries(v); if (EDPLACE.item) EDPLACE.item.series = v; };
    body = html`<${EdCatalogue} onPlace=${onPlace} placeSide=${placeSide} setPlaceSide=${setPlaceSide} series=${series} setSeries=${setSer} placing=${placing} />
      <div>${placing ? html`<div class="cat-stop"><button class="mini" onClick=${() => { EDPLACE.item = null; EDPASTE.what = null; setPlacing(null); tauri.event.emitTo('main', 'editor_cancel', {}).catch(() => {}); }}>${t('ed.place_stop')}</button></div>` : null}</div>
      <div class="ed-sec">${tplBox}</div>
      <div class="ed-sec"><div class="lab sect">${t('ed.oob')}<span class="oob-tools"><label class="ck" title=${t('ed.ranges_tip')}><input type="checkbox" checked=${showRange} onChange=${(e) => { setShowRange(e.target.checked); OPTS.write('ed_ranges', e.target.checked ? '1' : '0'); }} />${t('ed.ranges')}</label>
        <button class="mini" title=${t('ed.ruler_tip')} onClick=${() => tauri.event.emitTo('main', 'menu', 'act:ruler').catch(() => {})}>${t('ed.ruler')}</button><button class="mini" onClick=${act.all} title="Ctrl+A">${t('ed.select_all')}</button><button class="mini" onClick=${() => add('unit', { name: t('ed.new_unit'), platform: '', side: placeSide, count: 1, delay_min: 0 })}>${t('ed.add')}</button></span></div>
      ${selBar}${oob}</div>
      <div class="ed-sec"><div class="lab sect">${t('ed.formations')}<button class="mini" onClick=${() => add('formation', { name: t('ed.new_formation'), formation: '', side: 'blue', lat: 54.5, lon: 19.5, heading: 0, delay_min: 0, replace: [] })}>${t('ed.add')}</button></div>${formRows}</div>
      <div class="ed-sec"><div class="lab sect">${t('ed.bases')}<button class="mini" onClick=${() => add('base', { name: t('ed.new_base'), lat: 54.5, lon: 19.5, elevation_m: 0 })}>${t('ed.add')}</button></div>${baseRows}</div>`;
  } else if (tab === 'map') {
    // Lot ED3: what is drawn on the map besides units: routes flown by the patrols, minefields,
    // GNSS and satellite-communications jamming zones. Each is drawn with the mouse.
    const sp = d.space || {};
    const ptsOf = (n) => (n ? t('ed.wx_points', n) : t('ed.none'));
    const disc = (tag, c, r) => html`<span class="f pos"><span>${t('ed.zone')}</span><button onClick=${() => pick(tag, 'zone')}>${t('ed.pick')}</button><small>${c ? `${fmtNum(c[0], 3)}° ${fmtNum(c[1], 3)}° · ${fmtNum(r || 0, 1)} km` : t('ed.none')}</small></span>`;
    const routes = (d.route || []).map((r, i) => {
      const key = `route:${i}`, used = (d.unit || []).filter((u) => u.patrol === r.name || u.route === r.name).length;
      return html`${head(key, r.name, `${ptsOf((r.points || []).length)} · ${t('ed.route_used', used)}`, () => change((x) => { const n = x.route[i].name; x.route.splice(i, 1); for (const u of x.unit || []) { if (u.patrol === n) delete u.patrol; if (u.route === n) delete u.route; } }))}
        ${open === key ? html`<div class="grid body">
          ${txt('ed.name', r.name, (v) => change((x) => { const old = x.route[i].name; x.route[i].name = v; for (const u of x.unit || []) { if (u.patrol === old) u.patrol = v; if (u.route === old) u.route = v; } }))}
          <span class="f pos"><span>${t('ed.route_line')}</span><button onClick=${() => pick(`route:${i}:points`, 'line')}>${t('ed.pick')}</button><small>${ptsOf((r.points || []).length)}</small></span>
          <p class="note wide">${t('ed.route_note')}</p>
        </div>` : null}`;
    });
    const mines = (d.minefield || []).map((m, i) => {
      const key = `minefield:${i}`;
      return html`${head(key, `${t('ed.minefield')} ${i + 1}`, `${t(sideOf(m.side) ? 'side.red' : 'side.blue')} · ${m.weapon ? m.weapon.replace('dbs:munition:', '') : '—'} × ${m.count || 0}`, () => change((x) => { x.minefield.splice(i, 1); }))}
        ${open === key ? html`<div class="grid body">
          ${sideSel(m.side, (v) => change((x) => { x.minefield[i].side = v; }))}
          ${nbr('ed.mine_count', m.count, (v) => change((x) => { x.minefield[i].count = Math.max(1, v || 1); }))}
          ${disc(`minefield:${i}:disc`, m.lat != null ? [m.lat, m.lon] : null, m.radius_km)}
          ${radius(m.lat != null ? m : null, (v) => change((x) => { x.minefield[i].radius_km = v || 1; }))}
          <label class="f wide"><span>${t('ed.mine_weapon')}</span><span class="row"><input value=${m.weapon || ''} onChange=${(e) => change((x) => { x.minefield[i].weapon = e.target.value; })} />
            <input class="q" placeholder=${t('ed.search')} onInput=${(e) => search('weapon')(e.target.value)} /></span></label>
          ${found.what === 'weapon' && found.list.length ? html`<div class="found wide">${found.list.map((w) => html`<button onClick=${() => { change((x) => { x.minefield[i].weapon = w.key; }); setFound({ what: null, list: [] }); }}><b>${w.name}</b><small>${w.detail} · ${w.key}</small></button>`)}</div>` : null}
          ${nbr('ed.mine_ship_count', m.ship_count, (v) => change((x) => { if (v == null || v < 1) delete x.minefield[i].ship_count; else x.minefield[i].ship_count = Math.min(10, Math.round(v)); }))}
          ${nbr('ed.mine_moored', m.moored_depth_m, (v) => change((x) => { if (v == null || v <= 0) delete x.minefield[i].moored_depth_m; else x.minefield[i].moored_depth_m = Math.min(50, Math.max(2, v)); }))}
          <label class="ck wide" title=${t('ed.mine_own_risk_hint')}><input type="checkbox" checked=${!!m.own_risk} onChange=${(e) => change((x) => { if (e.target.checked) x.minefield[i].own_risk = true; else delete x.minefield[i].own_risk; })} />${t('ed.mine_own_risk')}</label>
          <p class="note wide">${t('ed.mine_note')}</p>
        </div>` : null}`;
    });
    // Registry 26.41 (second step): channels through the mines ([[mine_channel]]): a side's
    // line of at least two points, its width, the other sides that know it.
    const chans = (d.mine_channel || []).map((m, i) => {
      const key = `mine_channel:${i}`;
      const setC = (fn) => change((x) => { fn(x.mine_channel[i]); });
      const other = sideOf(m.side) ? 'blue' : 'red';
      return html`${head(key, `${t('ed.channel')} ${i + 1}`, `${t(sideOf(m.side) ? 'side.red' : 'side.blue')} · ${ptsOf((m.points || []).length)} · ${fmtNum(m.width_m || 0, 0)} m`, () => change((x) => { x.mine_channel.splice(i, 1); if (!x.mine_channel.length) delete x.mine_channel; }))}
        ${open === key ? html`<div class="grid body">
          ${sideSel(m.side, (v) => setC((q) => { q.side = v; q.known_by = (q.known_by || []).filter((k) => sideOf(k) !== sideOf(v)); if (!q.known_by.length) delete q.known_by; }))}
          <span class="f pos"><span>${t('ed.channel_line')}</span><button onClick=${() => pick(`mine_channel:${i}:points`, 'line')}>${t('ed.pick')}</button><small>${ptsOf((m.points || []).length)}</small></span>
          ${nbr('ed.channel_width', m.width_m, (v) => setC((q) => { q.width_m = Math.min(5000, Math.max(50, v || 50)); }), 50)}
          <label class="ck" title=${t('ed.channel_known_hint')}><input type="checkbox" checked=${(m.known_by || []).some((k) => sideOf(k) === sideOf(other))} onChange=${(e) => setC((q) => { if (e.target.checked) q.known_by = [other]; else delete q.known_by; })} />${t('ed.channel_known')}</label>
          <p class="note wide">${t('ed.channel_note')}</p>
        </div>` : null}`;
    });
    const jams = (arr, list, gnss) => list.map((z, i) => {
      const key = `space.${arr}:${i}`, r = gnss ? z.radius_ground_km : z.radius_km;
      const setJ = (fn) => change((x) => { fn(x.space[arr][i]); });
      return html`${head(key, z.name, z.center ? `${fmtNum(r || 0, 0)} km` : t('ed.none'), () => change((x) => { x.space[arr].splice(i, 1); }))}
        ${open === key ? html`<div class="grid body">
          ${txt('ed.name', z.name, (v) => setJ((q) => { q.name = v; }))}
          ${disc(`space.${arr}:${i}:disc`, z.center, r)}
          ${gnss ? nbr('ed.jam_ground', z.radius_ground_km, (v) => setJ((q) => { q.radius_ground_km = v || 1; })) : nbr('ed.radius', z.radius_km, (v) => setJ((q) => { q.radius_km = v || 1; }))}
          ${gnss ? nbr('ed.jam_air', z.radius_air_km, (v) => setJ((q) => { if (v) q.radius_air_km = v; else delete q.radius_air_km; })) : null}
          ${gnss ? nbr('ed.jam_spoof', z.spoof_km, (v) => setJ((q) => { if (v) q.spoof_km = v; else delete q.spoof_km; }), 0.1) : null}
        </div>` : null}`;
    });
    const addTo = (fn, key) => change((x) => { const k = fn(x); setOpen(`${key}:${k}`); });
    body = html`<p class="note">${t('ed.map_note')}</p>
      <div class="lab sect">${t('ed.routes')}<button class="mini" onClick=${() => addTo((x) => { (x.route ||= []).push({ name: `${t('ed.route')} ${x.route.length + 1}`, points: [] }); return x.route.length - 1; }, 'route')}>${t('ed.add')}</button></div>
      ${routes.length ? routes : html`<div class="empty">${t('ed.no_route')}</div>`}
      <div class="lab sect">${t('ed.minefields')}<button class="mini" onClick=${() => addTo((x) => { (x.minefield ||= []).push({ side: placeSide, weapon: '', lat: null, lon: null, radius_km: 3, count: 20 }); return x.minefield.length - 1; }, 'minefield')}>${t('ed.add')}</button></div>
      ${mines.length ? mines : html`<div class="empty">${t('ed.no_minefield')}</div>`}
      <div class="lab sect">${t('ed.channels')}<button class="mini" onClick=${() => addTo((x) => { (x.mine_channel ||= []).push({ side: placeSide, points: [], width_m: 500 }); return x.mine_channel.length - 1; }, 'mine_channel')}>${t('ed.add')}</button></div>
      ${chans.length ? chans : html`<div class="empty">${t('ed.no_channel')}</div>`}
      <div class="lab sect">${t('ed.gnss_zones')}<button class="mini" onClick=${() => addTo((x) => { const q = ((x.space ||= {}).gnss_zone ||= []); q.push({ name: `GNSS ${q.length + 1}`, center: null, radius_ground_km: 50 }); return q.length - 1; }, 'space.gnss_zone')}>${t('ed.add')}</button></div>
      ${jams('gnss_zone', sp.gnss_zone || [], true)}
      <div class="lab sect">${t('ed.satcom_zones')}<button class="mini" onClick=${() => addTo((x) => { const q = ((x.space ||= {}).satcom_zone ||= []); q.push({ name: `SATCOM ${q.length + 1}`, center: null, radius_km: 50 }); return q.length - 1; }, 'space.satcom_zone')}>${t('ed.add')}</button></div>
      ${jams('satcom_zone', sp.satcom_zone || [], false)}
      <p class="note">${t('ed.jam_note')}</p>`;
  } else if (tab === 'objectives') {
    const rows = (d.objective || []).map((o, i) => {
      const key = `objective:${i}`;
      const zoneKind = ['tenir', 'prendre', 'interdire', 'detruire', 'neutraliser'].includes(o.kind);
      return html`${head(key, o.name, `${t(sideOf(o.side) ? 'side.red' : 'side.blue')} · ${t(`ed.obj_${o.kind}`)} · ${t('deb.value', fmtNum(o.value ?? 1))}`, () => change((x) => { x.objective.splice(i, 1); }))}
        ${open === key ? html`<div class="grid body">
          ${txt('ed.name', o.name, (v) => change((x) => { x.objective[i].name = v; }))}
          ${sideSel(o.side, (v) => change((x) => { x.objective[i].side = v; }))}
          ${sel('ed.kind', o.kind, OBJ_KINDS.map((k) => [k, t(`ed.obj_${k}`)]), (v) => change((x) => {
            const y = x.objective[i];
            y.kind = v;
            // Point 27.38: « interdire » without domains is always met; it starts with all four.
            if (v === 'interdire' && !(y.domains || []).length) y.domains = [...DOMS];
            if (v !== 'interdire') delete y.allowed;
          }))}
          ${zoneKind ? zoneBtns(`objective:${i}:zone`, o.zone) : null}
          ${zoneKind ? radius(circleOf(o.zone), (v) => change((x) => { x.objective[i].zone.radius_km = v || 1; })) : null}
          ${o.kind === 'interdire' ? html`<span class="f wide"><span>${t('ed.domains')}</span><span class="row">${DOMS.map((k) => html`<label class="ck"><input type="checkbox" checked=${(o.domains || []).includes(k)} onChange=${(e) => change((x) => { const l = new Set(x.objective[i].domains || []); if (e.target.checked) l.add(k); else l.delete(k); x.objective[i].domains = [...l]; })} />${t(`ed.dom_${k}`)}</label>`)}</span></span>` : null}
          ${o.kind === 'proteger' ? html`<span class="f wide"><span>${t('ed.units')}</span><span class="row wrap">${unitLabels(d, sideOf(o.side)).map((n) => html`<label class="ck"><input type="checkbox" checked=${(o.units || []).includes(n)} onChange=${(e) => change((x) => { const l = new Set(x.objective[i].units || []); if (e.target.checked) l.add(n); else l.delete(n); x.objective[i].units = [...l]; })} />${n}</label>`)}</span></span>` : null}
          ${o.kind === 'detruire' || o.kind === 'neutraliser' ? html`<span class="f wide" title=${t('ed.obj_platforms_hint')}><span>${t('ed.obj_platforms')}</span><span class="row wrap">
            ${(o.platforms || []).map((k, j) => html`<span class="chip">${k}<button class="del" title=${t('ed.delete')} onClick=${() => change((x) => { x.objective[i].platforms.splice(j, 1); })}>✕</button></span>`)}
            <input class="q" placeholder=${t('ed.search')} onInput=${(e) => search('platform')(e.target.value)} /></span></span>
            ${found.what === 'platform' && found.list.length ? html`<div class="found wide">${found.list.map((p) => html`<button onClick=${() => { change((x) => { const l = (x.objective[i].platforms ||= []); if (!l.includes(p.key)) l.push(p.key); }); setFound({ what: null, list: [] }); }}><b>${p.name}</b><small>${t(DOM_KEY[p.domain] || p.domain)} · ${p.key}</small></button>`)}</div>` : null}` : null}
          ${o.kind === 'durer' ? nbr('ed.until_min', o.until_min, (v) => change((x) => { x.objective[i].until_min = v; })) : null}
          ${o.kind === 'interdire' ? html`<span title=${t('ed.obj_allowed_hint')}>${nbr('ed.obj_allowed', o.allowed ?? 0, (v) => change((x) => { const n = Math.max(0, Math.round(v || 0)); if (n) x.objective[i].allowed = n; else delete x.objective[i].allowed; }))}</span>` : null}
          ${nbr('ed.value', o.value ?? 1, (v) => change((x) => { x.objective[i].value = v ?? 1; }))}
          ${nbr('ed.phase', o.phase ?? 1, (v) => change((x) => { x.objective[i].phase = Math.max(1, v || 1); }))}
        </div>` : null}`;
    });
    body = html`<div class="lab sect">${t('ed.objectives')}<button class="mini" onClick=${() => change((x) => { (x.objective ||= []).push({ side: 'blue', name: t('ed.new_objective'), kind: 'tenir', zone: null, domains: [], platforms: [], units: [], value: 1, phase: 1 }); setOpen(`objective:${x.objective.length - 1}`); })}>${t('ed.add')}</button></div>
      ${rows.length ? rows : html`<div class="empty">${t('ed.no_objective')}</div>`}`;
  } else if (tab === 'missions') {
    // Lot P10.98: resupply between two bases of the scenario, with what each rotation carries
    // (chosen in the stock of the base of departure).
    const baseNames = (d.base || []).map((b) => [b.name, b.name]);
    const resupplyRows = (m, i) => {
      const src = (d.base || []).find((b) => b.name === m.from);
      const loadOf = (k) => ((m.load || []).find((x) => x.weapon === k) || {}).count || 0;
      const setLoad = (k, v) => change((x) => { const l = (x.mission[i].load ||= []).filter((y) => y.weapon !== k); if (v > 0) l.push({ weapon: k, count: v }); x.mission[i].load = l; });
      return html`${sel('ed.from', m.from || '', [['', '—'], ...baseNames], (v) => change((x) => { x.mission[i].from = v; x.mission[i].load = []; }))}
        ${sel('ed.to', m.to || '', [['', '—'], ...baseNames.filter(([n]) => n !== m.from)], (v) => change((x) => { x.mission[i].to = v; }))}
        <label class="ck"><input type="checkbox" checked=${!!m.repeat} onChange=${(e) => change((x) => { x.mission[i].repeat = e.target.checked; })} />${t('log.repeat')}</label>
        <div class="lab sect wide">${t('ed.load')}</div>
        ${src && (src.stock || []).length ? src.stock.map((st) => nbr(`${st.weapon.replace('dbs:munition:', '')} (≤ ${st.count})`, loadOf(st.weapon), (v) => setLoad(st.weapon, Math.max(0, Math.min(st.count, v || 0)))))
          : html`<span class="hint wide">${t('log.empty_stock')}</span>`}`;
    };
    const rows = (d.mission || []).map((m0, i) => {
      // Point 26.15: an alias of the loader (cap, aew, tanker…) is shown under its canonical kind.
      const m = { ...m0, kind: edMisKind(m0.kind) };
      const key = `mission:${i}`;
      const others = (d.mission || []).filter((_, j) => j !== i).map((x) => [x.name, x.name]);
      return html`${head(key, m.name, `${t(sideOf(m.side) ? 'side.red' : 'side.blue')} · ${t(`ed.mis_${m.kind}`)} · ${(m.units || []).length} ${t('ed.units_short')}`, () => change((x) => { x.mission.splice(i, 1); }))}
        ${open === key ? html`<div class="grid body">
          ${txt('ed.name', m.name, (v) => change((x) => {
            // Point 7.4: the other missions name this one (escort, chain, linked cancellation).
            const old = x.mission[i].name;
            for (const y of x.mission) { if (y.lead === old) y.lead = v; if (y.after === old) y.after = v; if (y.cancel_with === old) y.cancel_with = v; if (y.supported === old) y.supported = v; }
            x.mission[i].name = v;
          }))}
          ${sideSel(m.side, (v) => change((x) => { x.mission[i].side = v; }))}
          ${sel('ed.kind', m.kind, MIS_KINDS.map((k) => [k, t(`ed.mis_${k}`)]), (v) => change((x) => {
            const y = x.mission[i];
            y.kind = v; if (MIS_LAND.includes(v)) delete y.zone;
            // Lot P42: keys the loader refuses on another kind go with the old one.
            if (v !== 'frappe') for (const k of ED_STANDOFF_KEYS) delete y[k];
            if (v !== 'soutien-electronique') delete y.axis;
            if (!ED_STANDING.includes(v)) delete y.on_station;
          }))}
          ${m.kind === 'ravitaillement' ? resupplyRows(m, i) : m.kind === 'convoi' ? null : MIS_LAND.includes(m.kind) ? edLand(m, i, change, nbr, posBtn, pick, sel, others, fallbackBtns) : m.kind !== 'escorte' ? zoneBtns(`mission:${i}:zone`, m.zone) : sel('ed.lead', m.lead || '', [['', '—'], ...others], (v) => change((x) => { x.mission[i].lead = v; }))}
          ${m.kind !== 'escorte' && m.kind !== 'ravitaillement' && m.kind !== 'convoi' && !MIS_LAND.includes(m.kind) && m.zone ? radius(circleOf(m.zone), (v) => change((x) => { x.mission[i].zone.radius_km = v || 1; })) : null}
          ${edNaval(m, i, change, nbr, posBtn, pick)}
          ${m.kind === 'escorte' ? html`<label class="ck" title=${t('fp.escort_jam_hint')}><input type="checkbox" checked=${!!m.escort_jam} onChange=${(e) => change((x) => { if (e.target.checked) x.mission[i].escort_jam = true; else delete x.mission[i].escort_jam; })} /> ${t('fp.escort_jam')}</label>` : null}
          ${MIS_AIR.includes(m.kind) ? nbr('ed.alt', m.alt, (v) => change((x) => { x.mission[i].alt = v; }), 100) : null}
          ${m.kind === 'soutien-electronique' ? html`${[['ews.speed', 'speed_kt', 10], ['ews.ed_start', 'start_min', 5], ['ews.ed_end', 'end_min', 15]].map(([l, k, st]) => nbr(l, m[k], (v) => change((x) => { if (v == null) delete x.mission[i][k]; else x.mission[i][k] = v; }), st))}
            ${edAxis(m, i, change, pick)}` : null}
          ${ED_STANDING.includes(m.kind) || m.on_station != null ? nbrTip('ed.on_station', 'ed.on_station_tip', m.on_station, (v) => change((x) => { if (v == null || v < 1) delete x.mission[i].on_station; else x.mission[i].on_station = Math.min(12, Math.round(v)); }), { min: 1, max: 12 }) : null}
          ${m.kind === 'frappe' || m.standoff != null ? edStandoff(m, i, change, nbrTip, sel) : null}
          ${m.kind === 'frappe' ? html`<span class="f wide" title=${t('ed.strike_domains_hint')}><span>${t('ed.domains')}</span><span class="row">${DOMS.map((k) => html`<label class="ck"><input type="checkbox" checked=${(m.domains || []).includes(k)} onChange=${(e) => change((x) => { const l = new Set(x.mission[i].domains || []); if (e.target.checked) l.add(k); else l.delete(k); x.mission[i].domains = [...l]; })} />${t(`ed.dom_${k}`)}</label>`)}</span></span>` : null}
          ${MIS_AIR.includes(m.kind) || m.kind === 'reconnaissance' || (m.waypoints || []).length ? edWaypoints(m, i, change, pick) : null}
          ${m.kind === 'freinage' ? fallbackBtns(i, m.fallback) : null}
          <span class="f wide"><span>${t('ed.units')}</span><span class="row wrap">${unitLabels(d, sideOf(m.side)).map((n) => html`<label class="ck"><input type="checkbox" checked=${(m.units || []).includes(n)} onChange=${(e) => change((x) => { const l = new Set(x.mission[i].units || []); if (e.target.checked) l.add(n); else l.delete(n); x.mission[i].units = [...l]; })} />${n}</label>`)}</span></span>
          ${nbr('ed.delay', m.delay_min || null, (v) => change((x) => { if (v > 0) x.mission[i].delay_min = v; else delete x.mission[i].delay_min; }))}
          ${edLinks(d, m, i, change, nbr, sel)}
          ${edPlan(m, i, change, nbr)}
          ${MIS_AIR.includes(m.kind) || m.kind === 'reconnaissance' || ED_AL_MISSION.some(([k]) => m[k] != null) || m.loadout ? html`<${EdAirLog} key=${`eal${i}`} d=${d} m=${m} i=${i} change=${change} />` : null}
        </div>` : null}`;
    });
    body = html`<div class="lab sect">${t('ed.missions')}<button class="mini" onClick=${() => change((x) => { (x.mission ||= []).push({ side: 'blue', name: `M-${(x.mission || []).length + 1}`, kind: 'patrouille-aerienne', zone: null, units: [], domains: [] }); setOpen(`mission:${x.mission.length - 1}`); })}>${t('ed.add')}</button></div>
      ${rows.length ? rows : html`<div class="empty">${t('ed.no_mission')}</div>`}
      ${edGroups(d, change, sel)}
      ${edPlanned(d, change, sel)}
      ${edBatteries(d, change, sel)}`;
  } else if (tab === 'command') {
    const aiOf = (side) => (d.ai || []).find((a) => sideOf(a.side) === side);
    const setAi = (side, f) => change((x) => {
      x.ai ||= [];
      let a = x.ai.find((y) => sideOf(y.side) === side);
      // Point 27.50: a side given back to the AI gets the settings it had (intelligence included).
      if (!a) { a = EDAI_STASH[side] ? structuredClone(EDAI_STASH[side]) : { side: side ? 'red' : 'blue', doctrine: side ? 'russie' : 'otan', profile: 'prudent', difficulty: 'veteran', intel: [] }; x.ai.push(a); }
      f(a, x);
    });
    const toPlayer = (side) => {
      const a = aiOf(side);
      const n = a ? (a.intel || []).length : 0;
      if (n && !window.confirm(t('ed.ai_drop_confirm', n))) return;
      if (a) EDAI_STASH[side] = structuredClone(a);
      change((x) => { x.ai = (x.ai || []).filter((y) => sideOf(y.side) !== side); if (!x.ai.length) delete x.ai; });
    };
    // Point 27.49: the order delays are one setting of the scenario, kept on the [[command]] line
    // that already has them (else on the first line, else on a line of the player's side); a line
    // left with nothing but its side is removed.
    const cmdOf = (side) => (d.command || []).find((c) => sideOf(c.side) === side) || {};
    const delays = ((d.command || []).find((c) => c.delays) || {}).delays || 'none';
    const tidy = (x) => { x.command = (x.command || []).filter((c) => c.post || c.delays || c.reflexes != null); if (!x.command.length) delete x.command; };
    const setDelays = (v) => change((x) => {
      const list = (x.command ||= []);
      const holder = list.find((c) => c.delays) || list[0];
      for (const c of list) delete c.delays;
      if (v && v !== 'none') {
        if (holder) holder.delays = v;
        else { const side = (x.ai || []).some((a) => sideOf(a.side) === 0) ? 'red' : 'blue'; list.push({ side, delays: v }); }
      }
      tidy(x);
    });
    // Point 27.48: command post and tactical reflexes of each side.
    const setCmd = (side, k, v) => change((x) => {
      const list = (x.command ||= []);
      let c = list.find((y) => sideOf(y.side) === side);
      if (!c) { c = { side: side ? 'red' : 'blue' }; list.push(c); }
      if (v == null || v === '') delete c[k]; else c[k] = v;
      tidy(x);
    });
    // Point 27.48: the AI's initial intelligence on the enemy ([[ai.intel]]): estimated groups.
    const intelRows = (side, a) => html`<div class="lab sect wide">${t('ed.intel')}<button class="mini" onClick=${() => setAi(side, (y) => { (y.intel ||= []).push({ lat: null, lon: null, domain: 'surface', count: 1, error_km: 10 }); })}>${t('ed.add')}</button></div>
      ${(a.intel || []).length ? a.intel.map((g, k) => html`<span class="f wide"><span>${t('ed.intel_group', k + 1)}</span><span class="row wrap">
        <button onClick=${() => pick(`intel:${side}_${k}:pos`, 'point')}>${t('ed.pick')}</button><small>${g.lat != null ? `${fmtNum(g.lat, 3)}° ${fmtNum(g.lon, 3)}°` : t('ed.none')}</small>
        <select value=${g.domain || 'surface'} onChange=${(e) => setAi(side, (y) => { y.intel[k].domain = e.target.value; })}>${DOMS.map((x) => html`<option value=${x}>${t(`ed.dom_${x}`)}</option>`)}</select>
        <input type="number" min="1" step="1" title=${t('ed.intel_count')} value=${g.count ?? 1} onChange=${(e) => setAi(side, (y) => { y.intel[k].count = Math.max(1, Math.round(Number(e.target.value) || 1)); })} />
        <input type="number" min="0" step="1" title=${t('ed.intel_error')} value=${g.error_km ?? 10} onChange=${(e) => setAi(side, (y) => { y.intel[k].error_km = Math.max(0, Number(e.target.value) || 0); })} />
        <button class="del" title=${t('ed.delete')} onClick=${() => setAi(side, (y) => { y.intel.splice(k, 1); })}>✕</button></span></span>`) : html`<p class="note wide">${t('ed.intel_none')}</p>`}`;
    body = html`${[0, 1].map((side) => { const a = aiOf(side); const c = cmdOf(side); return html`<div class="lab sect">${t(side ? 'side.red' : 'side.blue')}</div><div class="grid">
        ${sel('ed.commander', a ? 'ai' : 'player', [['player', t(side ? 'ed.scripted' : 'ed.player')], ['ai', t('ed.ai')]], (v) => (v === 'ai' ? setAi(side, () => {}) : toPlayer(side)))}
        ${a ? sel('ed.doctrine', a.doctrine, [['otan', 'OTAN'], ['russie', t('ed.russia')]], (v) => setAi(side, (y) => { y.doctrine = v; })) : null}
        ${a ? sel('ed.profile', a.profile || 'prudent', [['prudent', t('ed.prof_prudent')], ['agressif', t('ed.prof_agressif')], ['methodique', t('ed.prof_methodique')], ['opportuniste', t('ed.prof_opportuniste')]], (v) => setAi(side, (y) => { y.profile = v; })) : null}
        ${a ? sel('ed.difficulty', a.difficulty || 'veteran', [['recrue', t('ed.diff_recrue')], ['veteran', t('ed.diff_veteran')], ['expert', t('ed.diff_expert')]], (v) => setAi(side, (y) => { y.difficulty = v; })) : null}
        ${sel('ed.post', c.post || '', [['', t('ed.post_none')], ...(c.post && !unitLabels(d, side).includes(c.post) ? [[c.post, `${c.post} ?`]] : []), ...unitLabels(d, side).map((n) => [n, n])], (v) => setCmd(side, 'post', v))}
        <label class="f" title=${t('ed.reflexes_hint')}><span>${t('ed.reflexes')}</span><select value=${triVal(c.reflexes)} onChange=${(e) => setCmd(side, 'reflexes', e.target.value === '' ? null : e.target.value === 'true')}>
          <option value="">${t('tac.default_on')}</option><option value="true">${t('tac.on')}</option><option value="false">${t('tac.off')}</option></select></label>
        ${a ? html`<span class="f wide" title=${t('ed.ai_domains_hint')}><span>${t('ed.ai_domains')}</span><span class="row">${['air', 'mer', 'terre'].map((k) => html`<label class="ck"><input type="checkbox" checked=${!(a.domains || []).length || (a.domains || []).some((x) => (x === 'sea' ? 'mer' : x === 'land' ? 'terre' : x) === k)} onChange=${(e) => setAi(side, (y) => {
          // Registry 26.41: the components the AI commands (all when none is listed).
          const norm = (x) => (x === 'sea' ? 'mer' : x === 'land' ? 'terre' : x);
          const cur = new Set((y.domains || []).length ? y.domains.map(norm) : ['air', 'mer', 'terre']);
          if (e.target.checked) cur.add(k); else cur.delete(k);
          const l = ['air', 'mer', 'terre'].filter((z) => cur.has(z));
          if (l.length === 3 || !l.length) delete y.domains; else y.domains = l;
        })} />${t(`ed.ai_dom_${k}`)}</label>`)}</span></span>
        <label class="f" title=${t('ed.ai_nations_hint')}><span>${t('ed.ai_nations')}</span><input value=${(a.nations || []).join(', ')} onChange=${(e) => setAi(side, (y) => { const l = e.target.value.split(/[\s,;]+/).map((z) => z.trim().toUpperCase()).filter(Boolean); if (l.length) y.nations = l; else delete y.nations; })} /></label>` : null}
        ${a ? intelRows(side, a) : null}
      </div>`; })}
      <div class="lab sect">${t('ed.orders')}</div><div class="grid">
        ${sel('opt.delays', delays, [['none', t('opt.delays_none')], ['simplified', t('opt.delays_simplified')], ['realistic', t('opt.delays_realistic')]], setDelays)}
      </div><p class="note">${t('ed.command_note')}</p>
      ${edSideAirLog(d, change)}
      ${edDoctrines(d, change, sel, nbr)}
      ${edGeopolitics(d, change, sel, nbr, txt, pick)}`;
  } else {
    const files = scen ? scen.entries.filter((e) => !e.builtin && e.summary) : [];
    body = html`<div class="grid">${txt('ed.file', doc.file, (v) => setDoc((x) => ({ ...x, file: v })), true)}</div>
      <p class="note">${scen ? t('home.folder', scen.folder) : ''}</p>
      <div class="tools"><button onClick=${() => invoke('editor_check', { data: d }).then(setCheck).catch((e) => setMsg(`${t('ui.error')} ${e}`))}>${t('ed.check')}</button>
        <button class="prim" onClick=${() => invoke('editor_save', { data: d, file: doc.file }).then((r) => { setDoc((x) => ({ ...x, id: r.id, file: r.file })); setCheck(r.check); setDirty(false); setMsg(t('ed.saved', r.file)); invoke('sim_scenarios').then(setScen).catch(() => {}); }).catch((e) => setMsg(`${t('ui.error')} ${e}`))}>${t('ed.save')}</button>
        <button title=${t('ed.save_template_hint')} onClick=${() => invoke('editor_template_save', { data: d, file: doc.file.replace(/\.toml$/i, '') + '-modele.toml' }).then((r) => { setCheck(r.check); setMsg(t('ed.template_saved', r.file)); refreshTpls(); }).catch((e) => setMsg(`${t('ui.error')} ${e}`))}>${t('ed.save_template')}</button>
        <button disabled=${!doc.id || dirty || (check && !check.ok)} onClick=${() => tauri.event.emitTo('main', 'editor_test', doc.id).catch(() => {})}>${t('ed.test')}</button></div>
      ${check ? html`<p class=${check.ok ? 'ok' : 'bad'}>${check.ok ? t('ed.check_ok', check.units) : check.message}</p>` : null}
      ${check && check.homeless && check.homeless.length ? html`<p class="bad">${t('ed.homeless', check.homeless.join(', '))}</p>` : null}
      ${check && check.warnings && check.warnings.length ? check.warnings.map((w) => html`<p class="bad">${tm(w)}</p>`) : null}
      <div class="lab sect">${t('ed.open')}</div>
      <div class="tools"><button onClick=${() => { load(null); setWizard(true); }}>${t('wiz.open')}</button><button onClick=${() => load(null)}>${t('ed.new_blank')}</button>
        <select onChange=${(e) => { if (e.target.value) load(e.target.value); e.target.value = ''; }}><option value="">${t('ed.open_choose')}</option>
          ${scen ? scen.entries.filter((e) => e.builtin).map((e) => html`<option value=${e.id}>${t('ed.copy_of', e.summary ? e.summary.name : e.id)}</option>`) : null}
          ${files.map((e) => html`<option value=${e.id}>${e.file}</option>`)}</select>
        <select title=${t('ed.new_from_template_hint')} onChange=${(e) => { if (e.target.value) fromTemplate(e.target.value); e.target.value = ''; }}><option value="">${tpls.length ? t('ed.new_from_template') : t('ed.no_template')}</option>
          ${tpls.map((x) => html`<option value=${x.id} title=${x.description}>${x.name} (${x.file})</option>`)}</select></div>
      <${EdSections} d=${d} change=${change} />`;
  }
  // Lot ED3: live checks (the editor's own, then the engine's), a badge per tab, the list on demand.
  const issues = edLint(d);
  if (live && !live.ok) issues.unshift({ sev: 'err', tab: 'file', key: null, msg: t('ck.engine', live.message) });
  const nErr = issues.filter((x) => x.sev === 'err').length, nWarn = issues.length - nErr;
  const badge = (k) => { const l = issues.filter((x) => x.tab === k); if (!l.length) return null; const e = l.some((x) => x.sev === 'err'); return html`<i class=${`ed-badge ${e ? 'err' : 'warn'}`}>${l.length}</i>`; };
  const goIssue = (x) => { setTab(x.tab); if (x.key) setOpen(x.key); setFound({ what: null, list: [] }); };
  const runTrial = () => {
    if (trialBusy) return;
    setTrialBusy(true); setMsg(t(trialRuns > 1 ? 'ed.trial_running_n' : 'ed.trial_running', trialRuns));
    invoke('editor_trial', { data: d, minutes: 10, runs: trialRuns, aiPlayer: trialAi, aiDoctrine: trialDoc, aiProfile: trialProf }).then((r) => { setTrial(r); setShowTrial(true); setMsg(''); })
      .catch((e) => setMsg(`${t('ui.error')} ${e}`)).finally(() => setTrialBusy(false));
  };
  const sideTxt = (k) => t(k ? 'side.red' : 'side.blue');
  const tr = trial && trial.runs;
  const spread = (s) => `${fmtNum(tr.lost_mean[s], 1)} ± ${fmtNum(tr.lost_sd[s], 1)} (${tr.lost_min[s]}–${tr.lost_max[s]})`;
  const runsBox = tr ? html`<table class="ed-trial-t"><tr><th>${t('ed.trial_runs_title', tr.seeds.length)}</th><th>${t('side.blue')}</th><th>${t('side.red')}</th></tr>
        <tr><td>${t('ed.trial_lost_mean')}</td><td>${spread(0)}</td><td>${spread(1)}</td></tr>
        <tr><td>${t('ed.trial_shots_mean')}</td><td>${fmtNum(tr.shots_mean[0], 1)}</td><td>${fmtNum(tr.shots_mean[1], 1)}</td></tr>
        <tr><td>${t('ed.trial_by_seed')}</td><td colspan="2">${tr.seeds.map((sd, i) => `${sd} : ${tr.lost[i][0]}/${tr.lost[i][1]}`).join(' · ')}</td></tr></table>
      ${tr.often.length ? html`<p class="bad">${t('ed.trial_often')} ${tr.often.slice(0, 10).map(([n, sd, k]) => `${n} (${sideTxt(sd)}, ${k}/${tr.seeds.length})`).join(' · ')}${tr.often.length > 10 ? ' …' : ''}</p>` : null}
      <p class="note">${t('ed.trial_detail_seed', tr.seeds[0])}</p>` : null;
  const capped = trial && trial.runs_capped ? html`<p class="note">${t('ed.trial_capped', trial.units[0] + trial.units[1], tr ? tr.seeds.length : 1, trial.runs_capped)}</p>` : null;
  const setRuns = (v) => { setTrialRuns(v); OPTS.write('ed_trial_runs', String(v)); };
  const setAi = (v) => { setTrialAi(v); OPTS.write('ed_trial_ai', v ? '1' : '0'); };
  const trialOpts = html`<div class="ed-trial-o"><label>${t('ed.trial_runs')} <select value=${String(trialRuns)} onChange=${(e) => setRuns(Number(e.target.value))}>${[1, 3, 5, 8].map((k) => html`<option value=${String(k)}>${k}</option>`)}</select></label>
      <label class="ck" title=${t('ed.trial_ai_tip')}><input type="checkbox" checked=${trialAi} onChange=${(e) => setAi(e.target.checked)} />${t('ed.trial_ai')}</label>
      ${trialAi ? html`<label>${t('ed.doctrine')} <select value=${trialDoc} onChange=${(e) => { setTrialDoc(e.target.value); OPTS.write('ed_trial_ai_doc', e.target.value); }}>
          ${[['otan', t('ai.doctrine.nato')], ['russie', t('ed.russia')]].map(([v, l]) => html`<option value=${v}>${l}</option>`)}</select></label>
        <label>${t('ed.profile')} <select value=${trialProf} onChange=${(e) => { setTrialProf(e.target.value); OPTS.write('ed_trial_ai_prof', e.target.value); }}>
          ${['prudent', 'agressif', 'methodique', 'opportuniste'].map((v) => html`<option value=${v}>${t(`ed.prof_${v}`)}</option>`)}</select></label>` : null}
      <button class="mini" disabled=${trialBusy || (live && !live.ok)} onClick=${runTrial}>${trialBusy ? t('ed.trial_busy') : t('ed.trial_again')}</button></div>`;
  const trialBox = trial ? html`<div class="ed-trial">
      <div class="oob-bh"><b>${t('ed.trial_title', fmtNum(trial.minutes, 0))}</b><small>${t('ed.trial_wall', fmtNum(trial.wall_s, 1))}</small>
        <label class="ck"><input type="checkbox" checked=${showTrial} onChange=${(e) => setShowTrial(e.target.checked)} />${t('ed.trial_tracks')}</label>
        <button class="mini" onClick=${() => setTrial(null)}>✕</button></div>
      ${trialOpts}${capped}${runsBox}
      <table class="ed-trial-t"><tr><th></th><th>${t('side.blue')}</th><th>${t('side.red')}</th></tr>
        <tr><td>${t('ed.trial_units')}</td><td>${trial.alive[0]} / ${trial.units[0]}</td><td>${trial.alive[1]} / ${trial.units[1]}</td></tr>
        <tr><td>${t('ed.trial_shots')}</td><td>${trial.launches[0]}</td><td>${trial.launches[1]}</td></tr></table>
      ${trial.lost.length ? html`<p class="bad">${t('ed.trial_lost')} ${trial.lost.slice(0, 12).map((x) => `${x.name} (${sideTxt(x.side)}, T+${x.minute} min)`).join(' · ')}${trial.lost.length > 12 ? ' …' : ''}</p>` : html`<p class="note">${t('ed.trial_no_loss')}</p>`}
      ${trial.stuck.length ? html`<p class="bad">${t('ed.trial_stuck', trial.stuck.length)} ${trial.stuck.slice(0, 12).join(' · ')}${trial.stuck.length > 12 ? ' …' : ''}</p>` : null}
      ${trial.crashes ? html`<p class="bad">${t('ed.trial_crashes', trial.crashes)}</p>` : null}
      ${trial.refused ? html`<p class="note">${t('ed.trial_refused', trial.refused)}</p>` : null}
      ${trial.ended ? html`<p class="note">${t('ed.trial_ended', trial.ended)}</p>` : null}
      <p class="note">${t(trial.ai_player ? 'ed.trial_note_ai' : 'ed.trial_note')}</p></div>` : null;
  const ckBox = ckOpen ? html`<div class="ed-ck">${issues.length ? issues.map((x) => html`<button class=${`ed-ck-i ${x.sev}`} onClick=${() => goIssue(x)}><i>${x.sev === 'err' ? '✕' : '!'}</i>${x.msg}</button>`) : html`<p class="ok">${t('ck.all_good', live && live.ok ? live.units : '…')}</p>`}</div>` : null;
  return html`<div class="pane" id="editor"><div class="hd"><b>${t('panel.editor')}</b><span>${d.scenario.name}${dirty ? ' •' : ''}</span>
      <button class=${`ed-pill ${nErr ? 'err' : nWarn ? 'warn' : 'ok'}`} title=${t('ck.tip')} onClick=${() => setCkOpen(!ckOpen)}>${nErr ? `✕ ${nErr}` : nWarn ? `! ${nWarn}` : '✓'}${nErr && nWarn ? html` <small>! ${nWarn}</small>` : null}</button>
      <button class="mini" disabled=${trialBusy || (live && !live.ok)} title=${t('ed.trial_tip')} onClick=${runTrial}>${trialBusy ? t('ed.trial_busy') : t('ed.trial')}</button>
      <span class="ed-hist"><button class="mini" disabled=${!EDHIST.past.length} title=${t('ed.undo_tip')} onClick=${undo}>↶</button><button class="mini" disabled=${!EDHIST.future.length} title=${t('ed.redo_tip')} onClick=${redo}>↷</button></span></div>
    <div class="tools"><span class="seg">${ED_TABS.map(([k, l]) => html`<button class=${tab === k ? 'on' : ''} onClick=${() => { setTab(k); setFound({ what: null, list: [] }); }}>${t(l)}${badge(k)}</button>`)}</span></div>
    ${ckBox}${trialBox}
    <div class="ebody">${body}</div>
    <div class="foot">${msg || t('ed.foot')} <button class="mini" onClick=${() => { OPTS.write('helptopic', 'scenarios'); invoke('open_panel', { name: 'help' }).catch(() => {}); }}>${t('ed.help')}</button></div></div>`;
}

// ---- Help pages (asked by P, 21/11/2026): a small Markdown reader --------------------------------
function mdInline(s) {
  return esc(s).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<b>$1</b>').replace(/\*([^*]+)\*/g, '<i>$1</i>');
}
function mdToHtml(md) {
  const out = [], lines = md.replace(/\r/g, '').split('\n');
  let i = 0;
  while (i < lines.length) {
    const l = lines[i];
    if (l.startsWith('```')) {
      const code = []; i += 1;
      while (i < lines.length && !lines[i].startsWith('```')) { code.push(lines[i]); i += 1; }
      out.push(`<pre>${esc(code.join('\n'))}</pre>`); i += 1; continue;
    }
    const h = /^(#{1,3}) (.*)$/.exec(l);
    if (h) { out.push(`<h${h[1].length}>${mdInline(h[2])}</h${h[1].length}>`); i += 1; continue; }
    if (l.startsWith('|')) {
      const rows = [];
      while (i < lines.length && lines[i].startsWith('|')) { rows.push(lines[i]); i += 1; }
      const cells = (r) => r.split('|').slice(1, -1).map((c) => c.trim());
      const body = rows.filter((r) => !/^\|[-\s|]+\|$/.test(r));
      out.push(`<table><tr>${cells(body[0]).map((c) => `<th>${mdInline(c)}</th>`).join('')}</tr>${body.slice(1).map((r) => `<tr>${cells(r).map((c) => `<td>${mdInline(c)}</td>`).join('')}</tr>`).join('')}</table>`);
      continue;
    }
    if (/^\s*(-|\d+\.) /.test(l)) {
      const ordered = /^\s*\d+\. /.test(l), items = [];
      while (i < lines.length && /^\s*(-|\d+\.) /.test(lines[i])) {
        const deep = /^\s{2,}/.test(lines[i]), text = lines[i].replace(/^\s*(-|\d+\.) /, '');
        items.push(deep ? `<li class="sub">${mdInline(text)}</li>` : `<li>${mdInline(text)}</li>`); i += 1;
      }
      out.push(`<${ordered ? 'ol' : 'ul'}>${items.join('')}</${ordered ? 'ol' : 'ul'}>`); continue;
    }
    if (!l.trim()) { i += 1; continue; }
    const para = [];
    while (i < lines.length && lines[i].trim() && !/^(#|```|\||\s*(-|\d+\.) )/.test(lines[i])) { para.push(lines[i]); i += 1; }
    out.push(`<p>${mdInline(para.join(' '))}</p>`);
  }
  return out.join('\n');
}
// ---- Sheet of the base (lots D1 to D3, 02/12/2026) ----------------------------------------------
// The full record of a platform, sensor, weapon or means of communication (every value with its
// class, source and note, as in the DBS dashboard), from the unit card, an identified contact, or
// a free search (Ctrl+I: "F16" finds the F-16).
// Ranges of a sheet as concentric circles (request of P, 02/12/2026), radii in square root of the
// range so that a 1.5 km gun stays visible beside a 1 000 km cruise missile.
const RING_C = { air: '#86a6bf', surface: '#6fae9f', land: '#c7a458', subsurface: '#9a8fc8', weapon: '#b0b4ba', sensor: '#93ae84', ref: '#93ae84', comm: '#c08a72', min: '#c9483f' };
function rangesBlock(sheet) {
  const rings = sheet.rings || [];
  if (!rings.length) return '';
  const S = 300, c = S / 2, R = c - 8, top = Math.max(...rings.map((r) => r.m)), low = Math.min(...rings.map((r) => r.m));
  // Linear when the ranges are of one order; logarithmic otherwise (a 1.5 km gun beside a 1 000 km
  // cruise missile), the centre then standing for half the shortest range.
  const log = top / low > 20, lo = low / 2;
  const rad = (m) => (log ? R * Math.log(m / lo) / Math.log(top / lo) : R * m / top);
  const km = (m) => m >= 10000 ? `${Math.round(m / 1000)} km` : m >= 1000 ? `${fmtNum(m / 1000, 1)} km` : `${Math.round(m)} m`;
  const what = (r) => [r.kind, ...(r.also || [])].map((k) => t(`db.ring.${k}`)).join(', ');
  const dash = (r) => (r.kind === 'min' || r.kind === 'ref' ? ' stroke-dasharray="4 3"' : '');
  // Grid: decades on a logarithmic drawing, round steps (1, 2, 5) on a linear one.
  const nice = (() => { const x = top / 4, p = 10 ** Math.floor(Math.log10(x)); return [1, 2, 5, 10].map((k) => k * p).find((v) => v >= x); })();
  const grid = log ? [1, 10, 100, 1000, 10000, 100000, 1000000, 10000000].filter((m) => m > lo && m < top)
    : [1, 2, 3, 4].map((i) => i * nice).filter((m) => m < top);
  const svg = `<svg class="rings" viewBox="0 0 ${S} ${S}" width="${S}" height="${S}">`
    + `<line x1="${c}" y1="4" x2="${c}" y2="${S - 4}" class="ax"/><line x1="4" y1="${c}" x2="${S - 4}" y2="${c}" class="ax"/>`
    + grid.map((m) => `<circle cx="${c}" cy="${c}" r="${rad(m).toFixed(1)}" class="gr"/><text x="${(c + rad(m) * 0.707 + 2).toFixed(1)}" y="${(c + rad(m) * 0.707 + 9).toFixed(1)}" class="gt">${km(m)}</text>`).join('')
    + rings.map((r) => `<circle cx="${c}" cy="${c}" r="${rad(r.m).toFixed(1)}" fill="none" stroke="${RING_C[r.kind] || '#b0b4ba'}" stroke-width="1.6"${dash(r)}><title>${esc(`${r.name ? r.name + ' · ' : ''}${km(r.m)} · ${what(r)}`)}</title></circle>`).join('')
    + `<circle cx="${c}" cy="${c}" r="2.5" class="ctr"/></svg>`;
  const legend = rings.map((r) => `<li><i style="border-color:${RING_C[r.kind] || '#b0b4ba'}${r.kind === 'min' || r.kind === 'ref' ? ';border-top-style:dashed' : ''}"></i><b>${km(r.m)}</b> <span class="n">${r.name ? `${esc(r.name)} · ` : ''}<span>${esc(what(r))}</span></span></li>`).join('');
  return `<div class="lab">${t(sheet.group === 'platform' ? 'db.ranges_platform' : 'db.ranges')}</div><div class="dbrings">${svg}<ul>${legend}</ul></div>${log ? `<div class="note">${t('db.ring_scale')}</div>` : ''}`;
}

function DbSheet() {
  const [key, setKey] = useState(() => OPTS.read('dbsheet', ''));
  const [q, setQ] = useState('');
  const [hits, setHits] = useState([]);
  const [sheet, setSheet] = useState(null);
  const [err, setErr] = useState('');
  const [back, setBack] = useState([]);
  const [, redrawPh] = useState(0);
  const input = useRef(null);
  const go = (k, push = true) => { if (push && key && k !== key) setBack((b) => [...b, key]); setKey(k); OPTS.write('dbsheet', k); setQ(''); setHits([]); };
  useEffect(() => {
    const f = (e) => {
      if (e.key === 'storm.dbsheet' && e.newValue && e.newValue !== key) { setBack((b) => (key ? [...b, key] : b)); setKey(e.newValue); setQ(''); setHits([]); }
      if (e.key === 'storm.dbsheet_focus' && input.current) { input.current.focus(); input.current.select(); }
    };
    window.addEventListener('storage', f);
    return () => window.removeEventListener('storage', f);
  }, [key]);
  useEffect(() => { if (input.current && (!key || OPTS.read('dbsheet_focus', ''))) input.current.focus(); }, []);
  useEffect(() => {
    if (!key) { setSheet(null); return; }
    setErr('');
    invoke('db_sheet', { key }).then(setSheet).catch((e) => { setSheet(null); setErr(String(e)); });
  }, [key, I18N.lang]);
  useEffect(() => {
    const s = q.trim();
    if (!s) { setHits([]); return; }
    const h = setTimeout(() => invoke('db_search', { query: s }).then(setHits).catch(() => setHits([])), 120);
    return () => clearTimeout(h);
  }, [q]);
  const onKey = (e) => {
    if (e.key === 'Enter' && hits.length) { e.preventDefault(); go(hits[0].key); }
    if (e.key === 'Escape') { setQ(''); setHits([]); }
  };
  const groupLab = (g) => t(`db.group.${g}`);
  const item = (h) => html`<li><a href="#" onClick=${(e) => { e.preventDefault(); go(h.key); }}>${h.name}</a> <i>${groupLab(h.group)}${h.detail ? ` · ${h.detail}` : ''}</i></li>`;
  let body;
  if (q.trim()) {
    body = hits.length ? html`<ul class="sensors dbhits">${hits.map(item)}</ul>` : html`<div class="empty">${t('db.no_hit', q.trim())}</div>`;
  } else if (err) body = html`<div class="empty">${err}</div>`;
  else if (!sheet) body = html`<div class="empty">${t('db.hint')}</div>`;
  else {
    const p = sheet.group === 'platform' ? PHOTO.get(sheet.key, () => redrawPh((n) => n + 1)) : null;
    const fig = p ? platformInfo(p) + `<figure class="photo">${PHOTO.thumb(p, 'big')}<figcaption title="${esc(p.title)} — ${esc(p.page)}">${esc(t(p.illustration ? 'card.photo_illustration' : 'card.photo', p.author, p.license))}</figcaption></figure>` : '';
    const groups = [['sensor', 'db.sensors'], ['weapon', 'db.weapons'], ['comm', 'db.comms']];
    body = html`<div class="dbhead"><b>${sheet.name}</b><span>${groupLab(sheet.group)}${sheet.detail ? ` · ${sheet.detail}` : ''}</span></div>
      ${fig ? html`<div class="c-fig" dangerouslySetInnerHTML=${{ __html: fig }}></div>` : ''}
      ${sheet.rings && sheet.rings.length ? html`<div dangerouslySetInnerHTML=${{ __html: rangesBlock(sheet) }}></div>` : ''}
      <div class="lab">${t('db.values', sheet.fields.length)}</div>
      ${sheet.fields.length ? html`<div class="ptext srcs" dangerouslySetInnerHTML=${{ __html: `<table class="srct">${sheet.fields.map(sourceRow).join('')}</table>` }}></div>` : html`<div class="empty">${t('card.sources_none')}</div>`}
      ${groups.map(([g, lab]) => { const l = sheet.links.filter((x) => x.group === g); return l.length ? html`<div class="lab">${t(lab)}</div><ul class="sensors">${l.map(item)}</ul>` : ''; })}
      ${sheet.used_by.length ? html`<div class="lab">${t('db.used_by', sheet.used_by.length)}</div><ul class="sensors">${sheet.used_by.map(item)}</ul>` : ''}`;
  }
  return html`<div class="pane" id="dbsheet">
    <div class="dbbar">${back.length ? html`<button class="mini" title=${t('db.back')} onClick=${() => { const b = back.slice(0, -1), k = back[back.length - 1]; setBack(b); go(k, false); }}>←</button>` : ''}
      <input ref=${input} type="search" spellcheck="false" placeholder=${t('db.search')} value=${q} onInput=${(e) => setQ(e.target.value)} onKeyDown=${onKey} /></div>
    <div class="dbbody">${body}</div></div>`;
}

function Help() {
  const [text, setText] = useState(null);
  useEffect(() => {
    const load = () => invoke('help_text', { topic: OPTS.read('helptopic', 'scenarios'), lang: I18N.lang }).then(setText).catch((e) => setText(`# ${t('ui.error')}\n\n${e}`));
    load();
    // Another help page asked from the menus while the window is open (lot P11.3 bis).
    const f = (e) => { if (e.key === 'storm.helptopic') load(); };
    window.addEventListener('storage', f);
    return () => window.removeEventListener('storage', f);
  }, []);
  if (text == null) return html`<div class="pane"></div>`;
  return html`<div class="pane" id="help"><div class="hbody" dangerouslySetInnerHTML=${{ __html: mdToHtml(text) }}></div></div>`;
}

// ---- Unit card (moved from the map window; rebuilt with the doctrine panel in P9.3) ---------------
const CARD = { timer: null, pending: new Map(), last: null, focus: null, tab: 'situation', held: 0 };
/** Shows the card's tab `CARD.tab` without waiting for a redraw. The tab chosen is kept from one
 *  unit to the next (P, 19/12/2026); a card without it (a group has no Platform tab) shows its
 *  first tab. The photo block (`.c-fig`) shows on the Platform tab only. */
function showCardTab(el) {
  const all = [...el.querySelectorAll('[data-ctab]')].map((b) => b.dataset.ctab);
  const cur = all.includes(CARD.tab) ? CARD.tab : all[0];
  for (const b of el.querySelectorAll('[data-ctab]')) { const on = b.dataset.ctab === cur; b.classList.toggle('on', on); b.setAttribute('aria-selected', String(on)); }
  for (const p of el.querySelectorAll('[data-cpane]')) p.hidden = p.dataset.cpane !== cur;
  const fig = el.querySelector(':scope > .c-fig');
  if (fig) fig.hidden = all.length > 0 && cur !== 'platform';
}

/** Status band of the unit card (option B, P 19/12/2026): task and mission, then four values by
 *  kind of unit (altitude, depth or integrity; speed; heading; main weapons) and the fuel with its
 *  bingo. */
function cardBand(u) {
  const cell = (k, v, sub = '') => `<div><span class="k">${k}</span><span class="v">${v}</span><span class="s">${sub}</span></div>`;
  const vd = u.vdamage;
  const integ = u.damage ? 1 - u.damage.lost : vd ? 1 - Math.max(vd.crew ? vd.crew_lost / vd.crew : 0, vd.immobilised || vd.weapons_out ? 0.5 : 0) : 1;
  const ground = u.kind === 'ground';
  const spd = OPTS.units === 'mixed' ? (ground ? `${Math.round(u.spd * 3.6)} km/h` : `${Math.round(u.spd * KT)} kt`) : fmtSpd(u.spd, ground);
  const cells = [];
  if (u.kind === 'air') cells.push(cell(t('card.altitude'), fmtAlt(u.alt), `FL${String(Math.max(0, Math.round(u.alt / 30.48))).padStart(3, '0')}${Math.abs(u.vs) > 1 ? (u.vs > 0 ? ' ↑' : ' ↓') : ''}`));
  else if (u.kind === 'sea' && u.alt < -1) cells.push(cell(t('card.depth'), fmtAlt(-u.alt)));
  else cells.push(cell(t('card.band_state'), `${Math.round(100 * integ)} %`, u.alive && u.status === 'out' ? t('state.out') : ''));
  cells.push(cell(t('card.speed'), spd));
  cells.push(cell(t('card.heading'), `${String(Math.round(u.hdg) % 360).padStart(3, '0')}°`));
  // Main weapons: the two longest-reaching kinds still loaded, or the vehicle's main gun.
  const reach = (w) => Math.max(0, ...(w.range_km || [0]));
  const ws = (u.weapons || []).filter((w) => w.kind !== 'wk.decoy' && w.kind !== 'wk.droptank' && !w.out && w.ready + (w.reserve || 0) > 0)
    .sort((a, b) => reach(b) - reach(a)).slice(0, 2);
  const gun = u.vehicle && u.vehicle.guns && u.vehicle.guns[0];
  if (ws.length) cells.push(cell(t('card.weapons'), ws.map((w) => w.ready).join(' · '), esc(ws.map((w) => w.name).join(' · '))));
  else if (gun) cells.push(cell(t('card.band_gun'), String(gun.he + gun.ap + gun.heat + gun.sabot), esc(gun.name)));
  else cells.push(cell(t('card.weapons'), '—'));
  let fuel = '';
  if (u.fuel_max > 0) {
    const f = Math.max(0, Math.min(1, u.fuel / u.fuel_max)), b = u.bingo > 0 ? Math.min(1, u.bingo / u.fuel_max) : 0;
    const qty = u.electric ? fmtEnergy(u.fuel, u.fuel_max, false) : `${n0(u.fuel)} / ${n0(u.fuel_max)} kg`;
    const bingo = b > 0 ? `<span>bingo ${u.electric ? fmtEnergy(u.bingo, u.fuel_max) : `${n0(u.bingo)} kg`}</span>` : '';
    fuel = `<div class="bfuel ${b > 0 && f <= b ? 'low' : f < 0.25 ? 'warn' : ''}"><div class="top"><span>${t(u.electric ? 'card.battery' : 'card.fuel')} <b>${qty}</b> · ${Math.round(100 * f)} %</span>${bingo}</div>`
      + `<div class="bg"><i style="width:${(100 * f).toFixed(1)}%"></i>${b > 0 ? `<u style="left:${(100 * b).toFixed(1)}%"></u>` : ''}</div></div>`;
  }
  const mission = u.mission ? `<span class="m">${esc(u.mission[1])}</span>` : '';
  return `<div class="ctask"><span class="k">${t('card.task')}</span><b>${esc(u.task)}</b>${mission}</div><div class="cband">${cells.join('')}${fuel}</div>`;
}

// Platform picture of the card (lot P10.107): thumbnail beside the name, larger below; a click on
// either opens the enlarged view (photos.js).
function photo(key) {
  const p = PHOTO.get(key);
  if (!p) return { thumb: '', figure: sourcesBlock(key) };
  const credit = t(p.illustration ? 'card.photo_illustration' : 'card.photo', p.author, p.license);
  return {
    thumb: PHOTO.thumb(p),
    figure: platformInfo(p) + `<figure class="photo">${PHOTO.thumb(p, 'big')}<figcaption title="${esc(p.title)} — ${esc(p.page)}">${esc(credit)}</figcaption></figure>` + sourcesBlock(key),
  };
}

// Sources and justification of the platform values (lot ML1.3): class, value, source or model or
// comparable equipment, note; read from the engine when the block is first opened.
function sourcesBlock(key) {
  if (!key) return '';
  return `<details class="pinfo psrc" data-key="${esc(key)}"><summary>${esc(t('card.sources'))}</summary><div class="ptext srcs"></div></details>`;
}
async function loadSources(d) {
  if (!d.open || d._done) return;
  d._done = true;
  const box = d.querySelector('.srcs');
  box.textContent = '…';
  try {
    const rows = await invoke('platform_sources', { key: d.dataset.key });
    d.querySelector('summary').textContent = `${t('card.sources')} · ${t('card.sources_count', rows.length)}`;
    box.innerHTML = rows.length ? `<table class="srct">${rows.map(sourceRow).join('')}</table>` : `<p>${esc(t('card.sources_none'))}</p>`;
  } catch (e) { box.textContent = String(e); d._done = false; }
}
function sourceRow(r) {
  let from = '';
  if (r.class === 'P' && r.source) {
    const what = r.title ? (r.publisher ? `${r.publisher} — ${r.title}` : r.title) : r.source;
    from = `<a href="#" data-src="${esc(r.source)}">${esc(what)}</a>${r.reference ? ` · ${esc(r.reference)}` : ''}`;
  } else if (r.class === 'C' && r.model) from = `${esc(t('src.model'))} ${esc(r.model)}`;
  else if (r.class === 'E' && r.like) from = `${esc(t('src.like'))} ${esc(r.like)}`;
  const text = [r.why, r.note].filter(Boolean).map(esc).join(' — ');
  return `<tr><td class="k">${esc(r.label)}</td><td><span class="cls c${r.class}" title="${esc(t(`src.class_${r.class}`))}">${r.class}</span></td>`
    + `<td class="v">${esc(r.value)}</td></tr>`
    + (from || text ? `<tr class="sub"><td colspan="3">${from}${from && text ? '<br>' : ''}${text ? `<i${r.french ? ` title="${esc(t('src.french'))}"` : ''}>${text}</i>` : ''}</td></tr>` : '');
}
// Lot D1: a sensor, weapon or means of the card opens its full sheet of the base.
function dbLink(name, key) {
  return key ? `<a href="#" class="dblink" data-db="${esc(key)}" title="${esc(t('db.open'))}">${esc(name)}</a>` : esc(name);
}
function openDb(key) { OPTS.write('dbsheet', key); invoke('open_panel', { name: 'dbsheet' }).catch((e) => report('dbsheet', e)); }
function openReference(a) { invoke('open_reference', { id: a.dataset.src }).catch((e) => report('source', e)); }
// Lot D1: the content security policy forbids handlers written in the markup (onclick="…"), so
// the links and folding blocks of the cards and sheets are served here, once for the window.
// `toggle` does not bubble: it is caught on its way down.
document.addEventListener('click', (e) => {
  const a = e.target.closest && e.target.closest('a[data-src], a.dblink[data-db]');
  if (!a) return;
  e.preventDefault();
  if (a.dataset.db) openDb(a.dataset.db); else openReference(a);
});
document.addEventListener('toggle', (e) => {
  const d = e.target;
  if (!(d instanceof HTMLDetailsElement)) return;
  if (d.classList.contains('psrc')) loadSources(d);
  else if (d.classList.contains('pgen')) OPTS.write('pinfo', d.open ? '1' : '0');
}, true);

// The card is rebuilt at each refresh of its unit (about once a second). Its picture and general
// information block is kept as it is while it does not change, so that the text can be scrolled
// and read (P, 01/12/2026: the scroll bar jumped back to the top at each refresh).
function setCard(el, head, fig, rest) {
  let h = el.querySelector(':scope > .c-head'), f = el.querySelector(':scope > .c-fig'), r = el.querySelector(':scope > .c-rest');
  if (!h || !f || !r) {
    el.innerHTML = '<div class="c-head"></div><div class="c-fig"></div><div class="c-rest"></div>';
    [h, f, r] = el.children;
    f._html = null;
  }
  h.innerHTML = head;
  if (f._html !== fig) { f.innerHTML = fig; f._html = fig; }
  r.innerHTML = rest;
}

// General information of the platform (lot ML2, decision of P of 27/11/2026): a text of 2,000
// characters at most just above the picture, in the language of the interface (English, then
// French, as fallback), folded or unfolded as the player left it. Internal links
// [[dbs:…|label]] show their label; [[dbs:…]] alone shows the last part of the key.
function platformInfo(p) {
  const d = p.description || {};
  const text = d[I18N.lang] || d.en || d.fr;
  if (!text) return '';
  const open = OPTS.read('pinfo', '1') === '1';
  const html = text.split(/\n\s*\n/).map((par) => `<p>${esc(par.trim()).replace(/\[\[([^\]|]+)(?:\|([^\]]+))?\]\]/g, (_, k, l) => `<b>${l || k.split(':').pop()}</b>`)}</p>`).join('');
  return `<details class="pinfo pgen" ${open ? 'open' : ''}><summary>${esc(t('card.general_info'))}</summary><div class="ptext">${html}</div></details>`;
}
// Rules of engagement: order keyword, key of the level, key of the button.
const ROE_BUTTONS = [['free', 'roe.free', 'btn.roe_free'], ['tight', 'roe.tight', 'btn.roe_tight'], ['hold', 'roe.hold', 'btn.roe_hold']];
const order = (unit, args, what) => invoke('sim_order', { seq: 0, unit, ...args }).then(() => refreshCard()).catch((err) => report(what, err));

async function formationCard(el) {
  const s = ST.ui, group = s.formation == null;
  const fm = group ? { name: t('card.group', s.selected.length), echelon: 'card.selection', side: 0, units: s.selected, group: true } : ST.formations.get(s.formation);
  if (!fm) { el.innerHTML = `<div class="empty">${t('card.no_selection')}</div>`; return; }
  // Point 27.52: an enemy formation counts what the player's side saw destroyed, not the truth
  // (except in Ares mode).
  const brief = new Map((await invoke('sim_brief', { ids: fm.units, god: !!ST.ui.ares })).map((b) => [b.id, b]));
  const by = new Map();
  let alive = 0, moving = 0, estimated = false;
  for (const id of fm.units) {
    const u = brief.get(id), m = ST.meta.get(id), k = m ? m.platform : '?';
    const r = by.get(k) || { n: 0, alive: 0, hurt: 0 };
    r.n += 1;
    if (u && u.seen) { estimated = true; if (u.seen === 'damaged' || u.seen === 'hit') r.hurt += 1; }
    if (u && u.alive) { r.alive += 1; alive += 1; if (u.spd > 1) moving += 1; }
    by.set(k, r);
  }
  const own = fm.side === 0;
  let list = [...by].map(([k, r]) => `<li class="${r.alive ? 'on' : 'off'}">${esc(k)} <i>${r.alive}/${r.n}${r.hurt ? ` · ${t('card.seen_hit_n', r.hurt)}` : ''}</i></li>`).join('');
  // The choice in force stays lit (P, 21/11/2026): "on" when every living unit has it, "part"
  // when only some have it.
  let rows = [];
  if (own) { try { rows = (await invoke('sim_roster', { ids: fm.units })).filter((r) => r.alive); } catch { /* engine busy */ } }
  const share = (pred) => { const n = rows.filter(pred).length; return !rows.length || !n ? '' : n === rows.length ? 'on' : 'part'; };
  const ground = rows.filter((r) => r.domain === 'Ground');
  // Lot P9.6 bis: strength left by type, with the damaged ones.
  if (rows.length) {
    const hurt = new Map();
    for (const r of rows) if (r.damage > 0 || r.damaged) hurt.set(r.platform, (hurt.get(r.platform) || 0) + 1);
    list = [...by].map(([k, r]) => `<li class="${r.alive ? 'on' : 'off'}">${esc(k)} <i>${r.alive}/${r.n}${hurt.get(k) ? ` · ${t('loss.damaged_n', hurt.get(k))}` : ''}</i></li>`).join('');
  }
  const roadShare = (off) => { const n = ground.filter((r) => r.off_road === off).length; return !ground.length || !n ? '' : n === ground.length ? 'on' : 'part'; };
  const roeSeg = `<div class="lab">${t('card.roe')}</div><div class="seg">${ROE_BUTTONS.map(([k, key, b]) => `<button data-froe="${k}" class="${share((r) => r.roe === key)}">${t(b)}</button>`).join('')}</div>`;
  const routeSeg = ground.length ? `<div class="lab">${t('card.route')}</div><div class="seg"><button data-froads="on" class="${roadShare(false)}">${t('btn.roads')}</button><button data-froads="off" class="${roadShare(true)}">${t('btn.off_road')}</button></div>` : '';
  const strength = `<table><tr><th>${t(estimated ? 'card.vehicles_seen' : 'card.vehicles')}</th><td>${alive} / ${fm.units.length}${moving ? ` · ${t('card.moving', moving)}` : ''}</td></tr>`
    + `<tr><th>${t('card.composition')}</th><td><ul class="sensors">${list}</ul></td></tr></table>`
    + (estimated ? `<div class="note">${t('card.vehicles_seen_note')}</div>` : '');
  if (!own) { el.innerHTML = ident(fm.name, t(fm.echelon), fm.side) + strength; return; }
  // Option B (P, 19/12/2026): a company, a battalion or a group of units has the unit card's
  // band and tabs, Situation, Controls and Tactic (no Platform tab).
  const mov = rows.filter((r) => r.spd > 0.5);
  const sx = mov.reduce((a, r) => a + Math.sin(r.hdg * Math.PI / 180), 0), cy = mov.reduce((a, r) => a + Math.cos(r.hdg * Math.PI / 180), 0);
  const allGround = rows.length > 0 && rows.every((r) => r.domain === 'Ground');
  const meanSpd = mov.length ? mov.reduce((a, r) => a + r.spd, 0) / mov.length : 0;
  const cell = (k, v, sub = '') => `<div><span class="k">${k}</span><span class="v">${v}</span><span class="s">${sub}</span></div>`;
  const band = `<div class="cband">${cell(t('card.band_strength'), `${alive} / ${fm.units.length}`, t('card.band_types', by.size))}`
    + cell(t('card.band_moving'), String(mov.length), t('card.band_of', rows.length))
    + cell(t('card.speed'), mov.length ? (allGround ? `${Math.round(meanSpd * 3.6)} km/h` : `${Math.round(meanSpd * KT)} kt`) : '—', mov.length ? t('card.band_mean') : '')
    + cell(t('card.heading'), mov.length ? `${String(Math.round(((Math.atan2(sx, cy) * 180 / Math.PI) + 360) % 360)).padStart(3, '0')}°` : '—', mov.length ? t('card.band_mean') : '') + '</div>';
  const panes = [
    ['situation', `<div class="csec">${t('card.sec_strength')}</div>${strength}`],
    ['controls', `${groupConduct(fm, rows) || `<div class="ctl"><div class="seg"><button data-fstop="1">${t('btn.stop')}</button></div></div>`}${groupAdmin(fm, rows)}<div class="ctl"><div class="hint">${moveHint('card')}</div></div>`],
    ['tactic', `<div class="ctl">${roeSeg}${routeSeg}<div class="lab">${t('card.smoke')}</div><div class="seg"><button data-fsmoke="1">${t('btn.smoke')}</button></div></div>`],
  ];
  el.innerHTML = ident(fm.name, t(fm.echelon), fm.side) + band
    + `<div class="ctabs" role="tablist">${panes.map(([k]) => `<button role="tab" data-ctab="${k}">${t(`card.tab_${k}`)}</button>`).join('')}</div>`
    + panes.map(([k, h]) => `<div class="cpane" data-cpane="${k}">${h}</div>`).join('');
  showCardTab(el);
}

/** Lot V0d (F-24): medium of a unit row for the groups (0 air, 1 sea, 2 land). */
const MEDIUM = { Air: 0, Surface: 1, Subsurface: 1, Ground: 2, Facility: 2 };
const GSTYLE = ['abreast', 'column', 'wedge'];
/** Missions of the player's side still open, for the mission choice of a group (read every 5 s). */
const GMIS = { at: 0, list: [] };
function groupMissions() {
  if (Date.now() - GMIS.at > 5000) {
    GMIS.at = Date.now();
    invoke('sim_plans').then((v) => { GMIS.list = v.missions.filter((m) => m.state === 'active' || m.state === 'waiting').map((m) => [m.id, m.name]); }).catch(() => {});
  }
  return GMIS.list;
}
/** Groups formed, changed or dissolved: every window reads the formations again (once the order
 *  has reached the engine). */
function groupsChanged() { setTimeout(() => { tauri.event.emit('formations').catch(() => {}); }, 400); }

/** Lot V0d (F-24): forming, changing and dissolving groups. On a selection of units of one medium:
 *  form a group, add them to a group of that medium, take them out of their group. On a group:
 *  its shape on the way (ships, aircraft), a mission for all, the leader, units out, dissolve. */
function groupAdmin(fm, rows) {
  if (!rows.length) return '';
  const name = (id) => { const m = ST.meta.get(id); return m ? m.name : `#${id}`; };
  const meds = [...new Set(rows.map((r) => MEDIUM[r.domain] ?? 2))];
  const missions = groupMissions();
  if (fm.group) {
    if (meds.length !== 1) return `<div class="ctl grp"><div class="lab">${t('grp.title')}</div><div class="hint">${t('grp.mixed')}</div></div>`;
    const med = meds[0];
    const ids = rows.map((r) => r.id);
    const targets = [...ST.formations.values()].filter((f) => f.side === 0 && f.medium === med && ids.some((id) => !f.units.includes(id)));
    const inGroup = ids.filter((id) => [...ST.formations.values()].some((f) => f.side === 0 && f.units.includes(id)));
    return `<div class="ctl grp"><div class="lab">${t('grp.title')}</div>`
      + `<div class="seg"><button data-gform="1">${t('grp.form', ids.length)}</button>${inGroup.length ? `<button data-gleave="1">${t('grp.leave', inGroup.length)}</button>` : ''}</div>`
      + `<div class="hint">${t('grp.form_hint', esc(name(ids[0])))}</div>`
      + (targets.length ? `<div class="crow"><span class="k">${t('grp.add_to')}</span><select data-gtarget="1">${targets.map((f) => `<option value="${f.id}">${esc(f.name)}</option>`).join('')}</select><button data-gaddto="1">${t('grp.add')}</button></div>` : '')
      + '</div>';
  }
  const med = fm.medium ?? 2;
  const lead = fm.units[0];
  const style = med !== 2 ? `<div class="crow"><span class="k">${t(med === 0 ? 'grp.patrol' : 'grp.route_formation')}</span><div class="seg">${GSTYLE.map((k, i) => `<button data-gstyle="${i}" class="${(fm.style || 0) === i ? 'on' : ''}">${t(`grp.style.${med === 0 ? 'air' : 'sea'}.${k}`)}</button>`).join('')}</div></div>` : '';
  const mis = `<div class="crow"><span class="k">${t('grp.mission')}</span><select data-gmission="1"><option value="">${t('grp.mission_pick')}</option>${missions.map(([id, n]) => `<option value="${id}">${esc(n)}</option>`).join('')}<option value="leave">${t('grp.mission_leave')}</option></select></div>`;
  const members = `<ul class="sensors gmem">${fm.units.map((id) => `<li>${id === lead ? `<b title="${t('grp.leader')}">★ ${esc(name(id))}</b>` : `${esc(name(id))} <button class="mini" data-glead="${id}" title="${t('grp.make_leader')}">★</button>`}`
    + ` <button class="mini" data-grem="${id}" title="${t('grp.remove')}">✕</button></li>`).join('')}</ul>`;
  return `<div class="ctl grp"><div class="lab">${t('grp.title')}${fm.formed ? '' : ` · ${t('grp.from_scenario')}`}</div>${style}${mis}${members}`
    + `<div class="seg"><button data-gdissolve="1">${t('grp.dissolve')}</button></div><div class="hint">${t('grp.add_hint')}</div></div>`;
}

/** Conduct of a group or a formation (P, 21/11/2026): speed of the slowest unit, heading,
 *  move off and stop. State kept while the same units stay selected. */
const GROUP = { key: '', hdg: 0, spd: null, alt: null, depth: null, rows: [], formation: null };
function groupConduct(fm, rows) {
  const movers = rows.filter((r) => !r.immobile && r.max_spd > 0.1);
  if (!movers.length) return '';
  const key = `${fm.group ? 'g' : 'f'}:${fm.units.join(',')}`;
  const slow = movers.reduce((a, r) => (r.max_spd < a.max_spd ? r : a));
  const allGround = movers.every((r) => r.domain === 'Ground');
  if (GROUP.key !== key) {
    // Mean heading of the units under way (else of all), and the slowest top speed.
    const ref = movers.filter((r) => r.spd > 0.5).length ? movers.filter((r) => r.spd > 0.5) : movers;
    const sx = ref.reduce((a, r) => a + Math.sin(r.hdg * Math.PI / 180), 0), cy = ref.reduce((a, r) => a + Math.cos(r.hdg * Math.PI / 180), 0);
    GROUP.key = key; GROUP.hdg = Math.round(((Math.atan2(sx, cy) * 180 / Math.PI) + 360) % 360); GROUP.spd = slow.max_spd;
    const air0 = movers.filter((r) => r.domain === 'Air'), sub0 = movers.filter((r) => r.max_depth < 0);
    GROUP.alt = air0.length ? Math.round(air0.reduce((a, r) => a + r.cmd_alt, 0) / air0.length / 100) * 100 : null;
    GROUP.depth = sub0.length ? Math.round(-sub0.reduce((a, r) => a + Math.min(0, r.cmd_alt), 0) / sub0.length / 5) * 5 : null;
  }
  GROUP.spd = Math.min(GROUP.spd, slow.max_spd);
  GROUP.rows = movers; GROUP.formation = fm.group ? null : ST.ui.formation;
  const f = allGround ? 3.6 : KT, unit = allGround ? 'km/h' : 'kt';
  const hdgs = [-90, -30, -10, 10, 30, 90];
  return `<div class="ctl group"><div class="lab">${t('card.group_conduct')}</div>`
    + `<div class="crow"><span class="k">${t('card.speed')}</span><input type="range" data-gslider="1" data-f="${f}" min="0" max="${Math.round(slow.max_spd * f)}" step="1" value="${Math.round(GROUP.spd * f)}">`
    + `<b data-gout="1">${n0(GROUP.spd * f)} ${unit}</b></div>`
    + `<div class="hint">${t('card.slowest', esc(slow.name), `${n0(slow.max_spd * f)} ${unit}`)}</div>`
    + groupMarks(movers, slow, f, unit)
    + `<div class="crow"><span class="k">${t('card.heading')}</span><div class="seg">${hdgs.slice(0, 3).map((d) => `<button data-ghdg="${d}">${d}°</button>`).join('')}`
    + `<button class="on" disabled>${String(GROUP.hdg).padStart(3, '0')}°</button>${hdgs.slice(3).map((d) => `<button data-ghdg="${d}">+${d}°</button>`).join('')}</div></div>`
    + groupLevels(movers)
    + `<div class="seg"><button data-gmove="1">${t('card.move_off')}</button><button data-fstop="1">${t('btn.stop')}</button></div></div>`;
}

/** Registry 46.21 (P, 19/12/2026): the typical speeds of the group (loiter, cruise, military, max
 *  for aircraft…): those of its slowest unit, each at the lowest value among the units that have
 *  it, so that the group stays together. */
function groupMarks(movers, slow, f, unit) {
  const marks = (slow.speed_marks || []).map(([k, v]) => {
    const vs = movers.map((r) => (r.speed_marks || []).find((m) => m[0] === k)).filter(Boolean).map((m) => m[1]);
    return [k, Math.min(v, slow.max_spd, ...vs)];
  });
  if (!marks.length) return '';
  return `<div class="crow more"><span class="seg">${marks.map(([k, v]) => `<button data-gspdset="${v}" class="${Math.abs(GROUP.spd - v) < 1 ? 'on' : ''}" title="${n0(v * f)} ${unit}">${t(`spd.${k}`)}</button>`).join('')}</span></div>`;
}

/** Altitude of the group's aircraft (up to the lowest ceiling) and depth of its submarines
 *  (down to the shallowest deepest depth), as for one unit (P, 21/11/2026). */
function groupLevels(movers) {
  let h = '';
  const air = movers.filter((r) => r.domain === 'Air'), subs = movers.filter((r) => r.max_depth < 0);
  if (air.length) {
    const ceil = Math.min(...air.map((r) => (r.ceiling > 0 ? r.ceiling : 15000)));
    const v = Math.min(GROUP.alt ?? 3000, ceil);
    const presets = [150, 1000, 3000, 6000, 9000].filter((a) => a < ceil - 200);
    h += `<div class="crow"><span class="k">${t('card.ordered_alt')}</span><input type="range" data-galt="1" min="30" max="${Math.round(ceil / 100) * 100}" step="100" value="${Math.round(v)}">`
      + `<b data-gout-alt="1">${n0(v)} m · FL${String(Math.max(0, Math.round(v / 30.48))).padStart(3, '0')}</b></div>`
      + `<div class="crow more"><span class="seg">${presets.map((a) => `<button data-galtp="${a}" class="${Math.abs(v - a) < 50 ? 'on' : ''}">${n0(a)} m</button>`).join('')}`
      + `<button data-galtp="${Math.round(ceil)}">${t('btn.ceiling')}</button></span></div>`
      + (air.length < movers.length ? `<div class="hint">${t('card.group_air_only', air.length)}</div>` : '');
  }
  if (subs.length) {
    // Lot M17 (point 25.11 for groups): the sea floor less a clearance caps each submarine's depth
    // where it is; the "max" button offers the shallowest of those local limits when it is above
    // the shallowest test depth, and names the submarine that sets it (the slider keeps the test
    // depth, as on the unit card: each cap follows the floor as the submarine moves).
    const design = Math.min(...subs.map((r) => -r.max_depth));
    const cap = (r) => (r.seabed_floor > 0 && -r.seabed_limit < -r.max_depth ? Math.floor(-r.seabed_limit) : -r.max_depth);
    const low = subs.reduce((a, r) => (cap(r) < cap(a) ? r : a));
    const floorCap = low.seabed_floor > 0 && cap(low) < design;
    const deepest = floorCap ? cap(low) : design;
    const v = Math.min(GROUP.depth ?? 0, design);
    const presets = [[0, t('btn.surface')], [50, '50 m'], [100, '100 m'], [200, '200 m'], [Math.round(deepest), t('btn.deepest')]].filter(([d], i, a) => d <= deepest && a.findIndex((x) => Math.abs(x[0] - d) < 5) === i);
    h += `<div class="crow"><span class="k">${t('card.ordered_depth')}</span><input type="range" data-gdepth="1" min="0" max="${Math.round(design)}" step="5" value="${Math.round(v)}">`
      + `<b data-gout-depth="1">${n0(v)} m</b></div>`
      + `<div class="crow more"><span class="seg">${presets.map(([d, l]) => `<button data-gdepthp="${d}" class="${Math.abs(v - d) < 3 ? 'on' : ''}">${l}</button>`).join('')}</span></div>`
      + (floorCap ? `<div class="crow more"><span class="now moving">${t('card.group_seabed_limit', esc(low.name), `${n0(deepest)} m`, `${n0(low.seabed_floor)} m`)}</span></div>` : '')
      + (subs.length < movers.length ? `<div class="hint">${t('card.group_subs_only', subs.length)}</div>` : '');
  }
  return h;
}
function groupAltitude(alt) {
  GROUP.alt = alt;
  for (const r of GROUP.rows) if (r.domain === 'Air') invoke('sim_order', { seq: 0, unit: r.id, kind: 'altitude', alt }).catch(() => {});
}
function groupDepth(depth) {
  GROUP.depth = depth;
  for (const r of GROUP.rows) if (r.max_depth < 0) invoke('sim_order', { seq: 0, unit: r.id, kind: 'altitude', alt: -Math.min(depth, -r.max_depth) }).catch(() => {});
}

/** The group goes on GROUP.hdg at GROUP.spd: each unit on a parallel track (the shape kept),
 *  or the formation as one, towards a point far enough ahead. */
function groupMove() {
  const far = (r) => (r.domain === 'Ground' ? 15 : r.domain === 'Air' ? 300 : 100);
  if (GROUP.formation != null && GROUP.rows.length) {
    const lat = GROUP.rows.reduce((a, r) => a + r.lat, 0) / GROUP.rows.length, lon = GROUP.rows.reduce((a, r) => a + r.lon, 0) / GROUP.rows.length;
    const [la, lo] = destination(lat, lon, GROUP.hdg, far(GROUP.rows[0]));
    invoke('sim_order', { seq: 0, unit: GROUP.formation, kind: 'formation_goto', lat: la, lon: lo, speed: GROUP.spd }).catch((e) => report('formation', e));
    return;
  }
  for (const r of GROUP.rows) {
    const [la, lo] = destination(r.lat, r.lon, GROUP.hdg, far(r));
    invoke('sim_order', { seq: 0, unit: r.id, kind: 'goto', lat: la, lon: lo, speed: GROUP.spd }).catch(() => {});
  }
}

/** Header of the card: symbol of the side, name, kind, side (proposal E, corner marks). */
function ident(name, kind, s, thumb = '') {
  return `<div class="ident corners">${thumb || `<span class="sym s${s}"></span>`}<div><b>${esc(name)}</b><small>${esc(kind)}</small></div><span class="sidelab s${s}">${side(s)}</span></div>`;
}

/** Rows of a combat vehicle. Point 27.52 (rule 14.30): `seen` (an enemy, not in Ares mode) keeps
 *  only what is published of its type — armour, protections by kind, sights, crew size, weapons —
 *  and none of its state (crew lost, hits, damage, rounds, bricks, charges, smoke left): the
 *  damage its side saw is shown below the card. */
function vehicleRows(v, own, row, seen = false) {
  const F = ['face.s.hull_front', 'face.s.hull_side', 'face.s.hull_rear', 'face.s.turret_front', 'face.s.turret_side', 'face.s.turret_rear', 'face.roof'];
  const pl = (n, one, many) => t(n > 1 ? many : one, n);
  row(t('card.class'), esc(v.class));
  const cells = F.map((f, i) => `<tr><td>${t(f)}</td><td>${v.ke[i]}</td><td>${v.ce[i]}</td></tr>`).join('');
  row(t('card.armour'), `<table class="armour"><tr><td></td><td>${t('round.sabot')}</td><td>${t('card.heat_s')}</td></tr>${cells}</table><i class="unit">${t('card.rha')}</i>`);
  if (v.era) row(t('card.era'), `${esc(v.era)}${seen ? '' : ` · ${t('card.bricks', v.bricks)}`}${v.era_in_armour ? ` ${t('card.era_included')}` : ''}`);
  if (v.aps) row(t('card.aps'), seen ? esc(v.aps) : `${esc(v.aps)} · ${pl(v.aps_shots, 'card.charge', 'card.charges')}`);
  if (!seen) row(t('card.smoke'), `${pl(v.smoke, 'card.salvo', 'card.salvos')}${own && v.smoke > 0 ? ` <button class="mini" data-smoke="1">${t('btn.fire')}</button>` : ''}`);
  row(t('card.fire_control'), `${esc(v.sights)} · ${t('card.quality', v.fire_control)}`);
  row(t('card.crew'), seen ? String(v.crew) : `${v.crew - Math.min(v.crew, v.crew_lost)} / ${v.crew}`);
  if (!seen && (v.damage.length || v.hits)) row(t('card.state'), `${pl(v.hits, 'card.hit', 'card.hits')}${v.damage.length ? ' · ' + v.damage.map(esc).join(' · ') : ''}`);
  if (v.guns.length && seen) {
    const seenG = new Set();
    row(t('card.direct_fire'), `<ul class="sensors weapons">${v.guns.filter((g) => !seenG.has(g.name) && seenG.add(g.name)).map((g) => `<li class="on" title="${esc(t(g.kind))} · ${fmtNum(g.range_km, 1)} km">${esc(g.name)} <i>${esc(t(g.kind))}</i></li>`).join('')}</ul>`);
  } else if (v.guns.length) {
    const rounds = (g) => g.kind === 'dw.atgm' ? t('card.missiles', g.he + g.ap + g.heat + g.sabot)
      : [[g.sabot, 'card.sabot_s'], [g.ap, 'card.ap_s'], [g.heat, 'card.heat_s'], [g.he, 'card.he_s']].filter(([n]) => n > 0).map(([n, k]) => `${n} ${t(k)}`).join(' · ') || t('card.empty');
    row(t('card.direct_fire'), `<ul class="sensors weapons">${v.guns.map((g) => `<li class="${g.ready ? 'on' : 'off'}" title="${esc(t(g.kind))} · ${fmtNum(g.range_km, 1)} km">${esc(g.name)} <i>${rounds(g)}</i></li>`).join('')}</ul>`);
  }
}

/** Information card of a satellite (lot P11.3 bis). */
async function satCard(el, i) {
  const c = await invoke('sim_sat_card', { god: !!ST.ui.ares, sat: i });
  CARD.last = null;
  if (!c) { el.innerHTML = `<div class="empty">${t('sat.unknown')}</div>`; return; }
  const rows = [];
  const row = (k, v) => rows.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
  const hm = (u) => { const d = new Date(u * 1000), p2 = (x) => String(x).padStart(2, '0'); return `${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}`; };
  const km = (m) => `${n0(m / 1000)} km`;
  row(t('col.type'), `${esc(t(`space.cat.${c.category}`))}${c.nations.length ? ` · ${esc(c.nations.join(' '))}` : ''}`);
  row(t('sat.system'), `${esc(c.system_name)} · ${t('sat.count', c.count, c.published)}${c.planes > 1 ? ` · ${t('sat.planes', c.planes)}` : ''}`);
  row(t('card.position'), `${fmtNum(c.lat, 2)}° ${fmtNum(c.lon, 2)}° · ${km(c.alt)}`);
  row(t('sat.orbit'), `${t('sat.period', fmtNum(c.period / 60, 1))} · ${t('sat.incl', fmtNum(c.inclination, 1))}${c.eccentricity > 0.01 ? ` · e ${fmtNum(c.eccentricity, 3)}` : ''}`);
  row(t('sat.reference'), `${km(c.perigee)} × ${km(c.apogee)}`);
  row(t('sat.reach'), `${n0(c.reach_km)} km`);
  if (c.resolution != null) row(t('sat.resolution'), `${fmtNum(c.resolution, c.resolution < 1 ? 2 : 1)} m`);
  if (c.swath != null) row(t('sat.swath'), `${n0(c.swath / 1000)} km`);
  row(t('sat.elements'), esc(c.public ? t('sat.public', c.elements_date) : t('sat.classified')));
  const passes = c.passes.map((p) => `<li class="on">${hm(p.aos)} → ${p.open ? t('space.always') : hm(p.los)} <i>${Math.round(p.max_elev)}°</i></li>`).join('');
  const ph = photo(c.system);
  setCard(el, ident(c.name, c.system_name, c.side === 1 ? 1 : 0, ph.thumb), ph.figure, `<table>${rows.join('')}</table>`
    + `<div class="lab">${t(c.above ? 'sat.above' : 'sat.next')}</div>${passes ? `<ul class="sensors">${passes}</ul>` : `<div class="empty">${t('sat.no_pass')}</div>`}`
    + `<div class="note">${t('sat.note')}</div>`);
}

/** Point 27.62: card of an air base, readable during the simulation: installations in action
 *  (runways, fuel tanks, ammunition depots, shelters and hangars), munition stock, aircraft based
 *  there (on the ground, in a shelter, in the air, lost), each one selectable. Registry 26.42: the
 *  fuel stock of a base with a stock (kg, full loads of its aircraft), consumed by refuelling while
 *  a fuel tank is in action; a carrier's flight deck has its card too (from the ship's card). */
async function baseCard(el, i) {
  const list = await invoke('sim_bases', { god: !!ST.ui.ares });
  const b = list.find((x) => x.index === i);
  CARD.last = null;
  if (!b) { el.innerHTML = `<div class="empty">${t('base.unknown')}</div>`; return; }
  const rows = [];
  const row = (k, v) => rows.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
  const inst = (n, open, none) => (n[1] ? `<span class="${n[0] < n[1] ? 'warn' : ''}">${t('base.in_action', n[0], n[1])}</span>` : esc(t(none || 'base.none_modelled')))
    + (n[1] && !n[0] && open ? ` · <span class="warn">${esc(t(open))}</span>` : '');
  row(t('card.position'), `${fmtNum(b.lat, 3)}° N ${fmtNum(b.lon, 3)}° E`);
  row(t('base.runways'), inst(b.runways, 'base.closed'));
  row(t('base.fuel'), inst(b.fuel, 'base.no_refuel', 'base.fuel_free'));
  row(t('base.depots'), inst(b.depots, 'base.no_rearm', 'base.depot_free'));
  row(t('base.shelters'), inst(b.shelters));
  const stock = b.stock.length ? `<ul class="sensors weapons">${b.stock.map((x) => `<li class="on">${esc(x.name)} <i>${n0(x.count)}</i></li>`).join('')}</ul>` : esc(t('base.no_stock'));
  row(t('base.stock'), stock);
  row(t('base.fuel_stock'), b.fuel_kg == null ? esc(t('base.fuel_stock_none'))
    : `<span class="${b.fuel_loads != null && b.fuel_loads < 1 ? 'warn' : ''}">${n0(b.fuel_kg)} kg${b.fuel_loads != null ? ` · ${esc(t('base.fuel_loads', fmtNum(b.fuel_loads, 1)))}` : ''}</span>`);
  if (b.ship != null) row(t('base.ship'), `<button class="mini" data-selunit="${b.ship}">${esc(t('btn.select'))}</button>`);
  const order = { air: 0, ground: 1, shelter: 2, lost: 3 };
  const ac = b.aircraft.slice().sort((x, y) => order[x.state] - order[y.state] || x.name.localeCompare(y.name));
  const count = (k) => ac.filter((x) => x.state === k).length;
  const sum = ['air', 'ground', 'shelter', 'lost'].filter((k) => count(k)).map((k) => t(`base.ac_${k}`, count(k))).join(' · ');
  row(t('base.aircraft'), ac.length ? `${sum}<ul class="sensors">${ac.map((x) => `<li class="${x.state === 'lost' ? 'off' : 'on'}">${x.state === 'lost' ? esc(x.name) : `<button class="mini" data-selunit="${x.id}">${esc(x.name)}</button>`} <i>${esc(x.platform)} · ${esc(t(`base.state_${x.state}`))}</i></li>`).join('')}</ul>` : esc(t('base.no_aircraft')));
  const s = b.side == null ? 2 : b.side;
  setCard(el, ident(b.name, t('base.kind'), s === 2 ? 0 : s), '', `<table>${rows.join('')}</table><div class="note">${t('base.note')}</div>`);
}

/** Damage of an enemy contact as the player's side saw it (decision of P, 02/12/2026): the level
 *  its fire reached (hit, damaged, destroyed) and the systems it was seen to hit; never the true
 *  state of the unit. */
function seenBlock(c) {
  const col = { none: HEALTH_C2[3], hit: HEALTH_C2[2], damaged: HEALTH_C2[1], destroyed: HEALTH_C2[0] }[c.seen] || HEALTH_C2[3];
  let h = `<div class="lab">${t('state.seen_title')}<span>${t(`state.seen.${c.seen}`)}</span></div>`;
  if (c.seen !== 'none') h += `<div class="hbar"><i style="width:${{ hit: 75, damaged: 45, destroyed: 100 }[c.seen]}%;background:${col}"></i></div>`;
  // Lot M26 (point 26.25): the identified vehicle from above, in the level seen only.
  if (c.veh) h += vehDiagram(c.veh, { seen: c.seen });
  if (c.seen_systems.length) {
    const groups = ['propulsion', 'sensor', 'weapon', 'command'];
    h += '<div class="parts">' + groups.map((g) => {
      const list = c.seen_systems.filter((p) => p.group === g);
      if (!list.length) return '';
      return `<div class="pg"><span class="k">${t(`state.group.${g}`)}</span><ul>${list.map((p) => `<li class="${p.destroyed ? 'destroyed' : 'down'}">${esc(p.name)} <i>${t(p.destroyed ? 'state.destroyed' : 'state.seen_hit')}</i></li>`).join('')}</ul></div>`;
    }).join('') + '</div>';
  }
  return h + `<div class="note">${t('state.seen_note')}</div>`;
}

/** Card of an identified enemy contact (request of P, 02/12/2026): what the base says of its
 *  platform (photo, general information, sensors, weapons and comms as links to their sheets),
 *  the track's estimated position, speed and heading, and the damage its side saw. Stores
 *  in hand, task, mission and rules of the enemy are not shown. */
async function contactCard(el, cid) {
  const c = await invoke('sim_contact_card', { contact: cid });
  CARD.last = null;
  if (!c) { el.innerHTML = `<div class="empty">${t('card.contact_lost')}</div>`; return; }
  // Request of P (18/12/2026): a contact not yet identified gets a short card (its state, what the
  // track says of it, how to identify it) instead of nothing.
  if (c.unit == null) {
    const rows = [];
    const row = (k, v) => rows.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    // Registry 46.12 (P, 19/12/2026): the track in a read-only band, the posture first.
    row(t('col.posture'), `<select class="posture" data-posture="${c.contact}"><option value="none"${c.posture ? '' : ' selected'}>${esc(t('posture.none'))}</option>${POSTURE_KEYS.map((k) => `<option value="${k}"${c.posture === k ? ' selected' : ''}>${esc(t(`posture.${k}`))}</option>`).join('')}</select>`);
    row(t('card.contact'), `C${c.contact} · ${esc(t(c.cls === 1 ? 'cls.classified' : 'cls.detected'))}${c.domain ? ' · ' + esc(t(c.domain)) : ''}`);
    row(t('card.position'), `${fmtNum(c.lat, 3)}° N ${fmtNum(c.lon, 3)}° E`);
    if (CARD.sliding) return;
    setCard(el, ident(c.domain ? t(c.domain) : t('cls.detected'), t('card.unidentified_contact') + raidText(c), c.cls === 1 ? 1 : 3, '') + contactBand(c, c.domain === 'dom.air', c.domain === 'dom.ground'), '', `<table>${rows.join('')}</table><p class="hint">${esc(t('card.how_identify'))}</p>`);
    el.querySelector(':scope > .c-fig').hidden = false;
    return;
  }
  const u = await invoke('sim_unit', { id: c.unit });
  if (!u) { el.innerHTML = `<div class="empty">${t('card.contact_lost')}</div>`; return; }
  const rows = [];
  const row = (k, v) => rows.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
  // F-34: the player's posture on the contact, changed here too; first (registry 46.12, P
  // 19/12/2026), the track itself in a read-only band above.
  row(t('col.posture'), `<select class="posture" data-posture="${c.contact}"><option value="none"${c.posture ? '' : ' selected'}>${esc(t('posture.none'))}</option>${POSTURE_KEYS.map((k) => `<option value="${k}"${c.posture === k ? ' selected' : ''}>${esc(t(`posture.${k}`))}</option>`).join('')}</select>`);
  row(t('col.type'), `${dbLink(u.category, u.platform_key)}${u.nations ? ' · ' + esc(u.nations) : ''}`);
  if (u.vehicle && u.vehicle.class) row(t('card.class'), esc(u.vehicle.class));
  row(t('card.contact'), `C${c.contact}`);
  row(t('card.position'), `${fmtNum(c.lat, 3)}° N ${fmtNum(c.lon, 3)}° E`);
  if (u.sensors.length) row(t('col.sensors'), `<ul class="sensors">${u.sensors.map((x) => `<li class="on" title="${esc(t(x.kind))} · ${Math.round(x.range_km)} km">${dbLink(x.name, x.key)} <i>${esc(t(x.kind))}</i></li>`).join('')}</ul>`);
  if (u.weapons && u.weapons.length) {
    const seen = new Set();
    const list = u.weapons.filter((w) => w.kind !== 'wk.decoy' && !seen.has(w.name) && seen.add(w.name)).map((w) => `<li class="on">${dbLink(w.name, w.key)} <i>${esc(t(w.kind))}</i></li>`).join('');
    if (list) row(t('card.weapons'), `<ul class="sensors weapons">${list}</ul>`);
  }
  if (u.comms) {
    const means = u.comms.means.filter((x) => x.role !== 'means.weapon_link').map((x) => `<li class="on">${dbLink(x.name, x.key)} <i>${esc(t(x.role))}</i></li>`).join('');
    if (means) row(t('card.comms'), `<ul class="sensors">${means}</ul>`);
  }
  if (u.vehicle) vehicleRows(u.vehicle, false, row, !ST.ui.ares);
  if (CARD.sliding) return;
  const ph = photo(u.platform_key);
  const m = ST.meta.get(c.unit);
  c.depth = u.kind === 'sea' && c.alt < -1;
  setCard(el, ident((m && m.platform) || u.category, t('card.identified_contact') + raidText(c), 1, ph.thumb) + contactBand(c, u.kind === 'air', u.kind === 'ground'), ph.figure, `<table>${rows.join('')}</table>${seenBlock(c)}`);
  el.querySelector(':scope > .c-fig').hidden = false;
}

/** Registry 46.12 (P, 19/12/2026): the band of a contact's card, read-only: altitude or depth
 *  (or its class), speed and heading as the track gives them (none for a bearing-only track),
 *  and how good the track is (error, age). */
/** Registry 46.6: the number of aircraft in a contact (a raid of aircraft the sensors do not
 *  tell apart), after the kind of contact. */
function raidText(c) { return c.count > 1 ? ` · ${t('contact.raid', c.count >= 4 ? '4+' : String(c.count))}` : ''; }

function contactBand(c, air, ground) {
  const cell = (k, v, sub = '') => `<div><span class="k">${k}</span><span class="v">${v}</span><span class="s">${sub}</span></div>`;
  const first = air ? cell(t('card.altitude'), fmtAlt(c.alt), `FL${String(Math.max(0, Math.round(c.alt / 30.48))).padStart(3, '0')}`)
    : c.depth ? cell(t('card.depth'), fmtAlt(-c.alt)) : cell(t('card.band_class'), esc(t(c.cls === 2 ? 'cls.identified' : c.cls === 1 ? 'cls.classified' : 'cls.detected')));
  const spd = c.passive ? '—' : OPTS.units === 'mixed' ? (ground ? `${Math.round(c.spd * 3.6)} km/h` : `${Math.round(c.spd * KT)} kt`) : fmtSpd(c.spd, ground);
  return `<div class="cband">${first}${cell(t('card.speed'), spd, c.passive ? t('card.band_bearing') : '')}`
    + cell(t('card.heading'), c.passive ? '—' : `${String(Math.round(c.hdg) % 360).padStart(3, '0')}°`)
    + cell(t('card.band_track'), c.error > 0 ? `± ${fmtDist(c.error)}` : '—', t('card.contact_age', Math.round(c.age))) + '</div>';
}

async function refreshCard() {
  const el = document.getElementById('card');
  clearTimeout(CARD.timer);
  CARD.timer = setTimeout(refreshCard, 500);
  const s = ST.ui;
  // Registry 53.10 (P, 27/12/2026): a choice list of the card closed itself at the next redraw
  // (twice a second). While a list of the card has the focus, the card is not redrawn, up to 15 s
  // (a list left focused without a choice); a choice blurs it (listener in the card setup).
  const ae = document.activeElement;
  if (el && ae && ae.tagName === 'SELECT' && el.contains(ae)) {
    CARD.held = CARD.held || Date.now();
    if (Date.now() - CARD.held < 15000) return;
  }
  CARD.held = 0;
  try {
    if (s.formation != null || s.selected.length > 1) {
      // Lot V0d: not redrawn while a choice list of the group is open.
      const busy = document.activeElement && document.activeElement.matches && document.activeElement.matches('select[data-gtarget],select[data-gmission]');
      if (!CARD.sliding && !busy) await formationCard(el);
      return;
    }
    // An identified contact chosen on the map (request of P, 02/12/2026).
    if (s.contact != null && !s.selected.length) { await contactCard(el, s.contact); return; }
    // Lot P11.3 bis: a satellite chosen on the map or in the Space window.
    if (s.sat != null && !s.selected.length) { await satCard(el, s.sat); return; }
    // Point 27.62: an air base chosen on the map.
    if (s.base != null && !s.selected.length) { await baseCard(el, s.base); return; }
    const id = s.selected.length ? s.selected[0] : null;
    if (id == null) { el.innerHTML = `<div class="empty">${t('card.select_unit')}</div>`; CARD.last = null; return; }
    const u = await invoke('sim_unit', { id });
    const m = ST.meta.get(id);
    if (!u || !m) { el.innerHTML = `<div class="empty">${t('card.unknown_unit')}</div>`; return; }
    const kt = u.spd * 1.94384, rows = [], rowsC = [], rowsT = [];
    const row = (k, v) => rows.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    // Request of P (19/12/2026): the card in three tabs, Infos (all but what follows), Controls
    // (fuel, conduct) and Tactic (emissions, rules, tactics); rows of the last two kept apart.
    const rowC = (k, v) => rowsC.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    const rowT = (k, v) => rowsT.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    // Option B (P, 19/12/2026): Situation, Controls, Tactic (weapons first), Platform; the rows
    // the status band shows (task, altitude, speed, heading) only on a card without tabs.
    const rowsW = [], rowsP = [], rowsX = [];
    // The weapon list takes the whole width of the Engagement section (it carries its own names).
    const rowW = (k, v) => rowsW.push(k === t('card.weapons') ? `<tr class="full"><td colspan="2">${v}</td></tr>` : `<tr><th>${k}</th><td>${v}</td></tr>`);
    const rowP = (k, v) => rowsP.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    const rowX = (k, v) => rowsX.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    // Vehicle rows: armour and fit to Platform, ammunition and smoke to Tactic, the rest to Situation.
    const rowV = (k, v) => ([t('card.direct_fire'), t('card.smoke')].includes(k) ? rowW : [t('card.crew'), t('card.state')].includes(k) ? row : rowP)(k, v);
    rowP(t('col.type'), `${dbLink(u.category, u.platform_key)}${u.nations ? ' · ' + esc(u.nations) : ''}`);
    // Point 7.7: a unit given to the AI (delegation, allies).
    if (u.ai_cmd) row(t('deleg.card'), `<span class="warn">${esc(t('deleg.card_value'))}</span>`);
    // Registry 26.42: a ship with a flight deck opens the card of its embarked air base.
    if (u.kind === 'sea') {
      const deck = (await invoke('sim_bases', { god: !!ST.ui.ares }).catch(() => [])).find((x) => x.ship === id);
      if (deck) row(t('base.deck'), `<button class="mini" data-selbase="${deck.index}">${esc(t('base.open'))}</button> <i>${esc(t('base.ac_count', deck.aircraft.length))}${deck.fuel_kg != null ? ` · ${n0(deck.fuel_kg)} kg` : ''}</i>`);
    }
    rowX(t('card.task'), esc(u.task));
    row(t('card.position'), `${fmtNum(u.lat, 3)}° N ${fmtNum(u.lon, 3)}° E`);
    if (u.kind === 'air') rowX(t('card.altitude'), `${fmtAlt(u.alt)} · FL${String(Math.max(0, Math.round(u.alt / 30.48))).padStart(3, '0')}${Math.abs(u.vs) > 1 ? ` · ${u.vs > 0 ? '↑' : '↓'} ${Math.round(Math.abs(u.vs) * 196.85)} ft/min` : ''}`);
    else if (u.kind === 'sea' && u.alt < -1) rowX(t('card.depth'), fmtAlt(-u.alt));
    rowX(t('card.speed'), OPTS.units === 'mixed' ? `${Math.round(kt)} kt · ${Math.round(u.spd * 3.6)} km/h` : fmtSpd(u.spd, u.kind === 'ground'));
    rowX(t('card.heading'), `${String(Math.round(u.hdg) % 360).padStart(3, '0')}°`);
    let gauge = '';
    if (u.fuel_max > 0) {
      const f = Math.max(0, Math.min(1, u.fuel / u.fuel_max)), b = u.bingo > 0 ? Math.min(1, u.bingo / u.fuel_max) : 0;
      const gc = b > 0 && f <= b ? 'low' : f < 0.25 ? 'warn' : '';
      // Segmented gauge (proposal E), bingo mark across it.
      const lit = Math.round(20 * f);
      // Lot M15 (point 24.36): an electric aircraft's reserve is its battery's energy (J).
      const qty = u.electric ? (v) => fmtEnergy(v, u.fuel_max) : (v) => `${n0(v)} kg`;
      const amount = u.electric ? `${fmtEnergy(u.fuel, u.fuel_max, false)} / ${fmtEnergy(u.fuel_max)}` : `${n0(u.fuel)} / ${n0(u.fuel_max)} kg`;
      gauge = `<div class="fuel"><div class="lab">${t(u.electric ? 'card.battery' : 'card.fuel')}<span>${amount}</span></div>`
        + `<div class="gauge ${gc}">${Array.from({ length: 20 }, (_, i) => `<i class="${i < lit ? 'on' : ''}"></i>`).join('')}${b > 0 ? `<b style="left:${(100 * b).toFixed(1)}%" title="bingo"></b>` : ''}</div>`
        + `<small class="${gc}">${Math.round(100 * f)} %${b > 0 ? ` · bingo ${qty(u.bingo)}` : ''}</small></div>`;
    }
    if (u.battery_max > 0) rowC(t('card.battery'), `${Math.round(100 * u.battery / u.battery_max)} % · ${fmtEnergy(u.battery, u.battery_max, false)} / ${fmtEnergy(u.battery_max)}`);
    // Registry 27.9: air-independent reserve of a conventional submarine, and what it still lasts
    // at the plant's top speed.
    if (u.aip_max > 0) {
      const days = (u.aip_left || 0) / 86400;
      const left = days >= 1 ? t('card.aip_days', fmtNum(days, 1)) : t('card.aip_hours', fmtNum((u.aip_left || 0) / 3600, 1));
      rowC(t('card.aip'), `${Math.round(100 * Math.max(0, u.aip) / u.aip_max)} % · ${fmtEnergy(Math.max(0, u.aip), u.aip_max, false)} / ${fmtEnergy(u.aip_max)} · ${t('card.aip_left', left, fmtSpd(u.aip_speed))}`);
    }
    // Lots M11-M12: fuel cargo, dipping sonar, minelaying.
    if (u.cargo_t != null) row(t('card.cargo'), `${n0(u.cargo_t)} t`);
    // Lot P20.10: transport of units: the carrier it is aboard; a carrier's units, room and order.
    if (u.transport) {
      const tr = u.transport;
      if (tr.aboard) row(t('card.aboard'), escapeHtml(tr.aboard));
      if (tr.capacity) {
        const room = [];
        if (tr.persons[1] > 0) room.push(t('card.lift_persons', tr.persons[0], tr.persons[1]));
        if (tr.vehicles[1] > 0) room.push(t('card.lift_vehicles', tr.vehicles[0], tr.vehicles[1]));
        if (tr.mass_t[1] > 0) room.push(t('card.lift_mass', fmtNum(tr.mass_t[0], 1), fmtNum(tr.mass_t[1], 1)));
        row(t('card.lift'), room.join(' · ') || '—');
      }
      if (tr.passengers.length) row(t('card.passengers'), tr.passengers.map(escapeHtml).join(', '));
      if (tr.order) row(t('card.lift_order'), t(`card.lift_order_${tr.order}`));
    }
    if (u.stores != null) row(t('card.stores'), t('card.stores_n', u.stores));
    if (u.dipping != null) row(t('card.dipping'), t(u.dipping ? 'dip.lowered' : 'dip.raised'));
    if (u.laying != null) row(t('card.laying'), t('mines.count', u.laying));
    // Point 26.12: air logistics of an aircraft (refuelling, relief, reserve) and a tanker's offload.
    if (u.airlog) {
      const al = u.airlog;
      if (al.state) row(t('card.airlog'), esc(t(`al.st.${al.state}`, al.other ? al.other[1] : '', n0(al.received))) + (al.other ? ` <button class="mini" data-selunit="${al.other[0]}">${t('btn.select')}</button>` : ''));
      if (al.tanker) row(t('card.offload'), al.offload != null ? `${n0(al.offload)} kg` : '—');
    }
    const own = m.side === 0 && u.alive;
    let emcon = '';
    if (u.sensors.length) {
      // Emission states: order keyword, key of the state, key of the button.
      const LEVELS = [['silent', 'emcon.silent', 'btn.emcon_silent'], ['navigation', 'emcon.navigation', 'btn.emcon_nav'], ['radars', 'emcon.radars', 'btn.emcon_radars'], ['active', 'emcon.active', 'btn.emcon_active']];
      const keyOf = (k) => (LEVELS.find((l) => l[0] === k) || [])[1];
      if (keyOf(CARD.pending.get(id)) === u.emcon) CARD.pending.delete(id);
      const pending = CARD.pending.get(id);
      const note = pending ? `<div class="note">${t('card.order_sent')}</div>` : '';
      // Lot P9.3: the posture its levels ask for, and where it comes from.
      const want = u.emcon_want ? `<span class="from">${esc(t('card.emcon_want', t(u.emcon_want), u.emcon_from || ''))}</span>` : '';
      emcon = own ? `<div class="lab">${t('card.emissions')}${want}</div><div class="seg">${LEVELS.map(([k, key, b]) => `<button data-emcon="${k}" class="${pending === k ? 'pending' : !pending && u.emcon === key ? 'on' : ''}">${t(b)}</button>`).join('')}</div>${note}` : '';
      if (!emcon) rowT(t('card.emissions'), esc(t(u.emcon)));
      rowT(t('col.sensors'), `<ul class="sensors">${u.sensors.map((x) => `<li class="${x.on ? (x.emits ? 'emit' : 'on') : 'off'}" title="${esc(t(x.kind))} · ${Math.round(x.range_km)} km">${dbLink(x.name, x.key)} <i>${esc(t(x.kind))}</i></li>`).join('')}</ul>`);
    }
    let roe = '';
    if ((u.weapons && u.weapons.length) || (u.vehicle && u.vehicle.guns.length)) {
      // Lot P9.5: where the rules come from, and a way back to the inherited rules.
      roe = own ? `<div class="lab">${t('card.roe')}<span class="from">${esc(u.roe_from || '')}</span></div><div class="seg">${ROE_BUTTONS.map(([k, key, b]) => `<button data-roe="${k}" class="${u.roe === key ? 'on' : ''}">${t(b)}</button>`).join('')}`
        + `${u.roe_own ? `<button data-clearroe="1" title="${t('doc.inherit_hint')}">${t('doc.inherit')}</button>` : ''}</div>` : '';
      if (!own) rowT(t('card.roe'), esc(t(u.roe)));
      // Lot P9.5: the rules in force by domain of contact, and the unit's own domain settings.
      if (own && u.roe_dom) {
        const opts = (code) => [['inherit', 'doc.inherit', 0], ['free', 'btn.roe_free', 1], ['tight', 'btn.roe_tight', 2], ['hold', 'btn.roe_hold', 3]]
          .map(([k, l, c]) => `<option value="${k}" ${code === c ? 'selected' : ''}>${t(l)}</option>`).join('');
        roe += `<div class="domroe">${DOM_ROE.map(([k, l], i) => `<label class="${u.roe_dom_own[i] ? 'own' : ''}"><span>${t(l)}</span><b>${t(u.roe_dom[i])}</b>`
          + `<select data-domroe="${k}" aria-label="${t(l)}">${opts(u.roe_dom_own[i])}</select></label>`).join('')}</div>`;
      }
    }
    // Point 26.2: air tactics of an aircraft (in force, and its own settings: inherit, on, off).
    if (own && u.air_tactics) {
      const opts = (code) => [['inherit', 'doc.inherit', 0], ['on', 'tac.on', 1], ['off', 'tac.off', 2]]
        .map(([k, l, c]) => `<option value="${k}" ${code === c ? 'selected' : ''}>${t(l)}</option>`).join('');
      roe += `<div class="lab">${t('tac.title')}</div><div class="domroe airtac">${AIR_TACTICS.map(([k, l], i) => `<label class="${u.air_tactics_own[i] ? 'own' : ''}" title="${esc(t(`${l}_hint`))}"><span>${t(l)}</span><b>${t(u.air_tactics[i] ? 'tac.is_on' : 'tac.is_off')}</b>`
        + `<select data-airtac="${k}" aria-label="${t(l)}">${opts(u.air_tactics_own[i])}</select></label>`).join('')}`
        // Registry 53.2: the game rules of the air tactics (off by default), same command.
        + (u.air_rules ? AIR_RULES.map(([k, l], i) => `<label class="${u.air_rules_own[i] ? 'own' : ''}" title="${esc(t(`${l}_hint`))}"><span>${t(l)}</span><b>${t(u.air_rules[i] ? 'tac.is_on' : 'tac.is_off')}</b>`
          + `<select data-airtac="${k}" aria-label="${t(l)}">${opts(u.air_rules_own[i])}</select></label>`).join('') : '')
        + '</div>';
    }
    // Point 26.14: depth reflex of a submarine (in force, and its own setting: inherit, on, off).
    if (own && u.sub_reflex != null) {
      const opts = (code) => [['inherit', 'doc.inherit', 0], ['on', 'tac.on', 1], ['off', 'tac.off', 2]]
        .map(([k, l, c]) => `<option value="${k}" ${code === c ? 'selected' : ''}>${t(l)}</option>`).join('');
      roe += `<div class="lab">${t('sub.title')}</div><div class="domroe airtac"><label class="${u.sub_reflex_own ? 'own' : ''}" title="${esc(t('sub.reflex_hint'))}"><span>${t('sub.reflex')}</span><b>${t(u.sub_reflex ? 'tac.is_on' : 'tac.is_off')}</b>`
        + `<select data-subreflex="1" aria-label="${t('sub.reflex')}">${opts(u.sub_reflex_own)}</select></label></div>`
        // Point 27.8: off for this boat (a depth order switches it off): how to switch it back.
        + (u.sub_reflex_own === 2 ? `<div class="small">${esc(t('sub.off_unit_hint'))}</div>` : '');
    }
    // Lot M31d (point 26.22): field or rocket artillery: set up or not, shoot and scoot (in force, own setting).
    if (own && u.arty != null) {
      const opts = (code) => [['inherit', 'doc.inherit', 0], ['on', 'tac.on', 1], ['off', 'tac.off', 2]]
        .map(([k, l, c]) => `<option value="${k}" ${code === c ? 'selected' : ''}>${t(l)}</option>`).join('');
      const st = u.arty === 'setup' && u.arty_until != null ? t('art.setup', fmtHm(u.arty_until)) : t(`art.${u.arty === 'ready' ? 'ready' : u.arty}`);
      roe += `<div class="lab">${t('art.title')} · ${esc(st)}</div><div class="domroe airtac"><label class="${u.scoot_own ? 'own' : ''}" title="${esc(t('art.scoot_hint'))}"><span>${t('art.scoot')}</span><b>${t(u.scoot ? 'tac.is_on' : 'tac.is_off')}</b>`
        + `<select data-scoot="1" aria-label="${t('art.scoot')}">${opts(u.scoot_own)}</select></label></div>`;
    }
    if (u.formation) row(t('card.formation'), `${esc(u.formation[1])} <button class="mini" data-selform="${u.formation[0]}">${t('btn.select')}</button>`);
    // Lot P9.3: the rest of the doctrine in force (mission, reflexes, automatic return).
    if (u.mission) rowX(t('card.mission'), esc(u.mission[1]));
    if (own) rowT(t('card.reflexes'), t(u.reflexes ? 'card.reflexes_on' : 'card.reflexes_off'));
    if (own && u.kind === 'air') rowC(t('card.auto_rtb'), u.auto_rtb ? t('card.auto_rtb_on', n0(u.bingo)) : t('card.auto_rtb_none'));
    if (u.vehicle) vehicleRows(u.vehicle, own, rowV);
    if (u.comms) {
      const c = u.comms;
      const st = c.state === 'net.linked' ? (c.is_root ? t('card.net_root') : t('card.net_linked', esc(c.quality), Math.round(c.delay_s)) + (c.via ? ` · ${t('card.net_via', esc(c.via))}` : '')) : esc(t(c.state));
      row(t('card.network'), `${st}${own ? ` <button class="mini" data-radio="${c.silent ? 'off' : 'on'}">${t(c.silent ? 'btn.transmit' : 'btn.radio_silence')}</button>` : ''}`);
      if (c.delays !== 'delays.none') row(t('card.order_delays'), esc(t(c.delays)));
      const km = (r) => r > 0 ? `${Math.round(r)} km` : t('card.no_limit');
      const means = c.means.filter((x) => x.role !== 'means.weapon_link').map((x) => `<li class="on" title="${esc(t(x.role))} · ${km(x.range_km)} · ${esc(x.quality)} · ${t('card.per_relay', Math.round(x.delay_s))}${x.jam_resistant ? ` · ${t('card.jam_resistant')}` : ''}${x.relay ? ` · ${t('card.relay')}` : ''}">${dbLink(x.name, x.key)} <i>${esc(t(x.role))}${x.relay ? ` · ${t('card.relay')}` : ''}</i></li>`).join('');
      if (means) rowP(t('card.comms'), `<ul class="sensors">${means}</ul>`);
    }
    // Lot P11.5.g: satellite navigation (drones, ships, units under jamming).
    if (u.gnss) row(t('card.gnss'), esc(u.gnss));
    if (u.satlink) row(t('card.satlink'), esc(u.satlink));
    // Lot M30a (point 27.22): one switch per kind of jammer when the unit carries several.
    const jams = u.jammers || [];
    if (jams.length > 1 && own) {
      rowT(t('card.jamming'), `<button class="mini" data-jam="${u.jamming ? 'off' : 'on'}">${t(u.jamming ? 'btn.jam_stop_all' : 'btn.jam_start_all')}</button>`);
      for (const [k, on] of jams) rowT(`&nbsp;· ${t(`jam.kind${k}`)}`, `<button class="mini" data-jamk="${k}" data-jamon="${on ? 'off' : 'on'}">${t(on ? 'btn.jam_stop' : 'btn.jam_start')}</button>`);
    } else if (u.jamming != null) rowT(t('card.jamming'), own ? `<button class="mini" data-jam="${u.jamming ? 'off' : 'on'}">${t(u.jamming ? 'btn.jam_stop' : 'btn.jam_start')}</button>` : t(u.jamming ? 'card.jam_on' : 'card.jam_off'));
    // Lot P9.6 bis: the damage state is a block of its own (below).
    if (u.weapons && u.weapons.length) {
      const km = (r) => { const m2 = Math.max(...r); return m2 > 0 ? `${Math.round(m2)} km` : ''; };
      const list = u.weapons.filter((w) => w.kind !== 'wk.decoy' || w.ready + w.reserve > 0).map((w) => {
        const canFire = own && !w.out && w.ready > 0 && w.kind !== 'wk.decoy' && Math.max(...w.range_km) > 0;
        return `<li class="${w.out ? 'off' : w.ready > 0 ? 'on' : 'off'}" title="${esc(t(w.kind))} · ${km(w.range_km)}">${dbLink(w.name, w.key)} <i>${w.ready}${w.reserve ? `+${w.reserve}` : ''}${w.kept ? ` · ${t('card.kept', w.kept)}` : ''}${w.busy ? ` · ${t('card.salvo_busy')}` : ''}${w.out ? ` · ${t('card.out_of_action')}` : ''}</i>${canFire ? `<span class="cut fire">${w.loiter ? `<button data-loiter="${w.launcher}" title="${esc(t('loiter.hint'))}">${t('btn.loiter')}</button> ` : ''}<button data-fire="${w.launcher}">${t('btn.fire')}</button></span>` : ''}</li>`;
      }).join('');
      rowW(t('card.weapons'), `<ul class="sensors weapons">${list}</ul>`);
      // Registry 50.7: rounds kept from the unit's own automatic fire (fire reserve), a share of
      // what it carries now; an attack order may spend them. The share shown is the nearest one
      // to the rounds kept of the first weapon held back.
      const armed = u.weapons.filter((w) => w.kind !== 'wk.decoy' && w.kind !== 'wk.droptank');
      if (own && armed.length) {
        const k = armed.find((w) => w.kept > 0);
        const share = k ? 100 * k.kept / Math.max(1, armed.filter((w) => w.name === k.name).reduce((a, w) => a + w.ready + w.reserve, 0)) : 0;
        const levels = [0, 20, 50, 100];
        const cur = k ? levels.slice(1).reduce((b, x) => (Math.abs(x - share) < Math.abs(b - share) ? x : b), 20) : 0;
        const opts = levels.map((x) => `<option value="${x}"${x === cur ? ' selected' : ''}>${x ? `${x} %` : t('card.reserve_none')}</option>`).join('');
        rowC(t('card.reserve'), `<select data-firereserve aria-label="${esc(t('card.reserve'))}" title="${esc(t('card.reserve_hint'))}">${opts}</select>`);
      }
    }
    // Lot P18.2b: the configuration the aircraft takes at its rearmings, and why it was refused.
    if (own && u.rearm) {
      const r = u.rearm;
      const opts = `<option value=""${r.order == null ? ' selected' : ''}>${t('rearm.auto')}</option>` + r.choices.map((c) =>
        `<option value="${c.i}"${r.order === c.i ? ' selected' : ''}${c.barred ? ' disabled' : ''} title="${esc(c.stores)}">${esc(c.name)}${c.template ? ` · ${t('rearm.template')}` : ''}${c.barred ? ` · ${t('rearm.barred')}` : ''}</option>`).join('');
      const pick = r.choices.find((c) => c.i === r.order);
      const wait = r.order != null && r.ok == null ? `<div class="hint">${t(r.grounded ? 'rearm.now' : 'rearm.next')}</div>` : '';
      const said = r.outcome ? `<div class="${r.ok ? 'hint' : 'note'}">${esc(r.outcome)}</div>` : '';
      rowC(t('card.rearm'), `<select data-rearm>${opts}</select>${pick ? `<div class="hint">${esc(pick.stores)}</div>` : ''}${wait}${said}`);
    }
    CARD.last = u;
    const state = stateBlock(u);
    const conduct = own ? conductBlock(u) : '';
    // "Why?" asked every 2 s at most (the card is redrawn twice a second).
    let why = '';
    if (own) {
      const now = performance.now();
      if (!CARD.why || CARD.why.id !== id || now - CARD.why.at > 2000) {
        try { CARD.why = { id, at: now, w: await invoke('sim_why', { id }) }; } catch { /* engine busy */ }
      }
      const w = CARD.why && CARD.why.id === id ? CARD.why.w : [];
      why = `<div class="lab">${t('why.title')}</div><ul class="why">${w.map((x) => `<li class="${x.level}">${esc(x.text)}</li>`).join('')}</ul>`;
    }
    const atk = own && u.attack != null ? `<div class="lab">${t('card.attack')}<span>C${u.attack}</span></div><div class="seg"><button data-cancelatk="1">${t('btn.cancel_attack')}</button></div>` : '';
    // A slider being dragged is not redrawn under the pointer.
    if (CARD.sliding) return;
    const ph = photo(u.platform_key);
    const tbl = (r2) => (r2.length ? `<table>${r2.join('')}</table>` : '');
    const head = ident(m.name, m.platform || '', m.side, ph.thumb);
    if (!own) {
      setCard(el, head, ph.figure, `${tbl([...rowsX, ...rows, ...rowsW, ...rowsC, ...rowsT, ...rowsP])}${gauge}${state}<div class="ctl">${roe}${emcon}</div>`);
      el.querySelector(':scope > .c-fig').hidden = false;
    } else {
      // Option B (P, 19/12/2026): all four tabs drawn (the card is redrawn twice a second), the
      // others hidden; the photo, general information and sources (kept apart, not redrawn) show
      // on the Platform tab only. A mark on a tab: a warning of the unit's reasoning (Tactic), the
      // fuel near its bingo (Controls).
      const sec = (k) => `<div class="csec">${t(k)}</div>`;
      const warn = (CARD.why && CARD.why.id === id ? CARD.why.w : []).some((x) => x.level === 'warn');
      const alert = { tactic: warn, controls: u.fuel_max > 0 && u.bingo > 0 && u.fuel <= 1.25 * u.bingo };
      const panes = [
        ['situation', `<div class="ctl">${why}</div>${rows.length ? sec('card.sec_situation') + tbl(rows) : ''}${state}`],
        // The fuel and its bingo are in the band, above every tab (no second gauge here).
        ['controls', `${tbl(rowsC)}<div class="ctl">${conduct}</div>`],
        ['tactic', `<div class="ctl">${atk}</div>${rowsW.length ? sec('card.sec_engagement') + tbl(rowsW) : ''}<div class="ctl">${roe}${emcon}</div>${tbl(rowsT)}`],
        ['platform', tbl(rowsP)],
      ];
      const tabs = `<div class="ctabs" role="tablist">${panes.map(([k]) => `<button role="tab" data-ctab="${k}">${t(`card.tab_${k}`)}${alert[k] ? '<span class="cn">●</span>' : ''}</button>`).join('')}</div>`;
      setCard(el, head + cardBand(u) + tabs, ph.figure, panes.map(([k, h]) => `<div class="cpane" data-cpane="${k}">${h}</div>`).join(''));
      showCardTab(el);
    }
    // Lot P9.7: F5/F8 (weapons), F9 (sensors), F10 (state) open the card on that block (its tab).
    if (CARD.focus) {
      const want = CARD.focus; CARD.focus = null;
      if (own) { CARD.tab = want === 'state' ? 'situation' : 'tactic'; showCardTab(el); }
      const th = (key) => [...el.querySelectorAll('th')].find((x) => x.textContent === t(key));
      const target = want === 'state' ? (el.querySelector('.parts') || th('card.state')) : th(want === 'weapons' ? 'card.weapons' : 'col.sensors');
      const row = target && (target.closest('tr') || target);
      if (row) { row.scrollIntoView({ block: 'center' }); row.classList.add('focus'); setTimeout(() => row.classList.remove('focus'), 1500); }
    }
  } catch (e) { report('card', e); }
}

// ---- Conduct of a unit (lot P9.3 bis, asked by P): ordered speed, altitude or depth, heading,
// as each kind of platform allows. Buttons only (the card is redrawn twice a second).
const KT = 1.94384;
function conductBlock(u) {
  const ground = u.kind === 'ground', air = u.kind === 'air', sub = u.max_depth < 0;
  if (u.kind === 'kinematic' || u.max_spd <= 0) return '';
  const unit = ground ? 'km/h' : 'kt', f = ground ? 3.6 : KT;
  const top = Math.round(u.max_spd * f);
  // Sliders (P, 21/11/2026): the value shows while dragging, the order goes when let go. The
  // actual value next to the ordered one: aircraft climb and submarines dive at their own rate.
  const now = (actual, ordered, text) => `<span class="now${Math.abs(actual - ordered) > (air ? 30 : 2) ? ' moving' : ''}">${text}</span>`;
  let h = `<div class="lab">${t('card.conduct')}</div>`;
  h += `<div class="crow"><span class="k">${t('card.ordered_speed')}</span><b data-out="spd">${n0(u.cmd_spd * f)} ${unit}</b>`
    + `<input type="range" data-slider="spd" min="0" max="${top}" step="${ground ? 1 : 5}" value="${Math.round(u.cmd_spd * f)}" data-f="${f}" data-unit="${unit}" aria-label="${t('card.ordered_speed')}">`
    + now(u.spd * f, u.cmd_spd * f, t('card.actual', `${n0(u.spd * f)} ${unit}`)) + '</div>';
  // Registry 46.11 (P, 19/12/2026): the unit's typical speeds, from its own model (aircraft:
  // loiter, cruise, military, max; ships: economic, max; submarines: silent, AIP; ground: off
  // road, road), one button each.
  const marks = u.speed_marks || [];
  if (u.escort) h += `<div class="hint">${t('card.escort_speed', esc(u.escort))}</div>`;
  if (marks.length) {
    h += `<div class="crow more"><span class="seg">${marks.map(([k, v]) => `<button data-spdset="${v}" class="${Math.abs(u.cmd_spd - v) < 1 ? 'on' : ''}" title="${n0(v * f)} ${unit}">${t(`spd.${k}`)}</button>`).join('')}</span></div>`;
  }
  if (air) {
    const ceil = u.ceiling > 0 ? u.ceiling : 15000;
    const presets = [150, 1000, 3000, 6000, 9000].filter((a) => a < ceil - 200);
    const fl = (a) => `FL${String(Math.max(0, Math.round(a / 30.48))).padStart(3, '0')}`;
    h += `<div class="crow"><span class="k">${t('card.ordered_alt')}</span><b data-out="alt">${n0(u.cmd_alt)} m · ${fl(u.cmd_alt)}</b>`
      + `<input type="range" data-slider="alt" min="30" max="${Math.round(ceil / 100) * 100}" step="100" value="${Math.round(u.cmd_alt)}" aria-label="${t('card.ordered_alt')}">`
      + now(u.alt, u.cmd_alt, t('card.actual', `${n0(u.alt)} m`)) + '</div>'
      + `<div class="crow more"><span class="seg">${presets.map((a) => `<button data-alt="${a}" class="${Math.abs(u.cmd_alt - a) < 50 ? 'on' : ''}">${n0(a)} m</button>`).join('')}`
      + `<button data-alt="${Math.round(ceil)}">${t('btn.ceiling')}</button></span></div>`;
  }
  if (sub) {
    // Point 25.11: the sea floor less a clearance caps the depth where the submarine is; the
    // "max" button then offers that local limit when it is shallower than the test depth (the
    // slider keeps the test depth: the cap follows the floor as the submarine moves).
    const design = -u.max_depth, snork = periscopeDepth(u.snorkel);
    const floorCap = u.seabed_floor > 0 && -u.seabed_limit < design;
    const deepest = floorCap ? Math.floor(-u.seabed_limit) : design;
    const presets = [[0, t('btn.surface')], [snork, t('btn.periscope')], [50, '50 m'], [100, '100 m'], [200, '200 m'], [deepest, t('btn.deepest')]]
      .filter(([d], i, a) => d <= deepest && a.findIndex((x) => Math.abs(x[0] - d) < 5) === i);
    h += `<div class="crow"><span class="k">${t('card.ordered_depth')}</span><b data-out="depth">${n0(-u.cmd_alt)} m</b>`
      + `<input type="range" data-slider="depth" min="0" max="${Math.round(design)}" step="5" value="${Math.round(-u.cmd_alt)}" aria-label="${t('card.ordered_depth')}">`
      + now(-u.alt, -u.cmd_alt, t('card.actual', `${n0(-u.alt)} m`)) + '</div>'
      + `<div class="crow more"><span class="seg">${presets.map(([d, l]) => `<button data-alt="${-d}" class="${Math.abs(-u.cmd_alt - d) < 3 ? 'on' : ''}">${l}</button>`).join('')}</span></div>`;
    if (floorCap) h += `<div class="crow more"><span class="now moving">${t('card.seabed_limit', `${n0(deepest)} m`, `${n0(u.seabed_floor)} m`)}</span></div>`;
  }
  if (ground) {
    h += `<div class="crow"><span class="k">${t('card.route')}</span><span class="seg">`
      + `<button data-roads="on" class="${u.off_road ? '' : 'on'}">${t('btn.roads')}</button><button data-roads="off" class="${u.off_road ? 'on' : ''}">${t('btn.off_road')}</button></span></div>`;
  }
  if (!ground) {
    h += `<div class="crow"><span class="k">${t('card.turn')}</span><b>${String(Math.round(u.hdg) % 360).padStart(3, '0')}°</b><span class="seg">`
      + [-90, -30, -10, 10, 30, 90].map((d) => `<button data-hdg="${d}">${d > 0 ? '+' : '−'}${Math.abs(d)}°</button>`).join('') + '</span></div>';
  }
  return h;
}

/** Damage state (lot P9.6 bis): integrity bar, fire and flooding, every system by group with
 *  its state; for a combat vehicle, mobility, weapons, optics and crew. */
const HEALTH_C2 = ['#c9483f', '#d98a3a', '#d6b84a', '#5fa36a'];
function stateBlock(u) {
  const d = u.damage, v = u.vdamage;
  if (!d && !v) return '';
  const left = d ? 1 - d.lost : v ? 1 - Math.max(v.crew ? v.crew_lost / v.crew : 0, v.immobilised || v.weapons_out ? 0.5 : 0) : 1;
  const col = HEALTH_C2[left >= 0.75 ? 3 : left >= 0.5 ? 2 : left >= 0.25 ? 1 : 0];
  const extra = [];
  if (!u.alive) extra.push(t('task.destroyed'));
  // Lot P10.92: out of action (function lost), with the time left before it is back.
  if (u.alive && u.status === 'out') extra.push(u.out_min != null ? t('state.out_for', Math.max(1, Math.ceil(u.out_min))) : t('state.out'));
  if (d && d.fires) extra.push(t(d.fires > 1 ? 'card.fires' : 'card.fire', d.fires));
  if (d && d.flooding > 0.005) extra.push(t('card.flooding', Math.round(100 * d.flooding)));
  let h = `<div class="lab">${t('state.title')}<span>${t('state.integrity', Math.round(100 * left))}${extra.length ? ` · ${extra.join(' · ')}` : ''}</span></div>`
    + `<div class="hbar"><i style="width:${Math.round(100 * left)}%;background:${col}"></i></div>`;
  const st = { ok: t('state.ok'), down: t('state.down'), destroyed: t('state.destroyed') };
  if (d && d.sections && d.sections.length === 8) h += hullDiagram(d, u.hull_kind, { depth: u.kind === 'sea' && u.alt < -1 ? -u.alt : 0, skiJump: !!u.ski_jump, profile: u.hull_profile });
  if (d && d.parts.length) {
    const groups = ['propulsion', 'sensor', 'weapon', 'command'];
    h += '<div class="parts">' + groups.map((g) => {
      const list = d.parts.filter((p) => p.group === g);
      if (!list.length) return '';
      return `<div class="pg"><span class="k">${t(`state.group.${g}`)}</span><ul>${list.map((p) => `<li class="${p.state}" title="${esc(st[p.state])}">${esc(p.name)}${p.state === 'ok' ? '' : ` <i>${esc(st[p.state])}</i>`}</li>`).join('')}</ul></div>`;
    }).join('') + '</div>';
  }
  // An attack helicopter keeps a direct-fire damage state (lot P10.65) but is not drawn as a ground
  // vehicle: no top view, no mobility line, and its systems are listed under "Aircraft".
  const air = u.kind === 'air';
  if (v && v.shape && !air) h += vehDiagram(v.shape, { v });
  if (v) {
    const items = air ? [[t('state.weapons'), v.weapons_out], [t('state.optics'), v.optics_out]]
      : [[t('state.mobility'), v.immobilised], [t('state.weapons'), v.weapons_out], [t('state.optics'), v.optics_out]];
    h += `<div class="parts"><div class="pg"><span class="k">${t(air ? 'state.aircraft' : 'state.vehicle')}</span><ul>${items.map(([l, out]) => `<li class="${out ? 'destroyed' : 'ok'}">${esc(l)}${out ? ` <i>${st.destroyed}</i>` : ''}</li>`).join('')}`
      + `<li class="${v.crew_lost ? 'down' : 'ok'}">${t('state.crew', v.crew - v.crew_lost, v.crew)}</li><li class="ok">${t('state.hits', v.hits)}</li></ul></div></div>`;
  }
  return h;
}

/** Lot P20: an infantry team or section seen from above: its persons in a staggered line, front to
 *  the right; those lost (own unit) shaded like a hit crew compartment, none for an enemy contact
 *  (only the level of damage its side saw). */
function infantryDiagram(sh, opt = {}) {
  const v = opt.v, seen = opt.seen;
  const nP = Math.max(1, Math.min(12, (v && v.crew) || sh.crew || 4)), lost = v ? Math.min(nP, v.crew_lost || 0) : 0;
  const W = 570, H = 150, gap = Math.min(70, 480 / nP), r = 13, x0 = (W - gap * (nP - 1)) / 2;
  let g = '';
  for (let i = 0; i < nP; i++) {
    const cx = x0 + i * gap, cy = H / 2 + (i % 2 ? 22 : -22), down = i >= nP - lost;
    const fill = seen ? 'var(--edge)' : down ? `${HULL_C.hit}" fill-opacity=".8` : 'var(--raised)';
    g += `<g><title>${esc(t('state.crew', nP - lost, nP))}</title><circle cx="${cx.toFixed(1)}" cy="${cy}" r="${r}" fill="${fill}" stroke="var(--t3)" stroke-width="1.2"/>`
      + `<line x1="${(cx + r).toFixed(1)}" y1="${cy}" x2="${(cx + r + 14).toFixed(1)}" y2="${cy}" stroke="var(--t3)" stroke-width="2"/></g>`;
  }
  g += `<text x="${W - 40}" y="${H - 8}" text-anchor="end" font-size="12" fill="var(--t3)">${esc(t('veh.front'))} →</text>`;
  const legend = lost && !seen ? `<div class="hulllegend"><span><i style="background:${HULL_C.hit};opacity:.7"></i>${esc(t('veh.crew_hit'))}</span></div>` : '';
  return `<div class="lab">${t('veh.title')}<span>${esc(t('veh.family.infantry'))}</span></div>`
    + `<svg class="hulldiag" viewBox="0 0 ${W} ${H}" width="100%" style="max-width:400px;display:block;margin:0 6px 2px" role="img" aria-label="${esc(t('veh.family.infantry'))}">${g}</svg>` + legend;
}

/** Top view of a combat vehicle (lot M26, point 26.25; view from above chosen by P, 05/12/2026).
 *  One silhouette per family (tank, infantry fighting vehicle tracked or wheeled, self-propelled
 *  gun, rocket launcher, truck or air defence vehicle), front to the right, in the proportions of
 *  the vehicle (length and width of the base). Zones of the damage model: running gear (mobility),
 *  turret, gun or launcher (weapons), sights (optics), crew compartments (crew, shaded by the share
 *  lost). Own vehicle (`opt.v`): the armour of each face as the thickness of its outline, its value
 *  on hover. Enemy contact (`opt.seen`): only the level of damage its side saw (point 14.30), no
 *  zone and no armour. Muted theme colours, like the ships' compartments. */
let VEH_UID = 0;
function vehDiagram(sh, opt = {}) {
  if (sh.family === 'infantry') return infantryDiagram(sh, opt);
  const v = opt.v, seen = opt.seen;
  const W = 570, L = 380, X0 = 40;
  const ratio = sh.length > 0 && sh.width > 0 ? sh.width / sh.length : 0.45;
  const Wd = Math.max(120, Math.min(200, L * ratio)), PAD = 22, H = Wd + 2 * PAD + 18, cy = PAD + Wd / 2;
  const n = (x) => (Math.round(x * 10) / 10).toString();
  const x = (f) => X0 + f * L, top = cy - Wd / 2, bot = cy + Wd / 2;
  const uid = `vd${++VEH_UID}`;
  const used = new Set();
  const hatch = `url(#${uid}x)`;
  const fam = sh.family;
  const tracked = sh.tracked || fam === 'tank' || fam === 'spg';
  // Zone fill: out (hatched), crew share lost (muted orange), else the theme's faint tone.
  const zone = (out, share = 0) => {
    if (seen) return 'var(--edge)';
    if (out) { used.add('out'); return hatch; }
    if (share > 0) { used.add('crew'); return `${HULL_C.hit}" fill-opacity="${(0.3 + 0.6 * share).toFixed(2)}`; }
    return 'var(--edge)';
  };
  const crewShare = v && v.crew ? v.crew_lost / v.crew : 0;
  const crewOut = v && v.crew && v.crew_lost >= v.crew;
  const mob = zone(v && v.immobilised), wpn = zone(v && v.weapons_out), opt2 = zone(v && v.optics_out), crw = zone(crewOut, crewShare);
  const titled = (svg, text) => `<g><title>${esc(text)}</title>${svg}</g>`;
  // Armour of a face as an outline (own vehicles only).
  const faceName = (i) => t(`veh.face.${i}`);
  const face = (i, d) => {
    if (!v) return `<path d="${d}" fill="none" stroke="var(--t4)" stroke-width="1"/>`;
    const mm = v.ke[i] || 0, ce = v.ce[i] || 0, w = 1 + 5 * Math.min(1, Math.max(mm, ce) / 800);
    used.add('armour');
    return titled(`<path d="${d}" fill="none" stroke="var(--t3)" stroke-width="${n(w)}" stroke-linecap="round"/>`
      + `<path d="${d}" fill="none" stroke="transparent" stroke-width="12"/>`, t('veh.face_value', faceName(i), mm, ce));
  };
  let g = `<defs><pattern id="${uid}x" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="6" height="6" fill="var(--bg)"/><line x1="0" y1="0" x2="0" y2="6" stroke="${HULL_C.wreck}" stroke-width="2"/></pattern></defs>`;
  // Hull: chamfered front (glacis), square rear.
  const ch = Math.min(0.08 * L, 0.18 * Wd);
  const hull = `M${n(x(0))},${n(top)} L${n(x(1) - ch)},${n(top)} L${n(x(1))},${n(top + ch)} L${n(x(1))},${n(bot - ch)} L${n(x(1) - ch)},${n(bot)} L${n(x(0))},${n(bot)} Z`;
  g += `<path d="${hull}" fill="var(--raised)"/>`;
  // Running gear: tracks along both sides, or wheels.
  const gw = 0.2 * Wd;
  let gear = '';
  if (tracked) {
    for (const y of [top + 2, bot - 2 - gw]) {
      gear += `<rect x="${n(x(0.03))}" y="${n(y)}" width="${n(L * 0.92)}" height="${n(gw)}" rx="${n(gw / 2)}" fill="${mob}" stroke="var(--t4)" stroke-width="1"/>`;
      for (let k = 1; k < 18; k++) gear += `<line x1="${n(x(0.03 + 0.92 * k / 18))}" y1="${n(y + 2)}" x2="${n(x(0.03 + 0.92 * k / 18))}" y2="${n(y + gw - 2)}" stroke="var(--t4)" stroke-width="0.6" opacity="0.6"/>`;
    }
  } else {
    const axles = fam === 'truck' || fam === 'mrl' ? [0.1, 0.24, 0.84] : [0.12, 0.32, 0.62, 0.84];
    for (const y of [top + 1, bot - 1 - gw]) for (const a of axles)
      gear += `<rect x="${n(x(a) - 0.055 * L)}" y="${n(y)}" width="${n(0.11 * L)}" height="${n(gw)}" rx="${n(gw / 3)}" fill="${mob}" stroke="var(--t4)" stroke-width="1"/>`;
  }
  g += titled(gear, t('state.mobility'));
  const inner = [top + gw + 4, bot - gw - 4];
  const ih = inner[1] - inner[0];
  let body = '', turret = '', armT = '';
  const optic = (cx, cyy, s) => titled(`<rect x="${n(cx - s / 2)}" y="${n(cyy - s / 2)}" width="${n(s)}" height="${n(s)}" rx="2" fill="${opt2}" stroke="var(--t3)" stroke-width="1"/>`, t('state.optics'));
  const crewBox = (a, b, y0, y1) => titled(`<rect x="${n(x(a))}" y="${n(y0)}" width="${n(x(b) - x(a))}" height="${n(y1 - y0)}" rx="3" fill="${crw}" stroke="var(--t4)" stroke-width="1"/>`, v ? t('state.crew', v.crew - v.crew_lost, v.crew) : t('veh.crew'));
  // A turret centred at `c` (share of the length), `tl` long and `tw` wide (shares), gun `gl` past
  // its front (share of the length); its faces carry the turret armour.
  const turretAt = (c, tl, tw, gl, crewInside) => {
    const a = x(c - tl / 2), b = x(c + tl / 2), hw = tw * Wd / 2, tc = Math.min(0.3 * hw, 0.25 * (b - a));
    const tp = `M${n(a)},${n(cy - hw * 0.8)} L${n(a + tc)},${n(cy - hw)} L${n(b - tc)},${n(cy - hw)} L${n(b)},${n(cy - hw * 0.45)} L${n(b)},${n(cy + hw * 0.45)} L${n(b - tc)},${n(cy + hw)} L${n(a + tc)},${n(cy + hw)} L${n(a)},${n(cy + hw * 0.8)} Z`;
    let s = '';
    const gx = b + gl * L;
    s += titled(`<rect x="${n(b - 4)}" y="${n(cy - 3)}" width="${n(gx - b + 4)}" height="6" rx="2" fill="${wpn}" stroke="var(--t3)" stroke-width="1"/>`
      + `<path d="${tp}" fill="${wpn}"/>`, t('state.weapons'));
    if (crewInside) s += titled(`<circle cx="${n((a + b) / 2 - 0.1 * (b - a))}" cy="${n(cy)}" r="${n(Math.min(hw * 0.55, (b - a) * 0.3))}" fill="${crw}" stroke="var(--t4)" stroke-width="1"/>`, v ? t('state.crew', v.crew - v.crew_lost, v.crew) : t('veh.crew'));
    s += optic(a + 0.3 * (b - a), cy - hw * 0.62, Math.max(8, hw * 0.28));
    s += optic(b - 0.22 * (b - a), cy + hw * 0.55, Math.max(7, hw * 0.22));
    armT = face(3, `M${n(b)},${n(cy - hw * 0.45)} L${n(b)},${n(cy + hw * 0.45)}`)
      + face(4, `M${n(a + tc)},${n(cy - hw)} L${n(b - tc)},${n(cy - hw)} L${n(b)},${n(cy - hw * 0.45)} M${n(a + tc)},${n(cy + hw)} L${n(b - tc)},${n(cy + hw)} L${n(b)},${n(cy + hw * 0.45)}`)
      + face(5, `M${n(a)},${n(cy - hw * 0.8)} L${n(a)},${n(cy + hw * 0.8)}`);
    return s;
  };
  if (fam === 'tank') {
    body += crewBox(0.8, 0.92, cy - ih * 0.22, cy + ih * 0.22);
    body += `<rect x="${n(x(0.04))}" y="${n(inner[0])}" width="${n(L * 0.22)}" height="${n(ih)}" rx="3" fill="none" stroke="var(--t4)" stroke-width="0.8" stroke-dasharray="3 3"/>`;
    turret = turretAt(0.46, 0.42, 0.66, 0.36, true);
  } else if (fam === 'ifv') {
    body += crewBox(0.03, 0.42, inner[0], inner[1]);
    body += crewBox(0.82, 0.95, inner[0], cy - 2);
    body += `<rect x="${n(x(0.72))}" y="${n(cy + 2)}" width="${n(L * 0.22)}" height="${n(inner[1] - cy - 2)}" rx="3" fill="none" stroke="var(--t4)" stroke-width="0.8" stroke-dasharray="3 3"/>`;
    if (sh.turret) turret = turretAt(0.56, 0.22, 0.5, 0.16, false);
    else turret = titled(`<circle cx="${n(x(0.56))}" cy="${n(cy)}" r="${n(ih * 0.18)}" fill="${wpn}" stroke="var(--t3)" stroke-width="1"/><rect x="${n(x(0.56))}" y="${n(cy - 2)}" width="${n(L * 0.14)}" height="4" fill="${wpn}" stroke="var(--t3)" stroke-width="1"/>`, t('state.weapons')) + optic(x(0.48), cy - ih * 0.25, 9);
  } else if (fam === 'spg') {
    body += crewBox(0.82, 0.94, inner[0], cy - 2);
    turret = turretAt(0.32, 0.42, 0.6, 0.5, true);
  } else {
    // Truck, rocket launcher, air defence vehicle: cab in front, load or launcher behind.
    const cab = 0.76;
    body += crewBox(cab, 0.97, inner[0], inner[1]);
    body += optic(x(0.87), cy, 9);
    const box = `<rect x="${n(x(0.04))}" y="${n(inner[0] - (fam === 'mrl' ? 2 : 0))}" width="${n(x(cab - 0.03) - x(0.04))}" height="${n(ih + (fam === 'mrl' ? 4 : 0))}" rx="2" fill="${wpn}" stroke="var(--t3)" stroke-width="1"/>`;
    let tubes = '';
    if (fam === 'mrl') for (let k = 1; k < 6; k++) tubes += `<line x1="${n(x(0.06))}" y1="${n(inner[0] + ih * k / 6)}" x2="${n(x(cab - 0.05))}" y2="${n(inner[0] + ih * k / 6)}" stroke="var(--t4)" stroke-width="0.8"/>`;
    turret = titled(box + tubes, t('state.weapons'));
  }
  g += body + turret;
  // Hull faces: front, sides, rear, then the turret's; the roof as a hover on the whole.
  g += face(0, `M${n(x(1) - ch)},${n(top)} L${n(x(1))},${n(top + ch)} L${n(x(1))},${n(bot - ch)} L${n(x(1) - ch)},${n(bot)}`)
    + face(1, `M${n(x(0))},${n(top)} L${n(x(1) - ch)},${n(top)} M${n(x(0))},${n(bot)} L${n(x(1) - ch)},${n(bot)}`)
    + face(2, `M${n(x(0))},${n(top)} L${n(x(0))},${n(bot)}`) + armT;
  // Enemy: the whole silhouette in the level its side saw.
  if (seen && seen !== 'none') {
    if (seen === 'destroyed') { g += `<path d="${hull}" fill="${hatch}" opacity="0.6"/>`; used.add('out'); }
    else { g += `<path d="${hull}" fill="${HULL_C.hit}" fill-opacity="${seen === 'damaged' ? 0.32 : 0.14}"/>`; used.add('seen'); }
  }
  // Front, under the drawing.
  g += `<text x="${n(x(1))}" y="${n(bot + 15)}" text-anchor="end" font-size="12" fill="var(--t3)">${esc(t('veh.front'))} →</text>`;
  if (v && v.ke) g += `<text x="${n(x(0))}" y="${n(bot + 15)}" font-size="12" fill="var(--t3)">${esc(t('veh.roof', faceName(6), v.ke[6] || 0))}</text>`;
  const sw = {
    out: `<i style="background:repeating-linear-gradient(45deg,${HULL_C.wreck} 0 2px,var(--bg) 2px 5px)"></i>`,
    crew: `<i style="background:${HULL_C.hit};opacity:.7"></i>`,
    armour: '<i style="background:none;border-top:4px solid var(--t3);height:0;margin-top:5px"></i>',
    seen: `<i style="background:${HULL_C.hit};opacity:.4"></i>`,
  };
  const keys = { out: 'veh.out', crew: 'veh.crew_hit', armour: 'veh.armour', seen: `state.seen.${seen}` };
  const legend = ['out', 'crew', 'armour', 'seen'].filter((k) => used.has(k)).map((k) => `<span>${sw[k]}${esc(t(keys[k]))}</span>`).join('');
  return `<div class="lab">${t('veh.title')}<span>${esc(t(`veh.family.${fam}`))}</span></div>`
    + `<svg class="hulldiag" viewBox="0 0 ${W} ${n(H)}" width="100%" style="max-width:400px;display:block;margin:0 6px 2px" role="img" aria-label="${esc(t('veh.title'))}">${g}</svg>`
    + (legend ? `<div class="hulllegend">${legend}</div>` : '');
}

/** Side view of a ship's compartments (lot M10; drawing of lot M14, 27/11/2026: "compact tactical
 *  silhouette" chosen by P). The silhouette of the ship's family (corvette, frigate, patrol boat,
 *  carrier, amphibious ship with a flight deck, tanker or support ship, merchant ship, submarine)
 *  is cut into the eight tiles of the damage model: four slices (aft, machinery, centre, fore, bow
 *  to the right) above and below the waterline, the part under the waterline drawn 25 % deeper
 *  than true. Hit zones muted orange, fire muted red, water as a level, wrecked zones hatched,
 *  breached bulkheads dashed, broken keel as a crack. Texts and the legend come from the
 *  dictionary, and the legend lists only the states shown. Theme colours (graphite night and day).
 *  Lot M15 (point 3.10): a submerged submarine (`opt.depth` > 0, m) is drawn under the surface,
 *  with its depth; a ship with a ski-jump bow (`opt.skiJump`) has its ramp on the flight deck.
 *  Lot M28 (point 3.10): `opt.profile` (the card's `hull_profile`) draws the ship itself: hull
 *  depth from its published draught (written by the waterline), masts where its radars stand,
 *  guns fore and aft, cells, canisters, helicopter deck and hangar, bow sonar and towed array. */
const HULL_C = { hit: 'var(--un)', fire: 'var(--ho)', water: 'var(--fr)', wreck: 'var(--ho)' };
const HULL_SHIPS = {
  corvette: { fb: [17, 19, 30], dr: 12, rake: 24, bulb: 0, sup: [[0.44, 0.72, 24], [0.52, 0.66, 38]], mast: [[0.59, 64]], gun: [0.88], vls: [[0.76, 0.81]] },
  frigate: { fb: [21, 23, 34], dr: 15, rake: 28, bulb: 0, sup: [[0.17, 0.40, 22], [0.40, 0.70, 28], [0.48, 0.64, 42]], mast: [[0.45, 58], [0.60, 70]], gun: [0.90], vls: [[0.78, 0.84]], funnel: [[0.37, 0.42, 36]] },
  patrol: { fb: [13, 14, 22], dr: 10, rake: 16, bulb: 0, sup: [[0.48, 0.76, 22], [0.55, 0.70, 32]], mast: [[0.63, 50]], gun: [0.86] },
  cargo: { fb: [25, 25, 32], dr: 22, rake: 14, bulb: 1, sup: [[0.10, 0.21, 50]], mast: [[0.16, 62]], funnel: [[0.05, 0.10, 54]], cont: [0.24, 0.93, 24, 9] },
  tanker: { fb: [15, 15, 21], dr: 30, rake: 12, bulb: 1, sup: [[0.07, 0.18, 46]], mast: [[0.13, 58], [0.93, 30]], funnel: [[0.03, 0.07, 50]], pipes: [0.22, 0.90] },
  submarine: { sub: true, top: 11, bot: 24, sail: [0.54, 0.67, 28] },
  carrier: { fb: [24, 24, 27], dr: 13, rake: 18, bulb: 1, mast: [[0.645, 30]], flat: [-0.045, 1.035], island: [0.58, 0.71, 26], planes: [0.12, 0.24, 0.36, 0.84, 0.92] },
  lhd: { fb: [23, 23, 26], dr: 10, rake: 14, bulb: 1, mast: [[0.615, 26]], flat: [-0.01, 1.01], island: [0.55, 0.67, 22], helos: [0.18, 0.34, 0.80] },
};
/** Point 3.10: beam / length of the ship each family's silhouette is drawn for (about the median
 *  of the base for its family). Without a published draught, a ship's published beam / length
 *  against it sets the depth of its hull under the waterline (and the height of a submarine's hull)
 *  between 0.75 and 1.3 times the family's: a slender hull is drawn shallower, a full one deeper
 *  (hypothesis H). */
const HULL_RATIO = { corvette: 0.135, frigate: 0.14, patrol: 0.16, cargo: 0.15, tanker: 0.17, submarine: 0.11, carrier: 0.12, lhd: 0.14 };
/** Lot M28 (point 3.10): draught / length of the ship each family's silhouette is drawn for (median
 *  of the base for its family). A ship's published draught / length against it sets the depth of
 *  its hull under the waterline, between 0.6 and 1.6 times the family's. */
const HULL_DRAUGHT = { corvette: 0.036, frigate: 0.038, patrol: 0.046, cargo: 0.05, tanker: 0.05, carrier: 0.036, lhd: 0.032 };
/** Lot M28: where a slice of the damage model stands along the drawing (share of the length from
 *  the stern) for a mast, and the mast's height. */
const HULL_MASTS = { 0: [0.86, 40], 1: [0.62, 64], 2: [0.38, 52], 3: [0.12, 36] };
function hullShape(kind, prof) {
  const s = HULL_SHIPS[kind] || HULL_SHIPS.corvette;
  const len = prof ? prof.length : 0, beam = prof ? prof.beam : 0, draught = prof ? prof.draught : 0;
  let out = s;
  if (len > 0 && draught > 0 && !s.sub) {
    const k = Math.max(0.6, Math.min(1.6, draught / len / (HULL_DRAUGHT[kind] || HULL_DRAUGHT.corvette)));
    out = { ...s, dr: Math.min(36, s.dr * k) };
  } else if (len > 0 && beam > 0) {
    const k = Math.max(0.75, Math.min(1.3, beam / len / (HULL_RATIO[kind] || HULL_RATIO.corvette)));
    // The keel stays inside the drawing (a full tanker).
    out = s.sub ? { ...s, top: s.top * k, bot: s.bot * k } : { ...s, dr: Math.min(36, s.dr * k) };
  }
  if (!prof || s.sub || s.flat) return out;
  // Lot M28: the ship's own fittings, from the base and the engine: masts where its radars stand,
  // guns at the bow and the stern, missile cells sized by their number, anti-ship canisters, a
  // helicopter deck (with its hangar) at the stern.
  out = { ...out };
  const warship = kind === 'corvette' || kind === 'frigate' || kind === 'patrol';
  if (warship && prof.radar_slices && prof.radar_slices.length) out.mast = prof.radar_slices.map((sl) => HULL_MASTS[sl] || HULL_MASTS[1]);
  out.gun = (prof.gun_bow ? [s.gun ? s.gun[0] : 0.88] : []);
  // A stern gun stands forward of a helicopter deck.
  out.gunAft = prof.gun_stern ? [prof.helicopters > 0 ? 0.21 : 0.07] : [];
  if (prof.cells > 0) { const w = Math.min(0.12, 0.02 + 0.0015 * prof.cells); out.vls = [[0.80 - w, 0.80]]; } else out.vls = [];
  out.cans = Math.min(4, Math.ceil((prof.canisters || 0) / 4));
  // Merchant ships and tankers keep their aft island and its masts: their helicopter deck is not drawn.
  if (prof.helicopters > 0 && warship) {
    out.helo = prof.helicopters;
    if (prof.hangar) out.sup = [[0.15, 0.27, 20], ...(out.sup || []).filter(([a]) => a >= 0.27)];
    if (out.gunAft.length) out.gunAft = [0.31];
  }
  out.bowSonar = !!prof.bow_sonar;
  out.towed = !!prof.towed_array;
  return out;
}
let HULL_UID = 0;
function hullDiagram(d, kind, opt = {}) {
  const s = hullShape(kind, opt.profile);
  const W = 560, H = 150, X0 = 34, L = 492, WL = 100, SB = 1.25, CUTS = [0, 0.2, 0.5, 0.8, 1];
  const x = (f) => X0 + f * L, n = (v) => (Math.round(v * 10) / 10).toString();
  const uid = `hd${++HULL_UID}`;
  const under = !!s.sub && opt.depth > 0, surfY = 38;
  const deckY = (f) => {
    if (s.sub) return WL - s.top;
    const [fs, fm, fb] = s.fb;
    return WL - ((1 - f) ** 2 * fs + 2 * (1 - f) * f * (fm - 2) + f * f * fb);
  };
  // Hull outline, its top and its bottom.
  let hp, top, bot;
  if (s.sub) {
    const tt = WL - s.top, b = WL + s.bot * SB, m = (tt + b) / 2;
    hp = `M${n(x(0))},${n(m)} C${n(x(0))},${n(tt + 2)} ${n(x(0.1))},${n(tt)} ${n(x(0.2))},${n(tt)} L${n(x(0.86))},${n(tt)} C${n(x(0.97))},${n(tt)} ${n(x(1))},${n(m - 4)} ${n(x(1))},${n(m)} `
      + `C${n(x(1))},${n(m + 6)} ${n(x(0.96))},${n(b)} ${n(x(0.86))},${n(b)} L${n(x(0.2))},${n(b)} C${n(x(0.08))},${n(b)} ${n(x(0.02))},${n(m + 4)} ${n(x(0))},${n(m)} Z`;
    top = tt; bot = b;
  } else {
    const [fs, fm, fb] = s.fb, dr = s.dr * SB, keel = WL + dr, foot = x(1) - s.rake;
    hp = `M${n(x(0) - 4)},${n(WL - fs)} Q${n(x(0.5))},${n(WL - fm + 2)} ${n(x(1))},${n(WL - fb)} `;
    hp += s.bulb ? `L${n(foot + 6)},${n(WL + dr * 0.45)} Q${n(foot + 14)},${n(keel - 3)} ${n(foot)},${n(keel)} `
      : `Q${n(foot + s.rake * 0.35)},${n(WL + dr * 0.5)} ${n(foot)},${n(keel)} `;
    hp += `L${n(x(0.08))},${n(keel)} Q${n(x(0.01))},${n(keel)} ${n(x(0) + 2)},${n(WL + 3)} L${n(x(0) - 4)},${n(WL - fs)} Z`;
    top = Math.min(WL - fs, WL - fm, WL - fb); bot = keel;
  }
  const hiTop = top - 4, loBot = bot + 2;
  let g = under ? `<rect x="${n(X0 - 14)}" y="${surfY}" width="${n(L + 28)}" height="${n(loBot + 2 - surfY)}" fill="var(--fr)" fill-opacity="0.1"/>` : '';
  g += `<defs><clipPath id="${uid}c"><path d="${hp}"/></clipPath>`
    + `<pattern id="${uid}x" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="6" height="6" fill="var(--bg)"/><line x1="0" y1="0" x2="0" y2="6" stroke="${HULL_C.wreck}" stroke-width="2"/></pattern></defs>`;
  // The eight tiles; the engine numbers the slices from the bow (0 fore … 3 aft), level 0 above.
  const used = new Set();
  let tiles = '';
  for (let i = 0; i < 4; i++) {
    const sl = 3 - i;
    const xa = x(CUTS[i]) - (i === 0 ? 10 : 0) + 1, xb = x(CUTS[i + 1]) + (i === 3 ? 10 : 0) - 1;
    for (const lv of [0, 1]) {
      const z = 2 * sl + lv, y0 = lv ? WL + 1 : hiTop, y1 = lv ? loBot : WL - 1, w = xb - xa, h = y1 - y0;
      tiles += `<rect x="${n(xa)}" y="${n(y0)}" width="${n(w)}" height="${n(h)}" fill="var(--edge)" fill-opacity="${lv ? 0.45 : 0.7}"/>`;
      const st = d.sections[z] || 0;
      if (st === 1) { tiles += `<rect x="${n(xa)}" y="${n(y0)}" width="${n(w)}" height="${n(h)}" fill="${HULL_C.hit}" fill-opacity="0.6"/>`; used.add('hit'); }
      if (d.fire[z]) { tiles += `<rect x="${n(xa)}" y="${n(y0)}" width="${n(w)}" height="${n(h)}" fill="${HULL_C.fire}" fill-opacity="0.85"/>`; used.add('fire'); }
      const f = Math.max(0, Math.min(1, d.flood[z] || 0));
      if (f > 0.02) {
        const fy = y1 - h * f;
        tiles += `<rect x="${n(xa)}" y="${n(fy)}" width="${n(w)}" height="${n(y1 - fy)}" fill="${HULL_C.water}" fill-opacity="0.8"/>`
          + `<line x1="${n(xa)}" y1="${n(fy)}" x2="${n(xb)}" y2="${n(fy)}" stroke="var(--frT)" stroke-width="1" opacity="0.9"/>`;
        used.add('water');
      }
      if (st === 2) { tiles += `<rect x="${n(xa)}" y="${n(y0)}" width="${n(w)}" height="${n(h)}" fill="url(#${uid}x)"/>`; used.add('wrecked'); }
    }
  }
  // Bulkheads between slices: the joints, dashed when breached (engine order: fore|centre,
  // centre|machinery, machinery|aft).
  for (let i = 1; i < 4; i++) {
    const bx = x(CUTS[i]), breached = d.bulkheads[3 - i];
    if (breached) {
      tiles += `<line x1="${n(bx)}" y1="${n(hiTop)}" x2="${n(bx)}" y2="${n(loBot)}" stroke="var(--t2)" stroke-width="1.6" stroke-dasharray="3 3"/>`;
      used.add('breach');
    }
  }
  if (d.keel) {
    const bx = x(0.5);
    tiles += `<path d="M${n(bx - 3)},${n(hiTop)} L${n(bx + 4)},${n((hiTop + WL) / 2)} L${n(bx - 4)},${n(WL + 4)} L${n(bx + 5)},${n(loBot)}" fill="none" stroke="${HULL_C.wreck}" stroke-width="2.6"/>`;
    used.add('keel');
  }
  g += `<g clip-path="url(#${uid}c)">${tiles}</g>`;
  g += `<path d="${hp}" fill="none" stroke="var(--t4)" stroke-width="1"/>`;
  // Lot M28 (point 3.10): a bow sonar dome under the forefoot, a towed array streamed astern.
  if (s.bowSonar && !s.sub) {
    const fx = x(1) - s.rake - 4, ky = bot;
    g += `<path d="M${n(fx - 14)},${n(ky)} Q${n(fx - 7)},${n(ky + 7)} ${n(fx + 2)},${n(ky)}" fill="var(--raised)" stroke="var(--t4)" stroke-width="1"/>`;
  }
  if (s.towed && !s.sub) {
    const y0 = WL + 4;
    g += `<path d="M${n(x(0) - 2)},${n(y0)} Q${n(x(0) - 10)},${n(y0 + 10)} ${n(X0 - 24)},${n(y0 + 16)}" fill="none" stroke="var(--t4)" stroke-width="1" stroke-dasharray="2 2"/>`
      + `<rect x="${n(X0 - 31)}" y="${n(y0 + 14)}" width="8" height="4" rx="2" fill="var(--t4)"/>`;
  }
  // Superstructure, in the theme's faint tone.
  const sf = 'var(--raised)', sk = 'var(--t4)';
  let up = '';
  const block = (a, b, hgt, y, ia = 3, ib = 4) => `<path d="M${n(x(a))},${n(y)} L${n(x(a) + ia)},${n(y - hgt)} L${n(x(b) - ib)},${n(y - hgt)} L${n(x(b))},${n(y)} Z" fill="${sf}" stroke="${sk}" stroke-width="1"/>`;
  (s.sup || []).forEach(([a, b, hgt]) => { up += block(a, b, hgt, deckY((a + b) / 2)); });
  (s.funnel || []).forEach(([a, b, hgt]) => { up += block(a, b, hgt, deckY((a + b) / 2), 2, -1); });
  let flatY = null;
  if (s.flat) {
    const [a, b] = s.flat;
    flatY = Math.min(deckY(0), deckY(1), deckY(0.5)) - 1;
    up += `<path d="M${n(x(a))},${n(flatY - 3)} L${n(x(b))},${n(flatY - 3)} L${n(x(b) - 6)},${n(flatY + 2)} L${n(x(a) + 4)},${n(flatY + 2)} Z" fill="${sf}" stroke="${sk}" stroke-width="1"/>`;
    const [ia, ib, ih] = s.island;
    up += block(ia, ib, ih, flatY - 3, 3, 2);
    if (opt.skiJump) {
      // The ski-jump: a ramp rising over the last sixth of the deck, to the bow.
      const y = flatY - 3, ra = x(0.84), rb = x(b);
      up += `<path d="M${n(ra)},${n(y)} Q${n(x(0.96))},${n(y - 1)} ${n(rb)},${n(y - 9)} L${n(rb)},${n(y)} Z" fill="${sf}" stroke="${sk}" stroke-width="1"/>`;
    }
    (s.planes || []).filter((f) => !opt.skiJump || f < 0.8).forEach((f) => { const p = x(f), y = flatY - 3; up += `<path d="M${n(p - 8)},${n(y)} L${n(p - 6)},${n(y - 4)} L${n(p + 1)},${n(y - 3)} L${n(p + 7)},${n(y - 2)} L${n(p + 8)},${n(y)} Z" fill="${sk}" opacity="0.9"/>`; });
    (s.helos || []).forEach((f) => { const p = x(f), y = flatY - 3; up += `<path d="M${n(p - 6)},${n(y)} Q${n(p - 6)},${n(y - 5)} ${n(p)},${n(y - 5)} Q${n(p + 6)},${n(y - 5)} ${n(p + 7)},${n(y - 2)} L${n(p + 13)},${n(y - 3)} L${n(p + 13)},${n(y)} Z" fill="${sk}" opacity="0.9"/><line x1="${n(p - 9)}" y1="${n(y - 7)}" x2="${n(p + 9)}" y2="${n(y - 7)}" stroke="${sk}" stroke-width="1"/>`; });
  }
  (s.mast || []).forEach(([f, hgt]) => {
    const y = s.island ? flatY - 3 - s.island[2] + 10 : deckY(f);
    up += `<line x1="${n(x(f))}" y1="${n(y - 10)}" x2="${n(x(f))}" y2="${n(y - hgt)}" stroke="${sk}" stroke-width="1.4"/><line x1="${n(x(f) - 7)}" y1="${n(y - hgt + 10)}" x2="${n(x(f) + 7)}" y2="${n(y - hgt + 10)}" stroke="${sk}" stroke-width="1"/>`;
  });
  (s.gun || []).forEach((f) => {
    const y = deckY(f);
    up += `<path d="M${n(x(f) - 6)},${n(y)} L${n(x(f) - 5)},${n(y - 6)} L${n(x(f) + 4)},${n(y - 6)} L${n(x(f) + 6)},${n(y)} Z" fill="${sf}" stroke="${sk}" stroke-width="1"/><line x1="${n(x(f) + 4)}" y1="${n(y - 4)}" x2="${n(x(f) + 16)}" y2="${n(y - 6)}" stroke="${sk}" stroke-width="1.4"/>`;
  });
  (s.vls || []).forEach(([a, b]) => { const y = deckY((a + b) / 2); up += `<rect x="${n(x(a))}" y="${n(y - 3)}" width="${n(x(b) - x(a))}" height="3" fill="none" stroke="${sk}" stroke-width="1"/>`; });
  // Lot M28 (point 3.10): a gun at the stern, its barrel aft.
  (s.gunAft || []).forEach((f) => {
    const y = deckY(f);
    up += `<path d="M${n(x(f) - 6)},${n(y)} L${n(x(f) - 4)},${n(y - 6)} L${n(x(f) + 5)},${n(y - 6)} L${n(x(f) + 6)},${n(y)} Z" fill="${sf}" stroke="${sk}" stroke-width="1"/><line x1="${n(x(f) - 4)}" y1="${n(y - 4)}" x2="${n(x(f) - 16)}" y2="${n(y - 6)}" stroke="${sk}" stroke-width="1.4"/>`;
  });
  // Anti-ship missile canisters amidships, angled to the bow, a pair per four rounds.
  for (let i = 0; i < (s.cans || 0); i++) {
    const f = 0.47 - i * 0.025, y = deckY(f) - (s.sup ? 0 : 0);
    up += `<path d="M${n(x(f) - 5)},${n(y - 1)} L${n(x(f) + 5)},${n(y - 5)} L${n(x(f) + 5)},${n(y - 8)} L${n(x(f) - 5)},${n(y - 4)} Z" fill="${sf}" stroke="${sk}" stroke-width="1"/>`;
  }
  // Helicopter deck at the stern: its landing circle and a helicopter on it.
  if (s.helo) {
    const y = deckY(0.07), p = x(0.075);
    up += `<line x1="${n(x(0.005))}" y1="${n(y)}" x2="${n(x(0.15))}" y2="${n(y)}" stroke="${sk}" stroke-width="1.6"/>`
      + `<ellipse cx="${n(p)}" cy="${n(y)}" rx="13" ry="1.6" fill="none" stroke="${sk}" stroke-width="1"/>`
      + `<path d="M${n(p - 6)},${n(y - 1)} Q${n(p - 6)},${n(y - 6)} ${n(p)},${n(y - 6)} Q${n(p + 6)},${n(y - 6)} ${n(p + 7)},${n(y - 3)} L${n(p + 13)},${n(y - 4)} L${n(p + 13)},${n(y - 1)} Z" fill="${sk}" opacity="0.9"/>`
      + `<line x1="${n(p - 9)}" y1="${n(y - 8)}" x2="${n(p + 9)}" y2="${n(y - 8)}" stroke="${sk}" stroke-width="1"/>`;
  }
  if (s.cont) {
    const [a, b, hgt, k] = s.cont, step = (b - a) / k;
    for (let i = 0; i < k; i++) {
      const f0 = a + i * step, y = deckY(f0 + step / 2);
      up += `<rect x="${n(x(f0) + 1)}" y="${n(y - hgt)}" width="${n(x(f0 + step) - x(f0) - 3)}" height="${hgt}" fill="${sf}" stroke="${sk}" stroke-width="1"/>`;
    }
  }
  if (s.pipes) {
    const [a, b] = s.pipes, y = deckY(0.5);
    up += `<line x1="${n(x(a))}" y1="${n(y - 4)}" x2="${n(x(b))}" y2="${n(y - 4)}" stroke="${sk}" stroke-width="1"/>`;
    [0.4, 0.55, 0.7].forEach((f) => { up += `<line x1="${n(x(f))}" y1="${n(y)}" x2="${n(x(f))}" y2="${n(y - 9)}" stroke="${sk}" stroke-width="1"/>`; });
  }
  if (s.sail) {
    const [a, b, hgt] = s.sail, y = WL - s.top, h2 = hgt * 1.15;
    up += block(a, b, h2, y, 4, 2) + `<path d="M${n(x(0) + 8)},${n(y + 3)} L${n(x(0) - 2)},${n(y - 8)} L${n(x(0) + 14)},${n(y + 1)}" fill="none" stroke="${sk}" stroke-width="1"/>`;
  }
  g += up;
  if (under) {
    // Submerged: the surface above the sail, with the depth.
    const wave = Array.from({ length: 14 }, (_, i) => { const xa = X0 - 14 + i * 37; return `Q${n(xa + 9)},${surfY - 2} ${n(xa + 18)},${surfY} T${n(xa + 37)},${surfY}`; }).join(' ');
    g += `<path d="M${n(X0 - 14)},${surfY} ${wave}" fill="none" stroke="var(--fr)" stroke-width="1.6"/>`
      + `<text x="${n(X0 + L)}" y="${surfY + 14}" text-anchor="end" font-size="13" fill="var(--t3)">${esc(t('hull.depth', fmtAlt(opt.depth)))}</text>`;
  } else {
    g += `<line x1="${n(X0 - 14)}" y1="${WL}" x2="${n(L + X0 + 14)}" y2="${WL}" stroke="var(--fr)" stroke-width="1.6"/>`;
    // Lot M28: the published draught, in the upper corner (the bow and its sonar stand by the keel).
    const dr = opt.profile && opt.profile.draught;
    if (dr > 0 && !s.sub) {
      const val = OPTS.units === 'nautical' || OPTS.units === 'imperial' ? `${fmtNum(Math.round(dr / 0.3048))} ft` : `${fmtNum(dr, 1)} m`;
      g += `<text x="${n(X0 + L + 12)}" y="12" text-anchor="end" font-size="12" fill="var(--t3)">${esc(t('hull.draught', val))}</text>`;
    }
  }
  // Slice names, under the hull.
  const names = ['hull.aft', 'hull.machinery', 'hull.centre', 'hull.fore'];
  const ly = Math.max(loBot + 14, 128);
  names.forEach((k, i) => { g += `<text x="${n((x(CUTS[i]) + x(CUTS[i + 1])) / 2)}" y="${n(ly)}" text-anchor="middle" font-size="13" letter-spacing="0.5" fill="var(--t3)">${esc(t(k))}</text>`; });
  // Legend: only the states shown, in the interface language.
  const sw = {
    hit: `<i style="background:${HULL_C.hit};opacity:.8"></i>`,
    fire: `<i style="background:${HULL_C.fire}"></i>`,
    water: `<i style="background:${HULL_C.water}"></i>`,
    wrecked: `<i style="background:repeating-linear-gradient(45deg,${HULL_C.wreck} 0 2px,var(--bg) 2px 5px)"></i>`,
    breach: '<i style="background:none;border-left:2px dashed var(--t2);width:6px"></i>',
    keel: `<i style="background:none;border-left:2px solid ${HULL_C.wreck};transform:skewX(-20deg);width:6px"></i>`,
  };
  const keys = { hit: 'hull.hit', fire: 'hull.fire', water: 'hull.water', wrecked: 'hull.wrecked', breach: 'hull.breach', keel: 'hull.keel' };
  const legend = ['hit', 'fire', 'water', 'wrecked', 'breach', 'keel'].filter((k) => used.has(k))
    .map((k) => `<span>${sw[k]}${esc(t(keys[k]))}</span>`).join('');
  return `<div class="lab">${t('hull.title')}<span>${d.out_of_combat ? esc(t('hull.out_of_combat')) : ''}${d.keel ? `${d.out_of_combat ? ' · ' : ''}${esc(t('hull.keel'))}` : ''}</span></div>`
    + `<svg class="hulldiag" viewBox="0 0 ${W} ${n(Math.max(H, ly + 6))}" width="100%" style="max-width:400px;display:block;margin:0 6px 2px" role="img" aria-label="${esc(t('hull.title'))}">${g}</svg>`
    + (legend ? `<div class="hulllegend">${legend}</div>` : '');
}

/** Great-circle distance (km) between two points in degrees. */
function distKm(la1, lo1, la2, lo2) {
  const R = Math.PI / 180, a = Math.sin((la2 - la1) * R / 2) ** 2 + Math.cos(la1 * R) * Math.cos(la2 * R) * Math.sin((lo2 - lo1) * R / 2) ** 2;
  return 2 * 6371 * Math.asin(Math.min(1, Math.sqrt(a)));
}

/** Point `km` away on bearing `deg` from (lat, lon), degrees. */
function destination(lat, lon, deg, km) {
  const R = Math.PI / 180, d = km / 6371, b = deg * R, p1 = lat * R, l1 = lon * R;
  const p2 = Math.asin(Math.sin(p1) * Math.cos(d) + Math.cos(p1) * Math.sin(d) * Math.cos(b));
  const l2 = l1 + Math.atan2(Math.sin(b) * Math.sin(d) * Math.cos(p1), Math.cos(d) - Math.sin(p1) * Math.sin(p2));
  return [p2 / R, l2 / R];
}

/** A conduct button of the card: speed, altitude or depth, heading, cancel the attack. */
function conductOrder(b, u) {
  if (b.dataset.cancelatk) return { kind: 'cancel_attack' };
  if (b.dataset.roads) return { kind: 'roads', level: b.dataset.roads };
  if (b.dataset.spd) return { kind: 'speed', speed: Math.min(u.max_spd, Math.max(0, u.cmd_spd + Number(b.dataset.spd))) };
  if (b.dataset.spdmax) return { kind: 'speed', speed: u.max_spd };
  if (b.dataset.spdset) return { kind: 'speed', speed: Math.min(u.max_spd, Number(b.dataset.spdset)) };
  if (b.dataset.alt) return { kind: 'altitude', alt: Number(b.dataset.alt) };
  if (b.dataset.altd) {
    const lo = u.max_depth < 0 ? u.max_depth : 30, hi = u.max_depth < 0 ? 0 : (u.ceiling || 15000);
    return { kind: 'altitude', alt: Math.min(hi, Math.max(lo, u.cmd_alt + Number(b.dataset.altd))) };
  }
  if (b.dataset.hdg) {
    // A new heading: a route 200 km out on it, so that the unit turns at its own rate.
    const [lat, lon] = destination(u.lat, u.lon, (u.hdg + Number(b.dataset.hdg) + 360) % 360, 200);
    return { kind: 'goto', lat, lon, speed: u.cmd_spd > 0 ? u.cmd_spd : undefined };
  }
  return null;
}

function haversineKm(a, b) {
  const R = Math.PI / 180, dl = (b.lat - a.lat) * R, dn = (b.lon - a.lon) * R;
  const h = Math.sin(dl / 2) ** 2 + Math.cos(a.lat * R) * Math.cos(b.lat * R) * Math.sin(dn / 2) ** 2;
  return 12742 * Math.asin(Math.sqrt(h));
}

async function openFirePanel(launcher) {
  const el = document.getElementById('firepanel'), u = CARD.last;
  if (!u) return;
  const w = u.weapons.find((x) => x.launcher === launcher);
  if (!w) return;
  const DOMI = { 1: 0, 2: 1, 8: 2, 4: 3 };
  const contacts = await invoke('sim_contacts', {});
  const list = contacts.filter((c) => !c.passive).map((c) => {
    const dk = c.domain ? DOMI[c.domain] : null;
    return { c, d: haversineKm(u, c), reach: dk != null ? w.range_km[dk] : Math.max(...w.range_km) };
  }).filter((x) => x.reach > 0).sort((a, b) => a.d - b.d);
  const rows = list.map(({ c, d, reach }) => {
    const ok = d <= reach;
    return `<tr class="${ok ? '' : 'far'}"><td>C${c.contact}</td><td>${esc(c.platform || cls(c.cls))}</td><td>${d.toFixed(0)} km</td><td>${ok ? [1, 2, 4].map((n) => `<button class="mini" data-c="${c.contact}" data-n="${n}">${n}</button>`).join(' ') : t('fire.out_of_range')}</td></tr>`;
  }).join('');
  el.innerHTML = `<div class="hd"><b>${t('fire.title', esc(w.name))}</b> <span>${t(w.ready > 1 ? 'fire.ready_n' : 'fire.ready_1', w.ready)}</span> <button class="mini close">✕</button></div>`
    + `<table>${rows || `<tr><td>${t('fire.none')}</td></tr>`}</table><div class="note">${t('fire.roe_note')}</div>`;
  el.style.display = 'block';
  el.onpointerdown = (e2) => {
    if (e2.target.closest('.close')) { el.style.display = 'none'; return; }
    const b = e2.target.closest('button[data-c]');
    if (!b || !ST.ui.selected.length) return;
    invoke('sim_order', { seq: 0, unit: ST.ui.selected[0], kind: 'fire', launcher, contact: Number(b.dataset.c), salvo: Number(b.dataset.n) })
      .then(() => { el.style.display = 'none'; refreshCard(); }).catch((err) => report('fire', err));
  };
}

function startCard() {
  document.getElementById('root').innerHTML = '<div class="pane"><div id="card"></div><div id="firepanel" style="display:none"></div></div>';
  // Conduct sliders (P, 21/11/2026): held, the card is not redrawn; the label follows the
  // thumb; let go, the order is sent.
  const card = document.getElementById('card');
  const fmtSlider = (r) => {
    const v = Number(r.value), k = r.dataset.slider;
    if (k === 'spd') return `${n0(v)} ${r.dataset.unit}`;
    if (k === 'alt') return `${n0(v)}\u00a0m · FL${String(Math.round(v / 30.48)).padStart(3, '0')}`;
    return `${n0(v)}\u00a0m`;
  };
  card.addEventListener('pointerdown', (ev) => { if (ev.target.matches('input[type=range], select')) CARD.sliding = true; }, true);
  card.addEventListener('blur', (ev) => { if (ev.target.matches('select')) CARD.sliding = false; }, true);
  card.addEventListener('input', (ev) => {
    const r = ev.target;
    if (!r.matches('input[data-slider]')) return;
    CARD.sliding = true;
    const out = card.querySelector(`[data-out="${r.dataset.slider}"]`);
    if (out) out.textContent = fmtSlider(r);
  });
  // Registry 53.10: once a list of the card is chosen, it lets the card be redrawn again.
  card.addEventListener('change', (ev) => { if (ev.target.tagName === 'SELECT') setTimeout(() => ev.target.blur(), 0); }, true);
  card.addEventListener('input', (ev) => {
    const r = ev.target;
    if (r.matches('input[data-galt]')) { CARD.sliding = true; const o = card.querySelector('[data-gout-alt]'); const v = Number(r.value); if (o) o.textContent = `${n0(v)} m · FL${String(Math.round(v / 30.48)).padStart(3, '0')}`; return; }
    if (r.matches('input[data-gdepth]')) { CARD.sliding = true; const o = card.querySelector('[data-gout-depth]'); if (o) o.textContent = `${n0(Number(r.value))} m`; return; }
    if (!r.matches('input[data-gslider]')) return;
    CARD.sliding = true;
    const out = card.querySelector('[data-gout]');
    if (out) out.textContent = `${n0(Number(r.value))} ${Number(r.dataset.f) === 3.6 ? 'km/h' : 'kt'}`;
  });
  card.addEventListener('change', (ev) => {
    const r = ev.target;
    if (r.matches('select[data-scoot]')) {
      const id = ST.ui.selected[0];
      if (id != null) invoke('sim_shoot_scoot', { seq: 0, scope: 'unit', id, on: r.value }).then(() => refreshCard()).catch((e) => report('tactics', e));
      return;
    }
    if (r.matches('select[data-firereserve]')) {
      const id = ST.ui.selected[0];
      CARD.sliding = false;
      if (id != null) invoke('sim_fire_reserve', { seq: 0, unit: id, pct: Number(r.value) }).then(() => setTimeout(refreshCard, 300)).catch((e) => report('reserve', e));
      return;
    }
    if (r.matches('select[data-rearm]')) {
      const id = ST.ui.selected[0];
      if (id != null) invoke('sim_unit_loadout', { seq: 0, unit: id, loadout: r.value === '' ? null : Number(r.value) }).then(() => refreshCard()).catch((e) => report('rearm', e));
      return;
    }
    if (r.matches('select[data-subreflex]')) {
      const id = ST.ui.selected[0];
      if (id != null) invoke('sim_sub_reflex', { seq: 0, scope: 'unit', id, on: r.value }).then(() => refreshCard()).catch((e) => report('tactics', e));
      return;
    }
    if (r.matches('select[data-airtac]')) {
      const id = ST.ui.selected[0];
      if (id != null) invoke('sim_air_tactic', { seq: 0, scope: 'unit', id, tactic: r.dataset.airtac, on: r.value }).then(() => refreshCard()).catch((e) => report('tactics', e));
      return;
    }
    // F-34: posture on the contact shown by the card.
    if (r.matches('select[data-posture]')) { CARD.sliding = false; setPosture(Number(r.dataset.posture), r.value); setTimeout(() => refreshCard(), 300); return; }
    if (r.matches('select[data-domroe]')) {
      const id = ST.ui.selected[0];
      if (id != null) invoke('sim_doctrine_domain', { seq: 0, scope: 'unit', id, domain: r.dataset.domroe, level: r.value }).catch((e) => report('roe', e));
      return;
    }
    if (r.matches('input[data-galt]')) { CARD.sliding = false; groupAltitude(Number(r.value)); return; }
    if (r.matches('input[data-gdepth]')) { CARD.sliding = false; groupDepth(Number(r.value)); return; }
    if (!r.matches('input[data-gslider]')) return;
    CARD.sliding = false;
    // The whole group at the chosen speed (no faster than its slowest unit).
    GROUP.spd = Number(r.value) / Number(r.dataset.f);
    for (const u of GROUP.rows) invoke('sim_order', { seq: 0, unit: u.id, kind: 'speed', speed: GROUP.spd }).catch(() => {});
  });
  card.addEventListener('change', (ev) => {
    // Lot V0d (F-24): a mission for the whole group (or leaving it).
    if (ev.target.matches('select[data-gmission]') && ST.ui.formation != null) {
      const v = ev.target.value;
      if (v !== '') invoke('sim_order', { seq: 0, unit: ST.ui.formation, kind: v === 'leave' ? 'formation_leave' : 'formation_assign', mission: v === 'leave' ? null : Number(v) }).catch((err) => report('formation', err));
      return;
    }
  });
  card.addEventListener('change', (ev) => {
    const r = ev.target;
    if (!r.matches('input[data-slider]')) return;
    CARD.sliding = false;
    const id = ST.ui.selected[0], v = Number(r.value);
    if (id == null) return;
    const args = r.dataset.slider === 'spd' ? { kind: 'speed', speed: v / Number(r.dataset.f) } : r.dataset.slider === 'alt' ? { kind: 'altitude', alt: v } : { kind: 'altitude', alt: -v };
    order(id, args, 'conduct');
  });
  window.addEventListener('pointerup', () => { if (CARD.sliding) setTimeout(() => { CARD.sliding = false; }, 300); });
  // pointerdown, not click: the card is redrawn twice a second.
  card.addEventListener('pointerdown', (ev) => {
    const s = ST.ui, b = (sel) => ev.target.closest(sel);
    const tb = b('button[data-ctab]');
    if (tb) { ev.preventDefault(); CARD.tab = tb.dataset.ctab; showCardTab(card); return; }
    const fr = b('button[data-froe]'), fs = b('button[data-fstop]'), fk = b('button[data-fsmoke]'), fd = b('button[data-froads]');
    if (fr || fs || fk || fd) {
      ev.preventDefault();
      if (s.formation != null) {
        const args = fr ? { kind: 'formation_roe', level: fr.dataset.froe } : fs ? { kind: 'formation_stop' } : fd ? { kind: 'formation_roads', level: fd.dataset.froads } : { kind: 'formation_smoke' };
        invoke('sim_order', { seq: 0, unit: s.formation, ...args }).catch((err) => report('formation', err));
      } else {
        for (const unit of s.selected) {
          const args = fr ? { kind: 'roe', level: fr.dataset.froe } : fs ? { kind: 'stop' } : fd ? { kind: 'roads', level: fd.dataset.froads } : { kind: 'smoke' };
          invoke('sim_order', { seq: 0, unit, ...args }).catch(() => { /* units without smoke refuse it */ });
        }
      }
      return;
    }
    // Lot V0d (F-24): groups formed, changed and dissolved.
    const grp = (args) => invoke('sim_group', { seq: 0, group: null, units: [], name: null, style: null, ...args }).then((id) => { groupsChanged(); return id; }).catch((err) => { report('group', err); window.alert(String(err)); });
    if (b('button[data-gform]')) {
      ev.preventDefault();
      const ids = s.selected;
      const n = window.prompt(t('grp.name_prompt'), t('grp.default_name', [...ST.formations.values()].filter((f) => f.formed).length + 1));
      if (n && n.trim()) grp({ action: 'form', units: ids, name: n.trim() });
      return;
    }
    if (b('button[data-gleave]')) {
      ev.preventDefault();
      for (const f of ST.formations.values()) {
        const out = f.side === 0 ? s.selected.filter((id) => f.units.includes(id)) : [];
        if (out.length) grp({ action: 'remove', group: f.id, units: out });
      }
      return;
    }
    if (b('button[data-gaddto]')) {
      ev.preventDefault();
      const sel = card.querySelector('select[data-gtarget]'), g = sel ? Number(sel.value) : null, f = ST.formations.get(g);
      if (f) grp({ action: 'add', group: g, units: s.selected.filter((id) => !f.units.includes(id)) });
      return;
    }
    const gst = b('button[data-gstyle]'), gl = b('button[data-glead]'), gr = b('button[data-grem]');
    if (s.formation != null && (gst || gl || gr || b('button[data-gdissolve]'))) {
      ev.preventDefault();
      const fm = ST.formations.get(s.formation);
      if (gst) grp({ action: 'style', group: s.formation, style: Number(gst.dataset.gstyle) });
      else if (gl) grp({ action: 'leader', group: s.formation, units: [Number(gl.dataset.glead)] });
      else if (gr) grp({ action: 'remove', group: s.formation, units: [Number(gr.dataset.grem)] });
      else if (fm && window.confirm(t('grp.dissolve_confirm', fm.name))) grp({ action: 'dissolve', group: s.formation });
      return;
    }
    const gh = b('button[data-ghdg]');
    if (gh) { ev.preventDefault(); GROUP.hdg = (GROUP.hdg + Number(gh.dataset.ghdg) + 360) % 360; groupMove(); refreshCard(); return; }
    const gsp = b('button[data-gspdset]');
    if (gsp) {
      ev.preventDefault(); GROUP.spd = Number(gsp.dataset.gspdset);
      for (const u of GROUP.rows) invoke('sim_order', { seq: 0, unit: u.id, kind: 'speed', speed: GROUP.spd }).catch(() => {});
      refreshCard(); return;
    }
    if (b('button[data-gmove]')) { ev.preventDefault(); groupMove(); return; }
    const ga = b('button[data-galtp]'), gd = b('button[data-gdepthp]');
    if (ga) { ev.preventDefault(); groupAltitude(Number(ga.dataset.galtp)); refreshCard(); return; }
    if (gd) { ev.preventDefault(); groupDepth(Number(gd.dataset.gdepthp)); refreshCard(); return; }
    const su = b('button[data-selunit]');
    if (su) { const u = Number(su.dataset.selunit); selectUnits([u]); centre([u]); return; }
    const sb = b('button[data-selbase]');
    if (sb) { invoke('ui_select_base', { base: Number(sb.dataset.selbase) }).catch((err) => report('select', err)); return; }
    const sf = b('button[data-selform]');
    if (sf) {
      const fid = Number(sf.dataset.selform), fm = ST.formations.get(fid);
      invoke('ui_select', { ids: fm ? fm.units : [], formation: fid }).catch((err) => report('select', err));
      return;
    }
    const id = s.selected.length ? s.selected[0] : null;
    if (id == null) return;
    if (b('button[data-smoke]')) { order(id, { kind: 'smoke' }, 'smoke'); return; }
    if (b('button[data-clearroe]')) { order(id, { kind: 'clear_roe' }, 'roe'); return; }
    const cb = b('button[data-spd],button[data-spdmax],button[data-spdset],button[data-alt],button[data-altd],button[data-hdg],button[data-cancelatk],button[data-roads]');
    if (cb && CARD.last) { const args = conductOrder(cb, CARD.last); if (args) order(id, args, 'conduct'); return; }
    const jk = b('button[data-jamk]');
    if (jk) { order(id, { kind: 'jam_one', launcher: Number(jk.dataset.jamk), level: jk.dataset.jamon }, 'jam'); return; }
    const rd = b('button[data-radio]'), r = b('button[data-roe]'), j = b('button[data-jam]'), fb = b('button[data-fire]'), em = b('button[data-emcon]'), lb = b('button[data-loiter]');
    if (rd) order(id, { kind: 'radio', level: rd.dataset.radio }, 'radio');
    else if (r) order(id, { kind: 'roe', level: r.dataset.roe }, 'roe');
    else if (j) order(id, { kind: 'jam', level: j.dataset.jam }, 'jam');
    else if (lb) {
      // Lot P10.96: the zone is drawn on the map (centre, then radius), then the munition leaves.
      const w = CARD.last && CARD.last.weapons.find((x) => x.launcher === Number(lb.dataset.loiter));
      tauri.event.emitTo('main', 'draw_loiter', { unit: id, launcher: Number(lb.dataset.loiter), name: w ? w.name : '', reach_km: w ? Math.max(...w.range_km) : 0 }).catch((e) => report('draw', e));
    }
    else if (fb) openFirePanel(Number(fb.dataset.fire));
    else if (em) { CARD.pending.set(id, em.dataset.emcon); order(id, { kind: 'emcon', level: em.dataset.emcon }, 'emcon'); }
  });
  ST.subs.push(() => { document.getElementById('firepanel').style.display = 'none'; refreshCard(); });
  refreshCard();
}

async function start() {
  await loadDict().catch((e) => report('lang', e));
  // A change of language redraws the window from scratch.
  tauri.event.listen('lang', () => location.reload());
  // Units of measure and time zone changed in the options (lot P9.9): redrawn from scratch.
  window.addEventListener('storage', (e) => { if (e.key === 'storm.units' || e.key === 'storm.time') location.reload(); });
  // A new world (new game, loaded save: lot P9.8) redraws the window from scratch.
  tauri.event.listen('world', () => { if (PANEL !== 'editor' && PANEL !== 'options') location.reload(); });
  try {
    ST.info = await invoke('sim_info');
    for (const u of ST.info.units || []) ST.meta.set(u.id, u);
    ST.formations = new Map((ST.info.formations || []).map((x) => [x.id, x]));
    ST.ui = await invoke('ui_get');
  } catch (e) { report('start', e); }
  tauri.event.listen('ui', (e) => { ST.ui = e.payload; for (const f of ST.subs) f(); });
  // Lot V0d (F-24): groups formed, changed or dissolved.
  tauri.event.listen('formations', () => {
    invoke('sim_formations').then((list) => { ST.formations = new Map(list.map((x) => [x.id, x])); for (const f of ST.subs) f(); }).catch(() => {});
  });
  tauri.event.listen('card_section', (e) => { CARD.focus = e.payload; });
  const root = document.getElementById('root');
  switch (PANEL) {
    case 'card': startCard(); break;
    case 'journal': render(html`<${Journal} />`, root); break;
    case 'contacts': render(html`<${Contacts} />`, root); break;
    case 'ai': render(html`<${AiLog} />`, root); break;
    case 'oob': render(html`<${Oob} />`, root); break;
    case 'table': render(html`<${TableView} />`, root); break;
    case 'todo': render(html`<${Todo} />`, root); break;
    case 'missions': render(html`<${Missions} />`, root); break;
    case 'plan': render(html`<${Plan} />`, root); break;
    case 'why': render(html`<${Why} />`, root); break;
    case 'doctrine': render(html`<${Doctrine} />`, root); break;
    case 'losses': render(html`<${Losses} />`, root); break;
    case 'space': render(html`<${SpacePanel} />`, root); break;
    case 'geo': render(html`<${GeoPanel} />`, root); break;
    case 'product': render(html`<${ProductPanel} />`, root); break;
    case 'briefing': render(html`<${Briefing} />`, root); break;
    case 'debrief': render(html`<${Debrief} />`, root); break;
    case 'options': render(html`<${Options} />`, root); break;
    case 'sounds': render(html`<${SoundsPanel} />`, root); break;
    case 'editor': render(html`<${Editor} />`, root); break;
    case 'help': render(html`<${Help} />`, root); break;
    case 'dbsheet': render(html`<${DbSheet} />`, root); break;
    default: root.textContent = `${t('ui.unknown_panel')} ${PANEL}`;
  }
}
start();

// Menu shortcuts typed in a panel window go to the map window, which carries them out.
window.addEventListener('keydown', (e) => {
  if (!tauri || ['SELECT', 'INPUT', 'TEXTAREA'].includes(e.target.tagName)) return;
  // Lot P22: N, O and Escape belong to the missions window.
  if (PANEL === 'missions' && MW.key && MW.key(e)) { e.preventDefault(); return; }
  // Lot ED2: the editor keeps its own shortcuts (undo, copy, paste, duplicate, select all, delete).
  if (PANEL === 'editor' && (((e.ctrlKey || e.metaKey) && /^[zycvda]$/i.test(e.key)) || e.key === 'Delete')) return;
  // Keypad digits: the map views (lot P9.7).
  const pad = padDigit(e);
  if (pad) { e.preventDefault(); tauri.event.emitTo('main', 'menu', `mapview:${e.ctrlKey || e.metaKey ? 'save' : 'go'}:${pad}`).catch(() => {}); return; }
  const id = KEYS.action(e);
  if (!id) return;
  e.preventDefault();
  tauri.event.emitTo('main', 'menu', id).catch(() => {});
}, true);
