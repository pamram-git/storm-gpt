// Platform pictures (lot P10.107), shared by the map window and the panel windows: one request
// per platform, a thumbnail, and the enlarged view with its credit and a link to the source page.
const PHOTO = {
  cache: new Map(),
  /** The picture of a platform key, or null; undefined while it is being asked for. `then`
   *  runs once when it arrives (to redraw what shows it). */
  get(key, then) {
    if (!key || !window.__TAURI__) return null;
    if (this.cache.has(key)) return this.cache.get(key);
    this.cache.set(key, undefined);
    window.__TAURI__.core.invoke('platform_image', { key }).then((p) => {
      if (p) p.key = key;
      this.cache.set(key, p || null);
      diagLog('info', `photo ${key}: ${p ? p.file : 'none'}`);
      if (then) then(p || null);
    }).catch((e) => { this.cache.set(key, null); diagLog('error', `photo ${key}: ${e}`); });
    return undefined;
  },
  src(p) { return window.__TAURI__.core.convertFileSrc(p.file, 'stormimg'); },
  esc(x) { return String(x ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c])); },
  /** A clickable thumbnail; the click opens the enlarged view (see `open`). */
  thumb(p, cls = 'thumb') {
    return `<img class="${cls} photo-open" data-photo="${this.esc(p.key || '')}" src="${this.esc(this.src(p))}" alt="" draggable="false" title="${this.esc(t('photo.enlarge'))}">`;
  },
  /** The enlarged view: the picture at its full size, its credit and a button to the source page. */
  open(p) {
    let box = document.getElementById('photobox');
    if (!box) {
      box = document.createElement('div');
      box.id = 'photobox';
      document.body.appendChild(box);
      box.addEventListener('click', (e) => {
        const b = e.target.closest('[data-source]');
        if (b) { window.__TAURI__.core.invoke('open_source', { url: b.dataset.source }).catch((x) => diagLog('error', `source: ${x}`)); return; }
        if (!e.target.closest('figure') || e.target.closest('[data-close]')) box.hidden = true;
      });
      window.addEventListener('keydown', (e) => { if (e.key === 'Escape' && !box.hidden) { box.hidden = true; e.stopPropagation(); } }, true);
    }
    const credit = t(p.illustration ? 'card.photo_illustration' : 'card.photo', p.author, p.license);
    box.innerHTML = `<figure><img src="${this.esc(this.src(p))}" alt="" draggable="false">`
      + `<figcaption><span><b>${this.esc(p.title.replace(/^File:/, '').replace(/\.\w+$/, ''))}</b><small>${this.esc(credit)}</small></span>`
      + `<button data-source="${this.esc(p.page)}">${this.esc(t('photo.source'))}</button><button data-close="1">${this.esc(t('photo.close'))}</button></figcaption></figure>`;
    box.hidden = false;
  },
};

// A click on any thumbnail opens its enlarged view.
document.addEventListener('click', (e) => {
  const img = e.target.closest && e.target.closest('.photo-open');
  if (!img) return;
  const p = PHOTO.cache.get(img.dataset.photo);
  if (p) { e.preventDefault(); e.stopPropagation(); PHOTO.open(p); }
}, true);
