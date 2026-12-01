// STORM — weather on the map (lot P15, P 30/11/2026): the continuous field computed by the engine,
// drawn like a weather radar (precipitation by intensity, rain and snow apart), a cloud veil, fog,
// wind barbs and fronts with their symbols, instead of the uniform rectangles of P3.6. Each of the
// four layers can be switched off (View › Weather); the Weather button switches them all. Hovering
// the map shows the conditions under the pointer.
// P15.4 (smooth motion): the field comes in layers, a still one and one per drift velocity; between
// two fields the moving layers and the fronts slide at their velocity at the frame rate, following
// the simulated clock, so weather systems glide instead of jumping at each update.
const WXF = {
  SUBS: ['precip', 'cloud', 'wind', 'fronts'],
  LAYERS: { precip: ['wx_field'], cloud: ['wx_field'], wind: ['wx_barbs'], fronts: ['wx_front_next', 'wx_front_next_label', 'wx_front_line', 'wx_front_dash', 'wx_front_sym', 'wx_front_label'] },
  sub: {}, data: null, bbox: null, busy: false, wantAt: 0, lastTick: -1, canvases: [], fieldIds: ['wx_field'], before: null,
  clk: { tick: 0, wall: 0, rate: 0 }, anim: 0, frontAt: 0,
  tip: null, tipTimer: null,

  init() {
    for (const k of this.SUBS) {
      try { this.sub[k] = localStorage.getItem(`storm.wx.${k}`) !== '0'; } catch { this.sub[k] = true; }
    }
  },

  /** Palette of the current map theme: bright on the coloured maps, muted on graphite, dark ink on day maps. */
  pal() {
    const th = (typeof mapTheme === 'function' && mapTheme()) || {}, muted = !!th.muted, light = th.base === 'light';
    return {
      rain: muted ? ['#5b8cbf', '#7fa67a', '#c9a35a', '#c9705f'] : ['#4aa3ff', '#3ddc84', '#ffd23f', '#ff4a4a'],
      snow: muted ? ['#9fb0c4', '#dfe1e4', '#a79cc4'] : ['#cfe3ff', '#ffffff', '#c7a8ff'],
      cloud: light ? '#6b7480' : '#8a929c', fog: light ? '#f2f3f5' : '#cfd3d8',
      cold: muted ? '#86a6bf' : '#4aa3ff', warm: muted ? '#c9705f' : '#ff4a4a', occluded: muted ? '#a79cc4' : '#c792ea',
      barb: light ? '#3a4048' : muted ? '#a6abb1' : '#e6f1ff',
      text: (th.weather && th.weather.text) || '#c6c9cd', halo: (th.weather && th.weather.halo) || '#16181b',
    };
  },

  visible(k) { return ENV.weather && this.sub[k]; },

  /** Layers, sources and icons; called with the other environment layers, after every style change. */
  add(map, before) {
    if (map.getSource('wx_field')) return;
    this.icons(map);
    this.before = before;
    this.fieldIds = ['wx_field'];
    this.addField(map, 'wx_field', before);
    map.addSource('wx_barbs', { type: 'geojson', data: this.barbFeatures() });
    map.addSource('wx_fronts', { type: 'geojson', data: this.frontFeatures() });
    const v = (k) => (this.visible(k) ? 'visible' : 'none'), p = this.pal();
    map.addLayer({ id: 'wx_barbs', type: 'symbol', source: 'wx_barbs', layout: { visibility: v('wind'), 'icon-image': ['get', 'icon'],
      'icon-rotate': ['get', 'from'], 'icon-rotation-alignment': 'map', 'icon-anchor': 'bottom', 'icon-allow-overlap': true, 'icon-ignore-placement': true },
      paint: { 'icon-opacity': 0.7 } }, before);
    // Forecast position of each moving front (+3 h, thin dashes), as on a prognostic chart: the
    // motion stays readable at theatre scale, where 20 kt is a few pixels a minute (P, 01/12/2026).
    const now = ['!=', ['get', 'next'], true];
    map.addLayer({ id: 'wx_front_next', type: 'line', source: 'wx_fronts', filter: ['==', ['get', 'next'], true], layout: { visibility: v('fronts'), 'line-join': 'round' },
      paint: { 'line-color': ['get', 'c'], 'line-width': 1.2, 'line-opacity': 0.6, 'line-dasharray': [2, 3] } }, before);
    map.addLayer({ id: 'wx_front_next_label', type: 'symbol', source: 'wx_fronts', filter: ['==', ['get', 'next'], true], layout: { visibility: v('fronts'),
      'symbol-placement': 'line-center', 'text-field': ['get', 'label'], 'text-font': ['Noto Sans Regular'], 'text-size': 10, 'text-keep-upright': true },
      paint: { 'text-color': p.text, 'text-halo-color': p.halo, 'text-halo-width': 1.2, 'text-opacity': 0.7 } }, before);
    map.addLayer({ id: 'wx_front_line', type: 'line', source: 'wx_fronts', filter: now, layout: { visibility: v('fronts'), 'line-join': 'round', 'line-cap': 'round' },
      paint: { 'line-color': ['get', 'c'], 'line-width': 2 } }, before);
    map.addLayer({ id: 'wx_front_dash', type: 'line', source: 'wx_fronts', filter: ['all', now, ['==', ['get', 'kind'], 'stationary']], layout: { visibility: v('fronts') },
      paint: { 'line-color': p.warm, 'line-width': 2, 'line-dasharray': [3, 3] } }, before);
    map.addLayer({ id: 'wx_front_sym', type: 'symbol', source: 'wx_fronts', filter: now, layout: { visibility: v('fronts'), 'symbol-placement': 'line',
      'symbol-spacing': 70, 'icon-image': ['concat', 'wxf-', ['get', 'kind']], 'icon-rotation-alignment': 'map', 'icon-keep-upright': false,
      'icon-allow-overlap': true, 'icon-ignore-placement': true } }, before);
    map.addLayer({ id: 'wx_front_label', type: 'symbol', source: 'wx_fronts', filter: now, layout: { visibility: v('fronts'), 'symbol-placement': 'line-center',
      'text-field': ['get', 'label'], 'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.3], 'text-keep-upright': true },
      paint: { 'text-color': p.text, 'text-halo-color': p.halo, 'text-halo-width': 1.2 } }, before);
    this.draw(map);
  },

  /** One raster layer of the field (the still one, or one per moving group). */
  addField(map, id, before) {
    const c = this.bbox || [10, 53, 30, 61];
    map.addSource(id, { type: 'image', url: 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==',
      coordinates: [[c[0], c[3]], [c[2], c[3]], [c[2], c[1]], [c[0], c[1]]] });
    map.addLayer({ id, type: 'raster', source: id, layout: { visibility: (this.visible('precip') || this.visible('cloud')) ? 'visible' : 'none' },
      paint: { 'raster-opacity': 1, 'raster-fade-duration': 0, 'raster-resampling': 'linear' } }, before);
  },

  /** As many raster layers as the field has, the moving ones above the still one. */
  fitFields(map) {
    const n = (this.data && this.data.layers.length) || 1;
    while (this.fieldIds.length < n) {
      const id = `wx_field_${this.fieldIds.length}`;
      if (!map.getSource(id)) this.addField(map, id, map.getLayer('wx_barbs') ? 'wx_barbs' : this.before);
      this.fieldIds.push(id);
    }
    // Layers beyond the field's count are emptied rather than removed (no flicker if they return).
    for (let i = n; i < this.fieldIds.length; i++) if (map.getLayer(this.fieldIds[i])) map.setLayoutProperty(this.fieldIds[i], 'visibility', 'none');
  },

  /** Simulated clock seen by the map: tick and rate (ticks per ms) from the environment polls. */
  clock(tick) {
    const now = performance.now(), c = this.clk;
    if (c.wall && now > c.wall) {
      const r = Math.max(0, (tick - c.tick) / (now - c.wall));
      c.rate = tick === c.tick ? 0 : (c.rate ? 0.5 * c.rate + 0.5 * r : r);
    }
    c.tick = tick; c.wall = now;
  },

  /** Estimated simulated tick now, never more than 2 s of wall time beyond the last poll. */
  tickNow() {
    const c = this.clk;
    return c.tick + c.rate * Math.min(2000, performance.now() - c.wall);
  },

  /** A [lon, lat] point slid by a velocity (m/s east, north) for dt seconds, as the engine does. */
  slide(p, east, north, dt) {
    const R = 6371008.8, la = p[1] + north * dt / R * 180 / Math.PI;
    return [p[0] + east * dt / (R * Math.cos(la * Math.PI / 180)) * 180 / Math.PI, la];
  },

  /** Frame loop: slides the moving layers and fronts while some weather moves. */
  animate(map) {
    if (this.anim) return;
    let last = 0;
    const step = (now) => {
      this.anim = 0;
      const d = this.data;
      const moving = d && ENV.weather && (d.layers.some((l) => l.east || l.north) || d.fronts.some((f) => f.east || f.north));
      if (!moving) return;
      this.anim = requestAnimationFrame(step);
      if (now - last < 33) return;            // about 30 frames per second
      last = now;
      const dt = Math.max(0, (this.tickNow() - d.tick) * 0.01);
      const c = this.bbox, corners = [[c[0], c[3]], [c[2], c[3]], [c[2], c[1]], [c[0], c[1]]];
      d.layers.forEach((l, i) => {
        if (!(l.east || l.north) || i >= this.fieldIds.length) return;
        const src = map.getSource(this.fieldIds[i]);
        if (src && src.setCoordinates) src.setCoordinates(corners.map((p) => this.slide(p, l.east, l.north, dt)));
      });
      // Fronts: their GeoJSON is rebuilt less often (about 10 times a second).
      if (now - this.frontAt > 100 && d.fronts.some((f) => f.east || f.north)) {
        this.frontAt = now;
        const src = map.getSource('wx_fronts');
        if (src) src.setData(this.frontFeatures(dt));
      }
    };
    this.anim = requestAnimationFrame(step);
  },

  /** Wind barbs (5 kt steps up to 100 kt) and front symbols, drawn on canvases. */
  icons(map) {
    const p = this.pal(), R = 2;
    const make = (w, h, paint) => {
      const c = document.createElement('canvas');
      c.width = w * R; c.height = h * R;
      const g = c.getContext('2d');
      g.scale(R, R); g.lineCap = 'round'; g.lineJoin = 'round';
      paint(g);
      return g.getImageData(0, 0, w * R, h * R);
    };
    for (let n = 0; n <= 20; n++) {
      const name = `wxb-${n}`;
      if (map.hasImage(name)) continue;
      map.addImage(name, make(24, 44, (g) => {
        g.strokeStyle = p.barb; g.fillStyle = p.barb; g.lineWidth = 1.4;
        if (n === 0) { g.beginPath(); g.arc(12, 38, 4, 0, 2 * Math.PI); g.stroke(); return; }
        // Staff from the station (bottom) towards where the wind comes from (up before rotation);
        // feathers on the right of the staff, as in the northern hemisphere.
        g.beginPath(); g.moveTo(12, 42); g.lineTo(12, 4); g.stroke();
        g.beginPath(); g.arc(12, 42, 1.6, 0, 2 * Math.PI); g.fill();
        let kt = n * 5, y = 4;
        while (kt >= 50) { g.beginPath(); g.moveTo(12, y); g.lineTo(21, y - 2); g.lineTo(12, y + 5); g.closePath(); g.fill(); y += 7; kt -= 50; }
        if (n * 5 < 10 && kt === 5) y += 4;      // a lone half feather stands off the end of the staff
        while (kt >= 10) { g.beginPath(); g.moveTo(12, y); g.lineTo(21, y - 5); g.stroke(); y += 4; kt -= 10; }
        if (kt >= 5) { g.beginPath(); g.moveTo(12, y); g.lineTo(16.5, y - 2.5); g.stroke(); }
      }), { pixelRatio: R });
    }
    // Front symbols: the line runs left to right through the middle; the side the front moves
    // towards is up.
    const tri = (g, x, up, col) => { g.fillStyle = col; g.beginPath(); g.moveTo(x - 6.5, 14); g.lineTo(x + 6.5, 14); g.lineTo(x, up ? 3 : 25); g.closePath(); g.fill(); };
    const half = (g, x, up, col) => { g.fillStyle = col; g.beginPath(); g.arc(x, 14, 6.5, up ? Math.PI : 0, up ? 2 * Math.PI : Math.PI); g.closePath(); g.fill(); };
    const fronts = {
      cold: (g) => tri(g, 14, true, p.cold),
      warm: (g) => half(g, 14, true, p.warm),
      occluded: (g) => { tri(g, 8, true, p.occluded); half(g, 24, true, p.occluded); },
      stationary: (g) => { tri(g, 8, false, p.cold); half(g, 24, true, p.warm); },
    };
    for (const [k, f] of Object.entries(fronts)) if (!map.hasImage(`wxf-${k}`)) map.addImage(`wxf-${k}`, make(k === 'occluded' || k === 'stationary' ? 32 : 28, 28, f), { pixelRatio: R });
  },

  barbFeatures() {
    const b = (this.data && this.data.barbs) || [];
    return { type: 'FeatureCollection', features: b.map(([lon, lat, from, kt]) => ({ type: 'Feature',
      properties: { icon: `wxb-${kt < 2.5 ? 0 : Math.min(20, Math.max(1, Math.round(kt / 5)))}`, from }, geometry: { type: 'Point', coordinates: [lon, lat] } })) };
  },

  frontFeatures(dt = 0) {
    const f = (this.data && this.data.fronts) || [], p = this.pal();
    const NEXT_S = 3 * 3600;
    return { type: 'FeatureCollection', features: f.flatMap((x) => {
      const move = x.to != null ? ` · ${t('wx.moving', String(Math.round(x.to) % 360).padStart(3, '0'), Math.round(x.kt))}` : '';
      const c = x.kind === 'stationary' ? p.cold : p[x.kind], moving = x.east || x.north;
      const out = [{ type: 'Feature', properties: { kind: x.kind, c, label: `${x.name} (${t(`wx.front.${x.kind}`)})${move}` },
        geometry: { type: 'LineString', coordinates: dt && moving ? x.line.map((q) => this.slide(q, x.east, x.north, dt)) : x.line } }];
      if (moving) out.push({ type: 'Feature', properties: { kind: x.kind, c, next: true, label: t('wx.next', '3') },
        geometry: { type: 'LineString', coordinates: x.line.map((q) => this.slide(q, x.east, x.north, dt + NEXT_S)) } });
      return out;
    }) };
  },

  /** Image of one layer: cloud veil, then fog, then precipitation by intensity (radar colours). */
  paint(i) {
    const d0 = this.data;
    if (!d0) return null;
    const d = d0.layers[i];
    const c = this.canvases[i] || (this.canvases[i] = document.createElement('canvas'));
    c.width = d0.nx; c.height = d0.ny;
    const g = c.getContext('2d'), img = g.createImageData(d0.nx, d0.ny), p = this.pal();
    const rgb = (h) => [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16)];
    const ramp = (cols, x) => {
      const s = x * (cols.length - 1), i = Math.min(cols.length - 2, Math.floor(s)), k = s - i, a = rgb(cols[i]), b = rgb(cols[i + 1]);
      return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
    };
    const cl = rgb(p.cloud), fg = rgb(p.fog), showP = this.visible('precip'), showC = this.visible('cloud');
    for (let k = 0; k < d0.nx * d0.ny; k++) {
      let r = 0, gg = 0, b = 0, a = 0;
      const over = (col, al) => { const na = al + a * (1 - al); if (na <= 0) return; r = (col[0] * al + r * a * (1 - al)) / na; gg = (col[1] * al + gg * a * (1 - al)) / na; b = (col[2] * al + b * a * (1 - al)) / na; a = na; };
      if (showC) {
        // Scattered cloud (below 3/8) is not drawn: the veil marks broken and overcast skies.
        const cc = (d.cloud[k] / 255 - 0.35) / 0.65;
        if (cc > 0) over(cl, 0.28 * cc * cc * (3 - 2 * cc));
        const f = d.fog[k] / 255;
        if (f > 0.15) over(fg, 0.45 * (f - 0.15) / 0.85);
      }
      const pr = d.precip[k];
      if (showP && (pr & 127) > 0) {
        const x = (pr & 127) / 127, snow = pr >= 128;
        // Intensity on a square-root scale: 0.1 mm/h is faint, 16 mm/h is the top colour.
        // Opacity grows from nothing with the intensity: light rain fades into dry air, no outline.
        over(ramp(snow ? p.snow : p.rain, x), Math.min(0.85, 1.1 * x));
      }
      img.data[4 * k] = r; img.data[4 * k + 1] = gg; img.data[4 * k + 2] = b; img.data[4 * k + 3] = Math.round(a * 255);
    }
    g.putImageData(img, 0, 0);
    return c;
  },

  draw(map) {
    if (!map.getSource('wx_field') || !this.data || !this.bbox) return;
    this.fitFields(map);
    const d = this.data, c = this.bbox, corners = [[c[0], c[3]], [c[2], c[3]], [c[2], c[1]], [c[0], c[1]]];
    const dt = Math.max(0, (this.tickNow() - d.tick) * 0.01), on = this.visible('precip') || this.visible('cloud');
    d.layers.forEach((l, i) => {
      const src = map.getSource(this.fieldIds[i]);
      if (!src) return;
      src.updateImage({ url: this.paint(i).toDataURL(), coordinates: (l.east || l.north) ? corners.map((p) => this.slide(p, l.east, l.north, dt)) : corners });
      if (map.getLayer(this.fieldIds[i])) map.setLayoutProperty(this.fieldIds[i], 'visibility', on ? 'visible' : 'none');
    });
    const b = map.getSource('wx_barbs'), f = map.getSource('wx_fronts');
    if (b) b.setData(this.barbFeatures());
    if (f) f.setData(this.frontFeatures(dt));
    this.animate(map);
  },

  /** Ask the engine for the field over the view (a little wider), at most every 1.5 s. */
  async refresh(map, tick) {
    if (!ENV.weather || this.busy) return;
    const now = Date.now();
    if (tick === this.lastTick && this.wantAt === 0) return;
    if (now - (this.doneAt || 0) < 1500 && this.wantAt === 0) return;
    this.busy = true; this.wantAt = 0;
    try {
      const b = map.getBounds(), cv = map.getCanvas(), w = cv.clientWidth || 1200, h = cv.clientHeight || 800;
      // A quarter of the view around it, so that panning does not show the edge before the next field.
      const dx = (b.getEast() - b.getWest()) * 0.25, dy = (b.getNorth() - b.getSouth()) * 0.25;
      const box = [Math.max(-180, b.getWest() - dx), Math.max(-80, b.getSouth() - dy), Math.min(180, b.getEast() + dx), Math.min(80, b.getNorth() + dy)];
      // About one cell per 4 screen pixels over the view and its margin (smooth edges once interpolated).
      const nx = Math.max(60, Math.min(400, Math.round(1.5 * w / 4))), ny = Math.max(40, Math.min(400, Math.round(nx * h / w)));
      const bx = Math.max(2, Math.round(w / 95)), by = Math.max(2, Math.round(h / 95));
      const d = await tauri.core.invoke('sim_weather', { lon0: box[0], lat0: box[1], lon1: box[2], lat1: box[3], nx, ny, bx, by });
      this.data = d; this.bbox = box; this.lastTick = tick;
      this.draw(map);
    } catch (e) { report('weather', e); }
    this.busy = false; this.doneAt = Date.now();
  },

  /** Show or hide every weather layer (Weather button). */
  apply(map) {
    for (const k of ['wind', 'fronts']) for (const l of this.LAYERS[k]) if (map.getLayer(l)) map.setLayoutProperty(l, 'visibility', this.visible(k) ? 'visible' : 'none');
    const n = (this.data && this.data.layers.length) || 1, on = this.visible('precip') || this.visible('cloud');
    this.fieldIds.forEach((l, i) => { if (map.getLayer(l)) map.setLayoutProperty(l, 'visibility', on && i < n ? 'visible' : 'none'); });
    if (ENV.weather) { this.wantAt = Date.now(); this.draw(map); this.refresh(map, this.lastTick); }
  },

  toggleSub(map, k) {
    this.sub[k] = !this.sub[k];
    try { localStorage.setItem(`storm.wx.${k}`, this.sub[k] ? '1' : '0'); } catch { /* storage unavailable */ }
    this.apply(map);
  },

  /** Conditions under the pointer, after it rests 400 ms on the map. */
  hover(map, e) {
    clearTimeout(this.tipTimer);
    if (this.tip) this.tip.hidden = true;
    if (!ENV.weather || !e) return;
    this.tipTimer = setTimeout(async () => {
      try {
        if (map.queryRenderedFeatures(e.point, { layers: ['units', 'contacts'].filter((l) => map.getLayer(l)) }).length) return;
        const v = await tauri.core.invoke('sim_env', { lat: e.lngLat.lat, lon: e.lngLat.lng });
        const parts = [];
        if (v.precip) parts.push(`${v.precip} ${fmtNum(v.precip_rate, v.precip_rate < 10 ? 1 : 0)} mm/h`);
        parts.push(v.visibility >= 10000 ? t('env.vis', '10+') : t('env.vis', fmtNum(v.visibility / 1000, v.visibility < 2000 ? 1 : 0)));
        parts.push(t('env.clouds', Math.round(v.cloud_cover * 8)));
        parts.push(v.wind_speed > 0.2 ? t('env.wind', String(Math.round(v.wind_from) % 360).padStart(3, '0'), Math.round(v.wind_speed * 1.94384)) : t('env.calm'));
        if (!v.here.length && !v.precip && v.cloud_cover < 0.5 && v.visibility >= 5000) return;
        if (!this.tip) { this.tip = document.createElement('div'); this.tip.id = 'wxtip'; document.body.appendChild(this.tip); }
        this.tip.innerHTML = (v.here.length ? `<b>${escHtml(v.here.join(' · '))}</b><br>` : '') + escHtml(parts.join(' · '));
        const r = map.getCanvas().getBoundingClientRect();
        this.tip.style.left = `${r.left + e.point.x + 16}px`; this.tip.style.top = `${r.top + e.point.y + 16}px`;
        this.tip.hidden = false;
      } catch { /* engine busy: no tip */ }
    }, 400);
  },

  /** Legend rows for what is drawn now (the raster cannot be queried like the vector layers). */
  legendRows(swatch) {
    const d = this.data, rows = [];
    if (!d || !ENV.weather) return rows;
    const p = this.pal(), grad = (cols, op) => `<svg width="44" height="12"><defs><linearGradient id="g${cols[0].slice(1)}">${cols.map((c, i) => `<stop offset="${i / (cols.length - 1)}" stop-color="${c}"/>`).join('')}</linearGradient></defs><rect x="1" y="1" width="42" height="10" fill="url(#g${cols[0].slice(1)})" fill-opacity="${op}"/></svg>`;
    let rain = false, snow = false, cloud = false, fog = false;
    for (const l of d.layers) for (let k = 0; k < l.precip.length; k++) {
      const pr = l.precip[k];
      if (pr & 127) { if (pr >= 128) snow = true; else rain = true; }
      if (l.cloud[k] > 128) cloud = true;
      if (l.fog[k] > 90) fog = true;
    }
    if (this.visible('precip') && rain) rows.push(`<div>${grad(p.rain, 0.8)} ${escHtml(t('lg.wx_rain'))}</div>`);
    if (this.visible('precip') && snow) rows.push(`<div>${grad(p.snow, 0.8)} ${escHtml(t('lg.wx_snow'))}</div>`);
    if (this.visible('cloud') && cloud) rows.push(`<div>${swatch('fill', p.cloud)} ${escHtml(t('lg.wx_cloud'))}</div>`);
    if (this.visible('cloud') && fog) rows.push(`<div>${swatch('fill', p.fog)} ${escHtml(t('lg.wx_fog'))}</div>`);
    if (this.visible('wind') && d.barbs.length) rows.push(`<div><svg width="22" height="12"><line x1="2" y1="10" x2="20" y2="10" stroke="${p.barb}" stroke-width="1.4"/><line x1="20" y1="10" x2="16" y2="2" stroke="${p.barb}" stroke-width="1.4"/><line x1="16" y1="10" x2="12" y2="2" stroke="${p.barb}" stroke-width="1.4"/></svg> ${escHtml(t('lg.wx_wind'))}</div>`);
    if (this.visible('fronts')) {
      const kinds = [...new Set(d.fronts.map((f) => f.kind))];
      for (const k of kinds) rows.push(`<div>${swatch('line', k === 'stationary' ? p.cold : p[k])} ${escHtml(t(`lg.wx_front_${k}`))}</div>`);
      if (d.fronts.some((f) => f.east || f.north)) rows.push(`<div><svg width="22" height="12"><line x1="1" y1="6" x2="21" y2="6" stroke="${p.text}" stroke-opacity="0.6" stroke-width="1.2" stroke-dasharray="2.4 3.6"/></svg> ${escHtml(t('lg.wx_front_next'))}</div>`);
    }
    return rows;
  },
};
WXF.init();
