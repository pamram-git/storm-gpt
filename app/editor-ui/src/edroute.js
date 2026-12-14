// STORM Editor — routes drawn on the map (P, 14/12/2026): a route ([[route]]: a name and its
// points) is drawn point by point, reshaped by its handles (a point dragged, a point inserted
// from the ring in the middle of a segment, a point removed by a right click), renamed, reversed
// and deleted with the units that follow it or patrol it. Plain functions on the scenario data,
// tested under Node (tests/editor-ui.test.mjs). Needs edUniqueName (edoob.js), xeR4, xeDistKm
// (edlogic.js).

/** A unique name for a new route: « Route n ». */
function xeRouteName(d) {
  const names = new Set((d.route || []).map((r) => r.name));
  return edUniqueName(`Route ${(d.route || []).length + 1}`, names);
}

/** A new route through `pts` ([lat, lon] points, at least two). */
function xeNewRoute(d, pts, name) {
  return { name: name || xeRouteName(d), points: pts.map(([a, b]) => [xeR4(a), xeR4(b)]) };
}

/** Points of a drawing as finished: a double click leaves the last point twice (its two clicks),
 *  so points closer than `minKm` to the one before are dropped. */
function xeCleanDraft(pts, minKm = 0.05) {
  const out = [];
  for (const p of pts) if (!out.length || xeDistKm(out[out.length - 1][0], out[out.length - 1][1], p[0], p[1]) >= minKm) out.push(p);
  return out;
}

/** Length of a route (km). */
function xeRouteKm(r) {
  const p = (r && r.points) || [];
  let km = 0;
  for (let k = 1; k < p.length; k++) km += xeDistKm(p[k - 1][0], p[k - 1][1], p[k][0], p[k][1]);
  return km;
}

/** Time to go along `km` at `kt` knots, as « 2 h 05 » or « 35 min » (empty without a speed). */
function xeRouteTime(km, kt) {
  if (!(kt > 0)) return '';
  const min = Math.round((km / (kt * 1.852)) * 60);
  return min < 60 ? `${min} min` : `${Math.floor(min / 60)} h ${String(min % 60).padStart(2, '0')}`;
}

/** Handles of a selected route: { h, lat, lon, mid } with h = 'p<k>' (point k, dragged),
 *  'm<k>' (ring in the middle of segment k: dragged, it inserts a point after k), 'c' (centre:
 *  moves the whole route). */
function xeRouteHandles(r) {
  const p = (r && r.points) || [];
  if (!p.length) return [];
  const out = p.map(([a, b], k) => ({ h: `p${k}`, lat: a, lon: b }));
  for (let k = 0; k + 1 < p.length; k++) out.push({ h: `m${k}`, lat: (p[k][0] + p[k + 1][0]) / 2, lon: (p[k][1] + p[k + 1][1]) / 2, mid: true });
  if (p.length > 2) out.push({ h: 'c', lat: p.reduce((a, x) => a + x[0], 0) / p.length, lon: p.reduce((a, x) => a + x[1], 0) / p.length });
  return out;
}

/** A handle `h` of a route dragged from `from` to `to` ({ lat, lon }): the route reshaped in place. */
function xeDragRoute(r, h, from, to) {
  const p = r.points || [];
  if (h === 'c') { const dla = to.lat - from.lat, dlo = to.lon - from.lon; r.points = p.map(([a, b]) => [xeR4(a + dla), xeR4(b + dlo)]); }
  else if (/^p\d+$/.test(h)) { const k = Number(h.slice(1)); if (p[k]) p[k] = [xeR4(to.lat), xeR4(to.lon)]; }
  else if (/^m\d+$/.test(h)) { const k = Number(h.slice(1)); if (k + 1 < p.length) p.splice(k + 1, 0, [xeR4(to.lat), xeR4(to.lon)]); }
  return r;
}

/** Point k of a route removed (a route keeps two points at least). */
function xeRouteDropPoint(r, k) {
  if ((r.points || []).length > 2 && r.points[k]) r.points.splice(k, 1);
  return r;
}

/** Units and formations that follow route `name` (once: 'route') or patrol it ('patrol'). */
function xeRouteUsers(d, name) {
  const out = [];
  for (const arr of ['unit', 'formation']) (d[arr] || []).forEach((u, i) => {
    if (u.route === name) out.push({ arr, i, how: 'route', u });
    else if (u.patrol === name) out.push({ arr, i, how: 'patrol', u });
  });
  return out;
}

/** Unit (or formation, `arr`) i set to follow route `name` once ('route') or to patrol it
 *  ('patrol'); 'none' takes it off its route. One way of moving at a time (the checks). */
function xeSetRoute(d, i, name, how, arr = 'unit') {
  const u = (d[arr] || [])[i];
  if (!u) return d;
  delete u.route; delete u.patrol;
  if (how === 'route' || how === 'patrol') { u[how] = name; delete u.goto; }
  return d;
}

/** Renames route i and what names it. */
function xeRenameRoute(d, i, name) {
  const r = (d.route || [])[i];
  const n = String(name || '').trim();
  if (!r || !n || n === r.name || d.route.some((x, k) => k !== i && x.name === n)) return false;
  for (const x of xeRouteUsers(d, r.name)) x.u[x.how] = n;
  r.name = n;
  return true;
}

/** Route i removed; the units that followed it stay where they are. */
function xeDeleteRoute(d, i) {
  const r = (d.route || [])[i];
  if (!r) return d;
  for (const x of xeRouteUsers(d, r.name)) delete x.u[x.how];
  d.route.splice(i, 1);
  if (!d.route.length) delete d.route;
  return d;
}

/** A route gone the other way. */
function xeReverseRoute(r) { r.points = [...(r.points || [])].reverse(); return r; }

/** Items of a right click on route i (edactions.js's form). `ops`: change, select, centre, ask,
 *  draw (starts drawing a new route). */
function xeRouteActions(d, i, ops) {
  const r = (d.route || [])[i];
  if (!r) return [];
  const p = r.points || [];
  const users = xeRouteUsers(d, r.name);
  return [
    { label: 'Edit', run: () => ops.select('route', i) },
    { label: 'Rename…', run: () => { const n = ops.ask('Route name', r.name); if (n) ops.change((x) => { xeRenameRoute(x, i, n); }); } },
    { label: 'Reverse direction', run: () => ops.change((x) => { xeReverseRoute(x.route[i]); }) },
    { label: 'Duplicate', run: () => ops.change((x) => { const c = structuredClone(x.route[i]); c.name = edUniqueName(`${r.name} copy`, new Set(x.route.map((y) => y.name))); c.points = c.points.map(([a, b]) => [xeR4(a - 0.05), xeR4(b + 0.05)]); x.route.push(c); if (ops.selectLast) ops.selectLast('route', x.route.length - 1); }) },
    '-',
    { label: 'Centre map on it', run: () => { if (p.length) ops.centre(p.reduce((a, q) => a + q[0], 0) / p.length, p.reduce((a, q) => a + q[1], 0) / p.length); } },
    '-',
    { label: users.length ? `Delete (${users.length} unit${users.length > 1 ? 's' : ''} leave it)` : 'Delete', run: () => { ops.change((x) => { xeDeleteRoute(x, i); }); ops.select(null, null); } },
  ];
}

/** Items of a right click on point k of the selected route i. */
function xeRoutePointActions(d, i, k, ops) {
  const r = (d.route || [])[i];
  if (!r || !r.points[k]) return [];
  return [
    { label: `Point ${k + 1} of ${r.points.length}`, disabled: true },
    { label: 'Remove this point', disabled: r.points.length <= 2, run: () => ops.change((x) => { xeRouteDropPoint(x.route[i], k); }) },
    { label: 'Start the route here', disabled: k === 0, run: () => ops.change((x) => { const q = x.route[i].points; x.route[i].points = [...q.slice(k), ...q.slice(0, k)]; }) },
  ];
}

/** Items offered when a unit is dropped on route i: follow it once, patrol it, or only move. */
function xeRouteDropItems(d, ui, i, ops, moveHere) {
  const u = (d.unit || [])[ui], r = (d.route || [])[i];
  if (!u || !r) return [];
  const items = [
    { label: `Follow « ${r.name} » once`, run: () => ops.change((x) => { xeSetRoute(x, ui, r.name, 'route'); }) },
    { label: `Patrol « ${r.name} » (loop)`, run: () => ops.change((x) => { xeSetRoute(x, ui, r.name, 'patrol'); }) },
  ];
  if (moveHere) items.push('-', { label: 'Only move here', run: moveHere });
  return items;
}

if (typeof module !== 'undefined') module.exports = { xeRouteName, xeNewRoute, xeCleanDraft, xeRouteKm, xeRouteTime, xeRouteHandles, xeDragRoute, xeRouteDropPoint,
  xeRouteUsers, xeSetRoute, xeRenameRoute, xeDeleteRoute, xeReverseRoute, xeRouteActions, xeRoutePointActions, xeRouteDropItems };
