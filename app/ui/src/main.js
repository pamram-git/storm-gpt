// STORM UI — lot P2.6: Baltic map from local PMTiles (Protomaps vector basemap, Copernicus/EMODnet
// relief and bathymetry), hillshade, 2D/3D switch; demo APP-6 symbols until the engine bridge (P2.7).
const tauri = window.__TAURI__;
const BASE = location.href.replace(/[^/]*$/, '');
const status = (t) => { document.getElementById('status').textContent = t; };
// Errors are counted in the header (the developer tools are not open in normal use).
let errors = 0, lastError = '';
function report(what, e) {
  errors += 1; lastError = `${what}: ${(e && (e.message || e.reason || e)) || e}`.slice(0, 160);
  if (new URLSearchParams(location.search).has('debug') || window.STORM_DEBUG) lastError += ' | ' + String(e && e.stack).slice(0, 400);
  const el = document.getElementById('errors');
  el.textContent = `${errors} erreur(s)`;
  el.title = lastError;               // full text on hover, the header stays on one line
  console.error(what, e);
}
window.addEventListener('error', (e) => report('script', e.error || e.message));
window.addEventListener('unhandledrejection', (e) => report('promise', e.reason));

maplibregl.addProtocol('pmtiles', new pmtiles.Protocol().tile);
const local = (rel) => 'pmtiles://' + tauri.core.convertFileSrc(rel, 'storm');

const MILITARY = ['military', 'naval_base', 'airfield'];

// Basemap icons: the sprite atlas is loaded here and handed to MapLibre on demand
// ('styleimagemissing'), because loading it through the style fails in some webviews (WebKitGTK).
const SPRITES = {};
async function loadSprite(name) {
  if (!(name in SPRITES)) SPRITES[name] = await loadSpriteFiles(name);
  return SPRITES[name];
}
async function loadSpriteFiles(name) {
  const ratio = window.devicePixelRatio > 1 ? 2 : 1;
  const suffix = ratio === 2 ? '@2x' : '';
  try {
    const index = await (await fetch(`sprites/${name}${suffix}.json`)).json();
    const img = new Image();
    img.src = `sprites/${name}${suffix}.png`;
    await img.decode();
    const canvas = document.createElement('canvas');
    canvas.width = img.width; canvas.height = img.height;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    ctx.drawImage(img, 0, 0);
    return { index, ctx, ratio };
  } catch (e) {
    console.warn('sprite', e);
    return null;
  }
}

function fallbackStyle() {
  return { version: 8, sources: { land: { type: 'geojson', data: 'land.json' } },
    layers: [
      { id: 'sea', type: 'background', paint: { 'background-color': '#12304a' } },
      { id: 'land', type: 'fill', source: 'land', paint: { 'fill-color': '#3d4a36' } },
      { id: 'coast', type: 'line', source: 'land', paint: { 'line-color': '#8fa3b5', 'line-width': 0.7 } } ] };
}

function theatreStyle(geo, theme) {
  // Projection declared explicitly: MapLibre otherwise has none while a new style loads, and a
  // frame drawn in 3D during that moment fails ("reading 'shaderPreludeCode'").
  const style = { version: 8, projection: { type: 'mercator' }, glyphs: BASE + 'fonts/{fontstack}/{range}.pbf',
    sources: {}, layers: [] };
  let layers;
  if (geo.vector) {
    style.sources.protomaps = { type: 'vector', url: local(geo.vector),
      attribution: '© OpenStreetMap contributors · Protomaps' };
    layers = theme.post(basemaps.layers('protomaps', theme.flavor(basemaps.namedFlavor(theme.base || 'dark')), { lang: 'en' }));
  } else {
    style.sources.land = { type: 'geojson', data: 'land.json' };
    layers = fallbackStyle().layers;
  }
  if (geo.elevation) {
    const dem = { type: 'raster-dem', url: local(geo.elevation), encoding: 'terrarium', tileSize: 256 };
    style.sources.dem = dem;
    style.sources.terrain = { ...dem };          // separate source for the 3D mesh (MapLibre advice)
    const relief = { id: 'relief', type: 'color-relief', source: 'dem', paint: { 'color-relief-color': theme.relief } };
    const shade = { id: 'hillshade', type: 'hillshade', source: 'dem', paint: theme.hill };
    // Order: … land use, water, sea-floor colours, hillshade (land and sea floor), roads, labels.
    const water = layers.findIndex((l) => l.id === 'water');
    layers[water] = { ...layers[water], paint: { ...layers[water].paint, 'fill-color': theme.shallow } };
    layers.splice(water + 1, 0, relief, shade);
  }
  if (geo.landcover) {
    // Land cover (ESA WorldCover) between the relief colours and the hillshade, hidden by default
    // ("storm_" prefix: the Protomaps basemap already has a "landcover" layer).
    style.sources.storm_landcover = { type: 'raster', url: local(geo.landcover), tileSize: 256,
      attribution: 'ESA WorldCover 2021 (CC BY 4.0)' };
    const at = layers.findIndex((l) => l.id === 'hillshade');
    layers.splice(at < 0 ? layers.findIndex((l) => l.id === 'water') + 1 : at, 0,
      { id: 'storm_landcover', type: 'raster', source: 'storm_landcover', layout: { visibility: LANDCOVER.on ? 'visible' : 'none' },
        paint: { 'raster-opacity': theme.landcoverOpacity ?? 0.3, 'raster-resampling': 'nearest' } });
  }
  if (geo.vector) {
    // Military areas (bases, ranges and their danger areas at sea): taken out of the grey "park"
    // fill of the basemap and drawn above the water as a dashed amber outline.
    const park = layers.find((l) => l.id === 'landuse_park');
    if (park) park.filter = park.filter.filter((k) => !MILITARY.includes(k));
    const after = layers.findIndex((l) => l.id === (geo.elevation ? 'hillshade' : 'water')) + 1;
    const military = ['in', ['get', 'kind'], ['literal', MILITARY]];
    layers.splice(after, 0,
      { id: 'military_fill', type: 'fill', source: 'protomaps', 'source-layer': 'landuse', minzoom: 6, filter: military,
        paint: { 'fill-color': theme.military, 'fill-opacity': 0.06 } },
      { id: 'military_line', type: 'line', source: 'protomaps', 'source-layer': 'landuse', minzoom: 6, filter: military,
        paint: { 'line-color': theme.military, 'line-opacity': 0.75, 'line-width': 1, 'line-dasharray': [3, 2] } });
    // Coastline (outline of the water polygons): one line, or a glow plus a sharp line.
    const coastAt = layers.findIndex((l) => l.id === 'military_line') + 1;
    layers.splice(coastAt, 0, ...theme.coast.map((c, i) => ({ id: `coast_${i}`, type: 'line', source: 'protomaps',
      'source-layer': 'water', filter: ['==', '$type', 'Polygon'],
      paint: { 'line-color': c.color, 'line-width': c.width, 'line-opacity': c.opacity, ...(c.blur ? { 'line-blur': c.blur } : {}) } })));
  }
  if (theme.graticule) {
    const g = theme.graticule;
    style.sources.graticule = { type: 'geojson', data: STORM_THEMES.graticule(g.step) };
    const labels = layers.findIndex((l) => l.type === 'symbol');
    layers.splice(labels < 0 ? layers.length : labels, 0,
      { id: 'graticule', type: 'line', source: 'graticule', paint: { 'line-color': g.line, 'line-width': g.width } },
      { id: 'graticule_label', type: 'symbol', source: 'graticule', minzoom: 5,
        layout: { 'symbol-placement': 'line', 'symbol-spacing': 400, 'text-field': ['get', 'label'], 'text-font': ['Noto Sans Regular'],
          'text-size': 10, 'text-letter-spacing': 0.1 },
        paint: { 'text-color': g.text, 'text-halo-color': theme.unitHalo, 'text-halo-width': 1.2 } });
  }
  // Place names more discreet whatever the theme (P's review, 18/11/2026): partly transparent;
  // towns and villages 20 % more so on the dark themes (P's review, 20/11/2026).
  const dark = (theme.base || 'dark') === 'dark';
  for (const l of layers) {
    if (l.type !== 'symbol' || !/^(places_|water_label|earth_label|roads_label)/.test(l.id)) continue;
    const town = /^places_(locality|subplace)/.test(l.id);
    l.paint = { ...l.paint, 'text-opacity': dark && town ? 0.44 : 0.55 };
  }
  style.layers = layers;
  return style;
}

// ---- Engine bridge (lot P2.7) --------------------------------------------------------------
// Frames: see app/src-tauri/src/sim.rs (header 40 bytes, 24 bytes per unit).
const BOX = { justDone: false };
const SIM = { info: null, meta: new Map(), latest: null, applied: 0, frame: null, selected: null,
  formations: new Map(), memberOf: new Map(), selFormation: null, group: [],
  seq: 0, sent: new Map(), latency: null, levels: [] };

function decode(buf) {
  const v = new DataView(buf);
  if (v.getUint32(0, true) !== 0x4d525453) throw new Error('bad frame');
  const f = { frame: v.getUint32(8, true), tick: Number(v.getBigUint64(12, true)), paused: v.getUint8(20) === 1,
    level: v.getUint8(21), downgraded: v.getUint8(22) === 1, achieved: v.getFloat32(24, true),
    lastSeq: v.getUint32(28, true), stepMs: v.getFloat32(32, true), n: v.getUint32(36, true), units: [],
    version: v.getUint32(4, true), god: v.getUint8(23) === 1, contacts: [] };
  let o = 40;
  for (let i = 0; i < f.n; i++, o += 24) {
    f.units.push({ id: v.getUint32(o, true), side: v.getUint8(o + 4), alive: v.getUint8(o + 5) === 1,
      hdg: v.getUint16(o + 6, true) / 100, lat: v.getFloat32(o + 8, true), lon: v.getFloat32(o + 12, true),
      alt: v.getFloat32(o + 16, true), spd: v.getFloat32(o + 20, true) });
  }
  // Frame version 2 (lot P4.10): the player's contacts follow the units.
  if (f.version >= 2 && o + 4 <= buf.byteLength) {
    const nc = v.getUint32(o, true); o += 4;
    const size = f.version >= 3 ? 52 : 36;
    for (let i = 0; i < nc; i++, o += size) {
      const pl = v.getUint32(o + 4, true);
      const c = { contact: v.getUint32(o, true), platform: pl === 0xffffffff ? null : pl, domain: v.getUint8(o + 8),
        cls: v.getUint8(o + 9), by: v.getUint8(o + 10), passive: v.getUint8(o + 11) === 1, lat: v.getFloat32(o + 12, true), lon: v.getFloat32(o + 16, true),
        alt: v.getFloat32(o + 20, true), spd: v.getFloat32(o + 24, true), hdg: v.getUint16(o + 28, true) / 100,
        age: v.getUint16(o + 30, true), error: v.getFloat32(o + 32, true) };
      // Version 3: last bearing (observer, bearing, length of the line).
      if (size === 52) { c.olat = v.getFloat32(o + 36, true); c.olon = v.getFloat32(o + 40, true); c.brg = v.getFloat32(o + 44, true); c.blen = v.getFloat32(o + 48, true); }
      f.contacts.push(c);
    }
  }
  // Version 4 (lot P5.10): munitions in flight, 24 bytes each.
  f.munitions = [];
  if (f.version >= 4 && o + 4 <= buf.byteLength) {
    const nm = v.getUint32(o, true); o += 4;
    for (let i = 0; i < nm; i++, o += 24) {
      f.munitions.push({ id: v.getUint32(o, true), side: v.getUint8(o + 4), kind: v.getUint8(o + 5),
        lat: v.getFloat32(o + 8, true), lon: v.getFloat32(o + 12, true), alt: v.getFloat32(o + 16, true), hdg: v.getUint16(o + 20, true) / 100 });
    }
  }
  return f;
}

// ---- Munitions in flight (lot P5.10) ----------------------------------------------------
const MUN_KIND = ['missile', 'obus', 'roquette', 'bombe', 'torpille', 'leurre', 'munition'];
function munitionFeatures(f) {
  const pts = [], tails = [];
  for (const m of f.munitions || []) {
    pts.push({ type: 'Feature', properties: { own: m.side === 0 ? 1 : 0, k: MUN_KIND[m.kind] || '' }, geometry: { type: 'Point', coordinates: [m.lon, m.lat] } });
    // A short tail behind the munition shows where it goes.
    const back = destination(m.lat, m.lon, (m.hdg + 180) % 360, m.kind === 4 ? 600 : 2500);
    tails.push({ type: 'Feature', properties: { own: m.side === 0 ? 1 : 0 }, geometry: { type: 'LineString', coordinates: [back, [m.lon, m.lat]] } });
  }
  return { points: { type: 'FeatureCollection', features: pts }, tails: { type: 'FeatureCollection', features: tails } };
}
function addMunitions(map) {
  if (map.getSource('munitions')) return;
  const mf = SIM.frame ? munitionFeatures(SIM.frame) : { points: { type: 'FeatureCollection', features: [] }, tails: { type: 'FeatureCollection', features: [] } };
  map.addSource('mun_tails', { type: 'geojson', data: mf.tails });
  map.addSource('munitions', { type: 'geojson', data: mf.points });
  const color = ['case', ['==', ['get', 'own'], 1], '#7fd3ff', '#ff4a4a'];
  map.addLayer({ id: 'mun_tails', type: 'line', source: 'mun_tails', paint: { 'line-color': color, 'line-width': 1.5, 'line-opacity': 0.8 } });
  map.addLayer({ id: 'munitions', type: 'circle', source: 'munitions',
    paint: { 'circle-radius': ['interpolate', ['linear'], ['zoom'], 4, 2, 8, 3.5, 11, 5], 'circle-color': color, 'circle-stroke-color': '#000', 'circle-stroke-width': 0.5 } });
}

// ---- Symbology: APP-6 (2525C via milsymbol) or NTDS (naval tactical display shapes) --------
let SYMBOLOGY = (() => { try { return localStorage.getItem('storm.symbology'); } catch { return null; } })() || 'ntds';   // NTDS by default (decision of P, 18/11/2026)
const NTDS_LINE_DARK = ['#7fd3ff', '#ff4a4a', '#ffd23f'];  // friend, hostile, unknown (air and sea: line symbols)
const NTDS_FILL_DARK = ['#8fd3f5', '#e53935', '#f2c53d'];  // land: filled frames, black glyphs
// The palette in use: the theme may replace it (day theme).
let NTDS_LINE = NTDS_LINE_DARK, NTDS_FILL = NTDS_FILL_DARK;
function setNtdsPalette(theme) { NTDS_LINE = (theme.ntds && theme.ntds.line) || NTDS_LINE_DARK; NTDS_FILL = (theme.ntds && theme.ntds.fill) || NTDS_FILL_DARK; }
const NTDS_DIM = { Air: 'air', Surface: 'sea', Subsurface: 'sub', Ground: 'land', Facility: 'land' };

/// NTDS-style key of a unit: dimension, variant (air: fixed wing or rotary; land: glyph), side.
function ntdsKey(m) {
  const dim = NTDS_DIM[m.domain] || 'land', fn = (m.sidc || '').slice(4, 10), side = m.side === 1 ? 'h' : 'f';
  if (dim === 'air') return `ntds-air-${fn.startsWith('MH') ? 'rot' : 'fix'}-${side}`;
  if (dim !== 'land') return `ntds-${dim}-x-${side}`;
  const has = (...p) => p.some((x) => fn.startsWith(x));
  let g = 'mobile';
  if (m.domain === 'Facility') g = 'inst';
  else if (has('UCDM', 'EWMA')) g = 'sam';
  else if (has('UCD', 'EWA')) g = 'aaa';
  else if (has('ESR', 'UUSR')) g = 'radar';
  else if (has('UCII', 'EVAI')) g = 'mech';
  else if (has('UCI')) g = 'inf';
  else if (has('UCA', 'EVAT', 'EVAA', 'EVAL')) g = 'armor';
  else if (has('UCF', 'EWH', 'EWO', 'EWRR')) g = 'arty';
  else if (has('UCM', 'EWMT', 'UCAA')) g = 'missile';
  const group = fn.startsWith('U') && m.domain !== 'Facility';
  return `ntds-land-${g}${group ? '2' : ''}-${side}`;
}

/// Draws an NTDS-style symbol for a key made by ntdsKey (own drawings, generic shapes).
function ntdsImage(key) {
  const [, dim, variant, side] = key.split('-');
  const hostile = side === 'h' || side === 'u', col = side === 'u' ? 2 : hostile ? 1 : 0, r = 2, n = 32 * r, c = document.createElement('canvas');
  c.width = n; c.height = n;
  const g = c.getContext('2d'), m = n / 2, k = 9 * r;
  const dot = (x, y, rad) => { g.beginPath(); g.arc(x, y, rad, 0, 2 * Math.PI); g.fill(); };
  if (dim !== 'land') {
    g.strokeStyle = g.fillStyle = NTDS_LINE[col]; g.lineWidth = 2.2 * r; g.lineJoin = 'miter';
    g.beginPath();
    if (dim === 'air') {
      if (hostile) { g.moveTo(m - k, m + k * 0.45); g.lineTo(m, m - k * 0.75); g.lineTo(m + k, m + k * 0.45); }
      else g.arc(m, m + k * 0.35, k, Math.PI, 0);
    } else if (dim === 'sub') {
      if (hostile) { g.moveTo(m - k, m - k * 0.45); g.lineTo(m, m + k * 0.75); g.lineTo(m + k, m - k * 0.45); }
      else g.arc(m, m - k * 0.35, k, 0, Math.PI);
    } else if (hostile) {
      g.moveTo(m, m - k); g.lineTo(m + k, m); g.lineTo(m, m + k); g.lineTo(m - k, m); g.closePath();
    } else g.arc(m, m, k * 0.85, 0, 2 * Math.PI);
    g.stroke();
    dot(m, dim === 'air' ? m + 1.5 * r : dim === 'sub' ? m - 1.5 * r : m, 2 * r);
    if (variant === 'rot') {                       // rotor marks either side of the air symbol
      for (const sx of [-1, 1]) {
        g.beginPath(); g.moveTo(m + sx * (k + 1 * r), m - 4 * r); g.lineTo(m + sx * (k + 5 * r), m - 7 * r);
        g.moveTo(m + sx * (k + 1 * r), m - 4 * r); g.lineTo(m + sx * (k + 5 * r), m - 1 * r); g.stroke();
      }
    }
    return { data: g.getImageData(0, 0, n, n), ratio: r };
  }
  // Land: filled frame (rectangle friend, diamond hostile), black outline and glyph.
  const group = variant.endsWith('2'), glyph = group ? variant.slice(0, -1) : variant;
  const w = 11 * r, h = 7.5 * r, d = 11 * r;
  const frame = (grow) => {
    g.beginPath();
    if (hostile) { g.moveTo(m, m - d - grow); g.lineTo(m + d + grow, m); g.lineTo(m, m + d + grow); g.lineTo(m - d - grow, m); g.closePath(); }
    else g.rect(m - w - grow, m - h - grow, 2 * (w + grow), 2 * (h + grow));
  };
  g.fillStyle = NTDS_FILL[col]; g.strokeStyle = '#000'; g.lineWidth = 1.4 * r;
  if (glyph === 'inst') {                          // installation: grid, no frame fill
    g.strokeStyle = NTDS_FILL[col]; g.lineWidth = 1.6 * r;
    const s = 9 * r;
    for (let i = 0; i <= 3; i++) {
      g.beginPath(); g.moveTo(m - s + (i * 2 * s) / 3, m - s); g.lineTo(m - s + (i * 2 * s) / 3, m + s);
      g.moveTo(m - s, m - s + (i * 2 * s) / 3); g.lineTo(m + s, m - s + (i * 2 * s) / 3); g.stroke();
    }
    return { data: g.getImageData(0, 0, n, n), ratio: r };
  }
  if (group) { frame(2.5 * r); g.fill(); g.stroke(); }
  frame(0); g.fill(); g.stroke();
  g.fillStyle = '#000'; g.lineWidth = 1.3 * r;
  const iw = hostile ? 5.5 * r : 7 * r, ih = hostile ? 4 * r : 4.5 * r;
  const line = (...pts) => { g.beginPath(); g.moveTo(pts[0], pts[1]); for (let i = 2; i < pts.length; i += 2) g.lineTo(pts[i], pts[i + 1]); g.stroke(); };
  if (glyph === 'inf' || glyph === 'mech') {
    const x = hostile ? 7 * r : w, y = hostile ? 7 * r : h;
    line(m - x, m - y, m + x, m + y); line(m - x, m + y, m + x, m - y);
  }
  if (glyph === 'armor' || glyph === 'mech') {
    g.beginPath(); g.roundRect(m - iw, m - ih / 1.4, 2 * iw, 2 * ih / 1.4, ih / 1.4); g.stroke();
  }
  if (glyph === 'aaa' || glyph === 'sam') {
    g.beginPath(); g.arc(m, m + ih, iw, Math.PI, 0); g.stroke();
    if (glyph === 'aaa') dot(m, m + 0.5 * r, 1.8 * r);
    else { g.beginPath(); g.moveTo(m - 2.5 * r, m + ih); g.lineTo(m - 2.5 * r, m); g.arc(m, m, 2.5 * r, Math.PI, 0); g.lineTo(m + 2.5 * r, m + ih); g.stroke(); }
  }
  if (glyph === 'radar') {
    g.beginPath(); g.arc(m - iw * 0.6, m + ih * 0.8, iw * 1.1, -Math.PI / 2, 0); g.stroke();
    line(m - 2 * r, m + 3 * r, m + 1 * r, m - 1 * r, m - 0.5 * r, m - 1 * r, m + 3 * r, m - 4.5 * r);
  }
  if (glyph === 'arty') dot(m, m, 2.6 * r);
  if (glyph === 'missile') { g.beginPath(); g.moveTo(m - 3 * r, m + ih); g.lineTo(m - 3 * r, m - 1 * r); g.arc(m, m - 1 * r, 3 * r, Math.PI, 0); g.lineTo(m + 3 * r, m + ih); g.stroke(); }
  if (glyph === 'mobile') { g.font = `bold ${10 * r}px sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText('M', m, m + 0.5 * r); }
  return { data: g.getImageData(0, 0, n, n), ratio: r };
}

/// Course leader: a line from the symbol centre forwards (rotated by heading on the map).
function leaderImage() {
  const r = 2, w = 4 * r, h = 64 * r, c = document.createElement('canvas');
  c.width = w; c.height = h;
  const g = c.getContext('2d');
  g.strokeStyle = '#d7e3ee'; g.lineWidth = 1.4 * r;
  g.beginPath(); g.moveTo(w / 2, 0); g.lineTo(w / 2, h / 2 - 8 * r); g.stroke();
  return { data: g.getImageData(0, 0, w, h), ratio: r };
}

function iconOf(m) {
  return SYMBOLOGY === 'ntds' ? ntdsKey(m) : m.sidc;
}

// ---- Formations (lot P6.10): one symbol of the higher unit below zoom 10 -----------------------
const FORMATION_ZOOM = 10;
const formationsShown = () => SIM.map && SIM.map.getZoom() < FORMATION_ZOOM && SIM.formations.size > 0;

/** Formation symbols: at the centre of the members the player sees (alive). */
function formationFeatures(f) {
  if (!formationsShown()) return { type: 'FeatureCollection', features: [] };
  const acc = new Map();
  for (const u of f.units) {
    const fid = SIM.memberOf.get(u.id);
    if (fid == null || !u.alive) continue;
    const a = acc.get(fid) || { lat: 0, lon: 0, n: 0 };
    a.lat += u.lat; a.lon += u.lon; a.n += 1; acc.set(fid, a);
  }
  const features = [];
  for (const [fid, a] of acc) {
    const fm = SIM.formations.get(fid);
    features.push({ type: 'Feature', id: fid, properties: { fid, s: fm.sidc, n: `${fm.name} (${a.n}/${fm.units.length})` },
      geometry: { type: 'Point', coordinates: [a.lon / a.n, a.lat / a.n] } });
  }
  return { type: 'FeatureCollection', features };
}

function setFormations(info) {
  SIM.formations = new Map((info.formations || []).map((x) => [x.id, x]));
  SIM.memberOf = new Map();
  for (const x of info.formations || []) for (const u of x.units) SIM.memberOf.set(u, x.id);
}

function unitFeatures(f) {
  const hide = formationsShown();
  return { type: 'FeatureCollection', features: f.units.filter((u) => u.alive && !(hide && SIM.memberOf.has(u.id))).map((u) => {
    const m = SIM.meta.get(u.id) || { sidc: 'SUGP------', name: `#${u.id}`, domain: 'Ground', side: u.side };
    return { type: 'Feature', id: u.id, properties: { id: u.id, s: iconOf(m), n: m.name, spd: Math.round(u.spd * 3.6), hdg: u.hdg },
      geometry: { type: 'Point', coordinates: [u.lon, u.lat] } };
  }) };
}

// ---- Contacts of the player's side (lot P4.10) ---------------------------------------------
const DOM_BITS = { 1: 'Air', 2: 'Surface', 4: 'Subsurface', 8: 'Ground' };
const DOM_SIDC = { 1: 'SHAP------', 2: 'SHSP------', 4: 'SHUP------', 8: 'SHGPE-----' };
const CLASS_FR = ['détecté', 'classé', 'identifié'];
const SENSOR_FR = ['radar', 'ESM', 'visuel', 'IR', 'sonar passif', 'sonar actif'];

/** Symbol key of a contact: unknown frame until classified, the domain once classified, the exact
 *  type once identified. */
function contactIcon(c) {
  const pm = c.platform != null && SIM.info && SIM.info.platforms ? SIM.info.platforms[c.platform] : null;
  if (SYMBOLOGY === 'ntds') {
    if (c.cls === 0 || !c.domain) return 'ntds-sea-x-u';
    const m = pm ? { domain: pm.domain, sidc: pm.sidc_hostile, side: 1 } : { domain: DOM_BITS[c.domain] || 'Surface', sidc: DOM_SIDC[c.domain] || '', side: 1 };
    return ntdsKey(m);
  }
  if (c.cls === 0 || !c.domain) return 'SUZP------';
  return pm ? pm.sidc_hostile : (DOM_SIDC[c.domain] || 'SUZP------');
}

/** A point at distance d (m) and bearing b (°) from (lat, lon), on the sphere. */
function destination(lat, lon, b, d) {
  const R = 6371000, p1 = lat * Math.PI / 180, l1 = lon * Math.PI / 180, th = b * Math.PI / 180, dr = d / R;
  const p2 = Math.asin(Math.sin(p1) * Math.cos(dr) + Math.cos(p1) * Math.sin(dr) * Math.cos(th));
  const l2 = l1 + Math.atan2(Math.sin(th) * Math.sin(dr) * Math.cos(p1), Math.cos(dr) - Math.sin(p1) * Math.sin(p2));
  return [l2 * 180 / Math.PI, p2 * 180 / Math.PI];
}

function contactFeatures(f) {
  const pts = [], rings = [], lines = [];
  for (const c of f.contacts) {
    // A contact heard but not located: its bearing line, from the sensor outwards.
    if (c.passive && c.blen > 0) {
      const line = [];
      for (let k = 0; k <= 24; k++) line.push(destination(c.olat, c.olon, c.brg, c.blen * k / 24));
      lines.push({ type: 'Feature', properties: { contact: c.contact, stale: Math.min(1, c.age / 600) }, geometry: { type: 'LineString', coordinates: line } });
    }
    const pm = c.platform != null && SIM.info && SIM.info.platforms ? SIM.info.platforms[c.platform] : null;
    const label = `C${c.contact}${pm ? ' ' + pm.name : ''}${c.passive ? ' (relèvement)' : ''}${c.age > 30 ? ` (${c.age < 120 ? c.age + ' s' : Math.round(c.age / 60) + ' min'})` : ''}`;
    pts.push({ type: 'Feature', id: c.contact, properties: { contact: c.contact, s: contactIcon(c), n: label, hdg: c.hdg, spd: Math.round(c.spd * 3.6),
      stale: Math.min(1, c.age / 600) + (c.passive ? 0.5 : 0) }, geometry: { type: 'Point', coordinates: [c.lon, c.lat] } });
    if (c.error > 200 && !c.passive) {
      const ring = [], R = 6371000, la = c.lat * Math.PI / 180;
      for (let k = 0; k <= 40; k++) {
        const a = 2 * Math.PI * k / 40;
        ring.push([c.lon + (c.error * Math.sin(a) / (R * Math.cos(la))) * 180 / Math.PI, c.lat + (c.error * Math.cos(a) / R) * 180 / Math.PI]);
      }
      rings.push({ type: 'Feature', properties: { cls: c.cls }, geometry: { type: 'Polygon', coordinates: [ring] } });
    }
  }
  return { points: { type: 'FeatureCollection', features: pts }, rings: { type: 'FeatureCollection', features: rings },
    lines: { type: 'FeatureCollection', features: lines } };
}

function addContactImages(map) {
  for (const k of ['SUZP------', ...Object.values(DOM_SIDC), ...Object.values((SIM.info && SIM.info.platforms) || {}).map((p) => p.sidc_hostile)]) {
    if (map.hasImage(k)) continue;
    const c = new ms.Symbol(k, { size: 22 }).asCanvas();
    map.addImage(k, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  const keys = new Set(['ntds-sea-x-u', ...Object.entries(DOM_BITS).map(([b, d]) => ntdsKey({ domain: d, sidc: DOM_SIDC[b], side: 1 })),
    ...Object.values((SIM.info && SIM.info.platforms) || {}).map((p) => ntdsKey({ domain: p.domain, sidc: p.sidc_hostile, side: 1 }))]);
  for (const k of keys) if (!map.hasImage(k)) { const i = ntdsImage(k); map.addImage(k, i.data, { pixelRatio: i.ratio }); }
}

function addContacts(map, theme) {
  addContactImages(map);
  if (map.getSource('contacts')) return;
  const empty = { type: 'FeatureCollection', features: [] };
  const cf = SIM.frame ? contactFeatures(SIM.frame) : { points: empty, rings: empty };
  map.addSource('contact_err', { type: 'geojson', data: cf.rings });
  map.addSource('contact_brg', { type: 'geojson', data: cf.lines || empty });
  map.addSource('contacts', { type: 'geojson', data: cf.points });
  const before = map.getLayer('selected') ? 'selected' : undefined;
  map.addLayer({ id: 'contact_err', type: 'fill', source: 'contact_err', paint: { 'fill-color': '#ff6b5a', 'fill-opacity': 0.07 } }, before);
  map.addLayer({ id: 'contact_err_line', type: 'line', source: 'contact_err', paint: { 'line-color': '#ff8a7a', 'line-width': 0.8, 'line-opacity': 0.6, 'line-dasharray': [2, 2] } }, before);
  map.addLayer({ id: 'contact_brg', type: 'line', source: 'contact_brg',
    paint: { 'line-color': '#ffb347', 'line-width': 1.2, 'line-opacity': ['-', 0.85, ['*', 0.6, ['get', 'stale']]], 'line-dasharray': [6, 3] } }, before);
  map.addLayer({ id: 'contacts', type: 'symbol', source: 'contacts',
    layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.35, 7, 0.6, 10, 1],
      'text-field': ['step', ['zoom'], '', 7, ['get', 'n']], 'text-font': ['Noto Sans Regular'], 'text-size': 10,
      'text-offset': [0, 1.5], 'text-anchor': 'top', 'text-optional': true },
    paint: { 'icon-opacity': ['-', 1, ['*', 0.6, ['get', 'stale']]], 'text-color': '#ffb3a8', 'text-halo-color': theme.unitHalo, 'text-halo-width': 1.2 } });
}

function addImages(map) {
  for (const sidc of new Set([...SIM.meta.values()].map((m) => m.sidc))) {
    if (map.hasImage(sidc)) continue;
    const c = new ms.Symbol(sidc, { size: 22 }).asCanvas();
    map.addImage(sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  for (const fm of SIM.formations.values()) {
    if (map.hasImage(fm.sidc)) continue;
    const c = new ms.Symbol(fm.sidc, { size: 26 }).asCanvas();
    map.addImage(fm.sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  for (const id of new Set([...SIM.meta.values()].map(ntdsKey))) {
    if (!map.hasImage(id)) { const i = ntdsImage(id); map.addImage(id, i.data, { pixelRatio: i.ratio }); }
  }
  if (!map.hasImage('leader')) { const i = leaderImage(); map.addImage('leader', i.data, { pixelRatio: i.ratio }); }
}

function setSymbology(map, value) {
  SYMBOLOGY = value;
  try { localStorage.setItem('storm.symbology', value); } catch { /* storage unavailable */ }
  if (map.getLayer('leaders')) map.setLayoutProperty('leaders', 'visibility', value === 'ntds' ? 'visible' : 'none');
  const src = map.getSource('units');
  if (src && SIM.frame) src.setData(unitFeatures(SIM.frame));
  const cs = map.getSource('contacts');
  if (cs && SIM.frame) cs.setData(contactFeatures(SIM.frame).points);
}

function addUnits(map, theme) {
  addImages(map);
  if (map.getSource('units')) return;
  const empty = { type: 'FeatureCollection', features: [] };
  map.addSource('units', { type: 'geojson', data: SIM.frame ? unitFeatures(SIM.frame) : empty });
  map.addSource('formations', { type: 'geojson', data: SIM.frame ? formationFeatures(SIM.frame) : empty });
  map.addLayer({ id: 'fselected', type: 'circle', source: 'formations', filter: ['==', ['get', 'fid'], SIM.selFormation ?? -1],
    paint: { 'circle-radius': 16, 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-color': '#ffd23f', 'circle-stroke-width': 2 } });
  map.addLayer({ id: 'formations', type: 'symbol', source: 'formations',
    layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.5, 7, 0.8, 10, 1],
      'text-field': ['step', ['zoom'], '', 6, ['get', 'n']], 'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.7], 'text-anchor': 'top', 'text-optional': true,
      'text-transform': theme.unitText.upper ? 'uppercase' : 'none', 'text-letter-spacing': theme.unitText.spacing || 0 },
    paint: { 'text-color': theme.unitText.color, 'text-halo-color': theme.unitHalo, 'text-halo-width': 1.2 } });
  map.addLayer({ id: 'selected', type: 'circle', source: 'units', filter: ['==', ['get', 'id'], SIM.selected ?? -1],
    paint: { 'circle-radius': ['interpolate', ['linear'], ['zoom'], 4, 7, 7, 11, 10, 17], 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-color': '#ffd23f', 'circle-stroke-width': 2 } });
  map.addLayer({ id: 'leaders', type: 'symbol', source: 'units', filter: ['>', ['get', 'spd'], 1],
    layout: { 'icon-image': 'leader', 'icon-rotate': ['get', 'hdg'], 'icon-rotation-alignment': 'map',
      'icon-allow-overlap': true, 'icon-ignore-placement': true, visibility: SYMBOLOGY === 'ntds' ? 'visible' : 'none',
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.35, 7, 0.6, 10, 1] } });
  map.addLayer({ id: 'units', type: 'symbol', source: 'units',
    layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.35, 7, 0.6, 10, 1],
      'text-field': ['step', ['zoom'], '', 8, ['get', 'n']],
      'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.5], 'text-anchor': 'top', 'text-optional': true,
      'text-transform': theme.unitText.upper ? 'uppercase' : 'none', 'text-letter-spacing': theme.unitText.spacing || 0 },
    paint: { 'text-color': theme.unitText.color, 'text-halo-color': theme.unitHalo, 'text-halo-width': 1.2 } });
}

function fmtClock(tick) {
  if (SIM.info && SIM.info.start > 0) {
    // Simulated UTC date and time (lot P3.10).
    const d = new Date((SIM.info.start + tick / 100) * 1000), p2 = (n) => String(n).padStart(2, '0');
    return `${p2(d.getUTCDate())}/${p2(d.getUTCMonth() + 1)}/${d.getUTCFullYear()} ${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}:${p2(d.getUTCSeconds())} Z`;
  }
  const s = Math.floor(tick / 100), d = Math.floor(s / 86400);
  const hh = String(Math.floor(s / 3600) % 24).padStart(2, '0'), mm = String(Math.floor(s / 60) % 60).padStart(2, '0');
  return `J+${d} ${hh}:${mm}:${String(s % 60).padStart(2, '0')}`;
}

function showTime(f) {
  document.getElementById('play').textContent = f.paused ? '▶' : '❚❚';
  document.getElementById('level').textContent = SIM.levels[f.level] || '?';
  document.getElementById('clock').textContent = fmtClock(f.tick);
  const ach = f.paused ? 'pause' : `réel ×${f.achieved < 10 ? f.achieved.toFixed(1) : Math.round(f.achieved)}`;
  document.getElementById('speed').textContent = `${ach} · moteur ${f.stepMs.toFixed(1)} ms/img`;
  if (f.downgraded) {
    const el = document.getElementById('alert');
    el.textContent = 'compression réduite : machine en limite';
    setTimeout(() => { el.textContent = ''; }, 5000);
  }
  document.getElementById('lat').textContent = SIM.latency == null ? '' : `ordre → écran ${Math.round(SIM.latency)} ms`;
  document.getElementById('godflag').textContent = f.god ? 'GOD EYES' : '';
  document.getElementById('god').classList.toggle('on', f.god);
}

async function startSim(map) {
  const info = await tauri.core.invoke('sim_info');
  SIM.info = info;
  SIM.levels = info.levels;
  if (!info.ok) { report('engine', info.message); return; }
  for (const u of info.units) SIM.meta.set(u.id, u);
  setFormations(info);
  const ch = new tauri.core.Channel();
  ch.onmessage = (buf) => { SIM.latest = buf; };
  await tauri.core.invoke('sim_subscribe', { channel: ch });
  const tick = () => {
    // The units layer appears whenever both the style and the engine metadata are ready
    // (whichever comes last), and again after a theme change.
    if (!map.getSource('units')) { try { addUnits(map, STORM_THEMES.THEMES[document.body.dataset.theme]); } catch { /* style not parsed yet */ } }
    if (SIM.latest) {
      const f = decode(SIM.latest instanceof ArrayBuffer ? SIM.latest : new Uint8Array(SIM.latest).buffer);
      SIM.latest = null;
      SIM.frame = f;
      for (const [seq, t0] of SIM.sent) {
        if (f.lastSeq >= seq) { SIM.latency = performance.now() - t0; SIM.sent.delete(seq); }
      }
      const src = map.getSource('units');
      if (src) src.setData(unitFeatures(f));
      const fsrc = map.getSource('formations');
      if (fsrc) fsrc.setData(formationFeatures(f));
      if (!map.getSource('contacts')) { try { addContacts(map, STORM_THEMES.THEMES[document.body.dataset.theme]); } catch { /* style not parsed yet */ } }
      const cf = contactFeatures(f);
      const cs = map.getSource('contacts'), ce = map.getSource('contact_err');
      if (cs) cs.setData(cf.points);
      if (ce) ce.setData(cf.rings);
      const cb = map.getSource('contact_brg');
      if (cb) cb.setData(cf.lines);
      if (!map.getSource('munitions')) { try { addMunitions(map); } catch { /* style not parsed yet */ } }
      const mf = munitionFeatures(f);
      if (map.getSource('munitions')) { map.getSource('munitions').setData(mf.points); map.getSource('mun_tails').setData(mf.tails); }
      refreshContactList(map, f);
      showTime(f);
    }
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);

  const control = (args) => tauri.core.invoke('sim_control', args).catch((e) => report('control', e));
  document.getElementById('play').onclick = () => control({ paused: !(SIM.frame && SIM.frame.paused) });
  document.getElementById('slower').onclick = () => SIM.frame && control({ level: Math.max(0, SIM.frame.level - 1) });
  document.getElementById('faster').onclick = () => SIM.frame && control({ level: Math.min(SIM.levels.length - 1, SIM.frame.level + 1) });
  // Save and load (lot P2, end-of-lot demonstration): STORMSAV files in Documents\STORM\sauvegardes.
  const flash = (t) => { const el = document.getElementById('alert'); el.textContent = t; setTimeout(() => { el.textContent = ''; }, 4000); };
  document.getElementById('save').onclick = async () => {
    try { const r = await tauri.core.invoke('sim_save'); flash(`sauvegardé : ${r.name} (${Math.round(r.bytes / 1024)} Ko)`); }
    catch (e) { report('save', e); }
  };
  const panel = document.getElementById('saves');
  document.getElementById('load').onclick = async () => {
    if (panel.style.display === 'block') { panel.style.display = 'none'; return; }
    const list = await tauri.core.invoke('sim_saves').catch((e) => { report('saves', e); return []; });
    panel.replaceChildren();
    if (!list.length) panel.textContent = 'aucune sauvegarde';
    for (const sv of list) {
      const b = document.createElement('button');
      const when = new Date(sv.modified * 1000).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' });
      b.textContent = `${sv.name.replace('.stormsav', '')} — ${when} — ${Math.round(sv.bytes / 1024)} Ko`;
      b.onclick = async () => {
        panel.style.display = 'none';
        try {
          const info = await tauri.core.invoke('sim_load', { name: sv.name });
          SIM.meta = new Map(info.units.map((u) => [u.id, u]));
          setFormations(info);
          SIM.info = info;
          SIM.sent.clear(); SIM.latency = null;
          select(map, null);
          addImages(map);
          flash(`chargé : ${sv.name}`);
        } catch (e) { report('load', e); }
      };
      panel.appendChild(b);
    }
    panel.style.display = 'block';
  };

  // Captured before MapLibre, which otherwise zooms on + and -.
  window.addEventListener('keydown', (e) => {
    if (e.target.tagName === 'SELECT') return;
    const act = { ' ': 'play', '+': 'faster', '=': 'faster', '-': 'slower', '_': 'slower' }[e.key];
    if (act) { e.preventDefault(); e.stopPropagation(); document.getElementById(act).click(); }
    if (e.key === 'Escape') select(map, null);
  }, true);

  // Selection and orders: click a unit to select it, then click the map to send it there.
  map.on('click', (e) => {
    if (BOX.justDone) { BOX.justDone = false; return; }
    const ctrl = e.originalEvent.ctrlKey || e.originalEvent.metaKey;
    const hit = map.queryRenderedFeatures(e.point, { layers: ['units'] })[0];
    const fh = map.getLayer('formations') && map.queryRenderedFeatures(e.point, { layers: ['formations'] })[0];
    if (ctrl && (hit || fh)) {
      // Ctrl + click: add to the selection, or take out what is already in it.
      const cur = selectionIds(), add = hit ? [hit.properties.id] : SIM.formations.get(fh.properties.fid).units;
      const inside = add.every((id) => cur.includes(id));
      selectGroup(map, inside ? cur.filter((id) => !add.includes(id)) : [...cur, ...add]);
      return;
    }
    if (hit) { select(map, hit.properties.id); return; }
    if (fh) { selectFormation(map, fh.properties.fid); return; }
    const seq = ++SIM.seq;
    if (SIM.group.length) {
      // A group keeps its shape: each unit goes to the point plus its offset from the group's centre.
      const pos = new Map((SIM.frame ? SIM.frame.units : []).filter((u) => u.alive).map((u) => [u.id, u]));
      const ids = SIM.group.filter((id) => pos.has(id));
      if (!ids.length) return;
      const c = ids.reduce((a, id) => [a[0] + pos.get(id).lat / ids.length, a[1] + pos.get(id).lon / ids.length], [0, 0]);
      SIM.sent.set(seq, performance.now());
      for (const id of ids) {
        const u = pos.get(id);
        tauri.core.invoke('sim_order', { seq, unit: id, kind: 'goto', lat: e.lngLat.lat + u.lat - c[0], lon: e.lngLat.lng + u.lon - c[1] }).catch((err) => report('order', err));
      }
      return;
    }
    if (SIM.selFormation != null) {
      const fm = SIM.formations.get(SIM.selFormation);
      if (!fm || fm.side !== 0) return;
      SIM.sent.set(seq, performance.now());
      tauri.core.invoke('sim_order', { seq, unit: SIM.selFormation, kind: 'formation_goto', lat: e.lngLat.lat, lon: e.lngLat.lng })
        .catch((err) => report('order', err));
      return;
    }
    if (SIM.selected == null) return;
    SIM.sent.set(seq, performance.now());
    tauri.core.invoke('sim_order', { seq, unit: SIM.selected, kind: 'goto', lat: e.lngLat.lat, lon: e.lngLat.lng })
      .catch((err) => report('order', err));
  });
  // Shift + drag: box selection of the player's units (MapLibre's own box zoom is turned off).
  map.boxZoom.disable();
  const canvas = map.getCanvasContainer();
  canvas.addEventListener('mousedown', (ev) => {
    if (!ev.shiftKey || ev.button !== 0) return;
    ev.preventDefault(); ev.stopPropagation();
    map.dragPan.disable();
    const r = canvas.getBoundingClientRect(), p0 = [ev.clientX - r.left, ev.clientY - r.top];
    const box = document.createElement('div');
    box.className = 'selbox';
    canvas.appendChild(box);
    const move = (m) => {
      const p1 = [m.clientX - r.left, m.clientY - r.top];
      Object.assign(box.style, { left: `${Math.min(p0[0], p1[0])}px`, top: `${Math.min(p0[1], p1[1])}px`, width: `${Math.abs(p1[0] - p0[0])}px`, height: `${Math.abs(p1[1] - p0[1])}px` });
    };
    const up = (m) => {
      window.removeEventListener('mousemove', move); window.removeEventListener('mouseup', up);
      box.remove(); map.dragPan.enable();
      const p1 = [m.clientX - r.left, m.clientY - r.top];
      if (Math.abs(p1[0] - p0[0]) < 4 && Math.abs(p1[1] - p0[1]) < 4) return;
      const bb = [[Math.min(p0[0], p1[0]), Math.min(p0[1], p1[1])], [Math.max(p0[0], p1[0]), Math.max(p0[1], p1[1])]];
      const layers = ['units', 'formations'].filter((l) => map.getLayer(l));
      const ids = [];
      for (const ft of map.queryRenderedFeatures(bb, { layers })) {
        if (ft.properties.fid != null) ids.push(...SIM.formations.get(ft.properties.fid).units); else ids.push(ft.properties.id);
      }
      BOX.justDone = true;
      setTimeout(() => { BOX.justDone = false; }, 300);
      selectGroup(map, ids);
    };
    window.addEventListener('mousemove', move); window.addEventListener('mouseup', up);
  }, true);
  window.addEventListener('keydown', (e) => {
    // F: from a selected vehicle, select its whole formation.
    if ((e.key === 'f' || e.key === 'F') && SIM.selected != null && SIM.memberOf.has(SIM.selected) && e.target.tagName !== 'INPUT') selectFormation(map, SIM.memberOf.get(SIM.selected));
  });
  map.on('mouseenter', 'formations', () => { map.getCanvas().style.cursor = 'pointer'; });
  map.on('mouseleave', 'formations', () => { map.getCanvas().style.cursor = ''; });
  // Crossing the formation zoom: redraw at once (the next frame may wait while paused).
  map.on('zoomend', () => {
    if (!SIM.frame) return;
    if (map.getSource('units')) map.getSource('units').setData(unitFeatures(SIM.frame));
    if (map.getSource('formations')) map.getSource('formations').setData(formationFeatures(SIM.frame));
  });
  map.on('mouseenter', 'units', () => { map.getCanvas().style.cursor = 'pointer'; });
  map.on('mouseleave', 'units', () => { map.getCanvas().style.cursor = ''; });
  const popup = new maplibregl.Popup({ closeButton: false, closeOnClick: false, offset: 14 });
  map.on('mousemove', 'units', (e) => {
    const p = e.features[0].properties, m = SIM.meta.get(p.id);
    popup.setLngLat(e.lngLat).setHTML(`<b>${m ? m.name : p.id}</b>${m && m.platform && m.platform !== m.name ? ' · ' + m.platform : ''}<br>${m ? ({ Air: 'aérien', Surface: 'surface', Subsurface: 'sous-marin', Ground: 'terrestre', Facility: 'installation' }[m.domain] || m.domain) : ''} · ${m && m.side === 1 ? 'rouge' : 'bleu'} · ${p.spd} km/h`).addTo(map);
  });
  map.on('mouseleave', 'units', () => popup.remove());
  if (info.scenario) status(`${info.scenario} · ${info.units.length} unités`);
  // God eyes (lot P4.10, decision 4): the truth, for checking and debriefing; off by default.
  document.getElementById('god').onclick = () => tauri.core.invoke('sim_god_eyes', { on: !(SIM.frame && SIM.frame.god) }).catch((e) => report('god', e));
  const cpop = new maplibregl.Popup({ closeButton: false, closeOnClick: false, offset: 14 });
  map.on('mousemove', 'contacts', (e) => {
    const p = e.features[0].properties, c = SIM.frame && SIM.frame.contacts.find((x) => x.contact === p.contact);
    if (!c) return;
    const pm = c.platform != null ? SIM.info.platforms[c.platform] : null;
    const by = SENSOR_FR.filter((_, i) => c.by & (1 << i)).join(', ') || 'aucun capteur à l\u2019instant';
    cpop.setLngLat(e.lngLat).setHTML(`<b>Contact C${c.contact}</b> — ${CLASS_FR[c.cls] || ''}${pm ? ' : ' + pm.name : c.domain ? ' : ' + ({ 1: 'aérien', 2: 'surface', 4: 'sous-marin', 8: 'terrestre' }[c.domain] || '') : ''}`
      + (c.passive ? `<br>relèvement ${String(Math.round(c.brg || 0) % 360).padStart(3, '0')}° seul : position inconnue, l'observateur doit manœuvrer`
        : `<br>erreur ± ${c.error < 1000 ? Math.round(c.error) + ' m' : (c.error / 1000).toFixed(1) + ' km'} · ${Math.round(c.spd * 1.94384)} kt · cap ${String(Math.round(c.hdg) % 360).padStart(3, '0')}°`)
      + `<br>${by}${c.age > 0 ? ` · vu il y a ${c.age < 120 ? c.age + ' s' : Math.round(c.age / 60) + ' min'}` : ''}`).addTo(map);
  });
  map.on('mouseleave', 'contacts', () => cpop.remove());
  startEnvironment(map);
  startCard();
  startLog();
  startContactList(map);
  startRanges();
  startNets();
  startAi();
  startOcean(map);
}

/** Group of the player's units (lot P6.10): Shift + drag a box, or Ctrl + click to add or remove. */
function selectGroup(map, ids) {
  ids = [...new Set(ids)].filter((id) => { const m = SIM.meta.get(id); return m && m.side === 0; });
  if (ids.length <= 1) { select(map, ids.length ? ids[0] : null); return; }
  // The whole of one formation: select the formation (one road route, column or line).
  const f0 = SIM.memberOf.get(ids[0]);
  const alive = (id) => !SIM.frame || SIM.frame.units.some((u) => u.id === id && u.alive);
  if (f0 != null && ids.every((id) => SIM.memberOf.get(id) === f0) && SIM.formations.get(f0).units.filter(alive).every((id) => ids.includes(id))) {
    selectFormation(map, f0); return;
  }
  SIM.selected = null; SIM.selFormation = null; SIM.group = ids;
  if (map.getLayer('fselected')) map.setFilter('fselected', ['==', ['get', 'fid'], -1]);
  if (map.getLayer('selected')) map.setFilter('selected', ['in', ['get', 'id'], ['literal', ids]]);
  document.getElementById('sel').textContent = `groupe de ${ids.length} unités — cliquer sur la carte pour l'y envoyer`;
  refreshCard();
}

/** Units of a selection: the group, the formation's members, or the selected unit. */
function selectionIds() {
  if (SIM.group.length) return SIM.group;
  if (SIM.selFormation != null) return (SIM.formations.get(SIM.selFormation) || { units: [] }).units;
  return SIM.selected != null ? [SIM.selected] : [];
}

function selectFormation(map, fid) {
  SIM.group = [];
  SIM.selected = null;
  SIM.selFormation = fid;
  // Its vehicles are ringed when zoomed in (the formation symbol when zoomed out).
  const members = fid == null ? [] : (SIM.formations.get(fid) || { units: [] }).units;
  if (map.getLayer('selected')) map.setFilter('selected', ['in', ['get', 'id'], ['literal', members]]);
  if (map.getLayer('fselected')) map.setFilter('fselected', ['==', ['get', 'fid'], fid ?? -1]);
  const fm = fid == null ? null : SIM.formations.get(fid);
  document.getElementById('sel').textContent = fm ? `formation : ${fm.name}${fm.side === 0 ? ' — cliquer sur la carte pour l\'y envoyer' : ''}` : '';
  refreshCard();
}

function select(map, id) {
  SIM.selFormation = null;
  SIM.group = [];
  if (map.getLayer('fselected')) map.setFilter('fselected', ['==', ['get', 'fid'], -1]);
  SIM.selected = id;
  if (map.getLayer('selected')) map.setFilter('selected', ['==', ['get', 'id'], id ?? -1]);
  const m = id == null ? null : SIM.meta.get(id);
  document.getElementById('sel').textContent = m ? `sélection : ${m.name} — cliquer sur la carte pour l'y envoyer` : '';
  refreshCard();
}

// ---- Environment (lot P3.10): date, Sun and Moon, night shading, weather zones -------------
const ENV = { last: null, night: (() => { try { return localStorage.getItem('storm.night') !== '0'; } catch { return true; } })(),
  weather: (() => { try { return localStorage.getItem('storm.weather') !== '0'; } catch { return true; } })() };
const NIGHT_BOUNDS = [-5, 45, 45, 72];            // lon0, lat0, lon1, lat1: the map's maximum extent
const NIGHT_W = 200, NIGHT_H = 160;
const nightCanvas = document.createElement('canvas');
nightCanvas.width = NIGHT_W; nightCanvas.height = NIGHT_H;

/** Shades the night side: darkness grows from sunset (0°) through civil, nautical and astronomical
 *  twilight (−6°, −12°, −18°). Pixel rows are evenly spaced in Web Mercator, like the map. */
function drawNight(env) {
  const g = nightCanvas.getContext('2d'), img = g.createImageData(NIGHT_W, NIGHT_H), R = Math.PI / 180;
  const [lo0, la0, lo1, la1] = NIGHT_BOUNDS, merc = (la) => Math.log(Math.tan(Math.PI / 4 + la * R / 2));
  const y0 = merc(la1), y1 = merc(la0), ss = Math.sin(env.sun_lat * R), cs = Math.cos(env.sun_lat * R);
  for (let j = 0; j < NIGHT_H; j++) {
    const lat = (2 * Math.atan(Math.exp(y0 + (y1 - y0) * (j + 0.5) / NIGHT_H)) - Math.PI / 2);
    const sl = Math.sin(lat), cl = Math.cos(lat);
    for (let i = 0; i < NIGHT_W; i++) {
      const lon = (lo0 + (lo1 - lo0) * (i + 0.5) / NIGHT_W) * R;
      const alt = Math.asin(sl * ss + cl * cs * Math.cos(lon - env.sun_lon * R)) / R;
      const a = alt >= 0 ? 0 : Math.min(1, -alt / 18);
      const k = 4 * (j * NIGHT_W + i);
      img.data[k] = 2; img.data[k + 1] = 6; img.data[k + 2] = 22; img.data[k + 3] = Math.round(255 * 0.8 * Math.sqrt(a));
    }
  }
  g.putImageData(img, 0, 0);
}

function weatherFeatures(env) {
  const out = [];
  env.zones.forEach((z, i) => {
    const label = `${z.name}\n${[z.precip, `vis. ${(z.visibility / 1000).toFixed(z.visibility < 2000 ? 1 : 0)} km`, `nuages ${Math.round(z.cloud_cover * 8)}/8`].filter(Boolean).join(' · ')}`;
    const snow = z.precip === 'neige' ? 1 : 0, pts = z.ring.slice(0, -1);
    out.push({ type: 'Feature', id: 2 * i, properties: { snow }, geometry: { type: 'Polygon', coordinates: [z.ring] } });
    // One label per zone, at the centre of its outline (a polygon label repeats on every tile).
    const c = pts.reduce((a, p) => [a[0] + p[0] / pts.length, a[1] + p[1] / pts.length], [0, 0]);
    out.push({ type: 'Feature', id: 2 * i + 1, properties: { label }, geometry: { type: 'Point', coordinates: c } });
  });
  return { type: 'FeatureCollection', features: out };
}

/** Weather-layer colours of the current theme. */
const WX = () => (STORM_THEMES.THEMES[document.body.dataset.theme] || {}).weather || {};

function addEnvLayers(map) {
  if (map.getSource('night')) return;
  const [lo0, la0, lo1, la1] = NIGHT_BOUNDS;
  map.addSource('night', { type: 'image', url: nightCanvas.toDataURL(),
    coordinates: [[lo0, la1], [lo1, la1], [lo1, la0], [lo0, la0]] });
  map.addSource('wx', { type: 'geojson', data: ENV.last ? weatherFeatures(ENV.last) : { type: 'FeatureCollection', features: [] } });
  // Below the units: night first, then the weather zones.
  const before = map.getLayer('selected') ? 'selected' : undefined;
  map.addLayer({ id: 'night', type: 'raster', source: 'night', layout: { visibility: ENV.night ? 'visible' : 'none' },
    paint: { 'raster-opacity': 1, 'raster-fade-duration': 0, 'raster-resampling': 'linear' } }, before);
  const vis = ENV.weather ? 'visible' : 'none';
  map.addLayer({ id: 'wx_fill', type: 'fill', source: 'wx', filter: ['==', '$type', 'Polygon'], layout: { visibility: vis },
    paint: { 'fill-color': ['case', ['==', ['get', 'snow'], 1], WX().fill || '#dfefff', '#8fb3d9'], 'fill-opacity': 0.14 } }, before);
  map.addLayer({ id: 'wx_line', type: 'line', source: 'wx', filter: ['==', '$type', 'Polygon'], layout: { visibility: vis },
    paint: { 'line-color': WX().line || '#cfe3ff', 'line-width': 1.2, 'line-dasharray': [4, 3], 'line-opacity': 0.8 } }, before);
  map.addLayer({ id: 'wx_label', type: 'symbol', source: 'wx', filter: ['==', '$type', 'Point'], layout: { visibility: vis, 'text-field': ['get', 'label'],
    'text-font': ['Noto Sans Regular'], 'text-size': 11, 'symbol-placement': 'point', 'text-max-width': 30 },
    paint: { 'text-color': WX().text || '#e6f1ff', 'text-halo-color': WX().halo || '#0b1420', 'text-halo-width': 1.4 } }, before);
}

function showEnv(env) {
  const wind = env.wind_speed > 0.2 ? `vent ${String(Math.round(env.wind_from) % 360).padStart(3, '0')}°/${Math.round(env.wind_speed * 1.94384)} kt` : 'vent calme';
  const vis = env.visibility >= 10000 ? 'vis. 10 km+' : `vis. ${(env.visibility / 1000).toFixed(env.visibility < 2000 ? 1 : 0)} km`;
  const sky = env.sun_alt > -0.833 ? 'jour' : env.sun_alt > -6 ? 'crépuscule civil' : env.sun_alt > -12 ? 'crépuscule nautique' : env.sun_alt > -18 ? 'crépuscule astro.' : 'nuit';
  const moon = env.moon_alt > 0 ? `lune ${Math.round(env.moon_illum * 100)} % à ${Math.round(env.moon_alt)}°` : 'lune couchée';
  document.getElementById('env').textContent =
    `soleil ${env.sun_alt.toFixed(0)}° (${sky}) · ${moon} · ${wind} · ${vis}${env.precip ? ' · ' + env.precip : ''} · ${Math.round(env.temperature)} °C`;
}

function startEnvironment(map) {
  const poll = async () => {
    try {
      const c = map.getCenter();
      const env = await tauri.core.invoke('sim_env', { lat: c.lat, lon: c.lng });
      const changed = !ENV.last || ENV.last.tick !== env.tick;
      ENV.last = env;
      // Not gated on isStyleLoaded(): it stays false while tiles stream in; adding only needs the style itself.
      if (!map.getSource('night')) { try { addEnvLayers(map); } catch { /* style not parsed yet: next poll */ } }
      if (changed || !ENV.drawn) {
        const wx = map.getSource('wx');
        if (wx) wx.setData(weatherFeatures(env));
        drawNight(env); ENV.drawn = true;
        const src = map.getSource('night');
        if (src) src.updateImage({ url: nightCanvas.toDataURL(), coordinates: src.coordinates });
      }
      showEnv(env);
    } catch (e) { report('env', e); }
    setTimeout(poll, 1000);
  };
  map.on('style.load', () => { ENV.drawn = false; });
  poll();
  const toggle = (id, key, layers) => {
    const b = document.getElementById(id);
    b.classList.toggle('on', ENV[key]);
    b.onclick = () => {
      ENV[key] = !ENV[key];
      b.classList.toggle('on', ENV[key]);
      try { localStorage.setItem(`storm.${key}`, ENV[key] ? '1' : '0'); } catch { /* storage unavailable */ }
      for (const l of layers) if (map.getLayer(l)) map.setLayoutProperty(l, 'visibility', ENV[key] ? 'visible' : 'none');
    };
  };
  toggle('night', 'night', ['night']);
  toggle('weather', 'weather', ['wx_fill', 'wx_line', 'wx_label']);
}

// ---- Contact list (lot P4.10, panel P-05) -----------------------------------------------------
const CLIST = { on: (() => { try { return localStorage.getItem('storm.clist') === '1'; } catch { return false; } })(), last: 0, sort: 'contact' };

function refreshContactList(map, f) {
  const el = document.getElementById('contactlist');
  if (!CLIST.on) { el.style.display = 'none'; return; }
  const now = performance.now();
  if (now - CLIST.last < 1000) return;
  CLIST.last = now;
  const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const DOM_FR = { 1: 'air', 2: 'surface', 4: 'sous-marin', 8: 'terrestre' };
  const sensors = (by) => SENSOR_FR.filter((_, i) => by & (1 << i)).join(', ');
  const key = { contact: (c) => c.contact, age: (c) => c.age, error: (c) => c.error, cls: (c) => -c.cls };
  const list = [...f.contacts].sort((a, b) => key[CLIST.sort](a) - key[CLIST.sort](b) || a.contact - b.contact);
  const rows = list.map((c) => {
    const pm = c.platform != null && SIM.info && SIM.info.platforms ? SIM.info.platforms[c.platform] : null;
    const what = pm ? esc(pm.name) : c.cls > 0 && c.domain ? DOM_FR[c.domain] || '?' : 'inconnu';
    const err = c.passive ? 'relèvement' : c.error >= 1000 ? `${(c.error / 1000).toFixed(1)} km` : `${Math.round(c.error)} m`;
    const kin = c.passive || c.spd < 0.5 ? '—' : `${Math.round(c.spd * 1.94384)} kt · ${String(Math.round(c.hdg) % 360).padStart(3, '0')}°`;
    const age = c.age < 5 ? 'actif' : c.age < 120 ? `${c.age} s` : `${Math.round(c.age / 60)} min`;
    return `<tr data-c="${c.contact}" class="c${c.cls}${c.age > 60 ? ' old' : ''}"><td>C${c.contact}</td><td>${what}</td><td>${CLASS_FR[c.cls] || ''}</td>`
      + `<td>${kin}</td><td>${err}</td><td>${esc(sensors(c.by)) || '—'}</td><td>${age}</td></tr>`;
  }).join('');
  const th = (k, t) => `<th data-sort="${k}" class="${CLIST.sort === k ? 'on' : ''}">${t}</th>`;
  el.innerHTML = `<div class="hd"><b>Contacts</b> <span>${f.contacts.length}</span></div><div class="scroll"><table><thead><tr>${th('contact', 'N°')}<th>Type</th>${th('cls', 'Classe')}`
    + `<th>Vitesse · cap</th>${th('error', 'Erreur')}<th>Capteurs</th>${th('age', 'Âge')}</tr></thead><tbody>${rows || '<tr><td colspan="7">Aucun contact</td></tr>'}</tbody></table></div>`;
  el.style.display = 'block';
}

function startContactList(map) {
  const btn = document.getElementById('clist'), el = document.getElementById('contactlist');
  btn.classList.toggle('on', CLIST.on);
  btn.onclick = () => {
    CLIST.on = !CLIST.on;
    btn.classList.toggle('on', CLIST.on);
    try { localStorage.setItem('storm.clist', CLIST.on ? '1' : '0'); } catch { /* storage unavailable */ }
    CLIST.last = 0;
    if (SIM.frame) refreshContactList(map, SIM.frame); else el.style.display = CLIST.on ? 'block' : 'none';
  };
  el.addEventListener('pointerdown', (ev) => {
    const h = ev.target.closest('th[data-sort]');
    if (h) { CLIST.sort = h.dataset.sort; CLIST.last = 0; if (SIM.frame) refreshContactList(map, SIM.frame); return; }
    const r = ev.target.closest('tr[data-c]');
    if (!r || !SIM.frame) return;
    const c = SIM.frame.contacts.find((x) => x.contact === Number(r.dataset.c));
    if (c) map.flyTo({ center: [c.lon, c.lat], zoom: Math.max(map.getZoom(), 8), duration: 600 });
  });
}

// ---- Sensor ranges of the selected unit (lot P4.10) ------------------------------------------
const RANGES = { on: (() => { try { return localStorage.getItem('storm.ranges') === '1'; } catch { return false; } })() };
const RANGE_COLOR = { radar: '#ffd23f', ESM: '#c792ea', visuel: '#9be37a', IR: '#ff9f43', 'sonar actif': '#4fc3f7', 'sonar passif': '#80deea' };
// Weapons (lot P6.10): reds and pinks, apart from the sensors' colours.
const WEAPON_COLOR = { canon: '#ff5252', 'missile antichar': '#ff5fd2', 'canon automatique': '#ff9a9a', mitrailleuse: '#d9a0a0',
  missile: '#ff4040', roquette: '#ff8a65', bombe: '#ff8a65', torpille: '#ff6e9a' };
const DOMAINS = ['air', 'surface', 'sol', 'sous-marin'];
const fmtKm = (r) => (r < 10 ? r.toFixed(1).replace('.', ',') : Math.round(r)) + ' km';

/** Range circles of the selected unit: sensors (dashed), weapons (solid) and the practical
 *  range of direct fire (dotted: a still crew opens fire on its own at a tank seen from the front
 *  with at least 15 % to hit). Each kind keeps its longest circle. */
function rangeFeatures(u) {
  const circles = [], labels = [], legend = [];
  if (!u || !RANGES.on) return { circles, labels, legend };
  const rings = [];
  const best = new Map();
  for (const x of u.sensors) {
    if (!x.on) continue;
    const r = x.r50_km > 0 ? x.r50_km : x.range_km;
    if (r > 0 && (!best.has(x.kind) || best.get(x.kind).r < r)) best.set(x.kind, { r, r50: x.r50_km > 0 });
  }
  for (const [kind, b] of best) rings.push({ k: 's', r: b.r, c: RANGE_COLOR[kind] || '#cccccc', t: `${kind} ${fmtKm(b.r)}${b.r50 ? ' (5 m², 50 %)' : ' (max.)'}` });
  const wbest = new Map();
  const keep = (key, r, c, t, k) => { if (r > 0 && (!wbest.has(key) || wbest.get(key).r < r)) wbest.set(key, { k, r, c, t }); };
  if (u.vehicle) for (const g of u.vehicle.guns) {
    const c = WEAPON_COLOR[g.kind] || '#ff8080';
    keep(g.kind, g.range_km, c, `${g.kind} ${fmtKm(g.range_km)} (max.)`, 'w');
    if (g.practical_km < g.range_km - 0.05) keep(g.kind + ' p', g.practical_km, c, `${g.kind} : tir ${fmtKm(g.practical_km)}`, 'p');
  }
  for (const w of u.weapons || []) {
    const m = Math.max(...w.range_km);
    if (!(m > 0) || w.kind === 'leurre') continue;
    const doms = DOMAINS.filter((_, i) => w.range_km[i] >= m - 1e-6).join(', ');
    keep(w.kind, m, WEAPON_COLOR[w.kind] || '#ff8080', `${w.kind} ${fmtKm(m)} (${doms})`, 'w');
  }
  rings.push(...wbest.values());
  // Labels spread round the circles so that they do not overlap.
  const ANGLES = [0, 35, -35, 70, -70, 105, -105, 140, -140];
  rings.sort((a, b) => a.r - b.r).forEach((g, i) => {
    const ring = [];
    for (let k = 0; k <= 90; k++) ring.push(destination(u.lat, u.lon, k * 4, g.r * 1000));
    circles.push({ type: 'Feature', properties: { c: g.c, k: g.k }, geometry: { type: 'LineString', coordinates: ring } });
    labels.push({ type: 'Feature', properties: { c: g.c, t: g.t }, geometry: { type: 'Point', coordinates: destination(u.lat, u.lon, ANGLES[i % ANGLES.length], g.r * 1000) } });
    legend.push(g);
  });
  return { circles, labels, legend };
}

/** Legend of the circles, bottom right: readable even when a circle leaves the screen. */
function drawRangeLegend(legend) {
  let el = document.getElementById('rangelegend');
  if (!el) { el = document.createElement('div'); el.id = 'rangelegend'; document.body.appendChild(el); }
  if (!legend.length) { el.style.display = 'none'; return; }
  const dash = { s: '4 3', w: '', p: '1 2' };
  el.innerHTML = legend.slice().reverse().map((g) => `<div><svg width="22" height="6"><line x1="0" y1="3" x2="22" y2="3" stroke="${g.c}" stroke-width="1.2" stroke-dasharray="${dash[g.k]}"/></svg> <span style="color:${g.c}">${escHtml(g.t)}</span></div>`).join('');
  el.style.display = 'block';
  // Always just above the distance scale, whatever the height of the controls below it.
  const sc = document.querySelector('.maplibregl-ctrl-bottom-right');
  if (sc) el.style.bottom = `${Math.max(62, window.innerHeight - sc.getBoundingClientRect().top + 6)}px`;
}

function drawRanges(u) {
  const map = SIM.map;
  const rf = rangeFeatures(u);
  drawRangeLegend(rf.legend);
  if (!map || !map.isStyleLoaded || !map.getSource) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  try {
    if (!map.getSource('ranges')) {
      map.addSource('ranges', { type: 'geojson', data: fc(rf.circles) });
      map.addSource('range_labels', { type: 'geojson', data: fc(rf.labels) });
      // Thin lines: sensors dashed, weapons solid, practical range dotted.
      const line = (id, k, dash) => map.addLayer({ id, type: 'line', source: 'ranges', filter: ['==', ['get', 'k'], k],
        paint: { 'line-color': ['get', 'c'], 'line-width': 0.8, 'line-opacity': 0.8, ...(dash ? { 'line-dasharray': dash } : {}) } });
      line('ranges', 's', [4, 3]);
      line('ranges_w', 'w', null);
      line('ranges_p', 'p', [1, 2]);
      map.addLayer({ id: 'range_labels', type: 'symbol', source: 'range_labels',
        layout: { 'text-field': ['get', 't'], 'text-font': ['Noto Sans Regular'], 'text-size': 10.5, 'text-anchor': 'bottom', 'text-allow-overlap': true },
        paint: { 'text-color': ['get', 'c'], 'text-halo-color': '#000000', 'text-halo-width': 1 } });
    } else {
      map.getSource('ranges').setData(fc(rf.circles));
      map.getSource('range_labels').setData(fc(rf.labels));
    }
  } catch { /* style being replaced: redrawn at the next card refresh */ }
}

function startRanges() {
  const btn = document.getElementById('ranges');
  btn.classList.toggle('on', RANGES.on);
  btn.onclick = () => {
    RANGES.on = !RANGES.on;
    btn.classList.toggle('on', RANGES.on);
    try { localStorage.setItem('storm.ranges', RANGES.on ? '1' : '0'); } catch { /* storage unavailable */ }
    if (!RANGES.on) drawRanges(null); else refreshCard();
  };
}

// ---- Communication networks on the map (lot P7.8) ----------------------------------------------
const NETS = { on: (() => { try { return localStorage.getItem('storm.nets') === '1'; } catch { return false; } })(), timer: null };
/** Colour of a link by the quality of the path: voice grey, tactical picture blue, fire control green. */
const NET_Q = ['#8a96a3', '#8a96a3', '#4fb3ff', '#41d17a', '#41d17a', '#41d17a'];

function drawNets(v) {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  const empty = !v;
  const lines = empty ? [] : v.links.map((l) => ({ type: 'Feature', properties: { c: NET_Q[l.q] || NET_Q[1], v: l.q <= 1 ? 1 : 0 }, geometry: { type: 'LineString', coordinates: [l.a, l.b] } }));
  const pts = empty ? [] : [
    ...v.roots.map((p) => ({ type: 'Feature', properties: { k: 'root' }, geometry: { type: 'Point', coordinates: p } })),
    ...v.isolated.map((p) => ({ type: 'Feature', properties: { k: 'iso' }, geometry: { type: 'Point', coordinates: p } })),
    ...v.jammers.map((p) => ({ type: 'Feature', properties: { k: 'jam' }, geometry: { type: 'Point', coordinates: p } })),
  ];
  try {
    if (!map.getSource('nets')) {
      map.addSource('nets', { type: 'geojson', data: fc(lines) });
      map.addSource('net_pts', { type: 'geojson', data: fc(pts) });
      const before = map.getLayer('selected') ? 'selected' : undefined;
      // Data links solid, voice-only paths dashed; thin, under the units.
      map.addLayer({ id: 'nets', type: 'line', source: 'nets', filter: ['==', ['get', 'v'], 0], paint: { 'line-color': ['get', 'c'], 'line-width': 1, 'line-opacity': 0.7 } }, before);
      map.addLayer({ id: 'nets_voice', type: 'line', source: 'nets', filter: ['==', ['get', 'v'], 1], paint: { 'line-color': ['get', 'c'], 'line-width': 1, 'line-opacity': 0.6, 'line-dasharray': [3, 3] } }, before);
      map.addLayer({ id: 'net_pts', type: 'circle', source: 'net_pts', paint: {
        'circle-radius': ['match', ['get', 'k'], 'root', 13, 'jam', 18, 9], 'circle-color': 'rgba(0,0,0,0)',
        'circle-stroke-width': ['match', ['get', 'k'], 'root', 2, 1.2],
        'circle-stroke-color': ['match', ['get', 'k'], 'root', '#ffffff', 'jam', '#ff9d2e', '#ff5a4a'],
        'circle-stroke-opacity': 0.85 } }, before);
    } else {
      map.getSource('nets').setData(fc(lines));
      map.getSource('net_pts').setData(fc(pts));
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
}

function refreshNets() {
  clearTimeout(NETS.timer);
  if (!NETS.on || !tauri) { drawNets(null); return; }
  tauri.core.invoke('sim_networks', { god: !!(SIM.frame && SIM.frame.god) }).then(drawNets).catch((e) => report('nets', e))
    .finally(() => { NETS.timer = setTimeout(refreshNets, 2000); });
}

function startNets() {
  const btn = document.getElementById('nets');
  btn.classList.toggle('on', NETS.on);
  btn.onclick = () => {
    NETS.on = !NETS.on;
    btn.classList.toggle('on', NETS.on);
    try { localStorage.setItem('storm.nets', NETS.on ? '1' : '0'); } catch { /* storage unavailable */ }
    refreshNets();
  };
  refreshNets();
}

// ---- Missions and AI decisions (lot P8.8) ----------------------------------------------------
const AIV = { on: (() => { try { return localStorage.getItem('storm.aiv') === '1'; } catch { return false; } })(), timer: null };
const SIDE_C = ['#4fb3ff', '#ff5a4a'];

/** A circle of `r` metres around (lon, lat) as a polygon ring. */
function ring(lon, lat, r) {
  const pts = [];
  for (let i = 0; i <= 48; i++) {
    const a = (i / 48) * 2 * Math.PI;
    pts.push([lon + (r / 111320 / Math.cos(lat * Math.PI / 180)) * Math.sin(a), lat + (r / 110540) * Math.cos(a)]);
  }
  return pts;
}

function drawAi(v) {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  const zones = v ? v.missions.map((m) => ({ type: 'Feature', properties: { c: SIDE_C[m.side] || '#ccc', t: `${m.label} · ${m.units}` }, geometry: { type: 'Polygon', coordinates: [ring(m.lon, m.lat, m.radius)] } })) : [];
  const labels = v ? v.missions.map((m) => ({ type: 'Feature', properties: { c: SIDE_C[m.side] || '#ccc', t: `${m.name} (${m.units})` }, geometry: { type: 'Point', coordinates: [m.lon, m.lat] } })) : [];
  try {
    if (!map.getSource('ai_zones')) {
      map.addSource('ai_zones', { type: 'geojson', data: fc(zones) });
      map.addSource('ai_labels', { type: 'geojson', data: fc(labels) });
      const before = map.getLayer('selected') ? 'selected' : undefined;
      map.addLayer({ id: 'ai_zones', type: 'line', source: 'ai_zones', paint: { 'line-color': ['get', 'c'], 'line-width': 1, 'line-opacity': 0.75, 'line-dasharray': [2, 2] } }, before);
      map.addLayer({ id: 'ai_labels', type: 'symbol', source: 'ai_labels', layout: { 'text-field': ['get', 't'], 'text-size': 11, 'text-font': ['Noto Sans Regular'], 'text-allow-overlap': false },
        paint: { 'text-color': ['get', 'c'], 'text-halo-color': 'rgba(0,0,0,0.7)', 'text-halo-width': 1 } }, before);
    } else {
      map.getSource('ai_zones').setData(fc(zones));
      map.getSource('ai_labels').setData(fc(labels));
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
  const el = document.getElementById('ailog');
  if (!v || !v.decisions.length) { el.style.display = 'none'; return; }
  const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const rows = v.decisions.slice().reverse().map((d) => `<div class="l ${d.level}"><span>${fmtClock(d.tick).replace(/^J\+\d+ /, '')} ${d.side === 0 ? 'bleu' : 'rouge'}</span> ${esc(d.text)}</div>`).join('');
  el.innerHTML = `<div class="hd"><b>Décisions de l'IA</b></div><div class="scroll">${rows}</div>`;
  el.style.display = 'block';
}

function refreshAi() {
  clearTimeout(AIV.timer);
  if (!AIV.on || !tauri) { drawAi(null); return; }
  tauri.core.invoke('sim_ai', { god: !!(SIM.frame && SIM.frame.god) }).then(drawAi).catch((e) => report('ai', e))
    .finally(() => { AIV.timer = setTimeout(refreshAi, 2000); });
}

function startAi() {
  const btn = document.getElementById('aiv');
  btn.classList.toggle('on', AIV.on);
  btn.onclick = () => {
    AIV.on = !AIV.on;
    btn.classList.toggle('on', AIV.on);
    try { localStorage.setItem('storm.aiv', AIV.on ? '1' : '0'); } catch { /* storage unavailable */ }
    refreshAi();
  };
  refreshAi();
}

// ---- Unit card (lot P3.10) ------------------------------------------------------------------
const CARD = { timer: null, pending: new Map(), last: null };

const escHtml = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const ROE_BUTTONS = [['armes libres', 'Libres'], ['armes restreintes', 'Restreintes'], ['armes tenues', 'Tenues']];

/** Card of a formation or a group (lot P6.10): vehicles alive by type, orders to all. */
function formationCard(el) {
  const fm = SIM.group.length ? { name: `Groupe de ${SIM.group.length} unités`, echelon: 'sélection', side: 0, units: SIM.group, group: true }
    : SIM.formations.get(SIM.selFormation);
  if (!fm) { el.style.display = 'none'; return; }
  const seen = new Map((SIM.frame ? SIM.frame.units : []).map((u) => [u.id, u]));
  const by = new Map();
  let alive = 0, moving = 0;
  for (const id of fm.units) {
    const u = seen.get(id), m = SIM.meta.get(id);
    const k = m ? m.platform : '?';
    const r = by.get(k) || { n: 0, alive: 0 };
    r.n += 1;
    if (u && u.alive) { r.alive += 1; alive += 1; if (u.spd > 1) moving += 1; }
    by.set(k, r);
  }
  const own = fm.side === 0;
  const list = [...by].map(([k, r]) => `<li class="${r.alive ? 'on' : 'off'}">${escHtml(k)} <i>${r.alive}/${r.n}</i></li>`).join('');
  const orders = own ? `<div class="emcon">${ROE_BUTTONS.map(([k, t]) => `<button data-froe="${k}">${t}</button>`).join('')}</div>`
    + `<div class="emcon"><button data-fstop="1">Arrêter</button><button data-fsmoke="1">Fumigènes</button></div>`
    + (fm.group ? '<div class="hint">Cliquer sur la carte pour envoyer le groupe : chaque unité garde sa place dans le dispositif. Maj + glisser pour un autre groupe, Ctrl + clic pour ajouter ou retirer.</div>'
      : '<div class="hint">Cliquer sur la carte pour envoyer la formation : itinéraire routier commun en colonne, ou en ligne en terrain libre.</div>') : '';
  el.innerHTML = `<div class="hd"><b>${escHtml(fm.name)}</b> <span>${fm.echelon}</span><span class="side s${fm.side}">${fm.side === 1 ? 'rouge' : 'bleu'}</span></div>${orders}`
    + `<table><tr><th>Véhicules</th><td>${alive} / ${fm.units.length}${moving ? ` · ${moving} en mouvement` : ''}</td></tr>`
    + `<tr><th>Composition</th><td><ul class="sensors">${list}</ul></td></tr></table>`;
  el.style.display = 'block';
}

/** Rows of a combat vehicle (lot P6.10): armour by face, protection, fire control, rounds. */
function vehicleRows(v, own, row) {
  const F = ['caisse av.', 'caisse fl.', 'caisse ar.', 'tour. av.', 'tour. fl.', 'tour. ar.', 'toit'];
  row('Classe', v.class);
  const cells = F.map((f, i) => `<tr><td>${f}</td><td>${v.ke[i]}</td><td>${v.ce[i]}</td></tr>`).join('');
  row('Blindage', `<table class="armour"><tr><td></td><td>flèche</td><td>ch. creuse</td></tr>${cells}</table><i class="unit">mm équivalent acier</i>`);
  if (v.era) row('Réactif', `${escHtml(v.era)} · ${v.bricks} briques${v.era_in_armour ? ' (comprises dans le blindage)' : ''}`);
  if (v.aps) row('Protection active', `${v.aps} · ${v.aps_shots} charge${v.aps_shots > 1 ? 's' : ''}`);
  row('Fumigènes', `${v.smoke} salve${v.smoke > 1 ? 's' : ''}${own && v.smoke > 0 ? ' <button class="mini" data-smoke="1">Tirer</button>' : ''}`);
  row('Conduite de tir', `${escHtml(v.sights)} · qualité ${v.fire_control}/100`);
  row('Équipage', `${v.crew - Math.min(v.crew, v.crew_lost)} / ${v.crew}`);
  if (v.damage.length || v.hits) row('État', `${v.hits} coup${v.hits > 1 ? 's' : ''} reçu${v.hits > 1 ? 's' : ''}${v.damage.length ? ' · ' + v.damage.map(escHtml).join(' · ') : ''}`);
  if (v.guns.length) {
    const rounds = (g) => g.kind === 'missile antichar' ? `${g.he + g.ap + g.heat + g.sabot} missiles`
      : [[g.sabot, 'flèche'], [g.ap, 'perf.'], [g.heat, 'ch. creuse'], [g.he, 'expl.']].filter(([n]) => n > 0).map(([n, k]) => `${n} ${k}`).join(' · ') || 'vide';
    row('Tir direct', `<ul class="sensors weapons">${v.guns.map((g) => `<li class="${g.ready ? 'on' : 'off'}" title="${escHtml(g.kind)} · ${g.range_km.toFixed(1)} km">${escHtml(g.name)} <i>${rounds(g)}</i></li>`).join('')}</ul>`);
  }
}

async function refreshCard() {
  const el = document.getElementById('card');
  clearTimeout(CARD.timer);
  if ((SIM.selFormation != null || SIM.group.length) && tauri) { formationCard(el); CARD.timer = setTimeout(refreshCard, 500); drawRanges(null); return; }
  if (SIM.selected == null || !tauri) { el.style.display = 'none'; drawRanges(null); return; }
  try {
    const u = await tauri.core.invoke('sim_unit', { id: SIM.selected });
    const m = SIM.meta.get(SIM.selected);
    if (!u || !m) { el.style.display = 'none'; drawRanges(null); return; }
    drawRanges(u.alive ? u : null);
    const kt = u.spd * 1.94384, rows = [];
    const row = (k, v) => rows.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    row('Type', `${escHtml(u.category)}${u.nations ? ' · ' + escHtml(u.nations) : ''}`);
    row('Tâche', u.task);
    row('Position', `${u.lat.toFixed(3)}° N ${u.lon.toFixed(3)}° E`);
    if (u.kind === 'air') row('Altitude', `${Math.round(u.alt).toLocaleString('fr-FR')} m · FL${String(Math.max(0, Math.round(u.alt / 30.48))).padStart(3, '0')}${Math.abs(u.vs) > 1 ? ` · ${u.vs > 0 ? '↑' : '↓'} ${Math.round(Math.abs(u.vs) * 196.85)} ft/min` : ''}`);
    else if (u.kind === 'sea' && u.alt < -1) row('Immersion', `${Math.round(-u.alt)} m`);
    row('Vitesse', `${Math.round(kt)} kt · ${Math.round(u.spd * 3.6)} km/h`);
    row('Cap', `${String(Math.round(u.hdg) % 360).padStart(3, '0')}°`);
    let gauge = '';
    if (u.fuel_max > 0) {
      const f = Math.max(0, Math.min(1, u.fuel / u.fuel_max)), b = u.bingo > 0 ? Math.min(1, u.bingo / u.fuel_max) : 0;
      const cls = b > 0 && f <= b ? 'low' : f < 0.25 ? 'warn' : '';
      gauge = `<div class="gauge ${cls}"><div class="fill" style="width:${(100 * f).toFixed(1)}%"></div>${b > 0 ? `<div class="bingo" style="left:${(100 * b).toFixed(1)}%" title="bingo"></div>` : ''}</div>`;
      row('Carburant', `${Math.round(u.fuel).toLocaleString('fr-FR')} / ${Math.round(u.fuel_max).toLocaleString('fr-FR')} kg (${Math.round(100 * f)} %)${b > 0 ? ` · bingo ${Math.round(u.bingo).toLocaleString('fr-FR')} kg` : ''}`);
    }
    if (u.battery_max > 0) row('Batterie', `${Math.round(100 * u.battery / u.battery_max)} %`);
    // Emissions (lot P4.8): the player's own units take an order; others only show their state.
    let emcon = '';
    if (u.sensors.length) {
      const LEVELS = [['silence', 'Silence'], ['navigation', 'Nav.'], ['radars', 'Radars'], ['tout actif', 'Tout actif']];
      // An order given is shown as pending until the engine applies it (at the next tick: on
      // resume when paused).
      const want = CARD.pending.get(SIM.selected);
      if (want === u.emcon) CARD.pending.delete(SIM.selected);
      const pending = CARD.pending.get(SIM.selected);
      const note = pending ? `<div class="note">${SIM.frame && SIM.frame.paused ? 'ordre en attente : appliqué à la reprise du temps' : 'ordre envoyé…'}</div>` : '';
      emcon = m.side === 0 && u.alive
        ? `<div class="emcon">${LEVELS.map(([k, t]) => `<button data-emcon="${k}" class="${pending === k ? 'pending' : !pending && u.emcon === k ? 'on' : ''}">${t}</button>`).join('')}</div>${note}`
        : '';
      if (!emcon) row('Émissions', u.emcon);
      const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
      const list = u.sensors.map((x) => `<li class="${x.on ? (x.emits ? 'emit' : 'on') : 'off'}" title="${esc(x.kind)} · ${Math.round(x.range_km)} km">${esc(x.name)} <i>${esc(x.kind)}</i></li>`).join('');
      row('Capteurs', `<ul class="sensors">${list}</ul>`);
    }
    // Lot P5.10: rules of engagement, jamming, damage, weapons with a fire button.
    const own = m.side === 0 && u.alive;
    const escH = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
    let roe = '';
    if ((u.weapons && u.weapons.length) || (u.vehicle && u.vehicle.guns.length)) {
      const R = [['armes libres', 'Libres'], ['armes restreintes', 'Restreintes'], ['armes tenues', 'Tenues']];
      roe = own ? `<div class="emcon roe">${R.map(([k, t]) => `<button data-roe="${k}" class="${u.roe === k ? 'on' : ''}">${t}</button>`).join('')}</div>` : '';
      if (!own) row('Règles', u.roe);
    }
    if (u.formation) row('Formation', `${escH(u.formation[1])} <button class="mini" data-selform="${u.formation[0]}">Sélectionner</button>`);
    if (u.vehicle) vehicleRows(u.vehicle, own, row);
    // Lot P7.8: place in the side's network, means, radio silence.
    if (u.comms) {
      const c = u.comms;
      const st = c.state === 'relié'
        ? (c.is_root ? 'relié · racine du réseau' : `relié · ${escH(c.quality)} · ${Math.round(c.delay_s)} s${c.via ? ` · par ${escH(c.via)}` : ''}`)
        : escH(c.state);
      const btn = own ? ` <button class="mini" data-radio="${c.silent ? 'off' : 'on'}">${c.silent ? 'Émettre' : 'Silence radio'}</button>` : '';
      row('Réseau', `${st}${btn}`);
      if (c.delays !== 'aucun') row('Délais d\'ordres', escH(c.delays));
      const km = (r) => r > 0 ? `${Math.round(r)} km` : 'sans limite';
      const means = c.means.filter((x) => x.role !== 'liaison d\'arme').map((x) => `<li class="on" title="${escH(x.role)} · ${km(x.range_km)} · ${escH(x.quality)} · ${Math.round(x.delay_s)} s par relais${x.jam_resistant ? ' · résiste au brouillage' : ''}${x.relay ? ' · relais' : ''}">${escH(x.name)} <i>${escH(x.role)}${x.relay ? ' · relais' : ''}</i></li>`).join('');
      if (means) row('Communications', `<ul class="sensors">${means}</ul>`);
    }
    if (u.jamming != null) row('Brouillage', own ? `<button class="mini" data-jam="${u.jamming ? 'off' : 'on'}">${u.jamming ? 'en marche — arrêter' : 'arrêté — mettre en marche'}</button>` : (u.jamming ? 'en marche' : 'arrêté'));
    if (u.damage) {
      const d = u.damage;
      row('Dégâts', `${Math.round(100 * d.lost)} %${d.fires ? ` · incendie (${d.fires} zone${d.fires > 1 ? 's' : ''})` : ''}${d.flooding > 0.005 ? ` · envahissement ${Math.round(100 * d.flooding)} %` : ''}`);
      if (d.systems.length) row('Avaries', `<ul class="sensors">${d.systems.map((x) => `<li class="off">${escH(x)}</li>`).join('')}</ul>`);
    }
    if (u.weapons && u.weapons.length) {
      const km = (r) => { const m2 = Math.max(...r); return m2 > 0 ? `${Math.round(m2)} km` : ''; };
      const list = u.weapons.filter((w) => w.kind !== 'leurre' || w.ready + w.reserve > 0).map((w) => {
        const canFire = own && !w.out && w.ready > 0 && w.kind !== 'leurre' && Math.max(...w.range_km) > 0;
        return `<li class="${w.out ? 'off' : w.ready > 0 ? 'on' : 'off'}" title="${escH(w.kind)} · ${km(w.range_km)}">${canFire ? `<button class="mini" data-fire="${w.launcher}">Tirer</button> ` : ''}${escH(w.name)} <i>${w.ready}${w.reserve ? `+${w.reserve}` : ''}${w.busy ? ' · salve' : ''}${w.out ? ' · hors service' : ''}</i></li>`;
      }).join('');
      row('Armement', `<ul class="sensors weapons">${list}</ul>`);
    }
    CARD.last = u;
    el.innerHTML = `<div class="hd"><b>${m.name}</b> <span>${m.platform || ''}</span><span class="side s${m.side}">${m.side === 1 ? 'rouge' : 'bleu'}</span></div>${gauge}${emcon}${roe}<table>${rows.join('')}</table>`;
    el.style.display = 'block';
  } catch (e) { report('card', e); }
  CARD.timer = setTimeout(refreshCard, 500);
}

function startCard() {
  // Emission orders from the unit card (one listener: the card is redrawn twice a second).
  // pointerdown, not click: the card is redrawn twice a second, and a button replaced between
  // the press and the release never receives the click.
  document.getElementById('card').addEventListener('pointerdown', (ev) => {
    const order = (args, what) => {
      const seq = ++SIM.seq;
      SIM.sent.set(seq, performance.now());
      return tauri.core.invoke('sim_order', { seq, unit: SIM.selected, ...args }).then(() => refreshCard()).catch((err) => report(what, err));
    };
    const fo = (args, what) => {
      const seq = ++SIM.seq;
      SIM.sent.set(seq, performance.now());
      return tauri.core.invoke('sim_order', { seq, unit: SIM.selFormation, ...args }).catch((err) => report(what, err));
    };
    const fr = ev.target.closest('button[data-froe]'), fs = ev.target.closest('button[data-fstop]'), fk = ev.target.closest('button[data-fsmoke]');
    if ((fr || fs || fk) && SIM.group.length && tauri) {
      ev.preventDefault(); ev.stopPropagation();
      const seq = ++SIM.seq;
      SIM.sent.set(seq, performance.now());
      for (const unit of SIM.group) {
        const args = fr ? { kind: 'roe', level: fr.dataset.froe } : fs ? { kind: 'stop' } : { kind: 'smoke' };
        tauri.core.invoke('sim_order', { seq, unit, ...args }).catch(() => { /* units without smoke refuse it */ });
      }
      return;
    }
    if ((fr || fs || fk) && SIM.selFormation != null && tauri) {
      ev.preventDefault(); ev.stopPropagation();
      if (fr) fo({ kind: 'formation_roe', level: fr.dataset.froe }, 'roe');
      if (fs) fo({ kind: 'formation_stop' }, 'stop');
      if (fk) fo({ kind: 'formation_smoke' }, 'smoke');
      return;
    }
    const sf = ev.target.closest('button[data-selform]');
    if (sf) { ev.preventDefault(); ev.stopPropagation(); selectFormation(SIM.map, Number(sf.dataset.selform)); return; }
    const sm = ev.target.closest('button[data-smoke]');
    if (sm && SIM.selected != null && tauri) {
      ev.preventDefault(); ev.stopPropagation();
      const seq = ++SIM.seq;
      SIM.sent.set(seq, performance.now());
      tauri.core.invoke('sim_order', { seq, unit: SIM.selected, kind: 'smoke' }).then(() => refreshCard()).catch((err) => report('smoke', err));
      return;
    }
    const r = ev.target.closest('button[data-roe]'), j = ev.target.closest('button[data-jam]'), fb = ev.target.closest('button[data-fire]');
    const rd = ev.target.closest('button[data-radio]');
    if (rd && SIM.selected != null && tauri) { ev.preventDefault(); ev.stopPropagation(); order({ kind: 'radio', level: rd.dataset.radio }, 'radio'); return; }
    if ((r || j || fb) && SIM.selected != null && tauri) {
      ev.preventDefault(); ev.stopPropagation();
      if (r) order({ kind: 'roe', level: r.dataset.roe }, 'roe');
      if (j) order({ kind: 'jam', level: j.dataset.jam }, 'jam');
      if (fb) openFirePanel(Number(fb.dataset.fire), ev);
      return;
    }
    const b = ev.target.closest('button[data-emcon]');
    if (!b || SIM.selected == null || !tauri) return;
    ev.preventDefault();
    ev.stopPropagation();
    const seq = ++SIM.seq, unit = SIM.selected, level = b.dataset.emcon;
    SIM.sent.set(seq, performance.now());
    CARD.pending.set(unit, level);
    tauri.core.invoke('sim_order', { seq, unit, kind: 'emcon', level })
      .then(() => refreshCard()).catch((err) => { CARD.pending.delete(unit); report('emcon', err); });
  });
}

// ---- Fire order (lot P5.10): choose a contact within the weapon's reach ----------------------
function haversineKm(a, b) {
  const R = Math.PI / 180, dl = (b.lat - a.lat) * R, dn = (b.lon - a.lon) * R;
  const h = Math.sin(dl / 2) ** 2 + Math.cos(a.lat * R) * Math.cos(b.lat * R) * Math.sin(dn / 2) ** 2;
  return 12742 * Math.asin(Math.sqrt(h));
}
function openFirePanel(launcher, ev) {
  const el = document.getElementById('firepanel'), u = CARD.last;
  if (!u || !SIM.frame) return;
  const w = u.weapons.find((x) => x.launcher === launcher);
  if (!w) return;
  const DOMI = { 1: 0, 2: 1, 8: 2, 4: 3 };
  const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const list = SIM.frame.contacts.filter((c) => !c.passive).map((c) => {
    const dk = c.domain ? DOMI[c.domain] : null;
    const reach = dk != null ? w.range_km[dk] : Math.max(...w.range_km);
    return { c, d: haversineKm(u, c), reach };
  }).filter((x) => x.reach > 0).sort((a, b) => a.d - b.d);
  const rows = list.map(({ c, d, reach }) => {
    const pm = c.platform != null && SIM.info && SIM.info.platforms ? SIM.info.platforms[c.platform] : null;
    const what = pm ? pm.name : CLASS_FR[c.cls] || '';
    const ok = d <= reach;
    return `<tr class="${ok ? '' : 'far'}"><td>C${c.contact}</td><td>${esc(what)}</td><td>${d.toFixed(0)} km</td><td>${ok ? `<button class="mini" data-c="${c.contact}" data-n="1">1</button> <button class="mini" data-c="${c.contact}" data-n="2">2</button> <button class="mini" data-c="${c.contact}" data-n="4">4</button>` : 'hors de portée'}</td></tr>`;
  }).join('');
  el.innerHTML = `<div class="hd"><b>Tirer : ${esc(w.name)}</b> <span>${w.ready} prêt${w.ready > 1 ? 's' : ''}</span> <button class="mini close">✕</button></div>`
    + `<table>${rows || '<tr><td>Aucun contact à portée de cette arme.</td></tr>'}</table><div class="note">Le tir obéit aux règles d'engagement : en « restreintes », seul un contact identifié peut être visé.</div>`;
  el.style.display = 'block';
  el.style.left = `${Math.max(10, ev.clientX - 380)}px`;
  el.style.top = `${Math.min(window.innerHeight - 200, ev.clientY)}px`;
  el.onpointerdown = (e2) => {
    if (e2.target.closest('.close')) { el.style.display = 'none'; return; }
    const b = e2.target.closest('button[data-c]');
    if (!b || SIM.selected == null) return;
    const seq = ++SIM.seq;
    SIM.sent.set(seq, performance.now());
    tauri.core.invoke('sim_order', { seq, unit: SIM.selected, kind: 'fire', launcher, contact: Number(b.dataset.c), salvo: Number(b.dataset.n) })
      .then(() => { el.style.display = 'none'; refreshCard(); }).catch((err) => report('fire', err));
  };
}

// ---- Engagement log (lot P5.10) -------------------------------------------------------------
const ELOG = { on: (() => { try { return localStorage.getItem('storm.elog') === '1'; } catch { return false; } })(), timer: null };
async function refreshLog() {
  const el = document.getElementById('englog');
  clearTimeout(ELOG.timer);
  if (!ELOG.on || !tauri) { el.style.display = 'none'; return; }
  try {
    const lines = await tauri.core.invoke('sim_log', { god: !!(SIM.frame && SIM.frame.god), max: 60 });
    const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
    const rows = lines.slice().reverse().map((l) => `<div class="l ${l.kind}${l.own ? ' own' : ''}"><span>${fmtClock(l.tick).replace(/^J\+\d+ /, '')}</span> ${esc(l.text)}</div>`).join('');
    el.innerHTML = `<div class="hd"><b>Engagements</b> <span>${lines.length}</span></div><div class="scroll">${rows || '<div class="l">Aucun engagement</div>'}</div>`;
    el.style.display = 'block';
  } catch (e) { report('log', e); }
  ELOG.timer = setTimeout(refreshLog, 1000);
}
function startLog() {
  const btn = document.getElementById('elog');
  btn.classList.toggle('on', ELOG.on);
  btn.onclick = () => {
    ELOG.on = !ELOG.on;
    btn.classList.toggle('on', ELOG.on);
    try { localStorage.setItem('storm.elog', ELOG.on ? '1' : '0'); } catch { /* storage unavailable */ }
    refreshLog();
  };
  refreshLog();
}

// ---- Ocean (lot P3.10): sound-speed profile on a right click at sea -------------------------
function profileSvg(p) {
  const W = 230, H = 190, L = 38, B = 26, T = 8, Rr = 10, pts = p.points;
  const dmax = Math.max(10, pts[pts.length - 1][0]);
  const cs = pts.map((q) => q[1]), cmin = Math.floor(Math.min(...cs) - 1), cmax = Math.ceil(Math.max(...cs) + 1);
  const x = (c) => L + (W - L - Rr) * (c - cmin) / (cmax - cmin), y = (d) => T + (H - T - B) * d / dmax;
  const line = pts.map((q, i) => `${i ? 'L' : 'M'}${x(q[1]).toFixed(1)},${y(q[0]).toFixed(1)}`).join('');
  const ticksD = [0, dmax / 2, dmax].map((d) => `<text x="${L - 4}" y="${y(d) + 4}" text-anchor="end">${Math.round(d)}</text><line x1="${L}" x2="${W - Rr}" y1="${y(d)}" y2="${y(d)}" class="grid"/>`).join('');
  const ticksC = [cmin, (cmin + cmax) / 2, cmax].map((c) => `<text x="${x(c)}" y="${H - B + 14}" text-anchor="middle">${Math.round(c)}</text>`).join('');
  return `<svg width="${W}" height="${H}" class="prof">${ticksD}${ticksC}<path d="${line}"/>`
    + `<text x="${W - Rr}" y="${H - 2}" text-anchor="end">c (m/s)</text><text x="2" y="${T + 4}">m</text></svg>`;
}

/** Degrees and decimal minutes, e.g. 54°21,456′ N. */
function dm(v, pos, neg) {
  const a = Math.abs(v), d = Math.floor(a), m = (a - d) * 60;
  return `${d}°${m.toFixed(3).padStart(6, '0').replace('.', ',')}′ ${v >= 0 ? pos : neg}`;
}

const COMPASS = ['N', 'NE', 'E', 'SE', 'S', 'SO', 'O', 'NO'];

/** Right click on land: elevation, cover, slope, going across country, nearest road. */
function terrainHtml(t, ll) {
  const where = `<span class="dim">${dm(ll.lat, 'N', 'S')} · ${dm(ll.lng, 'E', 'O')}</span>`;
  if (!t.ok) return `<b>Terrain</b><br>${where}<br>Pas de données terrestres (dossier géographique incomplet).`;
  const n = (x) => Math.round(x).toLocaleString('fr-FR');
  const rows = [];
  const water = t.cover === 'water';
  rows.push(water ? `niveau de l'eau ${n(t.elevation)} m` : `altitude ${n(t.elevation)} m${t.bare ? ' (sol nu)' : ' (relief de surface)'}`);
  const above = t.surface - t.elevation;
  if (t.bare && above >= 2) rows.push(`sommet des arbres ou des toits ${n(t.surface)} m (+${n(above)} m)`);
  rows.push(`sol : <b>${t.cover_name}</b>${t.obstacle > 0 ? ` · obstacle à la vue ${n(t.obstacle)} m` : ''}`);
  if (!water && t.cover !== 'unknown') {
    rows.push(`pente ${t.slope < 1 ? '< 1' : n(t.slope)} %${t.slope >= 1 ? ` vers le ${COMPASS[Math.round(t.aspect / 45) % 8]}` : ''}`);
    const g = (x) => (x <= 0 ? 'infranchissable' : `${n(x)} %`);
    rows.push(`tout-terrain : chenillés ${g(t.going_tracked)} · roues ${g(t.going_wheeled)} <span class="dim">de la vitesse sur route</span>`);
  }
  if (water) rows.push('eau (lac, lagune, rivière) : franchissable seulement par un pont ou un gué de moins de 50 m');
  if (t.road) {
    const r = t.road;
    let txt = `${r.bridge ? 'pont sur ' : ''}${r.class} à ${n(r.distance)} m`;
    if (r.bridge) txt += r.limit_t ? ` · charge limite ${n(r.limit_t)} t` : ' · tout véhicule';
    if (r.destroyed) txt += ' · <b>détruit</b>';
    rows.push(txt);
  } else rows.push('aucune route à moins de 500 m');
  return `<b>Terrain</b><br>${where}<br>${rows.join('<br>')}`;
}

function startOcean(map) {
  const MONTHS = ['janvier', 'février', 'mars', 'avril', 'mai', 'juin', 'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'];
  const pop = new maplibregl.Popup({ closeButton: true, closeOnClick: true, maxWidth: '280px', className: 'ocean' });
  map.on('contextmenu', async (e) => {
    e.preventDefault();
    try {
      const p = await tauri.core.invoke('ocean_profile', { lat: e.lngLat.lat, lon: e.lngLat.lng });
      let html;
      if (!p.points.length) html = terrainHtml(await tauri.core.invoke('terrain_info', { lat: e.lngLat.lat, lon: e.lngLat.lng }), e.lngLat);
      else {
        const s = p.points[0], deep = p.points[p.points.length - 1];
        const min = p.points.reduce((a, q) => (q[1] < a[1] ? q : a));
        html = `<b>Célérité du son — ${MONTHS[p.month - 1]}</b><br>${profileSvg(p)}<br>`
          + `surface ${s[1].toFixed(1)} m/s · ${s[2].toFixed(1)} °C · fond ${Math.round(deep[0])} m<br>`
          + `minimum ${min[1].toFixed(1)} m/s à ${Math.round(min[0])} m`;
      }
      pop.setLngLat(e.lngLat).setHTML(html).addTo(map);
    } catch (err) { report('ocean', err); }
  });
}

/** Land-cover layer switch, kept across theme changes and sessions. */
const LANDCOVER = { on: (() => { try { return localStorage.getItem('storm.landcover') === '1'; } catch { return false; } })() };

async function start() {
  let geo = { root: '', elevation: null, vector: null, landcover: null };
  if (tauri) {
    try { geo = await tauri.core.invoke('geo_info'); } catch (e) { report('geo_info', e); }
  }
  const { THEMES } = STORM_THEMES;
  let themeKey = geo.theme || (() => { try { return localStorage.getItem('storm.theme'); } catch { return null; } })() || 'modern';
  if (!THEMES[themeKey]) themeKey = 'modern';
  const select = document.getElementById('theme');
  for (const [k, t] of Object.entries(THEMES)) select.add(new Option(t.label, k, false, k === themeKey));
  document.body.dataset.theme = themeKey;
  setNtdsPalette(THEMES[themeKey]);
  const style = tauri ? theatreStyle(geo, THEMES[themeKey]) : fallbackStyle();
  await Promise.all(['dark', 'light'].map(loadSprite));   // both ready before any theme switch
  let sprite = await loadSprite(THEMES[themeKey].base || 'dark');
  const map = SIM.map = new maplibregl.Map({ container: 'map', style, center: [20.5, 56.6], zoom: 5.4, minZoom: 3.5,
    maxZoom: 16, maxPitch: 75, maxBounds: [[-5, 45], [45, 72]], attributionControl: false });
  map.addControl(new maplibregl.NavigationControl({ visualizePitch: true }), 'top-right');
  map.addControl(new maplibregl.ScaleControl({ unit: 'metric', maxWidth: 140 }), 'bottom-right');
  map.on('styleimagemissing', (e) => {
    const icon = sprite && sprite.index[e.id];
    if (!icon || map.hasImage(e.id)) return;
    map.addImage(e.id, sprite.ctx.getImageData(icon.x, icon.y, icon.width, icon.height), { pixelRatio: sprite.ratio });
  });
  map.on('style.load', () => { if (SIM.meta.size || !tauri) addUnits(map, THEMES[themeKey]); if (tauri && ENV.last) addEnvLayers(map); if (tauri && SIM.info) { try { addContacts(map, THEMES[themeKey]); } catch { /* next frame */ } } });
  if (tauri) startSim(map).catch((e) => report('engine', e));
  if (geo.symbology) SYMBOLOGY = geo.symbology;
  const symb = document.getElementById('symbology');
  for (const [k, l] of [['app6', 'APP-6'], ['ntds', 'NTDS']]) symb.add(new Option(l, k, false, k === SYMBOLOGY));
  symb.onchange = () => setSymbology(map, symb.value);
  select.onchange = () => {
    themeKey = select.value;
    document.body.dataset.theme = themeKey;
    setNtdsPalette(THEMES[themeKey]);
    try { localStorage.setItem('storm.theme', themeKey); } catch { /* storage unavailable */ }
    if (!tauri) return;
    // The basemap icons follow the theme's flavor (dark or light).
    sprite = SPRITES[THEMES[themeKey].base || 'dark'] || sprite;
    loadSprite(THEMES[themeKey].base || 'dark').then((sp) => { if (sp) sprite = sp; });
    // Leave 3D while the style is replaced (the terrain belongs to the old style), then restore it.
    const was3d = !!map.getTerrain();
    if (was3d) map.setTerrain(null);
    map.setStyle(theatreStyle(geo, THEMES[themeKey]), { diff: false });
    if (was3d) map.once('style.load', () => map.setTerrain({ source: 'terrain', exaggeration: 1.5 }));
  };
  map.on('error', (e) => report(`map${e.sourceId ? ' [' + e.sourceId + ']' : ''}${e.error && e.error.url ? ' ' + e.error.url : ''}`, e.error || e));
  map.on('idle', () => { document.getElementById('zoom').textContent = `z ${map.getZoom().toFixed(1)}`; });

  const missing = [!geo.vector && 'vector basemap', !geo.elevation && 'elevation'].filter(Boolean);
  status(tauri ? (missing.length ? `geo data in ${geo.root}: missing ${missing.join(', ')}` : `theatre: Baltic · data ${geo.root}`)
    : 'browser preview: coastlines only');

  const lc = document.getElementById('landcover');
  lc.disabled = !geo.landcover;
  lc.classList.toggle('on', LANDCOVER.on);
  lc.onclick = () => {
    LANDCOVER.on = !LANDCOVER.on;
    lc.classList.toggle('on', LANDCOVER.on);
    try { localStorage.setItem('storm.landcover', LANDCOVER.on ? '1' : '0'); } catch { /* storage unavailable */ }
    if (map.getLayer('storm_landcover')) map.setLayoutProperty('storm_landcover', 'visibility', LANDCOVER.on ? 'visible' : 'none');
  };

  const btn = document.getElementById('view3d');
  btn.disabled = !geo.elevation;
  btn.onclick = () => {
    if (map.getTerrain()) {
      map.setTerrain(null);
      map.easeTo({ pitch: 0, bearing: 0, duration: 800 });
      btn.textContent = '3D';
    } else {
      map.setTerrain({ source: 'terrain', exaggeration: 1.5 });
      map.easeTo({ pitch: 60, duration: 800 });
      btn.textContent = '2D';
    }
  };
  window.stormMap = map;   // for diagnosis from the developer tools
}

async function engineCheck() {
  if (!tauri) { document.getElementById('ver').textContent = 'engine: not available (browser preview)'; return; }
  const r = await tauri.core.invoke('engine_check');
  document.getElementById('ver').textContent = `${r.version} · hash ${r.hash}`;
}

start();
engineCheck();
