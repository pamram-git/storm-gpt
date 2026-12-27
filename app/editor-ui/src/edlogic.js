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

// ---- Lot P18.2: order-of-battle tree, multi-selection, series ------------------------------------

const xeDomOf = (u) => String((u && u.platform) || '').split(':')[1] || '';

/** The order of battle of one side as a tree: air bases with the side's aircraft based there,
 *  ships with the aircraft they carry, then the other units, in the file's order. Rows:
 *  { kind: 'base', b, kids: [unit indices] }, { kind: 'unit', i, kids: [unit indices] }. */
function xeOobTree(d, sideNo) {
  const units = (d.unit || []).map((u, i) => [u, i]).filter(([u]) => xeSideNo(u.side) === sideNo);
  const rows = [];
  const placed = new Set();
  (d.base || []).forEach((b, k) => {
    const kids = units.filter(([u]) => u.base === b.name && !u.ship).map(([, i]) => i);
    if (kids.length) { rows.push({ kind: 'base', b: k, kids }); kids.forEach((i) => placed.add(i)); }
  });
  for (const [u, i] of units) {
    if (placed.has(i)) continue;
    if (u.ship && units.some(([s]) => s.name === u.ship)) continue;       // under its carrier
    const kids = xeDomOf(u) === 'surface' ? units.filter(([a]) => a.ship === u.name).map(([, k]) => k) : [];
    kids.forEach((k) => placed.add(k));
    rows.push({ kind: 'unit', i, kids });
  }
  return rows;
}

/** Aircraft come after the ship that carries them (the loader wants the carrier first). */
function xeCarrierOrder(d) {
  const list = d.unit || [];
  for (let guard = 0; guard < list.length * 2; guard++) {
    const k = list.findIndex((u, i) => u.ship && list.findIndex((s) => s.name === u.ship) > i);
    if (k < 0) return;
    const [u] = list.splice(k, 1);
    list.splice(list.findIndex((s) => s.name === u.ship) + 1, 0, u);
  }
}

/** A unit of the order of battle dropped on a target of the tree: { kind: 'side', side } changes
 *  its side; { kind: 'base', name } bases an aircraft there; { kind: 'ship', name } embarks an
 *  aircraft on a ship of its side; { kind: 'before', j } moves it before unit j (taking j's side).
 *  Returns the unit's new index, or -1 when the drop does not apply (nothing changed). */
function xeOobDrop(d, i, target) {
  const list = d.unit || [];
  const u = list[i];
  if (!u || !target) return -1;
  const air = xeDomOf(u) === 'aircraft';
  if (target.kind === 'side') {
    if (xeSideNo(u.side) === xeSideNo(target.side)) return -1;
    u.side = target.side;
    const s = u.ship && list.find((x) => x.name === u.ship);
    if (s && xeSideNo(s.side) !== xeSideNo(u.side)) delete u.ship;      // no carrier of another side
    const k = u.embarked_in && list.find((x) => x.name === u.embarked_in);
    if (k && xeSideNo(k.side) !== xeSideNo(u.side)) delete u.embarked_in;
  } else if (target.kind === 'base') {
    const b = (d.base || []).find((x) => x.name === target.name);
    if (!air || !b) return -1;
    u.base = b.name; delete u.ship; u.lat = b.lat; u.lon = b.lon;
  } else if (target.kind === 'ship') {
    const s = list.find((x) => x.name === target.name);
    if (!air || !s || s === u || xeDomOf(s) !== 'surface' || (s.count || 1) !== 1 || xeSideNo(s.side) !== xeSideNo(u.side)) return -1;
    u.ship = s.name; delete u.base;
    if (s.lat != null) { u.lat = s.lat; u.lon = s.lon; }
  } else if (target.kind === 'unit') {
    // Lot P20.9: a unit row. An aircraft dropped on a ship embarks on it; an infantry team or
    // section on a vehicle, ship or aircraft of its side, and a vehicle on a ship or an aircraft,
    // start aboard it (`embarked_in`); otherwise the unit is moved before that one.
    const s = list[target.j];
    const same = s && s !== u && (s.count || 1) === 1 && (u.count || 1) === 1 && xeSideNo(s.side) === xeSideNo(u.side);
    const foot = /-(team|section)$/.test(String(u.platform || ''));
    if (same && air && xeDomOf(s) === 'surface') return xeOobDrop(d, i, { kind: 'ship', name: s.name });
    if (same && xeDomOf(u) === 'ground' && s.embarked_in !== u.name
        && (['surface', 'aircraft'].includes(xeDomOf(s)) || (foot && xeDomOf(s) === 'ground'))) {
      u.embarked_in = s.name;
      if (s.lat != null) { u.lat = s.lat; u.lon = s.lon; }
      return list.indexOf(u);
    }
    return xeOobDrop(d, i, { kind: 'before', j: target.j });
  } else if (target.kind === 'before') {
    const j = target.j;
    if (j === i || !list[j]) return -1;
    const ref = list[j];
    if (xeSideNo(ref.side) !== xeSideNo(u.side)) { u.side = ref.side; if (u.ship) delete u.ship; }
    list.splice(i, 1);
    list.splice(list.indexOf(ref), 0, u);
  } else return -1;
  xeCarrierOrder(d);
  return list.indexOf(u);
}

/** Fields the multi-selection inspector sets on every selected unit at once. */
const XE_MANY_KEYS = ['side', 'roe', 'emcon', 'delay_min', 'base', 'template'];

/** Sets `key` to `value` on the units `idx` (one change, so one undo step). Home base: aircraft
 *  only (moved there, off any ship); template: units of the template's platform only. Defaults
 *  (tight rules, default emissions, no delay) remove the field. Returns how many units took it. */
function xeApplyMany(d, idx, key, value) {
  let n = 0;
  for (const i of idx) {
    const u = (d.unit || [])[i];
    if (!u) continue;
    if (key === 'base') {
      if (xeDomOf(u) !== 'aircraft') continue;
      const b = (d.base || []).find((x) => x.name === value);
      if (!value) { if (!u.base) continue; delete u.base; n += 1; continue; }
      if (!b) continue;
      u.base = b.name; delete u.ship; u.lat = b.lat; u.lon = b.lon;
    } else if (key === 'template') {
      if (!value || value.platform !== u.platform) continue;
      xeApplyTemplate(u, value);
    } else if (key === 'side') {
      u.side = value;
    } else if (key === 'roe') {
      if (!value || value === 'restreintes') delete u.roe; else u.roe = value;
    } else if (key === 'emcon') {
      if (!value) delete u.emcon; else u.emcon = value;
    } else if (key === 'delay_min') {
      if (!(value > 0)) delete u.delay_min; else u.delay_min = value;
    } else continue;
    n += 1;
  }
  return n;
}

/** The value of `key` shared by the units `idx`, or undefined when they differ ('' for unset). */
function xeCommon(d, idx, key) {
  const vals = new Set(idx.map((i) => (d.unit || [])[i]).filter(Boolean).map((u) => (u[key] == null ? '' : String(u[key]))));
  return vals.size === 1 ? [...vals][0] : undefined;
}

/** Copies of the units `idx` shifted by (dlat, dlon) (Ctrl+drag), with names of their own;
 *  copies are off their base and ship (they start where they are dropped). Returns the new indices. */
function xeDuplicateBy(d, idx, dlat, dlon) {
  const src = idx.map((i) => (d.unit || [])[i]).filter(Boolean);
  const names = new Set((d.unit || []).map((u) => u.name));
  const out = [];
  for (const s of src) {
    const c = structuredClone(s);
    c.name = edUniqueName(c.name, names);
    if (c.lat != null) { c.lat = xeR4(c.lat + dlat); c.lon = xeR4(c.lon + dlon); }
    if (c.goto) c.goto = [xeR4(c.goto[0] + dlat), xeR4(c.goto[1] + dlon)];
    if (dlat || dlon) { delete c.base; delete c.ship; }
    d.unit.push(c);
    out.push(d.unit.length - 1);
  }
  return out;
}

/** Series placement along a dragged line: `n` points from a to b, ends included. */
function xeSeriesPoints(a, b, n) {
  const k = Math.max(1, Math.round(n));
  if (k === 1) return [{ lat: xeR4(a.lat), lon: xeR4(a.lon) }];
  return Array.from({ length: k }, (_, j) => ({ lat: xeR4(a.lat + (b.lat - a.lat) * j / (k - 1)), lon: xeR4(a.lon + (b.lon - a.lon) * j / (k - 1)) }));
}

/** Point-in-polygon on screen points ([x, y]), for the lasso. */
function xeInLasso(poly, x, y) {
  let inside = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i], [xj, yj] = poly[j];
    if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / ((yj - yi) || 1e-12) + xi) inside = !inside;
  }
  return inside;
}

if (typeof module !== 'undefined') module.exports = { xeOobTree, xeCarrierOrder, xeOobDrop, xeApplyMany, xeCommon, xeDuplicateBy, xeSeriesPoints, xeInLasso, xeNewBase, xeRenameBase, xeDeleteBase, xeDistKm, xeSideFor, xeCountries, xeNearestBase, xeNewUnit, xeTimelineMinute, xeLoadoutMass, xeApplyTemplate, xeCheckState, edAlertClear };

/** An aircraft on ground alert (`alert`, set in STORM's built-in editor) waits at its base with no
 *  position, patrol, route or goto, or the scenario is refused at loading. Placing it, or giving it
 *  a way, means it is no longer on alert: the flag goes (P, 27/12/2026). */
function edAlertClear(d) {
  for (const u of d.unit || []) if (u.alert && (u.lat != null || u.goto || u.route || u.patrol)) delete u.alert;
}
