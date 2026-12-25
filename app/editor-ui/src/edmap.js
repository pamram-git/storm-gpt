// STORM Editor — the map (lot P18.1): a minimal version of the map of STORM (main.js): the
// theatre's PMTiles from the geographic data folder through the `storm:` protocol, the Protomaps
// basemap with STORM's map theme, relief and hillshade; on top, the scenario being edited (units,
// air bases, mission and objective zones, routes, range circles). Drops from the catalogue land
// where they are let go (map.unproject); units are dragged to move them.

const EDMAP = { map: null, cb: {}, drag: null, last: null, style: null };

/** Light or dark (P, 15/12/2026): the map theme that goes with the interface theme, and the colours
 *  of what the editor draws on it (halo under symbols and labels, air bases). */
function xeLook(k) {
  const light = k === 'jour';
  return { key: light ? 'jour' : 'nuit', map: light ? 'graphite-jour' : 'graphite-nuit', halo: light ? '#f7f7f8' : '#0d1117', gold: light ? '#8a6d1a' : '#d9c27a',
    side: light ? ['#1f5fbf', '#c62828', '#2e7d32'] : ['#7fb3ff', '#ff8a7f', '#9fd39a'], sea: light ? '#b9cbdc' : '#12304a', land: light ? '#e4e6e3' : '#2c3530', coast: light ? '#6b7d8f' : '#8fa3b5' };
}
EDMAP.look = xeLook((() => { try { return localStorage.getItem('storm.editor.theme'); } catch { return null; } })());
if (document.body) document.body.dataset.theme = EDMAP.look.key;
const XE_SIDE_COL = ['#7fb3ff', '#ff8a7f', '#9fd39a'];
const XE_GLYPH = { aircraft: 'A', surface: 'S', subsurface: 'U', ground: 'G', facility: 'F', satellite: 'O' };

/** Basemap icons, loaded by hand and handed to MapLibre on demand (as main.js: loading them
 *  through the style fails in some webviews). */
async function xeSprite(name) {
  const ratio = window.devicePixelRatio > 1 ? 2 : 1, suffix = ratio === 2 ? '@2x' : '';
  try {
    const index = await (await fetch(`sprites/${name}${suffix}.json`)).json();
    const img = new Image();
    img.src = `sprites/${name}${suffix}.png`;
    await img.decode();
    const c = document.createElement('canvas');
    c.width = img.width; c.height = img.height;
    const ctx = c.getContext('2d', { willReadFrequently: true });
    ctx.drawImage(img, 0, 0);
    return { index, ctx, ratio };
  } catch { return null; }
}

/** The style: theatre basemap and relief when the data folder has them, else the coarse land. */
function xeStyle(geo, theme) {
  // The page's folder ('tauri://localhost' has no final slash on Linux, 'http://tauri.localhost/' on Windows).
  const BASE = new URL('./', location.href).href;
  const local = (rel) => 'pmtiles://' + window.STORM_TAURI.core.convertFileSrc(rel, 'storm');
  const style = { version: 8, projection: { type: 'mercator' }, glyphs: BASE + 'fonts/{fontstack}/{range}.pbf', sources: {}, layers: [] };
  const fallback = [
    { id: 'sea', type: 'background', paint: { 'background-color': EDMAP.look.sea } },
    { id: 'land', type: 'fill', source: 'land', paint: { 'fill-color': EDMAP.look.land } },
    { id: 'coast', type: 'line', source: 'land', paint: { 'line-color': EDMAP.look.coast, 'line-width': 0.7 } }];
  style.sources.land = { type: 'geojson', data: 'land.json' };
  if (!geo || !geo.vector || !window.STORM_TAURI) { style.layers = fallback; return style; }
  style.sources.protomaps = { type: 'vector', url: local(geo.vector), attribution: '© OpenStreetMap contributors · Protomaps' };
  const layers = theme.post(basemaps.layers('protomaps', theme.flavor(basemaps.namedFlavor(theme.base || 'dark')), { lang: 'en' }));
  const bg = layers.find((l) => l.type === 'background'), earth = layers.find((l) => l.id === 'earth'), water = layers.find((l) => l.id === 'water');
  if (bg && earth && water) {
    bg.paint = { ...bg.paint, 'background-color': water.paint['fill-color'] };
    layers.splice(layers.indexOf(bg) + 1, 0, { id: 'ne_land', type: 'fill', source: 'land', paint: { 'fill-color': earth.paint['fill-color'] } });
  }
  if (geo.elevation) {
    const dem = { type: 'raster-dem', url: local(geo.elevation), encoding: 'terrarium', tileSize: 256 };
    style.sources.dem = dem;
    const w = layers.findIndex((l) => l.id === 'water');
    if (w >= 0) layers[w] = { ...layers[w], paint: { ...layers[w].paint, 'fill-color': theme.shallow } };
    layers.splice(w + 1, 0, { id: 'relief', type: 'color-relief', source: 'dem', paint: { 'color-relief-color': theme.relief } },
      { id: 'hillshade', type: 'hillshade', source: 'dem', paint: theme.hill });
  }
  style.layers = layers;
  return style;
}

/** The scenario as map features. `sel` = { kind: 'unit' | 'mission', i } or null. */
/** ` · 16 km` for a circular zone (none for a polygon or a racetrack). */
function xeRadiusLbl(z, track) {
  return track || (z.polygon && z.polygon.length > 2) || !(z.radius_km > 0) ? '' : ` · ${z.radius_km} km`;
}

function xeFeatures(d, sel, extra) {
  const f = [];
  const pt = (lon, lat, p) => f.push({ type: 'Feature', properties: p, geometry: { type: 'Point', coordinates: [lon, lat] } });
  (d.mission || []).forEach((m, i) => {
    const z = m.zone;
    if (!z || z.lat == null) return;
    const on = sel && sel.kind === 'mission' && sel.i === i ? 1 : 0;
    const ring = z.polygon && z.polygon.length > 2 ? [...z.polygon.map(([la, lo]) => [lo, la]), [z.polygon[0][1], z.polygon[0][0]]] : edRing(z.lat, z.lon, z.radius_km || 20);
    f.push({ type: 'Feature', properties: { k: 'zone', s: xeSideNo(m.side), i, sel: on, t: m.name }, geometry: { type: 'Polygon', coordinates: [ring] } });
    // Lot P32: the radius of a circular zone in its label (P, 25/12/2026); updated while its handle is dragged.
    const tr = xeTrackOutline(m);
    pt(z.lon, z.lat, { k: 'zone_lbl', s: xeSideNo(m.side), i, sel: on, t: `${m.name} · ${m.kind}${xeRadiusLbl(z, tr)}` });
    // Lot P18.3: the racetrack of a mission, and the handles of the selected one.
    if (tr) f.push({ type: 'Feature', properties: { k: 'track', s: xeSideNo(m.side), i, sel: on }, geometry: { type: 'LineString', coordinates: tr } });
    if (on) for (const h of xeHandles(m)) pt(h.lon, h.lat, { k: 'handle', o: 'mission', h: h.h, i, s: xeSideNo(m.side) });
  });
  (d.objective || []).forEach((o, i) => {
    const z = o.zone;
    if (!z || z.lat == null) return;
    const on = sel && sel.kind === 'objective' && sel.i === i ? 1 : 0;
    f.push({ type: 'Feature', properties: { k: 'obj', s: xeSideNo(o.side), i, sel: on, t: o.name }, geometry: { type: 'LineString', coordinates: z.polygon && z.polygon.length > 2 ? [...z.polygon.map(([la, lo]) => [lo, la]), [z.polygon[0][1], z.polygon[0][0]]] : edRing(z.lat, z.lon, z.radius_km || 20) } });
    pt(z.lon, z.lat, { k: 'zone_lbl', s: xeSideNo(o.side), i, sel: on, t: `◎ ${o.name}${xeRadiusLbl(z, null)}` });
    // Lot P18.4: the zone of the selected objective, moved and resized by its handles.
    if (on) for (const h of xeHandles(o)) pt(h.lon, h.lat, { k: 'handle', o: 'objective', h: h.h, i, s: xeSideNo(o.side) });
  });
  // Lot P18.5: zones of the events' triggers and conditions; the selected event's trigger with handles.
  (d.event || []).forEach((ev, i) => {
    const on = sel && sel.kind === 'event' && sel.i === i ? 1 : 0;
    [ev.trigger, ...(ev.condition || [])].forEach((c, k) => {
      const z = c && c.zone;
      if (!z || z.lat == null) return;
      const ring = z.polygon && z.polygon.length > 2 ? [...z.polygon.map(([la, lo]) => [lo, la]), [z.polygon[0][1], z.polygon[0][0]]] : edRing(z.lat, z.lon, z.radius_km || 20);
      f.push({ type: 'Feature', properties: { k: 'evzone', s: xeSideNo(c.side), i, sel: on, t: ev.name }, geometry: { type: 'LineString', coordinates: ring } });
      pt(z.lon, z.lat, { k: 'zone_lbl', s: xeSideNo(c.side), i, sel: on, t: `⚑ ${ev.name}` });
      if (on && k === 0) for (const h of xeHandles(c)) pt(h.lon, h.lat, { k: 'handle', o: 'event', h: h.h, i, s: xeSideNo(c.side) });
    });
  });
  // Lot P18.4: weather fronts, the selected one with its handles.
  ((d.weather || {}).front || []).forEach((fr, i) => {
    if ((fr.line || []).length < 2) return;
    const on = sel && sel.kind === 'front' && sel.i === i ? 1 : 0;
    f.push({ type: 'Feature', properties: { k: 'front', fk: fr.kind, i, sel: on, s: 2, t: fr.name }, geometry: { type: 'LineString', coordinates: fr.line.map(([la, lo]) => [lo, la]) } });
    if (on) for (const h of xeFrontHandles(fr)) pt(h.lon, h.lat, { k: 'handle', o: 'front', h: h.h, i, s: 2 });
  });
  // Resupply of a base by air (P, 15/12/2026): a line from the departure base to the one supplied.
  (d.mission || []).forEach((m, i) => {
    if (!XE_RESUPPLY.has(m.kind)) return;
    const a = (d.base || []).find((b) => b.name === m.from), b = (d.base || []).find((x) => x.name === m.to);
    if (!a || !b) return;
    const on = sel && sel.kind === 'mission' && sel.i === i ? 1 : 0;
    f.push({ type: 'Feature', properties: { k: 'supply', s: xeSideNo(m.side), i, sel: on, t: `⇢ ${m.name}` }, geometry: { type: 'LineString', coordinates: [[a.lon, a.lat], [b.lon, b.lat]] } });
  });
  (d.route || []).forEach((r, i) => {
    const on = sel && sel.kind === 'route' && sel.i === i ? 1 : 0;
    if ((r.points || []).length > 1) {
      f.push({ type: 'Feature', properties: { k: 'route', s: 2, i, sel: on, t: r.name }, geometry: { type: 'LineString', coordinates: r.points.map(([la, lo]) => [lo, la]) } });
      // The name goes along the longest leg: a label centred on a bend (most patrol routes) is
      // dropped by the map (P, 14/12/2026).
      let best = 0;
      for (let k = 1; k < r.points.length; k++) if (xeDistKm(...r.points[k - 1], ...r.points[k]) > xeDistKm(...r.points[best], ...r.points[best + 1])) best = k - 1;
      f.push({ type: 'Feature', properties: { k: 'route_lbl', i, t: r.name }, geometry: { type: 'LineString', coordinates: [r.points[best], r.points[best + 1]].map(([la, lo]) => [lo, la]) } });
    }
    // Route drawing (P, 14/12/2026): the points of the selected route, and the rings that insert one.
    if (on) for (const h of xeRouteHandles(r)) pt(h.lon, h.lat, { k: 'handle', o: 'route', h: h.h, i, s: 2, mid: h.mid ? 1 : 0 });
  });
  // The route being drawn: its points and the segment to the pointer.
  const dr = EDMAP.draw;
  if (dr) {
    const line = [...dr.pts.map(([la, lo]) => [lo, la]), ...(dr.at ? [[dr.at.lng, dr.at.lat]] : [])];
    if (line.length > 1) f.push({ type: 'Feature', properties: { k: 'draft', s: 2 }, geometry: { type: 'LineString', coordinates: line } });
    for (const [la, lo] of dr.pts) pt(lo, la, { k: 'draftpt', s: 2 });
  }
  (d.base || []).forEach((b, i) => pt(b.lon, b.lat, { k: 'base', kind: 'base', s: 2, i, sel: sel && sel.kind === 'base' && sel.i === i ? 1 : 0, t: b.name }));
  (d.unit || []).forEach((u, i) => {
    if (u.lat == null || u.lon == null) return;
    const on = sel && sel.kind === 'unit' && (sel.i === i || (sel.many && sel.many.includes(i))) ? 1 : 0;
    const n = u.count > 1 ? ` ×${u.count}` : '';
    pt(u.lon, u.lat, { k: 'unit', kind: 'unit', s: xeSideNo(u.side), i, sel: on, g: XE_GLYPH[String(u.platform || '').split(':')[1]] || '?', t: `${u.name}${n}${u.delay_min > 0 ? ` (+${u.delay_min} min)` : ''}` });
  });
  // Formations of the base placed as a whole ([[formation]]): one marker, moved and edited as one.
  (d.formation || []).forEach((f, i) => {
    if (f.lat == null || f.lon == null) return;
    const on = sel && sel.kind === 'formation' && sel.i === i ? 1 : 0;
    pt(f.lon, f.lat, { k: 'unit', kind: 'formation', s: xeSideNo(f.side), i, sel: on, g: '=', t: `${f.name}${f.delay_min > 0 ? ` (+${f.delay_min} min)` : ''}` });
  });
  for (const x of extra || []) f.push(x);
  return { type: 'FeatureCollection', features: f };
}

function xeLayers(map) {
  if (map.getSource('xe')) return;
  map.addSource('xe', { type: 'geojson', data: { type: 'FeatureCollection', features: [] } });
  const col = EDMAP.look.side;
  const side = ['match', ['get', 's'], 1, col[1], 2, col[2], col[0]];
  const is = (k) => ['==', ['get', 'k'], k];
  map.addLayer({ id: 'xe-zone', type: 'fill', source: 'xe', filter: is('zone'), paint: { 'fill-color': side, 'fill-opacity': ['case', ['==', ['get', 'sel'], 1], 0.22, 0.08] } });
  map.addLayer({ id: 'xe-zone-line', type: 'line', source: 'xe', filter: is('zone'), paint: { 'line-color': side, 'line-width': ['case', ['==', ['get', 'sel'], 1], 1.5, 1], 'line-dasharray': [3, 2] } });
  map.addLayer({ id: 'xe-track', type: 'line', source: 'xe', filter: is('track'), paint: { 'line-color': side, 'line-width': ['case', ['==', ['get', 'sel'], 1], 2, 1.5] } });
  map.addLayer({ id: 'xe-obj', type: 'line', source: 'xe', filter: is('obj'), paint: { 'line-color': side, 'line-width': 1, 'line-dasharray': [1, 2] } });
  map.addLayer({ id: 'xe-front', type: 'line', source: 'xe', filter: is('front'), paint: { 'line-color': ['match', ['get', 'fk'], 'cold', '#4c9aff', 'warm', '#ff6b5e', 'occluded', '#c39bff', '#f2b84b'], 'line-width': ['case', ['==', ['get', 'sel'], 1], 5, 3.5] } });
  map.addLayer({ id: 'xe-theatre', type: 'circle', source: 'xe', filter: is('theatre'), paint: { 'circle-radius': ['case', ['==', ['get', 'sel'], 1], 11, 8], 'circle-color': 'rgba(76,154,255,0.25)', 'circle-stroke-color': '#4c9aff', 'circle-stroke-width': 2 } });
  map.addLayer({ id: 'xe-evzone', type: 'line', source: 'xe', filter: is('evzone'), paint: { 'line-color': '#c39bff', 'line-width': ['case', ['==', ['get', 'sel'], 1], 1.5, 1], 'line-dasharray': [2, 2] } });
  map.addLayer({ id: 'xe-route', type: 'line', source: 'xe', filter: is('route'), paint: { 'line-color': EDMAP.look.gold, 'line-width': ['case', ['==', ['get', 'sel'], 1], 1.5, 1] } });
  // A wide invisible line under each route, to click or drop on it.
  map.addLayer({ id: 'xe-supply', type: 'line', source: 'xe', filter: is('supply'), paint: { 'line-color': side, 'line-width': ['case', ['==', ['get', 'sel'], 1], 2.5, 1.5], 'line-dasharray': [4, 2] } });
  map.addLayer({ id: 'xe-supply-hit', type: 'line', source: 'xe', filter: is('supply'), paint: { 'line-color': '#000000', 'line-opacity': 0, 'line-width': 14 } });
  map.addLayer({ id: 'xe-supply-lbl', type: 'symbol', source: 'xe', filter: is('supply'), layout: { 'symbol-placement': 'line-center', 'text-field': ['get', 't'], 'text-font': ['Noto Sans Medium'], 'text-size': 11 },
    paint: { 'text-color': side, 'text-halo-color': EDMAP.look.halo, 'text-halo-width': 1.2 } });
  map.addLayer({ id: 'xe-route-hit', type: 'line', source: 'xe', filter: is('route'), paint: { 'line-color': '#000000', 'line-opacity': 0, 'line-width': 12 } });
  map.addLayer({ id: 'xe-draft', type: 'line', source: 'xe', filter: is('draft'), paint: { 'line-color': EDMAP.look.gold, 'line-width': 1, 'line-dasharray': [3, 2] } });
  map.addLayer({ id: 'xe-draftpt', type: 'circle', source: 'xe', filter: is('draftpt'), paint: { 'circle-radius': 3, 'circle-color': EDMAP.look.gold, 'circle-stroke-color': EDMAP.look.halo, 'circle-stroke-width': 1 } });
  map.addLayer({ id: 'xe-range', type: 'line', source: 'xe', filter: ['==', ['get', 'k'], 'range'], paint: { 'line-color': side, 'line-width': 1, 'line-opacity': 0.7, 'line-dasharray': ['case', ['==', ['get', 'r'], 'weapon'], ['literal', [4, 3]], ['literal', [1, 0]]] } });
  map.addLayer({ id: 'xe-trial', type: 'line', source: 'xe', filter: is('trial'), paint: { 'line-color': side, 'line-width': 1.5, 'line-opacity': 0.8 } });
  map.addLayer({ id: 'xe-base', type: 'circle', source: 'xe', filter: is('base'), paint: { 'circle-radius': ['case', ['==', ['get', 'sel'], 1], 8, 6], 'circle-color': EDMAP.look.halo, 'circle-stroke-color': EDMAP.look.gold, 'circle-stroke-width': ['case', ['==', ['get', 'sel'], 1], 3.5, 2] } });
  map.addLayer({ id: 'xe-units', type: 'circle', source: 'xe', filter: is('unit'),
    paint: { 'circle-radius': ['case', ['==', ['get', 'sel'], 1], 10, 8], 'circle-color': EDMAP.look.halo, 'circle-stroke-color': side, 'circle-stroke-width': ['case', ['==', ['get', 'sel'], 1], 3.5, 2] } });
  const font = ['Noto Sans Medium'];
  map.addLayer({ id: 'xe-glyph', type: 'symbol', source: 'xe', filter: is('unit'), layout: { 'text-field': ['get', 'g'], 'text-font': font, 'text-size': 10, 'text-allow-overlap': true, 'text-ignore-placement': true }, paint: { 'text-color': side } });
  map.addLayer({ id: 'xe-handle', type: 'circle', source: 'xe', filter: is('handle'),
    paint: { 'circle-radius': ['case', ['==', ['get', 'mid'], 1], 3.5, ['match', ['get', 'h'], 'c', 7, 'rot', 6, 5]],
      'circle-color': ['case', ['==', ['get', 'mid'], 1], EDMAP.look.halo, ['match', ['get', 'h'], 'rot', '#f2b84b', '#ffffff']],
      'circle-stroke-color': ['case', ['==', ['get', 'o'], 'route'], EDMAP.look.gold, side], 'circle-stroke-width': ['case', ['==', ['get', 'mid'], 1], 1.5, 2] } });
  map.addLayer({ id: 'xe-labels', type: 'symbol', source: 'xe', filter: ['any', is('unit'), is('base'), is('zone_lbl'), is('theatre')],
    layout: { 'text-field': ['get', 't'], 'text-font': font, 'text-size': 11, 'text-offset': [0, 1.3], 'text-anchor': 'top', 'text-optional': true },
    paint: { 'text-color': ['case', is('base'), EDMAP.look.gold, side], 'text-halo-color': EDMAP.look.halo, 'text-halo-width': 1.2 } });
  // Route names along their line (P, 14/12/2026: the yellow lines were unexplained).
  map.addLayer({ id: 'xe-route-lbl', type: 'symbol', source: 'xe', filter: is('route_lbl'),
    layout: { 'text-field': ['get', 't'], 'text-font': font, 'text-size': 11, 'symbol-placement': 'line-center', 'text-offset': [0, -0.8], 'text-keep-upright': true },
    paint: { 'text-color': EDMAP.look.gold, 'text-halo-color': EDMAP.look.halo, 'text-halo-width': 1.2 } });
}

/** Draws the scenario (`d`), the selection and extra features (range circles, trial tracks). */
function edMapRender(d, sel, extra) {
  EDMAP.last = { d, sel, extra };
  const m = EDMAP.map;
  // Not gated on isStyleLoaded(): it is false while any tile or source loads (and right after
  // the editor's own source is added), which would leave the scenario undrawn.
  if (!m || !m.getSource('xe')) return;
  m.getSource('xe').setData(xeFeatures(d, sel, extra));
}

/** Fits the view on the scenario's units and formations (nothing when none is placed). */
function edMapFit(d) {
  const p = [...(d.unit || []), ...(d.formation || [])].filter((u) => u.lat != null && u.lon != null);
  if (!EDMAP.map || !p.length) return;
  const lons = p.map((u) => u.lon), lats = p.map((u) => u.lat);
  EDMAP.map.fitBounds([[Math.min(...lons), Math.min(...lats)], [Math.max(...lons), Math.max(...lats)]], { padding: 120, maxZoom: 8, duration: 600 });
}

/** What the search box finds in the scenario being edited. */
function xeSearchItems() {
  const d = EDMAP.last && EDMAP.last.d;
  if (!d) return [];
  const at = (x) => x && x.lat != null && x.lon != null;
  return [
    ...(d.unit || []).map((u, i) => [u, i]).filter(([u]) => at(u)).map(([u, i]) => ({ kind: 'unit', name: u.name, platform: u.platform || '', detail: u.side || '', lat: u.lat, lon: u.lon, key: { kind: 'unit', i } })),
    ...(d.formation || []).map((f, i) => [f, i]).filter(([f]) => at(f)).map(([f, i]) => ({ kind: 'formation', name: f.name, lat: f.lat, lon: f.lon, key: { kind: 'formation', i } })),
    ...(d.base || []).map((b, i) => [b, i]).filter(([b]) => at(b)).map(([b, i]) => ({ kind: 'base', name: b.name, lat: b.lat, lon: b.lon, key: { kind: 'base', i } })),
  ];
}

/** Light (`'jour'`) or dark (`'nuit'`) map, with the interface (P, 15/12/2026): the basemap is
 *  restyled and the scenario redrawn on it. */
async function edMapTheme(k) {
  EDMAP.look = xeLook(k);
  const map = EDMAP.map;
  if (!map) return;
  const theme = STORM_THEMES.THEMES[EDMAP.look.map];
  EDMAP.sprite = await xeSprite(theme.base || 'dark');
  map.once('style.load', () => { xeLayers(map); if (EDMAP.last) edMapRender(EDMAP.last.d, EDMAP.last.sel, EDMAP.last.extra); if (EDMAP.night) edMapNight(EDMAP.night.sub, EDMAP.night.on); });
  map.setStyle(xeStyle(EDMAP.geo, theme), { diff: false });
}

/** Starts the map in `el`. `cb`: select(kind, i), move(i, lat, lon, kind), drop(event, lngLat),
 *  place(lngLat) (a click while a catalogue item is armed), view(), context(kind, i, lngLat, x, y)
 *  (right click: 'unit', 'formation', 'base', 'mission' or null for an empty point). */
async function edMapStart(el, cb) {
  EDMAP.cb = cb;
  const tauri = window.STORM_TAURI;
  let geo = null;
  if (tauri) { try { geo = await tauri.core.invoke('geo_info'); } catch (e) { diagLog('error', `geo_info: ${e}`); } }
  if (tauri) maplibregl.addProtocol('pmtiles', new pmtiles.Protocol().tile);
  const { THEMES } = STORM_THEMES;
  const theme = THEMES[EDMAP.look.map];
  EDMAP.geo = geo;
  EDMAP.sprite = await xeSprite(theme.base || 'dark');
  const map = EDMAP.map = new maplibregl.Map({ container: el, style: xeStyle(geo, theme), center: [19.5, 55.5], zoom: 5.5, minZoom: 3,
    maxZoom: 16, maxBounds: [[-30, 25], [60, 75]], attributionControl: false, dragRotate: false, boxZoom: false });
  map.addControl(new maplibregl.NavigationControl({ showCompass: false }), 'top-right');
  map.addControl(new maplibregl.ScaleControl({ unit: 'metric', maxWidth: 140 }), 'bottom-right');
  // Search box (mapsearch.js, shared with STORM): places, the scenario's units, formations and bases, coordinates.
  MAPSEARCH.mount(map, { items: xeSearchItems, lang: () => 'en', pick: (h) => { if (h.key && h.key.kind) EDMAP.cb.select(h.key.kind, h.key.i); } });
  map.on('styleimagemissing', (e) => {
    const sprite = EDMAP.sprite, icon = sprite && sprite.index[e.id];
    if (!icon || map.hasImage(e.id)) return;
    map.addImage(e.id, sprite.ctx.getImageData(icon.x, icon.y, icon.width, icon.height), { pixelRatio: sprite.ratio });
  });
  map.on('load', () => { xeLayers(map); if (EDMAP.last) edMapRender(EDMAP.last.d, EDMAP.last.sel, EDMAP.last.extra); if (EDMAP.night) edMapNight(EDMAP.night.sub, EDMAP.night.on); });
  map.on('moveend', () => EDMAP.cb.view && EDMAP.cb.view());
  // A unit (or an air base) is dragged to move it; a click without moving selects it.
  const grab = (e) => {
    if (e.originalEvent.button !== 0 || EDMAP.drag || EDMAP.draw) return;
    e.preventDefault();
    const p = e.features[0].properties;
    // Lot P18.2: a unit of a multi-selection drags the whole selection; Ctrl+drag duplicates.
    const many = (p.kind || 'unit') === 'unit' && EDMAP.cb.many ? EDMAP.cb.many() : [];
    EDMAP.drag = { i: p.i, kind: p.kind || 'unit', moved: false, at: e.lngLat, from: e.lngLat, group: many.includes(p.i) ? many : [p.i], ctrl: !!(e.originalEvent && (e.originalEvent.ctrlKey || e.originalEvent.metaKey)) };
    map.getCanvas().style.cursor = 'grabbing';
  };
  map.on('mousedown', 'xe-units', grab);
  // Lot P18.3: a handle of the selected mission dragged to move, stretch, reshape or turn it.
  map.on('mousedown', 'xe-handle', (e) => {
    if (e.originalEvent.button !== 0 || EDMAP.drag || EDMAP.draw) return;
    e.preventDefault();
    const p = e.features[0].properties;
    EDMAP.hdrag = { o: p.o || 'mission', i: p.i, h: p.h, from: e.lngLat, at: e.lngLat, moved: false };
    map.getCanvas().style.cursor = 'grabbing';
  });
  map.on('mousemove', (e) => {
    const g = EDMAP.hdrag, L = EDMAP.last;
    if (!g || !L) return;
    g.moved = true; g.at = e.lngLat;
    map.getSource('xe').setData(xeFeatures(xeHandleMoved(L.d, g.o, g.i, g.h, { lat: g.from.lat, lon: g.from.lng }, { lat: e.lngLat.lat, lon: e.lngLat.lng }), L.sel, L.extra));
  });
  map.on('mouseup', () => {
    const g = EDMAP.hdrag;
    if (!g) return;
    EDMAP.hdrag = null;
    map.getCanvas().style.cursor = '';
    if (g.moved) { EDMAP.noClick = Date.now(); EDMAP.cb.handle(g.o, g.i, g.h, g.from, g.at); }
  });
  map.on('mousedown', 'xe-base', grab);
  // Right click (P, 14/12/2026): the menu of what is under the pointer, else of the point.
  map.on('contextmenu', (e) => {
    e.preventDefault();
    if (e.originalEvent) e.originalEvent.preventDefault();
    if (!EDMAP.cb.context) return;
    const hit = (layers) => map.queryRenderedFeatures(e.point, { layers: layers.filter((l) => map.getLayer(l)) })[0];
    const oe = e.originalEvent || {};
    if (EDMAP.draw) { xeDrawUndo(); return; }
    // A point of the selected route: its own menu (remove it).
    const hp = hit(['xe-handle']);
    if (hp && hp.properties.o === 'route' && /^p\d+$/.test(hp.properties.h)) { EDMAP.cb.context('routept', hp.properties.i, e.lngLat, oe.clientX, oe.clientY, Number(hp.properties.h.slice(1))); return; }
    const f = hit(['xe-units']) || hit(['xe-base']);
    const rt = f ? null : hit(['xe-route-hit']);
    if (rt) { EDMAP.cb.context('route', rt.properties.i, e.lngLat, oe.clientX, oe.clientY); return; }
    const z = f ? null : hit(['xe-zone']);
    if (f) EDMAP.cb.context(f.properties.kind || 'unit', f.properties.i, e.lngLat, oe.clientX, oe.clientY);
    else if (z) EDMAP.cb.context('mission', z.properties.i, e.lngLat, oe.clientX, oe.clientY);
    else EDMAP.cb.context(null, null, e.lngLat, oe.clientX, oe.clientY);
  });
  map.getCanvas().addEventListener('contextmenu', (ev) => ev.preventDefault());
  map.on('mousemove', (e) => {
    const g = EDMAP.drag;
    if (!g) return;
    g.moved = true; g.at = e.lngLat; g.ctrl = !!(e.originalEvent && (e.originalEvent.ctrlKey || e.originalEvent.metaKey)) || EDMAP.ctrl;
    const L = EDMAP.last;
    const arr = g.kind === 'formation' ? 'formation' : g.kind === 'base' ? 'base' : 'unit';
    if (L && L.d[arr] && L.d[arr][g.i]) {
      const dla = e.lngLat.lat - g.from.lat, dlo = e.lngLat.lng - g.from.lng;
      const moved = (u, k) => (k === g.i || (arr === 'unit' && g.group.includes(k)) ? { ...u, lat: u.lat + dla, lon: u.lon + dlo } : u);
      // Ctrl held: the originals stay and the copies follow the pointer.
      const list = g.ctrl && arr === 'unit' ? [...L.d.unit, ...g.group.map((k) => moved(L.d.unit[k], k))] : L.d[arr].map((u, k) => (u.lat == null ? u : moved(u, k)));
      const d = { ...L.d, [arr]: list };
      map.getSource('xe').setData(xeFeatures(d, L.sel, L.extra));
    }
  });
  map.on('mouseup', () => {
    const g = EDMAP.drag;
    if (!g) return;
    EDMAP.drag = null;
    map.getCanvas().style.cursor = '';
    if (g.moved) EDMAP.cb.move(g.i, g.at.lat, g.at.lng, g.kind, { group: g.group, ctrl: g.ctrl, dlat: g.at.lat - g.from.lat, dlon: g.at.lng - g.from.lng });
    else EDMAP.cb.select(g.kind, g.i);
  });
  for (const l of ['xe-units', 'xe-base', 'xe-handle']) {
    map.on('mouseenter', l, () => { if (!EDMAP.drag) map.getCanvas().style.cursor = 'pointer'; });
    map.on('mouseleave', l, () => { if (!EDMAP.drag) map.getCanvas().style.cursor = ''; });
  }
  xeGestures(map, el);
  // Route drawing (P, 14/12/2026): the segment follows the pointer; a double click or Enter ends
  // the route, Backspace (or a right click) takes the last point back, Escape gives it up.
  map.on('mousemove', (e) => { if (EDMAP.draw) { EDMAP.draw.at = e.lngLat; xeDrawShow(); } });
  map.on('dblclick', (e) => { if (EDMAP.draw) { e.preventDefault(); xeDrawEnd(true); } });
  window.addEventListener('keydown', (ev) => {
    if (!EDMAP.draw) return;
    if (ev.key === 'Enter') xeDrawEnd(true);
    else if (ev.key === 'Escape') xeDrawEnd(false);
    else if (ev.key === 'Backspace') xeDrawUndo();
    else return;
    ev.preventDefault(); ev.stopImmediatePropagation();
  }, true);
  for (const l of ['xe-route-hit']) {
    map.on('mouseenter', l, () => { if (!EDMAP.drag && !EDMAP.draw) map.getCanvas().style.cursor = 'pointer'; });
    map.on('mouseleave', l, () => { if (!EDMAP.drag && !EDMAP.draw) map.getCanvas().style.cursor = ''; });
  }
  // Ctrl held during a drag (some webviews leave it out of the mouse events).
  window.addEventListener('keydown', (ev) => { if (ev.key === 'Control' || ev.key === 'Meta') EDMAP.ctrl = true; });
  window.addEventListener('keyup', (ev) => { if (ev.key === 'Control' || ev.key === 'Meta') EDMAP.ctrl = false; });
  window.addEventListener('blur', () => { EDMAP.ctrl = false; });
  map.on('click', (e) => {
    // A click that ends a drag (handle, lasso, series) is not a click on the map; a later click
    // is (a drag that ends without a click event must not swallow the next one).
    const late = EDMAP.noClick && Date.now() - EDMAP.noClick < 400;
    EDMAP.noClick = 0;
    if (late) return;
    if (EDMAP.draw) { EDMAP.draw.pts.push([e.lngLat.lat, e.lngLat.lng]); xeDrawShow(); return; }
    const th = map.getLayer('xe-theatre') ? map.queryRenderedFeatures(e.point, { layers: ['xe-theatre'] }) : [];
    if (th.length && EDMAP.cb.theatre) { EDMAP.cb.theatre(th[0].properties.th); return; }
    if (map.queryRenderedFeatures(e.point, { layers: ['xe-units', 'xe-base'] }).length) return;
    if (EDMAP.cb.armed && EDMAP.cb.armed()) { EDMAP.cb.place(e.lngLat); return; }
    const rt = map.queryRenderedFeatures(e.point, { layers: ['xe-route-hit'] });
    if (rt.length) { EDMAP.cb.select('route', rt[0].properties.i); return; }
    const sp = map.queryRenderedFeatures(e.point, { layers: ['xe-supply-hit'] });
    if (sp.length) { EDMAP.cb.select('mission', sp[0].properties.i); return; }
    const z = map.queryRenderedFeatures(e.point, { layers: ['xe-zone'] });
    if (z.length) { EDMAP.cb.select('mission', z[0].properties.i); return; }
    EDMAP.cb.select(null, null);
  });
  // Drag and drop within the window (lot P18.2): catalogue items and units of the order of battle.
  const wanted = (e) => [...(e.dataTransfer && e.dataTransfer.types) || []].some((x) => x === EDCAT_MIME || x === XE_UNIT_MIME);
  // The drop effect must be one the drag allows (units of the order of battle move, catalogue items
  // copy): WebKitGTK refuses the drop otherwise.
  const over = (e) => { if (wanted(e)) { e.preventDefault(); e.dataTransfer.dropEffect = /move/i.test(e.dataTransfer.effectAllowed || '') && !/copy|all/i.test(e.dataTransfer.effectAllowed || '') ? 'move' : 'copy'; } };
  el.addEventListener('dragenter', over);
  el.addEventListener('dragover', over);
  el.addEventListener('drop', (e) => {
    if (!wanted(e)) return;
    e.preventDefault();
    const r = el.getBoundingClientRect();
    EDMAP.cb.drop(e, map.unproject([e.clientX - r.left, e.clientY - r.top]));
  });
  return map;
}

/** A copy of the scenario with a handle of a mission, an objective or a front dragged (the
 *  preview while dragging; the change itself goes through the editor). */
function xeHandleMoved(d, o, i, h, from, to) {
  if (o === 'front') { const w = structuredClone(d.weather); xeDragFront(w.front[i], h, from, to); return { ...d, weather: w }; }
  if (o === 'route') { const r = structuredClone(d.route); xeDragRoute(r[i], h, from, to); return { ...d, route: r }; }
  if (o === 'event') { const ev = structuredClone(d.event); xeDragHandle(ev[i].trigger, h, from, to); return { ...d, event: ev }; }
  const arr = o === 'objective' ? 'objective' : 'mission';
  return { ...d, [arr]: d[arr].map((m, k) => (k === i ? xeDragHandle(structuredClone(m), h, from, to) : m)) };
}

/** Lot P18.4: the night over the map at the start, from the point under the Sun (`sub`, degrees,
 *  `editor_sun`): STORM's shading (darkness from sunset through the three twilights). */
const XE_NIGHT_BOUNDS = [-30, 25, 60, 75];
function edMapNight(sub, on) {
  const map = EDMAP.map;
  EDMAP.night = { sub, on };
  if (!map || !map.getSource('xe')) return;
  if (!sub || !on) { if (map.getLayer('xe-night')) map.setLayoutProperty('xe-night', 'visibility', 'none'); return; }
  const W = 240, H = 200, c = document.createElement('canvas');
  c.width = W; c.height = H;
  const g = c.getContext('2d'), img = g.createImageData(W, H), R = Math.PI / 180;
  const [lo0, la0, lo1, la1] = XE_NIGHT_BOUNDS, merc = (la) => Math.log(Math.tan(Math.PI / 4 + la * R / 2));
  const y0 = merc(la1), y1 = merc(la0);
  for (let j = 0; j < H; j++) {
    const lat = (2 * Math.atan(Math.exp(y0 + (y1 - y0) * (j + 0.5) / H)) - Math.PI / 2) / R;
    for (let i = 0; i < W; i++) {
      const alt = xeSunAlt(sub, lat, lo0 + (lo1 - lo0) * (i + 0.5) / W);
      const a = alt >= 0 ? 0 : Math.min(1, -alt / 18), k = 4 * (j * W + i);
      img.data[k] = 2; img.data[k + 1] = 6; img.data[k + 2] = 22; img.data[k + 3] = Math.round(255 * 0.7 * Math.sqrt(a));
    }
  }
  g.putImageData(img, 0, 0);
  const coords = [[lo0, la1], [lo1, la1], [lo1, la0], [lo0, la0]];
  if (map.getSource('xe-night')) map.getSource('xe-night').updateImage({ url: c.toDataURL(), coordinates: coords });
  else map.addSource('xe-night', { type: 'image', url: c.toDataURL(), coordinates: coords });
  if (!map.getLayer('xe-night')) map.addLayer({ id: 'xe-night', type: 'raster', source: 'xe-night', paint: { 'raster-opacity': 1, 'raster-fade-duration': 0 } }, 'xe-zone');
  map.setLayoutProperty('xe-night', 'visibility', 'visible');
}

/** Lot P18.2: gestures caught before the map pans: Shift+drag draws a lasso that selects the
 *  units inside it (Ctrl+Shift adds to the selection); with a catalogue item armed in series
 *  mode, a drag lays a line of units. Drawn on an SVG over the map. */
function xeGestures(map, el) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('class', 'xe-lasso');
  el.appendChild(svg);
  const line = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
  svg.appendChild(line);
  const onFeature = (pt) => map.queryRenderedFeatures(pt, { layers: ['xe-units', 'xe-base', 'xe-handle'].filter((l) => map.getLayer(l)) }).length > 0;
  el.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || !ev.target || ev.target.tagName !== 'CANVAS') return;
    const r = el.getBoundingClientRect();
    const p0 = [ev.clientX - r.left, ev.clientY - r.top];
    const series = EDMAP.cb.armed && EDMAP.cb.armed() && EDMAP.cb.series && EDMAP.cb.series();
    if (!ev.shiftKey && !series) return;
    if (onFeature(p0)) return;
    ev.stopPropagation(); ev.preventDefault();
    const pts = [p0];
    const add = ev.ctrlKey || ev.metaKey;
    svg.style.display = 'block';
    line.setAttribute('class', series ? 'series' : 'lasso');
    const draw = () => line.setAttribute('points', (series ? [pts[0], pts[pts.length - 1]] : pts).map((p) => p.join(',')).join(' '));
    const mv = (e) => { pts.push([e.clientX - r.left, e.clientY - r.top]); draw(); };
    const up = () => {
      window.removeEventListener('mousemove', mv, true); window.removeEventListener('mouseup', up, true);
      svg.style.display = 'none'; line.setAttribute('points', '');
      const last = pts[pts.length - 1];
      const far = Math.hypot(last[0] - p0[0], last[1] - p0[1]) > 8;
      if (series) {
        EDMAP.noClick = Date.now();
        const a = map.unproject(p0), b = map.unproject(last);
        if (far) EDMAP.cb.placeLine(a, b); else EDMAP.cb.place(a);
        return;
      }
      if (pts.length < 3) return;
      EDMAP.noClick = Date.now();
      const d = EDMAP.last && EDMAP.last.d;
      if (!d) return;
      const hits = [];
      (d.unit || []).forEach((u, i) => { if (u.lat == null) return; const q = map.project([u.lon, u.lat]); if (xeInLasso(pts, q.x, q.y)) hits.push(i); });
      EDMAP.cb.lasso(hits, add);
    };
    window.addEventListener('mousemove', mv, true); window.addEventListener('mouseup', up, true);
  }, true);
}

/** Route drawing (P, 14/12/2026): starts a route at `first` ([lat, lon], optional); `done(pts)`
 *  gets its points when it ends (null when given up). */
function edDrawRoute(done, first) {
  const map = EDMAP.map;
  if (!map) return;
  if (EDMAP.draw) xeDrawEnd(false);
  EDMAP.draw = { pts: first ? [first] : [], at: null, done };
  map.doubleClickZoom.disable();
  map.getCanvas().style.cursor = 'crosshair';
  xeDrawShow();
}
function xeDrawShow() {
  const L = EDMAP.last, m = EDMAP.map;
  if (L && m && m.getSource('xe')) m.getSource('xe').setData(xeFeatures(L.d, L.sel, L.extra));
}
function xeDrawUndo() { if (EDMAP.draw) { EDMAP.draw.pts.pop(); xeDrawShow(); } }
/** Ends the drawing: kept (`keep`) when it has two points at least. */
function xeDrawEnd(keep) {
  const g = EDMAP.draw, map = EDMAP.map;
  if (!g) return;
  EDMAP.draw = null;
  if (map) { map.getCanvas().style.cursor = ''; setTimeout(() => map.doubleClickZoom.enable(), 300); }
  const pts = xeCleanDraft(g.pts);
  xeDrawShow();
  g.done(keep && pts.length >= 2 ? pts : null);
}
/** Whether a route is being drawn. */
const edDrawing = () => !!EDMAP.draw;

/** MIME type of a unit of the order of battle dragged within the window. */
const XE_UNIT_MIME = 'application/x-storm-unit';
