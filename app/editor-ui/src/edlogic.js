// STORM Editor — plain functions on the scenario data (lot P18.1, P18.2): defaults of a unit
// dropped from the catalogue (side from its country, nearest air base, unique name), the countries
// of the scenario, the minute under a point of the timeline, the loadout's mass. No page here:
// tested under Node (tests/edlogic.test.mjs). Needs edUniqueName (edoob.js) and edEndMin,
// edTimelineRows (edwizard.js) from the page.

/** Countries usually on the red side when the scenario says nothing else (ISO codes). */
const XE_RED = new Set(['RU', 'BY', 'CN', 'IR', 'KP', 'SY']);

/** Distance between two points (km, spherical earth). */
function xeDistKm(la1, lo1, la2, lo2) {
  const r = Math.PI / 180, dla = (la2 - la1) * r, dlo = (lo2 - lo1) * r;
  const a = Math.sin(dla / 2) ** 2 + Math.cos(la1 * r) * Math.cos(la2 * r) * Math.sin(dlo / 2) ** 2;
  return 2 * 6371 * Math.asin(Math.min(1, Math.sqrt(a)));
}

const xeSideNo = (s) => (s === 'red' || s === 'rouge' ? 1 : s === 'neutral' || s === 'neutre' ? 2 : 0);

/** Countries of each side in the scenario: { blue: Map(code → units), red: … }. `pnat(platform)`
 *  gives a platform's countries (null while unknown); a unit's own `nation` comes first. */
function xeSideCountries(d, pnat) {
  const out = { blue: new Map(), red: new Map() };
  for (const u of d.unit || []) {
    const s = xeSideNo(u.side);
    if (s > 1) continue;
    const list = u.nation ? [u.nation] : (pnat(u.platform) || []).slice(0, 1);
    const m = out[s === 1 ? 'red' : 'blue'];
    for (const c of list) m.set(c, (m.get(c) || 0) + 1);
  }
  return out;
}

/** Side of a platform dropped on the map, from its countries: the side where they already are,
 *  else red for the usual adversaries, else blue. */
function xeSideFor(nations, d, pnat) {
  const by = xeSideCountries(d, pnat);
  let blue = 0, red = 0;
  for (const c of nations || []) { blue += by.blue.get(c) || 0; red += by.red.get(c) || 0; }
  if (blue || red) return red > blue ? 'red' : 'blue';
  return (nations || []).length && (nations || []).every((c) => XE_RED.has(c)) ? 'red' : 'blue';
}

/** The scenario's countries, most units first (catalogue shortcuts). */
function xeCountries(d, pnat) {
  const by = xeSideCountries(d, pnat), all = new Map();
  for (const m of [by.blue, by.red]) for (const [c, n] of m) all.set(c, (all.get(c) || 0) + n);
  return [...all.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([c]) => c);
}

/** The scenario's air base nearest to (lat, lon) within `maxKm` (600 by default), or null. */
function xeNearestBase(d, lat, lon, maxKm = 600) {
  let best = null, bd = maxKm;
  for (const b of d.base || []) {
    const k = xeDistKm(lat, lon, b.lat, b.lon);
    if (k <= bd) { bd = k; best = b; }
  }
  return best;
}

const xeR4 = (x) => Math.round(x * 1e4) / 1e4;

/** A unit for a catalogue item dropped at (lat, lon): unique name, side (given, or from its
 *  countries when `side` is 'auto'), an aircraft based at the nearest air base. Returns the unit. */
function xeNewUnit(d, item, lat, lon, side, pnat, delayMin) {
  const names = new Set((d.unit || []).map((u) => u.name));
  const u = { name: edUniqueName(item.name || 'Unit', names), platform: item.platform, side: side === 'auto' || !side ? xeSideFor(item.nations, d, pnat) : side, count: 1 };
  const air = String(item.platform || '').split(':')[1] === 'aircraft';
  const b = air ? xeNearestBase(d, lat, lon) : null;
  if (b) u.base = b.name;
  // An aircraft at its base starts there; elsewhere (no base near) it starts in the air.
  u.lat = xeR4(b ? b.lat : lat);
  u.lon = xeR4(b ? b.lon : lon);
  if (delayMin > 0) u.delay_min = delayMin;
  return u;
}

/** An air base ([[base]]) dropped at (lat, lon): named after the nearest place (`near`, from the
 *  place index, within 10 km) or « Base N », made unique. Returns the base. */
function xeNewBase(d, lat, lon, near) {
  const names = new Set((d.base || []).map((b) => b.name));
  let name = near || '';
  if (!name) { let n = (d.base || []).length + 1; while (names.has(`Base ${n}`)) n += 1; name = `Base ${n}`; }
  return { name: edUniqueName(name, names), lat: xeR4(lat), lon: xeR4(lon), elevation_m: 0 };
}

/** Renames a base and what names it: home bases of units and formations, resupply missions. */
function xeRenameBase(x, i, name) {
  const b = x.base[i];
  if (!b || !name || name === b.name) return;
  const old = b.name;
  if ((x.base || []).some((o, k) => k !== i && o.name === name)) return;
  b.name = name;
  for (const u of [...(x.unit || []), ...(x.formation || [])]) if (u.base === old) u.base = name;
  for (const m of x.mission || []) { if (m.from === old) m.from = name; if (m.to === old) m.to = name; }
}

/** Deletes a base; its aircraft lose their home base (they start in the air where they are). */
function xeDeleteBase(x, i) {
  const b = (x.base || [])[i];
  if (!b) return;
  x.base.splice(i, 1);
  for (const u of [...(x.unit || []), ...(x.formation || [])]) if (u.base === b.name) delete u.base;
}

/** Minute of the timeline under a fraction `fx` (0–1) of its width, by steps of 5 minutes (the
 *  geometry of EdTimeline in edwizard.js: 600 units wide, rows from 150 to 574). */
function xeTimelineMinute(d, fx) {
  const rows = edTimelineRows(d), endMin = edEndMin(d);
  const last = Math.max(60, endMin || 0, ...rows.map((r) => r.min));
  const span = Math.ceil((last * 1.1) / 60) * 60;
  const px = fx * 600;
  return Math.max(0, Math.min(span, Math.round(((px - 150) / (600 - 150 - 26)) * span / 5) * 5));
}

/** Lot P18.2: mass of a loadout (kg): stores [{ weapon, count }] with the masses of the store
 *  choices of the platform ([{ key, mass_kg }]); unknown masses count as 0 and are listed. */
function xeLoadoutMass(stores, choices) {
  let kg = 0;
  const unknown = [];
  for (const s of stores || []) {
    const c = (choices || []).find((x) => x.key === s.weapon);
    if (c && c.mass_kg != null) kg += c.mass_kg * (s.count || 0); else if ((s.count || 0) > 0) unknown.push(s.weapon);
  }
  return { kg, unknown };
}

/** Lot P18.2: a loadout template applied to a unit: its stores written on the unit (`stores`, read
 *  by the engine), the published configuration dropped (the file takes one or the other). */
function xeApplyTemplate(u, tpl) {
  u.stores = (tpl.stores || []).filter((s) => s.count > 0).map((s) => ({ weapon: s.weapon, count: s.count }));
  delete u.loadout;
  return u;
}

/** The checks pill: 'err' when the page or the engine finds an error, 'warn' for doubts, 'ok'. */
function xeCheckState(issues, live) {
  if (issues.some((x) => x.sev === 'err') || (live && !live.ok)) return 'err';
  if (issues.length || (live && ((live.warnings || []).length || (live.homeless || []).length))) return 'warn';
  return 'ok';
}

if (typeof module !== 'undefined') module.exports = { xeNewBase, xeRenameBase, xeDeleteBase, xeDistKm, xeSideFor, xeCountries, xeNearestBase, xeNewUnit, xeTimelineMinute, xeLoadoutMass, xeApplyTemplate, xeCheckState };
