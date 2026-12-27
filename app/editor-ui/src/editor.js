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
/** Countries of the base with their platform counts (Frame step), asked once. */
const XE_NATIONS = { list: null };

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
          <div class="xe-st-h"><b>${g || 'Active stores'}</b><small>${cap != null ? `${n} / ${cap}` : n}</small></div>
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

/** Resupply of a base by air (P, 15/12/2026): departure and arrival bases, what each rotation
 *  carries (out of the departure base's stock), rotations, start, and the transport aircraft. */
function ResupplyInspector({ d, i, change, select }) {
  const m = d.mission[i];
  if (!m) return null;
  const bases = (d.base || []).map((b) => b.name);
  const src = (d.base || []).find((b) => b.name === m.from);
  const short = (k) => String(k).replace('dbs:munition:', '');
  const loadOf = (k) => ((m.load || []).find((x) => x.weapon === k) || {}).count || 0;
  const setLoad = (k, v) => change((x) => { const l = (x.mission[i].load ||= []).filter((y) => y.weapon !== k); if (v > 0) l.push({ weapon: k, count: v }); x.mission[i].load = l; });
  const total = (m.load || []).reduce((s0, x) => s0 + (x.count || 0), 0);
  const busy = new Set((d.mission || []).flatMap((x) => x.units || []));
  const free = (d.unit || []).map((u, k) => [u, k]).filter(([u]) => xeSideNo(u.side) === xeSideNo(m.side) && xeDomain(u) === 'aircraft' && !edLabelsOf(u).some((l) => busy.has(l)));
  return html`<div class="xe-insp">
    <div class="lbl">Resupply by air</div>
    <input class="xe-title" value=${m.name} onChange=${(e) => { const v = e.target.value.trim(); if (v) change((x) => xeRenameMission(x, i, v)); }} />
    <${Chips} value=${xeSideNo(m.side) === 1 ? 'red' : 'blue'} options=${[['blue', 'Blue'], ['red', 'Red']]} onPick=${(v) => change((x) => { x.mission[i].side = v; })} />
    <div class="xe-grid">
      <${Field} label="From"><select value=${m.from || ''} onChange=${(e) => change((x) => { x.mission[i].from = e.target.value; x.mission[i].load = []; })}><option value="">—</option>${bases.map((n) => html`<option value=${n}>${n}</option>`)}</select><//>
      <${Field} label="To"><select value=${m.to || ''} onChange=${(e) => change((x) => { x.mission[i].to = e.target.value; })}><option value="">—</option>${bases.filter((n) => n !== m.from).map((n) => html`<option value=${n}>${n}</option>`)}</select><//>
      <${Field} label="Starts (min)"><input type="number" min="0" step="5" value=${m.delay_min || 0} onChange=${(e) => change((x) => { const v = num(e.target.value); if (v > 0) x.mission[i].delay_min = v; else delete x.mission[i].delay_min; })} /><//>
    </div>
    <label class="ck"><input type="checkbox" checked=${!!m.repeat} onChange=${(e) => change((x) => { x.mission[i].repeat = e.target.checked; })} />Rotations until the end (else one trip)</label>
    <div class="lbl">Load per rotation · ${total} rounds</div>
    ${src && (src.stock || []).length ? src.stock.map((st) => html`<div class="xe-stock"><span title=${st.weapon}>${short(st.weapon)} <small class="xe-hint">≤ ${st.count}</small></span>
        <input type="number" min="0" max=${st.count} step="1" value=${loadOf(st.weapon)} onChange=${(e) => setLoad(st.weapon, Math.max(0, Math.min(st.count, Math.round(num(e.target.value) || 0))))} /></div>`)
      : html`<p class="xe-hint">${m.from ? `The base ${m.from} has no munition stock: give it one (select it on the map), the cargo comes out of it.` : 'Choose the departure base.'}</p>`}
    <div class="lbl">Transport aircraft</div>
    ${(m.units || []).map((u) => html`<div class="kv"><span>${u}</span><button class="mini" onClick=${() => change((x) => { x.mission[i].units = x.mission[i].units.filter((y) => y !== u); })}>✕</button></div>`)}
    ${free.length ? html`<select value="" onChange=${(e) => { const k = Number(e.target.value); if (e.target.value !== '') change((x) => { xeGiveResupply(x, k, i); }); }}>
        <option value="">Add an aircraft…</option>${free.map(([u, k]) => html`<option value=${k}>${u.name}</option>`)}</select>` : null}
    <p class="xe-hint">Drop a transport (A400M, C-130…) on the dashed line, from the catalogue or the map: it is based at the departure base, loads there what is listed above (within its payload), flies to the other base and unloads into its stock.</p>
    <button class="btn danger" onClick=${() => { change((x) => { x.mission.splice(i, 1); }); select(null, null); }}>Remove mission</button>
  </div>`;
}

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

// ---- Inspector: a mission (lot P18.3) ----------------------------------------------------------

/** Kind, side, altitude band, aircraft on station, time window and what the mission takes (the
 *  engine's and the AI's rules, worked out on the editor's side: `editor_mission_need`); the units
 *  assigned, its escorts and tankers. Every change is one undo step. */
function MissionInspector({ d, i, change, side, setSide, select }) {
  const m = d.mission[i];
  const [need, setNeed] = useState(null);
  const wantedKey = m && `${xeSideNo(m.side)}:${m.name}`;
  const wanted = m ? (m.on_station ?? (side.station || {})[wantedKey] ?? (XE_MISSION_TOOLS.find((x) => x.kind === m.kind) || { station: 1 }).station) : 1;
  useEffect(() => {
    if (!m) return undefined;
    const h = setTimeout(() => invoke('editor_mission_need', { data: d, name: m.name, side: xeSideNo(m.side), wanted }).then(setNeed).catch((e) => setNeed({ message: String(e) })), 400);
    return () => clearTimeout(h);
  }, [d, i, wanted]);
  if (!m) return null;
  const set = (k, v) => change((x) => { if (v === undefined || v === '') delete x.mission[i][k]; else x.mission[i][k] = v; });
  const standing = XE_STANDING.has(m.kind), air = XE_AIR_KINDS.has(m.kind), shape = xeShapeOf(m);
  const tr = xeTrackInfo(m);
  const fr = xeMissionFriends(d, i);
  // Registry 37.2: written to the scenario (`on_station`); the editor's old note is dropped.
  const setWanted = (n) => {
    change((x) => { x.mission[i].on_station = Math.max(1, Math.min(12, n)); });
    if ((side.station || {})[wantedKey] != null) { const st = { ...side.station }; delete st[wantedKey]; setSide({ ...side, station: st }); }
  };
  const kinds = XE_KIND_CHIPS.filter(([k]) => shape !== 'track' || XE_STANDING.has(k));
  const n = need || {};
  const kg = (v) => `${Math.round((v || 0) / 100) / 10} t`;
  // What the aircraft lack: the AI's need, else the plain shortfall of one sortie (below the AI's
  // threshold the need is none, but « no refuelling needed » would contradict the figures).
  const short = Math.max(n.lack_kg || 0, (n.burn_kg || 0) - (n.tanks_kg || 0));
  const needText = !need ? 'Working out…' : !n.found ? (n.message || 'Not loaded') : html`
    ${standing ? html`<div><b>${n.need_aircraft}</b> aircraft for <b>${n.wanted}</b> on station${n.continuous ? ' with relief (half of them on station, the engine\'s rule)' : ' (no relief: they all fly, then all go home)'}</div>` : null}
    <div>${n.aircraft} assigned${standing ? ` · ${n.on_station} on station at a time` : ''}${standing && n.aircraft < n.need_aircraft ? html` · <b class="bad">${n.need_aircraft - n.aircraft} more</b>` : ''}</div>
    ${standing && n.aircraft > 0 && n.on_station < n.wanted ? html`<div class="bad">Only ${n.on_station} of the ${n.wanted} wanted on station: assign ${n.need_aircraft - n.aircraft} more aircraft, or lower the number.</div>` : null}
    ${n.burn_kg > 0 ? html`<div>Fuel per sortie ${kg(n.burn_kg)} of ${kg(n.tanks_kg)} in the tanks${short > 0 ? html` · <b class="bad">lacks ${kg(short)}</b>` : ' · no refuelling needed'}</div>` : html`<div class="xe-hint">${n.message}</div>`}
    ${short > 0 ? html`<div>Tankers: ${n.tanker_capacity_kg > 0 ? html`<b>${n.tankers_station}</b> on station, <b>${n.tankers_total}</b> in all (${kg(n.tanker_capacity_kg)} each)` : html`<b class="bad">none in the scenario</b>, drop one on the zone`}${fr.tankers.length ? ` · ${fr.tankers.map((k) => d.mission[k].name).join(', ')}` : ''}${!n.refuel ? html` · <b class="bad">refuelling off</b>` : ''}</div>` : null}`;
  return html`<div class="xe-insp">
    <div class="lbl">Mission</div>
    <input class="xe-title" value=${m.name} onChange=${(e) => { const v = e.target.value.trim(); if (v) change((x) => xeRenameMission(x, i, v)); }} />
    <div class="xe-sub">${m.kind}${tr ? ` · racetrack ${tr.leg} km, axis ${String(tr.axis).padStart(3, '0')}°` : shape === 'poly' ? ' · area' : shape === 'circle' ? ` · circle ${m.zone.radius_km} km` : ''}</div>
    <${Chips} value=${xeSideNo(m.side) === 1 ? 'red' : 'blue'} options=${[['blue', 'Blue'], ['red', 'Red']]} onPick=${(v) => set('side', v)} />
    <div class="lbl">Kind</div>
    <div class="xe-chips">${kinds.map(([k, l]) => html`<button class=${`chip ${m.kind === k ? 'on' : ''}`} onClick=${() => change((x) => xeSetKind(x.mission[i], k))}>${l}</button>`)}</div>
    ${air ? html`<label class="lbl" for="xe-alt">Altitude · ${(m.alt ?? 6000).toLocaleString('en')} m</label>
      <input id="xe-alt" class="xe-range" type="range" min=${XE_ALT[0]} max=${XE_ALT[1]} step="100" value=${m.alt ?? 6000} onChange=${(e) => set('alt', Number(e.target.value))} />` : null}
    ${m.kind === 'frappe' ? html`<div class="lbl">Targets</div><div class="xe-chips">${[['surface', 'Ships'], ['terre', 'Land']].map(([k, l]) => html`<button class=${`chip ${(m.domains || []).includes(k) ? 'on' : ''}`} onClick=${() => change((x) => { const s0 = new Set(x.mission[i].domains || []); if (s0.has(k)) s0.delete(k); else s0.add(k); x.mission[i].domains = [...s0]; })}>${l}</button>`)}</div>` : null}
    ${standing ? html`<div class="kv"><span>On station</span><span class="xe-row"><button class="chip" aria-label="Fewer aircraft" onClick=${() => setWanted(wanted - 1)}>−</button><b>${wanted}</b><button class="chip" aria-label="More aircraft" onClick=${() => setWanted(wanted + 1)}>+</button></span></div>
      <label class="ck"><input type="checkbox" checked=${need && need.found ? n.continuous : !!m.continuous} onChange=${(e) => set('continuous', e.target.checked ? true : false)} />Relief (kept on station continuously)</label>` : null}
    ${air ? html`<label class="ck"><input type="checkbox" checked=${m.refuel !== false} onChange=${(e) => change((x) => { if (e.target.checked) delete x.mission[i].refuel; else x.mission[i].refuel = false; })} />Refuelling from tankers</label>` : null}
    <div class="xe-grid">
      <${Field} label="Starts (min)"><input type="number" min="0" step="5" value=${m.delay_min || 0} onChange=${(e) => set('delay_min', Number(e.target.value) > 0 ? Number(e.target.value) : undefined)} /><//>
      ${m.kind === 'frappe' || m.kind === 'suppression' ? html`<${Field} label="Time on target (min)"><input type="number" min="0" step="5" placeholder="when ready" value=${m.tot_min ?? ''} onChange=${(e) => set('tot_min', num(e.target.value))} /><//>` : null}
    </div>
    <div class="xe-note">Window: T+${m.delay_min || 0} min → ${d.end && (d.end.hours || d.end.at) ? 'end of the scenario' : 'open'} (drag it on the timeline)</div>
    <div class="lbl">What it takes</div>
    <div class="xe-need">${needText}</div>
    <div class="lbl">Assigned</div>
    ${(m.units || []).map((u) => html`<div class="kv"><span>${u}</span><button class="mini" onClick=${() => change((x) => { x.mission[i].units = x.mission[i].units.filter((y) => y !== u); })}>✕</button></div>`)}
    ${fr.escorts.map((k) => html`<div class="kv"><span>Escort · <a class="xe-link" onClick=${() => select('mission', k)}>${d.mission[k].name}</a></span><span>${(d.mission[k].units || []).length}</span></div>`)}
    ${fr.tankers.map((k) => html`<div class="kv"><span>Tanker · <a class="xe-link" onClick=${() => select('mission', k)}>${d.mission[k].name}</a></span><span>${(d.mission[k].units || []).length}</span></div>`)}
    <p class="xe-hint">Drop aircraft, ships, a tanker or escorts on the zone (the role is asked). Drag the handles on the map: the centre moves it, the ends of a racetrack turn and stretch it, the corners reshape an area, the top handle turns it.</p>
    <button class="btn danger" onClick=${() => { change((x) => { x.mission.splice(i, 1); }); select(null, null); }}>Remove mission</button>
  </div>`;
}

// ---- Left panel by step ---------------------------------------------------------------------------

/** Registry 37.2: the briefing of each side, in French and in English ([briefing.blue],
 *  [briefing.red]); STORM shows the player's side's in the language of its interface. */
function BriefingEdit({ d, change, side, setSide }) {
  const who = side.briefSide || 'blue', lang = side.briefLang || 'en';
  const text = ((d.briefing || {})[who] || {})[lang] || '';
  const put = (v) => change((x) => {
    x.briefing ||= {};
    x.briefing[who] ||= {};
    if (v.trim()) x.briefing[who][lang] = v; else delete x.briefing[who][lang];
    if (!Object.keys(x.briefing[who]).length) delete x.briefing[who];
    if (!Object.keys(x.briefing).length) delete x.briefing;
  });
  const has = (w, l) => !!(((d.briefing || {})[w] || {})[l] || '').trim();
  return html`<div class="lbl">Briefing</div>
    <div class="xe-row"><${Chips} value=${who} options=${[['blue', `Blue${has('blue', 'en') || has('blue', 'fr') ? ' ✓' : ''}`], ['red', `Red${has('red', 'en') || has('red', 'fr') ? ' ✓' : ''}`]]} onPick=${(v) => setSide({ ...side, briefSide: v })} />
      <${Chips} value=${lang} options=${[['en', `English${has(who, 'en') ? ' ✓' : ''}`], ['fr', `Français${has(who, 'fr') ? ' ✓' : ''}`]]} onPick=${(v) => setSide({ ...side, briefLang: v })} /></div>
    <textarea rows="6" value=${text} placeholder=${`Orders of the ${who} side (${lang === 'fr' ? 'French' : 'English'})`} onChange=${(e) => put(e.target.value)}></textarea>
    <p class="xe-hint">One briefing per side, in English and French. STORM shows the player's side's in the language of its interface, else the other one, else the description.</p>`;
}

/** Lot P18.4: the frame of the scenario — theatre, start and daylight, weather by season then
 *  touched up (fronts laid on the map), sides and the countries of each (allied, neutral,
 *  hostile: dragged from one column to another), briefing, objectives and how they end the
 *  scenario, duration. Every change is one undo step; the theatre and the design notes are the
 *  editor's own data. */
function FramePanel({ d, change, side, setSide, wizard, own, sun, sel, select, centre }) {
  const s = d.scenario || {};
  const set = (k, v) => change((x) => { x.scenario[k] = v; });
  const ai = (sideName) => (d.ai || []).find((a) => xeSideNo(a.side) === xeSideNo(sideName));
  const setAi = (sideName, patch) => change((x) => {
    const cur = (x.ai || []).find((a) => xeSideNo(a.side) === xeSideNo(sideName));
    x.ai = (x.ai || []).filter((a) => a !== cur);
    if (patch) x.ai.push({ ...(cur || { side: sideName, doctrine: sideName === 'red' ? 'russie' : 'otan', profile: 'prudent', difficulty: 'veteran', intel: [] }), ...patch });
    if (!x.ai.length) delete x.ai;
  });
  const end = d.end || {};
  const th = ED_THEATRES.find((x) => x.k === side.theatre) || null;
  const start = String(s.start || '');
  const year = Number(start.slice(0, 4)) || 2027;
  const wx = d.weather || {};
  const setWx = (k, v) => change((x) => { x.weather = { ...(x.weather || {}) }; if (v == null || Number.isNaN(v) || v === '') delete x.weather[k]; else x.weather[k] = v; });
  const minutes = Number(start.slice(11, 13)) * 60 + Number(start.slice(14, 16)) || 0;
  const setTime = (m) => change((x) => { x.scenario.start = `${start.slice(0, 10)}T${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}:00Z`; });
  const here = th || (EDMAP.map ? { lat: EDMAP.map.getCenter().lat, lon: EDMAP.map.getCenter().lng } : { lat: 55.5, lon: 19.5 });
  const alt = sun ? xeSunAlt(sun, here.lat, here.lon) : null;
  const [drag, setDrag] = useState('');
  const extra = [...new Set([...xeCountries(d, (k) => XE_PNAT.get(k) || null), ...(side.countries || [])])];
  const cs = xeCountrySides(d, own || { blue: new Set(), red: new Set() }, extra);
  const geoOn = !!(d.geopolitics && d.geopolitics.enabled !== false && Object.keys(d.geopolitics).length);
  const col = (k, label) => html`<div class=${`xe-col side-${k} ${drag === k ? 'over' : ''}`}
      onDragEnter=${(e) => { if ([...e.dataTransfer.types].includes('application/x-storm-country')) { e.preventDefault(); setDrag(k); } }}
      onDragOver=${(e) => { if ([...e.dataTransfer.types].includes('application/x-storm-country')) { e.preventDefault(); e.dataTransfer.dropEffect = 'move'; } }}
      onDragLeave=${() => setDrag('')}
      onDrop=${(e) => { e.preventDefault(); setDrag(''); const c = e.dataTransfer.getData('application/x-storm-country'); if (c) change((x) => xeSetCountrySide(x, c, k, own || { blue: new Set(), red: new Set() })); }}>
      <b>${label}</b>${cs[k].map((c) => html`<span class="chip drag" draggable="true" title="Drag to another column" onDragStart=${(e) => { e.dataTransfer.setData('application/x-storm-country', c); e.dataTransfer.setData('text/plain', c); e.dataTransfer.effectAllowed = 'move'; }}>${c}</span>`)}</div>`;
  const objs = (d.objective || []).map((o, i) => [o, i]);
  const fronts = ((d.weather || {}).front || []).map((f, i) => [f, i]);
  const at = () => (EDMAP.map ? EDMAP.map.getCenter() : { lat: here.lat, lng: here.lon });
  return html`<div class="xe-pane">
    <button class="btn wide" onClick=${wizard}>New scenario with the assistant…</button>
    <${Field} label="Name"><input value=${s.name || ''} onChange=${(e) => set('name', e.target.value)} /><//>
    <div class="lbl">Theatre</div>
    <div class="xe-theatres">${ED_THEATRES.map((x) => html`<button class=${`chip ${side.theatre === x.k ? 'on' : ''}`} onClick=${() => { setSide({ ...side, theatre: x.k }); centre(x.lat, x.lon, x.zoom); }}>${t(`wiz.th_${x.k}`)}</button>`)}</div>
    <div class="lbl">Start (UTC)</div>
    <div class="xe-row"><input type="date" value=${start.slice(0, 10)} onChange=${(e) => e.target.value && change((x) => { x.scenario.start = `${e.target.value}${start.slice(10) || 'T06:00:00Z'}`; })} />
      <b>${start.slice(11, 16)}</b></div>
    <input class="xe-range" type="range" min="0" max="1425" step="15" value=${minutes} onChange=${(e) => setTime(Number(e.target.value))} aria-label="Start time" />
    <div class="xe-note">${alt == null ? '…' : html`${th ? t(`wiz.th_${th.k}`) : 'Map centre'}: <b>${xeDayPhase(alt)}</b>, Sun ${Math.round(alt)}° · night shaded on the map`}</div>
    <div class="lbl">Weather</div>
    <div class="xe-chips">${XE_SEASONS.map(([k, l]) => html`<button class=${`chip ${xeSeasonOf(start) === k ? 'tpl' : ''}`} disabled=${!th} title=${th ? `Normals of ${t(`wiz.th_${th.k}`)}` : 'Choose the theatre first'} onClick=${() => change((x) => { x.weather = { ...(x.weather || {}), ...xeSeasonWeather(th, k, year) }; })}>${l}</button>`)}</div>
    <div class="xe-grid">
      <${Field} label="Wind from (°)"><input type="number" min="0" max="359" step="10" value=${wx.wind_from ?? ''} placeholder="default" onChange=${(e) => setWx('wind_from', num(e.target.value))} /><//>
      <${Field} label="Wind (kt)"><input type="number" min="0" step="1" value=${wx.wind_kt ?? ''} placeholder="default" onChange=${(e) => setWx('wind_kt', num(e.target.value))} /><//>
      <${Field} label="Temperature (°C)"><input type="number" step="1" value=${wx.temperature_c ?? ''} placeholder="default" onChange=${(e) => setWx('temperature_c', num(e.target.value))} /><//>
      <${Field} label="Visibility (km)"><input type="number" min="0" step="1" value=${wx.visibility_km ?? ''} placeholder="default" onChange=${(e) => setWx('visibility_km', num(e.target.value))} /><//>
      <${Field} label="Cloud (oktas)"><input type="number" min="0" max="8" step="1" value=${wx.cloud_cover != null ? Math.round(wx.cloud_cover * 8) : ''} placeholder="default" onChange=${(e) => { const v = num(e.target.value); setWx('cloud_cover', v == null ? null : Math.min(8, Math.max(0, v)) / 8); }} /><//>
      <${Field} label="Cloud base (m)"><input type="number" min="0" step="100" value=${wx.cloud_base_m ?? ''} placeholder="default" onChange=${(e) => setWx('cloud_base_m', num(e.target.value))} /><//>
      <${Field} label="Precipitation"><select value=${wx.precip || ''} onChange=${(e) => setWx('precip', e.target.value || null)}><option value="">default</option><option value="none">none</option><option value="rain">rain</option><option value="snow">snow</option></select><//>
      <${Field} label="Rate (mm/h)"><input type="number" min="0" step="0.5" value=${wx.precip_mm_h ?? ''} placeholder="default" onChange=${(e) => setWx('precip_mm_h', num(e.target.value))} /><//>
    </div>
    <div class="xe-row"><span class="xe-hint">Fronts:</span>${Object.keys(WX_FRONT_PRESETS).map((k) => html`<button class="chip" onClick=${() => { const c = at(); let i = -1; change((x) => { ((x.weather ||= {}).front ||= []).push(xeNewFront(x, k, c.lat, c.lng)); i = x.weather.front.length - 1; }); setTimeout(() => select('front', i), 0); }}>+ ${k}</button>`)}</div>
    ${fronts.map(([f, i]) => html`<div class=${`xe-oob ${sel && sel.kind === 'front' && sel.i === i ? 'on' : ''}`} onClick=${() => select('front', i)}>
      <b class="g">≈</b><span>${f.name}</span><small>${f.kind}${f.drift_to != null ? ` → ${f.drift_to}° ${f.drift_kt} kt` : ''}</small>
      <button class="mini" title="Remove" onClick=${(e) => { e.stopPropagation(); change((x) => { x.weather.front.splice(i, 1); if (!x.weather.front.length) delete x.weather.front; }); select(null, null); }}>✕</button></div>`)}
    <div class="lbl">Sides</div>
    ${[['blue', 'Blue'], ['red', 'Red']].map(([k, l]) => { const a = ai(k); return html`<div class="xe-row">
      <b class=${`side-${k}`} style="width:40px">${l}</b>
      <${Chips} value=${a ? 'ai' : 'player'} options=${[['player', k === 'blue' ? 'Player' : 'Scripted'], ['ai', 'AI']]} onPick=${(v) => setAi(k, v === 'ai' ? {} : null)} />
      ${a ? html`<select value=${a.profile || 'prudent'} onChange=${(e) => setAi(k, { profile: e.target.value })}>${['prudent', 'agressif', 'methodique', 'opportuniste'].map((p) => html`<option value=${p}>${p}</option>`)}</select>
        <select value=${a.difficulty || 'veteran'} onChange=${(e) => setAi(k, { difficulty: e.target.value })}>${['recrue', 'veteran', 'expert'].map((p) => html`<option value=${p}>${p}</option>`)}</select>` : null}</div>`; })}
    <label class="ck"><input type="checkbox" checked=${geoOn} onChange=${(e) => change((x) => { if (e.target.checked) x.geopolitics = { ...(x.geopolitics || {}), enabled: true }; else if (x.geopolitics) x.geopolitics.enabled = false; })} />Geopolitics in this scenario (territories, escalation; when on in STORM's options)</label>
    <div class="xe-cols">${col('blue', 'Blue · allied')}${col('neutral', 'Neutral')}${col('red', 'Red · hostile')}</div>
    <div class="xe-row"><select value="" onChange=${(e) => { const c = e.target.value; if (c) setSide({ ...side, countries: [...new Set([...(side.countries || []), c])] }); }}>
      <option value="">Add a country…</option>${(XE_NATIONS.list || []).map(([c, n]) => html`<option value=${c}>${c} (${n})</option>`)}</select>
      <small class="xe-hint">A side's countries are its units' by default; drag a country to change it (written as add / remove of the geopolitics).</small></div>
    <div class="lbl">Description</div>
    <textarea rows="3" value=${s.description || ''} onChange=${(e) => set('description', e.target.value)}></textarea>
    <p class="xe-hint">The summary shown in STORM's list of scenarios.</p>
    <${BriefingEdit} d=${d} change=${change} side=${side} setSide=${setSide} />
    <div class="lbl">Objectives and victory</div>
    <div class="xe-chips">${XE_OBJ_KINDS.map(([k, l]) => html`<button class="chip" onClick=${() => { const c = at(); let i = -1; change((x) => { (x.objective ||= []).push(xeNewObjective(x, k, side.objSide || 'blue', c.lat, c.lng, (edEndMin(x) || 720))); i = x.objective.length - 1; }); setTimeout(() => select('objective', i), 0); }}>+ ${l}</button>`)}
      <${Chips} value=${side.objSide || 'blue'} options=${[['blue', 'Blue'], ['red', 'Red']]} onPick=${(v) => setSide({ ...side, objSide: v })} /></div>
    ${objs.map(([o, i]) => html`<div class=${`xe-oob ${sel && sel.kind === 'objective' && sel.i === i ? 'on' : ''}`} onClick=${() => select('objective', i)}>
      <b class=${`g side-${xeSideNo(o.side) === 1 ? 'red' : 'blue'}`}>O</b><span>${o.name}</span><small>${(XE_OBJ_KINDS.find((k) => k[0] === o.kind) || [0, o.kind])[1]} · ${o.value ?? 1} pt · ph. ${o.phase ?? 1}</small>
      <button class="mini" title="Remove" onClick=${(e) => { e.stopPropagation(); change((x) => { x.objective.splice(i, 1); if (!x.objective.length) delete x.objective; }); select(null, null); }}>✕</button></div>`)}
    ${sel && sel.kind === 'objective' && d.objective && d.objective[sel.i] ? (() => { const o = d.objective[sel.i], i = sel.i; const setO = (k, v) => change((x) => { if (v == null || v === '') delete x.objective[i][k]; else x.objective[i][k] = v; }); return html`<div class="xe-st">
      <input class="xe-title" value=${o.name} onChange=${(e) => e.target.value.trim() && setO('name', e.target.value.trim())} />
      <div class="xe-chips">${XE_OBJ_KINDS.map(([k, l]) => html`<button class=${`chip ${o.kind === k ? 'on' : ''}`} onClick=${() => change((x) => { const q = x.objective[i]; q.kind = k; if (k !== 'interdire') delete q.allowed; if (k === 'durer') { delete q.zone; q.until_min = q.until_min || edEndMin(x) || 720; } else { delete q.until_min; if (!q.zone) { const c = at(); q.zone = { lat: xeR4(c.lat), lon: xeR4(c.lng), radius_km: 25 }; } } })}>${l}</button>`)}</div>
      <div class="xe-grid">
        <${Field} label="Side"><select value=${xeSideNo(o.side) === 1 ? 'red' : 'blue'} onChange=${(e) => setO('side', e.target.value)}><option value="blue">Blue</option><option value="red">Red</option></select><//>
        <${Field} label="Value (points)"><input type="number" min="0" step="1" value=${o.value ?? 1} onChange=${(e) => setO('value', Math.max(0, num(e.target.value) ?? 1))} /><//>
        <${Field} label="Phase"><input type="number" min="1" step="1" value=${o.phase ?? 1} onChange=${(e) => setO('phase', Math.max(1, Math.round(num(e.target.value) ?? 1)))} /><//>
        ${o.zone ? html`<${Field} label="Radius (km)"><input type="number" min="1" step="1" value=${o.zone.radius_km || 25} onChange=${(e) => change((x) => { x.objective[i].zone.radius_km = Math.max(1, num(e.target.value) || 25); })} /><//>` : html`<${Field} label="Until (min)"><input type="number" min="5" step="5" value=${o.until_min ?? ''} onChange=${(e) => setO('until_min', num(e.target.value))} /><//>`}
      </div>
      ${o.kind === 'interdire' ? html`<div class="xe-chips">${[['air', 'Air'], ['surface', 'Surface'], ['sous-marin', 'Subsurface'], ['terre', 'Land']].map(([k, l]) => html`<button class=${`chip ${(o.domains || []).includes(k) ? 'on' : ''}`} onClick=${() => change((x) => { const s0 = new Set(x.objective[i].domains || []); if (s0.has(k)) s0.delete(k); else s0.add(k); x.objective[i].domains = [...s0]; })}>${l}</button>`)}</div>
        <div class="xe-grid"><${Field} label="Tolerance (enemy units allowed)"><input type="number" min="0" step="1" value=${o.allowed ?? 0} title="Achieved while at most this many enemy units of the domains are in the zone (0: none)" onChange=${(e) => { const v = Math.max(0, Math.round(num(e.target.value) ?? 0)); setO('allowed', v > 0 ? v : null); }} /><//></div>` : null}
      <span class="xe-hint">Drag the centre or the edge handle of its zone on the map.</span></div>`; })() : null}
    <div class="xe-grid">
      <${Field} label="Duration (h)"><input type="number" min="0" step="1" value=${end.hours ?? ''} placeholder="none" onChange=${(e) => change((x) => { const h = Number(e.target.value); if (h > 0) { x.end = { ...(x.end || {}), hours: h }; delete x.end.at; } else if (x.end) delete x.end.hours; })} /><//>
      <${Field} label="Objectives end it"><select value=${end.objectives || ''} onChange=${(e) => change((x) => xeSetEndObjectives(x, e.target.value))}>
        <option value="">no</option><option value="any">either side's</option><option value="blue">Blue's</option><option value="red">Red's</option><option value="both">both sides'</option></select><//>
      <${Field} label="Score margin"><input type="number" min="0" step="1" value=${end.score_margin ?? ''} placeholder="none" onChange=${(e) => change((x) => { const v = num(e.target.value); x.end = { ...(x.end || {}) }; if (v > 0) x.end.score_margin = v; else delete x.end.score_margin; })} /><//>
      <${Field} label="Seed"><input type="number" value=${s.seed ?? 1} onChange=${(e) => set('seed', Math.max(0, Number(e.target.value) || 0))} /><//>
    </div>
    <div class="lbl">Design notes (kept beside the scenario, not read by STORM)</div>
    <textarea rows="4" value=${side.notes || ''} onChange=${(e) => setSide({ ...side, notes: e.target.value })}></textarea>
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
    const target = { kind: 'unit', j: i };
    return html`<div class=${`xe-oob d${depth} ${many.includes(i) ? 'on' : ''} ${over === key ? 'over' : ''}`} draggable="true"
      onDragStart=${(e) => { e.dataTransfer.setData(XE_UNIT_MIME, String(i)); e.dataTransfer.setData('text/plain', u.name); e.dataTransfer.effectAllowed = 'move'; }}
      ...${dropOn(key, target)}
      onClick=${(e) => pick(i, e)} title=${ship ? 'Drop an aircraft, a vehicle or a team here to embark it; another unit to put it before this one' : 'Drop a team (or a vehicle on an aircraft) here to put it aboard; another unit to put it before this one'}>
      <b class=${`g side-${k}`}>${XE_GLYPH[xeDomain(u)] || '?'}</b><span>${u.name}${u.count > 1 ? ` ×${u.count}` : ''}</span>
      <small>${u.delay_min > 0 ? `+${u.delay_min} min` : u.embarked_in ? `▣ ${u.embarked_in}` : u.lat == null ? (u.base || u.ship || 'no position') : ''}</small></div>`;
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
    <p class="xe-hint">Drag a unit onto a side, an air base, a ship (embark), another unit (order), the map, a mission zone or the timeline. ${xeKeys('Ctrl+click')} or Shift+drag on the map selects several.</p>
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
    <p class="xe-hint">Each change applies to every selected unit at once (one undo). A template goes to the units of its platform only; the home base to the aircraft only. Drag one of them on the map to move them all; ${xeKeys('Ctrl+drag')} copies them.</p>
    <button class="btn danger" onClick=${remove}>Remove ${units.length} units</button>
  </div>`;
}

/** Units to drag onto a mission zone, an event or the timeline (Missions and Events steps):
 *  those `only(unit, labels in missions)` keeps. */
function UnitDragList({ d, only, empty }) {
  const busy = new Set((d.mission || []).flatMap((m) => m.units || []));
  const list = (d.unit || []).map((u, i) => [u, i]).filter(([u]) => only(u, busy));
  if (!list.length) return html`<p class="xe-hint">${empty}</p>`;
  return list.map(([u, i]) => html`<div class="xe-oob" draggable="true" title="Drag onto a mission zone, an event or the timeline"
    onDragStart=${(e) => { e.dataTransfer.setData(XE_UNIT_MIME, String(i)); e.dataTransfer.setData('text/plain', u.name); e.dataTransfer.effectAllowed = 'move'; }}>
    <b class=${`g side-${['blue', 'red', 'neutral'][xeSideNo(u.side)]}`}>${XE_GLYPH[xeDomain(u)] || '?'}</b><span>${u.name}${u.count > 1 ? ` ×${u.count}` : ''}</span><small>${u.delay_min > 0 ? `+${u.delay_min} min` : u.base || u.ship || ''}</small></div>`);
}

/** Lot P18.3: the mission tools (each lays its shape with its defaults at the centre of the map)
 *  and the missions of the scenario by side. */
function MissionsPanel({ d, sel, select, lay, newSide, setNewSide, draw, resupply }) {
  const sides = [['blue', 'Blue', 0], ['red', 'Red', 1]];
  return html`<div class="xe-pane">
    <div class="lbl">New mission</div>
    <${Chips} value=${newSide} options=${[['blue', 'Blue'], ['red', 'Red']]} onPick=${setNewSide} />
    <div class="xe-chips xe-tools">${XE_MISSION_TOOLS.map((t0) => html`<button class="btn" title=${`${t0.kind}: ${t0.shape === 'track' ? `racetrack ${t0.leg} km` : t0.shape === 'box' ? `area ${t0.w} × ${t0.h} km` : `circle ${t0.r} km`}`} onClick=${() => lay(t0)}>+ ${t0.label}</button>`)}
      <button class="btn" title="Resupply of an air base by air: from one base to another, munitions out of the departure base's stock" disabled=${(d.base || []).length < 2} onClick=${resupply}>+ Resupply</button></div>
    ${sides.map(([k, label, n]) => {
      const list = (d.mission || []).map((m, i) => [m, i]).filter(([m]) => xeSideNo(m.side) === n);
      if (!list.length) return null;
      return html`<div class=${`lbl side-${k}`}>${label} · ${list.length} missions</div>
        ${list.map(([m, i]) => html`<div class=${`xe-oob ${sel && sel.kind === 'mission' && sel.i === i ? 'on' : ''}`} onClick=${() => select('mission', i)}>
          <b class=${`g side-${k}`}>M</b><span>${m.name}</span><small>${XE_RESUPPLY.has(m.kind) ? `Resupply ${m.from || '?'} → ${m.to || '?'}` : (XE_KIND_CHIPS.find(([x]) => x === m.kind) || [0, m.kind])[1]} · ${(m.units || []).length}</small></div>`)}`;
    })}
    ${(d.mission || []).length ? null : html`<p class="xe-hint">No mission yet: lay one with the buttons above, or right-click the map.</p>`}
    <div class="lbl">Routes · ${(d.route || []).length}</div>
    <div class="xe-chips xe-tools"><button class="btn" title="Click points on the map; double-click or Enter to finish, Esc to cancel" onClick=${draw}>+ Draw route</button></div>
    ${(d.route || []).map((r, i) => html`<div class=${`xe-oob ${sel && sel.kind === 'route' && sel.i === i ? 'on' : ''}`} onClick=${() => select('route', i)}>
      <b class="g xe-route-g">R</b><span>${r.name}</span><small>${(r.points || []).length} pts · ${Math.round(xeRouteKm(r))} km · ${((n) => `${n} unit${n === 1 ? '' : 's'}`)(xeRouteUsers(d, r.name).length)}</small></div>`)}
    <div class="lbl">Units without a mission</div>
    <${UnitDragList} d=${d} only=${(u, busy) => xeDomain(u) !== 'facility' && !edLabelsOf(u).some((l) => busy.has(l))} empty="Every unit has a mission." />
    <p class="xe-hint">Drop units on a mission's zone (from this list or from the map); drag its handles to shape it.</p>
  </div>`;
}

/** Route drawing (P, 14/12/2026): a route's name, length, points, and the units that follow it
 *  once or patrol it, with their time to go along it (their speed, else the model's top speed). */
function RouteInspector({ d, i, change, select, remove }) {
  const r = d.route[i];
  const [speeds, setSpeeds] = useState({});
  const users = r ? xeRouteUsers(d, r.name) : [];
  const plats = [...new Set(users.map((x) => x.u.platform).filter(Boolean))];
  useEffect(() => {
    let live = true;
    Promise.all(plats.map((p) => invoke('editor_platform_info', { platform: p }).then((x) => [p, x && x.max_speed_ms]).catch(() => [p, null])))
      .then((l) => { if (live) setSpeeds(Object.fromEntries(l)); });
    return () => { live = false; };
  }, [plats.join('|')]);
  if (!r) return null;
  const km = xeRouteKm(r);
  const free = (d.unit || []).map((u, k) => [u, k]).filter(([u]) => u.route !== r.name && u.patrol !== r.name && xeDomain(u) !== 'facility');
  const timeOf = (u) => {
    if (u.speed_kt > 0) return `${xeRouteTime(km, u.speed_kt)} at ${u.speed_kt} kt`;
    const ms = speeds[u.platform];
    return ms > 0 ? `${xeRouteTime(km, ms / 0.514444)} at top speed (${Math.round(ms / 0.514444)} kt)` : '';
  };
  return html`<div class="xe-insp">
    <div class="lbl">Route</div>
    <input class="xe-title" value=${r.name} onChange=${(e) => change((x) => { xeRenameRoute(x, i, e.target.value); })} />
    <div class="xe-sub">${(r.points || []).length} points · ${km.toFixed(1)} km (${(km / 1.852).toFixed(1)} nm)</div>
    <div class="xe-row"><button class="btn" onClick=${() => change((x) => { xeReverseRoute(x.route[i]); })}>Reverse direction</button></div>
    <div class="lbl">Units on this route</div>
    ${users.length ? users.map((x) => html`<div class="xe-stock xe-ruser"><span title=${x.u.platform || ''} onClick=${() => select(x.arr === 'formation' ? 'formation' : 'unit', x.i)}>${x.u.name}<br /><small class="xe-hint">${timeOf(x.u)}</small></span>
      <select value=${x.how} onChange=${(e) => change((y) => { xeSetRoute(y, x.i, r.name, e.target.value, x.arr); })}><option value="route">once</option><option value="patrol">patrol (loop)</option></select>
      <button class="mini" title="Take it off the route" onClick=${() => change((y) => { xeSetRoute(y, x.i, r.name, 'none', x.arr); })}>✕</button></div>`)
      : html`<p class="xe-hint">No unit yet: drop one on the line, or add it below.</p>`}
    ${free.length ? html`<${Field} label="Add a unit"><select value="" onChange=${(e) => { const k = Number(e.target.value); if (e.target.value !== '') change((x) => { xeSetRoute(x, k, r.name, 'route'); }); }}>
      <option value="">choose…</option>${free.map(([u, k]) => html`<option value=${k}>${u.name}${u.route || u.patrol ? ` (now on ${u.route || u.patrol})` : ''}</option>`)}</select><//>` : null}
    <div class="lbl">Points</div>
    ${(r.points || []).map(([a, b], k) => html`<div class="xe-stock xe-rpt"><span>${k + 1} · ${a.toFixed(4)}° ${b.toFixed(4)}°</span>
      <button class="mini" title="Remove this point" disabled=${r.points.length <= 2} onClick=${() => change((x) => { xeRouteDropPoint(x.route[i], k); })}>✕</button></div>`)}
    <p class="xe-hint">On the map: drag a point to move it, drag the ring in the middle of a segment to insert a point, right-click a point to remove it, drag the centre handle to move the whole route. A unit following once stops at the last point; a patrol loops.</p>
    <button class="btn danger" onClick=${remove}>Remove route</button>
  </div>`;
}

/** Lot P18.5: the events of the scenario ([[event]]): one row each (what triggers it and what
 *  it does), a builder for the selected one (trigger, conditions, actions), zone triggers drawn
 *  on the map; units of the order of battle dropped on an event become its reinforcements. The
 *  TOML of the section stays at hand for what the builder does not show. */
function EventsPanel({ d, change, sel, select, at }) {
  const [text, setText] = useState('');
  const [err, setErr] = useState('');
  const [touched, setTouched] = useState(false);
  const [raw, setRaw] = useState(false);
  const [over, setOver] = useState(-1);
  useEffect(() => { if (raw && !touched) invoke('editor_section_toml', { key: 'event', value: d.event ?? null }).then(setText).catch((e) => setErr(String(e))); }, [d.event, raw]);
  const apply = () => invoke('editor_section_parse', { key: 'event', text }).then((v) => { change((x) => { if (v == null) delete x.event; else x.event = v; }); setTouched(false); setErr(''); }).catch((e) => setErr(String(e)));
  const list = (d.event || []).map((ev, i) => [ev, i]);
  const add = (kind) => { const c = at(); let i = -1; change((x) => { (x.event ||= []).push(xeNewEvent(x, kind, c.lat, c.lng)); i = x.event.length - 1; }); setTimeout(() => select('event', i), 0); };
  const cur = sel && sel.kind === 'event' && d.event && d.event[sel.i] ? sel.i : -1;
  return html`<div class="xe-pane">
    <div class="lbl">New event, triggered by</div>
    <div class="xe-chips">${XE_EV_KINDS.map(([k, l]) => html`<button class="chip" onClick=${() => add(k)}>+ ${l}</button>`)}</div>
    ${list.map(([ev, i]) => html`<div class=${`xe-oob ${cur === i ? 'on' : ''} ${over === i ? 'over' : ''}`} onClick=${() => select('event', i)}
      onDragEnter=${(e) => { if ([...e.dataTransfer.types].includes(XE_UNIT_MIME)) { e.preventDefault(); setOver(i); } }}
      onDragOver=${(e) => { if ([...e.dataTransfer.types].includes(XE_UNIT_MIME)) { e.preventDefault(); e.dataTransfer.dropEffect = 'move'; } }}
      onDragLeave=${() => setOver(-1)}
      onDrop=${(e) => { e.preventDefault(); e.stopPropagation(); setOver(-1); const u = Number(e.dataTransfer.getData(XE_UNIT_MIME)); if (!Number.isNaN(u)) change((x) => xeReinforceBy(x, i, u)); }}
      title="Drop a unit here: it comes in when the event fires">
      <b class="g">E</b><span>${ev.name}<br /><small>${xeEventSummary(d, ev)}</small></span>
      <button class="mini" title="Remove" onClick=${(e) => { e.stopPropagation(); change((x) => { x.event.splice(i, 1); if (!x.event.length) delete x.event; }); select(null, null); }}>✕</button></div>`)}
    ${list.length ? null : html`<p class="xe-hint">No event yet.</p>`}
    ${cur >= 0 ? html`<${EventEditor} d=${d} i=${cur} change=${change} />` : null}
    <div class="lbl">Units</div>
    <${UnitDragList} d=${d} only=${(u) => xeDomain(u) !== 'facility'} empty="No unit." />
    <p class="xe-hint">Reinforcements: drop a unit on an event (it comes when the event fires) or on the timeline (it comes at that time). Time events are markers on the timeline; zone triggers are drawn on the map, moved and resized by their handles.</p>
    <label class="ck"><input type="checkbox" checked=${raw} onChange=${(e) => setRaw(e.target.checked)} />Show the TOML of the section</label>
    ${raw ? html`<textarea class="xe-code" rows="14" spellcheck="false" value=${text} onInput=${(e) => { setText(e.target.value); setTouched(true); }}></textarea>
      <div class="xe-row"><button class="btn" disabled=${!touched} onClick=${apply}>Apply</button>${err ? html`<small class="bad">${err}</small>` : null}</div>` : null}
  </div>`;
}

/** The builder of event i: trigger, conditions and actions, each change one undo step. */
function EventEditor({ d, i, change }) {
  const ev = d.event[i];
  const setE = (fn) => change((x) => fn(x.event[i]));
  const lines = [...(d.unit || []).map((u) => u.name), ...(d.formation || []).map((f) => f.name)];
  const labels = [...new Set([...(d.unit || []).flatMap((u) => edLabelsOf(u)), ...(d.formation || []).map((f) => f.name)])];
  const missions = (d.mission || []).map((m) => m.name);
  const checks = (all, cur, key) => html`<div class="xe-chips">${[...new Set([...all, ...(cur || [])])].map((n) => html`<button class=${`chip ${(cur || []).includes(n) ? 'on' : ''}`} onClick=${() => change((x) => xeEventToggle(x, i, key, n))}>${all.includes(n) ? n : `${n} ?`}</button>`)}</div>`;
  const cond = (c, k) => {
    const kind = xeEvKind(c);
    const setC = (fn) => setE((e2) => fn(k < 0 ? e2.trigger : e2.condition[k]));
    const opt = (o, key, v) => { if (v == null || v === '' || Number.isNaN(v)) delete o[key]; else o[key] = v; };
    return html`<div class="xe-st">
      <div class="xe-row"><b>${k < 0 ? 'Trigger' : `Condition ${k + 1}`}</b>${k >= 0 ? html`<button class="mini" onClick=${() => setE((e2) => { e2.condition.splice(k, 1); if (!e2.condition.length) delete e2.condition; })}>✕</button>` : null}</div>
      <div class="xe-chips">${XE_EV_KINDS.map(([x, l]) => html`<button class=${`chip ${kind === x ? 'on' : ''}`} onClick=${() => { const c0 = (c.zone) || (EDMAP.map ? { lat: EDMAP.map.getCenter().lat, lon: EDMAP.map.getCenter().lng } : { lat: 55, lon: 19 }); setC((o) => { for (const key of Object.keys(o)) delete o[key]; Object.assign(o, xeEvCond(x, c0.lat, c0.lon)); }); }}>${l}</button>`)}</div>
      ${kind === 'time' ? html`<${Field} label=${c.at ? `At (UTC): ${c.at}` : 'After (min)'}><input type="number" min="0" step="5" value=${xeEventMinute(d, { trigger: c }) ?? 0} onChange=${(e) => setC((o) => { delete o.at; o.after_min = Math.max(0, num(e.target.value) || 0); })} /><//>` : null}
      ${kind === 'zone_entered' || kind === 'side_losses' ? html`<div class="xe-grid">
        <${Field} label="Side"><select value=${xeSideNo(c.side) === 1 ? 'red' : 'blue'} onChange=${(e) => setC((o) => { o.side = e.target.value; })}><option value="blue">Blue</option><option value="red">Red</option></select><//>
        <${Field} label=${kind === 'zone_entered' ? 'Units inside' : 'Units lost'}><input type="number" min="1" step="1" value=${c.count ?? 1} onChange=${(e) => setC((o) => opt(o, 'count', Math.max(1, Math.round(num(e.target.value) || 1))))} /><//>
        ${kind === 'zone_entered' && c.zone ? html`<${Field} label="Radius (km)"><input type="number" min="1" step="1" value=${c.zone.radius_km || 30} onChange=${(e) => setC((o) => { o.zone.radius_km = Math.max(1, num(e.target.value) || 30); })} /><//>` : null}
      </div>
      <div class="xe-chips">${[['air', 'Air'], ['surface', 'Surface'], ['sous-marin', 'Subsurface'], ['terre', 'Land']].map(([x, l]) => html`<button class=${`chip ${(c.domains || []).includes(x) ? 'on' : ''}`} title="Domains counted (all when none)" onClick=${() => setC((o) => { const s0 = new Set(o.domains || []); if (s0.has(x)) s0.delete(x); else s0.add(x); o.domains = [...s0]; if (!o.domains.length) delete o.domains; })}>${l}</button>`)}</div>` : null}
      ${kind === 'units_lost' ? html`<${Field} label="Lost among them (all when empty)"><input type="number" min="1" step="1" value=${c.count ?? ''} placeholder="all" onChange=${(e) => setC((o) => opt(o, 'count', num(e.target.value) == null ? null : Math.max(1, Math.round(num(e.target.value)))))} /><//>
        <div class="xe-chips">${labels.map((n) => html`<button class=${`chip ${(c.units || []).includes(n) ? 'on' : ''}`} onClick=${() => setC((o) => { const s0 = new Set(o.units || []); if (s0.has(n)) s0.delete(n); else s0.add(n); o.units = [...s0]; })}>${n}</button>`)}</div>` : null}
      ${kind === 'objective' ? html`<div class="xe-grid">
        <${Field} label="Objective"><select value=${c.objective || ''} onChange=${(e) => setC((o) => opt(o, 'objective', e.target.value))}><option value="">—</option>${[...new Set((d.objective || []).map((o) => o.name))].map((n) => html`<option value=${n}>${n}</option>`)}</select><//>
        <${Field} label="When"><select value=${c.outcome || ''} onChange=${(e) => setC((o) => opt(o, 'outcome', e.target.value))}><option value="">decided</option><option value="achieved">achieved</option><option value="failed">failed</option></select><//>
      </div>` : null}
      ${kind === 'zone_entered' && k < 0 ? html`<span class="xe-hint">The zone is drawn on the map: drag its centre or its edge.</span>` : null}
    </div>`;
  };
  const msg = ev.message || {};
  const setMsg = (lang, v) => setE((e2) => { const m = (e2.message ||= {}); if (v) m[lang] = v; else delete m[lang]; if (!m.fr && !m.en) delete e2.message; });
  return html`<div class="xe-evedit">
    <input class="xe-title" value=${ev.name} onChange=${(e) => { const v = e.target.value.trim(); if (v) change((x) => xeRenameEvent(x, i, v)); }} />
    ${cond(ev.trigger || { type: 'time', after_min: 60 }, -1)}
    ${(ev.condition || []).map((c, k) => cond(c, k))}
    <button class="chip" onClick=${() => setE((e2) => { (e2.condition ||= []).push({ type: 'time', after_min: 60 }); })}>+ Condition (all must hold)</button>
    <div class="lbl">Then</div>
    <${Field} label="Message (English)"><input value=${msg.en || ''} onChange=${(e) => setMsg('en', e.target.value.trim())} /><//>
    <${Field} label="Message (French)"><input value=${msg.fr || ''} onChange=${(e) => setMsg('fr', e.target.value.trim())} /><//>
    <div class="xe-hint">Reinforcements (held out of the world until the event)</div>${checks(lines, ev.reinforce, 'reinforce')}
    <div class="xe-hint">Missions started (held waiting until then)</div>${missions.length ? checks(missions, ev.activate, 'activate') : html`<small class="xe-hint">No mission.</small>`}
    <div class="xe-hint">Missions cancelled</div>${missions.length ? checks(missions, ev.cancel, 'cancel') : html`<small class="xe-hint">No mission.</small>`}
    <div class="xe-grid">
      <${Field} label="Rules of engagement of"><select value=${ev.roe ? (xeSideNo(ev.roe.side) === 1 ? 'red' : 'blue') : ''} onChange=${(e) => setE((e2) => { const v = e.target.value; if (v) e2.roe = { side: v, level: (e2.roe && e2.roe.level) || 'libres' }; else delete e2.roe; })}>
        <option value="">no change</option><option value="blue">Blue</option><option value="red">Red</option></select><//>
      ${ev.roe ? html`<${Field} label="Become"><select value=${ev.roe.level} onChange=${(e) => setE((e2) => { e2.roe.level = e.target.value; })}>${XE_ROE.map(([v, l]) => html`<option value=${v}>${l}</option>`)}</select><//>` : null}
      <${Field} label="End of the scenario"><select value=${ev.end ? ({ bleu: 'blue', rouge: 'red', nul: 'draw' })[ev.end] || ev.end : ''} onChange=${(e) => setE((e2) => { if (e.target.value) e2.end = e.target.value; else delete e2.end; })}>
        <option value="">no</option><option value="blue">Blue wins</option><option value="red">Red wins</option><option value="draw">draw</option></select><//>
    </div>
  </div>`;
}

// ---- The window ----------------------------------------------------------------------------------

/** Map legend (P, 14/12/2026): what each line, ring and dot of the map means. The swatches use
 *  the same colours, widths and dash patterns as the map layers of edmap.js. */
const XE_LEGEND = [
  ['Sides', [['dot', '#7fb3ff', 'Blue unit'], ['dot', '#ff8a7f', 'Red unit'], ['dot', '#9fd39a', 'Neutral unit'], ['base', '#d9c27a', 'Air base']]],
  ['Missions', [['dash', '#7fb3ff', 'Mission zone (dashed, side colour)'], ['solid2', '#7fb3ff', 'Racetrack of a CAP, tanker or AEW station'], ['dot2', '#7fb3ff', 'Objective (dotted)'], ['dash', '#c39bff', 'Event trigger zone']]],
  ['Routes', [['solid', '#d9c27a', 'Route or patrol line (its name along it)'], ['draft', '#d9c27a', 'Route being drawn'],
    ['rpoint', '#d9c27a', 'Point of the selected route: drag it, right-click to remove it'], ['rmid', '#d9c27a', 'Ring mid-segment: drag it to insert a point']]],
  ['Weather fronts', [['thick', '#4c9aff', 'Cold front'], ['thick', '#ff6b5e', 'Warm front'], ['thick', '#c39bff', 'Occluded front'], ['thick', '#f2b84b', 'Stationary front']]],
  ['Tools', [['ring', '#7fb3ff', 'Sensor range (solid) · weapon range (dashed)'], ['solid', '#7fb3ff', '10-min trial track'], ['handle', '#ffffff', 'Handle: drag to move or reshape'], ['handle', '#f2b84b', 'Rotation handle'], ['theatre', '#4c9aff', 'Theatre (Frame step)']]],
];
function LegendSwatch({ k, c: c0 }) {
  // On the light map, the darker shades the map uses (P, 15/12/2026).
  const c = EDMAP.look.key === 'jour' ? ({ '#7fb3ff': '#1f5fbf', '#ff8a7f': '#c62828', '#9fd39a': '#2e7d32', '#d9c27a': '#8a6d1a' }[c0] || c0) : c0;
  const line = (w, dash) => html`<svg width="28" height="12" aria-hidden="true"><line x1="1" y1="6" x2="27" y2="6" stroke=${c} stroke-width=${w} stroke-dasharray=${dash || ''} /></svg>`;
  if (k === 'dash') return line(1.5, '4.5 3');
  if (k === 'dot2') return line(1.5, '1.5 3');
  if (k === 'solid') return line(1);
  if (k === 'solid2') return line(1.5);
  if (k === 'thick') return line(3.5);
  if (k === 'ring') return html`<svg width="28" height="12" aria-hidden="true"><circle cx="14" cy="6" r="5" fill="none" stroke=${c} stroke-width="1" /></svg>`;
  if (k === 'base') return html`<svg width="28" height="12" aria-hidden="true"><circle cx="14" cy="6" r="4.5" fill=${EDMAP.look.halo} stroke=${c} stroke-width="2" /></svg>`;
  if (k === 'handle') return html`<svg width="28" height="12" aria-hidden="true"><circle cx="14" cy="6" r="4.5" fill=${c} stroke="#7fb3ff" stroke-width="2" /></svg>`;
  if (k === 'draft') return line(1, '3 2');
  if (k === 'rpoint') return html`<svg width="28" height="12" aria-hidden="true"><circle cx="14" cy="6" r="4.5" fill="#ffffff" stroke=${c} stroke-width="2" /></svg>`;
  if (k === 'rmid') return html`<svg width="28" height="12" aria-hidden="true"><circle cx="14" cy="6" r="3.5" fill=${EDMAP.look.halo} stroke=${c} stroke-width="1.5" /></svg>`;
  if (k === 'theatre') return html`<svg width="28" height="12" aria-hidden="true"><circle cx="14" cy="6" r="5" fill="rgba(76,154,255,0.25)" stroke=${c} stroke-width="2" /></svg>`;
  return html`<svg width="28" height="12" aria-hidden="true"><circle cx="14" cy="6" r="5" fill=${EDMAP.look.halo} stroke=${c} stroke-width="2" /></svg>`;
}
function MapLegend({ open, toggle }) {
  return html`<div class="xe-legend">
    <button class="btn" aria-expanded=${open} onClick=${toggle} title="What the lines, rings and dots of the map mean">${open ? 'Hide legend' : 'Legend'}</button>
    ${open ? html`<div class="xe-legend-box">${XE_LEGEND.map(([title, rows]) => html`<div class="lbl">${title}</div>${rows.map(([k, c, t]) => html`<div class="xe-legend-row"><${LegendSwatch} k=${k} c=${c} /><span>${t}</span></div>`)}`)}</div>` : null}
  </div>`;
}

function App() {
  const [status, setStatus] = useState({ ready: false });
  const [doc, setDoc] = useState(null);             // { id, file, data }
  const [path, setPath] = useState(null);           // file on disk, once saved or opened
  const [side, setSide] = useState({});             // the editor's own data (.editor.json)
  const [dirty, setDirty] = useState(false);
  const [step, setStep] = useState('forces');
  const [left, setLeft] = useState('cat');
  // The map legend (P, 14/12/2026): open until it is closed, and as it was left afterwards.
  const [legend, setLegendState] = useState(() => { try { return localStorage.getItem('storm.editor.legend') !== '0'; } catch { return true; } });
  const setLegend = (v) => { setLegendState(v); try { localStorage.setItem('storm.editor.legend', v ? '1' : '0'); } catch { /* none */ } };
  const [help, setHelp] = useState(false);           // the help window (lot P18.7)
  // Light or dark interface and map (P, 15/12/2026), as it was left.
  const [theme, setThemeState] = useState(() => EDMAP.look.key);
  const setTheme = (k) => {
    setThemeState(k);
    document.body.dataset.theme = k;
    try { localStorage.setItem('storm.editor.theme', k); } catch { /* none */ }
    edMapTheme(k);
  };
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
    edAlertClear(next);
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
      context: (what, i, ll, cx, cy, k) => ref.current.context(what, i, ll, cx, cy, k),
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

  // Lot P18.4: the default countries of the sides (the loader's rule), the Sun at the start.
  useEffect(() => {
    if (!d || !status.ready) return undefined;
    const h = setTimeout(() => invoke('editor_side_countries', { data: { ...d, geopolitics: undefined } }).then((r) => setOwn({ blue: new Set(r[0]), red: new Set(r[1]) })).catch(() => {}), 700);
    return () => clearTimeout(h);
  }, [d && d.unit, status.ready]);
  useEffect(() => { if (d && d.scenario.start) invoke('editor_sun', { start: d.scenario.start }).then(setSun).catch(() => setSun(null)); }, [d && d.scenario.start]);
  useEffect(() => { edMapNight(sun, night); }, [sun, night, !!EDMAP.map]);
  useEffect(() => { if (!XE_NATIONS.list) invoke('editor_nations').then((l) => { XE_NATIONS.list = l; }).catch(() => {}); }, []);
  const issues = d ? edLint(d) : [];
  const state = xeCheckState(issues, live);
  // Range circles of the selected unit (edcheck.js).
  const extra = [...(d && sel && sel.kind === 'unit' ? edRangeFeatures(d, [sel.i], invoke, () => tick((n) => n + 1)) : [])];
  // Lot P18.4: the theatres on the map in the Frame step (a click picks one).
  if (d && step === 'frame') for (const x of ED_THEATRES) extra.push({ type: 'Feature', properties: { k: 'theatre', th: x.k, sel: side.theatre === x.k ? 1 : 0, s: 0, t: t(`wiz.th_${x.k}`) }, geometry: { type: 'Point', coordinates: [x.lon, x.lat] } });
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
  const select = (kind, i) => { setSel(kind == null ? null : { kind, i }); if (kind === 'unit' || kind === 'formation' || kind === 'base') setStep((s) => (s === 'missions' || s === 'forces' ? s : 'forces')); if (kind === 'mission' || kind === 'route') setStep('missions'); };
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
  /** The mission zone under a point (its index), or null. */
  const xeZoneAt = (lat, lon) => { if (!EDMAP.map) return null; const z = EDMAP.map.queryRenderedFeatures(EDMAP.map.project([lon, lat]), { layers: ['xe-zone'] }); return z.length ? z[0].properties.i : null; };
  /** The route under a point (its index), or null. */
  const xeRouteAt = (lat, lon) => { if (!EDMAP.map || !EDMAP.map.getLayer('xe-route-hit')) return null; const z = EDMAP.map.queryRenderedFeatures(EDMAP.map.project([lon, lat]), { layers: ['xe-route-hit'] }); return z.length ? z[0].properties.i : null; };
  // Route drawing (P, 14/12/2026): click by click on the map, from `first` ([lat, lon]) if given.
  const drawRoute = (first) => {
    setStep('missions'); setPlacing(null);
    setMsg('Drawing a route: click to add points · double-click or Enter to finish · Backspace or right-click takes the last point back · Esc cancels.');
    edDrawRoute((pts) => {
      if (!pts) { setMsg('Route drawing cancelled.'); return; }
      let idx = -1;
      change((x) => { (x.route ||= []).push(xeNewRoute(x, pts)); idx = x.route.length - 1; });
      setTimeout(() => select('route', idx), 0);
      setMsg(`Route laid (${pts.length} points): rename it on the right, drop units on it, drag its points and rings to reshape it.`);
    }, first);
  };
  // Lot P18.3: a mission laid by a tool at the centre of the map, selected.
  const lay = (tool) => {
    const c = EDMAP.map ? EDMAP.map.getCenter() : { lat: 55.5, lng: 19.5 };
    let idx = -1;
    change((x) => { (x.mission ||= []).push(xeNewMission(x, tool, c.lat, c.lng, newSide)); idx = x.mission.length - 1; });
    setTimeout(() => select('mission', idx), 0);
    setMsg(`${tool.label} laid with its defaults: drop units on it, drag its handles to shape it.`);
  };
  // Resupply of a base by air (P, 15/12/2026): between the first two bases, selected.
  const resupply = () => {
    let idx = -1;
    change((x) => { (x.mission ||= []).push(xeNewResupply(x, newSide)); idx = x.mission.length - 1; });
    setTimeout(() => select('mission', idx), 0);
    setMsg('Resupply laid: choose its bases and load on the right, then drop a transport aircraft on the dashed line.');
  };
  // Lot P18.3: a unit dropped on a mission zone: the roles it can take there, in a menu.
  const roleMenu = async (ui, mi, cx, cy) => {
    const x0 = ref.current.data || d;
    const u = x0.unit && x0.unit[ui], m = x0.mission && x0.mission[mi];
    if (!u || !m) return;
    const info = await invoke('editor_platform_info', { platform: u.platform }).catch(() => null);
    const roles = xeDropRoles(m, u, !!(info && info.class === 'tanker'));
    const give = (role) => {
      const run = (pt) => { let k = -1; change((x) => { k = xeGiveRole(x, ui, mi, role, pt); }); setTimeout(() => k >= 0 && select('mission', k), 0); };
      if (role !== 'tanker') { run(null); return; }
      invoke('editor_mission_need', { data: ref.current.data || d, name: m.name, side: xeSideNo(m.side), wanted: null }).then((n) => run(n && n.track_point)).catch(() => run(null));
    };
    const label = { assign: `Assign to ${m.name}`, escort: `Escort ${m.name}`, tanker: `Tanker for ${m.name} (racetrack where the AI would put it)` };
    if (!roles.length) { setMsg(`${u.name} cannot take ${m.name} (${m.kind}).`); return; }
    if (roles.length === 1) { give(roles[0]); return; }
    xeMenuOpen(cx, cy, roles.map((r) => ({ label: label[r], run: () => give(r) })));
  };
  // Right click on the map (P, 14/12/2026): the actions of what is under the pointer (edactions.js).
  const openContext = async (what, i, ll, cx, cy, k) => {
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
      drawFrom: (lat, lon) => drawRoute([lat, lon]),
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
    else if (what === 'route') items = xeRouteActions(cur, i, ops);
    else if (what === 'routept') items = xeRoutePointActions(cur, i, k, ops);
    else items = xeMapActions(cur, ll.lat, ll.lng, ops);
    if (items.length) xeMenuOpen(cx, cy, items);
  };
  ref.current = {
    ...ref.current,
    data: d,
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
    move: (i, lat, lon, kind, g) => (kind === 'unit' && step === 'missions' && g && !g.ctrl && g.group.length === 1 && xeRouteAt(lat, lon) != null ? (() => {
      // A unit dragged onto a route (Missions step): follow it once, patrol it, or only move.
      const ri = xeRouteAt(lat, lon), r = EDMAP.map.getContainer().getBoundingClientRect(), p0 = EDMAP.map.project([lon, lat]);
      xeMenuOpen(r.left + p0.x, r.top + p0.y, xeRouteDropItems(d, i, ri, { change }, () => change((x) => edMoveTo(x, [i], xeR4(lat), xeR4(lon)))));
    })() : kind === 'unit' && step === 'missions' && g && !g.ctrl && xeZoneAt(lat, lon) != null ? (() => {
      // Lot P18.3: in the Missions step, a unit dragged onto a mission zone takes a role there.
      const z = xeZoneAt(lat, lon), r = EDMAP.map.getContainer().getBoundingClientRect(), p0 = EDMAP.map.project([lon, lat]);
      roleMenu(i, z, r.left + p0.x, r.top + p0.y);
    })() : kind === 'unit' && g && (g.ctrl || g.group.length > 1) ? (() => {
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
      if (kind === 'base') { const b = x.base[i]; for (const u of x.unit || []) if (u.base === b.name && !u.alert) { u.lat = la; u.lon = lo; } b.lat = la; b.lon = lo; return; }
      edMoveTo(x, [kind === 'formation' ? `f:${i}` : i], la, lo);
    })),
    drop: (e, ll) => {
      const item = edCatDropped(e);
      if (item && item.base) { addBase(ll.lat, ll.lng); return; }
      if (item) {
        // Lot P18.3: a platform dropped on a mission zone is placed (nearest base) and given a role there.
        const z0 = step === 'missions' ? EDMAP.map.queryRenderedFeatures(EDMAP.map.project(ll), { layers: ['xe-zone'] }) : [];
        const sp0 = step === 'missions' ? EDMAP.map.queryRenderedFeatures(EDMAP.map.project(ll), { layers: ['xe-supply-hit'] }) : [];
        const at = (d.unit || []).length;
        addUnit(item, ll.lat, ll.lng, 0);
        if (sp0.length) { const mi = sp0[0].properties.i; setTimeout(() => { change((x) => { xeGiveResupply(x, at, mi); }); select('mission', mi); }, 50); return; }
        if (z0.length) setTimeout(() => roleMenu(at, z0[0].properties.i, e.clientX, e.clientY), 50);
        return;
      }
      const ui = e.dataTransfer.getData(XE_UNIT_MIME);
      if (ui !== '') {
        const i = Number(ui);
        // A unit dropped on a mission zone joins the mission; elsewhere it moves there.
        const z = EDMAP.map.queryRenderedFeatures(EDMAP.map.project(ll), { layers: ['xe-zone'] });
        const rt = EDMAP.map.queryRenderedFeatures(EDMAP.map.project(ll), { layers: ['xe-route-hit'] });
        const sp = EDMAP.map.queryRenderedFeatures(EDMAP.map.project(ll), { layers: ['xe-supply-hit'] });
        if (sp.length) { const mi = sp[0].properties.i; change((x) => { xeGiveResupply(x, i, mi); }); setTimeout(() => select('mission', mi), 0); }
        else if (rt.length) xeMenuOpen(e.clientX, e.clientY, xeRouteDropItems(d, i, rt[0].properties.i, { change }, () => change((x) => edMoveTo(x, [i], ll.lat, ll.lng))));
        else if (z.length && step === 'missions') roleMenu(i, z[0].properties.i, e.clientX, e.clientY);
        else change((x) => edMoveTo(x, [i], ll.lat, ll.lng));
      }
    },
    handle: (o, i, h, from, to) => change((x) => {
      const a = { lat: from.lat, lon: from.lng }, b = { lat: to.lat, lon: to.lng };
      if (o === 'front') xeDragFront(x.weather.front[i], h, a, b);
      else if (o === 'event') xeDragHandle(x.event[i].trigger, h, a, b);
      else if (o === 'route') xeDragRoute(x.route[i], h, a, b);
      else xeDragHandle(x[o === 'objective' ? 'objective' : 'mission'][i], h, a, b);
    }),
    theatre: (k) => { const t0 = ED_THEATRES.find((x) => x.k === k); if (!t0) return; setSide((s0) => ({ ...s0, theatre: k })); setDirty(true); if (EDMAP.map) EDMAP.map.flyTo({ center: [t0.lon, t0.lat], zoom: t0.zoom }); },
    place: (ll) => { const it = placing; if (!it) return; if (it.base) addBase(ll.lat, ll.lng); else addUnit(it, ll.lat, ll.lng, 0); if (!series) setPlacing(null); },
    context: (what, i, ll, cx, cy, k) => openContext(what, i, ll, cx, cy, k),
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
    const m = /^(unit|mission|formation|event|objective):(\d+)$/.exec((it && it.key) || '');
    if (m) { select(m[1], Number(m[2])); if (m[1] === 'event') setStep('events'); if (m[1] === 'objective') setStep('frame'); }
  };
  const loadoutTpl = { ...tpl, save: (x) => invoke('loadout_templates_save', { template: x }).then((r) => { setTpl(r); setMsg(`Template « ${x.name} » saved in ${r.path}`); }).catch((e) => setMsg(`Error: ${e}`)) };

  // Keyboard: undo, redo, save, delete the selected unit.
  useEffect(() => {
    const k = (e) => {
      const typing = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target && e.target.tagName) || '');
      if (e.key === 'F1') { e.preventDefault(); setHelp((h) => !h); return; }
      if (help && e.key === 'Escape') { setHelp(false); return; }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); save(); return; }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') { e.preventDefault(); MAPSEARCH.focus(); return; }
      if (typing) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') { e.preventDefault(); if (e.shiftKey) redo(); else undo(); }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y') { e.preventDefault(); redo(); }
      if (e.key === 'Delete' && sel && sel.kind === 'unit') { change((x) => edDelete(x, manyOf(sel))); setSel(null); }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a' && step === 'forces') { e.preventDefault(); selectMany((d.unit || []).map((_, k) => k)); }
      if (e.key === 'Delete' && sel && sel.kind === 'formation') { change((x) => edDeleteOthers(x, [`f:${sel.i}`])); setSel(null); }
      if (e.key === 'Delete' && sel && sel.kind === 'base') { change((x) => xeDeleteBase(x, sel.i)); setSel(null); }
      if (e.key === 'Delete' && sel && sel.kind === 'route') { change((x) => xeDeleteRoute(x, sel.i)); setSel(null); }
      if (e.key === 'Escape') { setPlacing(null); setSel(null); ref.current.pendingAt = null; }
    };
    window.addEventListener('keydown', k);
    return () => window.removeEventListener('keydown', k);
  });

  const tlOver = (e) => { const ty = [...e.dataTransfer.types]; if (ty.includes(EDCAT_MIME) || ty.includes(XE_UNIT_MIME)) { e.preventDefault(); e.dataTransfer.dropEffect = ty.includes(XE_UNIT_MIME) ? 'move' : 'copy'; } };
  if (!doc) return html`<div class="xe-loading">STORM Editor · ${status.error || 'loading…'}</div>`;
  const countries = xeCountries(d, pnat);
  const th = ED_THEATRES.find((x) => x.k === side.theatre) || null;
  const start = (d.scenario.start || '').slice(0, 16);
  const wx = d.weather || {};
  const aiSides = (d.ai || []).map((a) => a.side);
  const pill = { ok: ['ok', 'Checks pass'], warn: ['warn', `${issues.length + ((live && live.warnings) || []).length} to review`], err: ['err', live && !live.ok ? 'Engine refuses' : `${issues.filter((x) => x.sev === 'err').length} errors`] }[state];
  const leftBody = step === 'frame' ? html`<${FramePanel} d=${d} change=${change} side=${side} setSide=${(s) => { setSide(s); setDirty(true); }} wizard=${() => setWizard(true)}
      own=${own} sun=${sun} sel=${sel} select=${select} centre=${(lat, lon, zoom) => { if (EDMAP.map) EDMAP.map.flyTo({ center: [lon, lat], zoom }); }} />`
    : step === 'missions' ? html`<${MissionsPanel} d=${d} sel=${sel} select=${select} lay=${lay} newSide=${newSide} setNewSide=${setNewSide} draw=${() => drawRoute(null)} resupply=${resupply} />`
    : step === 'events' ? html`<${EventsPanel} d=${d} change=${change} sel=${sel} select=${select} at=${() => (EDMAP.map ? EDMAP.map.getCenter() : { lat: 55.5, lng: 19.5 })} />`
    : html`<div class="xe-tabs"><button class=${left === 'cat' ? 'on' : ''} onClick=${() => setLeft('cat')}>Catalogue</button><button class=${left === 'oob' ? 'on' : ''} onClick=${() => setLeft('oob')}>Order of battle</button></div>
      ${left === 'cat' ? html`<${BaseCatalogue} placing=${placing} onPlace=${(it) => setPlacing(placing && placing.base ? null : it)} />
        <${EdCatalogue} onPlace=${(it) => { const at = ref.current.pendingAt; if (at) { ref.current.pendingAt = null; addUnit(it, at.lat, at.lon, 0); setMsg(''); return; } setPlacing(placing && placing.platform === it.platform && placing.name === it.name ? null : it); }} placeSide=${placeSide} setPlaceSide=${setPlaceSide}
        series=${series} setSeries=${setSeries} placing=${placing} drag=${true} shortcuts=${countries} sides=${true} />
        <p class="xe-hint">Drag a platform onto the map, or « Place » then click the map.</p>` : html`<${OobPanel} d=${d} sel=${sel} select=${select} change=${change} pick=${pick} />`}`;
  const insp = sel && sel.kind === 'unit' && sel.many && sel.many.length > 1 ? html`<${ManyInspector} d=${d} idx=${sel.many} change=${change} tpl=${loadoutTpl} select=${select} remove=${() => { change((x) => edDelete(x, sel.many)); setSel(null); }} />`
    : sel && sel.kind === 'unit' && d.unit && d.unit[sel.i] ? html`<${UnitInspector} key=${`u${sel.i}`} d=${d} i=${sel.i} change=${change} tpl=${loadoutTpl} remove=${() => { change((x) => edDelete(x, [sel.i])); setSel(null); }} />`
    : sel && sel.kind === 'formation' && d.formation && d.formation[sel.i] ? html`<${FormationInspector} key=${`f${sel.i}`} d=${d} i=${sel.i} change=${change} remove=${() => { change((x) => edDeleteOthers(x, [`f:${sel.i}`])); setSel(null); }} />`
    : sel && sel.kind === 'mission' && d.mission && d.mission[sel.i] && XE_RESUPPLY.has(d.mission[sel.i].kind) ? html`<${ResupplyInspector} key=${`r${sel.i}`} d=${d} i=${sel.i} change=${change} select=${select} />`
    : sel && sel.kind === 'mission' && d.mission && d.mission[sel.i] ? html`<${MissionInspector} key=${`m${sel.i}`} d=${d} i=${sel.i} change=${change} side=${side} setSide=${(s0) => { setSide(s0); setDirty(true); }} select=${select} />`
    : sel && sel.kind === 'route' && d.route && d.route[sel.i] ? html`<${RouteInspector} key=${`r${sel.i}`} d=${d} i=${sel.i} change=${change} select=${select} remove=${() => { change((x) => xeDeleteRoute(x, sel.i)); setSel(null); }} />`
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
      <nav class="xe-steps" aria-label="Phases">${XE_STEPS.map(([k, l], n) => { const at = XE_STEPS.findIndex(([k2]) => k2 === step); return html`<button class=${n === at ? 'on' : n < at ? 'done' : ''} aria-current=${n === at ? 'step' : null} title=${`Phase ${n + 1}: ${l}`} onClick=${() => setStep(k)}><span class="ph">${String(n + 1).padStart(2, '0')}</span>${l}</button>`; })}</nav>
      <div class="xe-fill"></div>
      <button class="btn" onClick=${newBlank}>New</button>
      <button class="btn" onClick=${openFile}>Open…</button>
      <button class="btn" onClick=${save} title=${xeKeys('Ctrl+S')}>Save</button>
      <button class="btn" onClick=${() => saveAs().catch((e) => setMsg(`Error: ${e}`))}>Save as…</button>
      <button class="btn" disabled=${!EDHIST.past.length} onClick=${undo} title=${xeKeys('Ctrl+Z')}>↶ Undo</button>
      <button class="btn" disabled=${!EDHIST.future.length} onClick=${redo} title=${xeKeys('Ctrl+Y')}>↷ Redo</button>
      <button class=${`btn pill ${pill[0]}`} onClick=${() => { setSel(null); goIssue(issues[0]); }}><i></i>${pill[1]}</button>
      <button class="btn xe-theme" onClick=${() => setTheme(theme === 'jour' ? 'nuit' : 'jour')} title=${theme === 'jour' ? 'Dark interface and map' : 'Light interface and map'}>${theme === 'jour' ? '☾' : '☀'}</button>
      <button class="btn" onClick=${() => setHelp(true)} title="F1">? Help</button>
      <button class="btn play" disabled=${!!playing || !status.ready} onClick=${play}>▶ Play in STORM</button>
    </header>
    <div class="xe-frame">
      <span class="lbl">Theatre</span>
      <select value=${side.theatre || ''} onChange=${(e) => { const t0 = ED_THEATRES.find((x) => x.k === e.target.value); setSide({ ...side, theatre: e.target.value }); setDirty(true); if (t0 && EDMAP.map) EDMAP.map.flyTo({ center: [t0.lon, t0.lat], zoom: t0.zoom }); }}>
        <option value="">—</option>${ED_THEATRES.map((x) => html`<option value=${x.k}>${t(`wiz.th_${x.k}`)}</option>`)}</select>
      <span class="lbl">Start (UTC)</span>
      <input type="datetime-local" value=${start} onChange=${(e) => e.target.value && change((x) => { x.scenario.start = `${e.target.value}:00Z`; })} />
      <label class="ck" title="Night at the start, shaded on the map"><input type="checkbox" checked=${night} onChange=${(e) => setNight(e.target.checked)} />Night</label>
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
        <${MapLegend} open=${legend} toggle=${() => setLegend(!legend)} />
        ${placing ? html`<div class="xe-hintbar">Click the map to place ${placing.name}${series ? html` · or drag a line to lay <input class="xe-n" type="number" min="2" max="50" value=${seriesN} onChange=${(e) => setSeriesN(Math.max(2, Math.min(50, Number(e.target.value) || 4)))} /> in a row` : ''} · Esc to stop</div>` : null}
        ${help ? html`<${HelpWindow} close=${() => setHelp(false)} />` : null}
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
