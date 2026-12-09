// STORM — geographic data packs (lot P13.3, decisions of P of 30/11/2026): a world map where the
// player chooses the packs, or the theatres they contain, to install from the archives found on
// disk (next to the installer, Downloads, Desktop, or a folder he names). Opened from the menu
// Options, from the home window, and by itself at start-up when no theatre is installed.
const PACKS = {
  el: null, view: null, sel: new Set(), busy: false, msg: '', progress: null,
  // Map: equirectangular, framed on the packs with a margin (the whole world once packs cover it).
  box: [-180, 180, -60, 84], W: 1000, H: 400,
  frame(packs) {
    const all = packs.flatMap((p) => (p.zones || []).flatMap((z) => z.boxes).concat((p.theatres || []).map((t) => t.extent)));
    if (!all.length) return;
    const m = 5;
    let w = Math.max(-180, Math.min(...all.map((b) => b[0])) - m), e = Math.min(180, Math.max(...all.map((b) => b[1])) + m);
    let s = Math.max(-60, Math.min(...all.map((b) => b[2])) - m), n = Math.min(84, Math.max(...all.map((b) => b[3])) + m);
    // Keep the drawing area's proportions (about 1.45:1, the drawing area) so that the map is not stretched.
    const want = 1.45, k = Math.cos(((s + n) / 2) * Math.PI / 180) || 1, r = (e - w) * k / (n - s);
    if (r < want) { const d = ((n - s) * want / k - (e - w)) / 2; w = Math.max(-180, w - d); e = Math.min(180, e + d); }
    else { const d = ((e - w) * k / want - (n - s)) / 2; s = Math.max(-60, s - d); n = Math.min(84, n + d); }
    this.box = [w, e, s, n]; this.k = k;
    this.H = Math.round(this.W * (n - s) / ((e - w) * k));
  },
  x(lon) { const [w, e] = this.box; return (lon - w) / (e - w) * this.W; },
  y(lat) { const [, , s, n] = this.box; return (n - lat) / (n - s) * this.H; },

  async open() {
    if (!tauri) return;
    if (!this.el) {
      this.el = document.createElement('div');
      this.el.id = 'packs';
      document.body.appendChild(this.el);
      window.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.el && !this.el.hidden && !this.busy) { e.stopPropagation(); e.preventDefault(); this.close(); } }, true);
      this.el.addEventListener('click', (e) => this.click(e));
      tauri.event.listen('geo_pack_progress', (e) => { this.progress = e.payload; this.drawProgress(); });
      tauri.event.listen('geo_pack_done', (e) => this.done(e.payload));
      this.world = await fetch('world.json').then((r) => r.json()).catch(() => null);
    }
    this.el.hidden = false;
    await this.refresh();
  },
  close() {
    if (this.el) this.el.hidden = true;
    // Started by the installer to choose the packs: closing the window ends the program.
    if (this.installerMode) tauri.core.invoke('app_quit');
  },
  async refresh(folder) {
    this.view = await tauri.core.invoke('geo_packs', { folder: folder || null }).catch((e) => { report('geo_packs', e); return null; });
    this.render();
  },
  // State of a pack: installed, available (an archive was found) or missing.
  state(id) {
    const v = this.view;
    if (v.installed[id]) return 'installed';
    return v.available.some((a) => a.id === id) ? 'available' : 'missing';
  },
  archive(id) { return this.view.available.find((a) => a.id === id); },
  gb(bytes) { return (bytes / 1e9).toLocaleString(I18N.lang === 'fr' ? 'fr-FR' : 'en-GB', { maximumFractionDigits: 1, minimumFractionDigits: 1 }); },
  size(p) {
    const inst = this.view.installed[p.id], arc = this.archive(p.id);
    if (inst && inst.bytes) return t('pk.size', this.gb(inst.bytes));
    if (arc && arc.bytes) return t('pk.size', this.gb(arc.bytes));
    return t('pk.size_est', this.gb((p.estimate_gb || 0) * 1e9));
  },
  name(p) { return (I18N.lang === 'en' && p.name_en) || p.name; },
  theatreName(n) { return t(`pk.th.${n}`) || n; },

  mapSvg(packs) {
    const land = (this.world && this.world.features || []).map((f) => {
      const g = f.geometry, polys = g.type === 'Polygon' ? [g.coordinates] : g.type === 'MultiPolygon' ? g.coordinates : [];
      return polys.map((poly) => `<path d="${poly.map((ring) => 'M' + ring.map(([lo, la]) => `${this.x(lo).toFixed(1)},${this.y(la).toFixed(1)}`).join('L') + 'Z').join('')}"/>`).join('');
    }).join('');
    const zones = packs.map((p) => {
      const st = this.state(p.id), on = this.sel.has(p.id);
      const boxes = (p.zones || []).flatMap((z) => z.boxes).concat((p.theatres || []).map((t) => t.extent));
      const rects = boxes.map(([w, e, s, n]) => `<rect x="${this.x(w)}" y="${this.y(n)}" width="${this.x(e) - this.x(w)}" height="${this.y(s) - this.y(n)}"/>`).join('');
      // Label at the centre of the zones, weighted by their area.
      let a = 0, cx = 0, cy = 0;
      for (const [w, e, s, n] of (p.zones || []).flatMap((z) => z.boxes)) { const k = (e - w) * (n - s); a += k; cx += k * (w + e) / 2; cy += k * (s + n) / 2; }
      const lx = this.x(a ? cx / a : 0), ly = this.y(a ? cy / a : 0);
      const th = (p.theatres || []).map((t) => {
        const [w, e, s, n] = t.extent;
        return `<g class="pk-th" data-pack="${esc(p.id)}"><rect x="${this.x(w)}" y="${this.y(n)}" width="${this.x(e) - this.x(w)}" height="${this.y(s) - this.y(n)}"/>`
          + `<text x="${this.x((w + e) / 2)}" y="${this.y(n) - 3}">${esc(this.theatreName(t.name))}</text></g>`;
      }).join('');
      return `<g class="pk-zone ${st}${on ? ' on' : ''}" data-pack="${esc(p.id)}">${rects}</g>${th}`
        + `<text class="pk-label" x="${lx}" y="${ly}" data-pack="${esc(p.id)}"><tspan x="${lx}">${esc(this.name(p))}</tspan><tspan x="${lx}" dy="16">${esc(this.size(p))}</tspan></text>`;
    }).join('');
    return `<svg class="pk-map" viewBox="0 0 ${this.W} ${this.H}" preserveAspectRatio="xMidYMid meet" overflow="hidden"><g class="pk-land">${land}</g>${zones}</svg>`;
  },

  render() {
    const v = this.view;
    if (!v || !v.definition) { this.el.innerHTML = `<div class="pk-box"><p>${esc(t('pk.unreadable'))}</p></div>`; return; }
    const all = v.definition.packs || [];
    const packs = all.filter((p) => !p.always);
    this.frame(packs);
    const socle = all.find((p) => p.always);
    // The common base goes with any pack when it is not installed yet.
    const need = [...this.sel];
    if (socle && need.length && this.state(socle.id) === 'available' && !need.includes(socle.id)) need.push(socle.id);
    const total = need.reduce((s, id) => s + ((this.archive(id) || {}).bytes || 0), 0);
    const row = (p) => {
      const st = this.state(p.id), on = this.sel.has(p.id);
      const th = (p.theatres || []).map((x) => this.theatreName(x.name));
      return `<div class="pk-row ${st}${on ? ' on' : ''}" data-pack="${esc(p.id)}">
        <label><input type="checkbox" data-pack="${esc(p.id)}" ${on ? 'checked' : ''} ${st === 'available' && !this.busy ? '' : 'disabled'}>
        <span><b>${esc(this.name(p))}</b><small>${esc(this.size(p))} · ${esc(t(`pk.st.${st}`))}</small>
        <small>${esc(th.length ? t('pk.theatres', th.join(', ')) : t('pk.no_theatre'))}</small></span></label>
        ${st === 'installed' && !this.busy ? `<button data-remove="${esc(p.id)}">${esc(t('pk.remove'))}</button>` : ''}</div>`;
    };
    const dev = v.root !== v.target;
    this.el.innerHTML = `<div class="pk-box">
      <button class="pk-close" data-a="close" title="${esc(t('home.close'))}">✕</button>
      <div class="pk-main">
        <h2>${esc(t('pk.title'))}</h2>
        <p class="pk-intro">${esc(t('pk.intro'))}</p>
        ${v.root_found === false ? `<p class="pk-intro pk-nodata">${esc(t('pk.no_data', v.root))}</p>` : ''}
        ${this.mapSvg(packs)}
        <div class="pk-legend"><i class="installed"></i>${esc(t('pk.st.installed'))}<i class="available"></i>${esc(t('pk.st.available'))}<i class="missing"></i>${esc(t('pk.st.missing'))}<i class="th"></i>${esc(t('pk.legend_theatre'))}</div>
      </div>
      <div class="pk-side">
        ${packs.map(row).join('')}
        ${socle ? `<p class="pk-socle">${esc(t(this.state(socle.id) === 'installed' ? 'pk.socle_ok' : 'pk.socle', this.name(socle), t(`pk.st.${this.state(socle.id)}`)))}</p>` : ''}
        <div class="pk-actions">
          <button class="prim" data-a="install" ${need.length && !this.busy ? '' : 'disabled'}>${esc(need.length ? t('pk.install_n', this.gb(total)) : t('pk.install'))}</button>
          <div id="pk-progress">${this.progressHtml()}</div>
          <p class="pk-msg">${esc(this.msg)}</p>
        </div>
        <div class="pk-folder">
          <small>${esc(t('pk.searched'))}</small>
          <small class="pk-dirs">${v.searched.map(esc).join('<br>')}</small>
          <div class="pk-other"><input id="pk-dir" placeholder="${esc(t('pk.other_ph'))}"><button data-a="folder">${esc(t('pk.other'))}</button></div>
          <small>${esc(t('pk.target', v.target))}${dev ? '<br>' + esc(t('pk.dev', v.root)) : ''}</small>
        </div>
      </div></div>`;
  },
  progressHtml() {
    const p = this.progress;
    if (!this.busy || !p) return '';
    const pc = p.total ? Math.floor(100 * p.done / p.total) : 0;
    return `<div class="pk-bar"><i style="width:${pc}%"></i></div><small>${esc(t('pk.progress', p.pack, pc))}</small>`;
  },
  drawProgress() { const n = this.el && this.el.querySelector('#pk-progress'); if (n) n.innerHTML = this.progressHtml(); },

  async click(e) {
    const a = e.target.closest('[data-a]'), rm = e.target.closest('[data-remove]');
    if (a) {
      const act = a.dataset.a;
      if (act === 'close' && !this.busy) this.close();
      if (act === 'folder') { const d = this.el.querySelector('#pk-dir').value.trim(); if (d) await this.refresh(d); }
      if (act === 'install') this.install();
      return;
    }
    if (rm) { this.remove(rm.dataset.remove); return; }
    const z = e.target.closest('[data-pack]');
    if (!z || this.busy) return;
    const id = z.dataset.pack;
    if (this.state(id) !== 'available') { this.msg = t(this.state(id) === 'installed' ? 'pk.already' : 'pk.no_archive', this.name(this.view.definition.packs.find((p) => p.id === id))); this.render(); return; }
    if (this.sel.has(id)) this.sel.delete(id); else this.sel.add(id);
    this.msg = '';
    this.render();
  },
  install() {
    const v = this.view, ids = [...this.sel];
    const socle = v.definition.packs.find((p) => p.always);
    if (socle && this.state(socle.id) === 'available' && !ids.includes(socle.id)) ids.unshift(socle.id);
    const paths = ids.map((id) => this.archive(id)).filter(Boolean).map((a) => a.path);
    if (!paths.length) return;
    this.busy = true; this.progress = null; this.msg = t('pk.installing');
    this.render();
    tauri.core.invoke('geo_pack_install', { paths }).catch((err) => this.done({ ok: false, message: String(err) }));
  },
  async done(r) {
    this.busy = false; this.progress = null; this.sel.clear();
    this.msg = r.ok ? t('pk.done', r.message) : t('pk.failed', r.message);
    await this.refresh();
    if (r.ok) this.offerReload();
  },
  async remove(id) {
    const p = this.view.definition.packs.find((x) => x.id === id);
    if (!window.confirm(t('pk.confirm_remove', this.name(p)))) return;
    const freed = await tauri.core.invoke('geo_pack_remove', { id }).catch((err) => { this.msg = t('pk.failed', String(err)); return null; });
    if (freed != null) this.msg = t('pk.removed', this.name(p), this.gb(freed));
    await this.refresh();
    if (freed != null) this.offerReload();
  },
  // The map reads the theatres at start-up: a new pack is shown after reloading the page.
  offerReload() {
    const box = this.el.querySelector('.pk-msg');
    if (!box) return;
    const b = document.createElement('button');
    b.textContent = t('pk.reload');
    b.onclick = () => location.reload();
    box.appendChild(document.createElement('br'));
    box.appendChild(b);
  },
  // At start-up: no theatre at all means no geographic data installed yet.
  async startCheck(geo) {
    if (!tauri) return;
    if (geo && geo.packs_mode) {
      this.installerMode = true;
      LOADER.after(() => { if (typeof HOME !== 'undefined') HOME.hide(); this.open(); });
      return;
    }
    if (geo && geo.theatres && geo.theatres.length) return;
    LOADER.after(() => this.open());
  },
};
