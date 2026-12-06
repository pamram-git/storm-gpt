// STORM — order of battle of the scenario editor (lot ED2, 01/12/2026): history (undo and redo),
// selection of several units, copy, paste and duplicate, group templates. Plain functions on the
// scenario data, kept apart from panels.js so that a future dedicated scenario builder (decision
// of P, 01/12/2026) can reuse them. Needs t() from the page.

/** Undo and redo: snapshots of the scenario data, newest last (one editor per window). */
const EDHIST = { past: [], future: [], max: 200 };
function edHistPush(data) {
  EDHIST.past.push(data);
  if (EDHIST.past.length > EDHIST.max) EDHIST.past.shift();
  EDHIST.future = [];
}
function edHistReset() { EDHIST.past = []; EDHIST.future = []; }

/** Selected units (indices into data.unit), mirrored for the map listeners. */
const EDSEL = { set: new Set() };

/** Groups of the order of battle, in this order, by the second part of the platform key. */
const EDOOB_GROUPS = [['aircraft', 'dom.air'], ['surface', 'dom.surface'], ['subsurface', 'dom.subsurface'], ['ground', 'dom.ground'],
  ['facility', 'dom.facility'], ['satellite', 'ed.grp_space'], ['', 'ed.grp_other']];
function edGroupOf(u) {
  const k = String(u.platform || '').split(':')[1] || '';
  return EDOOB_GROUPS.some(([g]) => g === k) ? k : '';
}

/** A name not yet taken by a unit: "Rafale M", then "Rafale M 2", "Rafale M 3"… */
function edUniqueName(base, names) {
  if (!names.has(base)) { names.add(base); return base; }
  const root = base.replace(/ \d+$/, '');
  let n = 2;
  while (names.has(`${root} ${n}`)) n += 1;
  const name = `${root} ${n}`;
  names.add(name);
  return name;
}

/** Centre of the placed units of a list (null if none has a position). */
function edCentre(units) {
  const p = units.filter((u) => u.lat != null && u.lon != null);
  if (!p.length) return null;
  return { lat: p.reduce((a, u) => a + u.lat, 0) / p.length, lon: p.reduce((a, u) => a + u.lon, 0) / p.length };
}
const edR4 = (x) => Math.round(x * 1e4) / 1e4;

/** A group of units without its place: each position becomes an offset from the group's centre
 *  (copy, templates). */
function edPack(units) {
  const c = edCentre(units);
  return units.map((u) => {
    const x = structuredClone(u);
    if (c && x.lat != null && x.lon != null) { x.dlat = edR4(x.lat - c.lat); x.dlon = edR4(x.lon - c.lon); }
    delete x.lat; delete x.lon;
    if (c && x.goto) { x.dgoto = [edR4(x.goto[0] - c.lat), edR4(x.goto[1] - c.lon)]; delete x.goto; }
    return x;
  });
}

/** Puts a packed group into the scenario around (lat, lon), with names of its own; returns the
 *  indices of the new units. `side` (optional) overrides the side of every unit. */
function edUnpack(data, packed, lat, lon, side) {
  const units = (data.unit ||= []);
  const names = new Set(units.map((u) => u.name));
  const out = [];
  for (const p of packed) {
    const u = structuredClone(p);
    if (u.dlat != null) { u.lat = edR4(lat + u.dlat); u.lon = edR4(lon + u.dlon); }
    if (u.dgoto) u.goto = [edR4(lat + u.dgoto[0]), edR4(lon + u.dgoto[1])];
    delete u.dlat; delete u.dlon; delete u.dgoto;
    if (side) u.side = side;
    u.name = edUniqueName(u.name || t('ed.new_unit'), names);
    units.push(u);
    out.push(units.length - 1);
  }
  return out;
}

/** Copies of the selected units beside the originals (about 2 km to the north-east). */
function edDuplicate(data, idx) {
  const src = idx.map((i) => data.unit[i]).filter(Boolean);
  const c = edCentre(src) || { lat: 0, lon: 0 };
  return edUnpack(data, edPack(src), c.lat + 0.02, c.lon + 0.03);
}

/** Removes units and the references to their names in missions and objectives. */
/** Point 15.5 (03/12/2026): the selection holds unit indices (numbers) and formations or bases
 *  ('f:<index>', 'b:<index>'). Formations and bases of a selection, as [array, index]. */
function edSelOthers(sel) {
  const out = [];
  for (const x of sel) { const m = /^([fb]):(\d+)$/.exec(String(x)); if (m) out.push([m[1] === 'f' ? 'formation' : 'base', Number(m[2])]); }
  return out;
}
/** Deletes the selected formations and bases (highest index first, so the others keep theirs). */
function edDeleteOthers(data, sel) {
  for (const [arr, i] of edSelOthers(sel).sort((a, b) => b[1] - a[1])) if (data[arr]) data[arr].splice(i, 1);
}
/** Labels a unit line gives its units in missions and objectives: its name, or "Name 1",
 *  "Name 2"… when its count is above one (point 27.33). */
function edLabelsOf(u) {
  if (!u || !u.name) return [];
  const n = u.count || 1;
  return n > 1 ? Array.from({ length: n }, (_, k) => `${u.name} ${k + 1}`) : [u.name];
}
/** Takes off missions and objectives the labels no unit line gives any more (after a deletion,
 *  a rename or a smaller count). Only the labels in `gone` are looked at. */
function edDropLabels(data, gone) {
  // A label still given by another unit (an alias of a formation, say) stays referenced.
  for (const u of data.unit || []) for (const l of edLabelsOf(u)) gone.delete(l);
  if (!gone.size) return;
  for (const m of data.mission || []) if (m.units) m.units = m.units.filter((n) => !gone.has(n));
  for (const o of data.objective || []) if (o.units) o.units = o.units.filter((n) => !gone.has(n));
}
/** A unit line renamed or recounted: its labels in missions and objectives follow ("Name" becomes
 *  "Name 1" when the count goes above one, "Name 3" goes when the count falls to two). */
function edRelabel(data, before, after) {
  const a = edLabelsOf(before), b = edLabelsOf(after);
  const map = new Map(a.map((l, k) => [l, k < b.length ? b[k] : null]));
  const fix = (list) => [...new Set(list.map((n) => (map.has(n) ? map.get(n) : n)).filter((n) => n != null))];
  // Labels given by another line are left alone.
  for (const u of data.unit || []) if (u !== after) for (const l of edLabelsOf(u)) map.delete(l);
  for (const m of data.mission || []) if (m.units) m.units = fix(m.units);
  for (const o of data.objective || []) if (o.units) o.units = fix(o.units);
}
function edDelete(data, idx) {
  const gone = new Set(idx.flatMap((i) => edLabelsOf(data.unit[i])));
  data.unit = (data.unit || []).filter((_, i) => !idx.includes(i));
  edDropLabels(data, gone);
}

/** Moves the selected units so that their centre comes to (lat, lon); destinations follow. */
function edMoveTo(data, idx, lat, lon) {
  const src = idx.filter((i) => typeof i === 'number').map((i) => data.unit[i])
    .concat(edSelOthers(idx).map(([arr, i]) => (data[arr] || [])[i])).filter(Boolean);
  const c = edCentre(src);
  if (!c) return;
  edShift(src, lat - c.lat, lon - c.lon);
}
function edShift(units, dlat, dlon) {
  for (const u of units) {
    if (u.lat != null && u.lon != null) { u.lat = edR4(u.lat + dlat); u.lon = edR4(u.lon + dlon); }
    if (u.goto) u.goto = [edR4(u.goto[0] + dlat), edR4(u.goto[1] + dlon)];
  }
}

/** Clipboard and templates live in the webview's storage, shared by the windows and kept from one
 *  session to the next. */
const edStore = {
  get(k, dflt) { try { const v = localStorage.getItem(`storm.${k}`); return v ? JSON.parse(v) : dflt; } catch { return dflt; } },
  set(k, v) { try { localStorage.setItem(`storm.${k}`, JSON.stringify(v)); } catch { /* storage unavailable */ } },
};
function edClipGet() { return edStore.get('edclip', null); }
function edClipSet(packed) { edStore.set('edclip', packed); }
/** Group templates (lot ED3): kept in a file of the player's documents, read once by the editor
 *  (`EDTPL.list`) and written back through `EDTPL.save`; before that, the application's storage
 *  of lot ED2. */
const EDTPL = { list: null, save: null };
function edTemplates() { return EDTPL.list || edStore.get('edtpl', []); }
function edTemplatesSet(list) {
  EDTPL.list = list;
  if (EDTPL.save) EDTPL.save(list); else edStore.set('edtpl', list);
}

/** Keyboard shortcuts of the editor, set at each render (the listener is registered once). */
const EDKEYS = { fn: null };

/** What the next click on the map pastes: the clipboard or a template. */
const EDPASTE = { what: null };

if (typeof module !== 'undefined') module.exports = { edRelabel, edLabelsOf, edDropLabels, EDHIST, edHistPush, edHistReset, edGroupOf, edUniqueName, edPack, edUnpack, edDuplicate, edDelete, edDeleteOthers, edSelOthers, edMoveTo, edShift, edCentre };
