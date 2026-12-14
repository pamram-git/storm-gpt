// STORM Editor — the map (lot P18.1): a minimal version of the map of STORM (main.js): the
// theatre's PMTiles from the geographic data folder through the `storm:` protocol, the Protomaps
// basemap with STORM's map theme, relief and hillshade; on top, the scenario being edited (units,
// air bases, mission and objective zones, routes, range circles). Drops from the catalogue land
// where they are let go (map.unproject); units are dragged to move them.

const EDMAP = { map: null, cb: {}, drag: null, last: null, style: null };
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
    { id: 'sea', type: 'background', paint: { 'background-color': '#12304a' } },
    { id: 'land', type: 'fill', source: 'land', paint: { 'fill-color': '#2c3530' } },
    { id: 'coast', type: 'line', source: 'land', paint: { 'line-color': '#8fa3b5', 'line-width': 0.7 } }];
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
function xeFeatures(d, sel, extra) {
  const f = [];
  const pt = (lon, lat, p) => f.push({ type: 'Feature', properties: p, geometry: { type: 'Point', coordinates: [lon, lat] } });
  (d.mission || []).forEach((m, i) => {
    const z = m.zone;
    if (!z || z.lat == null) return;
    const on = sel && sel.kind === 'mission' && sel.i === i ? 1 : 0;
    const ring = z.polygon && z.polygon.length > 2 ? [...z.polygon.map(([la, lo]) => [lo, la]), [z.polygon[0][1], z.polygon[0][0]]] : edRing(z.lat, z.lon, z.radius_km || 20);
    f.push({ type: 'Feature', properties: { k: 'zone', s: xeSideNo(m.side), i, sel: on, t: m.name }, geometry: { type: 'Polygon', coordinates: [ring] } });
    pt(z.lon, z.lat, { k: 'zone_lbl', s: xeSideNo(m.side), i, sel: on, t: `${m.name} · ${m.kind}` });
  });
  (d.objective || []).forEach((o, i) => {
    const z = o.zone;
    if (!z || z.lat == null) return;
    f.push({ type: 'Feature', properties: { k: 'obj', s: xeSideNo(o.side), i, sel: 0, t: o.name }, geometry: { type: 'LineString', coordinates: edRing(z.lat, z.lon, z.radius_km || 20) } });
  });
  (d.route || []).forEach((r, i) => {
    if ((r.points || []).length > 1) f.push({ type: 'Feature', properties: { k: 'route', s: 2, i, sel: 0, t: r.name }, geometry: { type: 'LineString', coordinates: r.points.map(([la, lo]) => [lo, la]) } });
  });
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
  const side = ['match', ['get', 's'], 1, XE_SIDE_COL[1], 2, XE_SIDE_COL[2], XE_SIDE_COL[0]];
  const is = (k) => ['==', ['get', 'k'], k];
  map.addLayer({ id: 'xe-zone', type: 'fill', source: 'xe', filter: is('zone'), paint: { 'fill-color': side, 'fill-opacity': ['case', ['==', ['get', 'sel'], 1], 0.22, 0.08] } });
  map.addLayer({ id: 'xe-zone-line', type: 'line', source: 'xe', filter: is('zone'), paint: { 'line-color': side, 'line-width': ['case', ['==', ['get', 'sel'], 1], 2.5, 1.2], 'line-dasharray': [3, 2] } });
  map.addLayer({ id: 'xe-obj', type: 'line', source: 'xe', filter: is('obj'), paint: { 'line-color': side, 'line-width': 1.4, 'line-dasharray': [1, 2] } });
  map.addLayer({ id: 'xe-route', type: 'line', source: 'xe', filter: is('route'), paint: { 'line-color': '#d9c27a', 'line-width': 1.6 } });
  map.addLayer({ id: 'xe-range', type: 'line', source: 'xe', filter: ['==', ['get', 'k'], 'range'], paint: { 'line-color': side, 'line-width': 1, 'line-opacity': 0.7, 'line-dasharray': ['case', ['==', ['get', 'r'], 'weapon'], ['literal', [4, 3]], ['literal', [1, 0]]] } });
  map.addLayer({ id: 'xe-trial', type: 'line', source: 'xe', filter: is('trial'), paint: { 'line-color': side, 'line-width': 1.5, 'line-opacity': 0.8 } });
  map.addLayer({ id: 'xe-base', type: 'circle', source: 'xe', filter: is('base'), paint: { 'circle-radius': ['case', ['==', ['get', 'sel'], 1], 8, 6], 'circle-color': '#0d1117', 'circle-stroke-color': '#d9c27a', 'circle-stroke-width': ['case', ['==', ['get', 'sel'], 1], 3.5, 2] } });
  map.addLayer({ id: 'xe-units', type: 'circle', source: 'xe', filter: is('unit'),
    paint: { 'circle-radius': ['case', ['==', ['get', 'sel'], 1], 10, 8], 'circle-color': '#0d1117', 'circle-stroke-color': side, 'circle-stroke-width': ['case', ['==', ['get', 'sel'], 1], 3.5, 2] } });
  const font = ['Noto Sans Medium'];
  map.addLayer({ id: 'xe-glyph', type: 'symbol', source: 'xe', filter: is('unit'), layout: { 'text-field': ['get', 'g'], 'text-font': font, 'text-size': 10, 'text-allow-overlap': true, 'text-ignore-placement': true }, paint: { 'text-color': side } });
  map.addLayer({ id: 'xe-labels', type: 'symbol', source: 'xe', filter: ['any', is('unit'), is('base'), is('zone_lbl')],
    layout: { 'text-field': ['get', 't'], 'text-font': font, 'text-size': 11, 'text-offset': [0, 1.3], 'text-anchor': 'top', 'text-optional': true },
    paint: { 'text-color': ['case', is('base'), '#d9c27a', side], 'text-halo-color': '#0d1117', 'text-halo-width': 1.2 } });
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

/** Starts the map in `el`. `cb`: select(kind, i), move(i, lat, lon, kind), drop(event, lngLat),
 *  place(lngLat) (a click while a catalogue item is armed), view(), context(kind, i, lngLat, x, y)
 *  (right click: 'unit', 'formation', 'base', 'mission' or null for an empty point). */
async function edMapStart(el, cb) {
  EDMAP.cb = cb;
  const tauri = window.STORM_TAURI;
  let geo = null;
  if (tauri) { try { geo = await tauri.core.invoke('geo_info'); } catch (e) { diagLog('error', `geo_info: ${e}`); } }
  if (tauri) maplibregl.addProtocol('pmtiles', new pmtiles.Protocol().tile);
  const { THEMES, DEFAULT_THEME } = STORM_THEMES;
  const theme = THEMES[DEFAULT_THEME];
  const sprite = await xeSprite(theme.base || 'dark');
  const map = EDMAP.map = new maplibregl.Map({ container: el, style: xeStyle(geo, theme), center: [19.5, 55.5], zoom: 5.5, minZoom: 3,
    maxZoom: 16, maxBounds: [[-30, 25], [60, 75]], attributionControl: false, dragRotate: false });
  map.addControl(new maplibregl.NavigationControl({ showCompass: false }), 'top-right');
  map.addControl(new maplibregl.ScaleControl({ unit: 'metric', maxWidth: 140 }), 'bottom-right');
  // Search box (mapsearch.js, shared with STORM): places, the scenario's units, formations and bases, coordinates.
  MAPSEARCH.mount(map, { items: xeSearchItems, lang: () => 'en', pick: (h) => { if (h.key && h.key.kind) EDMAP.cb.select(h.key.kind, h.key.i); } });
  map.on('styleimagemissing', (e) => {
    const icon = sprite && sprite.index[e.id];
    if (!icon || map.hasImage(e.id)) return;
    map.addImage(e.id, sprite.ctx.getImageData(icon.x, icon.y, icon.width, icon.height), { pixelRatio: sprite.ratio });
  });
  map.on('load', () => { xeLayers(map); if (EDMAP.last) edMapRender(EDMAP.last.d, EDMAP.last.sel, EDMAP.last.extra); });
  map.on('moveend', () => EDMAP.cb.view && EDMAP.cb.view());
  // A unit (or an air base) is dragged to move it; a click without moving selects it.
  const grab = (e) => {
    if (e.originalEvent.button !== 0 || EDMAP.drag) return;
    e.preventDefault();
    const p = e.features[0].properties;
    EDMAP.drag = { i: p.i, kind: p.kind || 'unit', moved: false, at: e.lngLat };
    map.getCanvas().style.cursor = 'grabbing';
  };
  map.on('mousedown', 'xe-units', grab);
  map.on('mousedown', 'xe-base', grab);
  // Right click (P, 14/12/2026): the menu of what is under the pointer, else of the point.
  map.on('contextmenu', (e) => {
    e.preventDefault();
    if (e.originalEvent) e.originalEvent.preventDefault();
    if (!EDMAP.cb.context) return;
    const hit = (layers) => map.queryRenderedFeatures(e.point, { layers: layers.filter((l) => map.getLayer(l)) })[0];
    const f = hit(['xe-units']) || hit(['xe-base']);
    const z = f ? null : hit(['xe-zone']);
    const oe = e.originalEvent || {};
    if (f) EDMAP.cb.context(f.properties.kind || 'unit', f.properties.i, e.lngLat, oe.clientX, oe.clientY);
    else if (z) EDMAP.cb.context('mission', z.properties.i, e.lngLat, oe.clientX, oe.clientY);
    else EDMAP.cb.context(null, null, e.lngLat, oe.clientX, oe.clientY);
  });
  map.getCanvas().addEventListener('contextmenu', (ev) => ev.preventDefault());
  map.on('mousemove', (e) => {
    const g = EDMAP.drag;
    if (!g) return;
    g.moved = true; g.at = e.lngLat;
    const L = EDMAP.last;
    const arr = g.kind === 'formation' ? 'formation' : g.kind === 'base' ? 'base' : 'unit';
    if (L && L.d[arr] && L.d[arr][g.i]) {
      const d = { ...L.d, [arr]: L.d[arr].map((u, k) => (k === g.i ? { ...u, lat: e.lngLat.lat, lon: e.lngLat.lng } : u)) };
      map.getSource('xe').setData(xeFeatures(d, L.sel, L.extra));
    }
  });
  map.on('mouseup', () => {
    const g = EDMAP.drag;
    if (!g) return;
    EDMAP.drag = null;
    map.getCanvas().style.cursor = '';
    if (g.moved) EDMAP.cb.move(g.i, g.at.lat, g.at.lng, g.kind); else EDMAP.cb.select(g.kind, g.i);
  });
  for (const l of ['xe-units', 'xe-base']) {
    map.on('mouseenter', l, () => { if (!EDMAP.drag) map.getCanvas().style.cursor = 'pointer'; });
    map.on('mouseleave', l, () => { if (!EDMAP.drag) map.getCanvas().style.cursor = ''; });
  }
  map.on('click', (e) => {
    if (map.queryRenderedFeatures(e.point, { layers: ['xe-units', 'xe-base'] }).length) return;
    if (EDMAP.cb.armed && EDMAP.cb.armed()) { EDMAP.cb.place(e.lngLat); return; }
    const z = map.queryRenderedFeatures(e.point, { layers: ['xe-zone'] });
    if (z.length) { EDMAP.cb.select('mission', z[0].properties.i); return; }
    EDMAP.cb.select(null, null);
  });
  // Drag and drop within the window (lot P18.2): catalogue items and units of the order of battle.
  const wanted = (e) => [...(e.dataTransfer && e.dataTransfer.types) || []].some((x) => x === EDCAT_MIME || x === XE_UNIT_MIME);
  const over = (e) => { if (wanted(e)) { e.preventDefault(); e.dataTransfer.dropEffect = 'copy'; } };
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

/** MIME type of a unit of the order of battle dragged within the window. */
const XE_UNIT_MIME = 'application/x-storm-unit';
