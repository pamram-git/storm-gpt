// STORM Editor — missions drawn on the map (lot P18.3): the tools that lay a mission with its
// default shape (CAP and tanker as a racetrack, strike and naval patrol as a box, recon as a
// circle), the handles that move, resize and rotate it, and what the mission panel shows. Plain
// functions on the scenario data, tested under Node (tests/editor-ui.test.mjs). The shapes are
// those of the scenario format: a zone (circle or polygon) and, for a racetrack, two station
// waypoints (point 7.12: they replace the engine's own racetrack). Needs edUniqueName (edoob.js),
// xeR4, xeSideNo (edlogic.js).

/** Mission tools of the Missions step: kind written in the file, shape, default altitude (m),
 *  aircraft on station, size (km: racetrack leg, box width × height, circle radius). */
const XE_MISSION_TOOLS = [
  { k: 'cap', label: 'CAP', kind: 'patrouille-aerienne', shape: 'track', alt: 9000, station: 2, leg: 60, axis: 45 },
  { k: 'strike', label: 'Strike', kind: 'frappe', shape: 'box', alt: 7000, station: 4, w: 40, h: 30, domains: ['surface', 'terre'] },
  { k: 'recon', label: 'Recon', kind: 'reconnaissance', shape: 'circle', alt: 6000, station: 1, r: 25 },
  { k: 'naval', label: 'Naval patrol', kind: 'patrouille-navale', shape: 'box', station: 1, w: 80, h: 60 },
  { k: 'tanker', label: 'Tanker track', kind: 'ravitailleur', shape: 'track', alt: 8000, station: 1, leg: 80, axis: 90 },
  { k: 'aew', label: 'AEW', kind: 'guet-aerien', shape: 'track', alt: 9000, station: 1, leg: 60, axis: 0 },
];

/** Kinds offered by the mission panel (file names), by what the shape allows. */
const XE_KIND_CHIPS = [['patrouille-aerienne', 'CAP'], ['balayage', 'Sweep'], ['frappe', 'Strike'], ['suppression', 'SEAD'], ['reconnaissance', 'Recon'],
  ['guet-aerien', 'AEW'], ['ravitailleur', 'Tanker'], ['patrouille-navale', 'Naval patrol'], ['anti-sous-marine', 'ASW']];
/** Kinds flown on a racetrack (the engine's `flightplan::standing`, without electronic support). */
const XE_STANDING = new Set(['patrouille-aerienne', 'cap', 'balayage', 'sweep', 'guet-aerien', 'aew', 'ravitailleur', 'tanker']);
/** Kinds whose aircraft fly at the mission's altitude. */
const XE_AIR_KINDS = new Set([...XE_STANDING, 'frappe', 'strike', 'suppression', 'sead', 'escorte', 'escort', 'soutien-electronique', 'ew-support', 'reconnaissance', 'recon']);
/** Kinds an escort can follow (the engine's air missions with a flight plan). */
const XE_ESCORTED = new Set(['frappe', 'strike', 'suppression', 'sead', 'reconnaissance', 'recon', 'patrouille-aerienne', 'cap', 'balayage', 'sweep', 'guet-aerien', 'aew', 'ravitailleur', 'tanker']);
/** Least and most altitude of the panel's slider (m; the engine's flight plan bounds are 30 and 25,000 m). */
const XE_ALT = [300, 15000];

const XE_R = Math.PI / 180;
const XE_EARTH_KM = 6371;

/** Point at `km` from (lat, lon) on bearing `brg` (degrees), spherical earth. */
function xeDest(lat, lon, brg, km) {
  const d = km / XE_EARTH_KM, b = brg * XE_R, la = lat * XE_R, lo = lon * XE_R;
  const la2 = Math.asin(Math.sin(la) * Math.cos(d) + Math.cos(la) * Math.sin(d) * Math.cos(b));
  const lo2 = lo + Math.atan2(Math.sin(b) * Math.sin(d) * Math.cos(la), Math.cos(d) - Math.sin(la) * Math.sin(la2));
  return [xeR4(la2 / XE_R), xeR4(((lo2 / XE_R + 540) % 360) - 180)];
}

/** Bearing (degrees, 0–360) from a to b. */
function xeBearing(la1, lo1, la2, lo2) {
  const a = la1 * XE_R, b = la2 * XE_R, dl = (lo2 - lo1) * XE_R;
  const y = Math.sin(dl) * Math.cos(b), x = Math.cos(a) * Math.sin(b) - Math.sin(a) * Math.cos(b) * Math.cos(dl);
  return ((Math.atan2(y, x) / XE_R) + 360) % 360;
}

/** The two station points of a mission's racetrack, or null. */
function xeTrackEnds(m) {
  const st = (m.waypoints || []).filter((w) => w.kind === 'station' || w.kind === 'hippodrome' || w.kind === 'racetrack');
  return st.length === 2 ? st : null;
}

/** Shape of a mission as drawn: 'track' (two station points), 'poly', 'circle' or null. */
function xeShapeOf(m) {
  if (xeTrackEnds(m)) return 'track';
  if (m.zone && (m.zone.polygon || []).length >= 3) return 'poly';
  if (m.zone && m.zone.lat != null) return 'circle';
  return null;
}

/** The zone of a racetrack: the circle around it (centre between its ends, leg / 2 + 15 km). */
function xeTrackZone(m) {
  const [a, b] = xeTrackEnds(m);
  const leg = xeDistKm(a.lat, a.lon, b.lat, b.lon);
  m.zone = { lat: xeR4((a.lat + b.lat) / 2), lon: xeR4((a.lon + b.lon) / 2), radius_km: Math.round(leg / 2 + 15) };
}

/** Sets a racetrack: centre, leg (km), axis (degrees). */
function xeSetTrack(m, lat, lon, leg, axis) {
  const a = xeDest(lat, lon, axis + 180, leg / 2), b = xeDest(lat, lon, axis, leg / 2);
  const keep = (m.waypoints || []).filter((w) => !(w.kind === 'station' || w.kind === 'hippodrome' || w.kind === 'racetrack'));
  m.waypoints = [...keep.filter((w) => w.kind !== 'egress'), { lat: a[0], lon: a[1], kind: 'station' }, { lat: b[0], lon: b[1], kind: 'station' }, ...keep.filter((w) => w.kind === 'egress')];
  xeTrackZone(m);
}

/** A box of w × h km around (lat, lon), turned by `rot` degrees: 4 [lat, lon] corners. */
function xeBox(lat, lon, w, h, rot = 0) {
  const r = Math.hypot(w / 2, h / 2), a = Math.atan2(w / 2, h / 2) / XE_R;
  return [-a, a, 180 - a, 180 + a].map((b) => xeDest(lat, lon, b + rot, r));
}

/** A new mission laid by a tool at (lat, lon) for `side`: unique name, default shape and values. */
function xeNewMission(d, tool, lat, lon, side) {
  const names = new Set((d.mission || []).map((m) => m.name));
  const m = { side: side === 'red' ? 'red' : 'blue', name: edUniqueName(`${tool.label} ${(d.mission || []).length + 1}`, names), kind: tool.kind, units: [] };
  if (tool.alt) m.alt = tool.alt;
  if (tool.domains) m.domains = [...tool.domains];
  // Registry 37.2: aircraft wanted on station, written to the scenario.
  if (XE_STANDING.has(tool.kind) && tool.station) m.on_station = tool.station;
  if (tool.shape === 'track') { xeSetTrack(m, lat, lon, tool.leg, tool.axis); if (tool.kind === 'patrouille-aerienne') m.continuous = true; }
  else if (tool.shape === 'box') { m.zone = { lat: xeR4(lat), lon: xeR4(lon), radius_km: 0, polygon: xeBox(lat, lon, tool.w, tool.h) }; xePolyZone(m); }
  else m.zone = { lat: xeR4(lat), lon: xeR4(lon), radius_km: tool.r };
  return m;
}

/** Centre of a polygon (mean of its points; the boxes are convex). */
function xePolyCentre(poly) {
  return [poly.reduce((a, p) => a + p[0], 0) / poly.length, poly.reduce((a, p) => a + p[1], 0) / poly.length];
}

/** Keeps a polygon zone's centre and radius in step with its points (the file's enclosing circle
 *  is the engine's; written for the editors that read them). */
function xePolyZone(m) {
  const p = m.zone.polygon, [la, lo] = xePolyCentre(p);
  m.zone.lat = xeR4(la); m.zone.lon = xeR4(lo);
  m.zone.radius_km = Math.round(Math.max(...p.map(([a, b]) => xeDistKm(la, lo, a, b))));
}

/** Handles of a selected mission: { h, lat, lon } with h = 'c' (move), 'a' / 'b' (ends of a
 *  racetrack), 'v<k>' (corner k), 'rot' (rotation), 'r' (radius). */
function xeHandles(m) {
  const s = xeShapeOf(m), out = [];
  if (s === 'track') {
    const [a, b] = xeTrackEnds(m);
    out.push({ h: 'a', lat: a.lat, lon: a.lon }, { h: 'b', lat: b.lat, lon: b.lon }, { h: 'c', lat: (a.lat + b.lat) / 2, lon: (a.lon + b.lon) / 2 });
  } else if (s === 'poly') {
    const p = m.zone.polygon, [la, lo] = xePolyCentre(p);
    p.forEach(([a, b], k) => out.push({ h: `v${k}`, lat: a, lon: b }));
    out.push({ h: 'c', lat: la, lon: lo });
    const far = Math.max(...p.map(([a, b]) => xeDistKm(la, lo, a, b)));
    const [ra, rb] = xeDest(la, lo, 0, far * 1.25);
    out.push({ h: 'rot', lat: ra, lon: rb });
  } else if (s === 'circle') {
    const z = m.zone, [ra, rb] = xeDest(z.lat, z.lon, 90, z.radius_km || 20);
    out.push({ h: 'c', lat: z.lat, lon: z.lon }, { h: 'r', lat: ra, lon: rb });
  }
  return out;
}

/** A handle `h` dragged from `from` to `to` ({ lat, lon }): the mission reshaped in place. */
function xeDragHandle(m, h, from, to) {
  const s = xeShapeOf(m);
  const dla = to.lat - from.lat, dlo = to.lon - from.lon;
  if (h === 'c') {
    if (s === 'track') for (const w of m.waypoints || []) { w.lat = xeR4(w.lat + dla); w.lon = xeR4(w.lon + dlo); }
    if (m.zone) {
      if (m.zone.polygon) m.zone.polygon = m.zone.polygon.map(([a, b]) => [xeR4(a + dla), xeR4(b + dlo)]);
      m.zone.lat = xeR4(m.zone.lat + dla); m.zone.lon = xeR4(m.zone.lon + dlo);
    }
    if (s === 'track') xeTrackZone(m);
    return m;
  }
  if (s === 'track' && (h === 'a' || h === 'b')) {
    const [a, b] = xeTrackEnds(m), w = h === 'a' ? a : b;
    w.lat = xeR4(to.lat); w.lon = xeR4(to.lon);
    // A racetrack shorter than 10 km is not one (the engine's least axis for electronic support).
    if (xeDistKm(a.lat, a.lon, b.lat, b.lon) < 10) { const o = h === 'a' ? b : a, [la, lo] = xeDest(o.lat, o.lon, xeBearing(o.lat, o.lon, to.lat, to.lon), 10); w.lat = la; w.lon = lo; }
    xeTrackZone(m);
    return m;
  }
  if (s === 'poly' && /^v\d+$/.test(h)) {
    const k = Number(h.slice(1));
    if (m.zone.polygon[k]) m.zone.polygon[k] = [xeR4(to.lat), xeR4(to.lon)];
    xePolyZone(m);
    return m;
  }
  if (s === 'poly' && h === 'rot') {
    const [la, lo] = xePolyCentre(m.zone.polygon);
    const turn = xeBearing(la, lo, to.lat, to.lon) - xeBearing(la, lo, from.lat, from.lon);
    m.zone.polygon = m.zone.polygon.map(([a, b]) => xeDest(la, lo, xeBearing(la, lo, a, b) + turn, xeDistKm(la, lo, a, b)));
    xePolyZone(m);
    return m;
  }
  if (s === 'circle' && h === 'r') {
    m.zone.radius_km = Math.max(1, Math.round(xeDistKm(m.zone.lat, m.zone.lon, to.lat, to.lon)));
    return m;
  }
  return m;
}

/** Leg (km) and axis (degrees, 0–180) of a racetrack, for the panel. */
function xeTrackInfo(m) {
  const e = xeTrackEnds(m);
  if (!e) return null;
  const [a, b] = e;
  return { leg: Math.round(xeDistKm(a.lat, a.lon, b.lat, b.lon)), axis: Math.round(xeBearing(a.lat, a.lon, b.lat, b.lon)) % 180 };
}

/** A new kind for a mission: a racetrack kind keeps its racetrack, another kind drops it (its
 *  zone stays); a kind that is not flown has no altitude. */
function xeSetKind(m, kind) {
  m.kind = kind;
  if (!XE_STANDING.has(kind) && xeTrackEnds(m)) m.waypoints = (m.waypoints || []).filter((w) => !(w.kind === 'station' || w.kind === 'hippodrome' || w.kind === 'racetrack'));
  if (m.waypoints && !m.waypoints.length) delete m.waypoints;
  if (!XE_AIR_KINDS.has(kind)) delete m.alt; else if (m.alt == null) m.alt = 6000;
  if (kind === 'frappe' && !(m.domains || []).length) m.domains = ['surface', 'terre'];
  if (kind !== 'frappe') delete m.domains;
  if (!XE_STANDING.has(kind)) { delete m.continuous; delete m.relief_pool; delete m.on_station; }
  return m;
}

/** The outline of a racetrack (stadium of width a quarter of its leg, at most 16 km) as
 *  [lon, lat] points for the map. */
function xeTrackOutline(m) {
  const e = xeTrackEnds(m);
  if (!e) return null;
  const [a, b] = e, brg = xeBearing(a.lat, a.lon, b.lat, b.lon), leg = xeDistKm(a.lat, a.lon, b.lat, b.lon), r = Math.min(8, leg / 8);
  const pts = [];
  for (let k = 0; k <= 12; k++) { const [la, lo] = xeDest(b.lat, b.lon, brg - 90 + k * 15, r); pts.push([lo, la]); }
  for (let k = 0; k <= 12; k++) { const [la, lo] = xeDest(a.lat, a.lon, brg + 90 + k * 15, r); pts.push([lo, la]); }
  pts.push(pts[0]);
  return pts;
}

/** Roles a unit dropped on a mission can take: 'assign', 'escort' (an escort mission following
 *  it), 'tanker' (a tanker racetrack for it). */
function xeDropRoles(m, u, tanker) {
  const air = String(u.platform || '').split(':')[1] === 'aircraft';
  const out = [];
  if (xeMissionFits(m.kind, String(u.platform || '').split(':')[1] || '')) out.push('assign');
  if (air && XE_ESCORTED.has(m.kind)) out.push('escort');
  if (air && tanker && m.kind !== 'ravitailleur' && m.kind !== 'tanker' && XE_AIR_KINDS.has(m.kind)) out.push('tanker');
  return out;
}

/** Unit `i` given role `role` for mission `mi`; `point` ([lat, lon]): where a new tanker
 *  racetrack goes. Escorts and tankers get (or join) a mission of their own, named after it. */
function xeGiveRole(d, i, mi, role, point) {
  const u = d.unit[i], m = d.mission[mi];
  if (!u || !m) return -1;
  const labels = edLabelsOf(u);
  const join = (x) => { x.units = [...new Set([...(x.units || []), ...labels])]; };
  if (role === 'assign') { join(m); return mi; }
  const names = new Set(d.mission.map((x) => x.name));
  if (role === 'escort') {
    let k = d.mission.findIndex((x) => (x.kind === 'escorte' || x.kind === 'escort') && x.lead === m.name);
    if (k < 0) { d.mission.push({ side: m.side, name: edUniqueName(`${m.name} escort`, names), kind: 'escorte', lead: m.name, units: [] }); k = d.mission.length - 1; }
    join(d.mission[k]);
    return k;
  }
  if (role === 'tanker') {
    let k = d.mission.findIndex((x) => (x.kind === 'ravitailleur' || x.kind === 'tanker') && x.side === m.side && x.name === `${m.name} tanker`);
    if (k < 0) {
      const p = point || [m.zone.lat, m.zone.lon];
      const t0 = XE_MISSION_TOOLS.find((x) => x.k === 'tanker');
      const z = m.zone || { lat: p[0], lon: p[1] };
      const tk = { side: m.side, name: edUniqueName(`${m.name} tanker`, names), kind: 'ravitailleur', alt: t0.alt, units: [] };
      // The racetrack across the way from the zone, as the AI lays it.
      xeSetTrack(tk, p[0], p[1], t0.leg, (xeBearing(z.lat, z.lon, p[0], p[1]) + 90) % 360);
      d.mission.push(tk);
      k = d.mission.length - 1;
    }
    join(d.mission[k]);
    m.refuel = true;
    return k;
  }
  return -1;
}

/** Missions around mission `mi`: its escorts, and the tanker missions of its side within the
 *  engine's longest detour to a tanker (`airlog::AAR_MAX_DIVERT`, 400 km). */
function xeMissionFriends(d, mi) {
  const m = d.mission[mi];
  const out = { escorts: [], tankers: [] };
  if (!m) return out;
  (d.mission || []).forEach((x, k) => {
    if (k === mi) return;
    if ((x.kind === 'escorte' || x.kind === 'escort') && x.lead === m.name) out.escorts.push(k);
    if ((x.kind === 'ravitailleur' || x.kind === 'tanker') && xeSideNo(x.side) === xeSideNo(m.side) && m.zone && x.zone
      && xeDistKm(m.zone.lat, m.zone.lon, x.zone.lat, x.zone.lon) <= 400) out.tankers.push(k);
  });
  return out;
}

/** Renames a mission and what names it (escorts, chains, linked cancellations, supports). */
function xeRenameMission(d, mi, name) {
  const m = d.mission[mi];
  if (!m || !name || name === m.name || d.mission.some((x, k) => k !== mi && x.name === name)) return;
  const old = m.name;
  m.name = name;
  for (const x of d.mission) for (const k of ['lead', 'after', 'cancel_with', 'supported']) if (x[k] === old) x[k] = name;
  for (const ev of d.event || []) for (const k of ['cancel', 'activate']) if (ev[k]) ev[k] = ev[k].map((n) => (n === old ? name : n));
}

if (typeof module !== 'undefined') module.exports = { XE_MISSION_TOOLS, xeDest, xeBearing, xeShapeOf, xeNewMission, xeHandles, xeDragHandle, xeTrackInfo, xeSetKind, xeTrackOutline, xeDropRoles, xeGiveRole, xeMissionFriends, xeRenameMission };

// ---- Resupply of a base by air (P, 15/12/2026) -------------------------------------------------

/** Kinds of a base resupply mission (the file's `ravitaillement`, `resupply` accepted). */
const XE_RESUPPLY = new Set(['ravitaillement', 'resupply']);

/** A resupply mission of side `side` from the first base with a munition stock (else the first
 *  base) to the closest other base, in rotations, loading a few rounds of that base's first store. */
function xeNewResupply(d, side) {
  const names = new Set((d.mission || []).map((m) => m.name));
  const bases = d.base || [];
  const from = bases.find((b) => (b.stock || []).some((x) => x.count > 0)) || bases[0], to = from ? bases.filter((x) => x !== from).sort((a, b) => xeDistKm(from.lat, from.lon, a.lat, a.lon) - xeDistKm(from.lat, from.lon, b.lat, b.lon))[0] : null;
  // The engine refuses an empty manifest: the first store of the departure base, a few rounds
  // (the designer changes it on the right).
  const first = from && (from.stock || []).find((x) => x.count > 0);
  const load = first ? [{ weapon: first.weapon, count: Math.min(first.count, 12) }] : [];
  return { side, name: edUniqueName('Resupply', names), kind: 'ravitaillement', from: from ? from.name : '', to: to ? to.name : '', load, repeat: true, units: [] };
}

/** Unit `ui` given to resupply mission `mi`: it joins it and is based at the departure base,
 *  where it loads (the engine takes the cargo out of that base's stock). */
function xeGiveResupply(d, ui, mi) {
  const u = d.unit[ui], m = d.mission[mi];
  if (!u || !m) return -1;
  m.units = [...new Set([...(m.units || []), ...edLabelsOf(u)])];
  const b = (d.base || []).find((x) => x.name === m.from);
  if (b) { u.base = b.name; u.lat = b.lat; u.lon = b.lon; }
  return mi;
}
