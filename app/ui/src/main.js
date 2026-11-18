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
async function loadSprite(name) {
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
    layers = theme.post(basemaps.layers('protomaps', theme.flavor(basemaps.namedFlavor('dark')), { lang: 'en' }));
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
        paint: { 'raster-opacity': theme.landcoverOpacity ?? 0.45, 'raster-resampling': 'nearest' } });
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
  style.layers = layers;
  return style;
}

// ---- Engine bridge (lot P2.7) --------------------------------------------------------------
// Frames: see app/src-tauri/src/sim.rs (header 40 bytes, 24 bytes per unit).
const SIM = { info: null, meta: new Map(), latest: null, applied: 0, frame: null, selected: null,
  seq: 0, sent: new Map(), latency: null, levels: [] };

function decode(buf) {
  const v = new DataView(buf);
  if (v.getUint32(0, true) !== 0x4d525453) throw new Error('bad frame');
  const f = { frame: v.getUint32(8, true), tick: Number(v.getBigUint64(12, true)), paused: v.getUint8(20) === 1,
    level: v.getUint8(21), downgraded: v.getUint8(22) === 1, achieved: v.getFloat32(24, true),
    lastSeq: v.getUint32(28, true), stepMs: v.getFloat32(32, true), n: v.getUint32(36, true), units: [] };
  for (let i = 0, o = 40; i < f.n; i++, o += 24) {
    f.units.push({ id: v.getUint32(o, true), side: v.getUint8(o + 4), alive: v.getUint8(o + 5) === 1,
      hdg: v.getUint16(o + 6, true) / 100, lat: v.getFloat32(o + 8, true), lon: v.getFloat32(o + 12, true),
      alt: v.getFloat32(o + 16, true), spd: v.getFloat32(o + 20, true) });
  }
  return f;
}

// ---- Symbology: APP-6 (2525C via milsymbol) or NTDS (naval tactical display shapes) --------
let SYMBOLOGY = (() => { try { return localStorage.getItem('storm.symbology'); } catch { return null; } })() || 'ntds';   // NTDS by default (decision of P, 18/11/2026)
const NTDS_LINE = ['#7fd3ff', '#ff4a4a'];            // friend, hostile (air and sea: line symbols)
const NTDS_FILL = ['#8fd3f5', '#e53935'];            // land: filled frames, black glyphs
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
  const hostile = side === 'h', r = 2, n = 32 * r, c = document.createElement('canvas');
  c.width = n; c.height = n;
  const g = c.getContext('2d'), m = n / 2, k = 9 * r;
  const dot = (x, y, rad) => { g.beginPath(); g.arc(x, y, rad, 0, 2 * Math.PI); g.fill(); };
  if (dim !== 'land') {
    g.strokeStyle = g.fillStyle = NTDS_LINE[hostile ? 1 : 0]; g.lineWidth = 2.2 * r; g.lineJoin = 'miter';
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
  g.fillStyle = NTDS_FILL[hostile ? 1 : 0]; g.strokeStyle = '#000'; g.lineWidth = 1.4 * r;
  if (glyph === 'inst') {                          // installation: grid, no frame fill
    g.strokeStyle = NTDS_FILL[hostile ? 1 : 0]; g.lineWidth = 1.6 * r;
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

function unitFeatures(f) {
  return { type: 'FeatureCollection', features: f.units.filter((u) => u.alive).map((u) => {
    const m = SIM.meta.get(u.id) || { sidc: 'SUGP------', name: `#${u.id}`, domain: 'Ground', side: u.side };
    return { type: 'Feature', id: u.id, properties: { id: u.id, s: iconOf(m), n: m.name, spd: Math.round(u.spd * 3.6), hdg: u.hdg },
      geometry: { type: 'Point', coordinates: [u.lon, u.lat] } };
  }) };
}

function addImages(map) {
  for (const sidc of new Set([...SIM.meta.values()].map((m) => m.sidc))) {
    if (map.hasImage(sidc)) continue;
    const c = new ms.Symbol(sidc, { size: 22 }).asCanvas();
    map.addImage(sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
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
}

function addUnits(map, theme) {
  addImages(map);
  if (map.getSource('units')) return;
  const empty = { type: 'FeatureCollection', features: [] };
  map.addSource('units', { type: 'geojson', data: SIM.frame ? unitFeatures(SIM.frame) : empty });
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
}

async function startSim(map) {
  const info = await tauri.core.invoke('sim_info');
  SIM.info = info;
  SIM.levels = info.levels;
  if (!info.ok) { report('engine', info.message); return; }
  for (const u of info.units) SIM.meta.set(u.id, u);
  const ch = new tauri.core.Channel();
  ch.onmessage = (buf) => { SIM.latest = buf; };
  await tauri.core.invoke('sim_subscribe', { channel: ch });
  const tick = () => {
    // The units layer appears whenever both the style and the engine metadata are ready
    // (whichever comes last), and again after a theme change.
    if (!map.getSource('units') && map.isStyleLoaded()) addUnits(map, STORM_THEMES.THEMES[document.body.dataset.theme]);
    if (SIM.latest) {
      const f = decode(SIM.latest instanceof ArrayBuffer ? SIM.latest : new Uint8Array(SIM.latest).buffer);
      SIM.latest = null;
      SIM.frame = f;
      for (const [seq, t0] of SIM.sent) {
        if (f.lastSeq >= seq) { SIM.latency = performance.now() - t0; SIM.sent.delete(seq); }
      }
      const src = map.getSource('units');
      if (src) src.setData(unitFeatures(f));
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
    const hit = map.queryRenderedFeatures(e.point, { layers: ['units'] })[0];
    if (hit) { select(map, hit.properties.id); return; }
    if (SIM.selected == null) return;
    const seq = ++SIM.seq;
    SIM.sent.set(seq, performance.now());
    tauri.core.invoke('sim_order', { seq, unit: SIM.selected, kind: 'goto', lat: e.lngLat.lat, lon: e.lngLat.lng })
      .catch((err) => report('order', err));
  });
  map.on('mouseenter', 'units', () => { map.getCanvas().style.cursor = 'pointer'; });
  map.on('mouseleave', 'units', () => { map.getCanvas().style.cursor = ''; });
  const popup = new maplibregl.Popup({ closeButton: false, closeOnClick: false, offset: 14 });
  map.on('mousemove', 'units', (e) => {
    const p = e.features[0].properties, m = SIM.meta.get(p.id);
    popup.setLngLat(e.lngLat).setHTML(`<b>${m ? m.name : p.id}</b><br>${m ? m.domain : ''} · ${m && m.side === 1 ? 'rouge' : 'bleu'} · ${p.spd} km/h`).addTo(map);
  });
  map.on('mouseleave', 'units', () => popup.remove());
}

function select(map, id) {
  SIM.selected = id;
  if (map.getLayer('selected')) map.setFilter('selected', ['==', ['get', 'id'], id ?? -1]);
  const m = id == null ? null : SIM.meta.get(id);
  document.getElementById('sel').textContent = m ? `sélection : ${m.name} — cliquer sur la carte pour l'y envoyer` : '';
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
  const style = tauri ? theatreStyle(geo, THEMES[themeKey]) : fallbackStyle();
  const sprite = await loadSprite('dark');
  const map = new maplibregl.Map({ container: 'map', style, center: [20.5, 56.6], zoom: 5.4, minZoom: 3.5,
    maxZoom: 16, maxPitch: 75, maxBounds: [[-5, 45], [45, 72]], attributionControl: false });
  map.addControl(new maplibregl.NavigationControl({ visualizePitch: true }), 'top-right');
  map.addControl(new maplibregl.ScaleControl({ unit: 'metric' }), 'bottom-left');
  map.on('styleimagemissing', (e) => {
    const icon = sprite && sprite.index[e.id];
    if (!icon || map.hasImage(e.id)) return;
    map.addImage(e.id, sprite.ctx.getImageData(icon.x, icon.y, icon.width, icon.height), { pixelRatio: sprite.ratio });
  });
  map.on('style.load', () => { if (SIM.meta.size || !tauri) addUnits(map, THEMES[themeKey]); });
  if (tauri) startSim(map).catch((e) => report('engine', e));
  if (geo.symbology) SYMBOLOGY = geo.symbology;
  const symb = document.getElementById('symbology');
  for (const [k, l] of [['app6', 'APP-6'], ['ntds', 'NTDS']]) symb.add(new Option(l, k, false, k === SYMBOLOGY));
  symb.onchange = () => setSymbology(map, symb.value);
  select.onchange = () => {
    themeKey = select.value;
    document.body.dataset.theme = themeKey;
    try { localStorage.setItem('storm.theme', themeKey); } catch { /* storage unavailable */ }
    if (!tauri) return;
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
