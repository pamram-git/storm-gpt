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

const demo = [
  ['SFSPCLFF--', 'HNoMS Skjold', 14.6, 55.2], ['SFAPMFF---', 'F-35A', 16.5, 56.2],
  ['SHSPCLCO--', 'Soobrazitelny', 19.6, 54.75], ['SHGPUCD---', 'S-400 Baltiysk', 19.9, 54.65],
];

function addUnits(map, theme) {
  for (const [sidc] of demo) {
    if (map.hasImage(sidc)) continue;
    const c = new ms.Symbol(sidc, { size: 26 }).asCanvas();
    map.addImage(sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  if (map.getSource('units')) return;
  map.addSource('units', { type: 'geojson', data: { type: 'FeatureCollection', features: demo.map(([s, n, lo, la]) => (
    { type: 'Feature', properties: { s, n }, geometry: { type: 'Point', coordinates: [lo, la] } })) } });
  map.addLayer({ id: 'units', type: 'symbol', source: 'units',
    layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'text-field': ['get', 'n'],
      'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.6], 'text-anchor': 'top', 'text-optional': true,
      'text-transform': theme.unitText.upper ? 'uppercase' : 'none', 'text-letter-spacing': theme.unitText.spacing || 0 },
    paint: { 'text-color': theme.unitText.color, 'text-halo-color': theme.unitHalo, 'text-halo-width': 1.2 } });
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
  map.on('style.load', () => addUnits(map, THEMES[themeKey]));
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
