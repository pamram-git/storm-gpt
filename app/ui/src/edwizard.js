// STORM — start and time of the scenario editor (lot ED4, 01/12/2026): the assistant that builds
// a new scenario in four steps (theatre, sides, forces, objectives and end), the scenario models
// (built-in scenarios and the player's own as starting points) and the timeline of the scenario
// (delays, missions, endurance objectives, weather steps, end), whose markers are dragged. Kept
// apart from panels.js so that a future dedicated scenario builder (decision of P, 01/12/2026)
// can reuse it. Needs html, useState, useEffect, t, fmtNum from the page and edoob.js.

/** Theatres offered by the assistant: centre (degrees), zoom of the map, visibility (km). */
const ED_THEATRES = [
  { k: 'baltic', lat: 55.5, lon: 19.5, zoom: 6, vis: 20 },
  { k: 'suwalki', lat: 54.2, lon: 22.8, zoom: 7.5, vis: 25 },
  { k: 'finland', lat: 59.8, lon: 26.0, zoom: 7, vis: 18 },
  { k: 'blacksea', lat: 44.6, lon: 33.5, zoom: 6.5, vis: 25 },
  { k: 'northsea', lat: 56.5, lon: 3.5, zoom: 6, vis: 15 },
  { k: 'giuk', lat: 63.5, lon: -14.0, zoom: 5, vis: 12 },
  { k: 'barents', lat: 70.5, lon: 33.0, zoom: 5.5, vis: 15 },
  { k: 'medeast', lat: 35.0, lon: 27.5, zoom: 6, vis: 30 },
];

/** Registry 15.10: climatological normals of each theatre, month by month (January first), for
 *  the weather of a new scenario at its start date: mean temperature `t` (°C), mean wind speed
 *  at 10 m `w` (kt), prevailing direction the wind blows from `d` (degrees, to the nearest
 *  cardinal point; 225 and 315 where two directions share the month) and cloud cover `c` (0–1).
 *  The sea state follows from the wind in the engine (`naval::sea_state`); the visibility stays the
 *  theatre's indicative value.
 *  Source: Weather Spark, "Average Weather … Year Round" pages (consulted 09/12/2026), period
 *  1980–2016: temperatures from the stations (mean of the average daily high and low), wind and
 *  clouds from NASA's MERRA-2 reanalysis. Places: Klaipėda (baltic; stations Palanga, Khrabrovo),
 *  Suwałki (suwalki; Kaunas, Khrabrovo), Helsinki (finland; Helsinki-Malmi, Tallinn), Sevastopol
 *  (blacksea; Simferopol), Helgoland (northsea; Cuxhaven-Nordholz, Westerland/Sylt…), Höfn
 *  (giuk; Akurnes — the wind there is northerly all year, off the land, a coastal effect),
 *  Vardø (barents; Vardø-Svartnes), Karpathos (medeast; Karpathos airport). Conversions: °F to
 *  °C, mph to kt; cloud cover = 0.25 + 0.6 × the share of time the sky is overcast or mostly
 *  cloudy (the page's figure), taking about 0.85 cover for those hours and 0.25 for the others
 *  (approximation H). */
const ED_CLIMATE = {
  baltic: { t: [-1.7, -1.7, 1.1, 5.8, 11.1, 14.2, 17.2, 16.9, 13.1, 8.3, 3.6, 0.3], w: [14, 13, 11, 10, 9, 9, 9, 9, 11, 12, 13, 13], d: [270, 270, 270, 270, 270, 270, 270, 270, 270, 270, 180, 270], c: [0.66, 0.64, 0.62, 0.59, 0.54, 0.52, 0.5, 0.52, 0.54, 0.59, 0.65, 0.66] },
  suwalki: { t: [-4.2, -3.3, 0.8, 6.9, 12.5, 15.3, 17.5, 16.4, 11.9, 6.7, 1.4, -2.5], w: [9, 9, 8, 7, 7, 7, 6, 6, 7, 8, 8, 9], d: [270, 270, 270, 270, 0, 270, 270, 270, 270, 270, 180, 270], c: [0.7, 0.68, 0.63, 0.59, 0.56, 0.54, 0.52, 0.53, 0.56, 0.63, 0.7, 0.71] },
  finland: { t: [-4.4, -5.0, -1.7, 3.9, 9.4, 13.9, 16.9, 15.3, 10.8, 5.8, 1.1, -2.2], w: [9, 8, 8, 7, 6, 6, 6, 7, 8, 9, 10, 10], d: [270, 180, 180, 270, 270, 270, 270, 270, 270, 270, 180, 270], c: [0.69, 0.68, 0.65, 0.61, 0.54, 0.53, 0.51, 0.53, 0.56, 0.62, 0.67, 0.68] },
  blacksea: { t: [1.7, 1.9, 5.3, 10.6, 15.8, 20.0, 22.8, 22.2, 17.8, 12.8, 7.2, 3.3], w: [11, 11, 10, 9, 7, 8, 8, 8, 9, 10, 11, 11], d: [0, 0, 0, 90, 90, 0, 0, 0, 0, 90, 90, 0], c: [0.62, 0.6, 0.59, 0.54, 0.48, 0.41, 0.32, 0.33, 0.42, 0.51, 0.58, 0.62] },
  northsea: { t: [3.6, 3.1, 4.7, 7.5, 11.4, 14.2, 16.7, 16.9, 14.7, 11.4, 7.5, 5.0], w: [17, 16, 14, 12, 11, 12, 12, 12, 14, 16, 16, 17], d: [270, 270, 270, 270, 270, 270, 270, 270, 270, 270, 180, 270], c: [0.66, 0.65, 0.63, 0.57, 0.55, 0.54, 0.53, 0.54, 0.57, 0.61, 0.65, 0.66] },
  giuk: { t: [0.8, 1.1, 1.7, 3.6, 6.7, 8.9, 10.6, 10.6, 8.1, 5.0, 2.5, 1.1], w: [17, 17, 16, 14, 12, 10, 9, 10, 13, 14, 15, 16], d: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], c: [0.66, 0.66, 0.65, 0.62, 0.6, 0.6, 0.61, 0.62, 0.63, 0.64, 0.65, 0.66] },
  barents: { t: [-4.7, -5.0, -3.9, -1.1, 2.8, 6.7, 9.7, 9.4, 6.7, 2.5, -1.4, -3.3], w: [16, 16, 15, 13, 11, 10, 9, 9, 11, 14, 15, 15], d: [180, 180, 180, 225, 90, 90, 90, 180, 180, 270, 270, 270], c: [0.75, 0.74, 0.72, 0.69, 0.65, 0.63, 0.63, 0.64, 0.65, 0.71, 0.72, 0.74] },
  medeast: { t: [13.1, 13.1, 14.2, 16.7, 20.0, 23.6, 25.6, 25.8, 24.2, 21.1, 17.5, 14.4], w: [13, 14, 13, 11, 10, 12, 14, 14, 12, 11, 12, 13], d: [0, 0, 0, 270, 270, 270, 270, 270, 315, 0, 0, 0], c: [0.45, 0.44, 0.42, 0.42, 0.38, 0.29, 0.25, 0.26, 0.29, 0.39, 0.45, 0.46] },
};

/** Weather default of a theatre for the month of `date` ("YYYY-MM-DD"; January without a date). */
function edTheatreWeather(th, date) {
  const m = Math.min(11, Math.max(0, (Number(String(date || '').slice(5, 7)) || 1) - 1));
  const c = ED_CLIMATE[th.k] || ED_CLIMATE.baltic;
  return { wind_from: c.d[m], wind_kt: c.w[m], cloud_cover: c.c[m], visibility_km: th.vis, temperature_c: c.t[m] };
}

/** Weather presets of the editors (lot P15.3b, P 30/11/2026; shared with STORM Editor since lot P18.4): values proposed by kind, then
 *  touched up. Conditions are those of the first step; later steps stay in the file. */
const WX_FRONT_PRESETS = {
  cold: { drift_to: 75, drift_kt: 20, edge_km: 40, showers: 0.6, c: { precip: 'rain', precip_mm_h: 5, wind_from: 250, wind_kt: 25, cloud_cover: 1, cloud_base_m: 500, cloud_top_m: 7000, visibility_km: 4 } },
  warm: { drift_to: 60, drift_kt: 15, edge_km: 60, showers: 0.2, c: { precip: 'rain', precip_mm_h: 2, wind_from: 200, wind_kt: 18, cloud_cover: 1, cloud_base_m: 300, cloud_top_m: 5000, visibility_km: 5 } },
  occluded: { drift_to: 70, drift_kt: 15, edge_km: 50, showers: 0.4, c: { precip: 'rain', precip_mm_h: 3, wind_from: 230, wind_kt: 22, cloud_cover: 1, cloud_base_m: 400, cloud_top_m: 6000, visibility_km: 4 } },
  stationary: { drift_to: null, drift_kt: null, edge_km: 50, showers: 0.3, c: { precip: 'rain', precip_mm_h: 1.5, wind_from: 220, wind_kt: 12, cloud_cover: 0.875, cloud_base_m: 600, cloud_top_m: 4500, visibility_km: 6 } },
};
const WX_ZONE_PRESETS = {
  showers: { edge_km: 30, showers: 0.8, c: { precip: 'rain', precip_mm_h: 4, cloud_cover: 0.75, cloud_base_m: 800, cloud_top_m: 8000, visibility_km: 6, wind_kt: 18 } },
  snow: { edge_km: 40, showers: 0.4, c: { precip: 'snow', precip_mm_h: 2, cloud_cover: 1, cloud_base_m: 400, cloud_top_m: 5000, visibility_km: 2, temperature_c: -2 } },
  fog: { edge_km: 20, showers: 0, c: { precip: 'none', precip_mm_h: 0, cloud_cover: 1, cloud_base_m: 100, cloud_top_m: 400, visibility_km: 0.4, wind_kt: 3 } },
  overcast: { edge_km: 40, showers: 0, c: { precip: 'none', precip_mm_h: 0, cloud_cover: 1, cloud_base_m: 600, cloud_top_m: 3000, visibility_km: 12 } },
};
function applyWxPreset(z, p) {
  for (const k of ['drift_to', 'drift_kt', 'edge_km', 'showers']) if (k in p) z[k] = p[k];
  const rest = (z.step || []).slice(1);
  z.step = [{ at_min: 0, ...p.c }, ...rest];
}

/** Objectives the assistant proposes, around the centre of the theatre. */
const ED_OBJ_PRESETS = ['hold_blue', 'take_red', 'deny_air', 'destroy_sea', 'endure_blue'];

/** The scenario the assistant builds from its answers (`w`). */
function edWizardBuild(w) {
  const th = ED_THEATRES.find((x) => x.k === w.theatre) || ED_THEATRES[0];
  const data = {
    scenario: { name: w.name || t('ed.new'), description: w.description || '', start: `${w.date}T${w.time}:00Z`, seed: w.seed },
    weather: edTheatreWeather(th, w.date),
  };
  const ai = [];
  for (const [side, who] of [['blue', w.blue], ['red', w.red]]) {
    if (who === 'ai') ai.push({ side, doctrine: side === 'red' ? 'russie' : 'otan', profile: w.profile, difficulty: w.difficulty, intel: [] });
  }
  if (ai.length) data.ai = ai;
  // Forces: the chosen group templates, blue to the west of the centre and red to the east.
  const unit = [];
  for (const g of w.groups) {
    const tpl = edTemplates().find((x) => x.name === g.name);
    if (!tpl) continue;
    const dlon = g.side === 'red' ? 0.9 : -0.9;
    const tmp = { unit };
    edUnpack(tmp, tpl.units, th.lat, th.lon + dlon, g.side);
  }
  if (unit.length) data.unit = unit;
  const zone = { lat: th.lat, lon: th.lon, radius_km: 30 };
  const objective = [];
  const ob = (side, name, kind, extra) => objective.push({ side, name, kind, zone: kind === 'durer' ? null : { ...zone }, domains: [], platforms: [], units: [], value: 1, phase: 1, ...extra });
  for (const k of w.objectives) {
    if (k === 'hold_blue') ob('blue', t('wiz.obj_hold_blue'), 'tenir');
    if (k === 'take_red') ob('red', t('wiz.obj_take_red'), 'prendre');
    if (k === 'deny_air') ob('blue', t('wiz.obj_deny_air'), 'interdire', { domains: ['air'] });
    if (k === 'destroy_sea') ob('blue', t('wiz.obj_destroy_sea'), 'detruire');
    if (k === 'endure_blue') ob('blue', t('wiz.obj_endure'), 'durer', { until_min: w.hours * 60 });
  }
  if (objective.length) data.objective = objective;
  const end = { hours: w.hours };
  if (w.endObjectives && objective.length) end.objectives = 'any';
  data.end = end;
  return { data, view: { lat: th.lat, lon: th.lon, zoom: th.zoom } };
}

/** The assistant: four steps, then `onDone({ data, view })`; `onModel(id)` opens a model. */
function EdWizard({ onDone, onCancel, onModel, models }) {
  const today = new Date(Date.now() + 365 * 86400e3).toISOString().slice(0, 10);
  const [step, setStep] = useState(0);
  const [w, setW] = useState({
    name: '', description: '', theatre: 'baltic', date: today, time: '06:00', seed: 1 + Math.floor(Math.random() * 9999),
    blue: 'player', red: 'ai', profile: 'prudent', difficulty: 'veteran', groups: [], objectives: ['hold_blue', 'take_red'], hours: 12, endObjectives: true,
  });
  const set = (k, v) => setW({ ...w, [k]: v });
  const tpls = edTemplates();
  const steps = ['wiz.s_theatre', 'wiz.s_sides', 'wiz.s_forces', 'wiz.s_goals'];
  const field = (label, input) => html`<label class="f"><span>${t(label)}</span>${input}</label>`;
  const select = (k, opts) => html`<select value=${w[k]} onChange=${(e) => set(k, e.target.value)}>${opts.map(([v, l]) => html`<option value=${v}>${l}</option>`)}</select>`;
  let body;
  if (step === 0) {
    body = html`<div class="grid">
      ${field('ed.name', html`<input value=${w.name} placeholder=${t('wiz.name_hint')} onInput=${(e) => set('name', e.target.value)} />`)}
      ${field('wiz.theatre', select('theatre', ED_THEATRES.map((x) => [x.k, t(`wiz.th_${x.k}`)])))}
      ${field('ed.date', html`<input type="date" value=${w.date} onChange=${(e) => set('date', e.target.value)} />`)}
      ${field('ed.time_utc', html`<input type="time" step="60" value=${w.time} onChange=${(e) => set('time', e.target.value)} />`)}
      <label class="f wide"><span>${t('ed.description')}</span><textarea rows="2" value=${w.description} onInput=${(e) => set('description', e.target.value)}></textarea></label>
    </div>
    <p class="note">${t('wiz.theatre_note')}</p>
    ${models && models.length ? html`<div class="lab sect">${t('wiz.models')}</div>
      <div class="wiz-models">${models.map((m) => html`<button class="wiz-model" onClick=${() => onModel(m.id)}><b>${m.name}</b><small>${m.detail}</small></button>`)}</div>
      <p class="note">${t('wiz.models_note')}</p>` : null}`;
  } else if (step === 1) {
    const who = (k) => select(k, [['player', t(k === 'blue' ? 'ed.player' : 'ed.scripted')], ['ai', t('ed.ai')]]);
    body = html`<div class="grid">
      ${field('side.blue', who('blue'))}
      ${field('side.red', who('red'))}
      ${field('ed.profile', select('profile', [['prudent', t('ed.prof_prudent')], ['agressif', t('ed.prof_agressif')], ['methodique', t('ed.prof_methodique')], ['opportuniste', t('ed.prof_opportuniste')]]))}
      ${field('ed.difficulty', select('difficulty', [['recrue', t('ed.diff_recrue')], ['veteran', t('ed.diff_veteran')], ['expert', t('ed.diff_expert')]]))}
    </div><p class="note">${t('wiz.sides_note')}</p>`;
  } else if (step === 2) {
    const has = (name) => w.groups.find((g) => g.name === name);
    const toggle = (name, side) => set('groups', has(name) && (!side || has(name).side === side) ? w.groups.filter((g) => g.name !== name) : [...w.groups.filter((g) => g.name !== name), { name, side: side || 'blue' }]);
    body = html`${tpls.length ? html`<div class="wiz-tpls">${tpls.map((x) => html`<div class="ed-tpl"><b>${x.name}</b><small>${t('ed.units_n', x.units.length)}</small>
        <span class="seg"><button class=${has(x.name) && has(x.name).side === 'blue' ? 'on' : ''} onClick=${() => toggle(x.name, 'blue')}>${t('side.blue')}</button><button class=${has(x.name) && has(x.name).side === 'red' ? 'on' : ''} onClick=${() => toggle(x.name, 'red')}>${t('side.red')}</button></span></div>`)}</div>`
      : html`<p class="note">${t('wiz.no_tpl')}</p>`}
      <p class="note">${t('wiz.forces_note')}</p>`;
  } else {
    const ck = (k) => html`<label class="ck wide"><input type="checkbox" checked=${w.objectives.includes(k)} onChange=${(e) => set('objectives', e.target.checked ? [...w.objectives, k] : w.objectives.filter((x) => x !== k))} />${t(`wiz.obj_${k}`)}</label>`;
    body = html`<div class="grid">${ED_OBJ_PRESETS.map(ck)}</div>
      <div class="grid">
        ${field('wiz.hours', html`<input type="number" min="1" max="240" value=${w.hours} onChange=${(e) => set('hours', Math.max(1, Number(e.target.value) || 12))} />`)}
        <label class="ck"><input type="checkbox" checked=${w.endObjectives} onChange=${(e) => set('endObjectives', e.target.checked)} />${t('wiz.end_objectives')}</label>
      </div><p class="note">${t('wiz.goals_note')}</p>`;
  }
  return html`<div class="wiz">
    <div class="wiz-steps">${steps.map((s, k) => html`<button class=${k === step ? 'on' : k < step ? 'done' : ''} onClick=${() => setStep(k)}><i>${k + 1}</i>${t(s)}</button>`)}</div>
    <div class="wiz-body">${body}</div>
    <div class="tools"><button onClick=${onCancel}>${t('wiz.cancel')}</button>
      ${step > 0 ? html`<button onClick=${() => setStep(step - 1)}>${t('wiz.back')}</button>` : null}
      ${step < 3 ? html`<button class="prim" onClick=${() => setStep(step + 1)}>${t('wiz.next')}</button>` : html`<button class="prim" onClick=${() => onDone(edWizardBuild(w))}>${t('wiz.create')}</button>`}</div>
  </div>`;
}

/** What the timeline shows: rows with a time (minutes from the start) and how to change it. */
function edTimelineRows(d) {
  const rows = [];
  (d.unit || []).forEach((u, i) => { if ((u.delay_min || 0) > 0) rows.push({ g: 'units', key: `unit:${i}`, tab: 'forces', label: u.name, min: u.delay_min, set: (x, v) => { x.unit[i].delay_min = v; } }); });
  (d.formation || []).forEach((f, i) => { if ((f.delay_min || 0) > 0) rows.push({ g: 'units', key: `formation:${i}`, tab: 'forces', label: f.name, min: f.delay_min, set: (x, v) => { x.formation[i].delay_min = v; } }); });
  (d.mission || []).forEach((m, i) => rows.push({ g: 'missions', key: `mission:${i}`, tab: 'missions', label: m.name, min: m.delay_min || 0, set: (x, v) => { if (v > 0) x.mission[i].delay_min = v; else delete x.mission[i].delay_min; } }));
  (d.objective || []).forEach((o, i) => { if (o.kind === 'durer') rows.push({ g: 'objectives', key: `objective:${i}`, tab: 'objectives', label: o.name, min: o.until_min || 0, set: (x, v) => { x.objective[i].until_min = v; } }); });
  const wx = d.weather || {};
  for (const [arr, list] of [['front', wx.front || []], ['zone', wx.zone || []]]) {
    list.forEach((z, i) => (z.step || []).forEach((s, j) => { if (j > 0 || (s.at_min || 0) > 0) rows.push({ g: 'weather', key: `${arr === 'front' ? 'front' : 'wzone'}:${i}`, tab: 'general', label: `${z.name} · ${j + 1}`, min: s.at_min || 0, set: (x, v) => { x.weather[arr][i].step[j].at_min = v; } }); }));
  }
  // Lot P18.5: events triggered at a time ([[event]] with a "time" trigger after the start).
  const t0 = Date.parse((d.scenario && d.scenario.start) || '');
  (d.event || []).forEach((ev, i) => {
    const tr = ev.trigger || {};
    if (tr.type !== 'time' && tr.type !== 'heure') return;
    const min = tr.at ? Math.round((Date.parse(tr.at) - t0) / 60000) : (tr.after_min || 0);
    if (!Number.isFinite(min)) return;
    rows.push({ g: 'events', key: `event:${i}`, tab: 'timeline', label: ev.name, min, set: (x, v) => { const q = x.event[i].trigger; delete q.at; q.after_min = v; } });
  });
  return rows;
}

/** End of the scenario in minutes from the start (null when none is set). */
function edEndMin(d) {
  const e = d.end || {};
  if (e.at) return Math.round((Date.parse(e.at) - Date.parse(d.scenario.start)) / 60000);
  if (e.hours) return e.hours * 60;
  return null;
}

/** The timeline: one line per timed item, markers dragged by steps of 5 minutes. `change(fn)` is
 *  the editor's (one undoable change when the marker is let go); `go(tab, key)` opens an item. */
function EdTimeline({ d, change, go }) {
  const [drag, setDrag] = useState(null);   // { idx, min } while a marker moves ('end' for the end)
  const rows = edTimelineRows(d);
  const endMin = edEndMin(d);
  const units0 = (d.unit || []).filter((u) => !(u.delay_min > 0)).length;
  const last = Math.max(60, endMin || 0, ...rows.map((r) => r.min));
  const span = Math.ceil((last * 1.1) / 60) * 60;
  const W = 600, L = 150, R = 26, RH = 22, H = 30 + (rows.length + 1) * RH + 10;
  const x = (m) => L + (m / span) * (W - L - R);
  const minOf = (px) => Math.max(0, Math.min(span, Math.round(((px - L) / (W - L - R)) * span / 5) * 5));
  const start = Date.parse(d.scenario.start);
  const clock = (m) => new Date(start + m * 60000).toISOString().slice(11, 16);
  const tick = span <= 240 ? 30 : span <= 720 ? 60 : span <= 2880 ? 240 : 720;
  const down = (e, idx) => {
    e.preventDefault();
    const svg = e.currentTarget.ownerSVGElement || e.currentTarget;
    const pt = (ev) => { const r = svg.getBoundingClientRect(); return minOf((ev.clientX - r.left) * W / r.width); };
    let cur = idx === 'end' ? endMin : rows[idx].min;
    const mv = (ev) => { cur = pt(ev); setDrag({ idx, min: cur }); };
    const up = () => {
      window.removeEventListener('mousemove', mv); window.removeEventListener('mouseup', up);
      setDrag(null);
      if (idx === 'end') change((dd) => { dd.end = { ...(dd.end || {}) }; delete dd.end.at; dd.end.hours = Math.max(5, cur) / 60; });
      else change((dd) => rows[idx].set(dd, cur));
    };
    window.addEventListener('mousemove', mv); window.addEventListener('mouseup', up);
  };
  const at = (idx, m) => (drag && drag.idx === idx ? drag.min : m);
  const groupCls = { units: 'u', missions: 'm', objectives: 'o', weather: 'w', events: 'e' };
  return html`<div class="tl">
    <p class="note">${t('tl.note', units0)}</p>
    <svg viewBox=${`0 0 ${W} ${H}`} class="tl-svg">
      ${Array.from({ length: Math.floor(span / tick) + 1 }, (_, k) => k * tick).map((m) => html`<g><line x1=${x(m)} x2=${x(m)} y1="18" y2=${H - 6} class="tl-grid" /><text x=${x(m)} y="12" class="tl-tick">${m < 1440 ? clock(m) : `J+${Math.floor(m / 1440)} ${clock(m)}`}</text></g>`)}
      ${rows.map((r, k) => { const y = 30 + k * RH, m = at(k, r.min); return html`<g class=${`tl-row ${groupCls[r.g]}`}>
        <text x="4" y=${y + 4} class="tl-lab" onClick=${() => go(r.tab, r.key)}>${r.label.length > 22 ? `${r.label.slice(0, 21)}…` : r.label}</text>
        <line x1=${L} x2=${x(m)} y1=${y} y2=${y} class="tl-bar" />
        <circle cx=${x(m)} cy=${y} r="6" class="tl-mk" onMouseDown=${(e) => down(e, k)}><title>${r.label} : T+${fmtNum(m, 0)} min (${clock(m)})</title></circle>
        <text x=${x(m) + 9} y=${y + 4} class="tl-val">T+${m}</text></g>`; })}
      ${endMin != null || drag ? (() => { const m = at('end', endMin || span); return html`<g class="tl-end"><line x1=${x(m)} x2=${x(m)} y1="18" y2=${H - 6} /><rect x=${x(m) - 5} y="16" width="10" height="10" onMouseDown=${(e) => down(e, 'end')}><title>${t('tl.end')}</title></rect><text x=${x(m) - 4} y=${H - 8} text-anchor="end">${t('tl.end')} ${clock(m)}</text></g>`; })() : null}
    </svg>
    ${rows.length ? null : html`<p class="note">${t('tl.empty')}</p>`}
    <p class="note">${t('tl.help')}</p>
  </div>`;
}
