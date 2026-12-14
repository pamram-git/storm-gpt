// STORM and STORM Editor — the map search box (P, 14/12/2026). One box at the top of the map: a
// place of the installed map packs (« Malbork », typing errors allowed: « Malbrok »), a unit or a
// base of the scenario (name, pennant number), or coordinates (« 54.04 19.03 », « 54°02'N 19°02'E »).
// The matching is done by the application (`map_search`, storm-app-common/mapsearch.rs); this
// file draws the box, its list of results and the temporary marker. Enter or a click goes there;
// arrows move in the list; Escape clears the marker and closes the list. Shared by both windows
// (classic script, globals; texts `search.*` of the dictionary).

const MAPSEARCH = {
  map: null, opts: null, el: null, input: null, list: null, hits: [], cur: -1, marker: null, seq: 0, timer: null, status: null,

  /** Puts the box on `map`. opts: items() → scenario items [{kind, name, platform?, pennant?,
   *  detail?, lat, lon, key}], lang() → 'fr' | 'en', pick(hit) after the map went there. */
  mount(map, opts) {
    this.map = map; this.opts = opts || {};
    const el = this.el = document.createElement('div');
    el.className = 'msearch';
    el.innerHTML = '<input type="search" spellcheck="false" autocomplete="off"><div class="ms-list" role="listbox" hidden></div>';
    this.input = el.querySelector('input');
    this.list = el.querySelector('.ms-list');
    this.texts();
    map.getContainer().appendChild(el);
    if (typeof onLang === 'function') onLang(() => this.texts());
    const inp = this.input;
    inp.addEventListener('input', () => { clearTimeout(this.timer); this.timer = setTimeout(() => this.run(), 140); });
    inp.addEventListener('focus', () => { if (this.hits.length) this.list.hidden = false; });
    inp.addEventListener('blur', () => setTimeout(() => { this.list.hidden = true; }, 150));
    inp.addEventListener('keydown', (e) => {
      // Keys typed here are the box's own (no shortcut of the map, no zoom).
      e.stopPropagation();
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault();
        if (!this.hits.length) return;
        const n = this.hits.length;
        this.cur = ((this.cur < 0 ? (e.key === 'ArrowDown' ? -1 : 0) : this.cur) + (e.key === 'ArrowDown' ? 1 : -1) + n) % n;
        this.draw();
      } else if (e.key === 'Enter') {
        e.preventDefault();
        clearTimeout(this.timer);
        // Enter before the answer came: search at once, then go to the first result.
        if (this.pending()) this.run().then(() => this.go(Math.max(0, this.cur)));
        else this.go(Math.max(0, this.cur));
      } else if (e.key === 'Escape') {
        e.preventDefault();
        this.clear();
        inp.blur();
      }
    });
    // Escape anywhere takes the marker away.
    window.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.marker) this.unmark(); });
    return this;
  },

  texts() {
    if (!this.input) return;
    this.input.placeholder = t('search.placeholder');
    this.input.title = t('search.hint');
    this.input.setAttribute('aria-label', t('search.placeholder'));
  },

  /** Ctrl+F: focus the box, its text selected. */
  focus() { if (this.input) { this.input.focus(); this.input.select(); } },

  pending() { return this.input.value.trim() !== this.lastQuery; },

  async run() {
    const q = this.input.value.trim();
    const seq = ++this.seq;
    this.lastQuery = q;
    if (!q) { this.hits = []; this.cur = -1; this.draw(); return; }
    const tauri = window.STORM_TAURI;
    if (!tauri) return;
    let items = [];
    try { items = (this.opts.items && this.opts.items()) || []; } catch (e) { console.warn('search items', e); }
    const lang = (this.opts.lang && this.opts.lang()) || (typeof I18N !== 'undefined' ? I18N.lang : 'en');
    let r;
    try { r = await tauri.core.invoke('map_search', { query: q, items, lang }); } catch (e) { diagLog('warn', `map_search: ${e}`); return; }
    if (seq !== this.seq) return;           // a newer search was started
    this.hits = r.hits || [];
    this.status = r;
    this.cur = this.hits.length ? 0 : -1;
    this.draw();
    // The index is being built: search again when it may be ready.
    if (r.status === 'building') { clearTimeout(this.timer); this.timer = setTimeout(() => { if (this.input.value.trim() === q) this.run(); }, 1500); }
  },

  kindText(h) {
    const k = `search.kind.${h.kind}`, d = `search.detail.${h.detail}`;
    if (h.kind === 'locality' && h.detail && I18N.dict[d] != null) return t(d);
    if (I18N.dict[k] != null) return t(k);
    return h.kind;
  },

  country(cc) {
    if (!cc) return '';
    try {
      this.dn ||= {};
      const lang = I18N.lang || 'en';
      this.dn[lang] ||= new Intl.DisplayNames([lang], { type: 'region' });
      return this.dn[lang].of(cc) || cc;
    } catch { return cc; }
  },

  draw() {
    const L = this.list;
    const r = this.status;
    const q = this.input.value.trim();
    if (!q) { L.hidden = true; L.innerHTML = ''; return; }
    const rows = this.hits.map((h, i) => {
      const sub = [h.local, h.kind === 'locality' || h.kind === 'country' || h.kind === 'region' || !h.detail || h.kind === 'coord' ? '' : h.detail, this.country(h.cc)].filter(Boolean).join(' · ');
      return `<div class="ms-row${i === this.cur ? ' on' : ''}" role="option" data-i="${i}"><span class="ms-name">${escapeHtml(h.name)}</span>`
        + `<span class="ms-kind">${escapeHtml(this.kindText(h))}</span>${sub ? `<small>${escapeHtml(sub)}</small>` : ''}</div>`;
    });
    let note = '';
    if (r && r.status === 'building') note = t('search.building');
    else if (r && r.status === 'nopack') note = t('search.nopack');
    else if (r && r.status === 'failed') note = t('search.failed', r.error || '');
    if (!this.hits.length) rows.push(`<div class="ms-none">${escapeHtml(t('search.none'))}</div>`);
    if (note) rows.push(`<div class="ms-note">${escapeHtml(note)}</div>`);
    L.innerHTML = rows.join('');
    L.hidden = document.activeElement !== this.input;
    L.querySelectorAll('.ms-row').forEach((row) => {
      row.onmousedown = (e) => { e.preventDefault(); this.go(Number(row.dataset.i)); };
    });
    const on = L.querySelector('.ms-row.on');
    if (on && on.scrollIntoView) on.scrollIntoView({ block: 'nearest' });
  },

  /** Go to result i: the map flies there, a marker with its name shows the spot. */
  go(i) {
    const h = this.hits[i];
    if (!h || !this.map) return;
    this.list.hidden = true;
    this.input.blur();
    const z = Math.max(this.map.getZoom(), Math.min(h.zoom || 11, this.map.getMaxZoom()));
    this.map.flyTo({ center: [h.lon, h.lat], zoom: h.kind === 'country' || h.kind === 'region' ? Math.min(h.zoom, this.map.getMaxZoom()) : z, duration: 800 });
    this.mark(h);
    if (this.opts.pick) { try { this.opts.pick(h); } catch (e) { console.warn('search pick', e); } }
  },

  mark(h) {
    this.unmark();
    const el = document.createElement('div');
    el.className = 'ms-pin';
    el.innerHTML = `<i></i><span>${escapeHtml(h.name)}</span>`;
    this.marker = new maplibregl.Marker({ element: el, anchor: 'center' }).setLngLat([h.lon, h.lat]).addTo(this.map);
  },

  unmark() { if (this.marker) { this.marker.remove(); this.marker = null; } },

  clear() {
    this.unmark();
    this.input.value = '';
    this.lastQuery = '';
    this.hits = []; this.cur = -1;
    this.list.hidden = true;
  },
};
