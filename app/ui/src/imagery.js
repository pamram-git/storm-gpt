// STORM — composed image of a space product (lot P11.4).
//
// The scene is drawn from the map data of the theatre, styled like a satellite picture: land use
// and land cover as textured fills (fields, woods, grass, built-up areas), water, relief shading,
// roads and buildings; then the objects of the product as small shapes at their reported
// positions. The whole picture is blurred to the ground resolution of the shot at the zoom shown,
// turned grey and grainy for a radar and white-hot for an infrared shot by night. Method of the
// P11 prototype (land cover, relief and OpenStreetMap), computed by the interface, never by the
// engine. Annotations (names, error circles) sit above the picture, unblurred.
(function () {
  const tauri = window.__TAURI__;
  let libs = null;
  async function load() {
    if (libs) return libs;
    const ml = await import('./lib/maplibre-gl.mjs');
    ml.setWorkerUrl(new URL('./lib/maplibre-gl-worker.mjs', location.href).href);
    if (!window.pmtiles) throw new Error('pmtiles missing');
    ml.addProtocol('pmtiles', new window.pmtiles.Protocol().tile);
    const geo = await tauri.core.invoke('geo_info');
    libs = { ml, geo };
    return libs;
  }
  const local = (rel) => 'pmtiles://' + tauri.core.convertFileSrc(rel, 'storm');

  /** A tileable noise texture in a colour (canvas → ImageData). */
  function texture(rgb, amp, seed, size = 64, rows = 0) {
    const c = document.createElement('canvas'); c.width = c.height = size;
    const g = c.getContext('2d'); const im = g.createImageData(size, size);
    let s = seed;
    const rnd = () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 4294967296; };
    for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
      const n = (rnd() - 0.5) * amp + (rows ? Math.sin((y / size) * Math.PI * 2 * rows) * amp * 0.25 : 0);
      const i = (y * size + x) * 4;
      im.data[i] = Math.max(0, Math.min(255, rgb[0] + n)); im.data[i + 1] = Math.max(0, Math.min(255, rgb[1] + n)); im.data[i + 2] = Math.max(0, Math.min(255, rgb[2] + n)); im.data[i + 3] = 255;
    }
    return { width: size, height: size, data: im.data };
  }
  // Textures by season (lot P11.4 bis): colour, grain, seed. Snow covers fields, grass and roofs;
  // the woods stay dark with white patches; in autumn the fields are ploughed, in winter bare.
  const BASE_TEX = { tex_built: [[128, 122, 116], 40, 5], tex_water: [[30, 52, 62], 8, 6], tex_bare: [[160, 150, 128], 24, 7], tex_wet: [[70, 88, 66], 24, 8] };
  const SEASON_TEX = {
    summer: { tex_grass: [[104, 122, 68], 26, 1], tex_field: [[150, 146, 92], 22, 2], tex_field2: [[118, 132, 70], 20, 3], tex_forest: [[46, 66, 40], 30, 4] },
    spring: { tex_grass: [[108, 136, 70], 26, 1], tex_field: [[124, 116, 84], 24, 2], tex_field2: [[112, 140, 74], 22, 3], tex_forest: [[52, 78, 46], 30, 4] },
    autumn: { tex_grass: [[128, 126, 82], 26, 1], tex_field: [[128, 104, 78], 26, 2], tex_field2: [[134, 122, 80], 22, 3], tex_forest: [[72, 70, 42], 34, 4] },
    winter: { tex_grass: [[112, 112, 90], 22, 1], tex_field: [[116, 102, 86], 24, 2], tex_field2: [[122, 116, 94], 20, 3], tex_forest: [[40, 52, 40], 30, 4] },
    snow: { tex_grass: [[226, 228, 232], 10, 1], tex_field: [[232, 233, 236], 8, 2], tex_field2: [[222, 225, 229], 10, 3], tex_forest: [[78, 88, 82], 60, 4],
      tex_built: [[196, 196, 200], 30, 5], tex_bare: [[226, 228, 231], 10, 7], tex_wet: [[200, 205, 208], 18, 8], tex_water: [[44, 58, 68], 10, 6] },
  };
  const textures = (p) => ({ ...BASE_TEX, ...SEASON_TEX.summer, ...SEASON_TEX[p.season || 'summer'], ...(p.snow ? SEASON_TEX.snow : {}) });
  const LANDUSE = [
    ['tex_forest', ['forest', 'wood', 'nature_reserve']],
    ['tex_field', ['farmland', 'farmyard', 'allotments']],
    ['tex_field2', ['orchard', 'vineyard', 'meadow', 'grass', 'grassland', 'village_green', 'recreation_ground']],
    ['tex_built', ['residential', 'industrial', 'commercial', 'retail', 'railway', 'garages', 'military', 'naval_base', 'airfield', 'urban_area', 'aerodrome', 'school', 'hospital', 'university', 'college', 'cemetery']],
    ['tex_bare', ['beach', 'sand', 'quarry', 'barren', 'glacier', 'scrub', 'heath', 'bare_rock']],
    ['tex_wet', ['wetland', 'marsh', 'swamp', 'bog']],
  ];

  /** Metres of ground per CSS pixel at a zoom and latitude (512-pixel tiles). */
  const mpp = (z, lat) => 40075016.686 * Math.cos(lat * Math.PI / 180) / (512 * 2 ** z);
  /** A circle as a ring of [lon, lat] (radius m). */
  function ring(lon, lat, r, n = 72) {
    const out = [];
    for (let k = 0; k <= n; k++) { const a = (k / n) * 2 * Math.PI; out.push([lon + (r * Math.sin(a)) / (111320 * Math.cos(lat * Math.PI / 180)), lat + (r * Math.cos(a)) / 110540]); }
    return out;
  }
  /** A rectangle (length × width m, heading rad) centred on a point. */
  function rect(lon, lat, len, wid, hdg) {
    const k = 111320 * Math.cos(lat * Math.PI / 180);
    return [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]].map(([a, b]) => {
      const x = (b * wid) / 2, y = (a * len) / 2;
      const e = x * Math.cos(hdg) + y * Math.sin(hdg), n = -x * Math.sin(hdg) + y * Math.cos(hdg);
      return [lon + e / k, lat + n / 110540];
    });
  }
  const SIZE = { land: [7, 3.4], surface: [70, 11], air: [17, 14] };

  function style(geo, p) {
    const st = { version: 8, glyphs: new URL('fonts/{fontstack}/{range}.pbf', location.href).href, sources: {}, layers: [
      { id: 'bg', type: 'background', paint: { 'background-pattern': 'tex_water' } }] };
    if (geo.vector) {
      st.sources.pm = { type: 'vector', url: local(geo.vector) };
      st.layers.push({ id: 'earth', type: 'fill', source: 'pm', 'source-layer': 'earth', paint: { 'fill-pattern': 'tex_grass' } });
    }
    // ESA WorldCover land cover (tiles of the theatre, 10 m classes): the fields, woods and towns
    // the vector data does not draw, blended over the base texture; greyed and lightened by the
    // season and the snow.
    if (geo.landcover) {
      st.sources.lc = { type: 'raster', url: local(geo.landcover), tileSize: 256 };
      const snow = p && p.snow, bare = p && (p.season === 'winter' || p.season === 'autumn');
      st.layers.push({ id: 'landcover', type: 'raster', source: 'lc', paint: { 'raster-opacity': snow ? 0.35 : 0.6, 'raster-resampling': 'linear',
        'raster-saturation': snow ? -1 : bare ? -0.45 : -0.1, 'raster-brightness-min': snow ? 0.75 : 0, 'raster-contrast': 0.1 } });
    }
    if (geo.vector) {
      for (const [tex, kinds] of LANDUSE) {
        st.layers.push({ id: `lc_${tex}`, type: 'fill', source: 'pm', 'source-layer': 'landcover', filter: ['in', ['get', 'kind'], ['literal', kinds]], paint: { 'fill-pattern': tex } });
      }
      for (const [tex, kinds] of LANDUSE) {
        st.layers.push({ id: `lu_${tex}`, type: 'fill', source: 'pm', 'source-layer': 'landuse', filter: ['in', ['get', 'kind'], ['literal', kinds]], paint: { 'fill-pattern': tex, 'fill-opacity': 0.85 } });
      }
      st.layers.push({ id: 'water', type: 'fill', source: 'pm', 'source-layer': 'water', paint: { 'fill-pattern': 'tex_water' } });
    }
    if (geo.elevation) {
      st.sources.dem = { type: 'raster-dem', url: local(geo.elevation), encoding: 'terrarium', tileSize: 256 };
      st.layers.push({ id: 'shade', type: 'hillshade', source: 'dem', paint: { 'hillshade-exaggeration': 0.45, 'hillshade-shadow-color': '#1a1d14', 'hillshade-highlight-color': '#e8e4d0', 'hillshade-illumination-direction': 315 } });
    }
    if (geo.vector) {
      const w = (a, b) => ['interpolate', ['exponential', 2], ['zoom'], 10, a, 18, b];
      st.layers.push(
        { id: 'roads_minor', type: 'line', source: 'pm', 'source-layer': 'roads', filter: ['in', ['get', 'kind'], ['literal', ['minor_road', 'other', 'path']]], paint: { 'line-color': '#b7ad98', 'line-opacity': 0.55, 'line-width': w(0.2, 14) } },
        { id: 'roads_major', type: 'line', source: 'pm', 'source-layer': 'roads', filter: ['in', ['get', 'kind'], ['literal', ['highway', 'major_road', 'medium_road']]], paint: { 'line-color': '#c9c3b6', 'line-opacity': 0.8, 'line-width': w(0.5, 30) } },
        { id: 'rail', type: 'line', source: 'pm', 'source-layer': 'roads', filter: ['==', ['get', 'kind'], 'rail'], paint: { 'line-color': '#6b655c', 'line-width': w(0.3, 8) } },
        { id: 'buildings', type: 'fill', source: 'pm', 'source-layer': 'buildings', paint: { 'fill-color': ['match', ['%', ['to-number', ['get', 'height'], 0], 3], 0, '#9a6e5c', 1, '#8d8a86', '#a9a39a'], 'fill-outline-color': '#3e3a35' } });
    }
    return st;
  }

  /** Mounts the picture of product `p` in element `el`; returns the clean-up. */
  function mount(el, p, notes) {
    let map = null, dead = false;
    const markers = [];
    el.textContent = '';
    if (p.outcome !== 'ok') { el.innerHTML = `<div class="fog">${t('intel.' + p.outcome + '_long')}</div>`; return () => { el.textContent = ''; }; }
    load().then(({ ml, geo }) => {
      if (dead) return;
      const R = Math.max(500, p.radius_km * 1000);
      const dLat = (R * 1.15) / 110540, dLon = (R * 1.15) / (111320 * Math.cos(p.lat * Math.PI / 180));
      const bounds = [[p.lon - dLon, p.lat - dLat], [p.lon + dLon, p.lat + dLat]];
      // Never closer than a sixth of the resolution per pixel: nothing more to see.
      const zmax = Math.min(18, Math.log2(40075016.686 * Math.cos(p.lat * Math.PI / 180) / (512 * Math.max(0.05, p.resolution / 6))));
      map = new ml.Map({ container: el, style: { version: 8, sources: {}, layers: [] }, bounds, maxBounds: [[bounds[0][0] - dLon, bounds[0][1] - dLat], [bounds[1][0] + dLon, bounds[1][1] + dLat]],
        maxZoom: zmax, attributionControl: false, dragRotate: false, pitchWithRotate: false, preserveDrawingBuffer: false });
      window.STORM_IMAGERY.map = map;
      map.on('load', () => {
        for (const [k, [rgb, amp, seed, rows]] of Object.entries(textures(p))) if (!map.hasImage(k)) map.addImage(k, texture(rgb, amp, seed, 64, rows || 0));
        const s = style(geo, p);
        for (const [k, src] of Object.entries(s.sources)) map.addSource(k, src);
        for (const l of s.layers) map.addLayer(l);
        // Objects as shapes: dark by day, bright on a radar or infrared picture.
        const bright = p.sensor === 'radar' || p.night;
        const shapes = p.objects.map((o, k) => {
          const [len, wid] = SIZE[o.domain] || SIZE.land;
          const hdg = ((Math.abs(Math.sin(o.lat * 1e4 + k)) * 1e4) % 360) * Math.PI / 180;
          return { type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [rect(o.lon, o.lat, len, wid, hdg)] } };
        });
        map.addSource('obj', { type: 'geojson', data: { type: 'FeatureCollection', features: shapes } });
        map.addLayer({ id: 'obj', type: 'fill', source: 'obj', paint: { 'fill-color': bright ? '#ffffff' : '#262a20', 'fill-outline-color': bright ? '#ffffff' : '#d8d4c4' } });
        // Outside the scene: black. A square three scenes wide around it, not the whole world:
        // a world-wide polygon with a small hole broke into black slivers at close zoom (P, 28/11/2026).
        const kx = 111320 * Math.cos(p.lat * Math.PI / 180), D = 3 * R;
        const square = [[p.lon - D / kx, p.lat - D / 110540], [p.lon + D / kx, p.lat - D / 110540], [p.lon + D / kx, p.lat + D / 110540], [p.lon - D / kx, p.lat + D / 110540], [p.lon - D / kx, p.lat - D / 110540]];
        map.addSource('mask', { type: 'geojson', tolerance: 0, data: { type: 'Feature', properties: {}, geometry: { type: 'Polygon', coordinates: [square, ring(p.lon, p.lat, R, 180).reverse()] } } });
        map.addLayer({ id: 'mask', type: 'fill', source: 'mask', paint: { 'fill-color': '#000', 'fill-opacity': 0.88 } });
        filter();
      });
      const filter = () => {
        if (!map) return;
        const px = p.resolution / mpp(map.getZoom(), p.lat);
        const blur = px > 0.6 ? Math.min(12, 0.5 * px) : 0;
        const base = p.sensor === 'radar' ? 'grayscale(1) contrast(1.55) brightness(0.85)' : p.night ? 'grayscale(1) brightness(0.55) contrast(1.5)' : 'saturate(0.8) contrast(1.05)';
        map.getCanvas().style.filter = `${base}${blur ? ` blur(${blur.toFixed(1)}px)` : ''}`;
      };
      // Names only once the objects stand apart (zoom 15 and closer); the rings always.
      const names = () => { if (map) el.classList.toggle('far', map.getZoom() < 15); };
      map.on('zoom', () => { filter(); names(); });
      names();
      if (notes) {
        for (const o of p.objects) {
          const d = document.createElement('div');
          d.className = `obj-note ${o.class}`;
          d.title = `${o.label} · ${t(`intel.cls.${o.class}`)} · ±${Math.round(o.error_m)} m`;
          d.innerHTML = `<i></i><span>${o.label.replace(/[&<>"]/g, '')}</span>`;
          markers.push(new ml.Marker({ element: d, anchor: 'left' }).setLngLat([o.lon, o.lat]).addTo(map));
        }
      }
    }).catch((e) => { el.innerHTML = `<div class="fog">${t('intel.no_image')}<br/><small>${String(e).replace(/[&<>"]/g, '')}</small></div>`; });
    return () => { dead = true; for (const m of markers) m.remove(); if (map) map.remove(); map = null; el.textContent = ''; };
  }
  window.STORM_IMAGERY = { mount };
})();
