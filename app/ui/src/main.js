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
  el.textContent = `${errors} error(s) — last: ${lastError}`;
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
  const style = { version: 8, glyphs: BASE + 'fonts/{fontstack}/{range}.pbf',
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

function unitFeatures(f) {
  return { type: 'FeatureCollection', features: f.units.filter((u) => u.alive).map((u) => {
    const m = SIM.meta.get(u.id) || { sidc: 'SUGP------', name: `#${u.id}` };
    return { type: 'Feature', id: u.id, properties: { id: u.id, s: m.sidc, n: m.name, spd: Math.round(u.spd * 3.6) },
      geometry: { type: 'Point', coordinates: [u.lon, u.lat] } };
  }) };
}

function addUnits(map, theme) {
  const sidcs = new Set([...SIM.meta.values()].map((m) => m.sidc));
  for (const sidc of sidcs) {
    if (map.hasImage(sidc)) continue;
    const c = new ms.Symbol(sidc, { size: 22 }).asCanvas();
    map.addImage(sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  if (map.getSource('units')) return;
  const empty = { type: 'FeatureCollection', features: [] };
  map.addSource('units', { type: 'geojson', data: SIM.frame ? unitFeatures(SIM.frame) : empty });
  map.addLayer({ id: 'selected', type: 'circle', source: 'units', filter: ['==', ['get', 'id'], SIM.selected ?? -1],
    paint: { 'circle-radius': ['interpolate', ['linear'], ['zoom'], 4, 7, 7, 11, 10, 17], 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-color': '#ffd23f', 'circle-stroke-width': 2 } });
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

async function start() {
  let geo = { root: '', elevation: null, vector: null };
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
  select.onchange = () => {
    themeKey = select.value;
    document.body.dataset.theme = themeKey;
    try { localStorage.setItem('storm.theme', themeKey); } catch { /* storage unavailable */ }
    if (tauri) map.setStyle(theatreStyle(geo, THEMES[themeKey]), { diff: false });
  };
  map.on('error', (e) => report(`map${e.sourceId ? ' [' + e.sourceId + ']' : ''}${e.error && e.error.url ? ' ' + e.error.url : ''}`, e.error || e));
  map.on('idle', () => { document.getElementById('zoom').textContent = `z ${map.getZoom().toFixed(1)}`; });

  const missing = [!geo.vector && 'vector basemap', !geo.elevation && 'elevation'].filter(Boolean);
  status(tauri ? (missing.length ? `geo data in ${geo.root}: missing ${missing.join(', ')}` : `theatre: Baltic · data ${geo.root}`)
    : 'browser preview: coastlines only');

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
