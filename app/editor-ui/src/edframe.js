// STORM Editor — the frame of the scenario (lot P18.4): seasons of the theatre's weather, the
// Sun at the start (day, twilight or night at a point, from the point under the Sun that STORM's
// engine computes), the countries of each side and the neutral ones (geopolitics territories),
// objectives laid on the map (victory conditions) and weather fronts. Plain functions on the
// scenario data, tested under Node. Needs edTheatreWeather, applyWxPreset, WX_FRONT_PRESETS
// (edwizard.js), edUniqueName (edoob.js), xeDest, xeBearing (edmission.js), xeR4, xeSideNo
// (edlogic.js).

/** Seasons of the weather presets: the climate of the theatre in their middle month. */
const XE_SEASONS = [['winter', 'Winter', 1], ['spring', 'Spring', 4], ['summer', 'Summer', 7], ['autumn', 'Autumn', 10]];

/** The theatre's weather for a season (`year` of the start), as the assistant's monthly normals. */
function xeSeasonWeather(th, season, year) {
  const s = XE_SEASONS.find((x) => x[0] === season) || XE_SEASONS[0];
  return edTheatreWeather(th, `${year || 2027}-${String(s[2]).padStart(2, '0')}-15`);
}

/** Season of a start date ("YYYY-MM-DD…"). */
function xeSeasonOf(start) {
  const m = Number(String(start || '').slice(5, 7)) || 1;
  return m === 12 || m <= 2 ? 'winter' : m <= 5 ? 'spring' : m <= 8 ? 'summer' : 'autumn';
}

/** Height of the Sun (degrees) at (lat, lon) when it is overhead at `sub` = [lat, lon]. */
function xeSunAlt(sub, lat, lon) {
  const r = Math.PI / 180;
  return Math.asin(Math.sin(lat * r) * Math.sin(sub[0] * r) + Math.cos(lat * r) * Math.cos(sub[0] * r) * Math.cos((lon - sub[1]) * r)) / r;
}

/** Day, twilight or night for a height of the Sun (the bands of STORM's sky: −0.833°, −6, −12, −18). */
function xeDayPhase(alt) {
  return alt > -0.833 ? 'day' : alt > -6 ? 'civil twilight' : alt > -12 ? 'nautical twilight' : alt > -18 ? 'astronomical twilight' : 'night';
}

/** Countries of each side and the neutral ones. A side's territory is, as the engine takes it,
 *  its default countries (`own` = { blue: Set, red: Set }: the nations of its units in its
 *  alliance, worked out by the loader, `editor_side_countries`), plus `add`, less `remove` of its
 *  `[[geopolitics.side]]`. `extra`: other countries to list (neutral unless placed). Returns
 *  { blue, red, neutral } (sorted lists). */
function xeCountrySides(d, own, extra) {
  const geo = (d.geopolitics && d.geopolitics.side) || [];
  const line = (k) => geo.find((g) => xeSideNo(g.side) === (k === 'red' ? 1 : 0)) || {};
  const out = { blue: new Set(own.blue), red: new Set(own.red) };
  for (const k of ['blue', 'red']) {
    for (const c of line(k).add || []) out[k].add(c);
    for (const c of line(k).remove || []) out[k].delete(c);
  }
  const all = new Set([...own.blue, ...own.red, ...(extra || []), ...geo.flatMap((g) => [...(g.add || []), ...(g.remove || [])])]);
  const neutral = [...all].filter((c) => !out.blue.has(c) && !out.red.has(c));
  return { blue: [...out.blue].sort(), red: [...out.red].sort(), neutral: neutral.sort() };
}

/** Country `c` moved to `target` ('blue', 'red' or 'neutral'): `add` and `remove` of the sides'
 *  geopolitics lines written so that the territories come out so (lines left empty are dropped). */
function xeSetCountrySide(d, c, target, own) {
  const g = (d.geopolitics ||= {});
  const sides = (g.side ||= []);
  const line = (k) => { let l = sides.find((x) => xeSideNo(x.side) === (k === 'red' ? 1 : 0)); if (!l) { l = { side: k }; sides.push(l); } return l; };
  const drop = (arr, v) => (arr || []).filter((x) => x !== v);
  for (const k of ['blue', 'red']) {
    const l = line(k), mine = own[k].has(c);
    l.add = drop(l.add, c); l.remove = drop(l.remove, c);
    if (k === target && !mine) l.add.push(c);
    if (k !== target && mine) l.remove.push(c);
    if (!l.add.length) delete l.add;
    if (!l.remove.length) delete l.remove;
  }
  g.side = sides.filter((l) => Object.keys(l).length > 1);
  if (!g.side.length) delete g.side;
  if (!Object.keys(g).length) delete d.geopolitics;
}

/** Kinds of objective of the file (decision 4 of lot P8), with their names in the editor. */
const XE_OBJ_KINDS = [['tenir', 'Hold'], ['prendre', 'Take'], ['interdire', 'Deny'], ['detruire', 'Destroy'], ['neutraliser', 'Neutralise'], ['proteger', 'Protect'], ['durer', 'Endure']];

/** A new objective of `kind` for `side` around (lat, lon): a zone of 25 km (none to endure). */
function xeNewObjective(d, kind, side, lat, lon, untilMin) {
  const names = new Set((d.objective || []).map((o) => o.name));
  const label = (XE_OBJ_KINDS.find((k) => k[0] === kind) || [kind, kind])[1];
  const o = { side: side === 'red' ? 'red' : 'blue', name: edUniqueName(`${label} (${side === 'red' ? 'red' : 'blue'})`, names), kind, value: 1, phase: 1 };
  if (kind === 'durer') o.until_min = untilMin || 720;
  else o.zone = { lat: xeR4(lat), lon: xeR4(lon), radius_km: 25 };
  if (kind === 'interdire') o.domains = ['air'];
  return o;
}

/** End of the scenario when objectives decide it: `end.objectives` = blue, red, any, both or none. */
function xeSetEndObjectives(d, v) {
  d.end = { ...(d.end || {}) };
  if (!v) delete d.end.objectives; else d.end.objectives = v;
  if (!Object.keys(d.end).length) delete d.end;
}

/** A front of `kind` laid across (lat, lon): 300 km long, across its drift, with the preset of
 *  its kind (as STORM's editor). */
function xeNewFront(d, kind, lat, lon) {
  const p = WX_FRONT_PRESETS[kind] || WX_FRONT_PRESETS.cold;
  const names = new Set(((d.weather || {}).front || []).map((f) => f.name));
  const q = { name: edUniqueName(`${kind[0].toUpperCase()}${kind.slice(1)} front`, names), kind, line: [] };
  applyWxPreset(q, p);
  if (q.drift_to == null) delete q.drift_to;
  if (q.drift_kt == null) delete q.drift_kt;
  const across = ((p.drift_to ?? 90) + 90) % 360;
  q.line = [xeDest(lat, lon, across + 180, 150), [xeR4(lat), xeR4(lon)], xeDest(lat, lon, across, 150)];
  return q;
}

/** Handles of a front: its points ('p<k>') and its middle ('c'). */
function xeFrontHandles(f) {
  const l = f.line || [];
  if (!l.length) return [];
  const c = [l.reduce((a, p) => a + p[0], 0) / l.length, l.reduce((a, p) => a + p[1], 0) / l.length];
  return [...l.map(([a, b], k) => ({ h: `p${k}`, lat: a, lon: b })), { h: 'c', lat: c[0], lon: c[1] }];
}

/** A handle of a front dragged from `from` to `to`. */
function xeDragFront(f, h, from, to) {
  if (h === 'c') { const dla = to.lat - from.lat, dlo = to.lon - from.lon; f.line = f.line.map(([a, b]) => [xeR4(a + dla), xeR4(b + dlo)]); }
  else if (/^p\d+$/.test(h)) { const k = Number(h.slice(1)); if (f.line[k]) f.line[k] = [xeR4(to.lat), xeR4(to.lon)]; }
  return f;
}

if (typeof module !== 'undefined') module.exports = { XE_SEASONS, xeSeasonWeather, xeSeasonOf, xeSunAlt, xeDayPhase, xeCountrySides, xeSetCountrySide, XE_OBJ_KINDS, xeNewObjective, xeSetEndObjectives, xeNewFront, xeFrontHandles, xeDragFront };
