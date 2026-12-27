// STORM Editor — what a right click on the map offers (P, 14/12/2026): the actions that apply to
// a unit (by its domain and state), a formation, an air base, a mission zone or an empty point.
// Plain functions: each returns a list of items { label, run } or { label, sub: [items] }
// ('-' separates), and every change goes through `ops.change`, so that undo and redo keep it.
// Tested under Node (tests/editor-ui.test.mjs). Needs edLabelsOf, edDelete, edDeleteOthers,
// edRelabel, edUniqueName (edoob.js), xeSideNo, xeDistKm, xeNewBase, xeRenameBase, xeDeleteBase
// (edlogic.js).

const XE_SIDES = [['blue', 'Blue'], ['red', 'Red'], ['neutral', 'Neutral']];
const XE_ROE_MENU = [['libres', 'Free'], ['restreintes', 'Tight'], ['tenues', 'Hold']];
const XE_EMCON_MENU = [['', 'Default'], ['silence', 'Silent'], ['navigation', 'Navigation'], ['radars', 'Radars'], ['actif', 'Active']];
const XE_DELAYS = [0, 15, 30, 60, 120, 240];
/** Mission kinds made from a point (a circle of 20 km; kinds that need more are made in their panel). */
const XE_NEW_MISSIONS = [['cap', 'Combat air patrol', 'air'], ['sweep', 'Fighter sweep', 'air'], ['strike', 'Strike', 'air'], ['sead', 'SEAD', 'air'],
  ['aew', 'Airborne early warning', 'air'], ['tanker', 'Air refuelling', 'air'], ['recon', 'Reconnaissance', 'any'],
  ['patrouille-navale', 'Sea patrol', 'sea'], ['asw', 'ASW patrol', 'sea'], ['attack', 'Ground attack', 'ground'], ['defend', 'Ground defence', 'ground']];
/** The units each mission kind takes (file names, English and French). */
const XE_KIND_DOMAIN = (() => {
  const m = new Map();
  const put = (dom, list) => list.forEach((k) => m.set(k, dom));
  put('air', ['patrouille-aerienne', 'cap', 'balayage', 'sweep', 'frappe', 'strike', 'escorte', 'escort', 'suppression', 'sead', 'guet-aerien', 'guet-aérien', 'aew',
    'ravitailleur', 'ravitaillement-en-vol', 'tanker', 'aar', 'brouillage', 'ew_support']);
  put('sea', ['patrouille-navale', 'anti-sous-marine', 'asw', 'minage', 'mine-laying', 'minelaying', 'deminage', 'déminage', 'mine-clearance', 'mcm', 'convoi', 'convoy']);
  put('ground', ['attaque', 'attack', 'defense', 'défense', 'defend', 'freinage', 'delay', 'ecran', 'écran', 'screen', 'appui', 'support']);
  put('any', ['reconnaissance', 'recon', 'ravitaillement', 'resupply']);
  return m;
})();
const XE_DOM_GROUP = { aircraft: 'air', surface: 'sea', subsurface: 'sea', ground: 'ground', facility: 'none' };

/** Whether a unit of domain `dom` (key namespace: aircraft, surface…) may take a mission of `kind`. */
function xeMissionFits(kind, dom) {
  const need = XE_KIND_DOMAIN.get(String(kind || '').toLowerCase());
  const has = XE_DOM_GROUP[dom] || 'none';
  if (has === 'none') return false;
  return !need || need === 'any' || need === has;
}

const xeDom = (u) => String((u && u.platform) || '').split(':')[1] || '';
const xeSameSide = (a, b) => xeSideNo(a) === xeSideNo(b);
const xeCheck = (on, label) => `${on ? '● ' : '○ '}${label}`;

/** Items of a right click on unit i. `ops`: change(fn), select(kind, i), centre(lat, lon),
 *  ask(title, value) → text or null, copy(obj), timeline(), tpl (loadout templates of the shared
 *  file), published (published loadouts of the unit's platform). */
function xeUnitActions(d, i, ops) {
  const u = (d.unit || [])[i];
  if (!u) return [];
  const dom = xeDom(u), air = dom === 'aircraft', fixed = dom === 'facility';
  const set = (k, v) => ops.change((x) => { const w = x.unit[i]; if (v === undefined || v === '') delete w[k]; else w[k] = v; });
  const labels = edLabelsOf(u);
  const missions = (d.mission || []).map((m, k) => [m, k]);
  const inMission = missions.filter(([m]) => (m.units || []).some((n) => labels.includes(n)));
  const canJoin = missions.filter(([m]) => xeSameSide(m.side, u.side) && xeMissionFits(m.kind, dom) && !(m.units || []).some((n) => labels.includes(n)));
  const items = [
    { label: 'Edit', run: () => ops.select('unit', i) },
    { label: 'Rename…', run: () => { const n = ops.ask('Unit name', u.name); if (n && n.trim() && n.trim() !== u.name) ops.change((x) => { const before = structuredClone(x.unit[i]); x.unit[i].name = n.trim(); edRelabel(x, before, x.unit[i]); }); } },
    { label: 'Side', sub: XE_SIDES.map(([v, l]) => ({ label: xeCheck(xeSideNo(u.side) === xeSideNo(v), l), run: () => set('side', v) })) },
    '-',
    { label: 'Rules of engagement', sub: XE_ROE_MENU.map(([v, l]) => ({ label: xeCheck((u.roe || 'restreintes') === v, l), run: () => set('roe', v === 'restreintes' ? undefined : v) })) },
    { label: 'Emissions', sub: XE_EMCON_MENU.map(([v, l]) => ({ label: xeCheck((u.emcon || '') === v, l), run: () => set('emcon', v || undefined) })) },
    { label: 'Start delay', sub: [...XE_DELAYS.map((m) => ({ label: xeCheck((u.delay_min || 0) === m, m ? `+${m} min` : 'At the start'), run: () => set('delay_min', m || undefined) })),
      '-', { label: 'Set on the timeline', run: () => { ops.select('unit', i); if (ops.timeline) ops.timeline(); } }] },
  ];
  if (!fixed) {
    items.push('-');
    items.push({ label: 'Assign to mission', disabled: !canJoin.length, sub: canJoin.map(([m, k]) => ({ label: `${m.name} (${m.kind})`, run: () => ops.change((x) => { const mm = x.mission[k]; mm.units = [...new Set([...(mm.units || []), ...labels])]; }) })) });
    items.push({ label: 'Remove from mission', disabled: !inMission.length, sub: inMission.map(([m, k]) => ({ label: m.name, run: () => ops.change((x) => { const mm = x.mission[k]; mm.units = (mm.units || []).filter((n) => !labels.includes(n)); }) })) });
    const routes = (d.route || []).map((r) => r.name);
    items.push({ label: 'Route / patrol', disabled: !routes.length && !u.route && !u.patrol, sub: [
      ...routes.map((r) => ({ label: xeCheck(u.route === r, `Follow ${r} once`), run: () => ops.change((x) => { xeSetRoute(x, i, r, 'route'); }) })),
      ...routes.map((r) => ({ label: xeCheck(u.patrol === r, `Patrol ${r} (loop)`), run: () => ops.change((x) => { xeSetRoute(x, i, r, 'patrol'); }) })),
      ...(u.route || u.patrol ? ['-', { label: 'No route', run: () => ops.change((x) => { delete x.unit[i].route; delete x.unit[i].patrol; }) }] : []),
    ] });
  }
  // Lot P20.9: a ground unit (infantry, vehicle) starts aboard a unit of its side (vehicle,
  // landing ship, transport aircraft or helicopter); the loader checks the room aboard.
  if (xeDom(u) === 'ground' && (u.count || 1) === 1) {
    const carriers = (d.unit || []).map((s, k) => [s, k]).filter(([s, k]) => k !== i && (s.count || 1) === 1 && ['ground', 'surface', 'aircraft'].includes(xeDom(s))
      && xeSameSide(s.side, u.side) && s.embarked_in !== u.name);
    items.push({ label: 'Embark in (start)', disabled: !carriers.length, sub: [
      ...(u.embarked_in ? [{ label: 'Not embarked', run: () => ops.change((x) => { delete x.unit[i].embarked_in; }) }, '-'] : []),
      ...carriers.map(([s]) => ({ label: xeCheck(u.embarked_in === s.name, s.name), run: () => ops.change((x) => {
        const w = x.unit[i];
        w.embarked_in = s.name; if (s.lat != null) { w.lat = s.lat; w.lon = s.lon; }
      }) })),
    ] });
  }
  // Lot P20: a carrier with units aboard at the start sets them down at a point of its route, or
  // (an aircraft) drops them over it.
  if ((d.unit || []).some((p) => p.embarked_in === u.name)) {
    const route = (d.route || []).find((r) => r.name === (u.route || u.patrol));
    const pts = route ? route.points : (u.goto ? [u.goto] : []);
    const same = (a, b) => a && b && a[0] === b[0] && a[1] === b[1];
    const key = air ? 'airdrop_at' : 'disembark_at';
    items.push({ label: air ? 'Drop units at…' : 'Set units down at…', disabled: !pts.length && !u[key], sub: [
      ...(u[key] ? [{ label: 'Nowhere (by order in play)', run: () => ops.change((x) => { delete x.unit[i][key]; }) }, '-'] : []),
      ...pts.map((p, n) => ({ label: xeCheck(same(u[key], p), `${route ? `Point ${n + 1} of ${route.name}` : 'Its destination'} (${p[0].toFixed(3)}, ${p[1].toFixed(3)})`),
        run: () => ops.change((x) => { x.unit[i][key] = [p[0], p[1]]; delete x.unit[i][air ? 'disembark_at' : 'airdrop_at']; }) })),
    ] });
  }
  if (air) {
    const bases = (d.base || []).map((b) => [b, xeDistKm(u.lat, u.lon, b.lat, b.lon)]).sort((a, b) => a[1] - b[1]);
    items.push({ label: 'Home base', sub: [
      { label: xeCheck(!u.base && !u.ship, 'None (airborne)'), run: () => ops.change((x) => { delete x.unit[i].base; }) },
      ...bases.map(([b, km]) => ({ label: xeCheck(u.base === b.name, `${b.name} · ${Math.round(km)} km`), run: () => ops.change((x) => { const w = x.unit[i]; w.base = b.name; delete w.ship; if (!w.alert) { w.lat = b.lat; w.lon = b.lon; } }) })),
    ] });
    // Carriers: one surface ship of the same side (the loader wants it before the aircraft).
    const ships = (d.unit || []).map((s, k) => [s, k]).filter(([s, k]) => k !== i && xeDom(s) === 'surface' && (s.count || 1) === 1 && xeSameSide(s.side, u.side));
    items.push({ label: 'Embark on ship', disabled: !ships.length, sub: [
      ...(u.ship ? [{ label: 'Disembark', run: () => ops.change((x) => { delete x.unit[i].ship; }) }, '-'] : []),
      ...ships.map(([s, k]) => ({ label: xeCheck(u.ship === s.name, s.name), run: () => ops.change((x) => {
        const w = x.unit[i];
        w.ship = s.name; delete w.base; w.lat = s.lat; w.lon = s.lon;
        if (k > i) { x.unit.splice(i, 1); x.unit.splice(k, 0, w); }
      }) })),
    ] });
    const mine = ((ops.tpl && ops.tpl.list) || []).filter((t0) => t0.platform === u.platform);
    const pub = ops.published || [];
    items.push({ label: 'Loadout', sub: [
      { label: xeCheck(!u.stores && !u.loadout, 'Base default'), run: () => ops.change((x) => { delete x.unit[i].stores; delete x.unit[i].loadout; }) },
      ...pub.map((l) => ({ label: xeCheck(u.loadout === l.key, l.name), run: () => ops.change((x) => { x.unit[i].loadout = l.key; delete x.unit[i].stores; }) })),
      ...(mine.length ? ['-'] : []),
      ...mine.map((t0) => ({ label: `★ ${t0.name}`, run: () => ops.change((x) => xeApplyTemplate(x.unit[i], t0)) })),
    ] });
  }
  items.push('-',
    { label: 'Duplicate', run: () => ops.change((x) => { const names = new Set((x.unit || []).map((y) => y.name)); const c = structuredClone(x.unit[i]); c.name = edUniqueName(c.name, names); if (!c.base && !c.ship && c.lat != null) { c.lat = Math.round((c.lat + 0.05) * 1e4) / 1e4; c.lon = Math.round((c.lon + 0.05) * 1e4) / 1e4; } x.unit.splice(i + 1, 0, c); }) },
    { label: 'Copy', run: () => ops.copy(structuredClone(u)) },
    { label: 'Centre map here', run: () => ops.centre(u.lat, u.lon) },
    '-',
    { label: 'Delete', danger: true, run: () => { ops.change((x) => edDelete(x, [i])); ops.select(null, null); } });
  return items;
}

/** Items of a right click on formation i. */
function xeFormationActions(d, i, ops) {
  const f = (d.formation || [])[i];
  if (!f) return [];
  const set = (k, v) => ops.change((x) => { const w = x.formation[i]; if (v === undefined || v === '') delete w[k]; else w[k] = v; });
  return [
    { label: 'Edit', run: () => ops.select('formation', i) },
    { label: 'Rename…', run: () => { const n = ops.ask('Formation name', f.name); if (n && n.trim()) set('name', n.trim()); } },
    { label: 'Side', sub: XE_SIDES.map(([v, l]) => ({ label: xeCheck(xeSideNo(f.side) === xeSideNo(v), l), run: () => set('side', v) })) },
    '-',
    { label: 'Rules of engagement', sub: XE_ROE_MENU.map(([v, l]) => ({ label: xeCheck((f.roe || 'restreintes') === v, l), run: () => set('roe', v === 'restreintes' ? undefined : v) })) },
    { label: 'Emissions', sub: XE_EMCON_MENU.map(([v, l]) => ({ label: xeCheck((f.emcon || '') === v, l), run: () => set('emcon', v || undefined) })) },
    { label: 'Start delay', sub: XE_DELAYS.map((m) => ({ label: xeCheck((f.delay_min || 0) === m, m ? `+${m} min` : 'At the start'), run: () => set('delay_min', m || undefined) })) },
    '-',
    { label: 'Duplicate', run: () => ops.change((x) => { const names = new Set((x.formation || []).map((y) => y.name)); const c = structuredClone(x.formation[i]); c.name = edUniqueName(c.name, names); c.lat = Math.round((c.lat + 0.05) * 1e4) / 1e4; c.lon = Math.round((c.lon + 0.05) * 1e4) / 1e4; x.formation.splice(i + 1, 0, c); }) },
    { label: 'Centre map here', run: () => ops.centre(f.lat, f.lon) },
    '-',
    { label: 'Delete', danger: true, run: () => { ops.change((x) => edDeleteOthers(x, [`f:${i}`])); ops.select(null, null); } },
  ];
}

/** Items of a right click on air base i. */
function xeBaseActions(d, i, ops) {
  const b = (d.base || [])[i];
  if (!b) return [];
  const based = (d.unit || []).filter((u) => u.base === b.name).length;
  return [
    { label: 'Edit (name, stocks)', run: () => ops.select('base', i) },
    { label: 'Rename…', run: () => { const n = ops.ask('Base name', b.name); if (n && n.trim()) ops.change((x) => xeRenameBase(x, i, n.trim())); } },
    { label: `Aircraft based here: ${based}`, disabled: true },
    '-',
    { label: 'Centre map here', run: () => ops.centre(b.lat, b.lon) },
    '-',
    { label: 'Delete', danger: true, run: () => { ops.change((x) => xeDeleteBase(x, i)); ops.select(null, null); } },
  ];
}

/** Items of a right click on mission zone i. */
function xeMissionActions(d, i, ops) {
  const m = (d.mission || [])[i];
  if (!m) return [];
  const z = m.zone || {};
  return [
    { label: 'Edit', run: () => ops.select('mission', i) },
    { label: 'Rename…', run: () => { const n = ops.ask('Mission name', m.name); if (n && n.trim()) ops.change((x) => { x.mission[i].name = n.trim(); }); } },
    { label: 'Kind', sub: XE_NEW_MISSIONS.map(([k, l]) => ({ label: xeCheck(m.kind === k, l), run: () => ops.change((x) => { x.mission[i].kind = k; }) })) },
    { label: 'Side', sub: XE_SIDES.slice(0, 2).map(([v, l]) => ({ label: xeCheck(xeSideNo(m.side) === xeSideNo(v), l), run: () => ops.change((x) => { x.mission[i].side = v; }) })) },
    { label: 'Units assigned: ' + (m.units || []).length, disabled: true },
    '-',
    { label: 'Centre map here', disabled: z.lat == null, run: () => ops.centre(z.lat, z.lon) },
    '-',
    { label: 'Delete', danger: true, run: () => { ops.change((x) => { x.mission.splice(i, 1); }); ops.select(null, null); } },
  ];
}

/** Items of a right click on an empty point. `ops` also: addPlatformAt(lat, lon), addBaseAt(lat,
 *  lon), clip (copied unit or null), side (side of new missions). */
function xeMapActions(d, lat, lon, ops) {
  const r4 = (v) => Math.round(v * 1e4) / 1e4;
  const side = ops.side === 'red' ? 'red' : 'blue';
  const items = [
    { label: 'Add platform here…', run: () => ops.addPlatformAt(lat, lon) },
    { label: 'Add air base here', run: () => ops.addBaseAt(lat, lon) },
    { label: 'Draw route from here', run: () => ops.drawFrom && ops.drawFrom(lat, lon) },
    { label: `New ${side} mission here`, sub: XE_NEW_MISSIONS.map(([k, l]) => ({ label: l, run: () => ops.change((x) => {
      const names = new Set((x.mission || []).map((y) => y.name));
      (x.mission ||= []).push({ side, name: edUniqueName(l, names), kind: k, zone: { lat: r4(lat), lon: r4(lon), radius_km: 20 }, units: [] });
      if (ops.selectLast) ops.selectLast('mission', x.mission.length - 1);
    }) })) },
  ];
  if (ops.clip) {
    items.push({ label: `Paste « ${ops.clip.name} » here`, run: () => ops.change((x) => {
      const names = new Set((x.unit || []).map((y) => y.name));
      const c = structuredClone(ops.clip);
      c.name = edUniqueName(c.name, names);
      delete c.base; delete c.ship;
      c.lat = r4(lat); c.lon = r4(lon);
      (x.unit ||= []).push(c);
    }) });
  }
  items.push('-', { label: 'Centre map here', run: () => ops.centre(lat, lon) });
  return items;
}

if (typeof module !== 'undefined') module.exports = { xeMissionFits, xeUnitActions, xeFormationActions, xeBaseActions, xeMissionActions, xeMapActions };
