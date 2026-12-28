// STORM UI — lot P2.6: Baltic map from local PMTiles (Protomaps vector basemap, Copernicus/EMODnet
// relief and bathymetry), hillshade, 2D/3D switch; demo APP-6 symbols until the engine bridge (P2.7).
// Lot M30a (point 27.10): "periscope" depth of a submarine (m, positive): its snorkel depth, the
// deepest depth where its diesels still run, as on the unit card; a boat without a diesel plant
// (nuclear, battery only) gets the usual periscope depth (same helper in main.js and panels.js).
const PERISCOPE_DEFAULT_M = 18;
const periscopeDepth = (snorkel) => (snorkel < -1 ? -snorkel : PERISCOPE_DEFAULT_M);
const tauri = window.STORM_TAURI;
// Registry 9 (P, 21/12/2026): on macOS the page is « tauri://localhost » with no path, and the
// old « everything up to the last slash » gave « tauri:// »: the map asked for its fonts at
// tauri://fonts/…, which the CSP refused (labels without their glyphs). The folder of the page.
const BASE = new URL('./', location.href).href;
const status = (t) => { document.getElementById('status').textContent = t; };
// Errors are counted in the header (the developer tools are not open in normal use).
let errors = 0, lastError = '';
// Lot V0e: while a world loads (new game, scenario, save) and for a few seconds after, a request
// the engine did not answer in time is logged but not counted as an error; real errors still are.
const LOAD_QUIET_MS = 15000;
let loadsRunning = 0, loadQuietUntil = 0;
function loadingWorld(on) {
  if (on) loadsRunning += 1;
  else { loadsRunning = Math.max(0, loadsRunning - 1); loadQuietUntil = performance.now() + LOAD_QUIET_MS; }
}
/** Sends an order to the engine; the sound of the answer (accepted or refused) is played (lot P21). */
function sendOrder(args) {
  const p = tauri.core.invoke('sim_order', args);
  SOUND.order(p);
  // Lot P32: a unit taken out of another mission by this assignment is said at once on the banner
  // (the journal keeps the line), even while paused.
  if (args.kind === 'assign' || args.kind === 'formation_assign') p.then(reassignNotice, () => {});
  return p;
}

/** The latest reassignment lines (« X removed from CAP-1 »), on the banner; one call for a batch. */
function reassignNotice() {
  clearTimeout(reassignNotice.timer);
  reassignNotice.timer = setTimeout(() => {
    tauri.core.invoke('sim_net_watch', {}).then((xs) => { if (xs.length) notice(xs.slice(-3).join(' · ')); }).catch(() => {});
  }, 150);
}

function report(what, e) {
  const text = String((e && (e.message || e.reason)) || e);
  if ((loadsRunning > 0 || performance.now() < loadQuietUntil) && text.includes('engine did not answer')) {
    diagLog('warn', `${what}: ${text} (during a load, not counted)`);
    return;
  }
  diagLog('error', `${what}: ${(e && (e.stack || e.message || e.reason)) || e}`);
  errors += 1; lastError = `${what}: ${(e && (e.message || e.reason || e)) || e}`.slice(0, 160);
  if (new URLSearchParams(location.search).has('debug') || window.STORM_DEBUG) lastError += ' | ' + String(e && e.stack).slice(0, 400);
  const el = document.getElementById('errors');
  el.textContent = t('ui.errors', errors);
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

/**
 * Town names that do not crowd the map: big towns are placed first and stay opaque, small
 * ones get more room around them and fade in as one zooms in (Protomaps `population_rank`:
 * the higher, the bigger the town).
 */
function declutter(layers) {
  const rank = ['get', 'population_rank'];
  const fade = (big, mid, small, bigRank, midRank) => ['case', ['>=', rank, bigRank], big, ['>=', rank, midRank], mid, small];
  return layers.map((l) => {
    if (l.id !== 'places_locality') return l;
    return { ...l,
      layout: { ...l.layout, 'symbol-sort-key': ['-', 20, rank], 'text-padding': 8 },
      paint: { ...l.paint,
        'text-opacity': ['interpolate', ['linear'], ['zoom'],
          5, fade(1, 0.45, 0.2, 12, 10), 8, fade(1, 0.6, 0.35, 11, 9), 11, fade(1, 0.85, 0.6, 9, 7), 13, 1],
        'icon-opacity': ['interpolate', ['linear'], ['zoom'], 5, fade(1, 0.45, 0.2, 12, 10), 11, 1] } };
  });
}

/** A layer filter in the expression syntax (old-style filters cannot be combined with `within`). */
function toExpression(f) {
  if (!Array.isArray(f)) return f;
  const [op, ...a] = f;
  if (op === 'all' || op === 'any') return [op, ...a.map(toExpression)];
  if (op === 'none') return ['!', ['any', ...a.map(toExpression)]];
  if (typeof a[0] !== 'string') return f;              // already an expression
  const get = a[0] === '$type' ? ['geometry-type'] : a[0] === '$id' ? ['id'] : ['get', a[0]];
  switch (op) {
    case '==': case '!=': case '<': case '<=': case '>': case '>=': return [op, get, a[1]];
    case 'in': return ['in', get, ['literal', a.slice(1)]];
    case '!in': return ['!', ['in', get, ['literal', a.slice(1)]]];
    case 'has': return ['has', a[0]];
    case '!has': return ['!', ['has', a[0]]];
    default: return f;
  }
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
    layers = declutter(theme.post(basemaps.layers('protomaps', theme.flavor(basemaps.namedFlavor(theme.base || 'dark')), { lang: I18N.lang })));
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
    // Beyond the theatre extract, no hole in the map: sea in the background and a coarse land
    // outline of Europe (Natural Earth) underneath; the detailed tiles cover both where they exist.
    const bg = layers.find((l) => l.type === 'background'), earth = layers.find((l) => l.id === 'earth');
    const water = layers.find((l) => l.id === 'water');
    if (bg && earth && water) {
      style.sources.land = { type: 'geojson', data: 'land.json' };
      bg.paint = { ...bg.paint, 'background-color': water.paint['fill-color'] };
      const at = layers.indexOf(bg) + 1;
      layers.splice(at, 0,
        { id: 'ne_land', type: 'fill', source: 'land', paint: { 'fill-color': earth.paint['fill-color'] } },
        { id: 'ne_coast', type: 'line', source: 'land',
          paint: { 'line-color': (theme.coast.at(-1) || { color: '#7fa3c0' }).color, 'line-width': 0.8, 'line-opacity': 0.6 } });
      if (geo.overview) {
        // Coarse map of all of Europe (tools/geo/storm-geo-europe.ps1), same look as the theatre:
        // fills and lines under the detailed tiles, labels with the others but not inside the
        // theatre extract, where the detailed labels already are.
        style.sources.overview = { type: 'vector', url: local(geo.overview), attribution: '© OpenStreetMap contributors · Protomaps' };
        const [w, s, e, n] = geo.vector_bounds || [9, 53, 31, 66];
        const inside = { type: 'Polygon', coordinates: [[[w, s], [e, s], [e, n], [w, n], [w, s]]] };
        const ov = declutter(theme.post(basemaps.layers('overview', theme.flavor(basemaps.namedFlavor(theme.base || 'dark')), { lang: I18N.lang })))
          .filter((l) => l.type !== 'background').map((l) => ({ ...l, id: 'ov_' + l.id }));
        const under = ov.filter((l) => l.type !== 'symbol');
        const labels = ov.filter((l) => l.type === 'symbol').map((l) => ({ ...l,
          filter: l.filter ? ['all', toExpression(l.filter), ['!', ['within', inside]]] : ['!', ['within', inside]] }));
        layers.splice(at + 2, 0, ...under);
        layers.push(...labels);
      }
    }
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
    // fill of the basemap and drawn above the water as a dotted mauve outline (P, 01/12/2026: the
    // dashed amber outline was too close to the weather and range lines).
    const park = layers.find((l) => l.id === 'landuse_park');
    if (park) park.filter = park.filter.filter((k) => !MILITARY.includes(k));
    const after = layers.findIndex((l) => l.id === (geo.elevation ? 'hillshade' : 'water')) + 1;
    const military = ['in', ['get', 'kind'], ['literal', MILITARY]];
    layers.splice(after, 0,
      { id: 'military_fill', type: 'fill', source: 'protomaps', 'source-layer': 'landuse', minzoom: 6, filter: military,
        paint: { 'fill-color': theme.military, 'fill-opacity': 0.06 } },
      { id: 'military_line', type: 'line', source: 'protomaps', 'source-layer': 'landuse', minzoom: 6, filter: military,
        layout: { 'line-cap': 'round' },
        paint: { 'line-color': theme.military, 'line-opacity': 0.85, 'line-width': 1.4, 'line-dasharray': [0.2, 2.2] } });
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
          'text-size': g.size || 10, 'text-letter-spacing': 0.1 },
        paint: { 'text-color': g.text, ...HALO(theme) } });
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
// Lot P21 bis: the sound engine tells domains, aircraft kinds and sides from the units known here.
window.STORM_SOUND_META = (id) => { const m = SIM.meta.get(id); return m ? { domain: m.domain, sidc: m.sidc, side: m.side } : null; };

function decode(buf) {
  const v = new DataView(buf);
  if (v.getUint32(0, true) !== 0x4d525453) throw new Error('bad frame');
  const f = { frame: v.getUint32(8, true), tick: Number(v.getBigUint64(12, true)), paused: v.getUint8(20) === 1,
    level: v.getUint8(21), downgraded: v.getUint8(22) === 1, achieved: v.getFloat32(24, true),
    lastSeq: v.getUint32(28, true), stepMs: v.getFloat32(32, true), n: v.getUint32(36, true), units: [],
    version: v.getUint32(4, true), god: v.getUint8(23) === 1, contacts: [] };
  let o = 40;
  for (let i = 0; i < f.n; i++, o += 24) {
    f.units.push({ id: v.getUint32(o, true), side: v.getUint8(o + 4), alive: (v.getUint8(o + 5) & 1) === 1,
      aboard: (v.getUint8(o + 5) & 2) === 2, carrying: (v.getUint8(o + 5) & 4) === 4,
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
        cls: v.getUint8(o + 9), by: v.getUint8(o + 10), passive: (v.getUint8(o + 11) & 1) === 1, iff: (v.getUint8(o + 11) & 2) === 2, neutral: (v.getUint8(o + 11) & 4) === 4, posture: POSTURES[(v.getUint8(o + 11) >> 3) & 7] || null, count: ((v.getUint8(o + 11) >> 6) & 3) + 1, lat: v.getFloat32(o + 12, true), lon: v.getFloat32(o + 16, true),
        alt: v.getFloat32(o + 20, true), spd: v.getFloat32(o + 24, true), hdg: v.getUint16(o + 28, true) / 100,
        age: v.getUint16(o + 30, true), error: v.getFloat32(o + 32, true) };
      // Version 3: last bearing (observer, bearing, length of the line).
      if (size === 52) { c.olat = v.getFloat32(o + 36, true); c.olon = v.getFloat32(o + 40, true); c.brg = v.getFloat32(o + 44, true); c.blen = v.getFloat32(o + 48, true); }
      f.contacts.push(c);
    }
  }
  // Version 4 (lot P5.10): munitions in flight, 24 bytes each. Version 5 (lot P10.108 bis), 32
  // bytes: weapon model (+1, 0 when not identified), speed, shooter and target as the player knows them.
  f.munitions = [];
  if (f.version >= 4 && o + 4 <= buf.byteLength) {
    const nm = v.getUint32(o, true); o += 4;
    const size = f.version >= 5 ? 32 : 24;
    for (let i = 0; i < nm; i++, o += size) {
      const m = { id: v.getUint32(o, true), side: v.getUint8(o + 4), kind: v.getUint8(o + 5),
        lat: v.getFloat32(o + 8, true), lon: v.getFloat32(o + 12, true), alt: v.getFloat32(o + 16, true), hdg: v.getUint16(o + 20, true) / 100 };
      if (size === 32) {
        m.weapon = v.getUint16(o + 6, true) - 1; m.spd = v.getUint16(o + 22, true);
        m.shooter = v.getUint32(o + 24, true); m.target = v.getUint32(o + 28, true);
      }
      f.munitions.push(m);
    }
  }
  // Version 6 (bearing sector, 22/12/2026): bearings of the contacts without a position, 28 bytes
  // each, newest first for each contact.
  f.bearings = [];
  if (f.version >= 6 && o + 4 <= buf.byteLength) {
    const nb = v.getUint32(o, true); o += 4;
    for (let i = 0; i < nb; i++, o += 28) {
      f.bearings.push({ contact: v.getUint32(o, true), olat: v.getFloat32(o + 4, true), olon: v.getFloat32(o + 8, true),
        brg: v.getFloat32(o + 12, true), sigma: v.getFloat32(o + 16, true), len: v.getFloat32(o + 20, true), age: v.getUint16(o + 24, true) });
    }
  }
  return f;
}

// ---- Munitions in flight (lot P5.10) ----------------------------------------------------
const MUN_KIND = ['missile', 'shell', 'rocket', 'bomb', 'torpedo', 'decoy', 'munition'];   // feature property, not shown
// Lot 3.15 (03/12/2026): time of flight counted from the first frame that showed the munition, and a
// very thin dotted line from the munition to its shooter when the shooter is selected or the munition
// hovered (option « Munition–shooter line », on by default).
const MUN_SEEN = new Map();
function munitionFeatures(f) {
  const pts = [], tails = [], links = [];
  const linkOn = OPTS.read('munlink', '1') === '1';
  const sel = linkOn ? new Set(selectionIds()) : null;
  const pos = linkOn ? new Map(f.units.filter((u) => u.alive).map((u) => [u.id, u])) : null;
  const live = new Set();
  for (const m of f.munitions || []) {
    live.add(m.id);
    if (!MUN_SEEN.has(m.id)) MUN_SEEN.set(m.id, f.tick);
    if (linkOn && m.shooter != null && (sel.has(m.shooter) || MUN_HOVER.id === m.id)) {
      const s = pos.get(m.shooter);
      if (s) links.push({ type: 'Feature', properties: { own: m.side === 0 ? 1 : 0 }, geometry: { type: 'LineString', coordinates: [[s.lon, s.lat], [m.lon, m.lat]] } });
    }
    pts.push({ type: 'Feature', properties: { id: m.id, own: m.side === 0 ? 1 : 0, k: MUN_KIND[m.kind] || '' }, geometry: { type: 'Point', coordinates: [m.lon, m.lat] } });
    // A short tail behind the munition shows where it goes.
    const back = destination(m.lat, m.lon, (m.hdg + 180) % 360, m.kind === 4 ? 600 : 2500);
    tails.push({ type: 'Feature', properties: { own: m.side === 0 ? 1 : 0 }, geometry: { type: 'LineString', coordinates: [back, [m.lon, m.lat]] } });
  }
  for (const id of MUN_SEEN.keys()) if (!live.has(id)) MUN_SEEN.delete(id);
  return { points: { type: 'FeatureCollection', features: pts }, tails: { type: 'FeatureCollection', features: tails }, links: { type: 'FeatureCollection', features: links } };
}
function addMunitions(map) {
  if (map.getSource('munitions')) return;
  const empty = { type: 'FeatureCollection', features: [] };
  const mf = SIM.frame ? munitionFeatures(SIM.frame) : { points: empty, tails: empty, links: empty };
  map.addSource('mun_links', { type: 'geojson', data: mf.links });
  map.addSource('mun_tails', { type: 'geojson', data: mf.tails });
  map.addSource('munitions', { type: 'geojson', data: mf.points });
  const color = ['case', ['==', ['get', 'own'], 1], TAC().own, TAC().foe];
  // Lighter since 21/11/2026 (P): a small dot without outline and a faint trail.
  map.addLayer({ id: 'mun_links', type: 'line', source: 'mun_links', paint: { 'line-color': color, 'line-width': 0.5, 'line-opacity': 0.7, 'line-dasharray': [2, 4] } });
  map.addLayer({ id: 'mun_tails', type: 'line', source: 'mun_tails', paint: { 'line-color': color, 'line-width': 0.8, 'line-opacity': 0.45 } });
  map.addLayer({ id: 'munitions', type: 'circle', source: 'munitions',
    paint: { 'circle-radius': ['interpolate', ['linear'], ['zoom'], 4, 1.2, 8, 1.8, 11, 2.6], 'circle-color': color, 'circle-opacity': 0.8 } });
}

// ---- Hover over a munition in flight (lot P10.108 bis) ---------------------------------
// The dots are tiny: the search takes a square of a few pixels around the pointer, at most once
// per displayed frame, and only on the munitions layer (nothing runs while the mouse is still).
// What is shown is what the player knows: his own munitions in full, the others by kind only
// (everything in Ares mode). The text follows the munition while the pointer stays on it.
const MUN_HOVER = { id: null, pop: null, pending: null };
const MUN_HIT_PX = 6;
const AIM_POINT = 0xFFFFFFFE;
function munitionText(m) {
  const w = m.weapon >= 0 && SIM.info && SIM.info.weapons ? SIM.info.weapons[m.weapon] : null;
  const kind = t(`mun.kind.${m.kind}`);
  const head = w ? `<b>${esc(w)}</b> — ${kind}` : `<b>${kind[0].toUpperCase()}${kind.slice(1)}</b> (${t('mun.unidentified')})`;
  const meta = m.shooter != null && m.shooter !== 0xFFFFFFFF ? SIM.meta.get(m.shooter) : null;
  const to = m.target === AIM_POINT ? t('mun.to_point') : m.target > 0 ? t('mun.to_contact', m.target) : '';
  const line2 = [meta ? t('mun.from', esc(meta.name)) : '', to].filter(Boolean).join(' · ');
  const flight = m.spd != null ? `<br>${t('mun.flight', fmtAlt(m.alt), fmtSpd(m.spd))}` : '';
  const t0 = MUN_SEEN.get(m.id);
  const secs = t0 != null && SIM.frame ? Math.round((SIM.frame.tick - t0) / 100) : null;
  const tof = secs != null ? `<br>${t('mun.time_of_flight', secs >= 60 ? `${Math.floor(secs / 60)} min ${String(secs % 60).padStart(2, '0')} s` : `${secs} s`)}` : '';
  return head + (line2 ? `<br>${line2}` : '') + flight + tof;
}
function munitionHover(map, point) {
  MUN_HOVER.map = map;
  MUN_HOVER.pending = point;
  if (MUN_HOVER.raf) return;
  MUN_HOVER.raf = requestAnimationFrame(() => {
    MUN_HOVER.raf = 0;
    const p = MUN_HOVER.pending;
    if (!p || !map.getLayer('munitions')) return;
    const hit = map.queryRenderedFeatures([[p.x - MUN_HIT_PX, p.y - MUN_HIT_PX], [p.x + MUN_HIT_PX, p.y + MUN_HIT_PX]], { layers: ['munitions'] });
    if (!hit.length) { munitionHoverEnd(); return; }
    MUN_HOVER.id = hit[0].properties.id;
    munitionHoverRefresh(map);
  });
}
/** Refresh the text and place of the hovered munition (each frame while hovering). */
function munitionHoverRefresh(map) {
  if (MUN_HOVER.id == null || !SIM.frame) return;
  const m = (SIM.frame.munitions || []).find((x) => x.id === MUN_HOVER.id);
  if (!m) { munitionHoverEnd(); return; }
  if (!MUN_HOVER.pop) MUN_HOVER.pop = new maplibregl.Popup({ closeButton: false, closeOnClick: false, offset: 10 });
  MUN_HOVER.pop.setLngLat([m.lon, m.lat]).setHTML(munitionText(m));
  if (!MUN_HOVER.pop.isOpen()) MUN_HOVER.pop.addTo(map);
  map.getCanvas().style.cursor = 'help';
  refreshMunLinks(map);
}
/** Redraw the munition–shooter lines now (hover or selection changed while the clock is stopped). */
function refreshMunLinks(map) {
  if (SIM.frame && map && map.getSource('mun_links')) map.getSource('mun_links').setData(munitionFeatures(SIM.frame).links);
}
function munitionHoverEnd() {
  if (MUN_HOVER.id == null) return;
  MUN_HOVER.id = null;
  if (MUN_HOVER.pop) MUN_HOVER.pop.remove();
  if (MUN_HOVER.map) { MUN_HOVER.map.getCanvas().style.cursor = ''; refreshMunLinks(MUN_HOVER.map); }
}

// ---- Symbology: APP-6 (2525C via milsymbol) or NTDS (naval tactical display shapes) --------
let SYMBOLOGY = (() => { try { return localStorage.getItem('storm.symbology'); } catch { return null; } })() || 'ntds';   // NTDS by default (decision of P, 18/11/2026)
// APP-6 fills in the muted colours of proposal E (civilian, friend, hostile, neutral, unknown, suspect).
const APP6_COLORS = ms.ColorMode('#c7c2b8', '#86a6bf', '#c9705f', '#93ae84', '#c7a458', '#c9705f');
const NTDS_LINE_DARK = ['#7fd3ff', '#ff4a4a', '#ffd23f'];  // friend, hostile, unknown (air and sea: line symbols)
const NTDS_FILL_DARK = ['#8fd3f5', '#e53935', '#f2c53d'];  // land: filled frames, black glyphs
// Point 26.33: neutral (green, square frames), when the theme's palette has no fourth colour.
const NTDS_NEUTRAL = { line: '#7fd37f', fill: '#93ae84' };
/** Current map theme (chosen apart from the interface theme since 20/11/2026). */
const mapTheme = () => STORM_THEMES.THEMES[SIM.mapTheme] || STORM_THEMES.THEMES[STORM_THEMES.DEFAULT_THEME];
/** Colours of what is drawn over the map: the earlier bright ones, or the muted ones of the graphite map themes. */
const TAC_BRIGHT = { own: '#7fd3ff', foe: '#ff4a4a', err: '#ff6b5a', errLine: '#ff8a7a', bearing: '#ffb347', select: '#ffd23f',
  netRoot: '#ffffff', netJam: '#ff9d2e', netCut: '#ff5a4a', side: ['#4fb3ff', '#ff5a4a'] };
const TAC_MUTED = { own: '#9cc0dc', foe: '#e0806e', err: '#c9705f', errLine: '#d8957f', bearing: '#c7a458', select: '#dfe1e4',
  netRoot: '#dfe1e4', netJam: '#c7a458', netCut: '#c9705f', side: ['#86a6bf', '#c9705f'] };
const TAC = () => (mapTheme().muted ? { ...TAC_MUTED, select: mapTheme().select || TAC_MUTED.select } : TAC_BRIGHT);
// Halo of the map texts: the theme's (light maps), else the unit halo at 1.2 px as before.
function HALO(theme = mapTheme()) {
  return theme.halo
    ? { 'text-halo-color': theme.halo.color, 'text-halo-width': theme.halo.width, 'text-halo-blur': theme.halo.blur || 0 }
    : { 'text-halo-color': theme.unitHalo, 'text-halo-width': 1.2 };
}
// Halo of the coloured overlay labels (ranges, missions): black on dark maps, the theme's on light ones.
function OVERLAY_HALO(w = 1, c = 'rgba(0,0,0,0.7)') { return mapTheme().halo ? HALO() : { 'text-halo-color': c, 'text-halo-width': w }; }
const app6Opts = (size) => (mapTheme().muted ? { size, colorMode: APP6_COLORS } : { size });
// The palette in use: the theme may replace it (day theme).
let NTDS_LINE = NTDS_LINE_DARK, NTDS_FILL = NTDS_FILL_DARK;
function setNtdsPalette(theme) { NTDS_LINE = (theme.ntds && theme.ntds.line) || NTDS_LINE_DARK; NTDS_FILL = (theme.ntds && theme.ntds.fill) || NTDS_FILL_DARK; }
const NTDS_DIM = { Air: 'air', Surface: 'sea', Subsurface: 'sub', Ground: 'land', Facility: 'land' };

/// NTDS-style key of a unit: dimension, variant (air: fixed wing or rotary; land: glyph), side.
function ntdsKey(m) {
  const dim = NTDS_DIM[m.domain] || 'land', fn = (m.sidc || '').slice(4, 10), side = m.side === 1 ? 'h' : m.side >= 2 ? 'n' : 'f';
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
  const hostile = side === 'h' || side === 'u', neutral = side === 'n', col = neutral ? 3 : side === 'u' ? 2 : hostile ? 1 : 0, r = 2, n = 32 * r, c = document.createElement('canvas');
  c.width = n; c.height = n;
  const g = c.getContext('2d'), m = n / 2, k = 9 * r;
  const dot = (x, y, rad) => { g.beginPath(); g.arc(x, y, rad, 0, 2 * Math.PI); g.fill(); };
  if (dim !== 'land') {
    g.strokeStyle = g.fillStyle = NTDS_LINE[col] || NTDS_NEUTRAL.line; g.lineWidth = 2.2 * r; g.lineJoin = 'miter';
    g.beginPath();
    // Point 26.33: neutral, a square (open below in the air, open above under the sea).
    if (neutral) {
      const q = k * 0.8;
      if (dim === 'air') { g.moveTo(m - q, m + q * 0.6); g.lineTo(m - q, m - q * 0.8); g.lineTo(m + q, m - q * 0.8); g.lineTo(m + q, m + q * 0.6); }
      else if (dim === 'sub') { g.moveTo(m - q, m - q * 0.6); g.lineTo(m - q, m + q * 0.8); g.lineTo(m + q, m + q * 0.8); g.lineTo(m + q, m - q * 0.6); }
      else g.rect(m - q, m - q, 2 * q, 2 * q);
    } else if (dim === 'air') {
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
    else if (neutral) g.rect(m - h - 2 * r - grow, m - h - 2 * r - grow, 2 * (h + 2 * r + grow), 2 * (h + 2 * r + grow));
    else g.rect(m - w - grow, m - h - grow, 2 * (w + grow), 2 * (h + grow));
  };
  g.fillStyle = NTDS_FILL[col] || NTDS_NEUTRAL.fill; g.strokeStyle = '#000'; g.lineWidth = 1.4 * r;
  if (glyph === 'inst') {                          // installation: grid, no frame fill
    g.strokeStyle = NTDS_FILL[col] || NTDS_NEUTRAL.fill; g.lineWidth = 1.6 * r;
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
    const a = acc.get(fid) || { lat: 0, lon: 0, n: 0, alt: 0, air: true };
    const m = SIM.meta.get(u.id);
    a.lat += u.lat; a.lon += u.lon; a.n += 1; a.alt += u.alt || 0; a.air = a.air && !!m && m.domain === 'Air'; acc.set(fid, a);
  }
  const features = [];
  for (const [fid, a] of acc) {
    const fm = SIM.formations.get(fid);
    // An air group sits at the mean altitude of its aircraft in the 3D view.
    const up = a.air && airborne3d(a.alt / a.n) ? 1 : 0;
    features.push({ type: 'Feature', id: fid, properties: { fid, s: fm.sidc, n: `${fm.name} (${a.n}/${fm.units.length})`, hc: healthColour(a.n / fm.units.length), up, alt: a.alt / a.n, side: 0 },
      geometry: { type: 'Point', coordinates: [a.lon / a.n, a.lat / a.n] } });
  }
  return { type: 'FeatureCollection', features };
}

function setFormations(info) {
  SIM.formations = new Map((info.formations || []).map((x) => [x.id, x]));
  SIM.memberOf = new Map();
  for (const x of info.formations || []) for (const u of x.units) SIM.memberOf.set(u, x.id);
}

/** 3D view (P, 21/11/2026): whether an aircraft at `alt` metres is drawn in the air (tilted map,
 *  option on). Its ground symbol is then hidden and the overlay draws it at its altitude. */
function airborne3d(alt) {
  const map = SIM.map;
  return !!map && alt > 60 && STALK.tilted && stalksOn();
}

function unitFeatures(f) {
  const hide = formationsShown();
  // Lot P20.10: a unit aboard another is not drawn; a carrier with units aboard is marked « ▣ ».
  const feats = f.units.filter((u) => u.alive && !u.aboard && !(hide && SIM.memberOf.has(u.id))).map((u) => {
    const m = SIM.meta.get(u.id) || { sidc: 'SUGP------', name: `#${u.id}`, domain: 'Ground', side: u.side };
    const up = m.domain === 'Air' && airborne3d(u.alt) ? 1 : 0;
    return { type: 'Feature', id: u.id, properties: { id: u.id, s: iconOf(m), n: u.carrying ? `${m.name} ▣` : m.name, spd: Math.round(u.spd * 3.6), hdg: u.hdg, up, alt: u.alt, side: m.side, k: 1, hid: 0, rs: 0, b: '', ox: [0, 0], z: 0 },
      geometry: { type: 'Point', coordinates: [u.lon, u.lat] } };
  });
  stackUnits(feats);
  return { type: 'FeatureCollection', features: feats };
}

/** P, 20/12/2026: units of one side whose symbols overlap on the screen at this zoom make one
 *  stack: one symbol is drawn, with a badge « ×3 » (or « 2/3 » when part of it is selected) and the
 *  name of the group (its mission when they share one, else the stem of their names); the others are
 *  hidden. The stack is ringed when any of its units is selected. Recomputed with each picture. */
const STACK_PX = 14;
/** Units drawn staggered under the top one, and the step between them (icon pixels). P, 20/12/2026:
 *  NTDS shows a tight stagger (maquette A: two symbols 3 px behind, badge « ×5 »); APP-6 one symbol
 *  with a counter disc (maquette D), nothing staggered. */
const stackShown = () => (SYMBOLOGY === 'ntds' ? 2 : 0);
const STACK_STEP = 3;
function stackUnits(feats) {
  const map = SIM.map;
  const sel = new Set(selectionIds());
  for (const ft of feats) ft.properties.rs = sel.has(ft.properties.id) ? 1 : 0;
  if (!map || feats.length < 2) return;
  const cells = new Map(), pts = feats.map((ft) => { const q = map.project(ft.geometry.coordinates); return [q.x, q.y]; });
  feats.forEach((ft, i) => {
    if (ft.properties.up) return;   // drawn in the air by the 3D overlay
    const key = `${ft.properties.side}:${Math.floor(pts[i][0] / STACK_PX)}:${Math.floor(pts[i][1] / STACK_PX)}`;
    if (!cells.has(key)) cells.set(key, []);
    cells.get(key).push(i);
  });
  const done = new Set();
  const order = feats.map((_, i) => i).sort((a, b) => feats[a].properties.id - feats[b].properties.id);
  for (const i of order) {
    if (done.has(i) || feats[i].properties.up) continue;
    const p = feats[i].properties, cx = Math.floor(pts[i][0] / STACK_PX), cy = Math.floor(pts[i][1] / STACK_PX);
    const group = [i];
    done.add(i);
    for (let dx = -1; dx <= 1; dx++) for (let dy = -1; dy <= 1; dy++) {
      for (const j of cells.get(`${p.side}:${cx + dx}:${cy + dy}`) || []) {
        if (done.has(j)) continue;
        if (Math.hypot(pts[j][0] - pts[i][0], pts[j][1] - pts[i][1]) <= STACK_PX) { group.push(j); done.add(j); }
      }
    }
    if (group.length < 2) continue;
    // The symbol shown: a selected unit of the stack if there is one, else the lowest number.
    const top = group.find((j) => sel.has(feats[j].properties.id)) ?? i;
    const nsel = group.filter((j) => sel.has(feats[j].properties.id)).length;
    // P, 20/12/2026: the units under the top one are drawn staggered behind it (up to four, the
    // others hidden), so that a stack reads as a group at a glance; only the top one is named.
    let rank = 0;
    const shown = stackShown();
    for (const j of group) {
      const q = feats[j].properties;
      if (j === top) { q.z = 10; continue; }
      rank += 1;
      q.hid = rank <= shown ? 2 : 1;
      q.ox = [STACK_STEP * rank, -STACK_STEP * rank];
      q.z = 10 - rank;
    }
    const tp = feats[top].properties;
    tp.k = group.length;
    tp.rs = nsel > 0 ? 1 : 0;
    const count = SYMBOLOGY === 'ntds' ? `×${group.length}` : `${group.length}`;
    tp.b = nsel > 0 && nsel < group.length ? `${nsel}/${group.length}` : count;
    // P, 20/12/2026: the course leader of a stack follows the mean course of its moving units
    // (circular mean), at their mean speed; a stack at rest has none.
    let sx = 0, sy = 0, sv = 0, nm = 0;
    for (const j of group) {
      const q = feats[j].properties;
      if (!(q.spd > 1)) continue;
      const a = (q.hdg || 0) * Math.PI / 180;
      sx += Math.sin(a); sy += Math.cos(a); sv += q.spd; nm += 1;
    }
    if (nm > 0) { tp.hdg = (Math.atan2(sx, sy) * 180 / Math.PI + 360) % 360; tp.spd = Math.round(sv / nm); } else tp.spd = 0;
    tp.n = stackName(group.map((j) => feats[j].properties.id));
    tp.ids = group.map((j) => feats[j].properties.id).join(',');
  }
}

/** The units of a clicked symbol: its whole stack, or itself. */
const stackIds = (ft) => (ft.properties.ids ? String(ft.properties.ids).split(',').map(Number) : [ft.properties.id]);

/** Name of a stack: « CAP-2 · Jastrząb » when its units share a mission, else the common stem of
 *  their names (« Jastrząb »), else the number of units. */
function stackName(ids) {
  const ms = (PLANS.last && PLANS.last.missions) || [];
  const mission = (id) => { const m = ms.find((x) => (x.units || []).includes(id)); return m ? m.name : null; };
  const m0 = mission(ids[0]);
  const same = m0 && ids.every((id) => mission(id) === m0);
  const names = ids.map((id) => ((SIM.meta.get(id) || {}).name || '').replace(/[\s\d#-]+$/u, ''));
  const stem = names[0] && names.every((n) => n === names[0]) ? names[0] : '';
  if (same) return stem ? `${m0} · ${stem}` : m0;
  return stem || t('map.stack_units', ids.length);
}

/** The selection changed: the rings (and stacks) are drawn again from the unit features. */
function refreshUnitRings(map) {
  const src = map.getSource('units');
  if (src && SIM.frame) src.setData(unitFeatures(SIM.frame));
}

// ---- Contacts of the player's side (lot P4.10) ---------------------------------------------
const DOM_BITS = { 1: 'Air', 2: 'Surface', 4: 'Subsurface', 8: 'Ground' };
const DOM_SIDC = { 1: 'SHAP------', 2: 'SHSP------', 4: 'SHUP------', 8: 'SHGPE-----' };
const escHtml = escapeHtml;   // i18n.js (lot D1)
const CLASS_KEYS = ['cls.detected', 'cls.classified', 'cls.identified'];
const SENSOR_KEYS = ['sensor.radar', 'sensor.esm', 'sensor.visual', 'sensor.ir', 'sensor.sonar_passive', 'sensor.sonar_active'];
const DOMAIN_KEYS = { 1: 'dom.air', 2: 'dom.surface', 4: 'dom.subsurface', 8: 'dom.ground' };
const DOM_NAME = { Air: 'dom.air', Surface: 'dom.surface', Subsurface: 'dom.subsurface', Ground: 'dom.ground', Facility: 'dom.facility' };
/** Age of a contact: "45 s" or "3 min". */
const fmtAge = (a) => (a < 120 ? t('unit.s', a) : t('unit.min', Math.round(a / 60)));

/** F-34: postures of the frame's contact flags (bits 3 to 5), and the APP-6 identity letter each
 *  gives the symbol (assumed friend A, neutral N, hostile H; an ignored contact keeps its own). */
const POSTURES = [null, 'hostile', 'neutral', 'friend', 'ignore'];
const POSTURE_ID = { hostile: 'H', neutral: 'N', friend: 'A' };
const withIdentity = (s, l) => (s && s.length > 2 && l ? `${s[0]}${l}${s.slice(2)}` : s);

/** The neutral version of a symbol code (point 26.33): identity letter N. */
const neutralSidc = (s) => (s && s.length > 2 ? `${s[0]}N${s.slice(2)}` : s);

/** Symbol key of a contact: unknown frame until classified, the domain once classified, the exact
 *  type once identified. */
function contactIcon(c) {
  const pm = c.platform != null && SIM.info && SIM.info.platforms ? SIM.info.platforms[c.platform] : null;
  if (SYMBOLOGY === 'ntds') {
    if (c.cls === 0 || !c.domain) return 'ntds-sea-x-u';
    const s = c.neutral ? 2 : 1;
    const m = pm ? { domain: pm.domain, sidc: pm.sidc_hostile, side: s } : { domain: DOM_BITS[c.domain] || 'Surface', sidc: DOM_SIDC[c.domain] || '', side: s };
    return ntdsKey(m);
  }
  // F-34: the player's posture sets the frame's identity.
  if (c.posture && POSTURE_ID[c.posture]) return withIdentity(c.cls === 0 || !c.domain ? 'SUZP------' : pm ? pm.sidc_hostile : (DOM_SIDC[c.domain] || 'SUZP------'), POSTURE_ID[c.posture]);
  if (c.cls === 0 || !c.domain) return 'SUZP------';
  // Point 26.33: an identified neutral in the neutral frame.
  if (c.neutral && pm) return neutralSidc(pm.sidc_hostile);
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
  const pts = [], rings = [], lines = [], sectors = [];
  // Version 6 (P, 22/12/2026, option D): the last bearing of a contact heard but not located is a
  // sector as wide as its error (two standard deviations each side, 0.5 to 15°) that fades with
  // distance; up to three older bearings, a minute apart, are very thin dotted lines.
  const seen = new Set();
  for (const b of f.bearings || []) {
    if (!(b.len > 0)) continue;
    const stale = Math.min(1, b.age / 600);
    if (!seen.has(b.contact)) {
      seen.add(b.contact);
      const half = Math.min(15, Math.max(0.5, 2 * b.sigma));
      const BANDS = 5;
      for (let k = 0; k < BANDS; k++) {
        const r0 = b.len * k / BANDS, r1 = b.len * (k + 1) / BANDS, ring = [];
        for (let j = 0; j <= 8; j++) ring.push(destination(b.olat, b.olon, b.brg - half + 2 * half * j / 8, r1));
        for (let j = 8; j >= 0; j--) ring.push(k === 0 ? [b.olon, b.olat] : destination(b.olat, b.olon, b.brg - half + 2 * half * j / 8, r0));
        ring.push(ring[0]);
        sectors.push({ type: 'Feature', properties: { contact: b.contact, a: (0.16 * (1 - k / BANDS)) * (1 - 0.6 * stale) }, geometry: { type: 'Polygon', coordinates: [ring] } });
      }
    } else {
      const line = [];
      for (let k = 0; k <= 16; k++) line.push(destination(b.olat, b.olon, b.brg, b.len * k / 16));
      lines.push({ type: 'Feature', properties: { contact: b.contact, stale: Math.min(1, 0.4 + stale) }, geometry: { type: 'LineString', coordinates: line } });
    }
  }
  for (const c of f.contacts) {
    // A contact heard but not located: its bearing line, from the sensor outwards (frames older
    // than version 6 only).
    if (!f.bearings && c.passive && c.blen > 0) {
      const line = [];
      for (let k = 0; k <= 24; k++) line.push(destination(c.olat, c.olon, c.brg, c.blen * k / 24));
      lines.push({ type: 'Feature', properties: { contact: c.contact, stale: Math.min(1, c.age / 600) }, geometry: { type: 'LineString', coordinates: line } });
    }
    const pm = c.platform != null && SIM.info && SIM.info.platforms ? SIM.info.platforms[c.platform] : null;
    const label = `C${c.contact}${pm ? ' ' + pm.name : ''}${c.posture ? ` [${t(`posture.short.${c.posture}`)}]` : ''}${c.passive ? ` (${t('contact.bearing_only')})` : ''}${c.age > 30 ? ` (${fmtAge(c.age)})` : ''}`;
    const up = c.domain === 1 && !c.passive && airborne3d(c.alt) ? 1 : 0;
    pts.push({ type: 'Feature', id: c.contact, properties: { contact: c.contact, s: contactIcon(c), n: label, hdg: c.hdg, spd: Math.round(c.spd * 3.6), up, alt: c.alt, side: c.neutral ? 2 : 1,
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
    lines: { type: 'FeatureCollection', features: lines }, sectors: { type: 'FeatureCollection', features: sectors } };
}

function addContactImages(map) {
  const plats = Object.values((SIM.info && SIM.info.platforms) || {});
  for (const k of ['SUZP------', ...Object.values(DOM_SIDC), ...plats.map((p) => p.sidc_hostile), ...plats.map((p) => neutralSidc(p.sidc_hostile))]) {
    if (map.hasImage(k)) continue;
    const c = new ms.Symbol(k, app6Opts(22)).asCanvas();
    map.addImage(k, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  const keys = new Set(['ntds-sea-x-u', ...Object.entries(DOM_BITS).map(([b, d]) => ntdsKey({ domain: d, sidc: DOM_SIDC[b], side: 1 })),
    ...plats.map((p) => ntdsKey({ domain: p.domain, sidc: p.sidc_hostile, side: 1 })), ...plats.map((p) => ntdsKey({ domain: p.domain, sidc: p.sidc_hostile, side: 2 }))]);
  for (const k of keys) if (!map.hasImage(k)) { const i = ntdsImage(k); map.addImage(k, i.data, { pixelRatio: i.ratio }); }
}

function addContacts(map, theme) {
  addContactImages(map);
  if (map.getSource('contacts')) return;
  const empty = { type: 'FeatureCollection', features: [] };
  const cf = SIM.frame ? contactFeatures(SIM.frame) : { points: empty, rings: empty };
  map.addSource('contact_err', { type: 'geojson', data: cf.rings });
  map.addSource('contact_brg', { type: 'geojson', data: cf.lines || empty });
  map.addSource('contact_brg_fill', { type: 'geojson', data: cf.sectors || empty });
  map.addSource('contacts', { type: 'geojson', data: cf.points });
  const before = map.getLayer('selected') ? 'selected' : undefined;
  map.addLayer({ id: 'contact_err', type: 'fill', source: 'contact_err', paint: { 'fill-color': TAC().err, 'fill-opacity': 0.07 } }, before);
  map.addLayer({ id: 'contact_err_line', type: 'line', source: 'contact_err', paint: { 'line-color': TAC().errLine, 'line-width': 0.8, 'line-opacity': 0.6, 'line-dasharray': [2, 2] } }, before);
  map.addLayer({ id: 'contact_brg_fill', type: 'fill', source: 'contact_brg_fill', paint: { 'fill-color': TAC().bearing, 'fill-opacity': ['get', 'a'], 'fill-antialias': false } }, before);
  map.addLayer({ id: 'contact_brg', type: 'line', source: 'contact_brg',
    paint: { 'line-color': TAC().bearing, 'line-width': 0.5, 'line-opacity': ['-', 0.7, ['*', 0.6, ['get', 'stale']]], 'line-dasharray': [1, 3] } }, before);
  map.addLayer({ id: 'contacts', type: 'symbol', source: 'contacts',
    layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.35, 7, 0.6, 10, 1],
      'text-field': ['step', ['zoom'], '', 7, ['get', 'n']], 'text-font': ['Noto Sans Regular'], 'text-size': 10,
      'text-offset': [0, 1.5], 'text-anchor': 'top', 'text-optional': true },
    paint: { 'icon-opacity': ['case', ['==', ['get', 'up'], 1], 0, ['-', 1, ['*', 0.6, ['get', 'stale']]]], 'text-opacity': ['case', ['==', ['get', 'up'], 1], 0, 1], 'text-color': theme.contactText || '#ffb3a8', ...HALO(theme) } });
}

function addImages(map) {
  for (const sidc of new Set([...SIM.meta.values()].map((m) => m.sidc))) {
    if (map.hasImage(sidc)) continue;
    const c = new ms.Symbol(sidc, app6Opts(22)).asCanvas();
    map.addImage(sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  for (const fm of SIM.formations.values()) {
    if (map.hasImage(fm.sidc)) continue;
    const c = new ms.Symbol(fm.sidc, app6Opts(26)).asCanvas();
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
  // P, 20/12/2026: stack badge « ×5 » in NTDS, counter disc in APP-6.
  if (map.getLayer('ustack')) map.setLayoutProperty('ustack', 'visibility', value === 'ntds' ? 'visible' : 'none');
  for (const l of ['ustackd', 'ustackn']) if (map.getLayer(l)) map.setLayoutProperty(l, 'visibility', value === 'ntds' ? 'none' : 'visible');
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
    paint: { 'circle-radius': 16, 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-color': TAC().select, 'circle-stroke-width': 2, 'circle-stroke-opacity': ['case', ['==', ['get', 'up'], 1], 0, 1] } });
  // Lot P9.6 bis: a ring in the colour of the strength left, once the formation has lost some
  // (thin and faint since 21/11/2026, at P's request).
  map.addLayer({ id: 'fstrength', type: 'circle', source: 'formations', filter: ['!=', ['get', 'hc'], '#5fa36a'],
    paint: { 'circle-radius': ['interpolate', ['linear'], ['zoom'], 4, 9, 7, 13, 10, 16], 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-color': ['get', 'hc'], 'circle-stroke-width': 1, 'circle-stroke-opacity': ['case', ['==', ['get', 'up'], 1], 0, 0.65] } });
  map.addLayer({ id: 'formations', type: 'symbol', source: 'formations',
    layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.5, 7, 0.8, 10, 1],
      'text-field': ['step', ['zoom'], '', 6, ['get', 'n']], 'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.7], 'text-anchor': 'top', 'text-optional': true,
      'text-transform': theme.unitText.upper ? 'uppercase' : 'none', 'text-letter-spacing': theme.unitText.spacing || 0 },
    paint: { 'icon-opacity': ['case', ['==', ['get', 'up'], 1], 0, 1], 'text-opacity': ['case', ['==', ['get', 'up'], 1], 0, 1], 'text-color': theme.unitText.color, ...HALO(theme) } });
  map.addLayer({ id: 'selected', type: 'circle', source: 'units', filter: ['all', ['==', ['get', 'rs'], 1], ['==', ['get', 'hid'], 0]],
    paint: { 'circle-radius': ['interpolate', ['linear'], ['zoom'], 4, 7, 7, 11, 10, 17], 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-color': TAC().select, 'circle-stroke-width': 2, 'circle-stroke-opacity': ['case', ['==', ['get', 'up'], 1], 0, 1] } });
  map.addLayer({ id: 'leaders', type: 'symbol', source: 'units', filter: ['all', ['>', ['get', 'spd'], 1], ['!=', ['get', 'up'], 1], ['==', ['get', 'hid'], 0]],
    layout: { 'icon-image': 'leader', 'icon-rotate': ['get', 'hdg'], 'icon-rotation-alignment': 'map',
      'icon-allow-overlap': true, 'icon-ignore-placement': true, visibility: SYMBOLOGY === 'ntds' ? 'visible' : 'none',
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.35, 7, 0.6, 10, 1] } });
  map.addLayer({ id: 'units', type: 'symbol', source: 'units', filter: ['!=', ['get', 'hid'], 1],
    layout: { 'icon-image': ['get', 's'], 'icon-offset': ['get', 'ox'], 'symbol-sort-key': ['get', 'z'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
      'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.35, 7, 0.6, 10, 1],
      'text-field': ['step', ['zoom'], '', 8, ['case', ['==', ['get', 'hid'], 2], '', ['get', 'n']]], 
      'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.5], 'text-anchor': 'top', 'text-optional': true,
      'text-transform': theme.unitText.upper ? 'uppercase' : 'none', 'text-letter-spacing': theme.unitText.spacing || 0 },
    paint: { 'icon-opacity': ['case', ['==', ['get', 'up'], 1], 0, ['==', ['get', 'hid'], 2], 0.75, 1], 'text-opacity': ['case', ['==', ['get', 'up'], 1], 0, 1], 'text-color': theme.unitText.color, ...HALO(theme) } });
  // P, 20/12/2026: the badge of a stack of units (« ×3 », « 2/3 » when part of it is selected).
  map.addLayer({ id: 'ustack', type: 'symbol', source: 'units', filter: ['all', ['>', ['get', 'k'], 1], ['==', ['get', 'hid'], 0], ['!=', ['get', 'up'], 1]],
    layout: { 'text-field': ['get', 'b'], 'text-font': ['Noto Sans Regular'], 'text-size': 12, 'text-anchor': 'bottom-left', 'text-offset': [0.9, -0.6],
      'text-allow-overlap': true, 'text-ignore-placement': true, visibility: SYMBOLOGY === 'ntds' ? 'visible' : 'none' },
    paint: { 'text-color': TAC().select, ...HALO(theme) } });
  // APP-6 (maquette D, P, 20/12/2026): a disc in the selection colour at the upper right, with the
  // number of units (« 2/5 » when part of the stack is selected).
  const stackFilter = ['all', ['>', ['get', 'k'], 1], ['==', ['get', 'hid'], 0], ['!=', ['get', 'up'], 1]];
  map.addLayer({ id: 'ustackd', type: 'circle', source: 'units', filter: stackFilter,
    layout: { visibility: SYMBOLOGY === 'ntds' ? 'none' : 'visible' },
    paint: { 'circle-radius': ['case', ['>', ['length', ['get', 'b']], 2], 10, 7], 'circle-color': TAC().select, 'circle-translate': [13, -13] } });
  map.addLayer({ id: 'ustackn', type: 'symbol', source: 'units', filter: stackFilter,
    layout: { 'text-field': ['get', 'b'], 'text-font': ['Noto Sans Regular'], 'text-size': 10, 'text-offset': [1.3, -1.3],
      'text-allow-overlap': true, 'text-ignore-placement': true, visibility: SYMBOLOGY === 'ntds' ? 'none' : 'visible' },
    paint: { 'text-color': '#1b1508' } });
}

function fmtClock(tick) {
  if (SIM.info && SIM.info.start > 0) {
    // Simulated UTC date and time (lot P3.10).
    // Military date-time group (proposal E): 15·1542Z SEP 27, seconds apart; the day apart from the
    // time by a backslash (request of P, 03/12/2026).
    // Zulu or local time of this computer (lot P9.9): the zone letter follows.
    const { d, z } = simTime(SIM.info.start + tick / 100), p2 = (n) => String(n).padStart(2, '0');
    const mon = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'][d.getUTCMonth()];
    return `${p2(d.getUTCDate())}·${p2(d.getUTCHours())}${p2(d.getUTCMinutes())}${z} ${mon} ${p2(d.getUTCFullYear() % 100)}`;
  }
  const s = Math.floor(tick / 100), d = Math.floor(s / 86400);
  const hh = String(Math.floor(s / 3600) % 24).padStart(2, '0'), mm = String(Math.floor(s / 60) % 60).padStart(2, '0');
  return `${t('time.day', d)} ${hh}:${mm}:${String(s % 60).padStart(2, '0')}`;
}

const TIMEASK = { want: null, at: 0 };
const setText = (el, v) => { if (el && el.textContent !== v) el.textContent = v; };
function showTime(f) {
  const asked = TIMEASK.want != null && performance.now() - TIMEASK.at < 2000 && f.paused !== TIMEASK.want;
  // Registry 46.22 (P, 19/12/2026, Mac): the texts are written only when they change. Rewritten at
  // every frame, the play button lost its text node between press and release, and WebKit then
  // fires no click (the button did nothing with the mouse, only with Space).
  setText(document.getElementById('play'), (asked ? TIMEASK.want : f.paused) ? '▶' : '❚❚');
  setText(document.getElementById('level'), SIM.levels[f.level] || '?');
  const clock = document.getElementById('clock');
  clock.textContent = fmtClock(f.tick);
  const sub = clock.nextElementSibling;
  // P, 21/12/2026: under the date-time group, the time elapsed since the start of the scenario
  // (« T+05:42:10 », « T+1 j 02:03:04 » past a day) instead of its caption.
  if (sub) {
    const s = Math.floor(f.tick / 100), d = Math.floor(s / 86400), p2 = (n) => String(n).padStart(2, '0');
    const hms = `${p2(Math.floor(s / 3600) % 24)}:${p2(Math.floor(s / 60) % 60)}:${p2(s % 60)}`;
    setText(sub, t('time.elapsed', d > 0 ? t('time.elapsed_days', d, hms) : hms));
  }
  if (SIM.info && SIM.info.start > 0) {
    const sec = document.createElement('small');
    sec.textContent = ':' + String(Math.floor(SIM.info.start + f.tick / 100) % 60).padStart(2, '0');
    clock.appendChild(sec);
  }
  setText(document.getElementById('held'), f.paused ? t('time.paused') : t('time.held', f.achieved < 10 ? fmtNum(f.achieved, 1) : Math.round(f.achieved)));
  document.getElementById('speed').textContent = t('time.engine', fmtNum(f.stepMs, 1)) + (SIM.drawMs != null ? ` · ${t('time.map', fmtNum(SIM.drawMs, 1), Math.round(SIM.fps || 0))}` : '');
  // Compression gauge: one segment per level, lit up to the chosen one.
  const g = document.getElementById('rategauge'), n = SIM.levels.length || 1;
  if (g.childElementCount !== n) g.replaceChildren(...Array.from({ length: n }, () => document.createElement('i')));
  [...g.children].forEach((c, i) => c.classList.toggle('on', i <= f.level));
  if (f.downgraded) {
    const el = document.getElementById('alert');
    el.textContent = t('time.downgraded');
    setTimeout(() => { el.textContent = ''; }, 5000);
  }
  document.getElementById('lat').textContent = SIM.latency == null ? '' : t('time.latency', Math.round(SIM.latency));
  document.getElementById('godflag').textContent = f.god ? 'ARES' : '';
  document.getElementById('god').classList.toggle('on', f.god);
}

/** Shortest interval between two map pictures (ms): 10 per second. */
const MAP_MS = (() => { try { return Number(localStorage.getItem('storm.mapms')) || 100; } catch { return 100; } })();

// ---- Loading screen (26/11/2026): the STORM picture with live elements --------------------------
// Shown from the first paint (index.html) while the engine loads on its own thread, and again
// while a new simulation builds its world. Steps come from the engine (`load_progress`); inside a
// long step (the precomputed sonar tables) the bar creeps on towards the next one.
const LOAD_STEPS = ['load.base', 'load.scenario', 'load.land', 'load.roads', 'load.ocean', 'load.units', 'load.ready'];
const LOAD_AT = { 'load.base': 0.02, 'load.scenario': 0.08, 'load.land': 0.15, 'load.roads': 0.25, 'load.ocean': 0.35, 'load.units': 0.95, 'load.ready': 1 };
const LOADER = {
  el: document.getElementById('loading'), timer: null, clock: null, shown: 0, step: '', since: 0, last: null, scenario: '',
  tr(k, fallback, ...a) { const v = typeof t === 'function' ? t(k, ...a) : k; return v === k ? fallback : v; },
  begin(scenario) {
    const el = this.el;
    if (!el) return;
    clearTimeout(this.hideT);
    el.hidden = false; el.classList.remove('out', 'err');
    this.shown = 0; this.step = ''; this.since = performance.now(); this.scenario = scenario || ''; this.last = null;
    // A new simulation: the state of the previous load (ready) is ignored until the engine starts.
    this.stale = !!scenario;
    const bar = document.getElementById('ld-bar');
    if (!bar.children.length) for (let i = 0; i < 24; i++) bar.appendChild(document.createElement('i'));
    this.texts();
    this.draw();
    clearInterval(this.timer); clearInterval(this.clock);
    this.timer = setInterval(() => this.poll(), 150);
    this.clock = setInterval(() => this.dtg(), 1000);
    this.dtg();
  },
  /** Words in the language of the interface (French until the dictionary is there). */
  texts() {
    const set = (id, v) => { const n = document.getElementById(id); if (n) n.textContent = v; };
    set('ld-ex', this.scenario ? this.tr('load.exercise', `EXERCICE · ${this.scenario.toUpperCase()} · SIMULATION`, this.scenario.toUpperCase()) : this.tr('load.exercise_none', 'EXERCICE · SIMULATION'));
    set('ld-cls', this.tr('load.class', 'NON CLASSIFIÉ // ENTRAÎNEMENT'));
    set('ld-dtg-l', this.tr('load.dtg', 'GROUPE DATE-HEURE'));
    set('ld-l', this.tr('load.loading', 'CHARGEMENT'));
    set('ld-f', this.tr('load.friendly', 'Ami')); set('ld-h', this.tr('load.hostile', 'Hostile')); set('ld-u', this.tr('load.unknown', 'Inconnu'));
  },
  /** Centre of the theatre and its name, from the map data folder. */
  theatre(geo) {
    const b = geo && geo.vector_bounds, name = geo && geo.theatres && geo.theatres[0] && geo.theatres[0].name;
    const [lon, lat] = b ? [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2] : [20.5, 54.7];
    const dm = (v, w, p, n) => { const a = Math.abs(v), d = Math.floor(a), m = Math.round((a - d) * 60); return `${String(d).padStart(w, '0')}°${String(m).padStart(2, '0')}′${v >= 0 ? p : n}`; };
    document.getElementById('ld-pos').textContent = `${dm(lat, 2, 'N', 'S')} ${dm(lon, 3, 'E', 'W')}`;
    const th = name ? name.charAt(0).toUpperCase() + name.slice(1) : 'Baltique';
    document.getElementById('ld-th').textContent = this.tr('load.theatre', `THÉÂTRE ${th.toUpperCase()}`, th.toUpperCase());
  },
  dtg() {
    const d = new Date(), p = (x) => String(x).padStart(2, '0');
    const mon = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'][d.getUTCMonth()];
    const n = document.getElementById('ld-dtg');
    if (n) n.textContent = `${p(d.getUTCDate())}·${p(d.getUTCHours())}${p(d.getUTCMinutes())}Z ${mon} ${p(d.getUTCFullYear() % 100)}`;
  },
  async poll() {
    if (!tauri || this.busy) return;
    this.busy = true;
    try {
      const v = await tauri.core.invoke('load_progress');
      if (this.stale && v.step === 'load.ready') return;
      this.stale = false;
      if (v.scenario && v.scenario !== this.scenario) { this.scenario = v.scenario; this.texts(); }
      if (v.step && v.step !== this.step) { this.step = v.step; this.since = performance.now(); }
      this.last = v;
      if (v.error) { this.el.classList.add('err'); }
      this.draw();
    } catch { /* not yet */ } finally { this.busy = false; }
  },
  draw() {
    const v = this.last, step = this.step || 'load.base';
    const at = LOAD_AT[step] ?? 0, next = LOAD_AT[LOAD_STEPS[LOAD_STEPS.indexOf(step) + 1]] ?? 1;
    // Inside a step, the bar moves on towards the next one (time constant 2.5 s), never past it.
    const creep = at + (next - at) * 0.95 * (1 - Math.exp(-(performance.now() - this.since) / 2500));
    this.shown = Math.max(this.shown, v && v.ready ? 1 : creep);
    const pct = Math.min(100, Math.round(this.shown * 100));
    document.getElementById('ld-pct').textContent = `${pct} %`;
    const label = v && v.error ? v.error : this.tr(step, '…');
    document.getElementById('ld-step').textContent = this.scenario && !(v && v.error) ? `${label} — ${this.scenario}` : label;
    const cells = document.getElementById('ld-bar').children, lit = Math.round(this.shown * cells.length);
    for (let i = 0; i < cells.length; i++) { cells[i].className = i < lit - 1 || (pct === 100 && i < lit) ? 'on' : i === lit - 1 ? 'edge' : ''; }
  },
  /** Resolves once the engine has finished loading. */
  ready() {
    return new Promise((ok) => {
      const look = () => { if (this.last && this.last.ready && this.step === 'load.ready' || (this.last && this.last.error)) ok(this.last); else setTimeout(look, 120); };
      look();
    });
  },
  /** Runs `fn` once the picture has gone (panel windows and the home screen come after it). */
  after(fn) { if (!this.el || this.el.hidden) fn(); else (this.queue ||= []).push(fn); },
  /** The picture fades out (once the map has something to show). */
  finish(delay = 300) {
    if (!this.el || this.el.hidden) return;
    this.shown = 1; this.last = { ...(this.last || {}), ready: true }; this.draw();
    clearTimeout(this.hideT);
    this.hideT = setTimeout(() => {
      this.el.classList.add('out');
      clearInterval(this.timer); clearInterval(this.clock);
      this.hideT = setTimeout(() => { this.el.hidden = true; const q = this.queue || []; this.queue = []; for (const f of q) { try { f(); } catch (e) { report('loading', e); } } }, 800);
    }, delay);
  },
};
LOADER.begin('');

// ---- Replay (lot V0d, F-05 and F-141) ----------------------------------------------------------
// A copy of the simulation replayed from its start (or from the save it was loaded from) up to the
// moment the replay was opened, drawn on the map in place of the live picture: play, pause,
// speed, jump to an instant, Ares view or the view of one side. The running simulation is paused
// and receives no order while the replay is open; closing the replay gives the map back.
const REPLAY = {
  on: false, st: null, el: null, poll: null, dragging: false,
  async open() {
    if (this.on) return;
    try {
      const ch = new tauri.core.Channel();
      ch.onmessage = (buf) => { if (REPLAY.on) SIM.latest = buf; };
      const st = await tauri.core.invoke('replay_open', { channel: ch });
      this.on = true; this.st = st;
      this.bar();
      this.poll = setInterval(() => this.refresh(), 250);
      const al = document.getElementById('alert'); al.textContent = t('replay.opened'); setTimeout(() => { al.textContent = ''; }, 5000);
    } catch (e) { report('replay', e); window.alert(`${t('replay.failed')} ${e}`); }
  },
  async close() {
    if (!this.on) return;
    this.on = false;
    clearInterval(this.poll);
    if (this.el) this.el.hidden = true;
    await tauri.core.invoke('replay_close').catch(() => {});
    // The live picture comes back at the next frame of the engine.
    SIM.latest = SIM.lastBuf = null;
  },
  ctl(args) { return tauri.core.invoke('replay_control', args).catch((e) => report('replay', e)); },
  toggle() { if (this.st) this.ctl({ play: !this.st.playing }); },
  step(dir) {
    if (!this.st) return;
    const sp = this.st.speeds, i = Math.max(0, sp.indexOf(this.st.speed));
    this.ctl({ speed: sp[Math.max(0, Math.min(sp.length - 1, i + dir))] });
  },
  speedLabel(v) { return v >= 60 ? `×${v / 60} min/s` : `×${v}`; },
  bar() {
    if (!this.el) {
      this.el = document.createElement('div');
      this.el.id = 'replaybar';
      document.body.appendChild(this.el);
    }
    const st = this.st;
    this.el.innerHTML = `<b>${esc(t('replay.title'))}</b>
      <button class="mini" data-a="start" title="${esc(t('replay.to_start'))}">⏮</button>
      <button class="mini" data-a="play" title="${esc(t('replay.play'))}">▶</button>
      <select data-a="speed" title="${esc(t('replay.speed'))}">${st.speeds.map((v) => `<option value="${v}">${esc(this.speedLabel(v))}</option>`).join('')}</select>
      <input type="range" data-a="seek" min="${st.start}" max="${st.end}" step="100" value="${st.tick}" title="${esc(t('replay.seek'))}">
      <span class="rt" data-a="time"></span>
      <select data-a="view" title="${esc(t('replay.view'))}"><option value="ares">${esc(t('replay.view_ares'))}</option><option value="blue">${esc(t('replay.view_blue'))}</option><option value="red">${esc(t('replay.view_red'))}</option></select>
      <span class="rs" data-a="status"></span>
      <button class="mini" data-a="close" title="${esc(t('replay.close'))}">✕</button>`;
    this.el.hidden = false;
    const q = (a) => this.el.querySelector(`[data-a="${a}"]`);
    q('start').onclick = () => this.ctl({ seek: st.start });
    q('play').onclick = () => this.toggle();
    q('speed').value = String(st.speed);
    q('speed').onchange = (e) => this.ctl({ speed: Number(e.target.value) });
    const seek = q('seek');
    seek.oninput = () => { this.dragging = true; q('time').textContent = this.timeText(Number(seek.value)); };
    seek.onchange = () => { this.dragging = false; this.ctl({ seek: Number(seek.value) }); };
    q('view').value = st.view;
    q('view').onchange = (e) => this.ctl({ view: e.target.value });
    q('close').onclick = () => this.close();
    this.refresh();
  },
  timeText(tick) { return `${fmtClock(tick)} / ${fmtClock(this.st.end)}`; },
  async refresh() {
    if (!this.on || !this.el) return;
    const st = await tauri.core.invoke('replay_state').catch(() => null);
    if (!st || !this.on) return;
    if (!st.open) { this.close(); return; }
    this.st = st;
    const q = (a) => this.el.querySelector(`[data-a="${a}"]`);
    q('play').textContent = st.playing ? '❚❚' : '▶';
    if (!this.dragging) { q('seek').value = String(st.busy ? st.target : st.tick); q('time').textContent = this.timeText(st.tick); }
    if (document.activeElement !== q('speed')) q('speed').value = String(st.speed);
    const notes = [];
    if (st.busy) notes.push(t('replay.computing', fmtClock(st.target)));
    if (!st.from_start) notes.push(t('replay.from_save'));
    if (st.error) notes.push(st.error);
    q('status').textContent = notes.join(' · ');
    q('status').title = t('replay.seed', String(st.seed));
  },
  /** The time block of the bar shows the replay's speed. */
  time(f) {
    if (!this.st) return;
    document.getElementById('level').textContent = this.speedLabel(this.st.speed);
    document.getElementById('held').textContent = t('replay.badge');
  },
};

async function startSim(map) {
  // Frames the map actually draws per second (all causes: pictures, panning, zoom).
  let renders = 0;
  map.on('render', () => { renders += 1; });
  setInterval(() => { SIM.fps = renders; renders = 0; }, 1000);
  // The engine loads on its own thread (loading screen): wait until it is there.
  const lv = await LOADER.ready();
  const info = await tauri.core.invoke('sim_info');
  if (lv && lv.error) setTimeout(() => LOADER.finish(0), 4000);
  SIM.info = info;
  SIM.levels = info.levels;
  if (!info.ok) { report('engine', info.message); return; }
  for (const u of info.units) SIM.meta.set(u.id, u);
  setFormations(info);
  const ch = new tauri.core.Channel();
  // Lot V0d: while the replay is on the map, the live frames wait (the simulation is paused).
  ch.onmessage = (buf) => { if (!REPLAY.on) SIM.latest = buf; };
  await tauri.core.invoke('sim_subscribe', { channel: ch });
  startAlerts();
  // The picture goes once the first image of the world is on the map (6 s at most).
  { const t0 = performance.now(); const gone = () => { if (SIM.frame || performance.now() - t0 > 6000) LOADER.finish(); else setTimeout(gone, 150); }; gone(); }
  const tick = () => {
    // The units layer appears whenever both the style and the engine metadata are ready
    // (whichever comes last), and again after a theme change.
    if (!map.getSource('units')) { try { addUnits(map, mapTheme()); } catch { /* style not parsed yet */ } }
    // Performance (P, 21/11/2026): the map takes a new picture at most every MAP_MS (each new
    // GeoJSON is cut again into tiles by the map's worker); the time this costs shows in the bar.
    const now0 = performance.now();
    // The camera moved over a tilted map: aircraft symbols follow their stalks at once.
    let replay = false;
    if (!SIM.latest && SIM.camMoved && SIM.lastBuf && now0 - (SIM.lastDraw || 0) >= MAP_MS) { SIM.latest = SIM.lastBuf; replay = true; }
    if (SIM.latest && now0 - (SIM.lastDraw || 0) >= MAP_MS) {
      SIM.camMoved = false;
      SIM.lastBuf = SIM.latest;
      SIM.lastDraw = now0;
      const f = decode(SIM.latest instanceof ArrayBuffer ? SIM.latest : new Uint8Array(SIM.latest).buffer);
      SIM.latest = null;
      SIM.frame = f;
      if (!replay && !REPLAY.on) { checkStops(f); checkUntil(f); checkEnd(); SOUND.onFrame(f, null); }
      else if (REPLAY.on) SOUND.onFrame(f, null, { silent: true });
      for (const [seq, t0] of SIM.sent) {
        if (f.lastSeq >= seq) { SIM.latency = performance.now() - t0; SIM.sent.delete(seq); }
      }
      // Lot P10.99: first picture of a new world, the map goes to its theatre (Baltic, Black Sea…).
      if (SIM.placeTheatre && f.units.length && SIM.theatreAt) {
        SIM.placeTheatre = false;
        const live = f.units.filter((u) => u.alive);
        if (live.length) SIM.theatreAt(live.reduce((a, u) => a + u.lat, 0) / live.length, live.reduce((a, u) => a + u.lon, 0) / live.length);
      }
      const src = map.getSource('units');
      const uf = unitFeatures(f), ff = formationFeatures(f);
      if (src) src.setData(uf);
      const fsrc = map.getSource('formations');
      if (fsrc) fsrc.setData(ff);
      drawAar(f);
      if (!map.getSource('contacts')) { try { addContacts(map, mapTheme()); } catch { /* style not parsed yet */ } }
      const cf = contactFeatures(f);
      const cs = map.getSource('contacts'), ce = map.getSource('contact_err');
      if (cs) cs.setData(cf.points);
      // Error areas and bearing lines change slowly and are large to cut into tiles: once a
      // second at most (performance, P 21/11/2026).
      if (now0 - (SIM.ringsAt || 0) > 1000) {
        SIM.ringsAt = now0;
        if (ce) ce.setData(cf.rings);
        const cb = map.getSource('contact_brg');
        if (cb) cb.setData(cf.lines);
        const cbf = map.getSource('contact_brg_fill');
        if (cbf) cbf.setData(cf.sectors);
      }
      if (!map.getSource('munitions')) { try { addMunitions(map); } catch { /* style not parsed yet */ } }
      const mf = munitionFeatures(f);
      if (map.getSource('munitions')) { map.getSource('munitions').setData(mf.points); map.getSource('mun_tails').setData(mf.tails); map.getSource('mun_links').setData(mf.links); }
      if (MUN_HOVER.id != null) munitionHoverRefresh(map);
      drawDamage(map, f);
      STALK.feats = [uf.features, ff.features, cf.points.features];
      // Lot P9.7 (T): the camera follows the selection.
      if (KBD.track) { const ids = selectionIds(); const pos = f.units.filter((u) => u.alive && ids.includes(u.id));
        if (pos.length) map.jumpTo({ center: [pos.reduce((a, u) => a + u.lon, 0) / pos.length, pos.reduce((a, u) => a + u.lat, 0) / pos.length] }); else KBD.track = false; }
      map.triggerRepaint();
      showTime(f);
      if (REPLAY.on) REPLAY.time(f);
      const dt = performance.now() - now0;
      SIM.drawMs = SIM.drawMs == null ? dt : 0.9 * SIM.drawMs + 0.1 * dt;
    }
    requestAnimationFrame(tick);
  };
  // 3D view: crossing the tilt threshold moves the aircraft between the ground layers and the
  // overlay (one new picture); otherwise the overlay alone follows the camera.
  STALK.tilted = map.getPitch() > 5;
  map.on('move', () => { const tl = map.getPitch() > 5; if (tl !== STALK.tilted) { STALK.tilted = tl; SIM.camMoved = true; } });
  map.on('render', () => drawStalks(map));
  stalkPointer(map);
  requestAnimationFrame(tick);

  const control = (args) => {
    if (args.paused === true) SOUND.setSpeed(0, true);
    return tauri.core.invoke('sim_control', args).catch((e) => report('control', e));
  };
  // Lot V0d: during the replay, the time controls drive the replay (play, speed).
  // Registry 46.19 (P, 19/12/2026, Mac: Space « slow or not working »): the press is judged on the
  // last request when the frames have not shown it yet (two quick presses alternate), the button
  // shows it at once, and the press goes into the log to time the engine's answer.
  document.getElementById('play').onclick = () => {
    if (REPLAY.on) { REPLAY.toggle(); return; }
    const shown = !!(SIM.frame && SIM.frame.paused), now = performance.now();
    const cur = TIMEASK.want != null && now - TIMEASK.at < 2000 && shown !== TIMEASK.want ? TIMEASK.want : shown;
    const p = !cur;
    TIMEASK.want = p; TIMEASK.at = now;
    document.getElementById('play').textContent = p ? '▶' : '❚❚';
    diagLog('time', `${p ? 'pause' : 'run'} asked at tick ${SIM.frame ? SIM.frame.tick : '?'} (frame ${shown ? 'paused' : 'running'})`);
    control({ paused: p });
  };
  document.getElementById('slower').onclick = () => (REPLAY.on ? REPLAY.step(-1) : SIM.frame && control({ level: Math.max(0, SIM.frame.level - 1) }));
  document.getElementById('faster').onclick = () => (REPLAY.on ? REPLAY.step(1) : SIM.frame && control({ level: Math.min(SIM.levels.length - 1, SIM.frame.level + 1) }));
  // Save and load (lot P2, end-of-lot demonstration): STORMSAV files in Documents\STORM\sauvegardes.
  const flash = (t) => { const el = document.getElementById('alert'); el.textContent = t; setTimeout(() => { el.textContent = ''; }, 4000); };
  document.getElementById('save').onclick = async () => {
    try { const r = await tauri.core.invoke('sim_save'); flash(t('save.saved', r.name, Math.round(r.bytes / 1024))); }
    catch (e) { report('save', e); }
  };
  // Load window (R1, 26/11/2026): a titled dialog with one line per save (name, date, size),
  // closed by its button, by Escape or by a click outside.
  const panel = document.getElementById('saves');
  const closeSaves = () => { panel.style.display = 'none'; };
  const el = (tag, cls, text) => { const x = document.createElement(tag); if (cls) x.className = cls; if (text != null) x.textContent = text; return x; };
  document.getElementById('load').onclick = async () => {
    if (panel.style.display === 'block') { closeSaves(); return; }
    const list = await tauri.core.invoke('sim_saves').catch((e) => { report('saves', e); return []; });
    panel.replaceChildren();
    const hd = el('div', 'hd');
    hd.append(el('b', null, t('save.load_title')));
    const x = el('button', 'close', '✕'); x.title = t('save.close'); x.onclick = closeSaves;
    hd.append(x);
    panel.append(hd, el('div', 'sub', t('save.load_hint')));
    if (!list.length) panel.append(el('div', 'empty', t('save.none')));
    else {
      const head = el('div', 'row head');
      head.append(el('span', null, t('save.col_name')), el('span', null, t('save.col_date')), el('span', 'num', t('save.col_size')));
      panel.append(head);
    }
    for (const sv of list) {
      const b = el('button', 'row');
      const when = new Date(sv.modified * 1000).toLocaleString(I18N.lang === 'fr' ? 'fr-FR' : 'en-GB', { dateStyle: 'short', timeStyle: 'short' });
      b.append(el('span', 'name', sv.name.replace('.stormsav', '')), el('span', null, when), el('span', 'num', t('save.size', Math.round(sv.bytes / 1024))));
      b.onclick = async () => {
        closeSaves();
        loadingWorld(true);
        try {
          const info = await tauri.core.invoke('sim_load', { name: sv.name });
          applyWorld(info);
          flash(t('save.loaded', sv.name));
          // Registry V0b: an older save without the base fingerprint is loaded with a warning.
          if (info.warnings && info.warnings.length) window.alert(info.warnings.join('\n'));
        } catch (e) { report('load', e); window.alert(String(e)); } finally { loadingWorld(false); }
      };
      panel.appendChild(b);
    }
    panel.style.display = 'block';
  };
  window.addEventListener('keydown', (e) => { if (e.key === 'Escape' && panel.style.display === 'block') { e.stopPropagation(); closeSaves(); } }, true);
  window.addEventListener('mousedown', (e) => {
    if (panel.style.display === 'block' && !panel.contains(e.target) && e.target.id !== 'load' && !e.target.closest('#load')) closeSaves();
  }, true);

  // Captured before MapLibre, which otherwise zooms on + and -.
  // Menu shortcuts are handled here, not by the native menu (see ui.rs).
  window.addEventListener('keydown', (e) => {
    if (['SELECT', 'INPUT', 'TEXTAREA'].includes(e.target.tagName)) return;
    const id = menuKey(e);
    if (id) { e.preventDefault(); e.stopPropagation(); doMenu(id); return; }
    if (e.key === 'Escape' && RULER.on) { toggleRuler(map); return; }
    if (e.key === 'Escape' && SIGHT.on) { toggleSight(map); return; }
    if (e.key === 'Escape' && KBD.gotoMode) { KBD.gotoMode = false; map.getCanvas().style.cursor = ''; notice(t('kbd.goto_cancelled')); return; }
    if (e.key === 'Escape') select(map, null);
  }, true);

  // Selection and orders: click a unit to select it, then click the map to send it there.
  map.on('mousemove', (e) => { KBD.mouse = e.point; if (RULER.on) rulerMove(map, e.lngLat); munitionHover(map, e.point); });
  map.getCanvas().addEventListener('mouseleave', () => { MUN_HOVER.pending = null; munitionHoverEnd(); });
  map.on('dragstart', () => { if (KBD.track) { KBD.track = false; notice(t('kbd.track_off')); } });
  map.on('click', (e) => {
    if (BOX.justDone) { BOX.justDone = false; return; }
    // Point 7.12: the flight plan being edited takes the clicks on its route.
    if (FPED.id != null && fpClick(map, e)) return;
    // Lot P9.7: the ruler takes the clicks while it is on; « go to » sends the selection there.
    if (RULER.on) { rulerClick(map, e.lngLat); return; }
    if (SIGHT.on) { sightClick(map, e); return; }
    if (KBD.gotoMode) { KBD.gotoMode = false; map.getCanvas().style.cursor = ''; moveSelection(e.lngLat); return; }
    if (RADIAL.swallow) { RADIAL.swallow = false; return; }
    const ctrl = e.originalEvent.ctrlKey || e.originalEvent.metaKey;
    const hit = map.queryRenderedFeatures(e.point, { layers: ['units'] })[0];
    const fh = map.getLayer('formations') && map.queryRenderedFeatures(e.point, { layers: ['formations'] })[0];
    if (ctrl && (hit || fh)) {
      // Ctrl + click: add to the selection, or take out what is already in it.
      const cur = selectionIds(), add = hit ? stackIds(hit) : SIM.formations.get(fh.properties.fid).units;
      const inside = add.every((id) => cur.includes(id));
      selectGroup(map, inside ? cur.filter((id) => !add.includes(id)) : [...cur, ...add]);
      return;
    }
    if (hit) {
      // P, 20/12/2026: a click on a stack of our units selects them all; a second click, the one on top.
      const ids = stackIds(hit);
      const whole = SIM.group.length === ids.length && ids.every((id) => SIM.group.includes(id));
      if (ids.length > 1 && hit.properties.side === 0 && !whole) { selectGroup(map, ids); return; }
      select(map, hit.properties.id); return;
    }
    if (fh) { selectFormation(map, fh.properties.fid); return; }
    // Lot D2: a click on an identified contact shows it in the unit card; a click on any contact
    // is never a move order.
    const ch = map.getLayer('contacts') && map.queryRenderedFeatures(e.point, { layers: ['contacts'] })[0];
    if (ch) {
      const c = SIM.frame && SIM.frame.contacts.find((x) => x.contact === ch.properties.contact);
      // Request of P (18/12/2026): every contact opens the card, a short one until identified
      // (registry 46.8: an identified contact whose platform the map lacks opens it too).
      if (c) {
        // The unit card shows the contact (request of P, 02/12/2026), like a click on a unit.
        CARD.pub = JSON.stringify([[], null]);
        select(map, null);
        tauri.core.invoke('ui_select_contact', { contact: c.contact }).catch((err) => report('select', err));
        openPanel('card');
      } else notice(t('db.contact_unknown'));
      return;
    }
    // Point 27.62: a click on an air base opens its card.
    if (baseClick(map, e)) return;
    // Lot P11.3: a click on a satellite selects it (footprints), not a move order.
    const sh = map.getLayer('sat_pts') && map.queryRenderedFeatures(e.point, { layers: ['sat_pts'] })[0];
    if (sh) { selectSat(sh.properties.i, false); return; }
    // Lot P11.4: a click on an object of a space product opens the product.
    const ih = map.getLayer('intel_obj') && map.queryRenderedFeatures(e.point, { layers: ['intel_obj'] })[0];
    if (ih) { openProduct(ih.properties.p); return; }
    // Point 3.20 (Test 1 Naval, 02/12/2026): a plain click on the map no longer moves the selection
    // (a stray click had sent the Sachsen onto the enemy corvette); the move is explicit — right
    // click "Go here", or Insert then click — unless the player switches the old behaviour back on.
    if (OPTS.read('clickmove', '0') === '1') { moveSelection(e.lngLat); return; }
    if (selectionIds().some((id) => { const m = SIM.meta.get(id); return m && m.side === 0; })) {
      const now = performance.now();
      if (!KBD.moveHint || now - KBD.moveHint > 20000) { KBD.moveHint = now; notice(t('kbd.move_hint', KEYS.label(KEYS.map()['act:goto'] || '') || t('key.insert'))); }
    }
  });
  /** Send the selection to a point: a group keeps its shape, a formation takes its route. */
  function moveSelection(lngLat) {
    const e = { lngLat };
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
        sendOrder({ seq, unit: id, kind: 'goto', lat: e.lngLat.lat + u.lat - c[0], lon: e.lngLat.lng + u.lon - c[1] }).catch((err) => report('order', err));
      }
      return;
    }
    if (SIM.selFormation != null) {
      const fm = SIM.formations.get(SIM.selFormation);
      if (!fm || fm.side !== 0) return;
      SIM.sent.set(seq, performance.now());
      sendOrder({ seq, unit: SIM.selFormation, kind: 'formation_goto', lat: e.lngLat.lat, lon: e.lngLat.lng })
        .catch((err) => report('order', err));
      return;
    }
    if (SIM.selected == null) return;
    SIM.sent.set(seq, performance.now());
    sendOrder({ seq, unit: SIM.selected, kind: 'goto', lat: e.lngLat.lat, lon: e.lngLat.lng })
      .catch((err) => report('order', err));
  }
  SIM.moveSelection = moveSelection;
  // Shift + drag: box selection of the player's units (MapLibre's own box zoom is turned off).
  map.boxZoom.disable();
  const canvas = map.getCanvasContainer();
  canvas.addEventListener('mousedown', (ev) => {
    // The line-of-sight tool takes Shift + click for its viewshed.
    if (!ev.shiftKey || ev.button !== 0 || SIGHT.on) return;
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
    if ((e.key === 'f' || e.key === 'F') && !e.ctrlKey && !e.metaKey && SIM.selected != null && SIM.memberOf.has(SIM.selected) && e.target.tagName !== 'INPUT') selectFormation(map, SIM.memberOf.get(SIM.selected));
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
    popup.setLngLat(e.lngLat).setHTML(`<b>${m ? m.name : p.id}</b>${m && m.platform && m.platform !== m.name ? ' · ' + m.platform : ''}<br>${m ? (DOM_NAME[m.domain] ? t(DOM_NAME[m.domain]) : m.domain) : ''} · ${t(m && m.side === 1 ? 'side.red' : m && m.side >= 2 ? 'side.neutral' : 'side.blue')} · ${fmtSpd(p.spd / 3.6, m && m.domain === 'Ground')}`).addTo(map);
  });
  map.on('mouseleave', 'units', () => popup.remove());
  if (info.scenario) status(t('status.scenario', info.scenario, info.units.length));
  showBanner();
  // God eyes (lot P4.10, decision 4): the truth, for checking and debriefing; off by default.
  document.getElementById('god').onclick = () => (aresOn() ? setAres(false) : requestAres());
  // The ARES badge of the time bar: a click leaves Ares mode (P, 21/11/2026).
  const flag = document.getElementById('godflag');
  flag.title = t('tip.ares_off');
  flag.onclick = () => setAres(false);
  const cpop = new maplibregl.Popup({ closeButton: false, closeOnClick: false, offset: 14 });
  map.on('mousemove', 'contacts', (e) => {
    const p = e.features[0].properties, c = SIM.frame && SIM.frame.contacts.find((x) => x.contact === p.contact);
    if (!c) return;
    const pm = c.platform != null ? SIM.info.platforms[c.platform] : null;
    const by = SENSOR_KEYS.filter((_, i) => c.by & (1 << i)).map((k) => t(k)).join(', ') || t('contact.no_sensor');
    const deg = (x) => String(Math.round(x || 0) % 360).padStart(3, '0');
    const err = fmtDist(c.error);
    cpop.setLngLat(e.lngLat).setHTML(`<b>${t('contact.title', c.contact)}</b> — ${CLASS_KEYS[c.cls] ? t(CLASS_KEYS[c.cls]) : ''}${pm ? ' : ' + pm.name : c.domain ? ' : ' + (DOMAIN_KEYS[c.domain] ? t(DOMAIN_KEYS[c.domain]) : '') : ''}${c.iff && c.cls < 2 ? ` · ${t('contact.iff_hostile')}` : ''}${c.neutral ? ` · ${t('side.neutral')}` : ''}${c.posture ? ` · ${t(`posture.${c.posture}`)}` : ''}${c.count > 1 ? ` · ${t('contact.raid', c.count >= 4 ? '4+' : String(c.count))}` : ''}`
      + (c.passive ? `<br>${t('contact.passive', deg(c.brg))}` : `<br>${t('contact.track', err, fmtSpd(c.spd || 0, c.domain === 8), deg(c.hdg))}`)
      + `<br>${by}${c.age > 0 ? ` · ${t('contact.seen', fmtAge(c.age))}` : ''}`).addTo(map);
  });
  map.on('mouseleave', 'contacts', () => cpop.remove());
  startEnvironment(map);
  startCard();
  startLog();
  startContactList();
  LOADER.after(startPanels);
  startMenu();
  startRanges();
  startNets();
  startBases(map);
  startGnss();
  refreshTerritories();
  refreshRoeZones();
  startSpace();
  startAi();
  startOcean(map);
  startGroups(map);
  startRadial(map);
  startPlans(map);
  refreshDamage();
  LOADER.after(() => HOME.start());
  // Lot diffusion 2: the orbit question comes over the home screen, once.
  LOADER.after(() => ORBIT_ASK.start());
  // Map legend, shown by default (P, 30/11/2026).
  LOADER.after(() => { if (typeof LEGEND !== 'undefined') LEGEND.start(); });
  // A selection made in a panel window (order of battle, table view, "To do") may ask to centre.
  if (tauri) tauri.event.listen('centre', (e) => centreOn(map, e.payload.ids || []));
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
  refreshUnitRings(map);
  showSelection(t('card.group', ids.length), 0, moveHint());
  refreshCard();
}

/** The selection in the header: symbol of its side, name, what a click on the map does. */
function showSelection(name, side, hint) {
  document.getElementById('sel').textContent = name;
  document.getElementById('selhint').textContent = hint;
  const sym = document.getElementById('selsym');
  sym.className = name ? `s${side}` : '';
  // One of our units: the picture of its platform in place of the box (lot P10.107).
  const m = SIM.group.length || SIM.selFormation != null || SIM.selected == null ? null : SIM.meta.get(SIM.selected);
  const key = m && m.side === 0 ? m.platform_key : null;
  const p = key ? PHOTO.get(key, () => { if (SIM.selected === m.id) showSelection(name, side, hint); }) : null;
  sym.innerHTML = p ? PHOTO.thumb(p, 'selthumb') : '';
  sym.classList.toggle('photo', !!p);
}

/** Exercise banner above the map (proposal E), switched in View > Exercise banner. */
const BANNER = { on: (() => { try { return localStorage.getItem('storm.banner') !== '0'; } catch { return true; } })() };
function showBanner() {
  const el = document.getElementById('banner');
  el.textContent = t('banner.exercise', ((SIM.info && SIM.info.scenario) || 'STORM').toUpperCase());
  // The map window is titled after the exercise, banner shown or not.
  if (tauri) tauri.core.invoke('ui_title', { exercise: (SIM.info && SIM.info.scenario) || null }).catch(() => {});
  el.hidden = !BANNER.on;
  document.body.classList.toggle('banner', BANNER.on);
  if (SIM.map) SIM.map.resize();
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
  refreshUnitRings(map);
  if (map.getLayer('fselected')) map.setFilter('fselected', ['==', ['get', 'fid'], fid ?? -1]);
  const fm = fid == null ? null : SIM.formations.get(fid);
  showSelection(fm ? `${fm.name} · ${t('card.vehicles_n', fm.units.length)}` : '', fm ? fm.side : 0, fm ? (fm.side === 0 ? moveHint() : t('sel.hint_enemy')) : '');
  refreshCard();
}

function select(map, id) {
  SIM.selFormation = null;
  SIM.group = [];
  if (map.getLayer('fselected')) map.setFilter('fselected', ['==', ['get', 'fid'], -1]);
  SIM.selected = id;
  refreshUnitRings(map);
  const m = id == null ? null : SIM.meta.get(id);
  showSelection(m ? m.name : '', m ? m.side : 0, m ? (m.side === 0 ? moveHint() : t('sel.hint_enemy')) : '');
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

/** Weather-layer colours of the current theme. */
const WX = () => (mapTheme() || {}).weather || {};

function addEnvLayers(map) {
  if (map.getSource('night')) return;
  const [lo0, la0, lo1, la1] = NIGHT_BOUNDS;
  map.addSource('night', { type: 'image', url: nightCanvas.toDataURL(),
    coordinates: [[lo0, la1], [lo1, la1], [lo1, la0], [lo0, la0]] });
  // Below the units: night first, then the weather zones.
  const before = map.getLayer('selected') ? 'selected' : undefined;
  map.addLayer({ id: 'night', type: 'raster', source: 'night', layout: { visibility: ENV.night ? 'visible' : 'none' },
    paint: { 'raster-opacity': 1, 'raster-fade-duration': 0, 'raster-resampling': 'linear' } }, before);
  // Weather field, wind and fronts (lot P15).
  WXF.add(map, before);
}

function showEnv(env) {
  const wind = env.wind_speed > 0.2 ? t('env.wind', String(Math.round(env.wind_from) % 360).padStart(3, '0'), Math.round(env.wind_speed * 1.94384)) : t('env.calm');
  const vis = env.visibility >= 10000 ? t('env.vis', '10+') : t('env.vis', fmtNum(env.visibility / 1000, env.visibility < 2000 ? 1 : 0));
  const sky = t(env.sun_alt > -0.833 ? 'env.day' : env.sun_alt > -6 ? 'env.civil' : env.sun_alt > -12 ? 'env.nautical' : env.sun_alt > -18 ? 'env.astro' : 'env.night');
  const moon = env.moon_alt > 0 ? t('env.moon', Math.round(env.moon_illum * 100), Math.round(env.moon_alt)) : t('env.moon_set');
  document.getElementById('env').textContent =
    `${t('env.sun', env.sun_alt.toFixed(0), sky)} · ${moon} · ${wind} · ${vis}${env.precip ? ' · ' + env.precip : ''} · ${Math.round(env.temperature)} °C`;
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
        drawNight(env); ENV.drawn = true;
        const src = map.getSource('night');
        if (src) src.updateImage({ url: nightCanvas.toDataURL(), coordinates: src.coordinates });
      }
      showEnv(env);
      WXF.clock(env.tick);
      WXF.refresh(map, env.tick);
    } catch (e) { report('env', e); }
    setTimeout(poll, 1000);
  };
  map.on('style.load', () => { ENV.drawn = false; });
  map.on('moveend', () => { WXF.wantAt = Date.now(); WXF.refresh(map, WXF.lastTick); });
  map.on('mousemove', (e) => WXF.hover(map, e));
  map.on('mouseout', () => WXF.hover(map, null));
  map.on('movestart', () => WXF.hover(map, null));
  poll();
  const toggle = (id, key, layers, after) => {
    const b = document.getElementById(id);
    b.classList.toggle('on', ENV[key]);
    b.onclick = () => {
      ENV[key] = !ENV[key];
      b.classList.toggle('on', ENV[key]);
      try { localStorage.setItem(`storm.${key}`, ENV[key] ? '1' : '0'); } catch { /* storage unavailable */ }
      for (const l of layers) if (map.getLayer(l)) map.setLayoutProperty(l, 'visibility', ENV[key] ? 'visible' : 'none');
      if (after) after();
    };
  };
  toggle('night', 'night', ['night']);
  toggle('weather', 'weather', [], () => WXF.apply(map));
}

// ---- Contact list (lot P4.10, panel P-05) -----------------------------------------------------
function startContactList() {
  document.getElementById('clist').onclick = () => openPanel('contacts');
}

// ---- Sensor ranges of the selected unit (lot P4.10) ------------------------------------------
// Mine-hunting and side-scan sonars have their own colours (point 24.38).
const RANGES = { on: (() => { try { return localStorage.getItem('storm.ranges') === '1'; } catch { return false; } })() };
// Colours by kind (dictionary keys sent by the application): bright, or muted on graphite maps.
const RANGE_COLOR = { 'sensor.radar': '#ffd23f', 'sensor.esm': '#c792ea', 'sensor.visual': '#9be37a', 'sensor.ir': '#ff9f43', 'sensor.sonar_active': '#4fc3f7', 'sensor.sonar_passive': '#80deea', 'sensor.mine_hunting': '#b39ddb', 'sensor.side_scan': '#4db6ac' };
const RANGE_COLOR_MUTED = { 'sensor.radar': '#c7a458', 'sensor.esm': '#a79cc4', 'sensor.visual': '#93ae84', 'sensor.ir': '#c98f5f', 'sensor.sonar_active': '#86a6bf', 'sensor.sonar_passive': '#7fa8ad', 'sensor.mine_hunting': '#a596bf', 'sensor.side_scan': '#7fa9a3' };
// Weapons (lot P6.10): reds and pinks, apart from the sensors' colours.
const WEAPON_COLOR = { 'dw.gun': '#ff5252', 'dw.atgm': '#ff5fd2', 'dw.autocannon': '#ff9a9a', 'dw.mg': '#d9a0a0',
  'wk.missile': '#ff4040', 'wk.rocket': '#ff8a65', 'wk.bomb': '#ff8a65', 'wk.torpedo': '#ff6e9a', 'wk.gun': '#ff5252' };
const WEAPON_COLOR_MUTED = { 'dw.gun': '#c9705f', 'dw.atgm': '#c47a9a', 'dw.autocannon': '#d8957f', 'dw.mg': '#b8938a',
  'wk.missile': '#c9705f', 'wk.rocket': '#d08a6a', 'wk.bomb': '#d08a6a', 'wk.torpedo': '#c47a9a', 'wk.gun': '#c9705f' };
// Light maps (graphite day): the same hues, darkened to stay readable on a mid-grey sea.
const RANGE_COLOR_LIGHT = { 'sensor.radar': '#6b4e0c', 'sensor.esm': '#4f3f7a', 'sensor.visual': '#335c22', 'sensor.ir': '#7a4116', 'sensor.sonar_active': '#1d5279', 'sensor.sonar_passive': '#1f5a60', 'sensor.mine_hunting': '#4a3a73', 'sensor.side_scan': '#145a52' };
const WEAPON_COLOR_LIGHT = { 'dw.gun': '#8f2418', 'dw.atgm': '#82275a', 'dw.autocannon': '#9a3c28', 'dw.mg': '#6f4038',
  'wk.missile': '#8f2418', 'wk.rocket': '#93421f', 'wk.bomb': '#93421f', 'wk.torpedo': '#82275a', 'wk.gun': '#8f2418' };
const rangeColor = (k) => (mapTheme().light ? RANGE_COLOR_LIGHT : mapTheme().muted ? RANGE_COLOR_MUTED : RANGE_COLOR)[k] || '#cccccc';
const weaponColor = (k) => (mapTheme().light ? WEAPON_COLOR_LIGHT : mapTheme().muted ? WEAPON_COLOR_MUTED : WEAPON_COLOR)[k] || '#ff8080';
const DOMAINS = ['dom.air', 'dom.surface', 'dom.ground', 'dom.subsurface'];
const fmtKm = (r) => fmtDist(r * 1000);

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
  for (const [kind, b] of best) rings.push({ k: 's', r: b.r, c: rangeColor(kind), t: `${t(kind)} ${fmtKm(b.r)} ${t(b.r50 ? 'range.r50' : 'range.max')}` });
  const wbest = new Map();
  const keep = (key, r, c, text, k) => { if (r > 0 && (!wbest.has(key) || wbest.get(key).r < r)) wbest.set(key, { k, r, c, t: text }); };
  if (u.vehicle) for (const g of u.vehicle.guns) {
    const c = weaponColor(g.kind);
    keep(g.kind, g.range_km, c, `${t(g.kind)} ${fmtKm(g.range_km)} ${t('range.max')}`, 'w');
    if (g.practical_km < g.range_km - 0.05) keep(g.kind + ' p', g.practical_km, c, t('range.practical', t(g.kind), fmtKm(g.practical_km)), 'p');
  }
  for (const w of u.weapons || []) {
    const m = Math.max(...w.range_km);
    if (!(m > 0) || w.kind === 'wk.decoy') continue;
    const doms = DOMAINS.filter((_, i) => w.range_km[i] >= m - 1e-6).map((k) => t(k)).join(', ');
    keep(w.kind, m, weaponColor(w.kind), `${t(w.kind)} ${fmtKm(m)} (${doms})`, 'w');
  }
  rings.push(...wbest.values());
  // Options (lot P9.9): weapons, sensors or both.
  const shown = OPTS.ranges;
  for (let i = rings.length - 1; i >= 0; i--) if ((shown === 'weapons' && rings[i].k === 's') || (shown === 'sensors' && rings[i].k !== 's')) rings.splice(i, 1);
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
  el.innerHTML = legend.slice().reverse().map((g) => `<div><svg width="22" height="6"><line x1="0" y1="3" x2="22" y2="3" stroke="${g.c}" stroke-width="1.2" stroke-dasharray="${dash[g.k]}"/></svg> <span style="color:${mapTheme().light ? 'var(--t2)' : g.c}">${escHtml(g.t)}</span></div>`).join('');
  el.style.display = 'block';
  // Always just above the distance scale, whatever the height of the controls below it.
  const sc = document.querySelector('.maplibregl-ctrl-bottom-right');
  if (sc) el.style.bottom = `${Math.max(62, window.innerHeight - sc.getBoundingClientRect().top + 12)}px`;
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
        paint: { 'text-color': ['get', 'c'], ...OVERLAY_HALO(1, '#000000') } });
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
      map.addLayer({ id: 'nets', type: 'line', source: 'nets', filter: ['==', ['get', 'v'], 0], paint: { 'line-color': ['get', 'c'], 'line-width': 0.5, 'line-opacity': 0.55 } }, before);
      map.addLayer({ id: 'nets_voice', type: 'line', source: 'nets', filter: ['==', ['get', 'v'], 1], paint: { 'line-color': ['get', 'c'], 'line-width': 0.5, 'line-opacity': 0.45, 'line-dasharray': [3, 3] } }, before);
      map.addLayer({ id: 'net_pts', type: 'circle', source: 'net_pts', paint: {
        'circle-radius': ['match', ['get', 'k'], 'root', 13, 'jam', 18, 9], 'circle-color': 'rgba(0,0,0,0)',
        'circle-stroke-width': ['match', ['get', 'k'], 'root', 2, 1.2],
        'circle-stroke-color': ['match', ['get', 'k'], 'root', TAC().netRoot, 'jam', TAC().netJam, TAC().netCut],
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

// ---- Air bases on the map (point 27.62) ------------------------------------------------------------
// Each base of the scenario the player's side holds (or nobody known holds; all in Ares mode) has
// its APP-6 symbol (installation, airport) and its name; a click opens its card (installations in
// action, munition stock, aircraft based there) in the card window.
const BASES = { list: [], timer: null };
const BASE_SIDC = ['10032000001208030000', '10062000001208030000', '10012000001208030000'];
function drawBases(map) {
  if (!map || !map.getSource) return;
  const fc = { type: 'FeatureCollection', features: BASES.list.filter((b) => b.ship == null).map((b) => ({ type: 'Feature',
    properties: { i: b.index, n: b.name, s: BASE_SIDC[b.side == null ? 2 : b.side === 0 ? 0 : 1] }, geometry: { type: 'Point', coordinates: [b.lon, b.lat] } })) };
  try {
    for (const k of BASE_SIDC) if (!map.hasImage(k)) { const c = new ms.Symbol(k, app6Opts(22)).asCanvas(); map.addImage(k, c.getContext('2d').getImageData(0, 0, c.width, c.height)); }
    if (!map.getSource('airbases')) {
      map.addSource('airbases', { type: 'geojson', data: fc });
      const before = map.getLayer('units') ? 'units' : undefined;
      map.addLayer({ id: 'airbases', type: 'symbol', source: 'airbases',
        layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true, 'icon-size': ['interpolate', ['linear'], ['zoom'], 4, 0.4, 7, 0.65, 10, 0.9],
          'text-field': ['step', ['zoom'], '', 6, ['get', 'n']], 'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.4], 'text-anchor': 'top', 'text-optional': true },
        paint: { 'text-color': '#c9ced4', 'text-halo-color': 'rgba(0,0,0,.75)', 'text-halo-width': 1.2, 'icon-opacity': 0.9 } }, before);
    } else map.getSource('airbases').setData(fc);
  } catch { /* style being replaced: drawn again at the next refresh */ }
}
function refreshBases(map) {
  clearTimeout(BASES.timer);
  if (!tauri) return;
  tauri.core.invoke('sim_bases', { god: !!(SIM.frame && SIM.frame.god) }).then((l) => { BASES.list = l; drawBases(map); }).catch(() => {})
    .finally(() => { BASES.timer = setTimeout(() => refreshBases(map), 4000); });
}
function startBases(map) {
  refreshBases(map);
  map.on('style.load', () => setTimeout(() => drawBases(map), 0));
  map.on('mouseenter', 'airbases', () => { map.getCanvas().style.cursor = 'pointer'; });
  map.on('mouseleave', 'airbases', () => { map.getCanvas().style.cursor = ''; });
}
/** A click on a base opens its card (true when the click was on one). */
function baseClick(map, e) {
  const h = map.getLayer('airbases') && map.queryRenderedFeatures(e.point, { layers: ['airbases'] })[0];
  if (!h) return false;
  CARD.pub = JSON.stringify([[], null]);
  select(map, null);
  tauri.core.invoke('ui_select_base', { base: h.properties.i }).catch((err) => report('select', err));
  openPanel('card');
  return true;
}

// ---- GNSS jamming on the map (lot P11.5.g) -------------------------------------------------------
// Known jamming zones (full effect dark, ground radius light, airborne radius dashed), cells of
// degraded background quality for the player's side (moderate orange, poor red), and rings on
// the player's drones and ships without a satellite fix (doubtful position in red).
const GNSS = { on: (() => { try { return localStorage.getItem('storm.gnss') === '1'; } catch { return false; } })(), timer: null };
const GNSS_COL = ['#4fb3ff', '#ff5a4f', '#c58bff'];

/** Ring of `km` around a point (degrees), 72 points. */
function gnssRing(lat, lon, km) {
  const pts = [], R = 6371, d = km / R, la = lat * Math.PI / 180, lo = lon * Math.PI / 180;
  for (let i = 0; i <= 72; i++) {
    const b = (i / 72) * 2 * Math.PI;
    const la2 = Math.asin(Math.sin(la) * Math.cos(d) + Math.cos(la) * Math.sin(d) * Math.cos(b));
    const lo2 = lo + Math.atan2(Math.sin(b) * Math.sin(d) * Math.cos(la), Math.cos(d) - Math.sin(la) * Math.sin(la2));
    pts.push([lo2 * 180 / Math.PI, la2 * 180 / Math.PI]);
  }
  return pts;
}

function drawGnss(v) {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  const zones = [], lines = [], cells = [], units = [];
  // Lot 3.14 (03/12/2026): the legend says so when the scenario has no jamming source at all.
  GNSS.none = !!v && !!v.enabled && !v.zones.length && !v.cells.length;
  if (v && v.enabled) {
    for (const z of v.zones) {
      const c = GNSS_COL[z.kind] || GNSS_COL[1];
      zones.push({ type: 'Feature', properties: { c, o: 0.10 }, geometry: { type: 'Polygon', coordinates: [gnssRing(z.lat, z.lon, z.ground_km)] } });
      zones.push({ type: 'Feature', properties: { c, o: 0.22 }, geometry: { type: 'Polygon', coordinates: [gnssRing(z.lat, z.lon, z.full_km)] } });
      if (z.air_km > z.ground_km) lines.push({ type: 'Feature', properties: { c }, geometry: { type: 'LineString', coordinates: gnssRing(z.lat, z.lon, z.air_km) } });
      // Lot P11.6.g: satellite communications jamming, outlined in violet dots.
      if (z.sat) lines.push({ type: 'Feature', properties: { c: '#c084fc' }, geometry: { type: 'LineString', coordinates: gnssRing(z.lat, z.lon, z.ground_km) } });
    }
    for (const q of v.cells) {
      const [a, b, s] = [q.lat, q.lon, q.size];
      cells.push({ type: 'Feature', properties: { c: q.level === 2 ? '#ff5a4f' : '#ffb347' }, geometry: { type: 'Polygon', coordinates: [[[b, a], [b + s, a], [b + s, a + s], [b, a + s], [b, a]]] } });
    }
    for (const u of v.units) units.push({ type: 'Feature', properties: { d: u.sat ? 2 : u.doubtful ? 1 : 0 }, geometry: { type: 'Point', coordinates: [u.lon, u.lat] } });
  }
  try {
    if (!map.getSource('gnss_zones')) {
      map.addSource('gnss_cells', { type: 'geojson', data: fc(cells) });
      map.addSource('gnss_zones', { type: 'geojson', data: fc(zones) });
      map.addSource('gnss_air', { type: 'geojson', data: fc(lines) });
      map.addSource('gnss_units', { type: 'geojson', data: fc(units) });
      const before = map.getLayer('selected') ? 'selected' : undefined;
      map.addLayer({ id: 'gnss_cells', type: 'fill', source: 'gnss_cells', paint: { 'fill-color': ['get', 'c'], 'fill-opacity': 0.12 } }, before);
      map.addLayer({ id: 'gnss_zones', type: 'fill', source: 'gnss_zones', paint: { 'fill-color': ['get', 'c'], 'fill-opacity': ['get', 'o'] } }, before);
      map.addLayer({ id: 'gnss_air', type: 'line', source: 'gnss_air', paint: { 'line-color': ['get', 'c'], 'line-width': 1, 'line-opacity': 0.7, 'line-dasharray': [4, 3] } }, before);
      map.addLayer({ id: 'gnss_units', type: 'circle', source: 'gnss_units', paint: {
        'circle-radius': 14, 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-width': 1.5,
        'circle-stroke-color': ['match', ['get', 'd'], 1, '#ff5a4f', 2, '#c084fc', '#ffb347'], 'circle-stroke-opacity': 0.9 } }, before);
    } else {
      map.getSource('gnss_cells').setData(fc(cells));
      map.getSource('gnss_zones').setData(fc(zones));
      map.getSource('gnss_air').setData(fc(lines));
      map.getSource('gnss_units').setData(fc(units));
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
}

// ---- Territories (lot P12.6): blue, red and neutral land of the geopolitics, hidden by default ----
const TERR = { on: (() => { try { return localStorage.getItem('storm.territories') === '1'; } catch { return false; } })(), data: null, at: 0, timer: null };
// Charter colours (P, 29/11/2026): friendly steel blue, hostile brick, neutral grey.
const TERR_COL = ['#86a6bf', '#c9705f', '#8b9097'];

function drawTerritories() {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const feats = TERR.on && TERR.data ? TERR.data.flatMap((p) => p.rings.map((r) => ({ type: 'Feature', properties: { c: TERR_COL[p.side] || TERR_COL[2] }, geometry: { type: 'Polygon', coordinates: [r] } }))) : [];
  const fc = { type: 'FeatureCollection', features: feats };
  try {
    if (!map.getSource('territories')) {
      map.addSource('territories', { type: 'geojson', data: fc });
      const before = map.getLayer('gnss_cells') ? 'gnss_cells' : map.getLayer('selected') ? 'selected' : undefined;
      map.addLayer({ id: 'territories_fill', type: 'fill', source: 'territories', paint: { 'fill-color': ['get', 'c'], 'fill-opacity': 0.10 } }, before);
      map.addLayer({ id: 'territories_line', type: 'line', source: 'territories', paint: { 'line-color': ['get', 'c'], 'line-width': 1, 'line-opacity': 0.6 } }, before);
    } else map.getSource('territories').setData(fc);
  } catch { /* style being replaced: redrawn at the next refresh */ }
}

/** Territories fetched once a minute (a neutral country may join a side), drawn every 10 s. */
function refreshTerritories() {
  clearTimeout(TERR.timer);
  if (!TERR.on || !tauri) { drawTerritories(); return; }
  const now = performance.now();
  const fetch = !TERR.data || now - TERR.at > 60000 ? tauri.core.invoke('sim_geo_territories').then((d) => { TERR.data = d; TERR.at = now; }) : Promise.resolve();
  fetch.then(drawTerritories).catch((e) => report('territories', e)).finally(() => { TERR.timer = setTimeout(refreshTerritories, 10000); });
}

function setTerritories(on) {
  TERR.on = on;
  try { localStorage.setItem('storm.territories', on ? '1' : '0'); } catch { /* storage unavailable */ }
  MENUBAR.check('layer:territories', on);
  TERR.data = null;
  refreshTerritories();
}

// ---- Zones of engagement (F-34): rules of the player's side by zone, shown on demand ----------
const RZONE = { on: (() => { try { return localStorage.getItem('storm.roezones') !== '0'; } catch { return true; } })(), data: [], timer: null };
// Free green, tight amber, hold red.
const RZONE_COL = { 'roe.free': '#6fbf73', 'roe.tight': '#e0b04a', 'roe.hold': '#d9534f' };

function drawRoeZones() {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const zs = RZONE.on ? RZONE.data || [] : [];
  const feats = zs.map((z) => {
    const coords = z.polygon && z.polygon.length >= 3 ? [[...z.polygon.map(([la, lo]) => [lo, la]), [z.polygon[0][1], z.polygon[0][0]]]] : [ring(z.lon, z.lat, z.radius_km * 1000)];
    return { type: 'Feature', properties: { c: RZONE_COL[z.roe] || '#8b9097', t: `${z.name || t('rz.zone_n', z.id)} · ${t(z.roe)}` }, geometry: { type: 'Polygon', coordinates: coords } };
  });
  const fc = { type: 'FeatureCollection', features: feats };
  try {
    if (!map.getSource('roe_zones')) {
      map.addSource('roe_zones', { type: 'geojson', data: fc });
      const before = map.getLayer('selected') ? 'selected' : undefined;
      map.addLayer({ id: 'roe_zones_fill', type: 'fill', source: 'roe_zones', paint: { 'fill-color': ['get', 'c'], 'fill-opacity': 0.08 } }, before);
      map.addLayer({ id: 'roe_zones_line', type: 'line', source: 'roe_zones', paint: { 'line-color': ['get', 'c'], 'line-width': 0.8, 'line-opacity': 0.85, 'line-dasharray': [6, 3] } }, before);
      map.addLayer({ id: 'roe_zones_label', type: 'symbol', source: 'roe_zones', layout: { 'text-field': ['get', 't'], 'text-size': 11, 'symbol-placement': 'line', 'text-font': ['Noto Sans Regular'] },
        paint: { 'text-color': ['get', 'c'], 'text-halo-color': '#16181b', 'text-halo-width': 1 } }, before);
    } else map.getSource('roe_zones').setData(fc);
  } catch { /* style being replaced: redrawn at the next refresh */ }
}

/** Zones of engagement fetched every 3 s while the layer is on. */
function refreshRoeZones() {
  clearTimeout(RZONE.timer);
  if (!RZONE.on || !tauri) { drawRoeZones(); return; }
  tauri.core.invoke('sim_roe_zones').then((d) => { RZONE.data = d || []; drawRoeZones(); }).catch((e) => report('roe_zones', e))
    .finally(() => { RZONE.timer = setTimeout(refreshRoeZones, 3000); });
}

function setRoeZones(on) {
  RZONE.on = on;
  try { localStorage.setItem('storm.roezones', on ? '1' : '0'); } catch { /* storage unavailable */ }
  MENUBAR.check('layer:roezones', on);
  refreshRoeZones();
}

/** F-34: the Doctrine window asks for a zone of engagement drawn on the map (circle or polygon). */
function startDrawRoeZone(map, spec) {
  cancelDraw();
  if (spec.shape === 'polygon') {
    PLANS.draw = { roez: spec, path: [], closed: true };
    map.doubleClickZoom.disable();
    map.getCanvas().style.cursor = 'crosshair';
    notice(t('ed.pick_polygon'));
    return;
  }
  PLANS.draw = { roez: spec };
  map.getCanvas().style.cursor = 'crosshair';
  notice(t('rz.draw_circle'));
}

function sendRoeZone(spec, shape) {
  tauri.core.invoke('sim_roe_zone_set', { seq: ++SIM.seq, id: spec.id ?? null, level: spec.level || 'hold', ...shape })
    .then(() => { notice(t('rz.created')); if (!RZONE.on) setRoeZones(true); else setTimeout(refreshRoeZones, 300); }).catch((err) => report('roe_zone', err));
}

function refreshGnss() {
  clearTimeout(GNSS.timer);
  if (!GNSS.on || !tauri) { drawGnss(null); return; }
  tauri.core.invoke('sim_gnss', { god: !!(SIM.frame && SIM.frame.god) }).then(drawGnss).catch((e) => report('gnss', e))
    .finally(() => { GNSS.timer = setTimeout(refreshGnss, 5000); });
}

function startGnss() {
  const btn = document.getElementById('gnss');
  if (!btn) return;
  btn.classList.toggle('on', GNSS.on);
  btn.onclick = () => {
    GNSS.on = !GNSS.on;
    btn.classList.toggle('on', GNSS.on);
    try { localStorage.setItem('storm.gnss', GNSS.on ? '1' : '0'); } catch { /* storage unavailable */ }
    if (GNSS.on) notice(t('gnss.legend'));
    refreshGnss();
  };
  refreshGnss();
}

// ---- Space on the map (lot P11.3) ---------------------------------------------------------------
// Satellites known to the player (all of them in Ares), ground tracks of the chosen families
// (intelligence and early warning by default, decision of P 27/11/2026), footprints of the
// selected one: horizon at 10° and swath along the next ten minutes.
const SPACE = { on: (() => { try { return localStorage.getItem('storm.space_map') === '1'; } catch { return false; } })(), timer: null, sel: null, last: null };
const SPACE_FAMS = ['isr', 'warning', 'nav', 'comms', 'other'];
function spaceFamilies() {
  try { const v = JSON.parse(localStorage.getItem('storm.space_fams') || 'null'); if (Array.isArray(v)) return v; } catch { /* default */ }
  return ['isr', 'warning'];
}
const spaceColour = (s) => (s === 0 || s === 1 ? TAC().side[s] : '#a7adb5');

function drawSpace(v) {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  const fams = spaceFamilies();
  const onMap = spaceOnMapOnly();
  const shown = v && v.enabled ? v.sats.filter((s) => fams.includes(s.family) && (!onMap || s.i === SPACE.sel || coversMap(s))) : [];
  const tracks = [];
  for (const s of shown) for (const seg of s.track) tracks.push({ type: 'Feature', properties: { c: spaceColour(s.side), sel: s.i === SPACE.sel ? 1 : 0 }, geometry: { type: 'LineString', coordinates: seg } });
  const pts = shown.map((s) => ({ type: 'Feature', properties: { i: s.i, c: spaceColour(s.side), n: s.name, up: s.above ? 1 : 0, sel: s.i === SPACE.sel ? 1 : 0 }, geometry: { type: 'Point', coordinates: [s.lon, s.lat] } }));
  const foot = [];
  if (v && v.horizon && v.horizon.length > 3) foot.push({ type: 'Feature', properties: { k: 'h' }, geometry: { type: 'Polygon', coordinates: [v.horizon] } });
  if (v && v.swath && v.swath.length > 3) foot.push({ type: 'Feature', properties: { k: 's' }, geometry: { type: 'Polygon', coordinates: [v.swath] } });
  try {
    if (!map.getSource('sat_tracks')) {
      map.addSource('sat_tracks', { type: 'geojson', data: fc(tracks) });
      map.addSource('sat_foot', { type: 'geojson', data: fc(foot) });
      map.addSource('sat_pts', { type: 'geojson', data: fc(pts) });
      const before = map.getLayer('selected') ? 'selected' : undefined;
      map.addLayer({ id: 'sat_foot', type: 'fill', source: 'sat_foot', paint: { 'fill-color': ['match', ['get', 'k'], 's', '#ffd23f', '#a7adb5'], 'fill-opacity': ['match', ['get', 'k'], 's', 0.16, 0.05] } }, before);
      map.addLayer({ id: 'sat_foot_line', type: 'line', source: 'sat_foot', paint: { 'line-color': ['match', ['get', 'k'], 's', '#ffd23f', '#a7adb5'], 'line-width': 0.8, 'line-opacity': 0.7, 'line-dasharray': [3, 2] } }, before);
      map.addLayer({ id: 'sat_tracks', type: 'line', source: 'sat_tracks', paint: { 'line-color': ['get', 'c'], 'line-width': ['case', ['==', ['get', 'sel'], 1], 1.6, 0.7], 'line-opacity': ['case', ['==', ['get', 'sel'], 1], 0.9, 0.45], 'line-dasharray': [4, 3] } }, before);
      map.addLayer({ id: 'sat_pts', type: 'circle', source: 'sat_pts', paint: {
        'circle-radius': ['case', ['==', ['get', 'sel'], 1], 6, 4], 'circle-color': ['get', 'c'], 'circle-opacity': ['case', ['==', ['get', 'up'], 1], 1, 0.55],
        'circle-stroke-width': ['case', ['==', ['get', 'sel'], 1], 2, 1], 'circle-stroke-color': '#ffffff', 'circle-stroke-opacity': 0.8 } });
      map.addLayer({ id: 'sat_labels', type: 'symbol', source: 'sat_pts', layout: { 'text-field': ['get', 'n'], 'text-size': 10, 'text-font': ['Noto Sans Regular'], 'text-offset': [0, 1.1], 'text-anchor': 'top', 'text-allow-overlap': false },
        paint: { 'text-color': ['get', 'c'], 'text-halo-color': 'rgba(0,0,0,0.75)', 'text-halo-width': 1.2 } });
    } else {
      map.getSource('sat_tracks').setData(fc(tracks));
      map.getSource('sat_foot').setData(fc(foot));
      map.getSource('sat_pts').setData(fc(pts));
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
}

function refreshSpace() {
  clearTimeout(SPACE.timer);
  if (!SPACE.on || !tauri) { drawSpace(null); return; }
  tauri.core.invoke('sim_space', { god: !!(SIM.frame && SIM.frame.god), families: spaceFamilies(), tracks: true, selected: SPACE.sel })
    .then((v) => { SPACE.last = v; if (!v.enabled && !SPACE.warned) { SPACE.warned = true; notice(t('space.off')); } drawSpace(v); })
    .catch((e) => report('space', e))
    .finally(() => { SPACE.timer = setTimeout(refreshSpace, 2000); });
}

// ---- Space intelligence on the map (lot P11.4) -----------------------------------------------
// The player's waiting requests (dashed circles), the scenes of the products of the last 12 hours
// and their objects (by class: grey detected, amber classified, red identified); the emitters of
// the latest electronic intelligence product as error circles.
const INTEL = { timer: null, last: null };
const INTEL_C = { detected: '#38d9ff', classified: '#ffb000', identified: '#ff3b30' };
function openProduct(id) { try { localStorage.setItem('storm.intel_product', String(id)); } catch { /* storage unavailable */ } openPanel('product'); }
function drawIntel(v) {
  const map = SIM.map;
  if (!map || !map.isStyleLoaded()) return;
  const req = [], scenes = [], objs = [], errs = [];
  if (v && v.enabled) {
    for (const r of v.requests.filter((x) => x.state === 'pending')) {
      req.push({ type: 'Feature', properties: { t: `${t('intel.req_label', r.num)}${r.sat ? ` · ${r.sat} ${spaceHm(r.at)}` : ''}` }, geometry: { type: 'Polygon', coordinates: [ring(r.lon, r.lat, r.radius_km * 1000)] } });
    }
    const recent = v.products.filter((p) => p.ready >= v.now - 12 * 3600);
    const latest = {};
    for (const p of recent) {
      // Electronic intelligence and ocean surveillance: the latest product of each, error circles.
      if (p.sensor === 'sigint' || p.sensor === 'ocean') {
        if (latest[p.sensor]) continue;
        latest[p.sensor] = true;
        for (const o of p.objects) {
          errs.push({ type: 'Feature', properties: { p: p.id }, geometry: { type: 'Polygon', coordinates: [ring(o.lon, o.lat, o.error_m)] } });
          objs.push({ type: 'Feature', properties: { p: p.id, c: INTEL_C[o.class], t: o.label }, geometry: { type: 'Point', coordinates: [o.lon, o.lat] } });
        }
        continue;
      }
      scenes.push({ type: 'Feature', properties: { t: t('intel.scene_label', p.id, spaceHm(p.shot)) }, geometry: { type: 'Polygon', coordinates: [ring(p.lon, p.lat, p.radius_km * 1000)] } });
      for (const o of p.objects) objs.push({ type: 'Feature', properties: { p: p.id, c: INTEL_C[o.class], t: o.class === 'detected' ? '' : o.label }, geometry: { type: 'Point', coordinates: [o.lon, o.lat] } });
    }
  }
  const fc = (f) => ({ type: 'FeatureCollection', features: f });
  try {
    if (!map.getSource('intel_req')) {
      map.addSource('intel_req', { type: 'geojson', data: fc(req) });
      map.addSource('intel_scene', { type: 'geojson', data: fc(scenes) });
      map.addSource('intel_err', { type: 'geojson', data: fc(errs) });
      map.addSource('intel_obj', { type: 'geojson', data: fc(objs) });
      const c = '#c9b458';
      map.addLayer({ id: 'intel_err', type: 'fill', source: 'intel_err', paint: { 'fill-color': '#e0a43a', 'fill-opacity': 0.08, 'fill-outline-color': 'rgba(224,164,58,0.5)' } });
      map.addLayer({ id: 'intel_req', type: 'line', source: 'intel_req', paint: { 'line-color': c, 'line-width': 0.8, 'line-dasharray': [2, 2] } });
      map.addLayer({ id: 'intel_req_label', type: 'symbol', source: 'intel_req', layout: { 'text-field': ['get', 't'], 'text-size': 11, 'text-font': ['Noto Sans Regular'], 'symbol-placement': 'point' }, paint: { 'text-color': c, ...OVERLAY_HALO(1) } });
      map.addLayer({ id: 'intel_scene', type: 'line', source: 'intel_scene', paint: { 'line-color': c, 'line-width': 1, 'line-opacity': 0.7 } });
      map.addLayer({ id: 'intel_scene_label', type: 'symbol', source: 'intel_scene', layout: { 'text-field': ['get', 't'], 'text-size': 10, 'text-font': ['Noto Sans Regular'] }, paint: { 'text-color': c, 'text-opacity': 0.8, ...OVERLAY_HALO(1) } });
      map.addLayer({ id: 'intel_obj', type: 'circle', source: 'intel_obj', paint: { 'circle-radius': 5, 'circle-color': ['get', 'c'], 'circle-stroke-color': '#000', 'circle-stroke-width': 1.5 } });
      map.addLayer({ id: 'intel_obj_label', type: 'symbol', source: 'intel_obj', minzoom: 9, layout: { 'text-field': ['get', 't'], 'text-size': 10, 'text-font': ['Noto Sans Regular'], 'text-offset': [0.8, 0], 'text-anchor': 'left' }, paint: { 'text-color': ['get', 'c'], ...OVERLAY_HALO(1) } });
    } else {
      map.getSource('intel_req').setData(fc(req));
      map.getSource('intel_scene').setData(fc(scenes));
      map.getSource('intel_err').setData(fc(errs));
      map.getSource('intel_obj').setData(fc(objs));
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
}
function spaceHm(unix) { const d = new Date(unix * 1000), p2 = (n) => String(n).padStart(2, '0'); return `${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}`; }
function refreshIntel() {
  clearTimeout(INTEL.timer);
  if (!tauri) return;
  tauri.core.invoke('sim_intel', { god: !!(SIM.frame && SIM.frame.god) })
    .then((v) => { INTEL.last = v; drawIntel(v); })
    .catch(() => {})
    .finally(() => { INTEL.timer = setTimeout(refreshIntel, 3000); });
}

/** Select a satellite (map click or the Space panel): footprints drawn, its card shown in the
 *  card window (lot P11.3 bis), map centred on request. */
function selectSat(i, centre) {
  SPACE.sel = i;
  try { localStorage.setItem('storm.space_sel', SPACE.sel == null ? '' : String(SPACE.sel)); } catch { /* storage unavailable */ }
  if (!SPACE.on) {
    SPACE.on = true; document.getElementById('space').classList.add('on'); MENUBAR.check('layer:space', true);
    try { localStorage.setItem('storm.space_map', '1'); } catch { /* storage unavailable */ }
    applyGlobe(true);
  }
  if (i != null && tauri) { tauri.core.invoke('ui_select_sat', { sat: i }).catch((e) => report('select', e)); openPanel('card'); }
  if (centre && SPACE.last) { const s = SPACE.last.sats.find((x) => x.i === i); if (s) SIM.map.flyTo({ center: [s.lon, s.lat], zoom: Math.min(SIM.map.getZoom(), 3), duration: 800 }); }
  refreshSpace();
}

// Globe in space mode (P, 27/11/2026): the space layer releases the theatre bounds and shows the
// Earth as a globe, with a coarse land outline of the world (Natural Earth 1:110 m, public
// domain) under the theatre's own map; off, back to the flat theatre map and its bounds.
const THEATRE_VIEW = { bounds: [[-12, 34], [50, 72]], minZoom: 3.5 };
// On the globe, the basemap names (countries, capitals, cities) are faded so that they do not
// hide the satellites and their names (P, 27/11/2026); their own opacity comes back off the globe.
const GLOBE_LABEL_OPACITY = { 'text-opacity': 0.3, 'icon-opacity': 0.2 };
const BASE_LABEL_SOURCES = new Set(['protomaps', 'overview']);
let labelsSaved = null;
function fadeBaseLabels(map, on) {
  const ids = map.getStyle().layers.filter((l) => l.type === 'symbol' && BASE_LABEL_SOURCES.has(l.source)).map((l) => l.id);
  if (on) {
    if (!labelsSaved) labelsSaved = new Map();
    for (const id of ids) {
      if (!labelsSaved.has(id)) labelsSaved.set(id, Object.fromEntries(Object.keys(GLOBE_LABEL_OPACITY).map((k) => [k, map.getPaintProperty(id, k)])));
      for (const [k, v] of Object.entries(GLOBE_LABEL_OPACITY)) map.setPaintProperty(id, k, v);
    }
  } else if (labelsSaved) {
    for (const id of ids) {
      const old = labelsSaved.get(id);
      if (old) for (const [k, v] of Object.entries(old)) map.setPaintProperty(id, k, v);
    }
    labelsSaved = null;
  }
}
function applyGlobe(on) {
  const map = SIM.map;
  if (!map || !map.getStyle) return;
  try {
    if (on) {
      map.setMaxBounds(null);
      map.setMinZoom(0);
      if (!map.getSource('world')) map.addSource('world', { type: 'geojson', data: 'world.json' });
      const layers = map.getStyle().layers;
      const first = layers.find((l) => l.type !== 'background');
      const land = map.getLayer('ne_land') ? map.getPaintProperty('ne_land', 'fill-color') : '#2c3036';
      if (!map.getLayer('world_land')) map.addLayer({ id: 'world_land', type: 'fill', source: 'world', paint: { 'fill-color': land || '#2c3036' } }, first && first.id);
      if (!map.getLayer('world_coast')) map.addLayer({ id: 'world_coast', type: 'line', source: 'world', paint: { 'line-color': '#7fa3c0', 'line-width': 0.6, 'line-opacity': 0.5 } }, first && first.id);
      map.setProjection({ type: 'globe' });
      fadeBaseLabels(map, true);
    } else {
      map.setProjection({ type: 'mercator' });
      fadeBaseLabels(map, false);
      for (const id of ['world_coast', 'world_land']) if (map.getLayer(id)) map.removeLayer(id);
      map.setMinZoom(THEATRE_VIEW.minZoom);
      map.setMaxBounds(THEATRE_VIEW.bounds);
    }
  } catch (e) { report('globe', e); }
}

/** Whether a satellite covers the map in view (its ground seen above 10° meets the view) or
 *  crosses it (a point of its track inside): the "on the map only" option (P, 27/11/2026). */
function coversMap(s) {
  const b = SIM.map.getBounds();
  const w = b.getWest(), e = b.getEast(), so = b.getSouth(), n = b.getNorth();
  if (e - w >= 300) return true;
  const norm = (lon) => { let x = lon; while (x < w - 180) x += 360; while (x > e + 180) x -= 360; return x; };
  const inBox = (lon, lat) => { const x = norm(lon); return x >= w && x <= e && lat >= so && lat <= n; };
  if (inBox(s.lon, s.lat)) return true;
  const x = norm(s.lon), cx = Math.min(Math.max(x, w), e), cy = Math.min(Math.max(s.lat, so), n);
  const r = Math.PI / 180, dl = (cx - x) * r, a = s.lat * r, c = cy * r;
  const d = 6371 * Math.acos(Math.min(1, Math.sin(a) * Math.sin(c) + Math.cos(a) * Math.cos(c) * Math.cos(dl)));
  if (d <= s.reach_km) return true;
  return s.track.some((seg) => seg.some((p) => inBox(p[0], p[1])));
}
const spaceOnMapOnly = () => { try { return localStorage.getItem('storm.space_onmap') !== '0'; } catch { return true; } };

function startSpace() {
  const btn = document.getElementById('space');
  btn.classList.toggle('on', SPACE.on);
  btn.onclick = () => {
    SPACE.on = !SPACE.on;
    btn.classList.toggle('on', SPACE.on);
    try { localStorage.setItem('storm.space_map', SPACE.on ? '1' : '0'); } catch { /* storage unavailable */ }
    applyGlobe(SPACE.on);
    refreshSpace();
  };
  // The Space panel changes the families or the "on the map only" option.
  window.addEventListener('storage', (e) => { if ((e.key === 'storm.space_fams' || e.key === 'storm.space_onmap') && SPACE.on) refreshSpace(); });
  const map = SIM.map;
  // A new map style comes back flat: the globe is set again; the view is shared with the panel.
  map.on('style.load', () => { labelsSaved = null; if (SPACE.on) applyGlobe(true); });
  const publish = () => { try { const b = map.getBounds(); localStorage.setItem('storm.map_bounds', JSON.stringify([b.getWest(), b.getSouth(), b.getEast(), b.getNorth()])); } catch { /* storage unavailable */ } };
  map.on('moveend', () => { publish(); if (SPACE.on && SPACE.last) drawSpace(SPACE.last); });
  publish();
  if (SPACE.on) applyGlobe(true);
  refreshSpace();
  refreshIntel();
}

// ---- Missions and AI decisions (lot P8.8) ----------------------------------------------------
const AIV = { on: (() => { try { return localStorage.getItem('storm.aiv') === '1'; } catch { return false; } })(), timer: null };
const SIDE_C = () => TAC().side;

/** A circle of `r` metres around (lon, lat) as a polygon ring. */
function ring(lon, lat, r) {
  const pts = [];
  for (let i = 0; i <= 48; i++) {
    const a = (i / 48) * 2 * Math.PI;
    pts.push([lon + (r / 111320 / Math.cos(lat * Math.PI / 180)) * Math.sin(a), lat + (r / 110540) * Math.cos(a)]);
  }
  return pts;
}

/** A mission's outline: its polygon when the scenario drew one (lot ED3 bis), its circle otherwise. */
function zoneRing(m, radius) {
  if (m.poly && m.poly.length > 2) { const r = m.poly.map(([la, lo]) => [lo, la]); r.push(r[0]); return r; }
  return ring(m.lon, m.lat, radius);
}

function drawAi(v) {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  // The player's own missions have their layer (lot P9.4).
  if (v) v = { ...v, missions: v.missions.filter((m) => m.side !== 0) };
  const zones = v ? v.missions.map((m) => ({ type: 'Feature', properties: { c: SIDE_C()[m.side] || '#ccc', t: `${m.label} · ${m.units}` }, geometry: { type: 'Polygon', coordinates: [zoneRing(m, m.radius)] } })) : [];
  const labels = v ? v.missions.map((m) => ({ type: 'Feature', properties: { c: SIDE_C()[m.side] || '#ccc', t: `${m.name} (${m.units})` }, geometry: { type: 'Point', coordinates: [m.lon, m.lat] } })) : [];
  try {
    if (!map.getSource('ai_zones')) {
      map.addSource('ai_zones', { type: 'geojson', data: fc(zones) });
      map.addSource('ai_labels', { type: 'geojson', data: fc(labels) });
      const before = map.getLayer('selected') ? 'selected' : undefined;
      map.addLayer({ id: 'ai_zones', type: 'line', source: 'ai_zones', paint: { 'line-color': ['get', 'c'], 'line-width': 1, 'line-opacity': 0.75, 'line-dasharray': [2, 2] } }, before);
      map.addLayer({ id: 'ai_labels', type: 'symbol', source: 'ai_labels', layout: { 'text-field': ['get', 't'], 'text-size': 11, 'text-font': ['Noto Sans Regular'], 'text-allow-overlap': false },
        paint: { 'text-color': ['get', 'c'], ...OVERLAY_HALO(1) } }, before);
    } else {
      map.getSource('ai_zones').setData(fc(zones));
      map.getSource('ai_labels').setData(fc(labels));
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
  // The decisions are shown in their own window (lot P9.1).
}

// ---- The player's missions on the map, and drawing a new one (lot P9.4) ----------------------
const PLANS = { timer: null, draw: null };

/** Requirement F-30: progress of a naval mission (mines laid, lanes searched, ships of a convoy). */
function navText(m) {
  const p = m.naval;
  if (!p) return '';
  if (m.kind === 'mk.mine_lay') return t('nav.laid', p.laid, p.count);
  if (m.kind === 'mk.convoy') return t('nav.convoy', p.ships - p.lost, p.ships, p.lost);
  return t('nav.lanes', p.lanes, p.total);
}

function drawPlans(v) {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  const act = v ? v.missions.filter((m) => m.state === 'active' && m.radius_km > 0) : [];
  // Point 26.15: tanker racetracks have their own layer (dash-dot) and label (fuel to give).
  const isTk = (m) => m.kind === 'mk.tanker';
  // Point 26.16: airborne early warning racetracks too (a thin line in a wide pale band, the
  // radar's cover suggested), distinct from the patrols and the tankers.
  const isAew = (m) => m.kind === 'mk.aew';
  // Lot V0d: electronic support racetracks (zone or axis): a dotted double line between the ends
  // of the racetrack, its zone drawn as the others; brighter while its aircraft jam.
  const ewt = act.filter((m) => m.ew).map((m) => ({ type: 'Feature', properties: { units: m.units.length, jam: m.ew.jamming > 0 ? 1 : 0 },
    geometry: { type: 'LineString', coordinates: m.ew.track.map((p) => [p[1], p[0]]) } }));
  const azones = act.filter(isAew).map((m) => ({ type: 'Feature', properties: { units: m.units.length }, geometry: { type: 'Polygon', coordinates: [zoneRing(m, m.radius_km * 1000)] } }));
  const zones = act.filter((m) => !isTk(m) && !isAew(m) && !(m.ew && m.ew.axis) && !m.screen).map((m) => ({ type: 'Feature', properties: { units: m.units.length }, geometry: { type: 'Polygon', coordinates: [zoneRing(m, m.radius_km * 1000)] } }));
  const tzones = act.filter(isTk).map((m) => ({ type: 'Feature', properties: { units: m.units.length }, geometry: { type: 'Polygon', coordinates: [zoneRing(m, m.radius_km * 1000)] } }));
  const labels = act.map((m) => ({ type: 'Feature', properties: { t: isTk(m) ? `${m.name} · ${t('al.track')} (${m.units.length})${m.offload_kg != null ? ` · ${t('al.track_offload', fmtNum(m.offload_kg / 1000, 1))}` : ''}`
    : m.ew ? `${m.name} · ${t('ews.track')} (${m.units.length})${m.ew.jamming > 0 ? ` · ${t('ews.jamming', m.ew.jamming)}` : ''}`
    : `${m.name} · ${t(m.kind)} (${m.units.length})${m.naval ? ` · ${navText(m)}` : ''}${m.screen ? '' : ` · ${zoneKm(m.radius_km)}`}` }, geometry: { type: 'Point', coordinates: [m.lon, m.lat] } }));
  // Point 7.4: waiting missions dashed and paler; a thin dashed line from the zone of A to the
  // zone of each live mission chained after it (edge to edge when the zones are circles).
  const wait = v ? v.missions.filter((m) => m.state === 'waiting' && m.radius_km > 0) : [];
  const wzones = wait.map((m) => ({ type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [zoneRing(m, m.radius_km * 1000)] } }));
  for (const m of wait) labels.push({ type: 'Feature', properties: { t: `${m.name} · ${t(m.kind)} (${t('mission.waiting')}) · ${zoneKm(m.radius_km)}` }, geometry: { type: 'Point', coordinates: [m.lon, m.lat] } });
  const chain = [];
  for (const b of v ? v.missions : []) {
    if (!b.after || !(b.state === 'active' || b.state === 'waiting') || !(b.radius_km > 0)) continue;
    const a = v.missions.find((x) => x.id === b.after.mission);
    if (!a || !(a.radius_km > 0)) continue;
    const d = haversineM({ lat: a.lat, lng: a.lon }, { lat: b.lat, lng: b.lon });
    if (d < 1) continue;
    // Points on the line A→B, at the edge of each circle (straight in degrees: short distances).
    const f0 = Math.min(0.45, (a.radius_km * 1000) / d), f1 = Math.max(0.55, 1 - (b.radius_km * 1000) / d);
    const pt = (f) => [a.lon + (b.lon - a.lon) * f, a.lat + (b.lat - a.lat) * f];
    chain.push({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: d > (a.radius_km + b.radius_km) * 1000 ? [pt(f0), pt(f1)] : [[a.lon, a.lat], [b.lon, b.lat]] } });
  }
  // Lot P26: the release line of each live strike mission with a stand-off release: a thin
  // dashed circle around the zone centre, labelled small at its northern point.
  const rel = [], relLabels = [];
  for (const m of (v ? v.missions : []).filter((x) => (x.state === 'active' || x.state === 'waiting') && x.standoff && x.standoff.on && x.standoff.distance_km > 0)) {
    const r = m.standoff.distance_km * 1000;
    rel.push({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: ring(m.lon, m.lat, r) } });
    relLabels.push({ type: 'Feature', properties: { t: `${t('so.line')} · ${m.name} · ${fmtNum(m.standoff.distance_km, 0)} km` },
      geometry: { type: 'Point', coordinates: [m.lon, m.lat + r / 110540] } });
  }
  const c = SIDE_C()[0] || '#86a6bf';
  // Lot P10.96: zones searched by the player's loitering munitions, dashed.
  const lz = v && v.loiter ? v.loiter : [];
  const lzones = lz.map((z) => ({ type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [ring(z.lon, z.lat, z.radius_km * 1000)] } }));
  for (const z of lz) labels.push({ type: 'Feature', properties: { t: `${z.name} · ${t('loiter.label')}` }, geometry: { type: 'Point', coordinates: [z.lon, z.lat] } });
  // Lot M11: zones being mined (dashed) and the mines the side knows (dots).
  for (const z of (v && v.lays) || []) {
    lzones.push({ type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [ring(z.lon, z.lat, z.radius_km * 1000)] } });
    labels.push({ type: 'Feature', properties: { t: `${z.name} · ${t('mines.label')}` }, geometry: { type: 'Point', coordinates: [z.lon, z.lat] } });
  }
  // Requirement F-30: the itinerary of each active convoy (dashed line from its gathering point
  // to its destination, labelled at both ends).
  for (const m of (v ? v.missions : []).filter((x) => (x.state === 'active' || x.state === 'waiting') && x.route && x.route.length >= 2)) {
    lzones.push({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: m.route.map((p) => [p[1], p[0]]) } });
    const a = m.route[0], b = m.route[m.route.length - 1];
    labels.push({ type: 'Feature', properties: { t: `${m.name} · ${t(m.kind)} (${m.units.length})${m.naval ? ` · ${navText(m)}` : ''}` }, geometry: { type: 'Point', coordinates: [a[1], a[0]] } });
    labels.push({ type: 'Feature', properties: { t: `${m.name} · ${t('nav.destination')}` }, geometry: { type: 'Point', coordinates: [b[1], b[0]] } });
  }
  // Registry 26.18: channels the side knows (dashed lines, labelled).
  for (const ch of (v && v.channels) || []) {
    if (ch.points.length < 2) continue;
    lzones.push({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: ch.points.map((p) => [p[1], p[0]]) } });
    const a = ch.points[0], b = ch.points[ch.points.length - 1];
    labels.push({ type: 'Feature', properties: { t: t('channel.label', fmtNum(ch.width_m / 1000, 1)) }, geometry: { type: 'Point', coordinates: [(a[1] + b[1]) / 2, (a[0] + b[0]) / 2] } });
  }
  // Requirement F-31: the line of each live screen (dashed) and its fallback point, labelled.
  for (const m of (v ? v.missions : []).filter((x) => (x.state === 'active' || x.state === 'waiting') && x.screen)) {
    const [a, b] = m.screen.line;
    lzones.push({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: [[a[1], a[0]], [b[1], b[0]]] } });
    labels.push({ type: 'Feature', properties: { t: `${m.name} · ${t('land.fallback')}` }, geometry: { type: 'Point', coordinates: [m.screen.fallback[1], m.screen.fallback[0]] } });
  }
  // Registry 48.3: the zones of the side's objectives (dashed), labelled with their progress.
  for (const o of (v && v.objectives) || []) {
    if (!o.zone) continue;
    lzones.push({ type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [ring(o.zone[1], o.zone[0], o.zone[2] * 1000)] } });
    const p = objProgress(o);
    labels.push({ type: 'Feature', properties: { t: `◎ ${o.name} · ${t(o.kind)}${p ? ` · ${p}` : ''}` }, geometry: { type: 'Point', coordinates: [o.zone[1], o.zone[0]] } });
  }
  const mpts = ((v && v.mines) || []).map((x) => ({ type: 'Feature', properties: { own: x.own ? 1 : 0 }, geometry: { type: 'Point', coordinates: [x.lon, x.lat] } }));
  try {
    const enemy = SIDE_C()[1] || '#b07a5a';
    if (!map.getSource('mines')) {
      map.addSource('mines', { type: 'geojson', data: fc(mpts) });
      map.addLayer({ id: 'mines', type: 'circle', source: 'mines', paint: { 'circle-radius': 3, 'circle-color': ['case', ['==', ['get', 'own'], 1], c, enemy],
        'circle-stroke-width': 1, 'circle-stroke-color': 'rgba(20,22,24,0.8)', 'circle-opacity': 0.9 } }, map.getLayer('selected') ? 'selected' : undefined);
    } else { map.getSource('mines').setData(fc(mpts)); map.setPaintProperty('mines', 'circle-color', ['case', ['==', ['get', 'own'], 1], c, enemy]); }
  } catch { /* style being replaced */ }
  try {
    if (!map.getSource('loiter_zones')) {
      map.addSource('loiter_zones', { type: 'geojson', data: fc(lzones) });
      map.addLayer({ id: 'loiter_zones', type: 'line', source: 'loiter_zones', paint: { 'line-color': c, 'line-width': 0.8, 'line-dasharray': [2, 2], 'line-opacity': 0.9 } }, map.getLayer('selected') ? 'selected' : undefined);
    } else { map.getSource('loiter_zones').setData(fc(lzones)); map.setPaintProperty('loiter_zones', 'line-color', c); }
  } catch { /* style being replaced */ }
  try {
    if (!map.getSource('plan_zones')) {
      map.addSource('plan_zones', { type: 'geojson', data: fc(zones) });
      map.addSource('plan_labels', { type: 'geojson', data: fc(labels) });
      const before = map.getLayer('selected') ? 'selected' : undefined;
      map.addLayer({ id: 'plan_zones', type: 'line', source: 'plan_zones', paint: { 'line-color': c, 'line-width': 0.8, 'line-opacity': ['case', ['>', ['get', 'units'], 0], 0.9, 0.5] } }, before);
      map.addLayer({ id: 'plan_labels', type: 'symbol', source: 'plan_labels', layout: { 'text-field': ['get', 't'], 'text-size': 12, 'text-font': ['Noto Sans Regular'], 'text-offset': [0, -1] },
        paint: { 'text-color': c, ...OVERLAY_HALO(1) } }, before);
    } else {
      map.getSource('plan_zones').setData(fc(zones));
      map.getSource('plan_labels').setData(fc(labels));
      map.setPaintProperty('plan_zones', 'line-color', c);
      map.setPaintProperty('plan_labels', 'text-color', c);
    }
    if (!map.getSource('plan_tankers')) {
      const before = map.getLayer('plan_labels') ? 'plan_labels' : undefined;
      map.addSource('plan_tankers', { type: 'geojson', data: fc(tzones) });
      map.addLayer({ id: 'plan_tankers', type: 'line', source: 'plan_tankers', paint: { 'line-color': c, 'line-width': 1.2, 'line-dasharray': [5, 2, 1, 2], 'line-opacity': ['case', ['>', ['get', 'units'], 0], 0.9, 0.5] } }, before);
    } else {
      map.getSource('plan_tankers').setData(fc(tzones));
      map.setPaintProperty('plan_tankers', 'line-color', c);
    }
    if (!map.getSource('plan_aew')) {
      const before = map.getLayer('plan_labels') ? 'plan_labels' : undefined;
      map.addSource('plan_aew', { type: 'geojson', data: fc(azones) });
      map.addLayer({ id: 'plan_aew_band', type: 'line', source: 'plan_aew', paint: { 'line-color': c, 'line-width': 7, 'line-blur': 2, 'line-opacity': ['case', ['>', ['get', 'units'], 0], 0.22, 0.1] } }, before);
      map.addLayer({ id: 'plan_aew', type: 'line', source: 'plan_aew', paint: { 'line-color': c, 'line-width': 1, 'line-dasharray': [6, 1.5], 'line-opacity': ['case', ['>', ['get', 'units'], 0], 0.95, 0.5] } }, before);
    } else {
      map.getSource('plan_aew').setData(fc(azones));
      map.setPaintProperty('plan_aew_band', 'line-color', c);
      map.setPaintProperty('plan_aew', 'line-color', c);
    }
    if (!map.getSource('plan_ew')) {
      const before = map.getLayer('plan_labels') ? 'plan_labels' : undefined;
      map.addSource('plan_ew', { type: 'geojson', data: fc(ewt) });
      map.addLayer({ id: 'plan_ew_band', type: 'line', source: 'plan_ew', paint: { 'line-color': c, 'line-width': 9, 'line-opacity': ['case', ['>', ['get', 'jam'], 0], 0.3, 0.12] } }, before);
      map.addLayer({ id: 'plan_ew', type: 'line', source: 'plan_ew', paint: { 'line-color': c, 'line-width': 1, 'line-dasharray': [1, 1.5], 'line-opacity': ['case', ['>', ['get', 'units'], 0], 0.95, 0.5] } }, before);
    } else {
      map.getSource('plan_ew').setData(fc(ewt));
      map.setPaintProperty('plan_ew_band', 'line-color', c);
      map.setPaintProperty('plan_ew', 'line-color', c);
    }
    if (!map.getSource('plan_wait')) {
      const before = map.getLayer('plan_labels') ? 'plan_labels' : undefined;
      map.addSource('plan_wait', { type: 'geojson', data: fc(wzones) });
      map.addSource('plan_links', { type: 'geojson', data: fc(chain) });
      map.addLayer({ id: 'plan_wait', type: 'line', source: 'plan_wait', paint: { 'line-color': c, 'line-width': 1.2, 'line-dasharray': [3, 3], 'line-opacity': 0.45 } }, before);
      map.addLayer({ id: 'plan_links', type: 'line', source: 'plan_links', paint: { 'line-color': c, 'line-width': 1, 'line-dasharray': [2, 3], 'line-opacity': 0.7 } }, before);
    } else {
      map.getSource('plan_wait').setData(fc(wzones));
      map.getSource('plan_links').setData(fc(chain));
      map.setPaintProperty('plan_wait', 'line-color', c);
      map.setPaintProperty('plan_links', 'line-color', c);
    }
    if (!map.getSource('plan_release')) {
      const before = map.getLayer('plan_labels') ? 'plan_labels' : undefined;
      map.addSource('plan_release', { type: 'geojson', data: fc(rel) });
      map.addSource('plan_release_labels', { type: 'geojson', data: fc(relLabels) });
      map.addLayer({ id: 'plan_release', type: 'line', source: 'plan_release', paint: { 'line-color': c, 'line-width': 0.8, 'line-dasharray': [4, 3], 'line-opacity': 0.6 } }, before);
      map.addLayer({ id: 'plan_release_labels', type: 'symbol', source: 'plan_release_labels', layout: { 'text-field': ['get', 't'], 'text-size': 10, 'text-font': ['Noto Sans Regular'], 'text-offset': [0, -0.8] },
        paint: { 'text-color': c, 'text-opacity': 0.8, ...OVERLAY_HALO(1) } }, before);
    } else {
      map.getSource('plan_release').setData(fc(rel));
      map.getSource('plan_release_labels').setData(fc(relLabels));
      map.setPaintProperty('plan_release', 'line-color', c);
      map.setPaintProperty('plan_release_labels', 'text-color', c);
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
  if (SIM.frame) drawAar(SIM.frame);
  drawFlightPlan(map);
}

/** Point 26.15: a thin line from each of the player's aircraft flying to a tanker (dashed) or
 *  refuelling from it (solid) to that tanker, at the positions of the latest picture. */
function drawAar(f) {
  const map = SIM.map;
  if (!map || !map.getSource) return;
  const links = (PLANS.last && PLANS.last.aar) || [];
  if (!links.length && !PLANS.aarShown) return;
  PLANS.aarShown = links.length > 0;
  const at = new Map();
  for (const u of f.units) if (u.alive) at.set(u.id, [u.lon, u.lat]);
  const feats = links.filter((l) => at.has(l.receiver) && at.has(l.tanker))
    .map((l) => ({ type: 'Feature', properties: { contact: l.contact ? 1 : 0 }, geometry: { type: 'LineString', coordinates: [at.get(l.receiver), at.get(l.tanker)] } }));
  const fc = { type: 'FeatureCollection', features: feats };
  const c = SIDE_C()[0] || '#86a6bf';
  try {
    if (!map.getSource('aar_links')) {
      map.addSource('aar_links', { type: 'geojson', data: fc });
      map.addLayer({ id: 'aar_links', type: 'line', source: 'aar_links', filter: ['==', ['get', 'contact'], 0], paint: { 'line-color': c, 'line-width': 1, 'line-dasharray': [2, 2], 'line-opacity': 0.8 } }, map.getLayer('selected') ? 'selected' : undefined);
      map.addLayer({ id: 'aar_contact', type: 'line', source: 'aar_links', filter: ['==', ['get', 'contact'], 1], paint: { 'line-color': c, 'line-width': 0.8, 'line-opacity': 0.9 } }, map.getLayer('selected') ? 'selected' : undefined);
    } else {
      map.getSource('aar_links').setData(fc);
      map.setPaintProperty('aar_links', 'line-color', c);
      map.setPaintProperty('aar_contact', 'line-color', c);
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
}

function refreshPlans() {
  clearTimeout(PLANS.timer);
  if (!tauri) return;
  tauri.core.invoke('sim_plans').then((v) => { PLANS.last = v; drawPlans(v); }).catch(() => {}).finally(() => { PLANS.timer = setTimeout(refreshPlans, 2000); });
}

/** Draw a mission zone: press at its centre and drag out its radius (a click alone: 20 km).
 *  `spec`: { kind, alt, domains, assign } from the missions window. */
function startDrawMission(map, spec) {
  cancelDraw();
  // Lot V0d: an electronic support along an axis is drawn as a line (its first and last points).
  if (spec.kind === 'ew_support' && spec.axis) {
    PLANS.draw = { ...spec, path: [], closed: false };
    map.doubleClickZoom.disable();
    map.getCanvas().style.cursor = 'crosshair';
    notice(t('ews.draw_axis_hint'));
    return;
  }
  PLANS.draw = spec;
  map.getCanvas().style.cursor = 'crosshair';
  // Registry 48.8: a mission asked for at a point of the map is centred there; a 20 km circle
  // is shown and the zone's radius is pressed or dragged from that centre.
  if (spec.at && spec.at.lat != null && spec.at.lon != null) {
    const data = { type: 'FeatureCollection', features: [{ type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [ring(spec.at.lon, spec.at.lat, 20000)] } }] };
    if (!map.getSource('draw_zone')) {
      map.addSource('draw_zone', { type: 'geojson', data });
      map.addLayer({ id: 'draw_zone', type: 'line', source: 'draw_zone', paint: { 'line-color': SIDE_C()[0] || '#86a6bf', 'line-width': 1.2, 'line-dasharray': [3, 2] } });
    } else map.getSource('draw_zone').setData(data);
    notice(t('mission.draw_hint_at', t(`mk.${spec.kind}`)));
    return;
  }
  notice(spec.objective ? t('obj.draw_hint', t(`obj.${spec.objective}`)) : t('mission.draw_hint', t(`mk.${spec.kind === 'asw_patrol' ? 'asw_patrol' : spec.kind}`)));
}
/** P, 25/12/2026: the radius of the zone being drawn, live, next to the pointer (`null` hides it). */
function drawRadiusTip(x, y, rad) {
  let el = document.getElementById('drawradius');
  if (x == null) { if (el) el.style.display = 'none'; return; }
  if (!el) { el = document.createElement('div'); el.id = 'drawradius'; document.body.appendChild(el); }
  el.textContent = `${fmtNum(rad / 1000, 1)} km`;
  el.style.left = `${x + 16}px`;
  el.style.top = `${y + 14}px`;
  el.style.display = 'block';
}

/** Radius of a mission zone for its map label: one decimal under 10 km. */
function zoneKm(km) { return `${fmtNum(km, km < 10 ? 1 : 0)} km`; }

function cancelDraw() {
  drawRadiusTip(null);
  if (!PLANS.draw) return;
  const path = !!PLANS.draw.path;
  PLANS.draw = null;
  if (SIM.map) {
    SIM.map.getCanvas().style.cursor = ''; const src = SIM.map.getSource('draw_zone'); if (src) src.setData({ type: 'FeatureCollection', features: [] });
    if (path) setTimeout(() => SIM.map.doubleClickZoom.enable(), 300);
  }
}

/** Front or zone being drawn (lot P15.3b): the points so far, and the segment to the pointer. */
function showPath(map, cursor) {
  const d = PLANS.draw;
  if (!d || !d.path) return;
  const pts = d.path.map(([la, lo]) => [lo, la]);
  if (cursor) pts.push([cursor.lng, cursor.lat]);
  if (d.closed && pts.length >= 3) pts.push(pts[0]);
  const features = [];
  if (pts.length >= 2) features.push({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: pts } });
  for (const [la, lo] of d.path) features.push({ type: 'Feature', properties: {}, geometry: { type: 'Point', coordinates: [lo, la] } });
  const data = { type: 'FeatureCollection', features };
  if (!map.getSource('draw_zone')) {
    map.addSource('draw_zone', { type: 'geojson', data });
    map.addLayer({ id: 'draw_zone', type: 'line', source: 'draw_zone', paint: { 'line-color': SIDE_C()[0] || '#86a6bf', 'line-width': 1.2, 'line-dasharray': [3, 2] } });
  } else map.getSource('draw_zone').setData(data);
  if (!map.getLayer('draw_pts')) map.addLayer({ id: 'draw_pts', type: 'circle', source: 'draw_zone', filter: ['==', ['geometry-type'], 'Point'], paint: { 'circle-radius': 3.5, 'circle-color': '#dfe1e4', 'circle-stroke-color': '#16181b', 'circle-stroke-width': 1 } });
  notice(t(d.closed ? 'ed.pick_polygon_n' : 'ed.pick_line_n', d.path.length));
}

/** Ends the front (2 points at least) or the zone (3 at least) and gives it to the editor. */
function finishPath(map) {
  const d = PLANS.draw;
  if (!d || !d.path) return;
  if (d.path.length < (d.closed ? 3 : 2)) { notice(t(d.closed ? 'ed.pick_polygon_few' : 'ed.pick_line_few')); return; }
  const { editor: tag, path } = d;
  cancelDraw();
  // F-34: a polygon zone of engagement.
  if (d.roez) { sendRoeZone(d.roez, { lat: path[0][0], lon: path[0][1], radiusKm: 0, polygon: path }); return; }
  // Lot V0d: the axis of an electronic support (not the editor's).
  if (!tag && d.kind === 'ew_support') {
    const a = path[0], b = path[path.length - 1];
    createMission(d, { lat: (a[0] + b[0]) / 2, lon: (a[1] + b[1]) / 2, radiusKm: 1 }, { axis: [a, b] });
    return;
  }
  tauri.event.emit('editor_picked', { tag, points: path.map(([la, lo]) => [Math.round(la * 1e4) / 1e4, Math.round(lo * 1e4) / 1e4]) }).catch(() => {});
  notice(t('ed.picked'));
}

// ---- Flight plan editor on the map (point 7.12) ------------------------------------------------
// The Missions window asks for the plan of one of the player's air missions to be edited: its
// route (departure, points, return) is drawn; a movable point (initial point, transit, station,
// egress) is dragged to move it, a click on a leg inserts a point there, a right click on a
// movable point deletes it; Escape (or the window's button) ends the edition. Every change is
// an order to the engine (`sim_flight_plan`), drawn back at the next refresh.
const FPED = { id: null, wps: [], busy: false };

function fpMission() { return FPED.id != null && PLANS.last ? PLANS.last.missions.find((m) => m.id === FPED.id) : null; }

function drawFlightPlan(map) {
  if (!map || !map.getSource) return;
  const m = fpMission();
  if (FPED.id != null && (!m || !m.fplan || !(m.state === 'active' || m.state === 'waiting'))) { stopFlightPlanEdit(map, true); return; }
  if (!FPED.busy) FPED.wps = m && m.fplan ? m.fplan.wps.map((w, i) => ({ ...w, i })) : [];
  const pts = FPED.wps.filter((w) => w.lat != null);
  const route = pts.map((w) => [w.lon, w.lat]);
  // The racetrack closes on its first station point.
  const st = pts.filter((w) => w.kind === 'station');
  const loop = st.length > 1 ? [[st[st.length - 1].lon, st[st.length - 1].lat], [st[0].lon, st[0].lat]] : null;
  const feats = [];
  if (route.length > 1) feats.push({ type: 'Feature', properties: { loop: 0 }, geometry: { type: 'LineString', coordinates: route } });
  if (loop) feats.push({ type: 'Feature', properties: { loop: 1 }, geometry: { type: 'LineString', coordinates: loop } });
  const marks = pts.map((w) => ({ type: 'Feature', properties: { i: w.i, mv: w.movable ? 1 : 0, t: `${w.i} · ${t(`fp.k.${w.kind}`)}` }, geometry: { type: 'Point', coordinates: [w.lon, w.lat] } }));
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  const c = SIDE_C()[0] || '#86a6bf';
  try {
    if (!map.getSource('fp_route')) {
      const before = map.getLayer('selected') ? 'selected' : undefined;
      map.addSource('fp_route', { type: 'geojson', data: fc(feats) });
      map.addSource('fp_pts', { type: 'geojson', data: fc(marks) });
      map.addLayer({ id: 'fp_hit', type: 'line', source: 'fp_route', paint: { 'line-color': c, 'line-width': 14, 'line-opacity': 0 } }, before);
      map.addLayer({ id: 'fp_route', type: 'line', source: 'fp_route', filter: ['==', ['get', 'loop'], 0], paint: { 'line-color': c, 'line-width': 1.2, 'line-opacity': 0.95 } }, before);
      map.addLayer({ id: 'fp_loop', type: 'line', source: 'fp_route', filter: ['==', ['get', 'loop'], 1], paint: { 'line-color': c, 'line-width': 1.2, 'line-opacity': 0.95, 'line-dasharray': [2, 2] } }, before);
      map.addLayer({ id: 'fp_pts', type: 'circle', source: 'fp_pts', paint: { 'circle-radius': ['case', ['==', ['get', 'mv'], 1], 6, 4], 'circle-color': ['case', ['==', ['get', 'mv'], 1], '#dfe1e4', c],
        'circle-stroke-color': '#16181b', 'circle-stroke-width': 1.5 } }, before);
      map.addLayer({ id: 'fp_labels', type: 'symbol', source: 'fp_pts', layout: { 'text-field': ['get', 't'], 'text-size': 11, 'text-font': ['Noto Sans Regular'], 'text-offset': [0, 1.2] },
        paint: { 'text-color': c, ...OVERLAY_HALO(1) } }, before);
      map.on('mouseenter', 'fp_pts', (e) => { const f = e.features && e.features[0]; if (f && f.properties.mv) map.getCanvas().style.cursor = 'move'; });
      map.on('mouseleave', 'fp_pts', () => { map.getCanvas().style.cursor = ''; });
      map.on('mousedown', 'fp_pts', (e) => fpDrag(map, e));
    } else {
      map.getSource('fp_route').setData(fc(feats));
      map.getSource('fp_pts').setData(fc(marks));
      map.setPaintProperty('fp_route', 'line-color', c);
      map.setPaintProperty('fp_loop', 'line-color', c);
      map.setPaintProperty('fp_labels', 'text-color', c);
    }
  } catch { /* style being replaced: redrawn at the next refresh */ }
}

function fpSend(map, args) {
  FPED.busy = false;
  return tauri.core.invoke('sim_flight_plan', { seq: 0, id: FPED.id, ...args })
    .then(() => { setTimeout(refreshPlans, 150); }).catch((err) => { notice(String(err)); refreshPlans(); });
}

/** Drag a movable point; a press without a move is left to the click (nothing to do on a point). */
function fpDrag(map, e) {
  if (FPED.id == null || e.originalEvent.button !== 0) return;
  const f = e.features && e.features[0];
  if (!f || !f.properties.mv) return;
  e.preventDefault();
  map.dragPan.disable();
  const i = f.properties.i, start = e.point;
  let moved = false, at = e.lngLat;
  const move = (m) => {
    if (!moved && Math.hypot(m.point.x - start.x, m.point.y - start.y) < 4) return;
    moved = true; at = m.lngLat; FPED.busy = true;
    const w = FPED.wps.find((x) => x.i === i);
    if (w) { w.lat = at.lat; w.lon = at.lng; drawFlightPlan(map); }
  };
  map.on('mousemove', move);
  map.once('mouseup', () => {
    map.off('mousemove', move);
    map.dragPan.enable();
    BOX.justDone = true; setTimeout(() => { BOX.justDone = false; }, 300);
    if (moved) fpSend(map, { op: 'move', at: i, lat: at.lat, lon: at.lng });
  });
}

/** A click near a leg of the route inserts a point there (before the return). */
function fpClick(map, e) {
  if (map.queryRenderedFeatures(e.point, { layers: ['fp_pts'] }).length) return true;
  if (!map.queryRenderedFeatures(e.point, { layers: ['fp_hit'] }).length) return false;
  const pts = FPED.wps.filter((w) => w.lat != null);
  let best = null;
  for (let k = 0; k + 1 < pts.length; k++) {
    const a = map.project([pts[k].lon, pts[k].lat]), b = map.project([pts[k + 1].lon, pts[k + 1].lat]);
    const dx = b.x - a.x, dy = b.y - a.y, l2 = dx * dx + dy * dy || 1;
    const u = Math.max(0, Math.min(1, ((e.point.x - a.x) * dx + (e.point.y - a.y) * dy) / l2));
    const d = Math.hypot(a.x + u * dx - e.point.x, a.y + u * dy - e.point.y);
    if (!best || d < best.d) best = { d, at: pts[k + 1].i };
  }
  if (!best || best.d > 12) return false;
  fpSend(map, { op: 'insert', at: best.at, lat: e.lngLat.lat, lon: e.lngLat.lng });
  return true;
}

/** A right click on a movable point deletes it. */
function fpContext(map, e) {
  const f = map.queryRenderedFeatures(e.point, { layers: ['fp_pts'] })[0];
  if (!f) return false;
  if (f.properties.mv) fpSend(map, { op: 'delete', at: f.properties.i });
  return true;
}

function stopFlightPlanEdit(map, quiet) {
  if (FPED.id == null) return;
  FPED.id = null; FPED.wps = []; FPED.busy = false;
  drawFlightPlan(map);
  if (!quiet) notice(t('fp.edit_off'));
  if (tauri) tauri.event.emit('fp_editing', { id: null }).catch(() => {});
}

function startFlightPlanEdit(map) {
  tauri.event.listen('fp_edit', (e) => {
    const id = e.payload && e.payload.id;
    if (id == null || id === FPED.id) { stopFlightPlanEdit(map); return; }
    FPED.id = id;
    notice(t('fp.edit_on'));
    tauri.event.emit('fp_editing', { id }).catch(() => {});
    refreshPlans();
    const m = fpMission();
    const p = m && m.fplan && m.fplan.wps.filter((w) => w.lat != null);
    if (p && p.length) {
      const lons = p.map((w) => w.lon), lats = p.map((w) => w.lat);
      try { map.fitBounds([[Math.min(...lons), Math.min(...lats)], [Math.max(...lons), Math.max(...lats)]], { padding: 80, maxZoom: 9, duration: 600 }); } catch { /* no bounds */ }
    }
  });
  window.addEventListener('keydown', (e) => { if (e.key === 'Escape' && FPED.id != null) stopFlightPlanEdit(map); });
}

function startPlans(map) {
  refreshPlans();
  if (!tauri) return;
  startFlightPlanEdit(map);
  tauri.event.listen('draw_mission', (e) => startDrawMission(map, e.payload));
  // Registry 48.4: the Missions window asks for the zone of a mission under way to be redrawn.
  tauri.event.listen('redraw_mission', (e) => {
    cancelDraw();
    PLANS.draw = { reshape: e.payload };
    map.getCanvas().style.cursor = 'crosshair';
    notice(t('mw.redraw_hint', e.payload.name));
  });
  tauri.event.listen('draw_objective', (e) => startDrawMission(map, e.payload));
  tauri.event.listen('draw_roe_zone', (e) => startDrawRoeZone(map, e.payload || {}));
  // Lot P10.96: the launcher card asks for a search zone for its loitering munition.
  tauri.event.listen('draw_loiter', (e) => {
    cancelDraw();
    PLANS.draw = { loiter: e.payload };
    map.getCanvas().style.cursor = 'crosshair';
    notice(t('loiter.draw_hint', e.payload.name));
  });
  // Scenario editor (lot P9.10): pick a point or draw a zone, show what is being edited, try it.
  tauri.event.listen('editor_pick', (e) => {
    cancelDraw();
    const mode = e.payload.mode;
    // Lot P15.3b: weather fronts (line) and zones (polygon) are drawn point by point.
    if (mode === 'line' || mode === 'polygon') {
      PLANS.draw = { editor: e.payload.tag, path: [], closed: mode === 'polygon' };
      map.doubleClickZoom.disable();
      map.getCanvas().style.cursor = 'crosshair';
      notice(t(mode === 'line' ? 'ed.pick_line' : 'ed.pick_polygon'));
      return;
    }
    PLANS.draw = { editor: e.payload.tag, point: mode === 'point' };
    map.getCanvas().style.cursor = 'crosshair';
    notice(t(mode === 'point' ? 'ed.pick_point' : 'ed.pick_zone'));
  });
  // Lot P11.4: the Space window asks for a picture of a zone drawn on the map.
  tauri.event.listen('draw_intel', (e) => {
    cancelDraw();
    PLANS.draw = { intel: e.payload };
    map.getCanvas().style.cursor = 'crosshair';
    notice(t('intel.draw_hint'));
  });
  tauri.event.listen('editor_overlay', (e) => drawEditor(map, e.payload));
  // Lot ED4: the assistant shows the theatre of the new scenario.
  tauri.event.listen('editor_view', (e) => { const v = e.payload || {}; if (v.lat != null) map.flyTo({ center: [v.lon, v.lat], zoom: v.zoom || 6 }); });
  // Lot ED1: the editor stops a placement; Escape on the map tells the editor (below).
  tauri.event.listen('editor_cancel', () => { if (PLANS.draw && PLANS.draw.editor) cancelDraw(); });
  // Lot ED1: a unit, formation or base of the editor is selected by a click and moved by dragging.
  map.on('mouseenter', 'editor_pt', () => { if (!PLANS.draw) map.getCanvas().style.cursor = 'move'; });
  map.on('mouseleave', 'editor_pt', () => { if (!PLANS.draw) map.getCanvas().style.cursor = ''; });
  map.on('mousedown', 'editor_pt', (e) => {
    if (PLANS.draw || e.originalEvent.button !== 0) return;
    const f = e.features && e.features[0];
    if (!f || !f.properties.a) return;
    e.preventDefault();
    map.dragPan.disable();
    const { a, i } = f.properties, start = e.point;
    let moved = false, at = e.lngLat;
    const feat = EDOV.features.find((x) => x.properties.a === a && x.properties.i === i);
    // Lot ED2: a selected unit drags the other selected units along (the editor moves them too).
    const group = feat && feat.properties.on ? EDOV.features.filter((x) => x.properties.a === 'unit' && x.properties.on) : (feat ? [feat] : []);
    const orig = group.map((x) => [...x.geometry.coordinates]);
    const f0 = e.lngLat;
    const move = (m) => {
      if (!moved && Math.hypot(m.point.x - start.x, m.point.y - start.y) < 4) return;
      moved = true; at = m.lngLat;
      group.forEach((x, k) => { x.geometry.coordinates = [orig[k][0] + at.lng - f0.lng, orig[k][1] + at.lat - f0.lat]; });
      if (feat) { feat.geometry.coordinates = [at.lng, at.lat]; const s = map.getSource('editor_ov'); if (s) s.setData({ type: 'FeatureCollection', features: EDOV.features }); }
    };
    map.on('mousemove', move);
    map.once('mouseup', () => {
      map.off('mousemove', move);
      map.dragPan.enable();
      BOX.justDone = true; setTimeout(() => { BOX.justDone = false; }, 300);
      if (moved) tauri.event.emit('editor_picked', { tag: `${a}:${i}:pos`, lat: at.lat, lon: at.lng }).catch(() => {});
      // A click with Shift adds to the selection; a drag keeps the selection as it is.
      else tauri.event.emit('editor_select', { arr: a, i, add: !!(e.originalEvent.shiftKey || e.originalEvent.ctrlKey || e.originalEvent.metaKey) }).catch(() => {});
    });
  });
  // Defect D8 of the manual: the points of the editor leave the map when the scenario is tried.
  tauri.event.listen('editor_test', (e) => { drawEditor(map, []); HOME.start_id(e.payload); });
  window.addEventListener('keydown', (e) => {
    if (!PLANS.draw) return;
    if (e.key === 'Escape') {
      const ed = PLANS.draw.editor;
      cancelDraw(); notice(t('mission.draw_cancelled'));
      if (ed) tauri.event.emit('editor_pick_cancelled', { tag: ed }).catch(() => {});
      return;
    }
    if (PLANS.draw.path) {
      if (e.key === 'Enter') { e.preventDefault(); finishPath(map); }
      if (e.key === 'Backspace') { e.preventDefault(); PLANS.draw.path.pop(); showPath(map, null); }
    }
  });
  const canvas = map.getCanvasContainer();
  // Lot P15.3b: the rubber band follows the pointer while a front or a zone is drawn.
  canvas.addEventListener('mousemove', (ev) => {
    if (!PLANS.draw || !PLANS.draw.path || !PLANS.draw.path.length) return;
    const r = canvas.getBoundingClientRect();
    showPath(map, map.unproject([ev.clientX - r.left, ev.clientY - r.top]));
  });
  canvas.addEventListener('dblclick', (ev) => {
    if (!PLANS.draw || !PLANS.draw.path) return;
    ev.preventDefault(); ev.stopPropagation();
    finishPath(map);
  });
  canvas.addEventListener('mousedown', (ev) => {
    if (!PLANS.draw || ev.button !== 0) return;
    ev.preventDefault(); ev.stopPropagation();
    clearTimeout(RADIAL.timer);
    const r = canvas.getBoundingClientRect();
    // Registry 48.8: a mission asked for at a point keeps that point as its centre.
    const fixed = PLANS.draw.at && !PLANS.draw.path ? PLANS.draw.at : null;
    const c = fixed ? new maplibregl.LngLat(fixed.lon, fixed.lat) : map.unproject([ev.clientX - r.left, ev.clientY - r.top]);
    // Lot P15.3b: one click, one point (the second click of a double click ends the line).
    if (PLANS.draw.path) {
      const last = PLANS.draw.path[PLANS.draw.path.length - 1];
      if (!last || Math.abs(last[0] - c.lat) + Math.abs(last[1] - c.lng) > 1e-6) PLANS.draw.path.push([c.lat, c.lng]);
      showPath(map, null);
      return;
    }
    // Scenario editor (lot P9.10): a point is one click.
    if (PLANS.draw.editor && PLANS.draw.point) {
      const tag = PLANS.draw.editor;
      cancelDraw();
      BOX.justDone = true; setTimeout(() => { BOX.justDone = false; }, 300);
      tauri.event.emit('editor_picked', { tag, lat: c.lat, lon: c.lng }).catch(() => {});
      notice(t('ed.picked'));
      return;
    }
    // Delaying action (lot P9.4): the second click places the fallback point.
    if (PLANS.draw.fallbackFor) {
      const spec = PLANS.draw;
      cancelDraw();
      BOX.justDone = true; setTimeout(() => { BOX.justDone = false; }, 300);
      createMission(spec.fallbackFor, spec.zone, { fallbackLat: c.lat, fallbackLon: c.lng });
      return;
    }
    map.dragPan.disable();
    const radiusAt = (m) => { const p = map.unproject([m.clientX - r.left, m.clientY - r.top]); return haversineM(c, p); };
    const show = (rad) => {
      const data = { type: 'FeatureCollection', features: [{ type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [ring(c.lng, c.lat, rad)] } }] };
      if (!map.getSource('draw_zone')) {
        map.addSource('draw_zone', { type: 'geojson', data });
        map.addLayer({ id: 'draw_zone', type: 'line', source: 'draw_zone', paint: { 'line-color': SIDE_C()[0] || '#86a6bf', 'line-width': 1.2, 'line-dasharray': [3, 2] } });
      } else map.getSource('draw_zone').setData(data);
      notice(it ? t('intel.radius_draw', fmtNum(rad / 1000, 1)) : lo ? t('loiter.radius', fmtNum(rad / 1000, 1)) : t('mission.radius', fmtNum(rad / 1000, 1)));
    };
    const lo = PLANS.draw.loiter, it = PLANS.draw.intel;
    let rad = it ? 5000 : lo ? 2000 : fixed ? Math.max(2000, radiusAt(ev)) : 20000;
    show(rad);
    drawRadiusTip(ev.clientX, ev.clientY, rad);
    const move = (m) => {
      rad = it ? Math.min(50000, Math.max(500, radiusAt(m))) : lo ? Math.min(10000, Math.max(300, radiusAt(m))) : Math.max(2000, radiusAt(m));
      show(rad);
      drawRadiusTip(m.clientX, m.clientY, rad);
    };
    const up = async (m) => {
      window.removeEventListener('mousemove', move); window.removeEventListener('mouseup', up);
      drawRadiusTip(null);
      map.dragPan.enable();
      BOX.justDone = true; setTimeout(() => { BOX.justDone = false; }, 300);
      if (radiusAt(m) < (it ? 150 : lo ? 150 : 1500)) rad = it ? 5000 : lo ? 2000 : 20000;
      const spec = PLANS.draw;
      cancelDraw();
      if (!spec) return;
      if (spec.intel) {
        tauri.core.invoke('sim_space_request', { seq: ++SIM.seq, lat: c.lat, lon: c.lng, radiusKm: rad / 1000, priority: spec.intel.priority })
          .then((n) => { notice(t('intel.sent', n)); setTimeout(refreshIntel, 400); }).catch((err) => { notice(t('intel.refused_now')); report('intel', err); });
        return;
      }
      if (spec.roez) { sendRoeZone(spec.roez, { lat: c.lat, lon: c.lng, radiusKm: rad / 1000, polygon: [] }); return; }
      if (spec.reshape) {
        const { id, name } = spec.reshape;
        tauri.core.invoke('sim_mission_area', { seq: ++SIM.seq, id, lat: c.lat, lon: c.lng, radiusKm: rad / 1000, alt: null })
          .then(() => { notice(t('mw.area_moved', name)); refreshPlans(); }).catch((err) => { notice(String(err)); report('mission', err); });
        return;
      }
      if (spec.loiter) { loiterHere(spec.loiter.unit, { launcher: spec.loiter.launcher, name: spec.loiter.name, range_km: [spec.loiter.reach_km] }, c, rad); return; }
      if (spec.editor) { tauri.event.emit('editor_picked', { tag: spec.editor, lat: c.lat, lon: c.lng, radius_km: rad / 1000 }).catch(() => {}); notice(t('ed.picked')); return; }
      const zone = { lat: c.lat, lon: c.lng, radiusKm: rad / 1000 };
      // Objective of the player (lot P9.4).
      // Registry 48.2: a new zone for an objective being edited (it keeps its kind).
      if (spec.reedit) {
        const r = spec.reedit;
        tauri.core.invoke('sim_objective_edit', { seq: ++SIM.seq, id: r.id, value: r.value, phase: r.phase, ...zone, unit: null, allowed: r.allowed ?? null, minutes: null })
          .then(() => { notice(t('obj.edited')); refreshPlans(); }).catch((err) => { notice(String(err)); report('objective', err); });
        return;
      }
      if (spec.objective) {
        tauri.core.invoke('sim_objective_new', { seq: ++SIM.seq, kind: spec.objective, ...zone, domains: spec.domains ?? null, unit: null, minutes: null, value: spec.value ?? 100, phase: spec.phase ?? 0, allowed: spec.allowed ?? null })
          .then(() => { notice(t('obj.created')); refreshPlans(); }).catch((err) => report('objective', err));
        return;
      }
      // Requirement F-31: a screen's line goes from the point pressed to the point released (at
      // least 1.5 km, else 10 km to the east), then its fallback point is clicked.
      if (spec.kind === 'screen') {
        const p = map.unproject([m.clientX - r.left, m.clientY - r.top]);
        const end = haversineM(c, p) >= 1500 ? { lat: p.lat, lng: p.lng } : { lat: c.lat, lng: c.lng + 10 / (111.2 * Math.cos(c.lat * Math.PI / 180)) };
        PLANS.draw = { fallbackFor: { ...spec, lineLat: end.lat, lineLon: end.lng }, zone };
        map.getCanvas().style.cursor = 'crosshair';
        notice(t('mission.pick_fallback'));
        return;
      }
      // Delaying action (lot P9.4): then the fallback point. Convoy (requirement F-30): the zone's
      // centre is the gathering point, then the destination is clicked.
      if (spec.kind === 'ground_delay' || spec.kind === 'convoy') {
        PLANS.draw = { fallbackFor: spec, zone };
        map.getCanvas().style.cursor = 'crosshair';
        notice(t(spec.kind === 'convoy' ? 'mission.pick_destination' : 'mission.pick_fallback'));
        return;
      }
      createMission(spec, zone, {});
    };
    window.addEventListener('mousemove', move); window.addEventListener('mouseup', up);
  }, true);
}

/** Create the player's mission over a zone, then give it the selection if asked (lot P9.4). */
async function createMission(spec, zone, extra) {
  try {
    const id = await tauri.core.invoke('sim_mission_new', { seq: ++SIM.seq, kind: spec.kind, lat: zone.lat, lon: zone.lon, radiusKm: zone.radiusKm, alt: spec.alt ?? null, domains: spec.domains ?? null,
      lead: null, fallbackLat: extra.fallbackLat ?? null, fallbackLon: extra.fallbackLon ?? null,
      count: spec.count ?? null, spacingM: spec.spacing ?? null, speedKt: spec.speedKt ?? null, lossPct: spec.lossPct ?? null,
      // Lot V0d: electronic support (axis, times; speed in speedKt above).
      axis: extra.axis ?? null, startInMin: spec.startInMin ?? null, endInMin: spec.endInMin ?? null,
      // Requirement F-31: a screen's line end, depth and ratio.
      lineLat: spec.lineLat ?? null, lineLon: spec.lineLon ?? null, depthM: spec.depthM ?? null, ratio: spec.ratio ?? null });
    const ids = spec.assign ? ownSelection() : [];
    // The mission exists once its order is applied (next tick): the units join just after.
    if (ids.length) setTimeout(() => { const seq = ++SIM.seq; for (const unit of ids) sendOrder({ seq, unit, kind: 'assign', mission: id }).catch((e) => notice(String(e))); }, 300);
    notice(ids.length ? t('mission.created_assigned', ids.length) : t('mission.created'));
    // Registry 48.5: the Missions window learns the number of the mission it asked for.
    if (spec.ticket) tauri.event.emit('mission_created', { ticket: spec.ticket, id }).catch(() => {});
    refreshPlans();
  } catch (err) { report('mission', err); }
}

/** Great-circle distance in metres between two { lat, lng } points. */
function haversineM(a, b) {
  const R = Math.PI / 180, dl = (b.lat - a.lat) * R, dn = (b.lng - a.lng) * R;
  const h = Math.sin(dl / 2) ** 2 + Math.cos(a.lat * R) * Math.cos(b.lat * R) * Math.sin(dn / 2) ** 2;
  return 12742000 * Math.asin(Math.sqrt(h));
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

// ---- Selection shared with the panel windows (lot P9.1) ---------------------------------------
// The unit card, contacts, journal and AI decisions live in windows of their own (panel.html);
// the map publishes its selection to them and follows a selection made in them.
const CARD = { timer: null, pub: '' };

/** Publish the selection to every window, and draw the ranges of the selected unit. */
async function refreshCard() {
  clearTimeout(CARD.timer);
  if (!tauri) return;
  const ids = selectionIds(), formation = SIM.group.length ? null : SIM.selFormation;
  const key = JSON.stringify([ids, formation ?? null]);
  if (key !== CARD.pub) { CARD.pub = key; tauri.core.invoke('ui_select', { ids, formation: formation ?? null }).catch((e) => report('ui', e)); }
  if (!RANGES.on || SIM.selected == null) { drawRanges(null); return; }
  try {
    const u = await tauri.core.invoke('sim_unit', { id: SIM.selected });
    drawRanges(u && u.alive ? u : null);
  } catch (e) { report('ranges', e); }
  CARD.timer = setTimeout(refreshCard, 1000);
}

function startCard() {
  if (!tauri) return;
  tauri.event.listen('ui', (e) => {
    const s = e.payload, key = JSON.stringify([s.selected, s.formation ?? null]);
    if (key === CARD.pub) return;
    CARD.pub = key;
    if (s.formation != null) selectFormation(SIM.map, s.formation);
    else if (s.selected.length > 1) selectGroup(SIM.map, s.selected);
    else select(SIM.map, s.selected.length ? s.selected[0] : null);
  });
  tauri.event.listen('focus', (e) => SIM.map.flyTo({ center: [e.payload.lon, e.payload.lat], zoom: Math.max(SIM.map.getZoom(), 8), duration: 600 }));
  // Lot V0d (F-24): a group formed, changed or dissolved: the formations are read again.
  tauri.event.listen('formations', () => {
    tauri.core.invoke('sim_formations').then((list) => {
      setFormations({ formations: list });
      if (SIM.selFormation != null && !SIM.formations.has(SIM.selFormation)) SIM.selFormation = null;
      const src = SIM.map && SIM.map.getSource('formations');
      if (src && SIM.frame) src.setData(formationFeatures(SIM.frame));
    }).catch((e) => report('formations', e));
  });
}

// ---- Sounds (lot P21): the camera as the sound engine sees it ------------------------------------


// ---- Panel windows and menu (lots P9.1 and P9.1 bis) ------------------------------------------
/** Opens the sheet of an object of the base in its window (lot D1–D2). */
function openDbSheet(key) { OPTS.write('dbsheet', key); openPanel('dbsheet'); }

function openPanel(name) {
  if (!tauri) return;
  tauri.core.invoke('open_panel', { name }).catch((e) => report('panel', e));
}

/** The panels open at the end of the last session reopen; the list is kept every few seconds. */
function startPanels() {
  if (!tauri) return;
  let open = [];
  try { open = JSON.parse(localStorage.getItem('storm.panels') || '[]'); } catch { /* none */ }
  for (const p of open) openPanel(p);
  setInterval(() => {
    tauri.core.invoke('open_panels').then((l) => { try { localStorage.setItem('storm.panels', JSON.stringify(l)); } catch { /* storage unavailable */ } }).catch(() => {});
  }, 3000);
}

function startLog() {
  document.getElementById('elog').onclick = () => openPanel('journal');
}

/** Menu ids that do what a (now hidden) button of the time bar does. */
const MENU_BTN = { 'layer:night': 'night', 'layer:weather': 'weather', 'layer:landcover': 'landcover', 'layer:nets': 'nets', 'layer:gnss': 'gnss', 'layer:space': 'space', 'layer:ai': 'aiv',
  'layer:ranges': 'ranges', 'view:3d': 'view3d', 'view:ares': 'god', 'time:play': 'play', 'time:faster': 'faster', 'time:slower': 'slower',
  'game:save': 'save', 'game:load': 'load' };
const MENU_CHECKS = ['layer:night', 'layer:weather', 'layer:landcover', 'layer:nets', 'layer:gnss', 'layer:space', 'layer:ai', 'layer:ranges', 'view:3d', 'view:ares', 'view:banner', 'view:altstalk'];

/** Tick the menu's check items as the layers stand. */
function syncChecks() {
  if (!tauri) return;
  for (const id of MENU_CHECKS) {
    const b = document.getElementById(MENU_BTN[id]);
    const on = id === 'view:altstalk' ? stalksOn() : id === 'view:3d' ? !!(SIM.map && SIM.map.getTerrain && SIM.map.getTerrain()) : id === 'view:ares' ? !!(SIM.frame && SIM.frame.god) : id === 'view:banner' ? BANNER.on : !!(b && b.classList.contains('on'));
    MENUBAR.check(id, on);
  }
  MENUBAR.check('opt:compact', document.body.dataset.compact === '1');
  for (const k of [1, 1.5, 2, 3, 5]) MENUBAR.check(`view:exag:${k}`, RELIEF.k === k);
  for (const s of [0.6, 6, 10, 15]) MENUBAR.check(`view:fly:${s}`, FLY.s === s);
  MENUBAR.check('layer:territories', TERR.on);
  MENUBAR.check('layer:roezones', RZONE.on);
  MENUBAR.check('opt:flashes', FLASH.on);
  if (typeof LEGEND !== 'undefined') MENUBAR.check('view:legend', LEGEND.on);
  for (const k of WXF.SUBS) MENUBAR.check(`wx:${k}`, WXF.sub[k]);
}

// Third-party data, software and fonts credited in the About box (lot P10.10; register: E13 §5,
// geographic attributions: E8 §7). Names and licences stay in their original wording.
const CREDITS = {
  geo: [
    ['OpenStreetMap', '© OpenStreetMap contributors', 'ODbL 1.0'],
    ['Protomaps Basemap', 'Protomaps, from OpenStreetMap data', 'ODbL 1.0 · BSD-3-Clause (assets)'],
    ['Copernicus DEM GLO-30/GLO-90', 'Produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA', 'Copernicus DEM licence'],
    ['EMODnet Bathymetry', 'EMODnet Bathymetry Consortium', 'Open, attribution'],
    ['GEBCO', 'GEBCO Compilation Group', 'Public domain, attribution'],
    ['ESA WorldCover 2021', '© ESA WorldCover project / contains modified Copernicus Sentinel data (2021)', 'CC BY 4.0'],
    ['Copernicus Marine', 'E.U. Copernicus Marine Service Information', 'Copernicus Marine licence'],
    ['ERA5', 'Copernicus Climate Change Service (C3S)', 'Copernicus licence'],
    ['World Ocean Atlas 2023', 'NOAA National Centers for Environmental Information', 'Public domain'],
    ['Marine Regions', 'Flanders Marine Institute (VLIZ)', 'CC BY 4.0'],
    ['Natural Earth', 'naturalearthdata.com', 'Public domain'],
    ['CelesTrak GP element sets (orbits)', 'CelesTrak (T. S. Kelso), from the 18th/19th Space Defense Squadron catalogue (space-track.org)', 'Public data, attribution; not redistributed: downloaded by the user from CelesTrak'],
  ],
  soft: [
    ['MapLibre GL JS', 'MapLibre contributors', 'BSD-3-Clause'],
    ['milsymbol', 'Måns Beckman', 'MIT'],
    ['pmtiles', 'Protomaps', 'BSD-3-Clause'],
    ['Preact', 'Jason Miller and contributors', 'MIT'],
    ['htm', 'Jason Miller and contributors', 'Apache-2.0'],
    ['Tauri, tauri-plugin-window-state', 'Tauri Programme within the Commons Conservancy', 'MIT / Apache-2.0'],
    ['Rust, bevy_ecs, rayon, libm, serde, rusqlite, miniz_oxide', 'Rust project and crate authors', 'MIT / Apache-2.0 (most); a few crates under Zlib, BSD-3-Clause, ISC or Unicode-3.0'],
    ['cssparser, cssparser-macros, selectors, dtoa-short, option-ext', 'Servo project and contributors; crate authors', 'MPL-2.0 (unmodified; source code on crates.io)'],
    ['SGP4 (orbit propagation)', 'D. Vallado, P. Crawford, R. Hujsak, T. S. Kelso, "Revisiting Spacetrack Report #3" (AIAA 2006-6753); port after python-sgp4 by Brandon Rhodes', 'Public reference code · MIT (python-sgp4)'],
  ],
  fonts: [
    ['IBM Plex Sans Condensed', 'IBM Corp.', 'SIL OFL 1.1'],
    ['Noto Sans', 'Google LLC', 'SIL OFL 1.1'],
    ['APP-6E, MIL-STD-2525C', 'NATO, US Department of Defense (public standards); NTDS symbols drawn by STORM', '—'],
  ],
};

// Buttons of the About box's licence texts (lot diffusion 3): text name -> label key.
const LEGAL = { license: 'about.legal_license', 'third-party': 'about.legal_third', credits: 'about.legal_credits' };

function about() {
  const el = document.getElementById('about');
  const row = ([name, who, lic]) => `<tr><td><b>${esc(name)}</b><br><span class="small">${esc(who)}</span></td><td class="lic">${esc(lic)}</td></tr>`;
  const table = (rows) => `<table class="credits">${rows.map(row).join('')}</table>`;
  const n = SIM.info && SIM.info.base_counts;
  const fact = (k, v) => (v ? `<span>${esc(t(k))}</span><b>${esc(v)}</b>` : '');
  el.innerHTML = `<div class="banner" role="img" aria-label="STORM"><button class="mini close" title="${esc(t('save.close'))}">✕</button></div><div class="body">`
    + `<div class="facts">${fact('about.version', document.getElementById('ver').textContent)}${fact('about.scenario', document.getElementById('status').textContent)}`
    + `${fact('about.zoom', document.getElementById('zoom').textContent)}${fact('about.attrib', '© OpenStreetMap contributors · Protomaps · Copernicus DEM © DLR e.V., © Airbus Defence and Space · EMODnet Bathymetry · Natural Earth · MapLibre GL JS · milsymbol')}</div>`
    + `<p>Simulation of Theater Operations, Realistic &amp; Multidomains. ${esc(t('about.personal'))}</p>`
    + `<p class="rights"><b>${esc(t('about.rights'))}</b><br>${esc(t('about.author'))}<br>${esc(t('about.copyright'))}<br><span class="small">${esc(t('about.rights_note'))}</span></p>`
    + `<h4>${esc(t('about.base_h'))}</h4><p class="small">${esc(t('about.base'))}${n && n[0] ? ' ' + esc(t('about.base_count', n[0], n[1], n[2])) : ''}</p>`
    + `<h4>${esc(t('about.geo_h'))}</h4>${table(CREDITS.geo)}`
    + `<h4>${esc(t('about.soft_h'))}</h4>${table(CREDITS.soft)}`
    + `<h4>${esc(t('about.fonts_h'))}</h4>${table(CREDITS.fonts)}`
    + `<h4>${esc(t('about.photos_h'))}</h4><div id="aboutphotos" class="small">…</div>`
    + `<h4>${esc(t('about.legal_h'))}</h4><p class="small">${esc(t('about.legal_note'))}</p><div class="legalbtns">`
    + ['license', 'third-party', 'credits'].map((k) => `<button class="mini" data-legal="${k}">${esc(t(LEGAL[k]))}</button>`).join(' ')
    + `</div><pre id="aboutlegal" class="legal" hidden></pre></div>`;
  el.style.display = 'flex';
  el.querySelector('.close').onclick = () => { el.style.display = 'none'; };
  // Lot diffusion 3: licence texts installed beside the application, shown in a scrollable block.
  const legal = el.querySelector('#aboutlegal');
  el.querySelector('.legalbtns').addEventListener('click', (e) => {
    const b = e.target.closest('[data-legal]');
    if (!b) return;
    if (!legal.hidden && legal.dataset.shown === b.dataset.legal) { legal.hidden = true; return; }
    legal.dataset.shown = b.dataset.legal;
    legal.textContent = '…';
    legal.hidden = false;
    if (!window.STORM_TAURI) { legal.textContent = t('about.legal_missing', b.dataset.legal); return; }
    tauri.core.invoke('legal_text', { name: b.dataset.legal })
      .then((text) => { legal.textContent = text; legal.scrollTop = 0; legal.scrollIntoView({ block: 'nearest' }); })
      .catch((x) => { legal.textContent = t('about.legal_missing', String(x)); diagLog('error', `legal_text: ${x}`); });
  });
  const box = el.querySelector('#aboutphotos');
  const fill = (list) => {
    if (!list.length) { box.textContent = t('about.photos_none'); return; }
    const names = new Map([...SIM.meta.values()].map((u) => [u.platform_key, u.platform]).filter(([k]) => k));
    const rows = list.map(([key, p]) => `<tr><td><b>${esc(names.get(key) || key.replace(/^dbs:\w+:/, ''))}</b><br>${esc(p.author)}${p.illustration ? ` (${esc(t('about.illustration'))})` : ''}</td>`
      + `<td class="lic">${esc(p.license)}</td><td><button class="mini" data-source="${esc(p.page)}">${esc(t('photo.source'))}</button></td></tr>`).join('');
    box.innerHTML = `<p>${esc(t('about.photos_note'))}</p><button class="mini" id="aboutphotostoggle">${esc(t('about.photos_show', list.length))}</button>`
      + `<table class="credits" hidden>${rows}</table>`;
    const tbl = box.querySelector('table');
    const tog = box.querySelector('#aboutphotostoggle');
    tog.onclick = () => { tbl.hidden = !tbl.hidden; tog.textContent = tbl.hidden ? t('about.photos_show', list.length) : t('about.photos_hide'); };
    tbl.addEventListener('click', (e) => {
      const b = e.target.closest('[data-source]');
      if (b) tauri.core.invoke('open_source', { url: b.dataset.source }).catch((x) => diagLog('error', `source: ${x}`));
    });
  };
  if (window.STORM_TAURI) tauri.core.invoke('image_credits').then(fill).catch((e) => { box.textContent = String(e); diagLog('error', `image_credits: ${e}`); });
  else fill([]);
}

/** The menu id a key press stands for (the same table in panels.js), or null. */
function menuKey(e) { return KEYS.action(e); }

function startMenu() {
  MENUBAR.mount(document.getElementById('menubar'), doMenu);
  MENUBAR.check('opt:lang:fr', I18N.lang === 'fr');
  MENUBAR.check('opt:lang:en', I18N.lang === 'en');
  onLang((lang) => { MENUBAR.check('opt:lang:fr', lang === 'fr'); MENUBAR.check('opt:lang:en', lang === 'en'); });
  if (!tauri) return;
  // Shortcuts typed in a panel window arrive here (panels.js).
  tauri.event.listen('menu', (e) => doMenu(e.payload));
  setTimeout(syncChecks, 2000);
}

/** Carry out a menu choice, from the menu bar or a shortcut in any window. */
// ---- Ruler, compass and distance (lot P9.7, key R, asked by P on 21/11/2026) -----------------------
// Click points on the map: each leg shows its length, its true bearing and the reverse bearing; a
// range ring (the compass) is drawn around the last point out to the cursor; the label at the
// cursor gives the total and, with one moving unit selected, the time to get there at its speed.
// Right click takes the last point off; R or Escape puts the ruler away.
const RULER = { on: false, pts: [], cur: null };
function rulerGeo(a, b) {
  const R = Math.PI / 180, p1 = a[1] * R, p2 = b[1] * R, dl = (b[0] - a[0]) * R;
  const y = Math.sin(dl) * Math.cos(p2), x = Math.cos(p1) * Math.sin(p2) - Math.sin(p1) * Math.cos(p2) * Math.cos(dl);
  const brg = (Math.atan2(y, x) / R + 360) % 360;
  return { d: haversineM({ lat: a[1], lng: a[0] }, { lat: b[1], lng: b[0] }), brg };
}
function rulerDraw(map) {
  const feats = [], pts = RULER.cur ? [...RULER.pts, RULER.cur] : RULER.pts;
  const deg = (x) => `${String(Math.round(x) % 360).padStart(3, '0')}°`;
  if (pts.length >= 2) feats.push({ type: 'Feature', properties: { k: 'line' }, geometry: { type: 'LineString', coordinates: pts } });
  let total = 0;
  for (let i = 1; i < pts.length; i++) {
    const g = rulerGeo(pts[i - 1], pts[i]);
    total += g.d;
    const mid = [(pts[i - 1][0] + pts[i][0]) / 2, (pts[i - 1][1] + pts[i][1]) / 2];
    feats.push({ type: 'Feature', properties: { k: 'label', t: `${fmtDistBoth(g.d)} · ${deg(g.brg)} (${t('ruler.back')} ${deg(g.brg + 180)})` }, geometry: { type: 'Point', coordinates: mid } });
  }
  for (const p of RULER.pts) feats.push({ type: 'Feature', properties: { k: 'pt' }, geometry: { type: 'Point', coordinates: p } });
  if (RULER.pts.length && RULER.cur) {
    const last = RULER.pts[RULER.pts.length - 1], g = rulerGeo(last, RULER.cur);
    if (g.d > 0) feats.push({ type: 'Feature', properties: { k: 'ring' }, geometry: { type: 'Polygon', coordinates: [ring(last[0], last[1], g.d)] } });
    // Total, and the time to go for one moving unit selected.
    let eta = '';
    const ids = selectionIds();
    const u = ids.length === 1 && SIM.frame ? SIM.frame.units.find((x) => x.id === ids[0]) : null;
    if (u && u.spd > 0.5) { const sec = total / u.spd, h = Math.floor(sec / 3600), m = Math.round((sec % 3600) / 60); eta = ` · ${t('ruler.eta', h ? `${h} h ${String(m).padStart(2, '0')}` : `${m} min`)}`; }
    feats.push({ type: 'Feature', properties: { k: 'total', t: `${pts.length > 2 ? `${t('ruler.total')} ${fmtDistBoth(total)}` : fmtDistBoth(total)}${eta}` }, geometry: { type: 'Point', coordinates: RULER.cur } });
  }
  const data = { type: 'FeatureCollection', features: feats };
  if (!map.getSource('ruler')) {
    map.addSource('ruler', { type: 'geojson', data });
    const c = '#ffd23f';
    map.addLayer({ id: 'ruler_ring', type: 'line', source: 'ruler', filter: ['==', ['get', 'k'], 'ring'], paint: { 'line-color': c, 'line-width': 1, 'line-opacity': 0.5, 'line-dasharray': [4, 3] } });
    map.addLayer({ id: 'ruler_line', type: 'line', source: 'ruler', filter: ['==', ['get', 'k'], 'line'], paint: { 'line-color': c, 'line-width': 1 } });
    map.addLayer({ id: 'ruler_pt', type: 'circle', source: 'ruler', filter: ['==', ['get', 'k'], 'pt'], paint: { 'circle-radius': 3.5, 'circle-color': c, 'circle-stroke-color': '#000', 'circle-stroke-width': 1 } });
    map.addLayer({ id: 'ruler_label', type: 'symbol', source: 'ruler', filter: ['in', ['get', 'k'], ['literal', ['label', 'total']]],
      layout: { 'text-field': ['get', 't'], 'text-font': ['Noto Sans Regular'], 'text-size': 12, 'text-offset': [0, -1.1], 'text-max-width': 40, 'text-allow-overlap': true, 'text-ignore-placement': true },
      paint: { 'text-color': '#ffe58a', 'text-halo-color': '#000', 'text-halo-width': 1.5 } });
  } else map.getSource('ruler').setData(data);
}
function toggleRuler(map) {
  RULER.on = !RULER.on;
  if (RULER.on && SIGHT.on) toggleSight(map);
  RULER.pts = []; RULER.cur = null;
  map.getCanvas().style.cursor = RULER.on ? 'crosshair' : '';
  try { rulerDraw(map); } catch { /* style not ready */ }
  notice(t(RULER.on ? 'ruler.on' : 'ruler.off'));
}
function rulerClick(map, ll) { RULER.pts.push([ll.lng, ll.lat]); rulerDraw(map); }
function rulerMove(map, ll) { RULER.cur = [ll.lng, ll.lat]; if (RULER.pts.length) rulerDraw(map); }
function rulerUndo(map) { RULER.pts.pop(); rulerDraw(map); }

// ---- Line of sight and viewshed (requirement F-13, key V) ---------------------------------------
// Click an observer then a target: the line is drawn green when the target is seen, red from the
// first obstruction when it is not, with the terrain profile in a small box. Right click (or
// Shift + click) draws the area seen around the observer out to 10 km. With one unit selected,
// that unit is the observer (eye height from its kind). Heights: 2 m eye and 2 m target by default.
// The answer comes from the land data only: the simulation is not touched.
const SIGHT = { on: false, obs: null, eye: 2, line: null, fan: null, busy: false, radius: 10000 };
/** The observer given by the selection: one selected unit of the player, or null. */
function sightUnit() {
  const ids = ownSelection();
  if (ids.length !== 1 || !SIM.frame) return null;
  const u = SIM.frame.units.find((x) => x.id === ids[0]);
  if (!u || !u.alive) return null;
  const m = SIM.meta.get(u.id) || {};
  // Same heights as the engine: vehicle sights 2.5 m, ship's lookout 15 m, aircraft at its altitude.
  if (m.domain === 'Air') return { ll: [u.lon, u.lat], eye_msl: Math.max(0, u.alt), label: m.name };
  const eye = m.domain === 'Surface' ? 15 : m.domain === 'Subsurface' ? 1 : 2.5;
  return { ll: [u.lon, u.lat], eye, label: m.name };
}
function sightColours() {
  const cs = getComputedStyle(document.body);
  const v = (n, d) => (cs.getPropertyValue(n) || '').trim() || d;
  return { seen: v('--ne', '#93ae84'), hidden: v('--ho', '#c9705f'), ink: v('--t2', '#c6c9cd'), glass: v('--glass', 'rgba(22,24,27,.9)') };
}
function sightDraw(map) {
  const feats = [];
  if (SIGHT.fan) for (const c of SIGHT.fan.cells) feats.push({ type: 'Feature', properties: { k: 'fan' }, geometry: { type: 'Polygon', coordinates: [[...c, c[0]]] } });
  const L = SIGHT.line;
  if (L) {
    if (L.visible) feats.push({ type: 'Feature', properties: { k: 'seen' }, geometry: { type: 'LineString', coordinates: [L.a, L.b] } });
    else {
      const o = [L.block.lon, L.block.lat];
      feats.push({ type: 'Feature', properties: { k: 'seen' }, geometry: { type: 'LineString', coordinates: [L.a, o] } });
      feats.push({ type: 'Feature', properties: { k: 'hidden' }, geometry: { type: 'LineString', coordinates: [o, L.b] } });
      feats.push({ type: 'Feature', properties: { k: 'block' }, geometry: { type: 'Point', coordinates: o } });
    }
    feats.push({ type: 'Feature', properties: { k: 'end' }, geometry: { type: 'Point', coordinates: L.b } });
  }
  if (SIGHT.obs) feats.push({ type: 'Feature', properties: { k: 'obs' }, geometry: { type: 'Point', coordinates: SIGHT.obs } });
  const data = { type: 'FeatureCollection', features: feats };
  const c = sightColours();
  if (!map.getSource('sight')) {
    map.addSource('sight', { type: 'geojson', data });
    map.addLayer({ id: 'sight_fan', type: 'fill', source: 'sight', filter: ['==', ['get', 'k'], 'fan'], paint: { 'fill-color': c.seen, 'fill-opacity': 0.28, 'fill-antialias': false } });
    map.addLayer({ id: 'sight_seen', type: 'line', source: 'sight', filter: ['==', ['get', 'k'], 'seen'], paint: { 'line-color': c.seen, 'line-width': 1.2 } });
    map.addLayer({ id: 'sight_hidden', type: 'line', source: 'sight', filter: ['==', ['get', 'k'], 'hidden'], paint: { 'line-color': c.hidden, 'line-width': 1.2, 'line-dasharray': [3, 2] } });
    map.addLayer({ id: 'sight_pt', type: 'circle', source: 'sight', filter: ['in', ['get', 'k'], ['literal', ['obs', 'end', 'block']]],
      paint: { 'circle-radius': ['match', ['get', 'k'], 'block', 5, 3.5], 'circle-color': ['match', ['get', 'k'], 'block', c.hidden, 'obs', c.ink, c.seen], 'circle-stroke-color': '#000', 'circle-stroke-width': 1 } });
  } else {
    map.getSource('sight').setData(data);
    map.setPaintProperty('sight_fan', 'fill-color', c.seen);
    map.setPaintProperty('sight_seen', 'line-color', c.seen);
    map.setPaintProperty('sight_hidden', 'line-color', c.hidden);
  }
  sightBox();
}
/** The profile box: verdict, distance, heights and the terrain profile against the line. */
function sightBox() {
  let box = document.getElementById('sightbox');
  const L = SIGHT.line;
  if (!SIGHT.on || (!L && !SIGHT.fan)) { if (box) box.hidden = true; return; }
  if (!box) { box = document.createElement('div'); box.id = 'sightbox'; box.className = 'corners'; document.body.appendChild(box); }
  box.hidden = false;
  const c = sightColours();
  let html = '';
  if (L) {
    const verdict = L.visible ? `<b style="color:${c.seen}">${esc(t('sight.visible'))}</b>` : `<b style="color:${c.hidden}">${esc(t('sight.masked'))}</b>`;
    const why = L.block ? ` · ${esc(t(L.block.terrain ? 'sight.by_terrain' : 'sight.by_cover', fmtDist(L.block.d)))}` : '';
    html += `<div>${verdict} · ${esc(fmtDistBoth(L.distance))}${why}</div>`;
    html += `<small>${esc(t('sight.heights', fmtAlt(L.eye_alt), fmtAlt(L.target_alt)))}</small>`;
    // Profile: ground and cover raised by the Earth's bulge, against the straight line.
    const W = 320, H = 96, s = L.samples, n = s.length;
    if (n > 1) {
      let lo = Infinity, hi = -Infinity;
      for (const p of s) { lo = Math.min(lo, p.ground + p.bulge, p.line); hi = Math.max(hi, p.top + p.bulge, p.line); }
      if (hi - lo < 10) hi = lo + 10;
      const pad = (hi - lo) * 0.08; lo -= pad; hi += pad;
      const x = (d) => (d / L.distance) * W, y = (h) => H - ((h - lo) / (hi - lo)) * H;
      const step = Math.max(1, Math.floor(n / 400));
      const pts = (f) => { const a = []; for (let i = 0; i < n; i += step) a.push(`${x(s[i].d).toFixed(1)},${y(f(s[i])).toFixed(1)}`); a.push(`${x(s[n - 1].d).toFixed(1)},${y(f(s[n - 1])).toFixed(1)}`); return a.join(' '); };
      const ground = `0,${H} ${pts((p) => p.ground + p.bulge)} ${W},${H}`;
      const lineCol = L.visible ? c.seen : c.hidden;
      let mark = '';
      if (L.block) {
        const p = s.reduce((b, q) => (Math.abs(q.d - L.block.d) < Math.abs(b.d - L.block.d) ? q : b), s[0]);
        mark = `<circle cx="${x(p.d).toFixed(1)}" cy="${y(L.block.height + p.bulge).toFixed(1)}" r="3.5" fill="${c.hidden}" stroke="#000"/>`;
      }
      html += `<svg width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" aria-label="${esc(t('sight.profile'))}">`
        + `<polyline points="${pts((p) => p.top + p.bulge)}" fill="none" stroke="${c.ink}" stroke-opacity="0.45" stroke-width="1"/>`
        + `<polygon points="${ground}" fill="${c.ink}" fill-opacity="0.22" stroke="${c.ink}" stroke-width="1"/>`
        + `<line x1="0" y1="${y(L.eye_alt).toFixed(1)}" x2="${W}" y2="${y(L.target_alt).toFixed(1)}" stroke="${lineCol}" stroke-width="1.6"/>${mark}</svg>`;
      html += `<small>${esc(t('sight.profile_legend'))}</small>`;
    }
  }
  if (SIGHT.fan) html += `<div>${esc(t('sight.fan', fmtDist(SIGHT.fan.radius), Math.round(SIGHT.fan.seen_share * 100)))}</div>`;
  if ((L && !L.land) || (SIGHT.fan && !SIGHT.fan.land)) html += `<small>${esc(t('sight.no_land'))}</small>`;
  box.innerHTML = html;
}
function toggleSight(map) {
  SIGHT.on = !SIGHT.on; SIGHT.obs = null; SIGHT.line = null; SIGHT.fan = null;
  if (SIGHT.on && RULER.on) toggleRuler(map);
  map.getCanvas().style.cursor = SIGHT.on ? 'crosshair' : '';
  try { sightDraw(map); } catch { /* style not ready */ }
  MENUBAR.check('act:sight', SIGHT.on);
  notice(t(SIGHT.on ? 'sight.on' : 'sight.off'));
}
/** Observer heights for the commands: the selected unit's, else the default eye. */
function sightEye(u) { return u ? (u.eye_msl != null ? { eyeMsl: u.eye_msl } : { eye: u.eye }) : { eye: SIGHT.eye }; }
function sightClick(map, e) {
  const ll = [e.lngLat.lng, e.lngLat.lat];
  if (e.originalEvent && e.originalEvent.shiftKey) { sightFan(map, ll); return; }
  const u = sightUnit();
  if (!u && (!SIGHT.obs || SIGHT.line)) { SIGHT.obs = ll; SIGHT.line = null; sightDraw(map); notice(t('sight.pick_target')); return; }
  const a = u ? u.ll : SIGHT.obs;
  SIGHT.obs = a;
  if (SIGHT.busy) return;
  SIGHT.busy = true;
  tauri.core.invoke('sight_line', { lat1: a[1], lon1: a[0], lat2: ll[1], lon2: ll[0], target: 2, ...sightEye(u) })
    .then((r) => { SIGHT.line = { ...r, a, b: ll }; sightDraw(map); })
    .catch((err) => report('sight', err))
    .finally(() => { SIGHT.busy = false; });
}
function sightFan(map, ll) {
  const u = sightUnit();
  const o = u ? u.ll : ll;
  SIGHT.obs = o;
  if (SIGHT.busy) return;
  SIGHT.busy = true;
  notice(t('sight.computing'));
  tauri.core.invoke('sight_fan', { lat: o[1], lon: o[0], radius: SIGHT.radius, rays: 360, target: 2, ...sightEye(u) })
    .then((r) => { SIGHT.fan = r; sightDraw(map); notice(''); })
    .catch((err) => report('sight', err))
    .finally(() => { SIGHT.busy = false; });
}

// ---- Keyboard actions (lot P9.7): orders and map actions behind the keys of the wargame set ----
const KBD = { mouse: null, track: false, labels: true, roeAll: false, gotoMode: false, unitIdx: -1 };
function kbdAction(id) {
  const map = SIM.map;
  if (!map) return true;
  const each = (ids, args) => { const seq = ++SIM.seq; for (const unit of ids) sendOrder({ seq, unit, ...args }).catch(() => {}); };
  const own = () => (SIM.frame ? SIM.frame.units : []).filter((u) => u.alive && (SIM.meta.get(u.id) || {}).side === 0).map((u) => u.id);
  const sel = ownSelection();
  const card = (sec) => { openPanel('card'); for (const ms of [250, 900]) setTimeout(() => tauri.event.emitTo('panel-card', 'card_section', sec).catch(() => {}), ms); };
  switch (id) {
    case 'act:attack': case 'act:attack_with': {
      const hit = KBD.mouse ? hitAt(map, KBD.mouse) : {};
      if (!hit.contact) { notice(t('kbd.no_contact')); return true; }
      if (!sel.length) { notice(t('kbd.no_selection')); return true; }
      if (id === 'act:attack') attack(hit.contact, sel);
      else attackWithItems(hit.contact, sel[0]).then((items) => showMenu(KBD.mouse, [{ head: t('rad.attack_with') }, ...items])).catch((e) => report('attack', e));
      return true;
    }
    case 'act:card_weapons': case 'act:card_mounts': card('weapons'); return true;
    case 'act:card_sensors': card('sensors'); return true;
    case 'act:card_state': card('state'); return true;
    case 'act:oob_contacts': openPanel('oob'); openPanel('contacts'); return true;
    case 'act:roe_hold': {
      if (!sel.length) { notice(t('kbd.no_selection')); return true; }
      // Weapons hold, or back to the inherited rules when the first unit already holds.
      tauri.core.invoke('sim_unit', { id: sel[0] }).then((u) => {
        const hold = !(u && u.roe === 'roe.hold');
        each(sel, hold ? { kind: 'roe', level: 'hold' } : { kind: 'clear_roe' });
        notice(t(hold ? 'kbd.roe_hold' : 'kbd.roe_inherit', sel.length));
      }).catch((e) => report('roe', e));
      return true;
    }
    case 'act:roe_hold_all': {
      KBD.roeAll = !KBD.roeAll;
      const ids = own();
      each(ids, KBD.roeAll ? { kind: 'roe', level: 'hold' } : { kind: 'clear_roe' });
      notice(t(KBD.roeAll ? 'kbd.roe_hold' : 'kbd.roe_inherit', ids.length));
      return true;
    }
    case 'act:cancel_attack': if (sel.length) cancelAttacks(sel); return true;
    case 'act:cancel_attack_all': cancelAttacks(own()); return true;
    case 'act:stop': if (sel.length) { each(sel, { kind: 'stop' }); notice(t('kbd.stopped', sel.length)); } return true;
    case 'act:stop_all': { const ids = own(); each(ids, { kind: 'stop' }); notice(t('kbd.stopped', ids.length)); return true; }
    case 'act:leave_mission': if (sel.length) { each(sel, { kind: 'leave' }); notice(t('kbd.left_mission', sel.length)); } return true;
    case 'act:goto':
      if (!sel.length && SIM.selFormation == null) { notice(t('kbd.no_selection')); return true; }
      KBD.gotoMode = true; map.getCanvas().style.cursor = 'crosshair'; notice(t('kbd.goto'));
      return true;
    case 'act:track':
      KBD.track = !KBD.track && selectionIds().length > 0;
      notice(t(KBD.track ? 'kbd.track_on' : 'kbd.track_off'));
      return true;
    case 'act:next_unit': case 'act:prev_unit': {
      const ids = own().sort((a, b) => a - b);
      if (!ids.length) return true;
      const cur = selectionIds().length === 1 ? ids.indexOf(selectionIds()[0]) : KBD.unitIdx;
      const i = ((cur < 0 ? (id === 'act:next_unit' ? -1 : 0) : cur) + (id === 'act:next_unit' ? 1 : -1) + ids.length) % ids.length;
      KBD.unitIdx = i;
      select(map, ids[i]); centreOn(map, [ids[i]]);
      return true;
    }
    case 'act:labels': {
      KBD.labels = !KBD.labels;
      for (const l of ['units', 'formations', 'contacts']) if (map.getLayer(l)) map.setPaintProperty(l, 'text-opacity', KBD.labels ? ['case', ['==', ['get', 'up'], 1], 0, 1] : 0);
      map.triggerRepaint();
      notice(t(KBD.labels ? 'kbd.labels_on' : 'kbd.labels_off'));
      return true;
    }
    case 'act:zoom_in': map.zoomIn({ duration: 200 }); return true;
    case 'act:zoom_out': map.zoomOut({ duration: 200 }); return true;
    case 'act:ruler': toggleRuler(map); return true;
    case 'act:sight': toggleSight(map); return true;
    case 'act:search': MAPSEARCH.focus(); return true;
    default: return false;
  }
}

function doMenu(id) {
  if (id.startsWith('view:fly:')) {
    FLY.s = parseFloat(id.slice(9)) || 0.6;
    try { localStorage.setItem('storm.fly_s', String(FLY.s)); } catch { /* storage unavailable */ }
    syncChecks(); return;
  }
  if (id.startsWith('view:exag:')) {
    RELIEF.k = parseFloat(id.slice(10)) || 2;
    try { localStorage.setItem('storm.relief_exag', String(RELIEF.k)); } catch { /* storage unavailable */ }
    if (SIM.map && SIM.map.getTerrain && SIM.map.getTerrain()) SIM.map.setTerrain({ source: 'terrain', exaggeration: RELIEF.k });
    syncChecks(); return;
  }
  if (id === 'view:legend') { LEGEND.toggle(); setTimeout(syncChecks, 100); return; }
  if (id.startsWith('wx:')) { if (SIM.map) WXF.toggleSub(SIM.map, id.slice(3)); setTimeout(syncChecks, 100); return; }
  if (id === 'opt:geo') { PACKS.open(); return; }
  if (id.startsWith('act:') && kbdAction(id)) return;
  if (id.startsWith('mapview:')) { const [, op, n] = id.split(':'); mapView(n, op === 'save'); return; }
  if (id === 'help:palette') { openPalette(); return; }
  if (id === 'opt:compact') { setCompact(document.body.dataset.compact !== '1'); return; }
  if (id === 'view:altstalk') {
    OPTS.write('altstalk', stalksOn() ? '0' : '1');
    SIM.camMoved = true; if (SIM.map) SIM.map.triggerRepaint();
    MENUBAR.check('view:altstalk', stalksOn()); return;
  }
  if (id === 'opt:flashes') {
    FLASH.on = !FLASH.on;
    try { localStorage.setItem('storm.flashes', FLASH.on ? '1' : '0'); } catch { /* storage unavailable */ }
    MENUBAR.check('opt:flashes', FLASH.on); return;
  }
  if (id === 'time:stops') { openStops(); return; }
  if (id === 'layer:territories') { setTerritories(!TERR.on); return; }
  if (id === 'layer:roezones') { setRoeZones(!RZONE.on); return; }
  if (id.startsWith('space:sel:')) { selectSat(Number(id.slice(10)), true); return; }
  if (id.startsWith('intel:goto:')) {
    const [lon, lat, km] = id.slice(11).split(':').map(Number);
    const d = (km * 1.4) / 111.32;
    SIM.map.fitBounds([[lon - d / Math.cos(lat * Math.PI / 180), lat - d], [lon + d / Math.cos(lat * Math.PI / 180), lat + d]], { duration: 600 });
    return;
  }
  if (id === 'time:until') { openUntil(); return; }
  if (id === 'cmd:delegate') { openDelegate(); return; }
  // The missions window also holds the objectives (lot P9.4).
  if (id === 'panel:objectives' || id === 'cmd:mission' || id === 'cmd:objectives') { openPanel('missions'); return; }
  if (id === 'cmd:doctrine') { openPanel('doctrine'); return; }
  // Lot M30a (point 27.22): the side's emission state is set in the doctrine window; the
  // command post and the order delays are told, and the map goes to the post.
  if (id === 'cmd:emcon') { openPanel('doctrine'); return; }
  if (id === 'cmd:posts') {
    tauri.core.invoke('sim_realism').then((r) => {
      const delays = t(`opt.delays_${r.delays}`);
      if (!r.networked) { notice(t('cmd.posts_none', delays)); return; }
      if (!r.post) { notice(t('cmd.posts_nopost', delays)); return; }
      const [name, alive, lat, lon] = r.post;
      notice(t(alive ? 'cmd.posts_post' : 'cmd.posts_lost', name, delays));
      SIM.map.flyTo({ center: [lon, lat], zoom: Math.max(SIM.map.getZoom(), 8), duration: 800 });
    }).catch((e) => report('posts', e));
    return;
  }
  // Series 1 (point 7.17): the chronological plan of the missions.
  if (id === 'cmd:plan') { openPanel('plan'); return; }
  // F5 (AI decisions): the window, and Ares mode behind its access code when it is off.
  if (id === 'panel:ai') { openPanel('ai'); if (!aresOn()) requestAres(); return; }
  // Lot D3: Ctrl+I puts the base sheet window in search mode.
  if (id === 'panel:dbsheet') OPTS.write('dbsheet_focus', String(Date.now()));
  if (id.startsWith('panel:')) { openPanel(id.slice(6)); return; }
  if (id.startsWith('view:theme:') || id.startsWith('view:symb:')) {
    const sel = document.getElementById(id.startsWith('view:theme:') ? 'theme' : 'symbology');
    sel.value = id.split(':')[2];
    sel.dispatchEvent(new Event('change'));
    return;
  }
  if (id === 'help:about') { about(); return; }
  // Lot P13.3: update of the installed application (signed; only in the installer build).
  if (id === 'help:update') {
    if (!tauri) return;
    notice(t('upd.checking'));
    tauri.core.invoke('app_update', { install: false }).then((v) => {
      if (!v) { notice(t('upd.none')); return; }
      const box = document.getElementById('map').getBoundingClientRect();
      showMenu({ x: box.width / 2 - 120, y: 80 }, [{ head: t('upd.found', v) }, { label: t('upd.install'), run: () => {
        notice(t('upd.installing'));
        tauri.core.invoke('app_update', { install: true }).catch((e) => notice(t('upd.error', String(e))));
      } }, { label: t('upd.later'), run: () => {} }]);
    }).catch((e) => notice(String(e) === 'updater-off' ? t('upd.off') : t('upd.error', String(e))));
    return;
  }
  if (id === 'help:log') { showLogPath(); return; }
  if (id === 'help:scenarios' || id === 'help:space' || id === 'help:windows' || id === 'help:geo') {
    const topic = { 'help:scenarios': 'scenarios', 'help:space': 'espace', 'help:windows': 'fenetres', 'help:geo': 'geopolitique' }[id];
    try { localStorage.setItem('storm.helptopic', topic); } catch { /* storage unavailable */ }
    openPanel('help'); return;
  }
  if (id === 'game:home') { HOME.show('scenarios'); return; }
  if (id === 'game:new' || id === 'game:open') { HOME.show('scenarios'); return; }
  if (id === 'game:create') { HOME.edit('new'); return; }
  if (id === 'game:briefing') { openPanel('briefing'); return; }
  if (id === 'opt:keys_changed') { MENUBAR.refresh(); return; }
  if (id === 'view:ares') { if (aresOn()) setAres(false); else requestAres(); return; }
  if (id === 'view:ares_off') { setAres(false); return; }
  if (id === 'view:ares_on') { requestAres(); return; }
  if (id.startsWith('edit:')) { try { localStorage.setItem('storm.edtab', { 'edit:missions': 'missions', 'edit:formations': 'forces', 'edit:objectives': 'objectives', 'edit:weather': 'general' }[id] || 'general'); } catch { /* storage unavailable */ } openPanel('editor'); return; }
  if (id === 'opt:settings' || id === 'opt:realism' || id === 'opt:display' || id === 'opt:units' || id === 'opt:time' || id === 'opt:keys' || id === 'help:keys') { openPanel('options'); return; }
  // From the briefing window: the clock was started; forget a stale stop banner and take the keyboard.
  if (id === 'time:run') { const n = document.getElementById('stopnote'); if (n) n.hidden = true; UNTIL.tick = null; window.focus(); return; }
  if (id === 'game:debrief') { openPanel('debrief'); return; }
  if (id === 'game:replay') { REPLAY.open(); return; }
  if (id.startsWith('view:ui:')) { setUiTheme(id.slice(8)); return; }
  // Ctrl + arrows (P, 26/11/2026): next or previous theme, in a loop.
  if (id === 'view:map_theme_next' || id === 'view:map_theme_prev') {
    // In the order of the View > Map theme menu.
    const order = ['standard', 'modern', 'futurist', 'jour', 'graphite-nuit', 'graphite-jour'].filter((k) => STORM_THEMES.THEMES[k]);
    const sel = document.getElementById('theme');
    if (!sel || !order.length) return;
    const n = order.length, cur = Math.max(0, order.indexOf(SIM.mapTheme));
    const k = order[(cur + (id.endsWith('next') ? 1 : n - 1)) % n];
    sel.value = k;
    sel.dispatchEvent(new Event('change'));
    notice(t('theme.map_now', t(`menu.view.theme.${k}`)));
    return;
  }
  if (id === 'view:ui_theme_next' || id === 'view:ui_theme_prev') {
    const list = ['nuit', 'jour'], cur = list.indexOf(document.body.dataset.theme === 'jour' ? 'jour' : 'nuit');
    const k = list[(cur + (id.endsWith('next') ? 1 : list.length - 1)) % list.length];
    setUiTheme(k);
    notice(t('theme.ui_now', t(`menu.view.ui.${k}`)));
    return;
  }
  if (id === 'game:quit') { if (tauri) tauri.core.invoke('app_quit'); return; }
  if (id.startsWith('opt:lang:')) { if (tauri) tauri.core.invoke('ui_lang', { lang: id.slice(9) }).catch((e) => report('lang', e)); return; }
  if (id === 'view:banner') {
    BANNER.on = !BANNER.on;
    try { localStorage.setItem('storm.banner', BANNER.on ? '1' : '0'); } catch { /* storage unavailable */ }
    showBanner(); setTimeout(syncChecks, 100); return;
  }
  const b = MENU_BTN[id] && document.getElementById(MENU_BTN[id]);
  if (b && !b.disabled) { b.click(); setTimeout(syncChecks, 300); }
}

// ---- Ocean (lot P3.10): sound-speed profile on a right click at sea -------------------------
/** Thermocline (P, 20/11/2026): depth of the steepest fall of temperature with depth, between
 *  two levels of the profile, when it falls by 0.05 °C/m or more; null otherwise. */
function thermocline(pts) {
  let best = null;
  for (let i = 1; i < pts.length; i++) {
    const dz = pts[i][0] - pts[i - 1][0];
    if (dz <= 0) continue;
    const g = (pts[i - 1][2] - pts[i][2]) / dz;
    if (g >= 0.05 && (!best || g > best.g)) best = { depth: (pts[i][0] + pts[i - 1][0]) / 2, g, top: pts[i - 1][0], bottom: pts[i][0] };
  }
  return best;
}

function profileSvg(p) {
  const W = 230, H = 190, L = 38, B = 26, T = 8, Rr = 10, pts = p.points;
  const dmax = Math.max(10, pts[pts.length - 1][0]);
  const cs = pts.map((q) => q[1]), cmin = Math.floor(Math.min(...cs) - 1), cmax = Math.ceil(Math.max(...cs) + 1);
  const x = (c) => L + (W - L - Rr) * (c - cmin) / (cmax - cmin), y = (d) => T + (H - T - B) * d / dmax;
  const line = pts.map((q, i) => `${i ? 'L' : 'M'}${x(q[1]).toFixed(1)},${y(q[0]).toFixed(1)}`).join('');
  const ticksD = [0, dmax / 2, dmax].map((d) => `<text x="${L - 4}" y="${y(d) + 4}" text-anchor="end">${Math.round(d)}</text><line x1="${L}" x2="${W - Rr}" y1="${y(d)}" y2="${y(d)}" class="grid"/>`).join('');
  const ticksC = [cmin, (cmin + cmax) / 2, cmax].map((c) => `<text x="${x(c)}" y="${H - B + 14}" text-anchor="middle">${Math.round(c)}</text>`).join('');
  const th = thermocline(pts);
  const thl = th ? `<rect x="${L}" y="${y(th.top).toFixed(1)}" width="${W - L - Rr}" height="${Math.max(1, y(th.bottom) - y(th.top)).toFixed(1)}" class="thermo-band"/>`
    + `<line x1="${L}" x2="${W - Rr}" y1="${y(th.depth).toFixed(1)}" y2="${y(th.depth).toFixed(1)}" class="thermo"/>`
    + `<text x="${W - Rr - 2}" y="${(y(th.depth) - 3).toFixed(1)}" text-anchor="end" class="thermo-t">${t('ocean.thermocline_short')}</text>` : '';
  return `<svg width="${W}" height="${H}" class="prof">${ticksD}${ticksC}${thl}<path d="${line}"/>`
    + `<text x="${W - Rr}" y="${H - 2}" text-anchor="end">c (m/s)</text><text x="2" y="${T + 4}">m</text></svg>`;
}

/** Degrees and decimal minutes, e.g. 54°21,456′ N. */
function dm(v, pos, neg) {
  const a = Math.abs(v), d = Math.floor(a), m = (a - d) * 60;
  return `${d}°${m.toFixed(3).padStart(6, '0').replace('.', I18N.lang === 'fr' ? ',' : '.')}′ ${v >= 0 ? pos : neg}`;
}

const COMPASS = ['dir.n', 'dir.ne', 'dir.e', 'dir.se', 'dir.s', 'dir.sw', 'dir.w', 'dir.nw'];

/** Right click on land: elevation, cover, slope, going across country, nearest road. */
function terrainHtml(ti, ll) {
  const where = `<span class="dim">${dm(ll.lat, 'N', 'S')} · ${dm(ll.lng, 'E', t('dir.w_letter'))}</span>`;
  const title = `<b>${t('terrain.title')}</b><br>${where}<br>`;
  if (!ti.ok) return title + t('terrain.no_data');
  const n = (x) => fmtNum(x, 0);
  const rows = [];
  const water = ti.cover === 'water';
  rows.push(water ? t('terrain.water_level', n(ti.elevation)) : t(ti.bare ? 'terrain.altitude_bare' : 'terrain.altitude_surface', n(ti.elevation)));
  const above = ti.surface - ti.elevation;
  if (ti.bare && above >= 2) rows.push(t('terrain.canopy', n(ti.surface), n(above)));
  rows.push(t('terrain.cover', ti.cover_name) + (ti.obstacle > 0 ? ` · ${t('terrain.obstacle', n(ti.obstacle))}` : ''));
  if (!water && ti.cover !== 'unknown') {
    rows.push(ti.slope >= 1 ? t('terrain.slope_to', n(ti.slope), t(COMPASS[Math.round(ti.aspect / 45) % 8])) : t('terrain.slope', '< 1'));
    const g = (x) => (x <= 0 ? t('terrain.impassable') : `${n(x)} %`);
    rows.push(t('terrain.going', g(ti.going_tracked), g(ti.going_wheeled)));
  }
  if (water) rows.push(t('terrain.water'));
  if (ti.road) {
    const r = ti.road;
    let txt = t(r.bridge ? 'terrain.bridge' : 'terrain.road', r.class, n(r.distance));
    if (r.bridge) txt += ' · ' + (r.limit_t ? t('terrain.limit', n(r.limit_t)) : t('terrain.any_vehicle'));
    if (r.destroyed) txt += ` · <b>${t('terrain.destroyed')}</b>`;
    rows.push(txt);
  } else rows.push(t('terrain.no_road'));
  return title + rows.join('<br>');
}

// ---- Orders menu, groups, similar units (lot P9.3) ----------------------------------------------

/** Registry V0b: messages of the engine thread for the player (terrain fault, automatic save,
 * engine stop), read every two seconds; the automatic save period is passed on with them. */
function startAlerts() {
  // The automatic save period of the options (registry V0b, 15 simulated minutes by default).
  let sent = null;
  const period = () => {
    const m = Math.max(0, Math.round(Number(OPTS.read('autosave', '15')) || 0));
    if (m !== sent) tauri.core.invoke('sim_autosave', { minutes: m }).then(() => { sent = m; }).catch((e) => report('autosave', e));
  };
  period();
  // Registry 54.5: the region of the passes chosen in the Space window (« Passages sur »), kept
  // in the options, followed by the log, the automatic stop and the sounds.
  let regionSent = null;
  const region = () => {
    const r = OPTS.read('space_region', '');
    if (r !== regionSent) tauri.core.invoke('sim_space_region', { name: r || null }).then(() => { regionSent = r; }).catch((e) => report('space region', e));
  };
  region();
  // Registry 26.61: an automatic save is told once per session in the time bar; the later ones
  // (very frequent at high compression) only in the tooltip of the Save button and the log.
  let autoTold = false;
  setInterval(() => {
    period();
    region();
    tauri.core.invoke('sim_alerts').then((list) => {
      for (const a of list) {
        if (a.kind === 'autosave') {
          const b = document.getElementById('save');
          if (b) b.title = `${t('tip.save')}\n${a.text}`;
          if (autoTold) continue;
          autoTold = true;
        }
        notice(a.text, a.kind === 'save' ? 'systeme/sauvegarde-echouee' : a.kind === 'engine' ? 'systeme/moteur-arrete' : 'missions/message');
        if (a.kind !== 'autosave') report(a.kind, a.text);
        if (a.kind === 'engine') window.alert(a.text);
      }
    }).catch(() => {});
  }, 2000);
}

/** Short message in the time bar for a few seconds. */
function notice(text, sound = 'missions/message') {
  const el = document.getElementById('alert');
  if (!el) return;
  if (sound) SOUND.play(sound);
  el.textContent = text;
  clearTimeout(notice.timer);
  notice.timer = setTimeout(() => { el.textContent = ''; }, 4000);
}

/** Weapon domain index of a contact (air, surface, land, subsurface), from its domain bits. */
const DOMAIN_INDEX = { 1: 0, 2: 1, 8: 2, 4: 3 };

const CTX = { el: null };
function closeContext() { if (CTX.el) { CTX.el.remove(); CTX.el = null; } }

/** What is under a point of the map: a contact, one of the player's units, or nothing. */
function hitAt(map, point) {
  const layers = ['contacts', 'units'].filter((l) => map.getLayer(l));
  // A small box around the point (a plain {x, y} would be read as the whole view).
  const box = [[point.x - 4, point.y - 4], [point.x + 4, point.y + 4]];
  const hits = map.queryRenderedFeatures(box, { layers });
  const ch = hits.find((f) => f.layer.id === 'contacts');
  const c = ch && SIM.frame && SIM.frame.contacts.find((x) => x.contact === ch.properties.contact);
  if (c) return { contact: c };
  const uh = hits.find((f) => f.layer.id === 'units' && SIM.meta.get(f.properties.id) && SIM.meta.get(f.properties.id).side === 0);
  return uh ? { unit: uh.properties.id } : {};
}

const CYBER_KEYS = ['cyber.recon', 'cyber.network', 'cyber.command', 'cyber.radar', 'cyber.base', 'cyber.station'];
/** Escalation level of each operation (`storm_core::engine::cyber::CyberKind::params`). */
const CYBER_LEVELS = [1, 2, 2, 2, 3, 2];

/** The player's living units of the selection. */
const ownSelection = () => selectionIds().filter((id) => { const m = SIM.meta.get(id); return m && m.side === 0; });

/** Orders available at a point (lot P9.3 ter): one model for the right-click list and the
 *  radial menu. Sectors: { icon, label, run } or { icon, label, sub: [{ label, run }] }. */
async function orderModel(map, point, lngLat, hit) {
  const each = (ids, args) => { const seq = ++SIM.seq; for (const unit of ids) sendOrder({ seq, unit, ...args }).catch(() => {}); };
  if (hit.contact) {
    const c = hit.contact, ids = ownSelection();
    // Registry 46.16 (P, 19/12/2026): aircraft, ships and submarines of the selection escort the
    // contact (an intercepted aircraft seen out of the airspace, a ship shadowed).
    const escorts = ids.filter((x) => { const m = SIM.meta.get(x); return m && ['Air', 'Surface', 'Subsurface'].includes(m.domain); });
    const sectors = [
      { icon: '⇉', label: escorts.length ? t('rad.escort_n', escorts.length) : t('rad.escort'), disabled: !escorts.length, run: () => {
        each(escorts, { kind: 'follow', contact: c.contact });
        notice(t('order.escort_sent', escorts.length, `C${c.contact}`));
      } },
      { icon: '⌖', label: ids.length ? t('rad.attack_n', ids.length) : t('rad.attack'), disabled: !ids.length, run: () => attack(c, ids) },
      { icon: '◎', label: t('rad.centre'), run: () => map.flyTo({ center: [c.lon, c.lat], duration: 500 }) },
      // Request of P (18/12/2026): the contact's card from its menu too (a short one until it is
      // identified); the menu had none, so a right-click with an aircraft selected showed no card.
      { icon: 'ℹ', label: t('rad.contact_card'), run: () => {
        CARD.pub = JSON.stringify([[], null]);
        select(map, null);
        tauri.core.invoke('ui_select_contact', { contact: c.contact }).catch((err) => report('select', err));
        openPanel('card');
      } },
      // F-34: the player's posture on the contact, for the decision to open fire on the units' own.
      { icon: '⚑', label: t('rad.posture'), sub: ['hostile', 'neutral', 'friend', 'ignore', 'none'].map((k) => ({
        label: `${c.posture === k || (k === 'none' && !c.posture) ? '✓ ' : ''}${t(`posture.${k}`)}`,
        run: () => tauri.core.invoke('sim_posture', { seq: ++SIM.seq, contact: c.contact, posture: k === 'none' ? null : k })
          .then(() => notice(t('posture.set', c.contact, t(`posture.${k}`)))).catch((e) => report('posture', e)) })) },
    ];
    if (ids.length === 1) sectors.splice(1, 0, { icon: '⊕', label: t('rad.attack_with'), sub: await attackWithItems(c, ids[0]) });
    // Lot P12.6: cyber operations against the unit behind the contact, when the geopolitics is on.
    // Point 27.20: each operation shows its escalation level; one above the allowed level is
    // marked as an overstep (counted, with its costs, if the adversary attributes it).
    if (GEO.on) sectors.push({ icon: '⌁', label: t('rad.cyber'), sub: [0, 1, 2, 3, 4, 5].map((kind) => {
      const lvl = CYBER_LEVELS[kind], over = GEO.allowed > 0 && lvl > GEO.allowed;
      return { label: `${t(CYBER_KEYS[kind])} · ${t(over ? 'cyber.level_over' : 'cyber.level', lvl)}`, run: () => {
        tauri.core.invoke('sim_cyber_start', { seq: ++SIM.seq, kind, contact: c.contact })
          .then(() => notice(t('cyber.sent', t(CYBER_KEYS[kind]), c.contact) + (over ? ' — ' + t('cyber.sent_over', lvl, GEO.allowed) : ''))).catch((e) => report('cyber', e));
      } };
    }) });
    return { head: t('ctx.contact', c.contact), sectors };
  }
  if (hit.unit != null) {
    const id = hit.unit, m = SIM.meta.get(id), sel = selectionIds(), ids = sel.includes(id) ? sel : [id];
    let rows = [];
    try { rows = await tauri.core.invoke('sim_roster', { ids }); } catch { /* none */ }
    const busy = rows.filter((r) => r.attack != null).map((r) => r.id);
    const air = rows.filter((r) => r.alive && r.domain === 'Air').map((r) => r.id), subRows = rows.filter((r) => r.alive && r.domain === 'Subsurface'), subs = subRows.map((r) => r.id);
    const ground = rows.filter((r) => r.alive && r.domain === 'Ground').map((r) => r.id), alive = rows.filter((r) => r.alive).map((r) => r.id);
    const uuvAboard = rows.filter((r) => r.alive && r.uuv_carrier != null && r.uuv_aboard).map((r) => r.id);
    const uuvOut = rows.filter((r) => r.alive && r.uuv_carrier != null && !r.uuv_aboard).map((r) => r.id);
    // Lot P20.10: the selected units board the clicked carrier; carriers set their units down.
    const clicked = rows.find((r) => r.id === id);
    let boarders = [];
    if (clicked && clicked.alive && clicked.can_carry) {
      try { boarders = (await tauri.core.invoke('sim_roster', { ids: selectionIds().filter((x) => x !== id) })).filter((r) => r.alive && r.can_board && r.carried_by == null).map((r) => r.id); } catch { /* none */ }
    }
    const carriers = rows.filter((r) => r.alive && r.passengers > 0).map((r) => r.id);
    const conduct = [
      ...[[0.25, '¼'], [0.5, '½'], [0.75, '¾'], [1, t('btn.max')]].map(([k, l]) => ({ label: `${t('card.ordered_speed')} ${l}`, run: () => each(alive, { kind: 'speed_share', speed: k }) })),
      ...(air.length ? [150, 1000, 3000, 6000, 9000].map((a) => ({ label: `${t('card.ordered_alt')} ${fmtAlt(a)}`, run: () => each(air, { kind: 'altitude', alt: a }) })) : []),
      ...(subs.length ? [[0, t('btn.surface')], [null, t('btn.periscope')], [100, '100 m'], [200, '200 m']].map(([d, l]) => ({ label: `${t('card.ordered_depth')} ${l}`, run: () => { const seq = ++SIM.seq; for (const r of subRows) sendOrder({ seq, unit: r.id, kind: 'altitude', alt: -(d ?? periscopeDepth(r.snorkel)) }).catch(() => {}); } })) : []),
      ...(ground.length ? [{ label: `${t('card.route')} : ${t('btn.roads')}`, run: () => each(ground, { kind: 'roads', level: 'on' }) }, { label: `${t('card.route')} : ${t('btn.off_road')}`, run: () => each(ground, { kind: 'roads', level: 'off' }) }] : []),
    ];
    // Lot M12: the other selected ships replenish from this one when it carries fuel cargo;
    // registry 26.18 (rest): or munitions only (`supply`).
    let cargo = null;
    try { const card = await tauri.core.invoke('sim_unit', { id }); cargo = card && card.alive && (card.cargo_t > 0 || card.stores > 0) ? (card.cargo_t || 0) : null; } catch { /* none */ }
    const receivers = rows.filter((r) => r.alive && r.id !== id && r.domain === 'Surface').map((r) => r.id);
    const escortOf = rows.filter((r) => r.alive && r.id !== id && ['Air', 'Surface', 'Subsurface'].includes(r.domain)).map((r) => r.id);
    const sectors = [
      ...(cargo != null && m.side === 0 ? [{ icon: '⛽', label: t('rad.replenish_n', receivers.length), disabled: !receivers.length,
        run: () => { each(receivers, { kind: 'replenish', target: id }); notice(t('replenish.sent', receivers.length, m.name)); } }] : []),
      { icon: '▣', label: t('rad.select'), run: () => select(map, id) },
      { icon: '≡', label: t('rad.similar'), run: () => selectSimilar(map, id) },
      { icon: '⋯', label: t('rad.formation'), disabled: !SIM.memberOf.has(id), run: () => selectFormation(map, SIM.memberOf.get(id)) },
      { icon: '⇡', label: t('rad.conduct'), disabled: !alive.length, sub: conduct },
      { icon: '⚑', label: t('rad.mission'), disabled: !alive.length, sub: await missionItems(alive, rows) },
      // Lot P22: a new mission, set up in the Missions window, among the kinds these units can fly or sail.
      ...(m.side === 0 ? [{ icon: '✚', label: t('mz.new_mission'), disabled: !alive.length, sub: newMissionItems(rows, lngLat) }] : []),
      { icon: '■', label: t('rad.stop'), disabled: !alive.length, run: () => each(alive, { kind: 'stop' }) },
      // Registry 46.16: the other selected aircraft, ships and submarines escort the clicked unit.
      ...(escortOf.length ? [{ icon: '⇉', label: t('rad.escort_unit', escortOf.length, m.name), run: () => {
        each(escortOf, { kind: 'follow', target: id });
        notice(t('order.escort_sent', escortOf.length, m.name));
      } }] : []),
      // Registry 27.3: aircraft stay on the ground at their base, or take off (after their turnaround).
      // Registry 29.1: "Return / land on deck": back to its base or ship, then resumes its mission.
      ...(air.length ? [{ icon: '⇵', label: t('rad.ground_air'), sub: [
        { label: t('rad.rtb'), run: () => { each(air, { kind: 'rtb' }); notice(t('order.rtb_sent', air.length)); } },
        { label: t('rad.stay_ground'), run: () => { each(air, { kind: 'stay_ground' }); notice(t('order.stay_ground_sent', air.length)); } },
        { label: t('rad.take_off'), run: () => { each(air, { kind: 'take_off' }); notice(t('order.take_off_sent', air.length)); } },
      ] }] : []),
      // Lot P18.2b: the configuration taken at the next rearmings (aircraft of the clicked one's type).
      ...(await rearmItems(id, air)),
      // Registry 24.29: underwater drones carried by a ship are put in the water or recovered.
      ...(uuvAboard.length || uuvOut.length ? [{ icon: '⇅', label: t('rad.uuv'), sub: [
        { label: t('rad.launch_uuv'), disabled: !uuvAboard.length, run: () => { each(uuvAboard, { kind: 'launch_uuv' }); notice(t('order.launch_uuv_sent', uuvAboard.length)); } },
        { label: t('rad.recover_uuv'), disabled: !uuvOut.length, run: () => { each(uuvOut, { kind: 'recover_uuv' }); notice(t('order.recover_uuv_sent', uuvOut.length)); } },
      ] }] : []),
      ...(boarders.length || carriers.length ? [{ icon: '▣', label: t('rad.transport'), sub: [
        { label: t('rad.embark_n', boarders.length), disabled: !boarders.length, run: () => { each(boarders, { kind: 'embark', target: id }); notice(t('order.embark_sent', boarders.length, m.name)); } },
        { label: t('rad.disembark'), disabled: !carriers.length, run: () => { each(carriers, { kind: 'disembark' }); notice(t('order.disembark_sent', carriers.length)); } },
      ] }] : []),
      { icon: '✕', label: busy.length ? t('ctx.cancel_attack', busy.length) : t('rad.cancel_attack'), disabled: !busy.length, run: () => cancelAttacks(busy) },
    ];
    return { head: ids.length > 1 ? `${m.name} · ${t('card.group', ids.length)}` : m.name, sectors };
  }
  const ids = ownSelection();
  // Lot P10.96: one selected unit with a loitering munition may send it to search around here.
  let loiter = [], mines = [], dip = null, demolish = null;
  if (ids.length === 1) {
    try {
      const u = await tauri.core.invoke('sim_unit', { id: ids[0] });
      loiter = (u && u.weapons || []).filter((w) => w.loiter && !w.out && w.ready > 0).flatMap((w) => [1, 2, 3, 5].map((km) => ({
        label: `${w.name} · ${t('loiter.radius', km)}`, run: () => loiterHere(ids[0], w, lngLat, km * 1000) })));
      // Lot M11: lay the unit's mines around here (all of them, in a zone of 0.5 to 2 km).
      mines = (u && u.weapons || []).filter((w) => w.mine && !w.out && w.ready + w.reserve > 0).flatMap((w) => [0.5, 1, 2].map((km) => ({
        label: `${w.name} · ${t('loiter.radius', km)} · ${t('mines.count', w.ready + w.reserve)}`, run: () => layMinesHere(ids[0], w, lngLat, km * 1000, w.ready + w.reserve) })));
      // Lot M12: a helicopter with a dipping sonar dips it here.
      if (u && u.dipping != null) dip = { icon: '⤓', label: t('rad.dip'), run: () => dipHere(ids[0], lngLat) };
      // Point 27.19: a ground unit blows a bridge standing here (it must be within 300 m of it).
      if (u && u.kind === 'ground') {
        const ti = await tauri.core.invoke('terrain_info', { lat: lngLat.lat, lon: lngLat.lng });
        if (ti && ti.road && ti.road.bridge && !ti.road.destroyed && ti.road.distance <= 300) demolish = { icon: '✕', label: t('rad.demolish'), run: () => {
          sendOrder({ seq: ++SIM.seq, unit: ids[0], kind: 'demolish_bridge', lat: lngLat.lat, lon: lngLat.lng })
            .then(() => notice(t('bridge.demolish_sent', 15, 300))).catch((e) => report('order', e));
        } };
      }
    } catch { /* none */ }
  }
  // Lot P20.10: selected aircraft carrying units drop them here when they pass over the point.
  let airdrop = null, setDownHere = null;
  if (ids.length) {
    try {
      const lift = (await tauri.core.invoke('sim_roster', { ids })).filter((r) => r.alive && r.passengers > 0);
      const droppers = lift.filter((r) => r.domain === 'Air').map((r) => r.id);
      const setters = lift.filter((r) => !r.fixed_wing).map((r) => r.id);
      if (setters.length) setDownHere = { icon: '⤓', label: t('rad.disembark_at_n', setters.length), run: () => {
        const seq = ++SIM.seq;
        for (const unit of setters) sendOrder({ seq, unit, kind: 'disembark_at', lat: lngLat.lat, lon: lngLat.lng }).catch((e) => report('order', e));
        notice(t('order.disembark_at_sent', setters.length));
      } };
      if (droppers.length) airdrop = { icon: '⇣', label: t('rad.airdrop_n', droppers.length), run: () => {
        const seq = ++SIM.seq;
        for (const unit of droppers) sendOrder({ seq, unit, kind: 'airdrop', lat: lngLat.lat, lon: lngLat.lng }).catch((e) => report('order', e));
        notice(t('order.airdrop_sent', droppers.length));
      } };
    } catch { /* none */ }
  }
  // Registry 26.18: a channel through the side's own minefields, in two points (start, then end
  // with its width).
  const start = SIM.channelStart;
  const channel = start
    ? { icon: '⫴', label: t('rad.channel_end'), sub: [
        ...[500, 1000, 2000].map((w) => ({ label: t('channel.width', fmtNum(w / 1000, 1)), run: () => channelHere(start, lngLat, w) })),
        { label: t('channel.cancel'), run: () => { SIM.channelStart = null; } }] }
    : { icon: '⫴', label: t('rad.channel_start'), run: () => { SIM.channelStart = lngLat; notice(t('channel.start_set')); } };
  return { head: `${dm(lngLat.lat, 'N', 'S')} · ${dm(lngLat.lng, 'E', t('dir.w_letter'))}`, sectors: [
    ...(loiter.length ? [{ icon: '◌', label: t('rad.loiter'), sub: loiter }] : []),
    ...(mines.length ? [{ icon: '⁘', label: t('rad.mines'), sub: mines }] : []),
    ...(dip ? [dip] : []),
    ...(demolish ? [demolish] : []),
    ...(airdrop ? [airdrop] : []),
    ...(setDownHere ? [setDownHere] : []),
    channel,
    { icon: '➤', label: ids.length ? t('rad.go_n', ids.length) : t('rad.go'), disabled: !ids.length, run: () => SIM.moveSelection(lngLat) },
    { icon: '⚑', label: t('rad.new_mission'), sub: ['air_patrol', 'sweep', 'strike', 'aew', 'tanker', 'ew_support', 'recon', 'sea_patrol', 'asw_patrol', 'mine_lay', 'mine_hunt', 'mine_sweep', 'ground_attack', 'ground_defend'].map((k) => ({ label: t(`mk.${k}`), run: () => missionHandOff('new_mission', { lat: lngLat.lat, lon: lngLat.lng, kind: k }) })) },
    { icon: '≈', label: t('rad.point'), run: () => pointInfo(map, lngLat) },
    { icon: '◎', label: t('rad.centre'), run: () => map.flyTo({ center: [lngLat.lng, lngLat.lat], duration: 500 }) },
  ] };
}

/** Lot P18.2b: "Rearm with…" for the selected aircraft of the same type as the clicked one: its
 *  catalog (published configurations, loadout templates) and the automatic choice. */
async function rearmItems(id, air) {
  if (!air.includes(id)) return [];
  let card = null;
  try { card = await tauri.core.invoke('sim_unit', { id }); } catch { return []; }
  const r = card && card.rearm;
  if (!r) return [];
  const same = [];
  for (const a of air) {
    if (a === id) { same.push(a); continue; }
    try { const c = await tauri.core.invoke('sim_unit', { id: a }); if (c && c.platform_key === card.platform_key) same.push(a); } catch { /* none */ }
  }
  const send = (loadout, label) => {
    const seq = ++SIM.seq;
    for (const unit of same) tauri.core.invoke('sim_unit_loadout', { seq, unit, loadout }).catch((e) => report('rearm', e));
    notice(loadout == null ? t('rearm.auto_sent', same.length) : t('rearm.sent', same.length, label));
  };
  return [{ icon: '⛁', label: t('rad.rearm'), sub: [
    { label: `${r.order == null ? '✓ ' : ''}${t('rearm.auto')}`, run: () => send(null) },
    ...r.choices.map((c) => ({ label: `${r.order === c.i ? '✓ ' : ''}${c.name}${c.template ? ` · ${t('rearm.template')}` : ''} — ${c.stores}${c.barred ? ` · ${t('rearm.barred')}` : ''}`,
      disabled: c.barred, run: () => send(c.i, c.name) })),
  ] }];
}

/** Join one of the player's active missions, or leave the mission (lot P9.4). */
async function missionItems(ids, rows) {
  let v = null;
  try { v = await tauri.core.invoke('sim_plans'); } catch { return []; }
  const each = (args) => { const seq = ++SIM.seq; for (const unit of ids) sendOrder({ seq, unit, ...args }).catch(() => {}); };
  const items = v.missions.filter((m) => m.state === 'active').map((m) => ({ label: `${m.name} · ${t(m.kind)} (${m.units.length})`, run: () => { each({ kind: 'assign', mission: m.id }); notice(t('mission.assigned', ids.length, m.name)); } }));
  if (rows.some((r) => r.mission)) items.push({ label: t('mission.leave'), run: () => each({ kind: 'leave' }) });
  if (!items.length) items.push({ label: t('mission.none_active'), disabled: true, run: () => {} });
  return items;
}

/** Lay mines in a zone (lot M11). */
function layMinesHere(unit, w, ll, radius, count) {
  sendOrder({ seq: ++SIM.seq, unit, kind: 'lay_mines', launcher: w.launcher, lat: ll.lat, lon: ll.lng, radius, salvo: count })
    .then(() => { notice(t('mines.sent', count, fmtNum(radius / 1000, 1))); setTimeout(refreshPlans, 400); }).catch((err) => report('mines', err));
}

/** Declare a channel through the side's own minefields (registry 26.18). */
function channelHere(a, b, width) {
  SIM.channelStart = null;
  tauri.core.invoke('sim_mine_channel', { seq: ++SIM.seq, lat1: a.lat, lon1: a.lng, lat2: b.lat, lon2: b.lng, width })
    .then(() => { notice(t('channel.sent', fmtNum(haversineM(a, b) / 1000, 1))); setTimeout(refreshPlans, 400); }).catch((err) => report('channel', err));
}

/** Dip a helicopter's sonar at a point (lot M12). */
function dipHere(unit, ll) {
  sendOrder({ seq: ++SIM.seq, unit, kind: 'dip', lat: ll.lat, lon: ll.lng })
    .then(() => notice(t('dip.sent'))).catch((err) => report('dip', err));
}

/** Send a loitering munition to search a zone (lot P10.96): refused beyond its reach. */
function loiterHere(unit, w, ll, radius) {
  const u = SIM.frame && SIM.frame.units.find((x) => x.id === unit);
  const reach = Math.max(...w.range_km) * 1000;
  if (u && reach > 0 && haversineM({ lat: u.lat, lng: u.lon }, ll) > reach) { notice(t('loiter.too_far', fmtNum(reach / 1000, 0))); return; }
  sendOrder({ seq: ++SIM.seq, unit, kind: 'loiter', launcher: w.launcher, lat: ll.lat, lon: ll.lng, radius, salvo: 1 })
    .then(() => { notice(t('loiter.sent', w.name, fmtNum(radius / 1000, 1))); setTimeout(refreshPlans, 400); }).catch((err) => report('loiter', err));
}

// ---- Missions from the map (lot P22) -------------------------------------------------------------
/** Mission kinds offered to a new mission, by domain of the selected units. */
const NEW_MISSION_KINDS = {
  Air: ['air_patrol', 'sweep', 'strike', 'sead', 'escort', 'aew', 'tanker', 'ew_support', 'recon'],
  Surface: ['sea_patrol', 'asw_patrol', 'mine_lay', 'mine_hunt', 'mine_sweep', 'convoy', 'recon'],
  Subsurface: ['sea_patrol', 'asw_patrol', 'mine_lay', 'mine_hunt', 'mine_sweep', 'convoy', 'recon'],
  Ground: ['ground_attack', 'ground_defend', 'ground_delay', 'screen', 'support', 'resupply'],
};

const wrapLon = (lon) => ((lon + 540) % 360) - 180;

/** Ask the Missions window to act (cross-window contract of lot P22), then open it. */
function missionHandOff(action, { id = null, lat = null, lon = null, kind = null } = {}) {
  try {
    localStorage.setItem('storm.mw.pending', JSON.stringify({ action, id, lat, lon: lon == null ? null : wrapLon(lon), kind, t: Date.now() }));
  } catch { /* storage unavailable */ }
  openPanel('missions');
}

function newMissionItems(rows, ll) {
  const kinds = new Set(rows.filter((r) => r.alive).flatMap((r) => NEW_MISSION_KINDS[r.domain] || []));
  return [...kinds].map((k) => ({ label: t(`mk.${k}`), run: () => missionHandOff('new_mission', { lat: ll.lat, lon: ll.lng, kind: k }) }));
}

/** The player's mission drawn under a point: inside its zone, or on the line of a screen, a
 *  support axis or a convoy route. The smallest one wins; a line wins over any zone. */
function missionAt(map, e) {
  const lng = e.lngLat.lng;
  // Longitudes are brought next to the clicked one (world copies, antimeridian).
  const near = (lon) => lng + wrapLon(lon - lng);
  const onLine = (pts) => pts.slice(1).some((q, i) => {
    const a = map.project([near(pts[i][1]), pts[i][0]]), b = map.project([near(q[1]), q[0]]);
    const dx = b.x - a.x, dy = b.y - a.y, l2 = dx * dx + dy * dy || 1;
    const u = Math.max(0, Math.min(1, ((e.point.x - a.x) * dx + (e.point.y - a.y) * dy) / l2));
    return Math.hypot(a.x + u * dx - e.point.x, a.y + u * dy - e.point.y) <= 6;
  });
  const inPoly = (poly) => {
    let inside = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
      const [ya, xa] = poly[i], [yb, xb] = poly[j], x1 = near(xa), x2 = near(xb);
      if ((ya > e.lngLat.lat) !== (yb > e.lngLat.lat) && lng < x1 + ((e.lngLat.lat - ya) / (yb - ya)) * (x2 - x1)) inside = !inside;
    }
    return inside;
  };
  let best = null, size = Infinity;
  for (const m of (PLANS.last && PLANS.last.missions) || []) {
    if (m.state !== 'active' && m.state !== 'waiting') continue;
    // As drawn by drawPlans: an active screen or support axis has a line, not a zone.
    const line = m.state === 'active' && (m.screen ? m.screen.line : m.ew && m.ew.axis ? m.ew.track : null);
    let s = Infinity;
    if ((line && onLine(line)) || (m.route && m.route.length >= 2 && onLine(m.route))) s = 0;
    else if (!line && m.radius_km > 0 && (m.poly && m.poly.length > 2 ? inPoly(m.poly) : haversineM({ lat: m.lat, lng: m.lon }, e.lngLat) <= m.radius_km * 1000)) s = m.radius_km;
    if (s < size) { best = m; size = s; }
  }
  return best;
}

/** Right click on the zone of one of the player's missions. */
function zoneMenu(point, m) {
  const alive = new Set((SIM.frame ? SIM.frame.units : []).filter((u) => u.alive).map((u) => u.id));
  const ids = ownSelection().filter((id) => !SIM.frame || alive.has(id));
  const air = ['air_patrol', 'sweep', 'strike', 'sead', 'escort', 'aew', 'tanker', 'ew_support'].includes(m.kind.slice(3));
  showMenu(point, [
    { head: m.name },
    { label: t('mz.edit'), run: () => missionHandOff('edit', { id: m.id, lat: m.lat, lon: m.lon }) },
    { label: t(air ? 'mz.add_air' : 'mz.add_units', ids.length), disabled: !ids.length, run: () => {
      const seq = ++SIM.seq;
      for (const unit of ids) sendOrder({ seq, unit, kind: 'assign', mission: m.id }).catch((e) => notice(String(e)));
      notice(t('mission.assigned', ids.length, m.name));
      setTimeout(refreshPlans, 400);
    } },
    ...(m.kind === 'mk.strike' || m.kind === 'mk.sead' ? [{ label: t('mz.reattack'), run: () => missionHandOff('reattack', { id: m.id, lat: m.lat, lon: m.lon }) }] : []),
    { label: t('mz.abort'), cls: 'danger', run: () => {
      if (!window.confirm(t('mission.cancel_confirm', m.name))) return;
      tauri.core.invoke('sim_mission_cancel', { seq: 0, id: m.id }).then(() => setTimeout(refreshPlans, 400)).catch((e) => report('cancel', e));
    } },
  ]);
}

/** Right click on a contact or on one of the player's units: the orders as a list; on the zone
 *  of one of the player's missions: the mission's menu. Returns false when there is none under
 *  the cursor (the point information is shown instead). */
function contextMenu(map, e) {
  closeContext();
  const hit = hitAt(map, e.point);
  if (!hit.contact && hit.unit == null) {
    const m = missionAt(map, e);
    if (!m) return false;
    if (POINT.pop) POINT.pop.remove();
    zoneMenu(e.point, m);
    return true;
  }
  orderModel(map, e.point, e.lngLat, hit).then((mdl) => showMenu(e.point, listItems(mdl, e.point))).catch((err) => report('menu', err));
  return true;
}

/** The model as list items: a sector with a sub-list opens it in its place. */
function listItems(mdl, point) {
  const items = [{ head: mdl.head }];
  for (const sct of mdl.sectors) {
    if (sct.sub) items.push({ label: sct.label, more: true, disabled: sct.disabled || !sct.sub.length, run: () => showMenu(point, [{ head: sct.label }, ...sct.sub]) });
    else items.push({ label: sct.label, disabled: sct.disabled, run: sct.run });
  }
  return items;
}

/** End the attack orders of these units; they keep their route. */
function cancelAttacks(ids) {
  const seq = ++SIM.seq;
  for (const unit of ids) sendOrder({ seq, unit, kind: 'cancel_attack' }).catch((err) => report('cancel', err));
  notice(t('ctx.attack_cancelled', ids.length));
}

function showMenu(point, items) {
  closeContext();
  const el = CTX.el = document.createElement('div');
  el.className = 'ctxmenu';
  for (const it of items) {
    if (it.head) { const h = document.createElement('div'); h.className = 'ctx-head'; h.textContent = it.head; el.appendChild(h); continue; }
    const b = document.createElement('button');
    b.className = it.cls ? `ctx-item ${it.cls}` : 'ctx-item';
    b.disabled = !!it.disabled;
    b.textContent = it.label + (it.more && !/…$/.test(it.label) ? ' …' : '');
    b.onclick = (ev) => { ev.stopPropagation(); closeContext(); it.run(); };
    el.appendChild(b);
  }
  const box = document.getElementById('map').getBoundingClientRect();
  el.style.left = `${box.left + point.x + 2}px`;
  el.style.top = `${box.top + point.y + 2}px`;
  document.body.appendChild(el);
  // Kept inside the window.
  const r = el.getBoundingClientRect();
  if (r.right > window.innerWidth) el.style.left = `${Math.max(0, window.innerWidth - r.width - 4)}px`;
  if (r.bottom > window.innerHeight) el.style.top = `${Math.max(0, window.innerHeight - r.height - 4)}px`;
}
window.addEventListener('pointerdown', (e) => { if (CTX.el && !CTX.el.contains(e.target)) closeContext(); }, true);
window.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeContext(); });

/** Attack order: each unit engages with what reaches the contact (rounds shared, not doubled),
 *  and closes in when nothing reaches it yet. A formation selected gets one order. */
async function attack(c, ids) {
  const seq = ++SIM.seq;
  SIM.sent.set(seq, performance.now());
  // Only the units with something that reaches the contact take the order; the others are named.
  const alive = new Set((SIM.frame ? SIM.frame.units : []).filter((u) => u.alive).map((u) => u.id));
  try {
    const r = await tauri.core.invoke('sim_attack', { seq, ids: ids.filter((id) => !SIM.frame || alive.has(id)), contact: c.contact });
    if (!r.accepted.length) notice(t('ctx.attack_none_reach', c.contact));
    else if (r.refused.length) notice(t('ctx.attack_some', r.accepted.length, c.contact, r.refused.length));
    else notice(t('ctx.attack_sent', r.accepted.length, c.contact));
  } catch (err) { report('attack', err); }
}

/** Attack with a chosen weapon and salvo (one unit): its weapons that reach the contact's domain. */
async function attackWithItems(c, id) {
  let u;
  try { u = await tauri.core.invoke('sim_unit', { id }); } catch (err) { report('unit', err); return []; }
  const d = DOMAIN_INDEX[c.domain];
  const ws = (u && u.weapons || []).filter((w) => !w.out && w.ready + w.reserve > 0 && (d == null || w.range_km[d] > 0));
  const items = [];
  if (!ws.length) items.push({ label: t('ctx.no_weapon'), disabled: true, run: () => {} });
  // Point 3.19 (Test 1 Naval): a weapon under its minimum range or beyond its reach is shown
  // greyed, with the reason, instead of firing rounds that cannot find their target.
  const dist = u && c.lat != null ? haversineM({ lat: u.lat, lng: u.lon }, { lat: c.lat, lng: c.lon }) / 1000 : null;
  for (const w of ws) {
    const reach = d == null ? '' : ` · ${fmtNum(w.range_km[d], 0)} km`;
    const min = d == null || !w.min_km ? 0 : w.min_km[d];
    if (dist != null && d != null && (dist < min || dist > w.range_km[d])) {
      items.push({ label: `${w.name}${reach} · ${dist < min ? t('ctx.under_min', fmtNum(min, 1)) : t('ctx.beyond', fmtNum(dist, 1))}`, disabled: true, run: () => {} });
      continue;
    }
    for (const n of [1, 2, 4].filter((k) => k <= Math.max(1, w.ready))) {
      items.push({ label: `${w.name}${reach} · ${t('ctx.salvo', n)}`, run: () => {
        sendOrder({ seq: ++SIM.seq, unit: id, kind: 'fire', launcher: w.launcher, contact: c.contact, salvo: n })
          .then(() => notice(t('ctx.fire_sent', n, w.name))).catch((err) => report('fire', err));
      } });
    }
  }
  return items;
}

// ---- Damage on the map (lot P9.6 bis) ------------------------------------------------------------
// A bar under each of the player's damaged units (green, yellow, orange, red by what is left),
// marks for the capabilities lost (radar, weapons, mobility, fire), wrecks crossed out and fading
// for two minutes, the battle damage assessment under the contacts the player's fire struck.
const DAMAGE = { status: null, timer: null };
const BDA_MEM = new Map();   // contact → last place seen, level, tick of the hit, tick the contact was lost
const HEALTH_C = ['#c9483f', '#d98a3a', '#d6b84a', '#5fa36a'];
const healthColour = (left) => HEALTH_C[left >= 0.75 ? 3 : left >= 0.5 ? 2 : left >= 0.25 ? 1 : 0];

function canvasImage(w, h, draw) {
  const r = 2, c = document.createElement('canvas');
  c.width = w * r; c.height = h * r;
  const g = c.getContext('2d');
  g.scale(r, r);
  draw(g);
  return { data: g.getImageData(0, 0, c.width, c.height), ratio: r };
}
function addImageOnce(map, id, w, h, draw) {
  if (map.hasImage(id)) return;
  const i = canvasImage(w, h, draw);
  map.addImage(id, i.data, { pixelRatio: i.ratio });
}
/** Health bar: `tenths` of the bar left (0–10). */
function barImage(map, tenths) {
  const id = `hb${tenths}`;
  addImageOnce(map, id, 26, 6, (g) => {
    g.fillStyle = 'rgba(10,12,14,0.85)'; g.fillRect(0, 0, 26, 6);
    g.fillStyle = healthColour(tenths / 10); g.fillRect(1, 1, 24 * tenths / 10, 4);
  });
  return id;
}
/** Marks of the capabilities lost, side by side: bits 1 radar, 2 weapons, 4 mobility, 8 fire,
 *  16 out of action (lot P10.92: a grey no-entry sign, the unit lost its function). */
function flagsImage(map, bits) {
  const id = `df${bits}`;
  const marks = [16, 1, 2, 4, 8].filter((b) => bits & b);
  addImageOnce(map, id, 12 * marks.length, 12, (g) => {
    marks.forEach((b, i) => {
      const x = 12 * i + 6, y = 6;
      g.save();
      g.fillStyle = 'rgba(10,12,14,0.85)'; g.beginPath(); g.arc(x, y, 5.6, 0, 2 * Math.PI); g.fill();
      g.strokeStyle = '#e8b04a'; g.fillStyle = '#e8b04a'; g.lineWidth = 1.3;
      if (b === 1) { g.beginPath(); g.arc(x - 1, y + 1, 3.2, -Math.PI * 0.85, -Math.PI * 0.15); g.stroke(); g.beginPath(); g.moveTo(x - 1, y + 1); g.lineTo(x + 2.5, y - 2.5); g.stroke(); }
      if (b === 2) { g.beginPath(); g.arc(x, y, 3, 0, 2 * Math.PI); g.stroke(); g.beginPath(); g.moveTo(x, y - 4.2); g.lineTo(x, y + 4.2); g.moveTo(x - 4.2, y); g.lineTo(x + 4.2, y); g.stroke(); }
      if (b === 4) { g.beginPath(); g.arc(x, y, 3.2, 0, 2 * Math.PI); g.stroke(); g.beginPath(); g.arc(x, y, 1, 0, 2 * Math.PI); g.fill(); }
      if (b === 16) { g.fillStyle = '#8f969c'; g.beginPath(); g.arc(x, y, 5, 0, 2 * Math.PI); g.fill(); g.fillStyle = 'rgba(10,12,14,0.9)'; g.fillRect(x - 3.2, y - 1, 6.4, 2); }
      if (b === 8) { g.fillStyle = '#e4683a'; g.beginPath(); g.moveTo(x, y - 4.5); g.quadraticCurveTo(x + 4, y, x + 2.2, y + 3.5); g.lineTo(x - 2.2, y + 3.5); g.quadraticCurveTo(x - 4, y, x, y - 4.5); g.fill(); }
      // Out of action: a slash over the mark (not over the fire).
      if (b !== 8 && b !== 16) { g.strokeStyle = '#c9483f'; g.lineWidth = 1.4; g.beginPath(); g.moveTo(x - 4, y + 4); g.lineTo(x + 4, y - 4); g.stroke(); }
      g.restore();
    });
  });
  return id;
}
function wreckImage(map, own) {
  const id = own ? 'wreck_own' : 'wreck_foe';
  addImageOnce(map, id, 20, 20, (g) => {
    g.lineCap = 'round';
    g.strokeStyle = 'rgba(10,12,14,0.9)'; g.lineWidth = 5; g.beginPath(); g.moveTo(4, 4); g.lineTo(16, 16); g.moveTo(16, 4); g.lineTo(4, 16); g.stroke();
    g.strokeStyle = own ? (SIDE_C()[0] || '#86a6bf') : (SIDE_C()[1] || '#c9483f'); g.lineWidth = 2.4;
    g.beginPath(); g.moveTo(4, 4); g.lineTo(16, 16); g.moveTo(16, 4); g.lineTo(4, 16); g.stroke();
  });
  return id;
}

/** Impact flashes (step 3): a unit newly hurt flashes red, a contact newly struck amber; a unit
 *  passing half its damage is a "severe damage" automatic stop. */
const FLASH = { list: [], on: (() => { try { return localStorage.getItem('storm.flashes') !== '0'; } catch { return true; } })() };
function noteDamage(prev, v) {
  if (!prev || !SIM.frame) return;
  const now = performance.now();
  const before = new Map(prev.hurt.map((h) => [h.id, h.dmg]));
  const pos = new Map(SIM.frame.units.map((u) => [u.id, u]));
  for (const h of v.hurt) {
    const was = before.get(h.id) || 0;
    if (h.dmg > was + 0.001) {
      const u = pos.get(h.id);
      if (u && FLASH.on) FLASH.list.push({ lon: u.lon, lat: u.lat, at: now, foe: false });
      if (was < 0.5 && h.dmg >= 0.5 && u) { const m = SIM.meta.get(h.id); SOUND.play(m && m.domain === 'Surface' ? 'mer/navire-touche' : 'terre/degats-graves'); stopNow({ k: 'severe', text: t('stop.severe', m ? m.name : h.id), at: [u.lon, u.lat] }); }
    }
  }
  const was = new Map(prev.bda.map((b) => [b.contact, b.level]));
  const rank = { hit: 1, damaged: 2, destroyed: 3 };
  const cpos = new Map(SIM.frame.contacts.map((c) => [c.contact, c]));
  for (const b of v.bda) {
    if ((rank[b.level] || 0) > (rank[was.get(b.contact)] || 0)) { const c = cpos.get(b.contact); if (c && FLASH.on) FLASH.list.push({ lon: c.lon, lat: c.lat, at: now, foe: true }); }
  }
}

function refreshDamage() {
  clearTimeout(DAMAGE.timer);
  if (!tauri) return;
  tauri.core.invoke('sim_status').then((v) => { noteDamage(DAMAGE.status, v); DAMAGE.status = v; }).catch(() => {})
    .finally(() => { DAMAGE.timer = setTimeout(refreshDamage, 1000); });
}

function drawDamage(map, f) {
  const v = DAMAGE.status;
  if (!v || !map.getStyle()) return;
  const fc = (a) => ({ type: 'FeatureCollection', features: a });
  const pos = new Map(f.units.map((u) => [u.id, u]));
  const hurt = [], marks = [], wrecks = [], bda = [];
  for (const h of v.hurt) {
    const u = pos.get(h.id);
    if (!u || !u.alive) continue;
    const at = { type: 'Point', coordinates: [u.lon, u.lat] };
    hurt.push({ type: 'Feature', properties: { i: barImage(map, Math.max(0, Math.min(10, Math.round(10 * (1 - h.dmg))))) }, geometry: at });
    const bits = (h.radar ? 1 : 0) | (h.weapons ? 2 : 0) | (h.mobility ? 4 : 0) | (h.fire ? 8 : 0) | (h.out ? 16 : 0);
    if (bits) marks.push({ type: 'Feature', properties: { i: flagsImage(map, bits) }, geometry: at });
  }
  for (const w of v.wrecks) {
    const age = (f.tick - w.tick) / 12000;
    if (age < 0 || age > 1) continue;
    wrecks.push({ type: 'Feature', properties: { i: wreckImage(map, w.own), op: Math.max(0.15, 1 - age) }, geometry: { type: 'Point', coordinates: [w.lon, w.lat] } });
  }
  const cpos = new Map(f.contacts.map((c) => [c.contact, c]));
  // Lot 3.16 (03/12/2026): an assessment whose contact is no longer drawn as a point (lost, bearing
  // only, or older than 10 min) stays where it was last seen, grey, with a lost-contact mark and the
  // time of the hit, and fades out over 5 minutes, like the wrecks.
  const hz = (h) => fmtClock(h).split(' ')[0];
  for (const b of v.bda) {
    const c = cpos.get(b.contact);
    const mem = BDA_MEM.get(b.contact);
    if (!mem || mem.level !== b.level) BDA_MEM.set(b.contact, { level: b.level, hit: f.tick, lon: c ? c.lon : mem && mem.lon, lat: c ? c.lat : mem && mem.lat, lost: null });
    const m = BDA_MEM.get(b.contact);
    const shown = c && !c.passive && c.age <= 600;
    if (shown) {
      m.lon = c.lon; m.lat = c.lat; m.lost = null;
      bda.push({ type: 'Feature', properties: { t: t(`bda.${b.level}`), l: b.level, op: 1 }, geometry: { type: 'Point', coordinates: [c.lon, c.lat] } });
      continue;
    }
    if (m.lon == null) continue;
    if (m.lost == null) m.lost = f.tick;
    const age = (f.tick - m.lost) / 30000;
    if (age > 1) continue;
    bda.push({ type: 'Feature', properties: { t: `⊘ ${t(`bda.${b.level}`)} · ${hz(m.hit)}`, l: 'lost', op: Math.max(0.2, 1 - age) }, geometry: { type: 'Point', coordinates: [m.lon, m.lat] } });
  }
  try {
    if (!map.getSource('dmg_bars')) {
      for (const id of ['dmg_bars', 'dmg_marks', 'wrecks', 'bda', 'flashes']) map.addSource(id, { type: 'geojson', data: fc([]) });
      map.addLayer({ id: 'flashes', type: 'circle', source: 'flashes', paint: { 'circle-radius': ['get', 'r'], 'circle-color': 'rgba(0,0,0,0)',
        'circle-stroke-color': ['get', 'c'], 'circle-stroke-width': 3, 'circle-stroke-opacity': ['get', 'o'] } });
      const sym = (z) => ['interpolate', ['linear'], ['zoom'], 4, z * 0.7, 8, z];
      map.addLayer({ id: 'wrecks', type: 'symbol', source: 'wrecks', layout: { 'icon-image': ['get', 'i'], 'icon-allow-overlap': true, 'icon-ignore-placement': true, 'icon-size': sym(1) },
        paint: { 'icon-opacity': ['get', 'op'] } });
      map.addLayer({ id: 'dmg_bars', type: 'symbol', source: 'dmg_bars', layout: { 'icon-image': ['get', 'i'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
        'icon-offset': [0, 15], 'icon-size': sym(1) } });
      map.addLayer({ id: 'dmg_marks', type: 'symbol', source: 'dmg_marks', layout: { 'icon-image': ['get', 'i'], 'icon-allow-overlap': true, 'icon-ignore-placement': true,
        'icon-anchor': 'left', 'icon-offset': [14, -10], 'icon-size': sym(1) } });
      map.addLayer({ id: 'bda', type: 'symbol', source: 'bda', layout: { 'text-field': ['get', 't'], 'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.6], 'text-anchor': 'top',
        'text-allow-overlap': true }, paint: { 'text-color': ['match', ['get', 'l'], 'destroyed', '#e06b5f', 'damaged', '#e8a24a', 'lost', '#9aa0a6', '#d6c46a'], 'text-halo-color': 'rgba(0,0,0,0.8)', 'text-halo-width': 1.2,
        'text-opacity': ['coalesce', ['get', 'op'], 1] } });
    }
    // Only what changed goes to the map (a new GeoJSON is re-tiled by the map worker).
    const put = (id, a) => { const k = JSON.stringify(a); if (DAMAGE[id] === k) return; DAMAGE[id] = k; map.getSource(id).setData(fc(a)); };
    put('dmg_bars', hurt); put('dmg_marks', marks); put('wrecks', wrecks); put('bda', bda);
    // Flashes last 1.5 s, growing and fading.
    const nowf = performance.now();
    FLASH.list = FLASH.list.filter((x) => nowf - x.at < 1500);
    const fl = FLASH.list.map((x) => { const k = (nowf - x.at) / 1500; return { type: 'Feature', properties: { r: 6 + 22 * k, o: 0.9 * (1 - k), c: x.foe ? '#e8a24a' : '#e0503f' }, geometry: { type: 'Point', coordinates: [x.lon, x.lat] } }; });
    if (fl.length || DAMAGE.flashes) { map.getSource('flashes').setData(fc(fl)); DAMAGE.flashes = fl.length > 0; }
  } catch { /* style being replaced: drawn again on the next frame */ }
}

// ---- Command palette (lot P9.7): Ctrl+K, type a few letters, Enter ---------------------------------
const PALETTE = { el: null, recent: (() => { try { return JSON.parse(localStorage.getItem('storm.palette') || '[]'); } catch { return []; } })() };
const fold = (x) => String(x).normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();

/** Everything the palette can do now: menu choices, orders to the selection, units, formations,
 *  contacts, the player's missions. Each entry: { key, label, hint, group, run }. */
async function paletteEntries() {
  const map = SIM.map, out = [];
  for (const a of MENUBAR.actions()) out.push({ key: `m:${a.id}`, label: a.label, hint: a.path + (a.key ? ` · ${a.key}` : ''), group: t('pal.menu'), run: () => doMenu(a.id) });
  const ids = ownSelection();
  if (ids.length) {
    const each = (args) => { const seq = ++SIM.seq; for (const unit of ids) sendOrder({ seq, unit, ...args }).catch(() => {}); };
    const g = t('pal.orders', ids.length);
    for (const [k, b] of [['free', 'btn.roe_free'], ['tight', 'btn.roe_tight'], ['hold', 'btn.roe_hold']]) out.push({ key: `o:roe:${k}`, label: `${t('card.roe')} : ${t(b)}`, group: g, run: () => each({ kind: 'roe', level: k }) });
    out.push({ key: 'o:stop', label: t('rad.stop'), group: g, run: () => each({ kind: 'stop' }) });
    out.push({ key: 'o:cancel', label: t('rad.cancel_attack'), group: g, run: () => each({ kind: 'cancel_attack' }) });
    for (const [k, l] of [[0.5, '½'], [1, t('btn.max')]]) out.push({ key: `o:spd:${k}`, label: `${t('card.ordered_speed')} ${l}`, group: g, run: () => each({ kind: 'speed_share', speed: k }) });
    out.push({ key: 'o:centre', label: t('pal.centre_selection'), group: g, run: () => centreOn(map, ids) });
  }
  for (const m of SIM.meta.values()) {
    if (m.side !== 0) continue;
    out.push({ key: `u:${m.id}`, label: m.name, hint: m.platform !== m.name ? m.platform : '', group: t('pal.units'), run: () => { select(map, m.id); centreOn(map, [m.id]); } });
  }
  for (const [fid, fm] of SIM.formations) {
    if (fm.side !== 0) continue;
    out.push({ key: `f:${fid}`, label: fm.name, hint: t('card.vehicles_n', fm.units.length), group: t('pal.formations'), run: () => { selectFormation(map, fid); centreOn(map, fm.units); } });
  }
  for (const c of (SIM.frame ? SIM.frame.contacts : [])) {
    const pm = c.platform != null && SIM.info && SIM.info.platforms[c.platform];
    out.push({ key: `c:${c.contact}`, label: `C${c.contact}${pm ? ` · ${pm.name}` : ''}`, hint: CLASS_KEYS[c.cls] ? t(CLASS_KEYS[c.cls]) : '', group: t('pal.contacts'), run: () => map.flyTo({ center: [c.lon, c.lat], zoom: Math.max(map.getZoom(), 8), duration: 500 }) });
  }
  try {
    const v = await tauri.core.invoke('sim_plans');
    for (const m of v.missions.filter((x) => x.state === 'active' || x.state === 'waiting')) out.push({ key: `mi:${m.id}`, label: m.name, hint: t(m.kind), group: t('pal.missions'), run: () => map.flyTo({ center: [m.lon, m.lat], duration: 500 }) });
  } catch { /* no engine */ }
  return out;
}

async function openPalette() {
  if (PALETTE.el) { PALETTE.el.querySelector('input').focus(); return; }
  closeContext(); closeRadial();
  const entries = await paletteEntries();
  const el = PALETTE.el = document.createElement('div');
  el.className = 'palette';
  el.innerHTML = `<div class="pal-box" role="dialog" aria-label="${t('menu.help.palette')}"><input type="text" spellcheck="false" placeholder="${t('pal.placeholder')}" /><div class="pal-list" role="listbox"></div><div class="pal-foot">${t('pal.foot')}</div></div>`;
  document.body.appendChild(el);
  const input = el.querySelector('input'), list = el.querySelector('.pal-list');
  let shown = [], cur = 0;
  const close = () => { el.remove(); PALETTE.el = null; };
  const choose = (e) => {
    if (!e) return;
    close();
    PALETTE.recent = [e.key, ...PALETTE.recent.filter((k) => k !== e.key)].slice(0, 12);
    try { localStorage.setItem('storm.palette', JSON.stringify(PALETTE.recent)); } catch { /* storage unavailable */ }
    e.run();
  };
  const draw = () => {
    const q = fold(input.value.trim()), words = q.split(/\s+/).filter(Boolean);
    if (!words.length) {
      // Empty: the last commands used, then the menu.
      const recent = PALETTE.recent.map((k) => entries.find((e) => e.key === k)).filter(Boolean).map((e) => ({ ...e, group: t('pal.recent') }));
      shown = [...recent, ...entries.filter((e) => e.key.startsWith('m:') && !PALETTE.recent.includes(e.key))].slice(0, 60);
    } else {
      const score = (e) => { const l = fold(e.label), h = fold(`${e.hint || ''} ${e.group}`); if (!words.every((w) => l.includes(w) || h.includes(w))) return -1; return (l.startsWith(words[0]) ? 2 : 0) + (words.every((w) => l.includes(w)) ? 1 : 0); };
      shown = entries.map((e) => [score(e), e]).filter(([sc]) => sc >= 0).sort((a, b) => b[0] - a[0]).map(([, e]) => e).slice(0, 60);
    }
    cur = Math.min(cur, Math.max(0, shown.length - 1));
    let last = null;
    list.innerHTML = shown.length ? shown.map((e, i) => {
      const head = e.group !== last ? `<div class="pal-group">${esc(e.group)}</div>` : '';
      last = e.group;
      return `${head}<div class="pal-item${i === cur ? ' on' : ''}" role="option" data-i="${i}"><span>${esc(e.label)}</span><small>${esc(e.hint || '')}</small></div>`;
    }).join('') : `<div class="pal-empty">${t('pal.none')}</div>`;
    const on = list.querySelector('.pal-item.on');
    if (on) on.scrollIntoView({ block: 'nearest' });
  };
  input.addEventListener('input', () => { cur = 0; draw(); });
  input.addEventListener('keydown', (k) => {
    if (k.key === 'ArrowDown') { cur = Math.min(shown.length - 1, cur + 1); draw(); k.preventDefault(); }
    else if (k.key === 'ArrowUp') { cur = Math.max(0, cur - 1); draw(); k.preventDefault(); }
    else if (k.key === 'Enter') { choose(shown[cur]); k.preventDefault(); }
    else if (k.key === 'Escape') { close(); k.preventDefault(); }
    k.stopPropagation();
  });
  list.addEventListener('mousedown', (m) => { const it = m.target.closest('.pal-item'); if (it) { m.preventDefault(); choose(shown[Number(it.dataset.i)]); } });
  el.addEventListener('mousedown', (m) => { if (m.target === el) close(); });
  draw();
  input.focus();
}
const esc = escapeHtml;   // i18n.js (lot D1)

// ---- Automatic stops (lot P9.7, F-03): the time stops by itself on chosen events ----------------
const STOP_KINDS = ['contact', 'inbound', 'loss', 'severe', 'mission', 'mission_started', 'fuel', 'satellite', 'ballistic', 'escalation', 'intrusion', 'gauge', 'geo_event', 'roe'];
// Lot P11.3: the stop on an enemy satellite pass is off by default (decision of P, 27/11/2026).
const readStopKinds = () => { const d = { contact: true, inbound: true, loss: true, severe: true, mission: true, mission_started: true, fuel: true, satellite: false, ballistic: true, escalation: true, intrusion: true, gauge: true, geo_event: true, roe: true }; try { const v = JSON.parse(localStorage.getItem('storm.stops') || 'null'); if (v) return { ...d, ...v }; } catch { /* default */ } return d; };
const STOPS = {
  on: readStopKinds(),
  // Master switch (Options and Time menu, P 26/11/2026): off, no event stops the time; the events
  // are still followed, so switching it back on does not stop on what happened meanwhile.
  all: (() => { try { return localStorage.getItem('storm.autostop') !== '0'; } catch { return true; } })(),
  contacts: null, alive: null, inbound: new Set(), missions: null, fuel: null, lastCheck: 0, goto: null, sats: null, satCheck: 0, warned: null, warnCheck: 0, netCheck: 0, roeCheck: 0, roeSeen: new Map(),
};

/** Called on every frame: compares with the previous one and stops the time on a chosen event. */
function checkStops(f) {
  const hit = [];
  // New hostile contact.
  const cs = new Set(f.contacts.map((c) => c.contact));
  if (STOPS.contacts) for (const c of f.contacts) if (!STOPS.contacts.has(c.contact)) { hit.push({ k: 'contact', text: t('stop.contact', c.contact), at: [c.lon, c.lat] }); break; }
  STOPS.contacts = cs;
  // One of the player's units lost.
  const own = f.units.filter((u) => u.side === 0);
  const alive = new Set(own.filter((u) => u.alive).map((u) => u.id));
  if (STOPS.alive) for (const u of own) if (!u.alive && STOPS.alive.has(u.id)) { const m = SIM.meta.get(u.id); hit.push({ k: 'loss', text: t('stop.loss', m ? m.name : u.id), at: [u.lon, u.lat] }); break; }
  STOPS.alive = alive;
  // Enemy munition within 30 km of one of the player's units (each munition once).
  for (const m of f.munitions || []) {
    if (m.side === 0 || STOPS.inbound.has(m.id)) continue;
    const near = own.find((u) => u.alive && Math.abs(u.lat - m.lat) < 0.3 && haversineM({ lat: u.lat, lng: u.lon }, { lat: m.lat, lng: m.lon }) < 30000);
    if (near) { STOPS.inbound.add(m.id); const nm = SIM.meta.get(near.id); hit.push({ k: 'inbound', text: t('stop.inbound', nm ? nm.name : near.id), at: [m.lon, m.lat] }); }
  }
  if (STOPS.inbound.size > 2000) STOPS.inbound.clear();
  // Missions ended and fuel at threshold: polled every 2 s (engine questions).
  const now = performance.now();
  // Missions from the map's own poll; fuel only when that stop is on, every 3 s.
  if (PLANS.last && PLANS.last !== STOPS.plansSeen) {
    const v = PLANS.last;
    STOPS.plansSeen = v;
    const st = new Map(v.missions.map((m) => [m.id, m]));
    if (STOPS.missions && !f.paused) for (const [id, m] of st) {
      const was = STOPS.missions.get(id), at = m.radius_km > 0 ? [m.lon, m.lat] : null;
      if (was === 'active' && (m.state === 'done' || m.state === 'failed')) { SOUND.play(m.state === 'done' ? 'missions/mission-accomplie' : 'missions/mission-echouee'); stopNow({ k: 'mission', text: t(m.state === 'done' ? 'stop.mission_done' : 'stop.mission_failed', m.name), at }); }
      // Point 7.4: a chained mission whose trigger fired.
      else if (was === 'waiting' && m.state === 'active') stopNow({ k: 'mission_started', text: t('stop.mission_started', m.name), at });
    }
    STOPS.missions = new Map([...st].map(([id, m]) => [id, m.state]));
  }
  if (now - STOPS.lastCheck > 3000 && !f.paused && tauri && (STOPS.on.fuel || SOUND.heard('air/carburant'))) {
    STOPS.lastCheck = now;
    tauri.core.invoke('sim_roster', {}).then((rows) => {
      const low = new Set(rows.filter((r) => r.fuel_low).map((r) => r.id));
      if (STOPS.fuel) for (const r of rows) if (low.has(r.id) && !STOPS.fuel.has(r.id)) { SOUND.play('air/carburant'); stopNow({ k: 'fuel', text: t(r.electric ? 'stop.battery' : 'stop.fuel', r.name), at: [r.lon, r.lat] }); break; }
      STOPS.fuel = low;
    }).catch(() => {});
  }
  // Point 3.21 (Test 1 Naval, 02/12/2026): one of the player's units attacked that its rules of
  // engagement keep from answering. Told once a minute per unit: a stop when that stop is on,
  // otherwise a notice.
  if (now - STOPS.roeCheck > 3000 && !f.paused && tauri) {
    STOPS.roeCheck = now;
    tauri.core.invoke('sim_roe_blocked', {}).then((rows) => {
      const t0 = performance.now();
      for (const r of rows) {
        const last = STOPS.roeSeen.get(r.unit);
        if (last && t0 - last < 60000) continue;
        STOPS.roeSeen.set(r.unit, t0);
        const m = SIM.meta.get(r.unit);
        const h = { k: 'roe', text: t('stop.roe', r.name || (m ? m.name : String(r.unit)), t(r.level)), at: [r.lon, r.lat] };
        SOUND.play('terre/riposte-impossible');
        if (!stopNow(h)) notice(h.text, null);
        break;
      }
    }).catch(() => {});
  }
  // Point 27.59: a unit of the player cut off from the network, an order held for it (banner;
  // the journal keeps the line).
  if (now - STOPS.netCheck > 3000 && !f.paused && tauri) {
    STOPS.netCheck = now;
    tauri.core.invoke('sim_net_watch', {}).then((xs) => { if (xs.length) notice(xs[xs.length - 1]); }).catch(() => {});
  }
  // Lot P11.7: an enemy ballistic missile launch seen by the side's early-warning satellites.
  if (now - STOPS.warnCheck > 2000 && !f.paused && tauri && STOPS.on.ballistic && STOPS.all) {
    STOPS.warnCheck = now;
    tauri.core.invoke('sim_warnings', {}).then((ws) => {
      const keys = new Set(ws.map((w) => w[0]));
      if (STOPS.warned) for (const w of ws) if (!STOPS.warned.has(w[0])) { stopNow({ k: 'ballistic', text: t('stop.ballistic', String(w[1])), at: [w[3], w[2]] }); break; }
      STOPS.warned = keys;
    }).catch(() => {});
  }
  // Lot P11.3: an enemy intelligence satellite about to pass over the theatre (10 min ahead).
  if (now - STOPS.satCheck > 3000 && !f.paused && tauri && STOPS.on.satellite && STOPS.all) {
    STOPS.satCheck = now;
    tauri.core.invoke('sim_space', { god: false, families: [], tracks: false, selected: null }).then((v) => {
      if (!v.enabled) return;
      const keys = new Set(v.upcoming.map((p) => `${p.sat}:${Math.round(p.aos)}`));
      if (STOPS.sats) for (const p of v.upcoming) {
        if (STOPS.sats.has(`${p.sat}:${Math.round(p.aos)}`)) continue;
        const s = v.sats.find((x) => x.i === p.sat);
        const mins = Math.max(0, Math.round((p.aos - v.now) / 60));
        stopNow({ k: 'satellite', text: t('stop.satellite', s ? s.name : '?', String(mins)), at: v.point });
        break;
      }
      STOPS.sats = keys;
    }).catch(() => {});
  }
  // Lot P12.6: geopolitics and cyber: adverse overstep, detected intrusion, critical gauge, scenario event.
  if (now - GEO.check > 2000 && tauri) {
    GEO.check = now;
    tauri.core.invoke('sim_geo', { god: false }).then((v) => {
      GEO.on = v.enabled;
      if (!v.enabled) return;
      GEO.allowed = v.allowed[v.side] || 0;
      const keys = new Set(v.alerts.map((a) => a.key));
      if (GEO.alerts && !f.paused) for (const a of v.alerts) if (!GEO.alerts.has(a.key)) { if (a.kind === 'gauge') SOUND.play('geopolitique/jauge-critique'); stopNow({ k: a.kind, text: a.text, at: a.at }); break; }
      GEO.alerts = keys;
    }).catch(() => {});
  }
  // Requirement F-132: a declarative scenario event fired (its message, or its name).
  if (now - EVENTS.check > 2000 && tauri) {
    EVENTS.check = now;
    tauri.core.invoke('sim_scenario_events', {}).then((xs) => {
      if (EVENTS.seen !== null && xs.length > EVENTS.seen && !f.paused) SOUND.play('missions/evenement-scenario'), stopNow({ k: 'geo_event', text: xs[xs.length - 1].text, at: null });
      EVENTS.seen = xs.length;
    }).catch(() => {});
  }
  // Lot P21 bis: the sounds of the engine's logs (kills, hits, mines, missions, space, cyber...).
  if (now - SOUNDS.check > 1000 && tauri && SOUND.anyEnabled()) {
    SOUNDS.check = now;
    tauri.core.invoke('sim_sounds', { god: !!f.god, since: SOUND.engineSince(f.tick) }).then((xs) => SOUND.onEngine(xs)).catch(() => {});
  }
  if (!f.paused) for (const h of hit) { if (stopNow(h)) break; }
}
const SOUNDS = { check: 0 };
const GEO = { on: false, alerts: null, check: 0, allowed: 0 };
const EVENTS = { seen: null, check: 0 };

/** Pause and say why, with a button that centres the map on it. */
function stopNow(h) {
  if (!STOPS.all || !STOPS.on[h.k] || !SIM.frame || SIM.frame.paused) return false;
  tauri.core.invoke('sim_control', { paused: true }).catch(() => {});
  SOUND.setSpeed(0, true);
  const el = document.getElementById('stopnote');
  if (!el) return true;
  el.innerHTML = `<span>${esc(t('stop.paused'))} · ${esc(h.text)}</span>${h.at ? `<button class="mini" data-go="1">${t('stop.goto')}</button>` : ''}<button class="mini" data-x="1">✕</button>`;
  el.hidden = false;
  el.querySelector('[data-x]').onclick = () => { el.hidden = true; };
  const go = el.querySelector('[data-go]');
  if (go) go.onclick = () => { SIM.map.flyTo({ center: h.at, zoom: Math.max(SIM.map.getZoom(), 8), duration: 600 }); };
  clearTimeout(STOPS.hide);
  STOPS.hide = setTimeout(() => { el.hidden = true; }, 20000);
  return true;
}

// ---- End of the simulation (lot 131) ------------------------------------------------------------
// The engine records the end (time, objectives, score, losses, quiet, safety limit); the map
// pauses the clock once, says why and opens the debriefing. "Continue anyway" resumes: the end
// is recorded and does not fire again. A world loaded already ended does not stop again.
const ENDS = { seen: 'init', last: 0, busy: false };
function checkEnd() {
  const now = performance.now();
  if (ENDS.busy || now - ENDS.last < 2000 || !tauri) return;
  ENDS.last = now; ENDS.busy = true;
  tauri.core.invoke('sim_end').then((v) => {
    if (ENDS.seen === 'init') { ENDS.seen = v.ended; return; }
    if (v.ended == null || v.ended === ENDS.seen) return;
    ENDS.seen = v.ended;
    UNTIL.tick = null;
    tauri.core.invoke('sim_control', { paused: true }).catch(() => {});
    SOUND.play(v.winner != null && v.winner !== 0 ? 'systeme/defaite' : 'systeme/fin-simulation');
    showEnd(v);
    openPanel('debrief');
  }).catch(() => {}).finally(() => { ENDS.busy = false; });
}
/** Words for the end and the verdict (shared with the debriefing through the dictionary). */
function endWords(v) {
  const sideName = (s) => t(s === 0 ? 'end.side.blue' : 'end.side.red');
  const why = v.side != null ? t(v.reason, sideName(v.side)) : t(v.reason);
  const verdict = v.winner == null ? t('end.verdict.draw') : t(v.decisive ? 'end.verdict.decisive' : 'end.verdict.win', sideName(v.winner));
  return { why, verdict };
}
function showEnd(v) {
  const el = document.getElementById('stopnote');
  if (!el) return;
  clearTimeout(STOPS.hide);
  const w = endWords(v);
  el.innerHTML = `<span><b>${esc(t('end.title'))}</b> · ${esc(w.why)} · ${esc(w.verdict)}</span><button class="mini" data-d="1">${esc(t('end.debrief'))}</button><button class="mini" data-c="1">${esc(t('end.continue'))}</button>`;
  el.hidden = false;
  el.querySelector('[data-d]').onclick = () => openPanel('debrief');
  el.querySelector('[data-c]').onclick = () => { el.hidden = true; tauri.core.invoke('sim_control', { paused: false }).catch(() => {}); notice(t('end.continued')); };
}

/** Time > Run until: the time runs at the fastest pace the machine holds and pauses at the
 *  chosen moment (the automatic stops still apply on the way). */
const UNTIL = { tick: null, level: null };
function runUntil(tick) {
  UNTIL.tick = tick;
  UNTIL.level = SIM.frame ? SIM.frame.level : null;
  UNTIL.since = performance.now();
  tauri.core.invoke('sim_control', { paused: false, level: SIM.levels.length - 1 }).catch(() => {});
  notice(t('until.running', fmtClock(UNTIL.tick)));
}
function openUntil() {
  const now = SIM.frame ? SIM.frame.tick : 0;
  const items = [{ head: t('menu.time.until') }, ...[[15, 'until.min'], [60, 'until.h'], [180, 'until.h'], [360, 'until.h']].map(([m, k]) => ({
    label: t(k, m < 60 ? m : m / 60), run: () => runUntil(now + m * 60 * 100) })),
    { label: t('until.at'), run: () => untilAt() }];
  if (UNTIL.tick != null) items.push({ label: t('until.cancel'), run: () => { UNTIL.tick = null; } });
  showMenu({ x: 260, y: 10 }, items);
}
/** Command > Delegate to the AI (point 7.7, lot M26): components (air, sea, land) and allied
 *  nations of the player's side given to an AI commander, or taken back. Registry 26.32: its
 *  doctrine, profile and difficulty are chosen here (NATO, methodical, veteran by default) and the
 *  delegation is a journaled order (a replay reproduces it). The units it commands carry
 *  « commanded by the AI » on their card; the rest stays the player's. */
async function openDelegate() {
  let v;
  try { v = await tauri.core.invoke('sim_delegation'); } catch (e) { notice(String(e)); return; }
  let el = document.getElementById('delegate');
  if (!el) { el = document.createElement('div'); el.id = 'delegate'; document.body.appendChild(el); }
  const box = (name, val, on, label) => `<label><input type="checkbox" name="${name}" value="${esc(val)}"${on ? ' checked' : ''}> ${esc(label)}</label>`;
  const cfg = v.cfg || [0, 2, 1];
  const sel = (name, keys, cur) => `<select name="${name}"${v.on ? ' disabled' : ''}>${keys.map((k, i) => `<option value="${i}"${i === cur ? ' selected' : ''}>${esc(t(k))}</option>`).join('')}</select>`;
  el.innerHTML = `<div class="dh">${esc(t('deleg.title'))}<span>${esc(v.on ? t('deleg.on') : t('deleg.off'))}</span></div>
    <div class="dg"><b>${esc(t('deleg.domains'))}</b>${['air', 'mer', 'terre'].map((d) => box('d', d, v.domains.includes(d), t(`deleg.dom.${d}`))).join('')}</div>
    <div class="dg"><b>${esc(t('deleg.nations'))}</b>${v.available.map(([n, c]) => box('n', n, v.nations.includes(n), `${n} (${c})`)).join('') || `<i>${esc(t('deleg.no_nation'))}</i>`}</div>
    <div class="dg"><b>${esc(t('deleg.cfg'))}</b>${sel('c0', ['ai.doctrine.nato', 'ai.doctrine.russia'], cfg[0])}${sel('c1', ['ai.profile.aggressive', 'ai.profile.cautious', 'ai.profile.methodical', 'ai.profile.opportunist'], cfg[1])}${sel('c2', ['ai.difficulty.recruit', 'ai.difficulty.veteran', 'ai.difficulty.expert'], cfg[2])}</div>
    <div class="note">${esc(t('deleg.note'))}</div>
    <div class="db"><button class="mini go">${esc(t('deleg.apply'))}</button>${v.on ? `<button class="mini back">${esc(t('deleg.take_back'))}</button>` : ''}<button class="mini x">✕</button></div>`;
  el.hidden = false;
  const picked = (name) => [...el.querySelectorAll(`input[name="${name}"]:checked`)].map((i) => i.value);
  const send = async (off) => {
    const domains = picked('d'), nations = picked('n');
    if (!off && !domains.length && !nations.length) { notice(t('deleg.choose')); return; }
    const c = ['c0', 'c1', 'c2'].map((n) => Number(el.querySelector(`select[name="${n}"]`).value));
    try { await tauri.core.invoke('sim_delegate', { seq: ++SIM.seq, domains, nations, off, cfg: c }); el.hidden = true; notice(off ? t('deleg.taken_back') : t('deleg.given')); }
    catch (e) { notice(String(e)); }
  };
  el.querySelector('.go').onclick = () => send(false);
  const back = el.querySelector('.back');
  if (back) back.onclick = () => send(true);
  el.querySelector('.x').onclick = () => { el.hidden = true; };
}

/** Time > Run until > a precise time (lot P9.9): in the zone shown (Zulu or local), the next
 *  occurrence of that hour and minute. */
function untilAt() {
  if (!SIM.info || !(SIM.info.start > 0) || !SIM.frame) return;
  let el = document.getElementById('untilat');
  if (!el) { el = document.createElement('div'); el.id = 'untilat'; document.body.appendChild(el); }
  const nowSec = SIM.info.start + SIM.frame.tick / 100, { d, z } = simTime(nowSec), p2 = (n) => String(n).padStart(2, '0');
  el.innerHTML = `<label>${esc(t('until.at_label', z))} <input type="time" value="${p2((d.getUTCHours() + 1) % 24)}:${p2(d.getUTCMinutes())}"></label>
    <button class="mini go">${esc(t('until.go'))}</button><button class="mini x">✕</button>`;
  el.hidden = false;
  const input = el.querySelector('input');
  input.focus();
  const go = () => {
    const [hh, mm] = input.value.split(':').map(Number);
    if (!Number.isFinite(hh) || !Number.isFinite(mm)) return;
    // Seconds into the shown day, then the next such moment from now.
    const shown = simTime(nowSec);
    const dayStart = nowSec - (shown.d.getUTCHours() * 3600 + shown.d.getUTCMinutes() * 60 + shown.d.getUTCSeconds());
    let target = dayStart + hh * 3600 + mm * 60;
    if (target <= nowSec) target += 86400;
    el.hidden = true;
    runUntil(Math.round((target - SIM.info.start) * 100));
  };
  el.querySelector('.go').onclick = go;
  el.querySelector('.x').onclick = () => { el.hidden = true; };
  input.onkeydown = (e) => { e.stopPropagation(); if (e.key === 'Enter') go(); if (e.key === 'Escape') el.hidden = true; };
}
/** On each frame: pause once the chosen moment is reached, back to the pace of before. */
function checkUntil(f) {
  if (UNTIL.tick == null) return;
  if (f.tick >= UNTIL.tick) {
    UNTIL.tick = null;
    tauri.core.invoke('sim_control', { paused: true, level: UNTIL.level ?? f.level }).catch(() => {});
    notice(t('until.reached'));
  } else if (f.paused && performance.now() - UNTIL.since > 1500) {
    // Stopped on the way (by the player or an automatic stop): back to the pace of before.
    UNTIL.tick = null;
    if (UNTIL.level != null) tauri.core.invoke('sim_control', { level: UNTIL.level }).catch(() => {});
  }
}

/** Master switch of the automatic stops, kept for the next sessions. */
function setAutoStop(on) {
  STOPS.all = on;
  try { localStorage.setItem('storm.autostop', on ? '1' : '0'); } catch { /* storage unavailable */ }
  notice(t(on ? 'stop.all_on' : 'stop.all_off'));
}

/** Time > Automatic stops: the master switch, then one switch per kind of event. */
function openStops() {
  closeContext();
  const items = [{ head: t('menu.time.stops') },
    { label: `${STOPS.all ? '☑' : '☐'}  ${t('stop.all')}`, run: () => { setAutoStop(!STOPS.all); openStops(); } },
    ...STOP_KINDS.map((k) => ({ label: `${STOPS.on[k] ? '☑' : '☐'}  ${t(`stop.kind.${k}`)}${STOPS.all ? '' : ` (${t('stop.all_off_short')})`}`, run: () => {
    STOPS.on[k] = !STOPS.on[k];
    try { localStorage.setItem('storm.stops', JSON.stringify(STOPS.on)); } catch { /* storage unavailable */ }
    notice(t(STOPS.on[k] ? 'stop.enabled' : 'stop.disabled', t(`stop.kind.${k}`)));
    openStops();
  } }))];
  showMenu({ x: 260, y: 10 }, items);
}

// ---- Radial menu (lot P9.3 ter, asked by P): hold the left button still for a moment ------------
const RADIAL = { el: null, timer: null, ring: null, swallow: false, delay: (() => { try { return Number(localStorage.getItem('storm.radialms')) || 600; } catch { return 600; } })() };

function closeRadial() {
  if (RADIAL.el) { RADIAL.el.remove(); RADIAL.el = null; }
  closeContext();
}

function startRadial(map) {
  const canvas = map.getCanvasContainer();
  const cancel = () => { clearTimeout(RADIAL.timer); RADIAL.timer = null; if (RADIAL.ring) { RADIAL.ring.remove(); RADIAL.ring = null; } };
  canvas.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || ev.shiftKey || ev.ctrlKey || ev.metaKey) return;
    closeRadial();
    const r = canvas.getBoundingClientRect(), p0 = { x: ev.clientX - r.left, y: ev.clientY - r.top };
    // A ring fills under the cursor while the button is held.
    const ring = RADIAL.ring = document.createElement('div');
    ring.className = 'radial-wait';
    ring.style.left = `${ev.clientX}px`; ring.style.top = `${ev.clientY}px`;
    ring.style.animationDuration = `${RADIAL.delay}ms`;
    setTimeout(() => { if (RADIAL.ring === ring) document.body.appendChild(ring); }, 150);
    const move = (m) => { if (Math.hypot(m.clientX - ev.clientX, m.clientY - ev.clientY) > 6) { cancel(); off(); } };
    const up = () => { cancel(); off(); };
    const off = () => { window.removeEventListener('mousemove', move); window.removeEventListener('mouseup', up); };
    window.addEventListener('mousemove', move); window.addEventListener('mouseup', up);
    RADIAL.timer = setTimeout(async () => {
      cancel(); off();
      RADIAL.swallow = true;           // the click that ends this press is not a route order
      window.addEventListener('mouseup', () => setTimeout(() => { RADIAL.swallow = false; }, 50), { once: true });
      map.dragPan.disable(); setTimeout(() => map.dragPan.enable(), 0);
      const ll = map.unproject([p0.x, p0.y]);
      try { showRadial(await orderModel(map, p0, ll, hitAt(map, p0)), ev.clientX, ev.clientY, p0); } catch (err) { report('radial', err); }
    }, RADIAL.delay);
  }, true);
  window.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeRadial(); });
  window.addEventListener('pointerdown', (e) => { if (RADIAL.el && !RADIAL.el.contains(e.target) && !(CTX.el && CTX.el.contains(e.target))) closeRadial(); }, true);
}

/** Draw the ring: one sector per action, its icon and short label; hover names it in the centre. */
function showRadial(mdl, cx, cy, point) {
  closeRadial();
  const n = mdl.sectors.length, R = 122, r0 = 46, gap = 0.035, size = 2 * R + 8;
  const NS = 'http://www.w3.org/2000/svg';
  const el = RADIAL.el = document.createElement('div');
  el.className = 'radial';
  el.style.left = `${Math.min(window.innerWidth - size / 2, Math.max(size / 2, cx))}px`;
  el.style.top = `${Math.min(window.innerHeight - size / 2, Math.max(size / 2, cy))}px`;
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('width', size); svg.setAttribute('height', size); svg.setAttribute('viewBox', `${-size / 2} ${-size / 2} ${size} ${size}`);
  const centre = document.createElement('div');
  centre.className = 'radial-centre';
  centre.textContent = mdl.head;
  const pt = (a, rr) => `${(rr * Math.sin(a)).toFixed(1)},${(-rr * Math.cos(a)).toFixed(1)}`;
  mdl.sectors.forEach((sct, i) => {
    const a0 = (2 * Math.PI * i) / n - Math.PI / n + gap, a1 = (2 * Math.PI * (i + 1)) / n - Math.PI / n - gap;
    const large = a1 - a0 > Math.PI ? 1 : 0;
    const g = document.createElementNS(NS, 'g');
    g.setAttribute('class', `sector${sct.disabled ? ' off' : ''}`);
    g.setAttribute('tabindex', sct.disabled ? '-1' : '0');
    g.setAttribute('role', 'menuitem');
    g.setAttribute('aria-label', sct.label);
    const path = document.createElementNS(NS, 'path');
    path.setAttribute('d', `M${pt(a0, r0)} L${pt(a0, R)} A${R},${R} 0 ${large} 1 ${pt(a1, R)} L${pt(a1, r0)} A${r0},${r0} 0 ${large} 0 ${pt(a0, r0)} Z`);
    g.appendChild(path);
    const am = (a0 + a1) / 2, rm = (r0 + R) / 2;
    const ic = document.createElementNS(NS, 'text');
    ic.setAttribute('x', (rm * Math.sin(am)).toFixed(1)); ic.setAttribute('y', (-rm * Math.cos(am)).toFixed(1));
    ic.setAttribute('class', 'ic'); ic.textContent = sct.icon;
    g.appendChild(ic);
    if (sct.sub) {
      const mark = document.createElementNS(NS, 'path');
      const ra = R - 6;
      mark.setAttribute('d', `M${pt(a1 - 0.08, ra)} L${pt(a1 - 0.02, ra - 6)} L${pt(a1 - 0.14, ra - 6)} Z`);
      mark.setAttribute('class', 'more');
      g.appendChild(mark);
    }
    const hover = () => { centre.textContent = sct.label; };
    g.addEventListener('mouseenter', hover); g.addEventListener('focus', hover);
    g.addEventListener('mouseleave', () => { centre.textContent = mdl.head; });
    const choose = (ev) => {
      ev.stopPropagation();
      if (sct.disabled) return;
      if (sct.sub) {
        if (!sct.sub.length) return;
        // Its list beside the ring, on the side of the sector.
        const bx = el.getBoundingClientRect();
        const side = Math.sin(am) >= 0 ? bx.right + 4 : bx.left - 4;
        showMenu({ x: 0, y: 0 }, [{ head: sct.label }, ...sct.sub.map((it) => ({ ...it, run: () => { closeRadial(); it.run(); } }))]);
        const m = CTX.el;
        if (m) {
          const w = m.getBoundingClientRect().width;
          m.style.left = `${Math.max(0, Math.min(window.innerWidth - w - 4, Math.sin(am) >= 0 ? side : side - w))}px`;
          m.style.top = `${Math.max(0, Math.min(window.innerHeight - m.getBoundingClientRect().height - 4, bx.top + bx.height / 2 - 60))}px`;
        }
        return;
      }
      closeRadial();
      sct.run();
    };
    g.addEventListener('click', choose);
    g.addEventListener('keydown', (k) => { if (k.key === 'Enter' || k.key === ' ') choose(k); });
    svg.appendChild(g);
  });
  el.appendChild(svg);
  el.appendChild(centre);
  document.body.appendChild(el);
}

/** Every living unit of the player of the same platform as `id`. */
function selectSimilar(map, id) {
  const p = SIM.meta.get(id).platform;
  const alive = new Set((SIM.frame ? SIM.frame.units : []).filter((u) => u.alive).map((u) => u.id));
  const ids = [...SIM.meta.values()].filter((m) => m.side === 0 && m.platform === p && (!SIM.frame || alive.has(m.id))).map((m) => m.id);
  selectGroup(map, ids);
}

/** Groups: Ctrl + 1–9 keeps the selection, 1–9 takes it back, twice quickly centres on it. */
const GROUPS = { saved: new Map(), last: { k: null, at: 0 } };
/** Keep (save) or go back to map view `n` (lot P9.7). */
function mapView(n, save) {
  const map = SIM.map;
  if (!map) return;
  let views = {};
  try { views = JSON.parse(localStorage.getItem('storm.views') || '{}'); } catch { views = {}; }
  if (save) {
    const c = map.getCenter();
    views[n] = { lon: c.lng, lat: c.lat, zoom: map.getZoom(), pitch: map.getPitch(), bearing: map.getBearing() };
    try { localStorage.setItem('storm.views', JSON.stringify(views)); } catch { /* storage unavailable */ }
    notice(t('view.saved', n));
    return;
  }
  const v = views[n];
  if (!v) { notice(t('view.none', n)); return; }
  if (FLY.s < 1) { map.flyTo({ center: [v.lon, v.lat], zoom: v.zoom, pitch: v.pitch, bearing: v.bearing, duration: 600 }); return; }
  // Cinematic flight: one continuous move, eased in and out, that zooms out only a little on the way.
  map.flyTo({ center: [v.lon, v.lat], zoom: v.zoom, pitch: v.pitch, bearing: v.bearing, duration: FLY.s * 1000,
    curve: 1.1, essential: true, easing: (x) => x * x * (3 - 2 * x) });
}

function startGroups(map) {
  // Lot P9.7: map views on the numeric keypad (P, 21/11/2026): Ctrl + keypad 1–9 keeps the view,
  // keypad 1–9 goes back to it (also typed in another window, which passes it on).
  window.addEventListener('keydown', (e) => {
    if (['SELECT', 'INPUT', 'TEXTAREA'].includes(e.target.tagName)) return;
    const n = padDigit(e);
    if (!n) return;
    e.preventDefault(); e.stopPropagation();
    mapView(n, e.ctrlKey || e.metaKey);
  }, true);
  window.addEventListener('keydown', (e) => {
    if (['SELECT', 'INPUT', 'TEXTAREA'].includes(e.target.tagName) || e.altKey) return;
    const k = /^Digit([1-9])$/.exec(e.code);
    if (!k) return;
    const n = Number(k[1]);
    e.preventDefault();
    if (e.ctrlKey || e.metaKey) {
      const ids = selectionIds();
      if (!ids.length) { GROUPS.saved.delete(n); notice(t('group.cleared', n)); return; }
      GROUPS.saved.set(n, { ids: [...ids], formation: SIM.group.length ? null : SIM.selFormation });
      notice(t('group.saved', n, ids.length));
      return;
    }
    const g = GROUPS.saved.get(n);
    if (!g) return;
    if (g.formation != null) selectFormation(map, g.formation);
    else if (g.ids.length > 1) selectGroup(map, g.ids);
    else select(map, g.ids[0]);
    const now = performance.now();
    if (GROUPS.last.k === n && now - GROUPS.last.at < 450) centreOn(map, g.ids);
    GROUPS.last = { k: n, at: now };
  });
}

// ---- Map search box (P, 14/12/2026; mapsearch.js): places of the installed packs, the units and
// bases the player sees, coordinates. A unit found is selected; Ctrl+F (act:search) focuses the box.
function searchItems() {
  const god = !!(SIM.frame && SIM.frame.god);
  const units = (SIM.frame ? SIM.frame.units : []).filter((u) => u.alive).map((u) => [u, SIM.meta.get(u.id)])
    .filter(([, m]) => m && (god || m.side === 0))
    .map(([u, m]) => ({ kind: 'unit', name: m.name, platform: m.platform_key || '', detail: m.platform || '', lat: u.lat, lon: u.lon, key: u.id }));
  const bases = BASES.list.filter((b) => b.ship == null).map((b) => ({ kind: 'base', name: b.name, lat: b.lat, lon: b.lon, key: b.index }));
  return [...units, ...bases];
}
function startMapSearch(map) {
  MAPSEARCH.mount(map, {
    items: searchItems,
    lang: () => I18N.lang,
    pick: (h) => { if (h.kind === 'unit' && h.key != null) select(map, h.key); },
  });
}

function centreOn(map, ids) {
  const pos = (SIM.frame ? SIM.frame.units : []).filter((u) => u.alive && ids.includes(u.id));
  if (!pos.length) return;
  const lat = pos.reduce((a, u) => a + u.lat, 0) / pos.length, lon = pos.reduce((a, u) => a + u.lon, 0) / pos.length;
  map.flyTo({ center: [lon, lat], duration: 500 });
}

const POINT = { pop: null };
/** Water (sound-speed profile, thermocline) or ground under a point, in a popup. */
async function pointInfo(map, ll) {
  if (!POINT.pop) POINT.pop = new maplibregl.Popup({ closeButton: true, closeOnClick: true, maxWidth: '280px', className: 'ocean' });
  const pop = POINT.pop, e = { lngLat: ll };
  {
    try {
      const p = await tauri.core.invoke('ocean_profile', { lat: e.lngLat.lat, lon: e.lngLat.lng });
      let html;
      if (!p.points.length) html = terrainHtml(await tauri.core.invoke('terrain_info', { lat: e.lngLat.lat, lon: e.lngLat.lng }), e.lngLat);
      else {
        const s = p.points[0], deep = p.points[p.points.length - 1];
        const min = p.points.reduce((a, q) => (q[1] < a[1] ? q : a));
        const month = new Date(Date.UTC(2000, p.month - 1, 1)).toLocaleString(I18N.lang === 'fr' ? 'fr-FR' : 'en-GB', { month: 'long', timeZone: 'UTC' });
        html = `<b>${t('ocean.title', month)}</b><br>${profileSvg(p)}<br>`
          + t('ocean.surface', fmtNum(s[1], 1), fmtNum(s[2], 1), Math.round(deep[0])) + '<br>'
          + t('ocean.minimum', fmtNum(min[1], 1), Math.round(min[0])) + '<br>';
        const th = thermocline(p.points);
        html += th ? t('ocean.thermocline', Math.round(th.depth), fmtNum(th.g, 2)) : t('ocean.no_thermocline');
        // Lot M30a (point 27.14): the sonic layer of the season's water, the one the sonars and
        // the submarines' depth reflex use (not the strongest temperature gradient above).
        const smonth = new Date(Date.UTC(2000, (p.season_month || p.month) - 1, 1)).toLocaleString(I18N.lang === 'fr' ? 'fr-FR' : 'en-GB', { month: 'long', timeZone: 'UTC' });
        html += '<br>' + (p.layer != null ? t('ocean.layer', Math.round(p.layer), smonth) : t('ocean.no_layer', smonth));
      }
      pop.setLngLat(e.lngLat).setHTML(html).addTo(map);
      pointActions(pop, ll);
    } catch (err) { report('ocean', err); }
  }
}

/** Lot P22: a new mission or objective at the point, above its information. */
function pointActions(pop, ll) {
  const content = pop.getElement() && pop.getElement().querySelector('.maplibregl-popup-content');
  if (!content) return;
  const bar = document.createElement('div');
  bar.className = 'pop-actions';
  for (const [key, action] of [['mz.new_mission_here', 'new_mission'], ['mz.new_objective_here', 'new_objective']]) {
    const b = document.createElement('button');
    b.className = 'ctx-item';
    b.textContent = t(key);
    b.onclick = (ev) => { ev.stopPropagation(); pop.remove(); missionHandOff(action, { lat: ll.lat, lon: ll.lng }); };
    bar.appendChild(b);
  }
  // After the close button, before the text.
  const close = content.querySelector('.maplibregl-popup-close-button');
  content.insertBefore(bar, close ? close.nextSibling : content.firstChild);
}

function startOcean(map) {
  map.on('contextmenu', (e) => {
    e.preventDefault();
    if (FPED.id != null && fpContext(map, e)) return;
    if (RULER.on) { rulerUndo(map); return; }
    if (SIGHT.on) { sightFan(map, [e.lngLat.lng, e.lngLat.lat]); return; }
    // Lot P9.3: on a contact or one of the player's units, the orders menu; lot P22: on a mission
    // zone, the mission's menu; elsewhere the water or ground under the cursor.
    if (contextMenu(map, e)) return;
    pointInfo(map, e.lngLat);
  });
}

/** Land-cover layer switch, kept across theme changes and sessions. */
// Exaggeration of the 3D relief (menu View, asked by P on 08/12/2026): ×1 to ×5, remembered.
// Duration of the flight to a kept map view (keypad 1–9), menu View (asked by P on 08/12/2026, for
// filming): 0.6 s (quick) or a cinematic flight of 6, 10 or 15 s, remembered.
const FLY = { s: (() => { try { const v = parseFloat(localStorage.getItem('storm.fly_s')); return [0.6, 6, 10, 15].includes(v) ? v : 0.6; } catch { return 0.6; } })() };
const RELIEF = { k: (() => { try { const v = parseFloat(localStorage.getItem('storm.relief_exag')); return [1, 1.5, 2, 3, 5].includes(v) ? v : 2; } catch { return 2; } })() };
const LANDCOVER = { on: (() => { try { return localStorage.getItem('storm.landcover') === '1'; } catch { return false; } })() };

/** Interface theme (proposal E): graphite night or day, for this window and the panel windows
 *  (they follow storm.uitheme through the storage event). */
/** Compact windows (P, 21/11/2026): tighter rows and lighter type in every window, on or off. */
function setCompact(on) {
  document.body.dataset.compact = on ? '1' : '';
  try { localStorage.setItem('storm.compact', on ? '1' : '0'); } catch { /* storage unavailable */ }
  if (typeof MENUBAR !== 'undefined') MENUBAR.check('opt:compact', on);
}
try { document.body.dataset.compact = localStorage.getItem('storm.compact') === '1' ? '1' : ''; } catch { /* storage unavailable */ }

function setUiTheme(k) {
  const key = k === 'jour' ? 'jour' : 'nuit';
  document.body.dataset.theme = key;
  try { localStorage.setItem('storm.uitheme', key); } catch { /* storage unavailable */ }
}

/** Language of the last session (French the first time), given to the application. */
async function initLang() {
  if (!tauri) return;
  let lang = 'fr';
  try { lang = localStorage.getItem('storm.lang') || 'fr'; } catch { /* storage unavailable */ }
  await tauri.core.invoke('ui_lang', { lang });
  await loadDict();
}

async function start() {
  await initLang().catch((e) => report('lang', e));
  LOADER.texts();
  let geo = { root: '', elevation: null, vector: null, landcover: null };
  if (tauri) {
    try { geo = await tauri.core.invoke('geo_info'); } catch (e) { report('geo_info', e); }
  }
  LOADER.theatre(geo);
  // No theatre installed yet: the geographic packs window opens by itself (lot P13.3).
  if (typeof PACKS !== 'undefined') PACKS.startCheck(geo);
  const { THEMES } = STORM_THEMES;
  // Map theme (storm.maptheme) and interface theme (storm.uitheme) are chosen apart (P, 20/11/2026).
  // The map choice of earlier versions was kept in storm.theme; "nuit" there meant graphite night.
  const stored = (k) => { try { return localStorage.getItem(k); } catch { return null; } };
  let themeKey = geo.theme || stored('storm.maptheme') || stored('storm.theme') || STORM_THEMES.DEFAULT_THEME;
  if (themeKey === 'nuit') themeKey = 'graphite-nuit';
  if (!THEMES[themeKey]) themeKey = STORM_THEMES.DEFAULT_THEME;
  try { localStorage.setItem('storm.maptheme', themeKey); } catch { /* storage unavailable */ }
  SIM.mapTheme = themeKey;
  setUiTheme(stored('storm.uitheme') || 'nuit');
  const select = document.getElementById('theme');
  for (const [k, th] of Object.entries(THEMES)) select.add(new Option(th.label, k, false, k === themeKey));
  setNtdsPalette(THEMES[themeKey]);
  const style = tauri ? theatreStyle(geo, THEMES[themeKey]) : fallbackStyle();
  await Promise.all(['dark', 'light'].map(loadSprite));   // both ready before any theme switch
  let sprite = await loadSprite(THEMES[themeKey].base || 'dark');
  const map = SIM.map = new maplibregl.Map({ container: 'map', style, center: [20.5, 56.6], zoom: 5.4, minZoom: 3.5,
    maxZoom: 16, maxPitch: 75, maxBounds: [[-12, 34], [50, 72]], attributionControl: false });
  map.addControl(new maplibregl.NavigationControl({ visualizePitch: true }), 'top-right');
  map.addControl(new maplibregl.ScaleControl({ unit: 'metric', maxWidth: 140 }), 'bottom-right');
  startMapSearch(map);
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
    SIM.mapTheme = themeKey;
    setNtdsPalette(THEMES[themeKey]);
    try { localStorage.setItem('storm.maptheme', themeKey); } catch { /* storage unavailable */ }
    restyle();
  };
  // A new style for the map: theme changed, or the language of the place names.
  const restyle = () => {
    if (!tauri) return;
    // The basemap icons follow the theme's flavor (dark or light).
    sprite = SPRITES[THEMES[themeKey].base || 'dark'] || sprite;
    loadSprite(THEMES[themeKey].base || 'dark').then((sp) => { if (sp) sprite = sp; });
    // Leave 3D while the style is replaced (the terrain belongs to the old style), then restore it.
    const was3d = !!map.getTerrain();
    if (was3d) map.setTerrain(null);
    map.setStyle(theatreStyle(geo, THEMES[themeKey]), { diff: false });
    if (was3d && geo.elevation) map.once('style.load', () => map.setTerrain({ source: 'terrain', exaggeration: RELIEF.k }));
  };
  map.on('error', (e) => report(`map${e.sourceId ? ' [' + e.sourceId + ']' : ''}${e.error && e.error.url ? ' ' + e.error.url : ''}`, e.error || e));
  map.on('idle', () => { document.getElementById('zoom').textContent = `z ${map.getZoom().toFixed(1)}`; });

  const missing = [!geo.vector && 'status.no_vector', !geo.elevation && 'status.no_elevation'].filter(Boolean);
  status(tauri ? (missing.length ? t('status.geo_missing', geo.root, missing.map((k) => t(k)).join(', ')) : t('status.theatre', geo.root))
    : 'browser preview: coastlines only');
  // Change of language (menu Options): place names, weather line, menu ticks.
  let shownLang = I18N.lang;
  onLang((lang) => {
    if (lang === shownLang) return;         // the same dictionary loaded again (start-up)
    shownLang = lang;
    try { localStorage.setItem('storm.lang', lang); } catch { /* storage unavailable */ }
    restyle();
    if (ENV.last) showEnv(ENV.last);
    showBanner();
    if (SIM.info && SIM.info.scenario) status(t('status.scenario', SIM.info.scenario, SIM.info.units.length));
    // Names of units, platforms and formations in the new language (lot ML1.3).
    if (tauri && SIM.info && SIM.info.ok) tauri.core.invoke('sim_info').then((i) => {
      if (!i.ok) return;
      for (const u of i.units) { const m = SIM.meta.get(u.id); if (m) { m.name = u.name; m.platform = u.platform; } else SIM.meta.set(u.id, u); }
      setFormations(i); SIM.info = i;
    }).catch((e) => report('lang', e));
    setTimeout(syncChecks, 300);
  });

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
      map.setTerrain({ source: 'terrain', exaggeration: RELIEF.k });
      map.easeTo({ pitch: 60, duration: 800 });
      btn.textContent = '2D';
    }
  };
  // Lot P10.99: several theatres in the data folder; the map shows the one where the simulation
  // takes place (vector extract, relief and land cover of that theatre).
  SIM.theatreAt = (lat, lon) => {
    const th = (geo.theatres || []).find((x) => x.vector_bounds && lon >= x.vector_bounds[0] && lon <= x.vector_bounds[2]
      && lat >= x.vector_bounds[1] && lat <= x.vector_bounds[3]);
    if (!th || th.vector === geo.vector) return;
    Object.assign(geo, { elevation: th.elevation, vector: th.vector, vector_bounds: th.vector_bounds, landcover: th.landcover });
    lc.disabled = !geo.landcover;
    btn.disabled = !geo.elevation;
    restyle();
    status(th.elevation ? t('status.theatre', geo.root) : t('status.geo_missing', geo.root, t('status.no_elevation')));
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

// ---- Game flow (lot P9.8): home, scenario choice, new game; briefing and debriefing are panels --
/** A new world in the engine (new game or loaded save): the map forgets the old one and the
 *  panel windows reload. */
function applyWorld(info) {
  const map = SIM.map;
  SIM.meta = new Map(info.units.map((u) => [u.id, u]));
  setFormations(info);
  SIM.info = info;
  SIM.placeTheatre = true;
  SIM.sent.clear(); SIM.latency = null;
  select(map, null);
  addImages(map);
  DAMAGE.status = null;
  FLASH.list = [];
  STOPS.contacts = null; STOPS.alive = null; STOPS.inbound = new Set(); STOPS.missions = null; STOPS.fuel = null;
  UNTIL.tick = null;
  ENDS.seen = 'init';
  SOUND.reset();
  { const n = document.getElementById('stopnote'); if (n) n.hidden = true; }
  if (info.scenario) status(t('status.scenario', info.scenario, info.units.length));
  showBanner();
  if (tauri) tauri.event.emit('world', {}).catch(() => {});
}

const SIDE_KEY = ['side.blue', 'side.red', 'side.neutral'];

/** A scenario's start in words: date and time UTC. */
function fmtStart(sec) {
  const local = OPTS.time === 'local';
  return new Date(sec * 1000).toLocaleString(I18N.lang === 'fr' ? 'fr-FR' : 'en-GB', { dateStyle: 'long', timeStyle: 'short', ...(local ? {} : { timeZone: 'UTC' }) }) + (local ? '' : ' Z');
}

const HOME = {
  el: null, list: null, pick: null, tab: null, busy: false,
  start() {
    if (!tauri) return;
    // Lot P18.6: started by STORM Editor on a scenario (`--scenario <file>`): no home screen, the
    // scenario's briefing opens as after a new simulation.
    tauri.core.invoke('sim_launched').then((p) => {
      if (p) { this.hide(); openPanel('briefing'); return; }
      let seen = false;
      try { seen = sessionStorage.getItem('storm.home') === '1'; } catch { /* none */ }
      if (!seen) this.show('scenarios');
    }).catch((e) => report('launch', e));
  },
  hide() {
    if (this.el) this.el.hidden = true;
    try { sessionStorage.setItem('storm.home', '1'); } catch { /* storage unavailable */ }
  },
  async show(view) {
    if (!this.el) {
      this.el = document.createElement('div');
      this.el.id = 'home';
      document.body.appendChild(this.el);
      // Escape closes the window wherever the focus is (P, 29/11/2026).
      window.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.el && !this.el.hidden && !this.busy) { e.stopPropagation(); e.preventDefault(); this.hide(); } }, true);
    }
    this.el.hidden = false;
    if (view === 'scenarios' || !this.list) {
      this.list = await tauri.core.invoke('sim_scenarios').catch((e) => { report('scenarios', e); return null; });
    }
    this.render(view);
  },
  render(view) {
    const cur = SIM.info && SIM.info.scenario;
    const menu = `<nav class="hm-menu">
      <div class="hm-mark"><img src="img/storm-logo-acier-use.svg" alt="STORM" draggable="false"></div>
      <div class="hm-sub">${esc(t('home.subtitle'))}</div>
      <button data-a="new" class="${view === 'scenarios' ? 'on' : ''}">${esc(t('home.new'))}</button>
      <button data-a="create">${esc(t('home.create'))}</button>
      <button data-a="resume" ${cur ? '' : 'disabled'}>${esc(t('home.resume'))}<small>${esc(cur || '')}</small></button>
      <button data-a="load">${esc(t('home.load'))}</button>
      <button data-a="geo">${esc(t('home.geo'))}</button>
      <button data-a="quit">${esc(t('home.quit'))}</button>
      <div class="hm-ver">${esc(document.getElementById('ver').textContent)}</div>
    </nav>`;
    let body = `<section class="hm-intro"><p>${esc(t('home.intro'))}</p></section>`;
    if (view === 'scenarios' && this.list) {
      const entries = this.list.entries;
      // Registry 46.17 (P, 19/12/2026): three categories in tabs, the built-in scenarios of the
      // game, the tutorials (built-in ids `tuto-…`) and the player's files; the open tab is kept.
      // P, 21/12/2026: a tutorial delivered as a player's file (`tuto-…` file name in
      // Documents/STORM/scenarios, where STORM copies the shipped tutorials at start-up since
      // 28/12/2026, TA-01 included) is listed in the order of their names (tuto-ta-01, tuto-ta-02, …).
      const key = (e) => (e.builtin ? e.id : (e.file || '')).toLowerCase();
      const cat = (e) => (key(e).startsWith('tuto-') ? 'tutorials' : !e.builtin ? 'files' : 'game');
      const cur = entries.find((e) => e.id === this.list.current);
      if (!this.tab) { try { this.tab = localStorage.getItem('storm.hometab'); } catch { /* none */ } }
      if (!['game', 'tutorials', 'files'].includes(this.tab)) this.tab = cur ? cat(cur) : 'game';
      const shown = entries.filter((e) => cat(e) === this.tab);
      if (this.tab === 'tutorials') shown.sort((x, y) => key(x).localeCompare(key(y)));
      if (this.pick == null || !shown.some((e) => e.id === this.pick)) this.pick = ((cur && cat(cur) === this.tab ? cur : shown[0]) || {}).id;
      const row = (e) => {
        const s = e.summary;
        return `<button class="hm-row ${e.id === this.pick ? 'on' : ''} ${s ? '' : 'bad'}" data-id="${esc(e.id)}">
          <b>${esc(s ? s.name : e.file)}</b><small>${s ? esc(fmtStart(s.start)) : esc(t('home.unreadable'))}</small></button>`;
      };
      const tabs = [['game', 'home.cat_game'], ['tutorials', 'home.cat_tutorials'], ['files', 'home.cat_files']].map(([k, key]) => {
        const n = entries.filter((e) => cat(e) === k).length;
        return `<button class="hm-tab ${k === this.tab ? 'on' : ''}" data-tab="${k}">${esc(t(key))}<small>${n}</small></button>`;
      }).join('');
      const sel = shown.find((e) => e.id === this.pick);
      const empty = this.tab === 'files' ? t('home.no_files') : t('home.cat_empty');
      body = `<section class="hm-list">
          <div class="hm-tabs" role="tablist">${tabs}</div>
          ${shown.length ? shown.map(row).join('') : `<p class="hm-empty">${esc(empty)}</p>`}
          ${this.tab === 'files' ? `<p class="hm-folder">${esc(t('home.folder', this.list.folder))}</p>` : ''}
        </section>
        <section class="hm-detail">${sel ? this.detail(sel) : ''}</section>`;
    }
    this.el.innerHTML = `<div class="hm-box"><button class="hm-close" data-a="close" title="${esc(t('home.close'))}">✕</button>${menu}${body}</div>`;
    this.el.querySelector('.hm-close').onclick = () => this.hide();
    const ed = this.el.querySelector('.hm-edit');
    if (ed) ed.onclick = () => this.edit(ed.dataset.id);
    this.el.querySelectorAll('.hm-menu button').forEach((b) => { b.onclick = () => this.act(b.dataset.a); });
    this.el.querySelectorAll('.hm-tab').forEach((b) => { b.onclick = () => {
      this.tab = b.dataset.tab; this.pick = null;
      try { localStorage.setItem('storm.hometab', this.tab); } catch { /* storage unavailable */ }
      this.render('scenarios');
    }; });
    this.el.querySelectorAll('.hm-row').forEach((b) => { b.onclick = () => { this.pick = b.dataset.id; this.render('scenarios'); }; b.ondblclick = () => this.launch(b.dataset.id); });
    const go = this.el.querySelector('.hm-go');
    if (go) go.onclick = () => this.launch(go.dataset.id);
    // Lot V0d (F-172): seed of the random draws for this launch (empty: the scenario's).
    const sd = this.el.querySelector('.hm-seed-in');
    if (sd) { sd.oninput = () => { this.seed = sd.value.trim(); }; sd.onkeydown = (ev) => { ev.stopPropagation(); if (ev.key === 'Enter' && go) go.click(); }; }
    (this.el.querySelector('.hm-go') || this.el.querySelector('.hm-menu button')).focus();
  },
  detail(e) {
    const s = e.summary;
    if (!s) return `<p class="hm-err">${esc(e.error)}</p>`;
    const ai = s.ai.map(([side, doc, prof, diff]) => t('home.ai_line', t(SIDE_KEY[side] || 'side.red'), ...aiWords(doc, prof, diff)));
    const w = s.weather;
    const wline = w ? t('home.weather', w[0] != null ? String(Math.round(w[0])).padStart(3, '0') : '—', w[1] != null ? Math.round(w[1]) : '—',
      w[2] != null ? Math.round(w[2] * 8) : '—', w[3] != null ? fmtNum(w[3]) : '—', w[4] != null ? Math.round(w[4]) : '—') : '';
    const own = s.objectives.filter((o) => o[0] === 0);
    return `<h2>${esc(s.name)}</h2>
      <div class="hm-when">${esc(fmtStart(s.start))}</div>
      <p class="hm-desc">${esc(s.description)}</p>
      <dl>
        <dt>${esc(t('side.blue'))}</dt><dd>${esc(t('home.forces', s.units[0], s.formations[0]))}</dd>
        <dt>${esc(t('side.red'))}</dt><dd>${esc(ai.length && s.ai.some((a) => a[0] === 1) ? t('home.forces_ai') : t('home.forces_scripted'))}</dd>
        ${ai.length ? `<dt>${esc(t('home.ai'))}</dt><dd>${ai.map(esc).join('<br>')}</dd>` : ''}
        ${wline ? `<dt>${esc(t('home.weather_h'))}</dt><dd>${esc(wline)}</dd>` : ''}
        <dt>${esc(t('home.objectives'))}</dt><dd>${own.length ? own.map((o) => esc(o[1])).join('<br>') : esc(t('home.no_objective'))}</dd>
      </dl>
      <div class="hm-seed"><label>${esc(t('home.seed'))} <input class="hm-seed-in" type="text" inputmode="numeric" spellcheck="false" placeholder="${esc(String(s.seed))}" value="${esc(this.seed || '')}"></label>
        <small>${esc(t('home.seed_note', String(s.seed)))}</small></div>
      <div class="hm-acts"><button class="hm-go" data-id="${esc(e.id)}" ${this.busy ? 'disabled' : ''}>${esc(t(this.busy ? 'home.starting' : 'home.start'))}</button>
        <button class="hm-edit" data-id="${esc(e.id)}">${esc(t(e.builtin ? 'home.edit_copy' : 'home.edit'))}</button></div>
      ${this.failed && this.failed.id === e.id ? `<p class="hm-err">${esc(t('home.start_failed', this.failed.text))}</p>` : ''}
      <p class="hm-note">${esc(t('home.paused_note'))}</p>`;
  },
  act(a) {
    if (a === 'new') this.show('scenarios');
    else if (a === 'create') this.edit('new');
    else if (a === 'resume') this.hide();
    else if (a === 'load') { this.hide(); document.getElementById('load').click(); }
    else if (a === 'geo') { this.hide(); PACKS.open(); }
    else if (a === 'quit') tauri.core.invoke('app_quit');
  },
  /** Opens the scenario editor on an empty scenario ('new'), a copy of a built-in one or a file. */
  edit(id) {
    this.hide();
    try { localStorage.setItem('storm.edtab', 'general'); localStorage.setItem('storm.edopen', `${id}|${Date.now()}`); } catch { /* storage unavailable */ }
    openPanel('editor');
  },
  /** A scenario saved by the editor: started at once (lot P9.10). */
  async start_id(id) {
    this.list = await tauri.core.invoke('sim_scenarios').catch(() => this.list);
    if (!this.el) { this.el = document.createElement('div'); this.el.id = 'home'; this.el.hidden = true; document.body.appendChild(this.el); }
    return this.launch(id);
  },
  async launch(id) {
    const entry = this.list && this.list.entries.find((e) => e.id === id);
    if (this.busy || !entry || !entry.summary) return;
    this.busy = true; this.failed = null; this.render('scenarios');
    try {
      // Realism chosen in the options (lot P9.9), fixed for the whole simulation.
      const delays = OPTS.read('realism.delays', 'scenario');
      // Registry 54.5: a new game starts with the passes over the theatre's reference point (the
      // region chosen in the Space window is kept across the loads of saves, not between games).
      OPTS.write('space_region', '');
      LOADER.begin(entry.summary.name);
      this.hide();
      loadingWorld(true);
      const info = await tauri.core.invoke('sim_new_game', { id, nets: OPTS.read('realism.nets', 'full'), delays: delays === 'scenario' ? null : delays,
        reflexes: OPTS.read('realism.reflexes', 'on') === 'on', maxHours: Number(OPTS.read('maxhours', '96')) || 0,
        space: OPTS.read('realism.space', 'on') === 'on', intelDelay: OPTS.read('realism.intel_delay', 'priority'),
        geopolitics: OPTS.read('realism.geopolitics', 'on') === 'on', seed: this.seed || null }).finally(() => loadingWorld(false));
      TERR.data = null; GEO.alerts = null;
      applyWorld(info);
      this.list.current = id;
      this.hide();
      // The view goes to the player's forces once a picture of the new world has come; then the
      // loading picture fades and the briefing opens.
      const before = SIM.frame, t0 = performance.now();
      const done = () => { LOADER.finish(); setTimeout(() => openPanel('briefing'), 900); };
      const fit = () => {
        const f = SIM.frame;
        const own = f && f !== before ? f.units.filter((u) => u.alive && SIM.meta.get(u.id) && SIM.meta.get(u.id).side === 0) : [];
        if (!own.length) { if (performance.now() - t0 < 6000) setTimeout(fit, 250); else done(); return; }
        done();
        const lons = own.map((u) => u.lon), lats = own.map((u) => u.lat);
        SIM.map.fitBounds([[Math.min(...lons), Math.min(...lats)], [Math.max(...lons), Math.max(...lats)]], { padding: 160, maxZoom: 9, duration: 800 });
      };
      setTimeout(fit, 300);
      // Point 25.6: what the load corrected rather than refused stays longer on screen.
      const warn = (info.warnings || []).map((w) => tm(w));
      const al = document.getElementById('alert'); al.textContent = [t('home.started', info.scenario), ...warn].join(' — '); setTimeout(() => { al.textContent = ''; }, warn.length ? 20000 : 5000);
    } catch (e) {
      report('new simulation', e); LOADER.finish(0); this.busy = false;
      // P, 21/12/2026: the reason of a refused load is shown under the button (the list came back
      // without a word, the reason only in the log).
      this.failed = { id, text: String((e && (e.message || e.reason)) || e) };
      this.show('scenarios'); return;
    }
    this.busy = false;
    if (!this.el.hidden) this.render('scenarios');
  },
};

// ---- Options changed in the options window (lot P9.9) ------------------------------------------
window.addEventListener('storage', (e) => {
  if (!e.key || !e.key.startsWith('storm.')) return;
  if (e.key === 'storm.radialms') RADIAL.delay = Number(e.newValue) || 600;
  if (e.key === 'storm.keys') MENUBAR.refresh();
  if (e.key === 'storm.units' || e.key === 'storm.rangekinds') refreshCard();
  if (e.key === 'storm.time' && SIM.frame) showTime(SIM.frame);
  if (e.key === 'storm.compact') setCompact(e.newValue === '1');
  if (e.key === 'storm.altstalk') { SIM.camMoved = true; if (SIM.map) SIM.map.triggerRepaint(); MENUBAR.check('view:altstalk', stalksOn()); }
  if (e.key === 'storm.flashes') { FLASH.on = e.newValue !== '0'; MENUBAR.check('opt:flashes', FLASH.on); }
  if (e.key === 'storm.autostop') STOPS.all = e.newValue !== '0';
  if (e.key === 'storm.stops') STOPS.on = readStopKinds();
});

/** What the scenario editor holds, on the map: bases, units, formations, zones (lot P9.10). */
const EDOV = { features: [] };
function drawEditor(map, features) {
  EDOV.features = features || [];
  const data = { type: 'FeatureCollection', features: EDOV.features };
  const colour = ['match', ['get', 's'], 1, '#e0705f', 2, '#c7a458', 3, '#a6b4c4', '#7fb0d8'];
  try {
    if (!map.getSource('editor_ov')) {
      map.addSource('editor_ov', { type: 'geojson', data });
      map.addLayer({ id: 'editor_zone', type: 'line', source: 'editor_ov', filter: ['==', ['geometry-type'], 'Polygon'], paint: { 'line-color': colour, 'line-width': 1.6, 'line-dasharray': [4, 2] } });
      map.addLayer({ id: 'editor_line', type: 'line', source: 'editor_ov', filter: ['all', ['==', ['geometry-type'], 'LineString'], ['!', ['in', ['get', 'k'], ['literal', ['route', 'range', 'trial']]]]], paint: { 'line-color': colour, 'line-width': 2.2 } });
      // Lot ED3: range circles (detection thin, weapons dashed) and the tracks of the trial.
      map.addLayer({ id: 'editor_range', type: 'line', source: 'editor_ov', filter: ['all', ['==', ['get', 'k'], 'range'], ['==', ['get', 'r'], 'sensor']], paint: { 'line-color': colour, 'line-width': 0.8, 'line-opacity': 0.55 } });
      map.addLayer({ id: 'editor_range_w', type: 'line', source: 'editor_ov', filter: ['all', ['==', ['get', 'k'], 'range'], ['==', ['get', 'r'], 'weapon']], paint: { 'line-color': colour, 'line-width': 1.4, 'line-opacity': 0.7, 'line-dasharray': [3, 2] } });
      map.addLayer({ id: 'editor_trial', type: 'line', source: 'editor_ov', filter: ['==', ['get', 'k'], 'trial'], paint: { 'line-color': colour, 'line-width': 1.6, 'line-opacity': 0.75 } });
      // Lot ED1: the route of a unit to its destination, thin and dashed.
      map.addLayer({ id: 'editor_route', type: 'line', source: 'editor_ov', filter: ['==', ['get', 'k'], 'route'], paint: { 'line-color': colour, 'line-width': 1.2, 'line-dasharray': [2, 2], 'line-opacity': 0.8 } });
      map.addLayer({ id: 'editor_pt', type: 'circle', source: 'editor_ov', filter: ['all', ['==', ['geometry-type'], 'Point'], ['!=', ['get', 'k'], 'range_lbl']],
        paint: { 'circle-radius': ['match', ['get', 'k'], 'base', 5, 'formation', 7, 'trial_end', 3, 6], 'circle-color': colour, 'circle-stroke-color': ['case', ['==', ['get', 'on'], 1], '#ffffff', '#000'], 'circle-stroke-width': ['case', ['==', ['get', 'on'], 1], 2.5, 1], 'circle-opacity': ['case', ['==', ['get', 'dead'], 1], 0.35, 0.85] } });
      map.addLayer({ id: 'editor_lbl', type: 'symbol', source: 'editor_ov',
        layout: { 'text-field': ['get', 't'], 'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.2], 'text-anchor': 'top', 'text-allow-overlap': false },
        paint: { 'text-color': colour, 'text-halo-color': '#000', 'text-halo-width': 1 } });
    } else map.getSource('editor_ov').setData(data);
  } catch { /* style being replaced */ }
}

// ---- Ares mode (lot P4.10), switched from the menu, the badge, a shortcut or the AI window ----
const ARES = { on: false, cleared: false };
function aresOn() { return ARES.on || !!(SIM.frame && SIM.frame.god); }
function setAres(on) {
  ARES.on = on;
  if (!tauri) return;
  tauri.core.invoke('sim_god_eyes', { on }).catch((e) => report('god', e));
  tauri.core.invoke('ui_ares', { on }).catch((e) => report('ares', e));
  MENUBAR.check('view:ares', on);
  document.getElementById('godflag').textContent = on ? 'ARES' : '';
}

/** Help > Diagnostic log: where the session file is (P, 21/11/2026). */
async function showLogPath() {
  const el = document.getElementById('about');
  let info = { folder: '', file: '' };
  try { info = await tauri.core.invoke('log_info'); } catch { /* none */ }
  el.innerHTML = `<div class="hd"><b>${esc(t('diag.title'))}</b> <button class="mini close">✕</button></div><p>${esc(t('diag.text'))}</p>`
    + `<p class="small">${esc(t('diag.file'))}<br><code>${esc(info.file)}</code></p><p class="small">${esc(t('diag.folder'))}<br><code>${esc(info.folder)}</code></p>`;
  el.style.display = 'block';
  el.querySelector('.close').onclick = () => { el.style.display = 'none'; };
}

// ---- Satellite orbits (lot diffusion 2): question at the first start without an orbit file ------
// The executable holds no CelesTrak data. Without a downloaded file every satellite flies its
// reference orbit; the player is asked once (Download / Later), and can download later from
// Options › Space. The download runs in the application (orbits_download), with progress events.
const ORBIT_ASK = {
  async start() {
    if (!tauri) return;
    let info = null;
    try { info = await tauri.core.invoke('orbits_info'); } catch (e) { report('orbits_info', e); return; }
    if (info && info.prompt) this.show();
  },
  show() {
    let el = document.getElementById('orbitask');
    if (!el) { el = document.createElement('div'); el.id = 'orbitask'; document.body.appendChild(el); }
    el.innerHTML = `<div class="oa-box" role="dialog" aria-modal="true" aria-labelledby="oa-t">
      <h3 id="oa-t">${esc(t('orb.title'))}</h3><p>${esc(t('orb.text'))}</p>
      <div class="oa-msg" aria-live="polite"></div>
      <div class="oa-btns"><button class="oa-later">${esc(t('orb.later'))}</button><button class="oa-go primary">${esc(t('orb.download'))}</button><button class="oa-close primary" hidden>${esc(t('save.close'))}</button></div></div>`;
    el.hidden = false;
    const msg = el.querySelector('.oa-msg'), go = el.querySelector('.oa-go'), later = el.querySelector('.oa-later'), close = el.querySelector('.oa-close');
    const unlisten = [];
    const end = () => { el.hidden = true; el.innerHTML = ''; unlisten.forEach((u) => u()); };
    const say = (text, bad) => { msg.textContent = text; msg.className = bad ? 'oa-msg bad' : 'oa-msg'; };
    const finished = () => { go.hidden = true; later.hidden = true; close.hidden = false; close.focus(); };
    later.onclick = () => { tauri.core.invoke('orbits_prompted').catch((e) => report('orbits_prompted', e)); end(); };
    close.onclick = end;
    go.onclick = async () => {
      go.disabled = true; later.disabled = true;
      tauri.core.invoke('orbits_prompted').catch((e) => report('orbits_prompted', e));
      unlisten.push(await tauri.event.listen('orbits_progress', (e) => say(ORBITS_TEXT.progress(e.payload))));
      unlisten.push(await tauri.event.listen('orbits_done', (e) => { say(ORBITS_TEXT.done(e.payload), !e.payload.ok); finished(); }));
      try { await tauri.core.invoke('orbits_download'); } catch (e) { say(ORBITS_TEXT.refused(e), true); finished(); }
    };
    el.onkeydown = (e) => { e.stopPropagation(); if (e.key === 'Escape' && !go.disabled) later.onclick(); };
    setTimeout(() => go.focus(), 30);
  },
};

// ---- Ares access (P, 21/11/2026): a restricted-access screen, the code asked once per run -------
const ARES_CODE = 'PA543';
function requestAres() {
  if (ARES.cleared) { setAres(true); return; }
  if (tauri) { tauri.core.invoke('ui_focus_main').catch(() => {}); setTimeout(() => tauri.core.invoke('ui_focus_main').catch(() => {}), 700); }
  let el = document.getElementById('aresgate');
  if (!el) { el = document.createElement('div'); el.id = 'aresgate'; document.body.appendChild(el); }
  el.innerHTML = `<div class="ag-box" role="dialog" aria-modal="true" aria-labelledby="ag-t">
    <div class="ag-band"></div>
    <div class="ag-body">
      <div class="ag-sign" aria-hidden="true"><svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="46"/><path d="M50 50 L28 12 A44 44 0 0 1 72 12 Z M50 50 L94 50 A44 44 0 0 1 72 88 Z M50 50 L28 88 A44 44 0 0 1 6 50 Z"/><circle class="hub" cx="50" cy="50" r="9"/></svg></div>
      <div class="ag-text">
        <div class="ag-k">${esc(t('ares.classified'))}</div>
        <h2 id="ag-t">${esc(t('ares.title'))}</h2>
        <p>${esc(t('ares.text'))}</p>
        <label class="ag-field"><span>${esc(t('ares.code'))}</span><input type="password" autocomplete="off" spellcheck="false" maxlength="24"></label>
        <div class="ag-msg" aria-live="assertive"></div>
        <div class="ag-btns"><button class="ag-cancel">${esc(t('ares.cancel'))}</button><button class="ag-ok">${esc(t('ares.enter'))}</button></div>
      </div>
    </div>
    <div class="ag-band"></div>
  </div>`;
  el.hidden = false;
  const input = el.querySelector('input'), msg = el.querySelector('.ag-msg'), box = el.querySelector('.ag-box');
  const close = () => { el.hidden = true; el.innerHTML = ''; };
  const ok = () => {
    if (input.value.trim().toUpperCase() === ARES_CODE) {
      ARES.cleared = true;
      diagLog('info', 'Ares access granted');
      msg.textContent = t('ares.granted'); msg.className = 'ag-msg ok';
      setTimeout(() => { close(); setAres(true); }, 450);
    } else {
      diagLog('warn', 'Ares access refused');
      msg.textContent = t('ares.refused'); msg.className = 'ag-msg bad';
      box.classList.remove('shake'); void box.offsetWidth; box.classList.add('shake');
      input.select();
    }
  };
  el.querySelector('.ag-ok').onclick = ok;
  el.querySelector('.ag-cancel').onclick = close;
  input.onkeydown = (e) => { e.stopPropagation(); if (e.key === 'Enter') ok(); if (e.key === 'Escape') close(); };
  setTimeout(() => input.focus(), 30);
}

// ---- Aircraft in the air in the 3D view (asked by P, 21/11/2026) --------------------------------
// MapLibre draws symbols on the ground. On the tilted map each aircraft (own units, air groups, air
// contacts) is drawn at its altitude on a light overlay canvas: a thin faint thread from the ground
// to the symbol, and its name. Positions come from MapLibre's own 3D projection, so the thread and
// the symbol stay on the aircraft whatever the camera. Nothing is cut again into map tiles: the
// cost is a few lines per frame. Off on the flat map and by Options > Display (or View menu).
const STALK = { feats: [[], [], []], tilted: false, canvas: null, icons: new Map(), drawn: false, hits: [] };
function stalksOn() { return OPTS.read('altstalk', '1') === '1'; }
function stalkIcon(key, big) {
  const k = `${key}|${big ? 1 : 0}|${mapTheme().muted ? 1 : 0}`;
  let c = STALK.icons.get(k);
  if (c) return c;
  if (key.startsWith('ntds')) {
    const i = ntdsImage(key);
    const cv = document.createElement('canvas'); cv.width = i.data.width; cv.height = i.data.height;
    cv.getContext('2d').putImageData(i.data, 0, 0);
    c = { cv, w: i.data.width / i.ratio, h: i.data.height / i.ratio };
  } else {
    const cv = new ms.Symbol(key, app6Opts(big ? 26 : 22)).asCanvas();
    c = { cv, w: cv.width, h: cv.height };
  }
  STALK.icons.set(k, c);
  return c;
}
/** Clicks, right-clicks and hovering on an aircraft drawn in the air are passed on to the foot of
 *  its thread, where the map has it: selection, menus and pop-ups work as on the flat map. */
function stalkPointer(map) {
  const box = map.getCanvasContainer(), mine = new WeakSet();
  let press = null;   // offset kept from a press on an aircraft in the air until the button is let go
  const redo = (e, dx, dy) => {
    e.stopImmediatePropagation(); e.preventDefault();
    const ev = new MouseEvent(e.type, { bubbles: true, cancelable: true, clientX: e.clientX + dx, clientY: e.clientY + dy, screenX: e.screenX + dx, screenY: e.screenY + dy,
      button: e.button, buttons: e.buttons, ctrlKey: e.ctrlKey, shiftKey: e.shiftKey, altKey: e.altKey, metaKey: e.metaKey, detail: e.detail });
    mine.add(ev);
    e.target.dispatchEvent(ev);
  };
  const pass = (e) => {
    if (mine.has(e)) return;
    if (press && (e.type === 'mousemove' || e.type === 'mouseup' || e.type === 'click' || e.type === 'dblclick')) {
      const p = press;
      if (e.type === 'click' || e.type === 'dblclick') press = e.type === 'dblclick' ? null : press;
      redo(e, p.dx, p.dy);
      if (e.type === 'click') press = null;
      return;
    }
    if (!STALK.hits.length || (e.type === 'mousemove' && e.buttons)) return;
    const r = box.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top;
    let best = null, bd = Infinity;
    for (const h of STALK.hits) { const d = Math.hypot(h.x - x, h.y - y); if (d <= h.r && d < bd) { best = h; bd = d; } }
    if (!best) return;
    const dx = best.gx - x, dy = best.gy - y;
    if (e.type === 'mousedown') press = { dx, dy };
    redo(e, dx, dy);
  };
  for (const t of ['mousedown', 'mouseup', 'click', 'dblclick', 'contextmenu', 'mousemove']) box.addEventListener(t, pass, true);
  // A press that ends outside the map leaves no offset behind.
  window.addEventListener('mouseup', () => { setTimeout(() => { press = null; }, 0); });
}

function drawStalks(map) {
  let cv = STALK.canvas;
  if (!cv) {
    cv = STALK.canvas = document.createElement('canvas');
    cv.style.cssText = 'position:absolute;left:0;top:0;pointer-events:none;z-index:1';
    map.getCanvasContainer().appendChild(cv);
  }
  const want = STALK.tilted && stalksOn();
  const mc = map.getCanvas(), w = mc.clientWidth, h = mc.clientHeight, dpr = window.devicePixelRatio || 1;
  if (cv.width !== Math.round(w * dpr) || cv.height !== Math.round(h * dpr)) { cv.width = Math.round(w * dpr); cv.height = Math.round(h * dpr); cv.style.width = `${w}px`; cv.style.height = `${h}px`; }
  const g = cv.getContext('2d');
  if (!want) { STALK.hits = []; if (STALK.drawn) { g.clearRect(0, 0, cv.width, cv.height); STALK.drawn = false; } return; }
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  g.clearRect(0, 0, w, h);
  STALK.drawn = true;
  STALK.hits = [];
  // MapLibre 6 keeps the projected camera on map._camera (map.transform is gone): its matrix takes
  // world pixels at an elevation in metres to screen pixels (homogeneous).
  const pc = map._camera && map._camera.projectedCamera, terr = map.terrain, pm = pc && pc.pixelMatrix3D;
  if (!pm || !pc.worldSize) return;
  const ws = pc.worldSize;
  const at = (merc, e) => {
    const x = merc.x * ws, y = merc.y * ws, w = pm[3] * x + pm[7] * y + pm[11] * e + pm[15];
    return { x: (pm[0] * x + pm[4] * y + pm[8] * e + pm[12]) / w, y: (pm[1] * x + pm[5] * y + pm[9] * e + pm[13]) / w, w };
  };
  const z = map.getZoom(), scale = z <= 4 ? 0.35 : z <= 7 ? 0.35 + (z - 4) * 0.25 / 3 : z <= 10 ? 0.6 + (z - 7) * 0.4 / 3 : 1;
  const fscale = z <= 4 ? 0.5 : z <= 7 ? 0.5 + (z - 4) * 0.1 : z <= 10 ? 0.8 + (z - 7) * 0.2 / 3 : 1;
  const sel = new Set(selectionIds());
  const col = (side) => (side === 1 ? 'rgba(255,138,122,' : 'rgba(159,208,255,');
  g.font = '11px "Noto Sans", sans-serif'; g.textAlign = 'center'; g.textBaseline = 'top';
  const boxes = [];
  STALK.feats.forEach((list, kind) => {
    for (const ft of list) {
      const p = ft.properties;
      if (p.up !== 1) continue;
      const [lon, lat] = ft.geometry.coordinates;
      const merc = maplibregl.MercatorCoordinate.fromLngLat([lon, lat]);
      const ge = terr ? terr.getElevationForLngLat(new maplibregl.LngLat(lon, lat), pc.tileZoom) : 0;
      // A point behind the camera comes out of the projection mirrored, in front of the view (P,
      // 23/11/2026: zoomed on tanks, the F-16s far behind showed up in the sky ahead): its
      // homogeneous w is then negative or nil, and it is not drawn.
      const a = at(merc, ge), b = at(merc, ge + p.alt);
      if (a.w <= 0 || b.w <= 0) continue;
      if (b.x < -50 || b.x > w + 50 || b.y < -50 || b.y > h + 50) continue;
      const c = col(p.side);
      g.strokeStyle = `${c}0.45)`; g.lineWidth = 1;
      g.beginPath(); g.moveTo(a.x, a.y); g.lineTo(b.x, b.y); g.stroke();
      g.fillStyle = `${c}0.55)`; g.beginPath(); g.arc(a.x, a.y, 1.6, 0, 2 * Math.PI); g.fill();
      const ic = stalkIcon(p.s, kind === 1), k = kind === 1 ? fscale : scale;
      const iw = ic.w * k, ih = ic.h * k;
      g.drawImage(ic.cv, b.x - iw / 2, b.y - ih / 2, iw, ih);
      STALK.hits.push({ x: b.x, y: b.y, r: Math.max(iw, ih) / 2 + 4, gx: a.x, gy: a.y });
      const id = kind === 0 ? p.id : null;
      if (id != null && sel.has(id)) { g.strokeStyle = TAC().select; g.lineWidth = 2; g.beginPath(); g.arc(b.x, b.y, Math.max(iw, ih) / 2 + 3, 0, 2 * Math.PI); g.stroke(); }
      if (KBD.labels && z >= (kind === 2 ? 7 : kind === 1 ? 6 : 8) && p.n) {
        // Labels do not pile up: one that would cover an earlier one is left out (as on the map).
        const tw = g.measureText(p.n).width, box = [b.x - tw / 2, b.y + ih / 2 + 2, b.x + tw / 2, b.y + ih / 2 + 15];
        if (boxes.some((q) => box[0] < q[2] && box[2] > q[0] && box[1] < q[3] && box[3] > q[1])) continue;
        boxes.push(box);
        g.lineWidth = 3; g.strokeStyle = 'rgba(0,0,0,0.6)'; g.strokeText(p.n, b.x, b.y + ih / 2 + 2);
        g.fillStyle = kind === 2 ? '#ffb3a8' : '#dfe7ee'; g.fillText(p.n, b.x, b.y + ih / 2 + 2);
      }
    }
  });
}
