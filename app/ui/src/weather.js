// STORM — weather on the map (lot P15, P 30/11/2026): the continuous field computed by the engine,
// drawn like a weather radar (precipitation by intensity, rain and snow apart), a cloud veil, fog,
// wind barbs and fronts with their symbols, instead of the uniform rectangles of P3.6. Each of the
// four layers can be switched off (View › Weather); the Weather button switches them all. Hovering
// the map shows the conditions under the pointer.
const WXF = {
  SUBS: ['precip', 'cloud', 'wind', 'fronts'],
  LAYERS: { precip: ['wx_field'], cloud: ['wx_field'], wind: ['wx_barbs'], fronts: ['wx_front_line', 'wx_front_dash', 'wx_front_sym', 'wx_front_label'] },
  sub: {}, data: null, bbox: null, busy: false, wantAt: 0, lastTick: -1, canvas: document.createElement('canvas'),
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
    const c = this.bbox || [10, 53, 30, 61];
    map.addSource('wx_field', { type: 'image', url: this.canvas.width ? this.canvas.toDataURL() : 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==',
      coordinates: [[c[0], c[3]], [c[2], c[3]], [c[2], c[1]], [c[0], c[1]]] });
    map.addSource('wx_barbs', { type: 'geojson', data: this.barbFeatures() });
    map.addSource('wx_fronts', { type: 'geojson', data: this.frontFeatures() });
    const v = (k) => (this.visible(k) ? 'visible' : 'none'), p = this.pal();
    map.addLayer({ id: 'wx_field', type: 'raster', source: 'wx_field', layout: { visibility: (this.visible('precip') || this.visible('cloud')) ? 'visible' : 'none' },
      paint: { 'raster-opacity': 1, 'raster-fade-duration': 0, 'raster-resampling': 'linear' } }, before);
    map.addLayer({ id: 'wx_barbs', type: 'symbol', source: 'wx_barbs', layout: { visibility: v('wind'), 'icon-image': ['get', 'icon'],
      'icon-rotate': ['get', 'from'], 'icon-rotation-alignment': 'map', 'icon-anchor': 'bottom', 'icon-allow-overlap': true, 'icon-ignore-placement': true },
      paint: { 'icon-opacity': 0.7 } }, before);
    map.addLayer({ id: 'wx_front_line', type: 'line', source: 'wx_fronts', layout: { visibility: v('fronts'), 'line-join': 'round', 'line-cap': 'round' },
      paint: { 'line-color': ['get', 'c'], 'line-width': 2 } }, before);
    map.addLayer({ id: 'wx_front_dash', type: 'line', source: 'wx_fronts', filter: ['==', ['get', 'kind'], 'stationary'], layout: { visibility: v('fronts') },
      paint: { 'line-color': p.warm, 'line-width': 2, 'line-dasharray': [3, 3] } }, before);
    map.addLayer({ id: 'wx_front_sym', type: 'symbol', source: 'wx_fronts', layout: { visibility: v('fronts'), 'symbol-placement': 'line',
      'symbol-spacing': 70, 'icon-image': ['concat', 'wxf-', ['get', 'kind']], 'icon-rotation-alignment': 'map', 'icon-keep-upright': false,
      'icon-allow-overlap': true, 'icon-ignore-placement': true } }, before);
    map.addLayer({ id: 'wx_front_label', type: 'symbol', source: 'wx_fronts', layout: { visibility: v('fronts'), 'symbol-placement': 'line-center',
      'text-field': ['get', 'label'], 'text-font': ['Noto Sans Regular'], 'text-size': 11, 'text-offset': [0, 1.3], 'text-keep-upright': true },
      paint: { 'text-color': p.text, 'text-halo-color': p.halo, 'text-halo-width': 1.2 } }, before);
    this.draw(map);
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

  frontFeatures() {
    const f = (this.data && this.data.fronts) || [], p = this.pal();
    return { type: 'FeatureCollection', features: f.map((x) => {
      const move = x.to != null ? ` · ${t('wx.moving', String(Math.round(x.to) % 360).padStart(3, '0'), Math.round(x.kt))}` : '';
      return { type: 'Feature', properties: { kind: x.kind, c: x.kind === 'stationary' ? p.cold : p[x.kind], label: `${x.name} (${t(`wx.front.${x.kind}`)})${move}` },
        geometry: { type: 'LineString', coordinates: x.line } };
    }) };
  },

  /** Field image: cloud veil, then fog, then precipitation by intensity (radar colours). */
  paint() {
    const d = this.data;
    if (!d) return;
    const c = this.canvas;
    c.width = d.nx; c.height = d.ny;
    const g = c.getContext('2d'), img = g.createImageData(d.nx, d.ny), p = this.pal();
    const rgb = (h) => [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16)];
    const ramp = (cols, x) => {
      const s = x * (cols.length - 1), i = Math.min(cols.length - 2, Math.floor(s)), k = s - i, a = rgb(cols[i]), b = rgb(cols[i + 1]);
      return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
    };
    const cl = rgb(p.cloud), fg = rgb(p.fog), showP = this.visible('precip'), showC = this.visible('cloud');
    for (let k = 0; k < d.nx * d.ny; k++) {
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
  },

  draw(map) {
    const src = map.getSource('wx_field');
    if (!src || !this.data || !this.bbox) return;
    this.paint();
    const c = this.bbox;
    src.updateImage({ url: this.canvas.toDataURL(), coordinates: [[c[0], c[3]], [c[2], c[3]], [c[2], c[1]], [c[0], c[1]]] });
    const b = map.getSource('wx_barbs'), f = map.getSource('wx_fronts');
    if (b) b.setData(this.barbFeatures());
    if (f) f.setData(this.frontFeatures());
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
    for (const k of this.SUBS) for (const l of this.LAYERS[k]) {
      if (!map.getLayer(l)) continue;
      const on = l === 'wx_field' ? (this.visible('precip') || this.visible('cloud')) : this.visible(k);
      map.setLayoutProperty(l, 'visibility', on ? 'visible' : 'none');
    }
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
    for (let k = 0; k < d.precip.length; k++) {
      const pr = d.precip[k];
      if (pr & 127) { if (pr >= 128) snow = true; else rain = true; }
      if (d.cloud[k] > 128) cloud = true;
      if (d.fog[k] > 90) fog = true;
    }
    if (this.visible('precip') && rain) rows.push(`<div>${grad(p.rain, 0.8)} ${escHtml(t('lg.wx_rain'))}</div>`);
    if (this.visible('precip') && snow) rows.push(`<div>${grad(p.snow, 0.8)} ${escHtml(t('lg.wx_snow'))}</div>`);
    if (this.visible('cloud') && cloud) rows.push(`<div>${swatch('fill', p.cloud)} ${escHtml(t('lg.wx_cloud'))}</div>`);
    if (this.visible('cloud') && fog) rows.push(`<div>${swatch('fill', p.fog)} ${escHtml(t('lg.wx_fog'))}</div>`);
    if (this.visible('wind') && d.barbs.length) rows.push(`<div><svg width="22" height="12"><line x1="2" y1="10" x2="20" y2="10" stroke="${p.barb}" stroke-width="1.4"/><line x1="20" y1="10" x2="16" y2="2" stroke="${p.barb}" stroke-width="1.4"/><line x1="16" y1="10" x2="12" y2="2" stroke="${p.barb}" stroke-width="1.4"/></svg> ${escHtml(t('lg.wx_wind'))}</div>`);
    if (this.visible('fronts')) {
      const kinds = [...new Set(d.fronts.map((f) => f.kind))];
      for (const k of kinds) rows.push(`<div>${swatch('line', k === 'stationary' ? p.cold : p[k])} ${escHtml(t(`lg.wx_front_${k}`))}</div>`);
    }
    return rows;
  },
};
WXF.init();
