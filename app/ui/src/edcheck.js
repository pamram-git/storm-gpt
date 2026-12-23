// STORM — live checks, range circles and ten-minute trial of the scenario editor (lot ED3,
// 01/12/2026). Plain functions on the scenario data, kept apart from panels.js so that a future
// dedicated scenario builder (decision of P, 01/12/2026) can reuse them. Needs t() from the page.

const EDCK_ZONE_OBJ = ['tenir', 'prendre', 'interdire', 'detruire', 'neutraliser'];
const EDCK_NO_ZONE_MIS = ['escorte', 'ravitaillement', 'convoi', 'couverture', 'soutien'];
const EDCK_STRIKE_MIS = ['frappe', 'suppression'];
// Point 26.15: alternative names of the mission kinds that the scenario loader accepts
// (storm-scenario file.rs), shown and selected under the canonical French name. The file keeps
// the name it was written with until the user changes the kind.
const EDCK_MIS_ALIAS = {
  cap: 'patrouille-aerienne', sweep: 'balayage', strike: 'frappe', escort: 'escorte', sead: 'suppression',
  asw: 'anti-sous-marine', attack: 'attaque', 'défense': 'defense', defend: 'defense', delay: 'freinage',
  recon: 'reconnaissance', 'guet-aérien': 'guet-aerien', aew: 'guet-aerien', 'ravitaillement-en-vol': 'ravitailleur',
  tanker: 'ravitailleur', aar: 'ravitailleur', resupply: 'ravitaillement',
  // Requirement F-30: mine laying, mine clearance, convoy.
  'mine-laying': 'minage', minelaying: 'minage', 'mine-clearance': 'deminage', 'déminage': 'deminage', mcm: 'deminage', convoy: 'convoi', convoyage: 'convoi',
  // Lot V0d: electronic support.
  'soutien-électronique': 'soutien-electronique', 'ew-support': 'soutien-electronique', ews: 'soutien-electronique',
  // Requirement F-31: screen and fire support.
  screen: 'couverture', support: 'soutien', appui: 'soutien',
};
/** Canonical (French) name of a scenario mission kind, alias or not. */
const edMisKind = (k) => EDCK_MIS_ALIAS[k] || k;
const edckSide = (s) => (s === 'red' || s === 'rouge' ? 1 : 0);
const edckDom = (key) => String(key || '').split(':')[1] || '';

/** What is wrong or doubtful in the scenario, as the editor sees it before the engine builds it:
 *  { sev: 'err' | 'warn', tab, key (item to open), msg }. */
/** Kinds flown on a station (the engine's `flightplan::standing`, electronic support apart). */
const EDCK_STANDING_MIS = ['patrouille-aerienne', 'balayage', 'guet-aerien', 'ravitailleur'];
/** Aircraft it takes to keep `w` on station (`storm_app_common::missions::aircraft_for`). */
function edckAircraftFor(w, relief) {
  if (!relief || !w) return w;
  let n = w;
  while (n - Math.floor(n / 2) < w || Math.floor(n / 2) < n - Math.floor(n / 2)) n++;
  return n;
}

function edLint(d) {
  const out = [];
  const add = (sev, tab, key, msg) => out.push({ sev, tab, key, msg });
  const units = d.unit || [], bases = new Set((d.base || []).map((b) => b.name));
  const labels = new Set();
  for (const u of units) { const n = u.count || 1; if (n > 1) for (let k = 1; k <= n; k++) labels.add(`${u.name} ${k}`); else labels.add(u.name); }
  const seen = new Map();
  units.forEach((u, i) => {
    const key = `unit:${i}`, name = u.name || t('ed.unnamed');
    if (!u.platform) { add('err', 'forces', key, t('ck.no_platform', name)); return; }
    const air = edckDom(u.platform) === 'aircraft';
    // Registry 24.29: an underwater drone carried by a ship starts on board (no position).
    if (u.lat == null && !(air && (u.base || u.ship)) && !(edckDom(u.platform) === 'subsurface' && u.ship)) add('err', 'forces', key, t('ck.no_position', name));
    if (air && u.base && !bases.has(u.base)) add('err', 'forces', key, t('ck.bad_base', name, u.base));
    if (air && !u.base && !u.ship) add('warn', 'forces', key, t('ck.homeless', name));
    if (u.patrol && !(d.route || []).some((r) => r.name === u.patrol)) add('err', 'forces', key, t('ck.bad_route', name, u.patrol));
    if (u.route && !(d.route || []).some((r) => r.name === u.route)) add('err', 'forces', key, t('ck.bad_route', name, u.route));
    if ([u.patrol, u.route, u.goto].filter(Boolean).length > 1) add('err', 'forces', key, t('ck.two_moves', name));
    if (seen.has(u.name)) add('warn', 'forces', key, t('ck.same_name', name));
    seen.set(u.name, i);
  });
  (d.formation || []).forEach((f, i) => { if (!f.formation) add('err', 'forces', `formation:${i}`, t('ck.no_formation', f.name || t('ed.unnamed'))); });
  if (!units.length && !(d.formation || []).length) add('warn', 'forces', null, t('ck.no_unit'));
  (d.mission || []).forEach((m0, i) => {
    const m = { ...m0, kind: edMisKind(m0.kind) };
    const key = `mission:${i}`, name = m.name || t('ed.unnamed');
    // Point 7.4: a chained mission that takes the units of the one it waits for may have none.
    if (!(m.units || []).length && !(m.after && m.take_units)) add('warn', 'missions', key, t('ck.mission_empty', name));
    for (const n of m.units || []) if (!labels.has(n)) { add('err', 'missions', key, t('ck.mission_ghost', name, n)); break; }
    // Requirement F-30: a mine clearance may search a channel; lot V0d: an electronic support may
    // be flown along an axis, instead of a zone.
    if (!EDCK_NO_ZONE_MIS.includes(m.kind) && !m.zone && !(m.kind === 'deminage' && (m.channel || []).length >= 2)
      && !(m.kind === 'soutien-electronique' && (m.axis || []).length === 2)) add('err', 'missions', key, t('ck.no_zone', name));
    if (m.kind === 'soutien-electronique' && m.zone && (m.axis || []).length) add('err', 'missions', key, t('ews.ed_both', name));
    if (m.kind === 'ravitaillement' && (!m.from || !m.to)) add('err', 'missions', key, t('ck.resupply_bases', name));
    // P, 15/12/2026: a resupply that carries nothing.
    if (m.kind === 'ravitaillement' && m.from && m.to && !(m.load || []).some((x) => x.count > 0)) add('warn', 'missions', key, t('ck.resupply_empty', name, m.from));
    if (m.kind === 'escorte' && !m.lead) add('err', 'missions', key, t('ck.escort_lead', name));
    // Requirement F-30: a minefield has its number of mines, a convoy its two ends; a mine
    // clearance has a zone or a channel (no zone needed then).
    if (m.kind === 'minage' && !(m.count > 0)) add('err', 'missions', key, t('ck.mine_count', name));
    if (m.kind === 'convoi' && (!m.start || !m.destination)) add('err', 'missions', key, t('ck.convoy_ends', name));
    for (const e of m.escorts || []) if (!(m.units || []).includes(e)) { add('err', 'missions', key, t('ck.convoy_escort', name, e)); break; }
    // Requirement F-31: a screen has a line of two points and a fallback point; a fire support
    // names an earlier mission of its side.
    if (m.kind === 'couverture' && (m.line || []).length !== 2) add('err', 'missions', key, t('ck.screen_line', name));
    if (m.kind === 'couverture' && !m.fallback) add('err', 'missions', key, t('ck.screen_fallback', name));
    if (m.kind === 'soutien') {
      const prior = (d.mission || []).slice(0, i).find((x) => x.name === m.supported);
      if (!m.supported || !prior || edckSide(prior.side) !== edckSide(m.side)) add('err', 'missions', key, t('ck.support_mission', name));
    }
    // Point 7.4: links name a mission of the same side; no loop (the engine says so too).
    const mates = (d.mission || []).filter((x) => edckSide(x.side) === edckSide(m.side));
    for (const r of [m.after, m.cancel_with]) if (r && !mates.some((x) => x.name === r)) add('err', 'missions', key, t('ck.link_unknown', name, r));
    for (const f of ['after', 'cancel_with']) {
      let cur = m[f], n = 0;
      while (cur && n++ <= mates.length) { if (cur === m.name) { add('err', 'missions', key, t('ck.link_loop', name)); break; } const y = mates.find((x) => x.name === cur); cur = y && y[f]; }
    }
    // Series 1: flights, launch threshold and time on target (strike and SEAD only), never negative.
    if (m.tot_min != null && !EDCK_STRIKE_MIS.includes(m.kind)) add('err', 'missions', key, t('ck.tot_kind', name));
    for (const [k, l] of [['flight_size', 'ed.flight_size'], ['min_launch', 'ed.min_launch'], ['tot_min', 'ed.tot_min']]) if (m[k] != null && Number(m[k]) < 0) add('err', 'missions', key, t('ck.negative', name, t(l)));
    if (m.min_launch > 0 && !(m.after && m.take_units) && (m.units || []).length && m.min_launch > (m.units || []).length) add('warn', 'missions', key, t('ck.min_flight', name, m.min_launch, (m.units || []).length));
 
    // Registry 37.2 (P, 15/12/2026): more aircraft wanted on station than those assigned keep
    // there: half of them with relief (the mission's `continuous`, else its side's `relief`), all
    // of them without (`airlog::station_size`).
    if (m.on_station > 0 && EDCK_STANDING_MIS.includes(m.kind)) {
      const n = (m.units || []).reduce((s0, l) => s0 + (units.find((u) => u.name === l && (u.count || 1) > 1) || { count: 1 }).count, 0);
      const line = (d.air_logistics || []).find((a) => edckSide(a.side) === edckSide(m.side));
      const relief = m.continuous ?? (line && line.relief) ?? false;
      const keep = relief ? n - Math.floor(n / 2) : n;
      if (m.on_station > keep) add('warn', 'missions', key, t('ck.on_station_over', name, m.on_station, keep, n, edckAircraftFor(m.on_station, relief)));
    }
  });
  // Series 1: coordination groups with a chosen time on target ([[coord_group]]).
  const gseen = new Set();
  (d.coord_group || []).forEach((g, i) => {
    if (!g.name) { add('err', 'missions', null, t('ck.group_name', i + 1)); return; }
    const k = `${edckSide(g.side)}|${g.name}`;
    if (gseen.has(k)) add('err', 'missions', null, t('ck.group_dup', g.name));
    gseen.add(k);
    if (g.tot_min == null || Number(g.tot_min) < 0) add('err', 'missions', null, t('ck.group_negative', g.name));
    if (!(d.mission || []).some((m) => edckSide(m.side) === edckSide(g.side) && m.coord === g.name)) add('warn', 'missions', null, t('ck.group_unused', g.name));
  });
  (d.objective || []).forEach((o, i) => {
    const key = `objective:${i}`, name = o.name || t('ed.unnamed');
    if (EDCK_ZONE_OBJ.includes(o.kind) && !o.zone) add('err', 'objectives', key, t('ck.no_zone', name));
    if (o.kind === 'proteger' && !(o.units || []).length) add('warn', 'objectives', key, t('ck.protect_empty', name));
    // Point 27.38: « interdire » needs at least one domain; value and phase are checked.
    if (o.kind === 'interdire' && !(o.domains || []).length) add('err', 'objectives', key, t('ck.deny_no_domain', name));
    if (o.value != null && Number(o.value) < 0) add('err', 'objectives', key, t('ck.obj_negative', name));
    if (o.phase != null && Number(o.phase) < 1) add('err', 'objectives', key, t('ck.phase_zero', name));
  });
  if (!(d.objective || []).length) add('warn', 'objectives', null, t('ck.no_objective'));
  (d.route || []).forEach((r, i) => { if ((r.points || []).length < 2) add('err', 'map', `route:${i}`, t('ck.route_short', r.name || t('ed.unnamed'))); });
  (d.minefield || []).forEach((m, i) => {
    if (!m.weapon) add('err', 'map', `minefield:${i}`, t('ck.mine_weapon', i + 1));
    if (m.lat == null || !(m.radius_km > 0)) add('err', 'map', `minefield:${i}`, t('ck.mine_zone', i + 1));
  });
  // Point 27.48: the AI's estimated enemy groups need a position.
  for (const a of d.ai || []) (a.intel || []).forEach((g, k) => { if (g.lat == null || g.lon == null) add('err', 'command', null, t('ck.intel_pos', k + 1)); });
  const sp = d.space || {};
  for (const [arr, l] of [['space.gnss_zone', sp.gnss_zone || []], ['space.satcom_zone', sp.satcom_zone || []]]) {
    l.forEach((z, i) => { if (!z.center) add('err', 'map', `${arr}:${i}`, t('ck.jam_zone', z.name || t('ed.unnamed'))); });
  }
  return out;
}

/** Circle of radius r (km) around (lat, lon), as [lon, lat] points (spherical earth). */
function edRing(lat, lon, r) {
  const out = [], R = 6371, la = lat * Math.PI / 180, lo = lon * Math.PI / 180, dr = r / R;
  for (let k = 0; k <= 72; k++) {
    const b = k * 2 * Math.PI / 72;
    const p = Math.asin(Math.sin(la) * Math.cos(dr) + Math.cos(la) * Math.sin(dr) * Math.cos(b));
    const q = lo + Math.atan2(Math.sin(b) * Math.sin(dr) * Math.cos(la), Math.cos(dr) - Math.sin(la) * Math.sin(p));
    out.push([q * 180 / Math.PI, p * 180 / Math.PI]);
  }
  return out;
}

/** Reach of the platforms (km), asked once each: { key: { sensor_km, weapon_km } | null }. */
const EDREACH = { cache: {}, asked: new Set() };
function edReach(key, invoke, done) {
  if (!key) return null;
  if (key in EDREACH.cache) return EDREACH.cache[key];
  if (!EDREACH.asked.has(key)) {
    EDREACH.asked.add(key);
    invoke('editor_ranges', { platform: key }).then((r) => { EDREACH.cache[key] = r; done(); }).catch(() => { EDREACH.cache[key] = null; });
  }
  return null;
}

/** Range circles of the units (indices) on the map: detection (thin) and weapons (dashed). */
function edRangeFeatures(d, idx, invoke, done) {
  const f = [];
  for (const i of idx) {
    const u = (d.unit || [])[i];
    if (!u || u.lat == null) continue;
    const r = edReach(u.platform, invoke, done);
    if (!r) continue;
    const s = edckSide(u.side);
    if (r.sensor_km > 0) f.push({ type: 'Feature', properties: { k: 'range', r: 'sensor', s, t: '' }, geometry: { type: 'LineString', coordinates: edRing(u.lat, u.lon, r.sensor_km) } });
    // Point 15.8 (03/12/2026): one weapon circle per target domain, labelled at its north; the
    // domains that share a reach share a circle.
    const doms = r.weapon_dom_km || [];
    const byR = new Map();
    ['air', 'surface', 'terre', 'sous-marin'].forEach((k, j) => { const km = doms[j] || 0; if (km > 0) { const key = km.toFixed(1); byR.set(key, [...(byR.get(key) || []), k]); } });
    if (!byR.size && r.weapon_km > 0) byR.set(r.weapon_km.toFixed(1), []);
    for (const [km, ks] of byR) {
      const ring = edRing(u.lat, u.lon, Number(km));
      f.push({ type: 'Feature', properties: { k: 'range', r: 'weapon', s, t: '' }, geometry: { type: 'LineString', coordinates: ring } });
      if (ks.length) f.push({ type: 'Feature', properties: { k: 'range_lbl', s, t: ks.map((k) => (typeof t === 'function' ? t(`ed.dom_${k}`) : k)).join(' · ') }, geometry: { type: 'Point', coordinates: ring[0] } });
    }
  }
  return f;
}

/** The tracks of a trial on the map: a line per unit that moved, a point where it ended. */
function edTrialFeatures(tr) {
  const f = [];
  for (const x of (tr && tr.tracks) || []) {
    if (x.pts.length > 1) f.push({ type: 'Feature', properties: { k: 'trial', s: x.side, t: '' }, geometry: { type: 'LineString', coordinates: x.pts.map(([la, lo]) => [lo, la]) } });
    const [la, lo] = x.pts[x.pts.length - 1];
    f.push({ type: 'Feature', properties: { k: 'trial_end', s: x.side, t: x.alive ? '' : `✕ ${x.name}`, dead: x.alive ? 0 : 1 }, geometry: { type: 'Point', coordinates: [lo, la] } });
  }
  return f;
}

if (typeof module !== 'undefined') module.exports = { edLint, edRing, edTrialFeatures };
