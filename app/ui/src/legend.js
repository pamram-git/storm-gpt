// STORM — map legend (P, 30/11/2026): what the circles, lines and colours on the map mean. It lists
// only what the map shows at the moment (visible layer with features in view), with the colours
// actually drawn. Shown by default; menu View › Legend hides it; the choice is remembered.
const LEGEND = {
  on: (() => { try { return localStorage.getItem('storm.legend') !== '0'; } catch { return true; } })(),
  open: (() => { try { return localStorage.getItem('storm.legend.open') !== '0'; } catch { return true; } })(),
  el: null, timer: null, last: '',
  // [label key, layer, swatch kind, colour: constant, function, or null for the feature's own 'c']
  ENTRIES: [
    ['lg.contact_err', 'contact_err', 'fill', () => TAC().err],
    ['lg.contact_brg', 'contact_brg_fill', 'fill', () => TAC().bearing],
    ['lg.mission', 'plan_zones', 'line', null],
    ['lg.aar_track', 'plan_tankers', 'dashdot', null],
    ['lg.aew_track', 'plan_aew', 'dash', null],
    ['lg.aar_link', 'aar_links', 'dash', null],
    ['lg.aar_contact', 'aar_contact', 'line', null],
    ['lg.mission_wait', 'plan_wait', 'dash', null],
    ['lg.mission_link', 'plan_links', 'dash', null],
    ['lg.loiter', 'loiter_zones', 'dash', null],
    ['lg.ai_zone', 'ai_zones', 'dash', null],
    ['lg.net', 'nets', 'line', null],
    ['lg.net_voice', 'nets_voice', 'dash', null],
    // Point 27.59: the circles of the networks layer (net_pts, property k).
    ['lg.net_root', 'net_pts', 'ring', () => TAC().netRoot, 'root'],
    ['lg.net_iso', 'net_pts', 'ring', () => TAC().netCut, 'iso'],
    ['lg.net_jam', 'net_pts', 'ring', () => TAC().netJam, 'jam'],
    ['lg.gnss', 'gnss_zones', 'fill', null],
    ['lg.gnss_cell', 'gnss_cells', 'fill', null],
    ['lg.sat_track', 'sat_tracks', 'dash', null],
    ['lg.sat_foot', 'sat_foot', 'fill', null],
    ['lg.intel_req', 'intel_req', 'dash', '#c9b458'],
    ['lg.intel_scene', 'intel_scene', 'line', '#c9b458'],
    ['lg.territory', 'territories_fill', 'fill', null],
    ['lg.military', 'military_line', 'dotted', null],
    ['lg.mines', 'mines', 'dot', null],
    ['lg.munitions', 'munitions', 'dot', null],
  ],
  toggle() {
    this.on = !this.on;
    try { localStorage.setItem('storm.legend', this.on ? '1' : '0'); } catch { /* storage unavailable */ }
    this.update(true);
  },
  start() {
    if (this.timer) return;
    this.timer = setInterval(() => this.update(), 1500);
    this.update(true);
  },
  // Colours used by the features of a layer now in view (at most four, in the order met).
  colours(map, layer, fixed) {
    if (typeof fixed === 'function') return [fixed()];
    if (typeof fixed === 'string') return [fixed];
    const l = map.getLayer(layer);
    const prop = { fill: 'fill-color', line: 'line-color', circle: 'circle-color' }[l.type];
    const paint = prop && map.getPaintProperty(layer, prop);
    if (typeof paint === 'string') return [paint];
    const seen = [];
    for (const f of map.queryRenderedFeatures({ layers: [layer] }).slice(0, 400)) {
      const c = f.properties.c || (f.layer.paint && f.layer.paint[prop]);
      const s = typeof c === 'string' ? c : c && c.toString ? c.toString() : null;
      if (s && !seen.includes(s)) seen.push(s);
      if (seen.length >= 4) break;
    }
    return seen.length ? seen : ['#a6abb1'];
  },
  swatch(kind, c) {
    const col = escHtml(String(c));
    if (kind === 'fill') return `<svg width="22" height="12"><rect x="1" y="1" width="20" height="10" fill="${col}" fill-opacity=".35" stroke="${col}" stroke-width="1"/></svg>`;
    if (kind === 'ring') return `<svg width="22" height="12"><circle cx="11" cy="6" r="4.5" fill="none" stroke="${col}" stroke-width="1.4"/></svg>`;
    if (kind === 'dot') return `<svg width="22" height="12"><circle cx="11" cy="6" r="3.5" fill="${col}" stroke="rgba(0,0,0,.6)"/></svg>`;
    return `<svg width="22" height="12"><line x1="1" y1="6" x2="21" y2="6" stroke="${col}" stroke-width="1.6"${kind === 'dash' ? ' stroke-dasharray="4 3"' : kind === 'dashdot' ? ' stroke-dasharray="6 2 1.5 2"' : kind === 'dotted' ? ' stroke-dasharray="0.3 3" stroke-linecap="round"' : ''}/></svg>`;
  },
  update(force) {
    const map = SIM.map;
    if (!this.el) {
      this.el = document.createElement('div');
      this.el.id = 'maplegend';
      document.body.appendChild(this.el);
      this.el.addEventListener('click', (e) => {
        if (!e.target.closest('.lg-head')) return;
        this.open = !this.open;
        try { localStorage.setItem('storm.legend.open', this.open ? '1' : '0'); } catch { /* storage unavailable */ }
        this.update(true);
      });
    }
    if (!this.on || !map || !map.getStyle) { this.el.hidden = true; return; }
    const tac = TAC();
    const rows = [
      `<div class="lg-sides"><span>${this.swatch('dot', tac.own)}${escHtml(t('lg.friend'))}</span><span>${this.swatch('dot', tac.foe)}${escHtml(t('lg.hostile'))}</span>`
        + `<span>${this.swatch('dot', getComputedStyle(document.body).getPropertyValue('--un').trim() || '#c7a458')}${escHtml(t('lg.unknown'))}</span>`
        // Point 26.33: the neutral side (green, square frame).
        + `<span>${this.swatch('dot', '#93ae84')}${escHtml(t('lg.neutral'))}</span></div>`,
    ];
    for (const [key, layer, kind, fixed, k] of this.ENTRIES) {
      let l;
      try { l = map.getLayer(layer); } catch { l = null; }
      if (!l || map.getLayoutProperty(layer, 'visibility') === 'none') continue;
      let n = 0;
      try { n = map.queryRenderedFeatures({ layers: [layer] }).filter((f) => k == null || f.properties.k === k).length; } catch { n = 0; }
      if (!n) continue;
      const cs = this.colours(map, layer, fixed);
      rows.push(`<div>${cs.map((c) => this.swatch(kind, c)).join('')} ${escHtml(t(key))}</div>`);
    }
    if (typeof WXF !== 'undefined') rows.push(...WXF.legendRows(this.swatch.bind(this)));
    if (typeof GNSS !== 'undefined' && GNSS.on && GNSS.none) rows.push(`<div class="lg-note">${escHtml(t('lg.gnss_none'))}</div>`);
    if (typeof RANGES !== 'undefined' && RANGES.on) rows.push(`<div class="lg-note">${escHtml(t('lg.ranges'))}</div>`);
    const html = `<div class="lg-head">${escHtml(t('lg.title'))}<span>${this.open ? '▾' : '▸'}</span></div>${this.open ? rows.join('') : ''}`;
    if (!force && html === this.last && !this.el.hidden) return;
    this.last = html;
    this.el.innerHTML = html;
    this.el.hidden = false;
  },
};
