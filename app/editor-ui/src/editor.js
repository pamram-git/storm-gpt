// STORM Editor — the window (lot P18.1): one window, the map in the centre, the catalogue and the
// order of battle on the left, the inspector on the right, the timeline at the bottom, the frame
// of the scenario at the top (mockup P18.0). The scenario stays a TOML file that STORM reads; the
// editor keeps its own data beside it (`<scenario>.editor.json`). Interface in English (decision of
// P, 13/12/2026); the modules shared with STORM's in-game editor take their words from STORM's
// English dictionary.
const tauri = window.STORM_TAURI;
const { html, render, useState, useEffect, useRef } = window.htmPreact;
const invoke = (cmd, args) => tauri.core.invoke(cmd, args);
const esc = escapeHtml;
/** Domains of the catalogue (edcat.js needs it, as panels.js gives it in STORM). */
const DOM_KEY = { Air: 'dom.air', Surface: 'dom.surface', Subsurface: 'dom.subsurface', Ground: 'dom.ground', Facility: 'dom.facility' };
const XE_STEPS = [['frame', 'Frame'], ['forces', 'Forces'], ['missions', 'Missions'], ['events', 'Events']];
const XE_ROE = [['libres', 'Free'], ['restreintes', 'Tight'], ['tenues', 'Hold']];
const XE_EMCON = [['', 'Default'], ['silence', 'Silent'], ['navigation', 'Navigation'], ['radars', 'Radars'], ['actif', 'Active']];
const XE_AUTOSAVE = 'storm.editor.autosave';
/** Countries of the platforms (key → list), filled from the catalogue and asked when missing. */
const XE_PNAT = new Map();
function xePnat(key, redraw) {
  if (!key) return null;
  if (XE_PNAT.has(key)) return XE_PNAT.get(key);
  XE_PNAT.set(key, null);
  invoke('editor_platform_nations', { platform: key }).then((n) => { XE_PNAT.set(key, n || []); if (redraw) redraw(); }).catch(() => XE_PNAT.set(key, []));
  return null;
}
const xeDomain = (u) => String((u && u.platform) || '').split(':')[1] || '';
const clone = (x) => structuredClone(x);
/** An aircraft item is based at the nearest air base: a series of it is one unit line. */
const item0Air = (it) => String((it && it.platform) || '').split(':')[1] === 'aircraft';
/** A unit copied from the map's menu, pasted with a right click on an empty point. */
const XE_CLIP = { unit: null };

function report(what, e) { console.error(what, e); diagLog('error', `${what}: ${(e && (e.stack || e.message)) || e}`); }
window.addEventListener('unhandledrejection', (e) => report('promise', e.reason));

/** A labelled field of the inspector. */
const Field = ({ label, children }) => html`<label class="xe-f"><span>${label}</span>${children}</label>`;
/** Chips: one choice among a few. */
const Chips = ({ value, options, onPick }) => html`<div class="xe-chips">${options.map(([v, l]) => html`<button class=${`chip ${value === v ? 'on' : ''}`} onClick=${() => onPick(v)}>${l}</button>`)}</div>`;
const num = (v) => (v === '' || v == null || Number.isNaN(Number(v)) ? undefined : Number(v));

// ---- Inspector: a unit ---------------------------------------------------------------------------

function UnitInspector({ d, i, change, remove, tpl }) {
  const u = d.unit[i];
  const [nats, setNats] = useState([]);
  const [hulls, setHulls] = useState([]);
  const [, redraw] = useState(0);
  useEffect(() => {
    if (!u) return;
    invoke('editor_platform_nations', { platform: u.platform }).then(setNats).catch(() => setNats([]));
    invoke('editor_hulls', { platform: u.platform }).then(setHulls).catch(() => setHulls([]));
  }, [u && u.platform]);
  if (!u) return null;
  const set = (k, v) => change((x) => { const w = x.unit[i]; const before = clone(w); if (v === undefined || v === '') delete w[k]; else w[k] = v; if (k === 'name' || k === 'count') edRelabel(x, before, w); });
  const air = xeDomain(u) === 'aircraft', sub = xeDomain(u) === 'subsurface';
  const p = PHOTO.get(u.platform, () => redraw((n) => n + 1));
  return html`<div class="xe-insp">
    <div class="lbl">Unit</div>
    ${p ? html`<img class="xe-photo photo-open" data-photo=${u.platform} src=${PHOTO.src(p)} alt="" draggable="false" />` : null}
    <input class="xe-title" value=${u.name} onChange=${(e) => set('name', e.target.value.trim() || u.name)} />
    <div class="xe-sub">${u.platform}</div>
    ${hulls.length ? html`<${Field} label="Named ship"><select value=${hulls.some((h) => h.name === u.name) ? u.name : ''} onChange=${(e) => e.target.value && set('name', e.target.value)}>
      <option value="">—</option>${hulls.map((h) => html`<option value=${h.name}>${h.name}${h.pennant ? ` (${h.pennant})` : ''}</option>`)}</select><//>` : null}
    <div class="lbl">Side</div>
    <${Chips} value=${u.side === 'rouge' ? 'red' : u.side === 'bleu' ? 'blue' : u.side} options=${[['blue', 'Blue'], ['red', 'Red'], ['neutral', 'Neutral']]} onPick=${(v) => set('side', v)} />
    <div class="xe-grid">
      <${Field} label="Nation"><select value=${u.nation || ''} onChange=${(e) => set('nation', e.target.value || undefined)}>
        <option value="">Automatic</option>${nats.map((c) => html`<option value=${c}>${c}</option>`)}</select><//>
      <${Field} label="Count"><input type="number" min="1" max="999" value=${u.count || 1} onChange=${(e) => set('count', Math.max(1, Number(e.target.value) || 1))} /><//>
      ${air ? html`<${Field} label="Home base"><select value=${u.base || ''} onChange=${(e) => set('base', e.target.value || undefined)}>
        <option value="">None (airborne)</option>${(d.base || []).map((b) => html`<option value=${b.name}>${b.name}</option>`)}</select><//>` : null}
      ${air ? html`<${Field} label="Altitude (m)"><input type="number" step="100" placeholder="default" value=${u.alt_m ?? ''} onChange=${(e) => set('alt_m', num(e.target.value))} /><//>` : null}
      ${sub ? html`<${Field} label="Depth (m)"><input type="number" step="10" placeholder="default" value=${u.depth_m ?? ''} onChange=${(e) => set('depth_m', num(e.target.value))} /><//>` : null}
      <${Field} label="Speed (kt)"><input type="number" step="1" placeholder="cruise" value=${u.speed_kt ?? ''} onChange=${(e) => set('speed_kt', num(e.target.value))} /><//>
      <${Field} label="Starts (min)"><input type="number" min="0" step="5" value=${u.delay_min || 0} onChange=${(e) => set('delay_min', Number(e.target.value) > 0 ? Number(e.target.value) : undefined)} /><//>
      <${Field} label="Emissions"><select value=${u.emcon || ''} onChange=${(e) => set('emcon', e.target.value || undefined)}>${XE_EMCON.map(([v, l]) => html`<option value=${v}>${l}</option>`)}</select><//>
    </div>
    <div class="lbl">Rules of engagement</div>
    <${Chips} value=${u.roe || 'restreintes'} options=${XE_ROE} onPick=${(v) => set('roe', v === 'restreintes' ? undefined : v)} />
    ${air ? html`<${LoadoutEditor} u=${u} i=${i} change=${change} tpl=${tpl} />` : null}
    <div class="lbl">Missions</div>
    <div class="xe-note">${(d.mission || []).filter((m) => (m.units || []).some((n) => edLabelsOf(u).includes(n))).map((m) => m.name).join(', ') || 'None'}</div>
    <p class="xe-hint">Defaults come from the base: side from the country, nearest air base, cruise altitude and speed of the model.</p>
    <button class="btn danger" onClick=${remove}>Remove unit</button>
  </div>`;
}

// ---- Inspector: loadout of an aircraft (lot P18.2) ----------------------------------------------

/** The stores of an aircraft: a template of the shared file in one click, the published
 *  configurations of the base, or stores dragged onto the store groups (stations); the mass is
 *  checked against the payload; « Save as template » writes the shared file. */
function LoadoutEditor({ u, i, change, tpl }) {
  const [choices, setChoices] = useState([]);
  const [published, setPublished] = useState([]);
  const [info, setInfo] = useState(null);
  const [open, setOpen] = useState(false);
  useEffect(() => {
    invoke('editor_stores', { platform: u.platform }).then(setChoices).catch(() => setChoices([]));
    invoke('editor_loadouts', { platform: u.platform }).then(setPublished).catch(() => setPublished([]));
    invoke('editor_platform_info', { platform: u.platform }).then(setInfo).catch(() => setInfo(null));
  }, [u.platform]);
  const mine = (tpl.list || []).filter((x) => x.platform === u.platform);
  const stores = u.stores || null;
  const counts = new Map((stores || choices.map((c) => ({ weapon: c.key, count: c.default }))).map((s) => [s.weapon, s.count]));
  const cur = choices.map((c) => ({ weapon: c.key, count: counts.get(c.key) || 0 }));
  const mass = xeLoadoutMass(cur, choices), payload = info && info.payload_max_kg;
  const setStores = (list) => change((x) => { const w = x.unit[i]; w.stores = list.filter((s) => s.count > 0); delete w.loadout; });
  const bump = (key, dv) => {
    const c = choices.find((x) => x.key === key);
    const next = cur.map((s) => ({ ...s }));
    const s = next.find((x) => x.weapon === key);
    if (!s || !c) return;
    // A store group holds `capacity` stores at most (the stations of that group).
    if (dv > 0 && c.group) {
      const inGroup = next.filter((x) => (choices.find((y) => y.key === x.weapon) || {}).group === c.group).reduce((a, x) => a + x.count, 0);
      if (c.capacity != null && inGroup >= c.capacity) return;
    }
    s.count = Math.max(0, s.count + dv);
    setStores(next);
  };
  const groups = [...new Set(choices.map((c) => c.group || ''))];
  const state = !stores && !u.loadout ? 'Base default' : u.loadout ? `Published: ${u.loadout}` : 'Custom stores';
  const saveTpl = () => {
    const name = window.prompt('Template name', `${u.name} ${new Date().toISOString().slice(0, 10)}`);
    if (!name) return;
    tpl.save({ name, platform: u.platform, stores: cur.filter((s) => s.count > 0) });
  };
  return html`<div class="xe-lo">
    <div class="lbl">Loadout</div>
    <div class="xe-chips">
      <button class=${`chip ${!stores && !u.loadout ? 'on' : ''}`} onClick=${() => change((x) => { delete x.unit[i].stores; delete x.unit[i].loadout; })}>Default</button>
      ${published.map((l) => html`<button class=${`chip ${u.loadout === l.key ? 'on' : ''}`} title=${l.source} onClick=${() => change((x) => { x.unit[i].loadout = l.key; delete x.unit[i].stores; })}>${l.name}</button>`)}
      ${mine.map((x) => html`<button class="chip tpl" title=${x.stores.map((s) => `${s.count}× ${s.weapon}`).join('\n')} onClick=${() => change((y) => xeApplyTemplate(y.unit[i], x))}>★ ${x.name}</button>`)}
    </div>
    <div class="xe-note">${state} · ${Math.round(mass.kg)} kg${payload ? ` of ${Math.round(payload)} kg` : ''}${payload && mass.kg > payload ? html` <b class="bad">over the payload</b>` : null}</div>
    <button class="btn" onClick=${() => setOpen(!open)}>${open ? 'Close the stations' : 'Edit the stations'}</button>
    ${open ? html`<div class="xe-st">
      <span class="xe-hint">Drag a store onto a station group · click a store there to take one off</span>
      <div class="xe-chips">${choices.map((c) => html`<span class="chip drag" role="button" draggable="true" title=${`${c.mass_kg != null ? `${Math.round(c.mass_kg)} kg · ` : ''}double-click: one more`}
        onDragStart=${(e) => { e.dataTransfer.setData('application/x-storm-store', c.key); e.dataTransfer.setData('text/plain', c.name); e.dataTransfer.effectAllowed = 'copy'; }}
        onDblClick=${() => bump(c.key, 1)}>${c.name}</span>`)}</div>
      ${groups.map((g) => {
        const here = choices.filter((c) => (c.group || '') === g);
        const n = here.reduce((a, c) => a + (counts.get(c.key) || 0), 0), cap = here[0] && here[0].capacity;
        const over = (e) => { if ([...e.dataTransfer.types].includes('application/x-storm-store')) { e.preventDefault(); e.dataTransfer.dropEffect = 'copy'; } };
        return html`<div class="xe-station" onDragEnter=${over} onDragOver=${over}
          onDrop=${(e) => { const k = e.dataTransfer.getData('application/x-storm-store'); if (k && here.some((c) => c.key === k)) bump(k, 1); }}>
          <div class="xe-st-h"><b>${g || 'Other stores'}</b><small>${cap != null ? `${n} / ${cap}` : n}</small></div>
          <div class="xe-chips">${here.filter((c) => (counts.get(c.key) || 0) > 0).map((c) => html`<button class="chip on" onClick=${() => bump(c.key, -1)}>${counts.get(c.key)}× ${c.name}</button>`)}</div>
        </div>`;
      })}
      <div class="xe-row"><button class="btn" onClick=${saveTpl}>Save as template</button><small class="xe-hint">${tpl.path ? `Shared with STORM: ${tpl.path}` : ''}</small></div>
    </div>` : null}
  </div>`;
}

// ---- Inspector: a formation of the base placed as a whole ----------------------------------------

function FormationInspector({ d, i, change, remove }) {
  const f = d.formation[i];
  if (!f) return null;
  const set = (k, v) => change((x) => { if (v === undefined || v === '') delete x.formation[i][k]; else x.formation[i][k] = v; });
  return html`<div class="xe-insp">
    <div class="lbl">Formation</div>
    <input class="xe-title" value=${f.name} onChange=${(e) => set('name', e.target.value.trim() || f.name)} />
    <div class="xe-sub">${f.formation}</div>
    <div class="lbl">Side</div>
    <${Chips} value=${f.side === 'rouge' ? 'red' : f.side === 'bleu' ? 'blue' : f.side} options=${[['blue', 'Blue'], ['red', 'Red'], ['neutral', 'Neutral']]} onPick=${(v) => set('side', v)} />
    <div class="xe-grid">
      <${Field} label="Heading (°)"><input type="number" min="0" max="359" value=${f.heading ?? 0} onChange=${(e) => set('heading', ((Number(e.target.value) || 0) % 360 + 360) % 360)} /><//>
      <${Field} label="Speed (kt)"><input type="number" step="1" placeholder="cruise" value=${f.speed_kt ?? ''} onChange=${(e) => set('speed_kt', num(e.target.value))} /><//>
      <${Field} label="Starts (min)"><input type="number" min="0" step="5" value=${f.delay_min || 0} onChange=${(e) => set('delay_min', Number(e.target.value) > 0 ? Number(e.target.value) : undefined)} /><//>
      <${Field} label="Emissions"><select value=${f.emcon || ''} onChange=${(e) => set('emcon', e.target.value || undefined)}>${XE_EMCON.map(([v, l]) => html`<option value=${v}>${l}</option>`)}</select><//>
    </div>
    <div class="lbl">Rules of engagement</div>
    <${Chips} value=${f.roe || 'restreintes'} options=${XE_ROE} onPick=${(v) => set('roe', v === 'restreintes' ? undefined : v)} />
    <p class="xe-hint">A formation of the base is placed as a whole: its members spread around this point when the scenario loads.</p>
    <button class="btn danger" onClick=${remove}>Remove formation</button>
  </div>`;
}

// ---- Inspector: an air base ([[base]]; P, 14/12/2026) -------------------------------------------

/** Name, elevation, fuel and munition stocks of an air base (as the in-game editor offers them);
 *  the aircraft based there. */
function BaseInspector({ d, i, change, remove }) {
  const b = d.base[i];
  const [q, setQ] = useState('');
  const [found, setFound] = useState([]);
  useEffect(() => {
    if (q.trim().length < 2) { setFound([]); return undefined; }
    const h = setTimeout(() => invoke('editor_search', { what: 'weapon', query: q.trim(), domain: null, nation: null, limit: 30 }).then(setFound).catch(() => setFound([])), 200);
    return () => clearTimeout(h);
  }, [q]);
  if (!b) return null;
  const based = (d.unit || []).filter((u) => u.base === b.name);
  const short = (k) => String(k).replace('dbs:munition:', '').replace('dbs:weapon:', '');
  return html`<div class="xe-insp">
    <div class="lbl">Air base</div>
    <input class="xe-title" value=${b.name} onChange=${(e) => { const n = e.target.value.trim(); if (n) change((x) => xeRenameBase(x, i, n)); }} />
    <div class="xe-sub">${b.lat.toFixed(4)}° ${b.lon.toFixed(4)}°</div>
    <div class="xe-grid">
      <${Field} label="Elevation (m)"><input type="number" step="1" value=${b.elevation_m ?? 0} onChange=${(e) => change((x) => { x.base[i].elevation_m = num(e.target.value) ?? 0; })} /><//>
      <${Field} label="Fuel stock (kg)"><input type="number" min="0" step="1000" placeholder="default" value=${b.fuel_kg ?? ''} onChange=${(e) => change((x) => { const v = num(e.target.value); if (v == null || v < 0) delete x.base[i].fuel_kg; else x.base[i].fuel_kg = v; })} /><//>
    </div>
    <div class="lbl">Munition stock</div>
    ${(b.stock || []).map((st, j) => html`<div class="xe-stock"><span title=${st.weapon}>${short(st.weapon)}</span>
      <input type="number" min="0" step="1" value=${st.count} onChange=${(e) => change((x) => { x.base[i].stock[j].count = Math.max(0, Math.round(num(e.target.value) || 0)); })} />
      <button class="mini" title="Remove" onClick=${() => change((x) => { x.base[i].stock.splice(j, 1); if (!x.base[i].stock.length) delete x.base[i].stock; })}>✕</button></div>`)}
    <${Field} label="Add a munition"><input placeholder="Name or kind…" value=${q} onInput=${(e) => setQ(e.target.value)} /><//>
    ${found.length ? html`<div class="xe-found">${found.map((w) => html`<button class="xe-oob" onClick=${() => { change((x) => { const s2 = (x.base[i].stock ||= []); if (!s2.some((y) => y.weapon === w.key)) s2.push({ weapon: w.key, count: 10 }); }); setQ(''); }}><span>${w.name}</span><small>${w.detail}</small></button>`)}</div>` : null}
    <p class="xe-hint">Without a munition stock, aircraft rearm freely here; without a fuel stock, they refuel freely (or ten full loads once there is a munition stock).</p>
    <div class="lbl">Aircraft based here</div>
    <div class="xe-note">${based.map((u) => u.name).join(', ') || 'None'}</div>
    <button class="btn danger" onClick=${remove}>Remove base</button>
  </div>`;
}

/** The catalogue's air base (P, 14/12/2026): dragged onto the map or placed with a click. */
function BaseCatalogue({ placing, onPlace }) {
  const item = { base: true, name: 'Air base' };
  return html`<div class="lab sect">Bases</div>
    <div class=${`xe-basecat ${placing && placing.base ? 'on' : ''}`} draggable="true" onDragStart=${(e) => edCatDragStart(e, item)} title="Drag onto the map: a [[base]] named after the nearest town">
      <span class="sym"></span><b>Air base</b><small>airfield, aircraft home base</small>
      <button class="mini" onClick=${() => onPlace(item)}>Place</button></div>`;
}

// ---- Inspector: a mission (minimal until P18.3) --------------------------------------------------

function MissionInspector({ d, i, change }) {
  const m = d.mission[i];
  if (!m) return null;
  const set = (k, v) => change((x) => { if (v === undefined || v === '') delete x.mission[i][k]; else x.mission[i][k] = v; });
  const z = m.zone || {};
  return html`<div class="xe-insp">
    <div class="lbl">Mission</div>
    <input class="xe-title" value=${m.name} onChange=${(e) => set('name', e.target.value.trim() || m.name)} />
    <div class="xe-sub">${m.kind} · ${m.side}</div>
    ${m.zone ? html`<${Field} label="Zone radius (km)"><input type="number" min="1" value=${z.radius_km || 20} onChange=${(e) => change((x) => { x.mission[i].zone.radius_km = Math.max(1, Number(e.target.value) || 20); })} /><//>` : null}
    <${Field} label="Starts (min)"><input type="number" min="0" step="5" value=${m.delay_min || 0} onChange=${(e) => set('delay_min', Number(e.target.value) > 0 ? Number(e.target.value) : undefined)} /><//>
    <div class="lbl">Assigned</div>
    ${(m.units || []).map((n) => html`<div class="kv"><span>${n}</span><button class="mini" onClick=${() => change((x) => { x.mission[i].units = x.mission[i].units.filter((y) => y !== n); })}>✕</button></div>`)}
    <p class="xe-hint">Drop a unit of the order of battle here to assign it. Visual creation of missions comes with lot P18.3.</p>
  </div>`;
}

// ---- Left panel by step ---------------------------------------------------------------------------

function FramePanel({ d, change, side, setSide, wizard }) {
  const s = d.scenario || {};
  const set = (k, v) => change((x) => { x.scenario[k] = v; });
  const ai = (sideName) => (d.ai || []).find((a) => a.side === sideName);
  const setAi = (sideName, on) => change((x) => {
    x.ai = (x.ai || []).filter((a) => a.side !== sideName);
    if (on) x.ai.push({ side: sideName, doctrine: sideName === 'red' ? 'russie' : 'otan', profile: 'prudent', difficulty: 'veteran', intel: [] });
    if (!x.ai.length) delete x.ai;
  });
  const end = d.end || {};
  return html`<div class="xe-pane">
    <button class="btn wide" onClick=${wizard}>New scenario with the assistant…</button>
    <${Field} label="Name"><input value=${s.name || ''} onChange=${(e) => set('name', e.target.value)} /><//>
    <${Field} label="Briefing"><textarea rows="6" value=${s.description || ''} onChange=${(e) => set('description', e.target.value)}></textarea><//>
    <div class="xe-grid">
      <${Field} label="Seed"><input type="number" value=${s.seed ?? 1} onChange=${(e) => set('seed', Math.max(0, Number(e.target.value) || 0))} /><//>
      <${Field} label="Ends after (h)"><input type="number" min="0" step="1" value=${end.hours ?? ''} placeholder="none" onChange=${(e) => change((x) => { const h = Number(e.target.value); if (h > 0) { x.end = { ...(x.end || {}), hours: h }; delete x.end.at; } else if (x.end) delete x.end.hours; })} /><//>
    </div>
    <div class="lbl">Sides</div>
    <label class="ck"><input type="checkbox" checked=${!!ai('blue')} onChange=${(e) => setAi('blue', e.target.checked)} />Blue played by the AI</label>
    <label class="ck"><input type="checkbox" checked=${!!ai('red')} onChange=${(e) => setAi('red', e.target.checked)} />Red played by the AI</label>
    <div class="lbl">Design notes (kept beside the scenario, not read by STORM)</div>
    <textarea rows="5" value=${side.notes || ''} onChange=${(e) => setSide({ ...side, notes: e.target.value })}></textarea>
  </div>`;
}

/** Lot P18.2: the order of battle as a tree (sides, air bases with their aircraft, ships with
 *  the aircraft they carry). Rows are dragged: onto a side's title (change of side), an air base
 *  (home base), a ship (embarked), another unit (moved before it), the map, a mission zone or the
 *  timeline. Ctrl+click adds a unit to the selection, Shift+click selects a range. */
function OobPanel({ d, sel, select, change, pick }) {
  const sides = [['blue', 'Blue', 0], ['red', 'Red', 1], ['neutral', 'Neutral', 2]];
  const [over, setOver] = useState('');
  const many = sel && sel.kind === 'unit' ? (sel.many || [sel.i]) : [];
  const dropOn = (key, target) => ({
    onDragEnter: (e) => { if ([...e.dataTransfer.types].includes(XE_UNIT_MIME)) { e.preventDefault(); setOver(key); } },
    onDragOver: (e) => { if ([...e.dataTransfer.types].includes(XE_UNIT_MIME)) { e.preventDefault(); e.dataTransfer.dropEffect = 'move'; } },
    onDragLeave: () => setOver((o) => (o === key ? '' : o)),
    onDrop: (e) => {
      e.preventDefault(); e.stopPropagation(); setOver('');
      const i = Number(e.dataTransfer.getData(XE_UNIT_MIME));
      if (Number.isNaN(i)) return;
      let at = -1;
      const probe = clone(d);
      if (xeOobDrop(probe, i, target) < 0) return;
      change((x) => { at = xeOobDrop(x, i, target); });
      setTimeout(() => at >= 0 && select('unit', at), 0);
    },
  });
  const row = (i, depth) => {
    const u = d.unit[i];
    const k = ['blue', 'red', 'neutral'][xeSideNo(u.side)];
    const ship = xeDomain(u) === 'surface' && (u.count || 1) === 1;
    const key = `u${i}`;
    const target = ship ? { kind: 'ship', name: u.name } : { kind: 'before', j: i };
    return html`<div class=${`xe-oob d${depth} ${many.includes(i) ? 'on' : ''} ${over === key ? 'over' : ''}`} draggable="true"
      onDragStart=${(e) => { e.dataTransfer.setData(XE_UNIT_MIME, String(i)); e.dataTransfer.setData('text/plain', u.name); e.dataTransfer.effectAllowed = 'move'; }}
      ...${dropOn(key, target)}
      onClick=${(e) => pick(i, e)} title=${ship ? 'Drop an aircraft here to embark it; another unit to put it before this one' : 'Drop a unit here to put it before this one'}>
      <b class=${`g side-${k}`}>${XE_GLYPH[xeDomain(u)] || '?'}</b><span>${u.name}${u.count > 1 ? ` ×${u.count}` : ''}</span>
      <small>${u.delay_min > 0 ? `+${u.delay_min} min` : u.lat == null ? (u.base || u.ship || 'no position') : ''}</small></div>`;
  };
  return html`<div class="xe-pane">
    ${sides.map(([k, label, n]) => {
      const tree = xeOobTree(d, n);
      const count = (d.unit || []).filter((u) => xeSideNo(u.side) === n).length;
      return html`<div class=${`lbl side-${k} xe-side-drop ${over === `s${k}` ? 'over' : ''}`} ...${dropOn(`s${k}`, { kind: 'side', side: k })} title="Drop a unit here to give it to this side">${label} · ${count} unit lines</div>
        ${tree.map((r) => (r.kind === 'base' ? html`<div class=${`xe-oob base ${over === `b${k}${r.b}` ? 'over' : ''}`} ...${dropOn(`b${k}${r.b}`, { kind: 'base', name: d.base[r.b].name })} onClick=${() => select('base', r.b)}>
            <b class="g">B</b><span>${d.base[r.b].name}</span><small>${r.kids.length} aircraft</small></div>
            ${r.kids.map((i) => row(i, 1))}`
          : html`${row(r.i, 0)}${r.kids.map((i) => row(i, 1))}`))}`;
    })}
    ${(d.formation || []).length ? html`<div class="lbl">Formations of the base</div>
      ${d.formation.map((f, i) => html`<div class=${`xe-oob ${sel && sel.kind === 'formation' && sel.i === i ? 'on' : ''}`} onClick=${() => select('formation', i)}>
        <b class=${`g side-${['blue', 'red', 'neutral'][xeSideNo(f.side)]}`}>=</b><span>${f.name}</span><small>${f.delay_min > 0 ? `+${f.delay_min} min` : ''}</small></div>`)}` : null}
    ${(d.base || []).length ? html`<div class="lbl">Air bases</div>
      ${d.base.map((b, i) => html`<div class=${`xe-oob ${sel && sel.kind === 'base' && sel.i === i ? 'on' : ''} ${over === `B${i}` ? 'over' : ''}`} ...${dropOn(`B${i}`, { kind: 'base', name: b.name })} onClick=${() => select('base', i)}>
        <b class="g">B</b><span>${b.name}</span><small>${(d.unit || []).filter((u) => u.base === b.name).length} aircraft</small></div>`)}` : null}
    ${(d.unit || []).length ? null : html`<p class="xe-hint">No unit yet: drag platforms from the catalogue onto the map.</p>`}
    <p class="xe-hint">Drag a unit onto a side, an air base, a ship (embark), another unit (order), the map, a mission zone or the timeline. Ctrl+click or Shift+drag on the map selects several.</p>
  </div>`;
}

/** Lot P18.2: what the selected units share, set on all at once (one undo step). */
function ManyInspector({ d, idx, change, tpl, remove, select }) {
  const units = idx.map((i) => d.unit[i]).filter(Boolean);
  const set = (key, v) => change((x) => xeApplyMany(x, idx, key, v));
  const side = xeCommon(d, idx, 'side');
  const air = units.filter((u) => xeDomain(u) === 'aircraft');
  const plats = [...new Set(units.map((u) => u.platform))];
  const tpls = (tpl.list || []).filter((x) => plats.includes(x.platform));
  const delay = xeCommon(d, idx, 'delay_min');
  const mixed = html`<option value="?" disabled>(mixed)</option>`;
  return html`<div class="xe-insp">
    <div class="lbl">Selection</div>
    <div class="xe-title ro">${units.length} units</div>
    <div class="xe-chips">${units.slice(0, 12).map((u) => html`<button class="chip" onClick=${() => select('unit', d.unit.indexOf(u))}>${u.name}</button>`)}${units.length > 12 ? html`<span class="xe-hint">+${units.length - 12}</span>` : null}</div>
    <div class="lbl">Side</div>
    <${Chips} value=${side === 'rouge' ? 'red' : side === 'bleu' ? 'blue' : side} options=${[['blue', 'Blue'], ['red', 'Red'], ['neutral', 'Neutral']]} onPick=${(v) => set('side', v)} />
    <div class="lbl">Rules of engagement</div>
    <${Chips} value=${xeCommon(d, idx, 'roe') === '' ? 'restreintes' : xeCommon(d, idx, 'roe')} options=${XE_ROE} onPick=${(v) => set('roe', v)} />
    <div class="xe-grid">
      <${Field} label="Emissions"><select value=${xeCommon(d, idx, 'emcon') ?? '?'} onChange=${(e) => set('emcon', e.target.value)}>${mixed}${XE_EMCON.map(([v, l]) => html`<option value=${v}>${l}</option>`)}</select><//>
      <${Field} label="Starts (min)"><input type="number" min="0" step="5" placeholder="mixed" value=${delay === undefined ? '' : delay || 0} onChange=${(e) => set('delay_min', Number(e.target.value) || 0)} /><//>
      ${air.length ? html`<${Field} label=${`Home base (${air.length} aircraft)`}><select value=${(() => { const v = xeCommon(d, idx.filter((i) => xeDomain(d.unit[i]) === 'aircraft'), 'base'); return v === undefined ? '?' : v; })()} onChange=${(e) => set('base', e.target.value)}>
        ${mixed}<option value="">None (airborne)</option>${(d.base || []).map((b) => html`<option value=${b.name}>${b.name}</option>`)}</select><//>` : null}
      ${tpls.length ? html`<${Field} label="Loadout template"><select value="?" onChange=${(e) => { const t0 = tpls[Number(e.target.value)]; if (t0) set('template', t0); }}>
        <option value="?" disabled>Apply…</option>${tpls.map((x, k) => html`<option value=${k}>★ ${x.name}</option>`)}</select><//>` : null}
    </div>
    <p class="xe-hint">Each change applies to every selected unit at once (one undo). A template goes to the units of its platform only; the home base to the aircraft only. Drag one of them on the map to move them all; Ctrl+drag copies them.</p>
    <button class="btn danger" onClick=${remove}>Remove ${units.length} units</button>
  </div>`;
}

function MissionsPanel({ d, sel, select }) {
  return html`<div class="xe-pane">
    ${(d.mission || []).map((m, i) => html`<div class=${`xe-oob ${sel && sel.kind === 'mission' && sel.i === i ? 'on' : ''}`} onClick=${() => select('mission', i)}>
      <b class=${`g side-${xeSideNo(m.side) === 1 ? 'red' : 'blue'}`}>M</b><span>${m.name}</span><small>${m.kind} · ${(m.units || []).length}</small></div>`)}
    ${(d.mission || []).length ? null : html`<p class="xe-hint">No mission yet.</p>`}
    <p class="xe-hint">The visual creation of missions (CAP racetrack, strike, recon, naval patrol) is lot P18.3; until then STORM's in-game editor sets them.</p>
  </div>`;
}

/** The scenario's events ([[event]]) as TOML text, as the « Advanced sections » of STORM's editor. */
function EventsPanel({ d, change }) {
  const [text, setText] = useState('');
  const [err, setErr] = useState('');
  const [touched, setTouched] = useState(false);
  useEffect(() => { if (!touched) invoke('editor_section_toml', { key: 'event', value: d.event ?? null }).then(setText).catch((e) => setErr(String(e))); }, [d.event]);
  const apply = () => invoke('editor_section_parse', { key: 'event', text }).then((v) => { change((x) => { if (v == null) delete x.event; else x.event = v; }); setTouched(false); setErr(''); }).catch((e) => setErr(String(e)));
  return html`<div class="xe-pane">
    <div class="lbl">Events ([[event]], TOML)</div>
    <textarea class="xe-code" rows="18" spellcheck="false" value=${text} onInput=${(e) => { setText(e.target.value); setTouched(true); }}></textarea>
    <div class="xe-row"><button class="btn" disabled=${!touched} onClick=${apply}>Apply</button>${err ? html`<small class="bad">${err}</small>` : null}</div>
    <p class="xe-hint">Reinforcements: drop a platform or a unit on the timeline below. Messages, zone triggers and weather steps get their own tools with lot P18.5.</p>
  </div>`;
}

// ---- The window ----------------------------------------------------------------------------------

function App() {
  const [status, setStatus] = useState({ ready: false });
  const [doc, setDoc] = useState(null);             // { id, file, data }
  const [path, setPath] = useState(null);           // file on disk, once saved or opened
  const [side, setSide] = useState({});             // the editor's own data (.editor.json)
  const [dirty, setDirty] = useState(false);
  const [step, setStep] = useState('forces');
  const [left, setLeft] = useState('cat');
  const [sel, setSel] = useState(null);
  const [live, setLive] = useState(null);
  const [msg, setMsg] = useState('');
  const [wizard, setWizard] = useState(false);
  const [placeSide, setPlaceSide] = useState('auto');
  const [series, setSeries] = useState(false);
  const [seriesN, setSeriesN] = useState(4);
  const [newSide, setNewSide] = useState('blue');
  const [own, setOwn] = useState(null);
  const [sun, setSun] = useState(null);
  const [night, setNight] = useState(true);
  const [placing, setPlacing] = useState(null);
  const [playing, setPlaying] = useState(null);
  const [restore, setRestore] = useState(null);
  const [tpl, setTpl] = useState({ list: [], path: '' });
  const [, tick] = useState(0);
  const mapEl = useRef(null);
  const ref = useRef({});
  const d = doc && doc.data;

  // History of the data (edoob.js): every change is one step to undo.
  const change = (fn) => setDoc((cur) => {
    const next = clone(cur.data);
    fn(next);
    edHistPush(cur.data);
    setDirty(true);
    return { ...cur, data: next };
  });
  const undo = () => setDoc((cur) => { if (!cur || !EDHIST.past.length) return cur; EDHIST.future.push(cur.data); setDirty(true); return { ...cur, data: EDHIST.past.pop() }; });
  const redo = () => setDoc((cur) => { if (!cur || !EDHIST.future.length) return cur; EDHIST.past.push(cur.data); setDirty(true); return { ...cur, data: EDHIST.future.pop() }; });
  const fresh = (x, p, s) => {
    edHistReset(); setDoc(x); setPath(p || null); setSide(s || {}); setDirty(false); setSel(null); setLive(null);
    ref.current.view0 = s && s.view; ref.current.data = x.data;
    if (s && s.view && EDMAP.map) EDMAP.map.jumpTo({ center: s.view.center, zoom: s.view.zoom }); else setTimeout(() => edMapFit(x.data), 300);
  };

  // Start: the base loads on the editor's side; a file given at launch opens, else unsaved work
  // can be restored, else a new scenario.
  useEffect(() => {
    const poll = () => invoke('editor_status').then((s) => { setStatus(s); if (!s.ready && !s.error) setTimeout(poll, 400); }).catch((e) => report('status', e));
    loadDict().then(async () => {
      poll();
      const s = await invoke('editor_status');
      if (s.open) { openPath(s.open); return; }
      let saved = null;
      try { saved = JSON.parse(localStorage.getItem(XE_AUTOSAVE) || 'null'); } catch { /* none */ }
      if (saved && saved.doc) setRestore(saved);
      fresh(await invoke('editor_new'), null, {});
    }).catch((e) => report('start', e));
    invoke('loadout_templates').then((r) => setTpl((t0) => ({ ...t0, ...r }))).catch(() => {});
    const un = tauri.event.listen('play_ended', (e) => { setPlaying(null); setMsg(`STORM closed${e.payload.code ? ` (code ${e.payload.code})` : ''}: back to the editor.`); });
    return () => { un.then((f) => f()); };
  }, []);

  // The map starts once the window's layout is there (first scenario shown).
  useEffect(() => {
    if (!doc || EDMAP.map || !mapEl.current) return;
    edMapStart(mapEl.current, {
      select: (kind, i) => ref.current.select(kind, i),
      move: (i, lat, lon, kind, g) => ref.current.move(i, lat, lon, kind, g),
      drop: (e, ll) => ref.current.drop(e, ll),
      place: (ll) => ref.current.place(ll),
      armed: () => !!ref.current.placing,
      series: () => !!ref.current.series,
      placeLine: (a, b) => ref.current.placeLine(a, b),
      many: () => ref.current.many(),
      lasso: (hits, add) => ref.current.lasso(hits, add),
      handle: (o, i, h, from, to) => ref.current.handle(o, i, h, from, to),
      theatre: (k) => ref.current.theatre(k),
      context: (what, i, ll, cx, cy) => ref.current.context(what, i, ll, cx, cy),
      view: () => {},
    }).then(() => { const v = ref.current.view0; if (v) EDMAP.map.jumpTo({ center: v.center, zoom: v.zoom }); else if (ref.current.data) edMapFit(ref.current.data); }).catch((e) => report('map', e));
  }, [!!doc]);

  // Group templates of the shared file (edoob.js, lot ED3) for the assistant.
  useEffect(() => {
    EDTPL.save = (list) => invoke('editor_templates_save', { list }).catch((e) => setMsg(`Error: ${e}`));
    invoke('editor_templates').then((list) => { EDTPL.list = list; }).catch(() => {});
  }, []);

  // Working copy kept in the window's storage, to be restored after a crash.
  useEffect(() => {
    if (!doc || !dirty) return undefined;
    const h = setTimeout(() => { try { localStorage.setItem(XE_AUTOSAVE, JSON.stringify({ doc, path, side, at: new Date().toISOString() })); } catch { /* full */ } }, 1500);
    return () => clearTimeout(h);
  }, [doc, dirty]);

  // Engine check, a moment after the last change.
  useEffect(() => {
    if (!d || !status.ready) return undefined;
    const h = setTimeout(() => invoke('editor_check', { data: d }).then(setLive).catch((e) => setLive({ ok: false, message: String(e) })), 600);
    return () => clearTimeout(h);
  }, [d, status.ready]);

  const issues = d ? edLint(d) : [];
  const state = xeCheckState(issues, live);
  // Range circles of the selected unit (edcheck.js).
  const extra = d && sel && sel.kind === 'unit' ? edRangeFeatures(d, [sel.i], invoke, () => tick((n) => n + 1)) : [];
  useEffect(() => { if (d) edMapRender(d, sel, extra); });

  /** Units selected (several after a lasso, Ctrl+click or Shift+click). */
  const manyOf = (s0) => (s0 && s0.kind === 'unit' ? (s0.many && s0.many.length ? s0.many : [s0.i]) : []);
  const selectMany = (list) => { const l = [...new Set(list)].filter((i) => i >= 0); setSel(l.length ? { kind: 'unit', i: l[0], many: l.length > 1 ? l : undefined } : null); if (l.length) setStep((s0) => (s0 === 'missions' || s0 === 'forces' ? s0 : 'forces')); };
  // A click in the order of battle: alone, added (Ctrl) or a range in the file's order (Shift).
  const pick = (i, e) => {
    const cur = manyOf(sel);
    if (e && (e.ctrlKey || e.metaKey)) { selectMany(cur.includes(i) ? cur.filter((k) => k !== i) : [...cur, i]); return; }
    if (e && e.shiftKey && cur.length) { const a = Math.min(cur[0], i), b = Math.max(cur[0], i); selectMany([cur[0], ...Array.from({ length: b - a + 1 }, (_, k) => a + k)]); return; }
    select('unit', i);
  };
  const select = (kind, i) => { setSel(kind == null ? null : { kind, i }); if (kind === 'unit' || kind === 'formation' || kind === 'base') setStep((s) => (s === 'missions' || s === 'forces' ? s : 'forces')); if (kind === 'mission') setStep('missions'); };
  // A new air base where it is dropped, named after the nearest town or airfield (place index).
  const addBase = (lat, lon) => {
    const at = (near) => { let idx = -1; change((x) => { (x.base ||= []).push(xeNewBase(x, lat, lon, near)); idx = x.base.length - 1; }); setTimeout(() => setSel({ kind: 'base', i: idx }), 0); };
    invoke('map_nearest', { lat, lon, maxKm: 10 }).then((n) => at(n || null)).catch(() => at(null));
  };
  const pnat = (k) => xePnat(k, () => tick((n) => n + 1));
  const addUnit = (item, lat, lon, delay) => {
    if (item.nations && item.nations.length) XE_PNAT.set(item.platform, item.nations);
    let idx = -1;
    change((x) => { (x.unit ||= []).push(xeNewUnit(x, item, lat, lon, placeSide, pnat, delay)); idx = x.unit.length - 1; });
    setTimeout(() => setSel({ kind: 'unit', i: idx }), 0);
  };
  // Right click on the map (P, 14/12/2026): the actions of what is under the pointer (edactions.js).
  const openContext = async (what, i, ll, cx, cy) => {
    const cur = d;
    const ops = {
      change, select,
      selectLast: (kind, k) => setTimeout(() => select(kind, k), 0),
      centre: (lat, lon) => { if (EDMAP.map && lat != null) EDMAP.map.flyTo({ center: [lon, lat], duration: 500 }); },
      ask: (title, value) => window.prompt(title, value),
      copy: (u) => { XE_CLIP.unit = u; setMsg(`Copied: ${u.name} (right-click the map to paste)`); },
      clip: XE_CLIP.unit, tpl, side: placeSide,
      timeline: () => { const el = document.querySelector('.xe-timeline'); if (el && el.scrollIntoView) el.scrollIntoView({ block: 'nearest' }); },
      addBaseAt: (lat, lon) => addBase(lat, lon),
      addPlatformAt: (lat, lon) => {
        ref.current.pendingAt = { lat, lon };
        setStep('forces'); setLeft('cat'); setPlacing(null);
        setMsg('Choose a platform in the catalogue: « Place » puts it at the point you clicked.');
        setTimeout(() => { const q = document.querySelector('.cat-q'); if (q) q.focus(); }, 50);
      },
    };
    let items;
    if (what === 'unit') {
      const u = cur.unit[i];
      if (u && xeDomain(u) === 'aircraft') ops.published = await invoke('editor_loadouts', { platform: u.platform }).catch(() => []);
      items = xeUnitActions(cur, i, ops);
    } else if (what === 'formation') items = xeFormationActions(cur, i, ops);
    else if (what === 'base') items = xeBaseActions(cur, i, ops);
    else if (what === 'mission') items = xeMissionActions(cur, i, ops);
    else items = xeMapActions(cur, ll.lat, ll.lng, ops);
    if (items.length) xeMenuOpen(cx, cy, items);
  };
  ref.current = {
    ...ref.current,
    placing,
    series,
    select,
    many: () => manyOf(sel),
    lasso: (hits, add) => selectMany(add ? [...manyOf(sel), ...hits] : hits),
    placeLine: (a, b) => {
      const it = placing;
      if (!it || it.base) return;
      const pts = xeSeriesPoints({ lat: a.lat, lon: a.lng }, { lat: b.lat, lon: b.lng }, seriesN);
      if (item0Air(it)) {
        // Aircraft go to the nearest air base: a series of them is one line of that many.
        let idx = -1;
        change((x) => { const u = xeNewUnit(x, it, a.lat, a.lng, placeSide, pnat, 0); u.count = pts.length; (x.unit ||= []).push(u); idx = x.unit.length - 1; });
        setTimeout(() => select('unit', idx), 0);
        return;
      }
      const first = (d.unit || []).length;
      change((x) => { for (const p0 of pts) (x.unit ||= []).push(xeNewUnit(x, it, p0.lat, p0.lon, placeSide, pnat, 0)); });
      setTimeout(() => selectMany(pts.map((_, k) => first + k)), 0);
      setMsg(`${pts.length} × ${it.name} laid along the line`);
    },
    move: (i, lat, lon, kind, g) => (kind === 'unit' && g && (g.ctrl || g.group.length > 1) ? (() => {
      // Ctrl+drag copies the unit (or the selection); a selection moves as a whole.
      if (g.ctrl) {
        const first = (d.unit || []).length;
        change((x) => { xeDuplicateBy(x, g.group, g.dlat, g.dlon); });
        setTimeout(() => selectMany(g.group.map((_, k) => first + k)), 0);
        return;
      }
      change((x) => edShift(g.group.map((k) => x.unit[k]).filter(Boolean), g.dlat, g.dlon));
    })() : change((x) => {
      const la = Math.round(lat * 1e4) / 1e4, lo = Math.round(lon * 1e4) / 1e4;
      // A base carries its aircraft along (they start there).
      if (kind === 'base') { const b = x.base[i]; for (const u of x.unit || []) if (u.base === b.name) { u.lat = la; u.lon = lo; } b.lat = la; b.lon = lo; return; }
      edMoveTo(x, [kind === 'formation' ? `f:${i}` : i], la, lo);
    })),
    drop: (e, ll) => {
      const item = edCatDropped(e);
      if (item && item.base) { addBase(ll.lat, ll.lng); return; }
      if (item) { addUnit(item, ll.lat, ll.lng, 0); return; }
      const ui = e.dataTransfer.getData(XE_UNIT_MIME);
      if (ui !== '') {
        const i = Number(ui);
        // A unit dropped on a mission zone joins the mission; elsewhere it moves there.
        const z = EDMAP.map.queryRenderedFeatures(EDMAP.map.project(ll), { layers: ['xe-zone'] });
        if (z.length && step === 'missions') {
          const mi = z[0].properties.i;
          change((x) => { const m = x.mission[mi]; const labels = edLabelsOf(x.unit[i]); m.units = [...new Set([...(m.units || []), ...labels])]; });
          setSel({ kind: 'mission', i: mi });
        } else change((x) => edMoveTo(x, [i], ll.lat, ll.lng));
      }
    },
    place: (ll) => { const it = placing; if (!it) return; if (it.base) addBase(ll.lat, ll.lng); else addUnit(it, ll.lat, ll.lng, 0); if (!series) setPlacing(null); },
    context: (what, i, ll, cx, cy) => openContext(what, i, ll, cx, cy),
  };

  const sideData = () => ({ ...side, step, view: EDMAP.map ? { center: EDMAP.map.getCenter().toArray(), zoom: EDMAP.map.getZoom() } : side.view });
  const saved = (r) => { setPath(r.id); setDoc((x) => ({ ...x, id: r.id, file: r.file })); setDirty(false); setLive(r.check); setMsg(`Saved: ${r.id}`); try { localStorage.removeItem(XE_AUTOSAVE); } catch { /* none */ } return r; };
  const saveAs = () => invoke('editor_save_as', { data: d, file: doc.file, current: path, side: sideData() }).then((r) => (r ? saved(r) : null));
  const save = () => (path ? invoke('editor_save_path', { data: d, path, side: sideData() }).then(saved) : saveAs()).catch((e) => { setMsg(`Error: ${e}`); return null; });
  const openPath = (p) => invoke('editor_open_path', { path: p }).then((r) => { fresh(r.doc, p, r.side || {}); if (r.side && r.side.step) setStep(r.side.step); setMsg(`Opened: ${p}`); }).catch((e) => setMsg(`Error: ${e}`));
  const guard = () => !dirty || window.confirm('Discard the unsaved changes?');
  const openFile = () => guard() && invoke('editor_open_file', { current: path }).then((r) => { if (r) { fresh(r.doc, r.doc.id, r.side || {}); if (r.side && r.side.step) setStep(r.side.step); } }).catch((e) => setMsg(`Error: ${e}`));
  const newBlank = () => guard() && invoke('editor_new').then((x) => fresh(x, null, {})).catch((e) => setMsg(`Error: ${e}`));
  const play = async () => {
    if (state === 'err' && !window.confirm('The checks find errors: STORM may refuse the scenario. Play anyway?')) return;
    const r = await save();
    const p = (r && r.id) || path;
    if (!p) return;
    invoke('editor_play', { path: p }).then(() => { setPlaying(p); setMsg('STORM is running on this scenario; the editor comes back when it closes.'); }).catch((e) => setMsg(`Error: ${e}`));
  };
  const goIssue = (it) => {
    const m = /^(unit|mission|formation):(\d+)$/.exec((it && it.key) || '');
    if (m) select(m[1], Number(m[2]));
  };
  const loadoutTpl = { ...tpl, save: (x) => invoke('loadout_templates_save', { template: x }).then((r) => { setTpl(r); setMsg(`Template « ${x.name} » saved in ${r.path}`); }).catch((e) => setMsg(`Error: ${e}`)) };

  // Keyboard: undo, redo, save, delete the selected unit.
  useEffect(() => {
    const k = (e) => {
      const typing = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target && e.target.tagName) || '');
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); save(); return; }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') { e.preventDefault(); MAPSEARCH.focus(); return; }
      if (typing) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') { e.preventDefault(); if (e.shiftKey) redo(); else undo(); }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y') { e.preventDefault(); redo(); }
      if (e.key === 'Delete' && sel && sel.kind === 'unit') { change((x) => edDelete(x, manyOf(sel))); setSel(null); }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a' && step === 'forces') { e.preventDefault(); selectMany((d.unit || []).map((_, k) => k)); }
      if (e.key === 'Delete' && sel && sel.kind === 'formation') { change((x) => edDeleteOthers(x, [`f:${sel.i}`])); setSel(null); }
      if (e.key === 'Delete' && sel && sel.kind === 'base') { change((x) => xeDeleteBase(x, sel.i)); setSel(null); }
      if (e.key === 'Escape') { setPlacing(null); setSel(null); ref.current.pendingAt = null; }
    };
    window.addEventListener('keydown', k);
    return () => window.removeEventListener('keydown', k);
  });

  const tlOver = (e) => { const ty = [...e.dataTransfer.types]; if (ty.includes(EDCAT_MIME) || ty.includes(XE_UNIT_MIME)) e.preventDefault(); };
  if (!doc) return html`<div class="xe-loading">STORM Editor · ${status.error || 'loading…'}</div>`;
  const countries = xeCountries(d, pnat);
  const th = ED_THEATRES.find((x) => x.k === side.theatre) || null;
  const start = (d.scenario.start || '').slice(0, 16);
  const wx = d.weather || {};
  const aiSides = (d.ai || []).map((a) => a.side);
  const pill = { ok: ['ok', 'Checks pass'], warn: ['warn', `${issues.length + ((live && live.warnings) || []).length} to review`], err: ['err', live && !live.ok ? 'Engine refuses' : `${issues.filter((x) => x.sev === 'err').length} errors`] }[state];
  const leftBody = step === 'frame' ? html`<${FramePanel} d=${d} change=${change} side=${side} setSide=${(s) => { setSide(s); setDirty(true); }} wizard=${() => setWizard(true)} />`
    : step === 'missions' ? html`<${MissionsPanel} d=${d} sel=${sel} select=${select} />`
    : step === 'events' ? html`<${EventsPanel} d=${d} change=${change} />`
    : html`<div class="xe-tabs"><button class=${left === 'cat' ? 'on' : ''} onClick=${() => setLeft('cat')}>Catalogue</button><button class=${left === 'oob' ? 'on' : ''} onClick=${() => setLeft('oob')}>Order of battle</button></div>
      ${left === 'cat' ? html`<${BaseCatalogue} placing=${placing} onPlace=${(it) => setPlacing(placing && placing.base ? null : it)} />
        <${EdCatalogue} onPlace=${(it) => { const at = ref.current.pendingAt; if (at) { ref.current.pendingAt = null; addUnit(it, at.lat, at.lon, 0); setMsg(''); return; } setPlacing(placing && placing.platform === it.platform && placing.name === it.name ? null : it); }} placeSide=${placeSide} setPlaceSide=${setPlaceSide}
        series=${series} setSeries=${setSeries} placing=${placing} drag=${true} shortcuts=${countries} sides=${true} />
        <p class="xe-hint">Drag a platform onto the map, or « Place » then click the map.</p>` : html`<${OobPanel} d=${d} sel=${sel} select=${select} change=${change} pick=${pick} />`}`;
  const insp = sel && sel.kind === 'unit' && sel.many && sel.many.length > 1 ? html`<${ManyInspector} d=${d} idx=${sel.many} change=${change} tpl=${loadoutTpl} select=${select} remove=${() => { change((x) => edDelete(x, sel.many)); setSel(null); }} />`
    : sel && sel.kind === 'unit' && d.unit && d.unit[sel.i] ? html`<${UnitInspector} key=${`u${sel.i}`} d=${d} i=${sel.i} change=${change} tpl=${loadoutTpl} remove=${() => { change((x) => edDelete(x, [sel.i])); setSel(null); }} />`
    : sel && sel.kind === 'formation' && d.formation && d.formation[sel.i] ? html`<${FormationInspector} key=${`f${sel.i}`} d=${d} i=${sel.i} change=${change} remove=${() => { change((x) => edDeleteOthers(x, [`f:${sel.i}`])); setSel(null); }} />`
    : sel && sel.kind === 'mission' && d.mission && d.mission[sel.i] ? html`<${MissionInspector} d=${d} i=${sel.i} change=${change} />`
    : sel && sel.kind === 'base' && d.base && d.base[sel.i] ? html`<${BaseInspector} key=${`b${sel.i}`} d=${d} i=${sel.i} change=${change} remove=${() => { change((x) => xeDeleteBase(x, sel.i)); setSel(null); }} />`
    : html`<div class="xe-insp">
      <div class="lbl">Scenario</div>
      <div class="xe-title ro">${d.scenario.name}</div>
      <div class="kv"><span>Units</span><span>${(d.unit || []).reduce((a, u) => a + (u.count || 1), 0)}${live && live.ok ? ` (${live.units} in the engine)` : ''}</span></div>
      <div class="kv"><span>Missions</span><span>${(d.mission || []).length}</span></div>
      <div class="kv"><span>Objectives</span><span>${(d.objective || []).length}</span></div>
      <div class="kv"><span>Base</span><span>${status.ready ? `${status.platforms} platforms` : status.error || 'loading…'}</span></div>
      <div class="lbl">Checks</div>
      ${live && !live.ok ? html`<div class="xe-issue err">${tm(live.message)}</div>` : null}
      ${((live && live.warnings) || []).map((w) => html`<div class="xe-issue warn">${tm(w)}</div>`)}
      ${issues.map((it) => html`<button class=${`xe-issue ${it.sev}`} onClick=${() => goIssue(it)}>${it.msg}</button>`)}
      ${state === 'ok' ? html`<div class="xe-note">Nothing to report.</div>` : null}
      <p class="xe-hint">Click a unit on the map to edit it in place; drag it to move it.</p>
    </div>`;
  return html`<div id="editor" class="xe">
    <header class="xe-top">
      <div class="xe-brand">STORM <span>EDITOR</span></div>
      <div class="xe-file" title=${path || ''}>${doc.file}<span class=${dirty ? 'dirty' : 'clean'}>${dirty ? ' · unsaved' : path ? ' · saved' : ''}</span></div>
      <nav class="xe-steps">${XE_STEPS.map(([k, l], n) => html`<button class=${step === k ? 'on' : ''} onClick=${() => setStep(k)}>${n + 1} · ${l}</button>`)}</nav>
      <div class="xe-fill"></div>
      <button class="btn" onClick=${newBlank}>New</button>
      <button class="btn" onClick=${openFile}>Open…</button>
      <button class="btn" onClick=${save} title="Ctrl+S">Save</button>
      <button class="btn" onClick=${() => saveAs().catch((e) => setMsg(`Error: ${e}`))}>Save as…</button>
      <button class="btn" disabled=${!EDHIST.past.length} onClick=${undo} title="Ctrl+Z">↶ Undo</button>
      <button class="btn" disabled=${!EDHIST.future.length} onClick=${redo} title="Ctrl+Y">↷ Redo</button>
      <button class=${`btn pill ${pill[0]}`} onClick=${() => { setSel(null); goIssue(issues[0]); }}><i></i>${pill[1]}</button>
      <button class="btn play" disabled=${!!playing || !status.ready} onClick=${play}>▶ Play in STORM</button>
    </header>
    <div class="xe-frame">
      <span class="lbl">Theatre</span>
      <select value=${side.theatre || ''} onChange=${(e) => { const t0 = ED_THEATRES.find((x) => x.k === e.target.value); setSide({ ...side, theatre: e.target.value }); setDirty(true); if (t0 && EDMAP.map) EDMAP.map.flyTo({ center: [t0.lon, t0.lat], zoom: t0.zoom }); }}>
        <option value="">—</option>${ED_THEATRES.map((x) => html`<option value=${x.k}>${t(`wiz.th_${x.k}`)}</option>`)}</select>
      <span class="lbl">Start (UTC)</span>
      <input type="datetime-local" value=${start} onChange=${(e) => e.target.value && change((x) => { x.scenario.start = `${e.target.value}:00Z`; })} />
      <span class="lbl">Weather</span>
      <span class="xe-wx">${wx.wind_kt != null ? `${wx.wind_from ?? '—'}° ${wx.wind_kt} kt · ${wx.temperature_c ?? '—'} °C · ${Math.round((wx.cloud_cover ?? 0) * 100)} % cloud · ${wx.visibility_km ?? '—'} km` : 'default'}</span>
      <button class="chip" disabled=${!th} title=${th ? '' : 'Choose the theatre first'} onClick=${() => change((x) => { x.weather = { ...(x.weather || {}), ...edTheatreWeather(th, start.slice(0, 10)) }; })}>Season preset</button>
      <span class="lbl">Sides</span>
      <span class="side-blue">Blue ${aiSides.includes('blue') ? '(AI)' : '(player)'}</span><span class="xe-dim">against</span><span class="side-red">Red ${aiSides.includes('red') ? '(AI)' : '(scripted)'}</span>
    </div>
    ${restore ? html`<div class="xe-banner">Unsaved work from ${restore.at.slice(0, 16).replace('T', ' ')} (${esc(restore.doc.file)}).
      <button class="btn" onClick=${() => { fresh(restore.doc, restore.path, restore.side); setDirty(true); setRestore(null); }}>Restore</button>
      <button class="btn" onClick=${() => { setRestore(null); try { localStorage.removeItem(XE_AUTOSAVE); } catch { /* none */ } }}>Discard</button></div>` : null}
    <div class="xe-body">
      <aside class="xe-left">${leftBody}</aside>
      <main class="xe-centre">
        <div class="xe-map" ref=${mapEl}></div>
        ${placing ? html`<div class="xe-hintbar">Click the map to place ${placing.name}${series ? html` · or drag a line to lay <input class="xe-n" type="number" min="2" max="50" value=${seriesN} onChange=${(e) => setSeriesN(Math.max(2, Math.min(50, Number(e.target.value) || 4)))} /> in a row` : ''} · Esc to stop</div>` : null}
        ${msg ? html`<div class="xe-msg" onClick=${() => setMsg('')}>${msg}</div>` : null}
        ${wizard ? html`<div class="xe-modal"><div class="xe-dialog">
          <${EdWizard} models=${[]} onCancel=${() => setWizard(false)} onModel=${() => {}} onDone=${(r) => { if (guard()) { fresh({ id: '', file: 'new-scenario.toml', data: r.data }, null, {}); if (EDMAP.map) EDMAP.map.flyTo({ center: [r.view.lon, r.view.lat], zoom: r.view.zoom }); } setWizard(false); }} />
        </div></div>` : null}
      </main>
      <aside class="xe-right">${insp}</aside>
    </div>
    <section class="xe-timeline" onDragEnter=${tlOver} onDragOver=${tlOver}
      onDrop=${(e) => {
        const r = e.currentTarget.querySelector('svg');
        if (!r) return;
        const b = r.getBoundingClientRect();
        const min = xeTimelineMinute(d, (e.clientX - b.left) / b.width);
        const item = edCatDropped(e);
        if (item && item.base) return;
        if (item) { const c = EDMAP.map.getCenter(); addUnit(item, c.lat, c.lng, min); setMsg(`${item.name}: reinforcement at T+${min} min (placed at the map centre)`); return; }
        const ui = e.dataTransfer.getData(XE_UNIT_MIME);
        if (ui !== '') change((x) => { const u = x.unit[Number(ui)]; if (min > 0) u.delay_min = min; else delete u.delay_min; });
      }}>
      <div class="xe-tl-h"><span class="lbl">Timeline</span><span class="xe-hint">Drag markers to change times · drop a platform or a unit here for a reinforcement</span></div>
      <${EdTimeline} d=${d} change=${change} go=${(tab, key) => goIssue({ key })} />
    </section>
  </div>`;
}

render(html`<${App} />`, document.getElementById('root'));
