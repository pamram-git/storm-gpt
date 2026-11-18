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

// Depths (m) → colours. Drawn over the (opaque) water polygons, so it tints the sea floor only and
// whatever the basemap puts under the water stays hidden. Transparent from -3 m up: land below sea
// level (Żuławy, Neman delta polders) keeps its land colour; the shallows show the water colour.
const SHALLOW = '#1f4f77';
const RELIEF = ['interpolate', ['linear'], ['elevation'],
  -700, '#03101e', -300, '#071d33', -100, '#0c2c4a', -40, '#123b5f', -10, '#1b4c74', -4, SHALLOW,
  -3, 'rgba(31, 79, 119, 0)'];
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

function theatreStyle(geo) {
  const style = { version: 8, glyphs: BASE + 'fonts/{fontstack}/{range}.pbf',
    sources: {}, layers: [] };
  let layers;
  if (geo.vector) {
    style.sources.protomaps = { type: 'vector', url: local(geo.vector),
      attribution: '© OpenStreetMap contributors · Protomaps' };
    layers = basemaps.layers('protomaps', basemaps.namedFlavor('dark'), { lang: 'en' });
  } else {
    style.sources.land = { type: 'geojson', data: 'land.json' };
    layers = fallbackStyle().layers;
  }
  if (geo.elevation) {
    const dem = { type: 'raster-dem', url: local(geo.elevation), encoding: 'terrarium', tileSize: 256 };
    style.sources.dem = dem;
    style.sources.terrain = { ...dem };          // separate source for the 3D mesh (MapLibre advice)
    const relief = { id: 'relief', type: 'color-relief', source: 'dem', paint: { 'color-relief-color': RELIEF } };
    const shade = { id: 'hillshade', type: 'hillshade', source: 'dem',
      paint: { 'hillshade-exaggeration': 0.45, 'hillshade-shadow-color': '#000000', 'hillshade-highlight-color': '#9aa7b4' } };
    // Order: … land use, water, sea-floor colours, hillshade (land and sea floor), roads, labels.
    const water = layers.findIndex((l) => l.id === 'water');
    layers[water] = { ...layers[water], paint: { ...layers[water].paint, 'fill-color': SHALLOW } };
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
        paint: { 'fill-color': '#d08a3c', 'fill-opacity': 0.06 } },
      { id: 'military_line', type: 'line', source: 'protomaps', 'source-layer': 'landuse', minzoom: 6, filter: military,
        paint: { 'line-color': '#d08a3c', 'line-opacity': 0.7, 'line-width': 1, 'line-dasharray': [3, 2] } });
  }
  style.layers = layers;
  return style;
}

const demo = [
  ['SFSPCLFF--', 'HNoMS Skjold', 14.6, 55.2], ['SFAPMFF---', 'F-35A', 16.5, 56.2],
  ['SHSPCLCO--', 'Soobrazitelny', 19.6, 54.75], ['SHGPUCD---', 'S-400 Baltiysk', 19.9, 54.65],
];

function addUnits(map) {
  for (const [sidc] of demo) {
    if (map.hasImage(sidc)) continue;
    const c = new ms.Symbol(sidc, { size: 26 }).asCanvas();
    map.addImage(sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  map.addSource('units', { type: 'geojson', data: { type: 'FeatureCollection', features: demo.map(([s, n, lo, la]) => (
    { type: 'Feature', properties: { s, n }, geometry: { type: 'Point', coordinates: [lo, la] } })) } });
  map.addLayer({ id: 'units', type: 'symbol', source: 'units',
    layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'text-field': ['get', 'n'],
      'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.6], 'text-anchor': 'top', 'text-optional': true },
    paint: { 'text-color': '#e6edf3', 'text-halo-color': '#0b1520', 'text-halo-width': 1.2 } });
}

async function start() {
  let geo = { root: '', elevation: null, vector: null };
  if (tauri) {
    try { geo = await tauri.core.invoke('geo_info'); } catch (e) { report('geo_info', e); }
  }
  const style = tauri ? theatreStyle(geo) : fallbackStyle();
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
  map.on('load', () => addUnits(map));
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
