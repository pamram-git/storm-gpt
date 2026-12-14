// STORM — catalogue of the scenario editor (lot ED1, 01/12/2026): the base's platforms with their
// picture, filtered by domain and nation and searched by name, class, ship name or pennant; a
// class lists its named ships. "Place" puts the platform (or the ship) on the map with one click
// there, or several in a row. Kept apart from panels.js so that a future dedicated scenario
// builder (decision of P, 01/12/2026) can reuse it. Needs html, useState, useEffect, invoke, t and
// PHOTO from the page. Lot P18.2: STORM Editor drags the cards onto its map (`drag`), and gives
// shortcuts to the scenario's countries (`shortcuts`); the in-game editor passes neither.

const EDCAT_DOMS = [['', 'ed.cat_all'], ['Air', 'dom.air'], ['Surface', 'dom.surface'], ['Subsurface', 'dom.subsurface'], ['Ground', 'dom.ground'], ['Facility', 'dom.facility']];

/** What the next click on the map places (set by the catalogue, read when the point comes back). */
const EDPLACE = { item: null };

/** Lot P18.2: MIME type of a catalogue item dragged within STORM Editor's window. */
const EDCAT_MIME = 'application/x-storm-item';
/** Starts dragging a catalogue item (platform or named ship) with its nations. */
function edCatDragStart(e, item) {
  e.dataTransfer.setData(EDCAT_MIME, JSON.stringify(item));
  e.dataTransfer.setData('text/plain', item.name || item.platform || '');
  e.dataTransfer.effectAllowed = 'copy';
}
/** The item a drop carries, or null (another kind of drag). */
function edCatDropped(e) {
  try { const x = e.dataTransfer.getData(EDCAT_MIME); return x ? JSON.parse(x) : null; } catch { return null; }
}

/** The catalogue. `onPlace(item)`: the editor arms the map for that platform or ship. With `drag`
 *  (lot P18.2) the cards are dragged onto the map; `shortcuts` (country codes) are one-click
 *  country filters (the scenario's countries). */
function EdCatalogue({ onPlace, placeSide, setPlaceSide, series, setSeries, placing, drag, shortcuts, sides }) {
  const [q, setQ] = useState('');
  const [dom, setDom] = useState('');
  const [nation, setNation] = useState('');
  const [nations, setNations] = useState([]);
  const [list, setList] = useState([]);
  const [open, setOpen] = useState({});   // class key → its ships unfolded
  const [, redraw] = useState(0);
  useEffect(() => { invoke('editor_nations').then(setNations).catch(() => {}); }, []);
  useEffect(() => {
    const h = setTimeout(() => {
      invoke('editor_search', { what: 'platform', query: q, domain: dom || null, nation: nation || null, limit: 200 })
        .then(setList).catch(() => setList([]));
    }, 180);
    return () => clearTimeout(h);
  }, [q, dom, nation]);
  // Classes first, each followed by its ships; ships found alone (a search on "Terrible") stay.
  const classes = new Set(list.filter((x) => !x.hull).map((x) => x.key));
  const shipsOf = (k) => list.filter((x) => x.hull && x.key === k);
  const photo = (key) => {
    const p = PHOTO.get(key, () => redraw((n) => n + 1));
    return p ? html`<img class="cat-ph" src=${PHOTO.src(p)} alt="" draggable="false" />` : html`<span class="cat-ph none" aria-hidden="true"></span>`;
  };
  const dragProps = (item) => (drag ? { draggable: true, onDragStart: (e) => edCatDragStart(e, item) } : {});
  const shipRow = (s) => html`<div class=${`cat-ship ${placing && placing.platform === s.key && placing.name === s.hull ? 'on' : ''}`} ...${dragProps({ platform: s.key, name: s.hull, hull: true, nations: s.nations || [] })}>
      <span class="cat-anchor" aria-hidden="true">⚓</span><b>${s.hull}</b><small>${s.detail}</small>
      <button class="mini" onClick=${() => onPlace({ platform: s.key, name: s.hull, hull: true })}>${t('ed.place')}</button></div>`;
  const card = (p) => {
    const ships = shipsOf(p.key), unfolded = open[p.key] || (q && ships.length && ships.length <= 6);
    return html`<div class=${`cat-card ${placing && placing.platform === p.key && !placing.hull ? 'on' : ''}`}>
      <div class="cat-row" ...${dragProps({ platform: p.key, name: p.name, hull: false, nations: p.nations || [], domain: p.domain })}>${photo(p.key)}
        <div class="cat-txt"><b>${p.name}</b><small>${t(DOM_KEY[p.domain] || p.domain)} · ${p.detail}</small>
          ${ships.length ? html`<button class="cat-fold" onClick=${() => setOpen({ ...open, [p.key]: !unfolded })}>${unfolded ? '▾' : '▸'} ${t('ed.cat_ships', ships.length)}</button>` : null}</div>
        <button class="mini" onClick=${() => onPlace({ platform: p.key, name: p.name, hull: false })}>${t('ed.place')}</button></div>
      ${unfolded ? ships.map(shipRow) : null}</div>`;
  };
  const orphans = list.filter((x) => x.hull && !classes.has(x.key));
  return html`<div class="cat">
    <div class="lab sect">${t('ed.catalogue')}</div>
    <div class="cat-bar">
      <input class="cat-q" placeholder=${t('ed.cat_search')} value=${q} onInput=${(e) => setQ(e.target.value)} />
      <select value=${nation} onChange=${(e) => setNation(e.target.value)} title=${t('ed.cat_nation')}>
        <option value="">${t('ed.cat_all_nations')}</option>
        ${nations.map(([c, n]) => html`<option value=${c}>${c} (${n})</option>`)}
      </select>
    </div>
    ${shortcuts && shortcuts.length ? html`<div class="cat-doms cat-nat">${shortcuts.map((c) => html`<button class=${nation === c ? 'on' : ''} onClick=${() => setNation(nation === c ? '' : c)}>${c}</button>`)}</div>` : null}
    <div class="cat-doms">${EDCAT_DOMS.map(([k, l]) => html`<button class=${dom === k ? 'on' : ''} onClick=${() => setDom(k)}>${t(l)}</button>`)}</div>
    <div class="cat-place">
      <span>${t('ed.place_side')}</span>
      <span class="seg">${sides ? html`<button class=${placeSide === 'auto' ? 'on' : ''} onClick=${() => setPlaceSide('auto')} title=${t('ed.side_auto_hint')}>${t('ed.side_auto')}</button>` : null}<button class=${placeSide === 'blue' ? 'on' : ''} onClick=${() => setPlaceSide('blue')}>${t('side.blue')}</button><button class=${placeSide === 'red' ? 'on' : ''} onClick=${() => setPlaceSide('red')}>${t('side.red')}</button></span>
      <label class="ck"><input type="checkbox" checked=${series} onChange=${(e) => setSeries(e.target.checked)} />${t('ed.place_series')}</label>
    </div>
    ${placing ? html`<p class="cat-hint on">${t('ed.placing', placing.name)}</p>` : html`<p class="cat-hint">${t('ed.cat_hint')}</p>`}
    <div class="cat-list">
      ${list.length ? null : html`<p class="note">${t('ed.cat_none')}</p>`}
      ${list.filter((x) => !x.hull).map(card)}
      ${orphans.map(shipRow)}
      ${list.filter((x) => q || !x.hull).length >= 200 ? html`<p class="note">${t('ed.cat_more')}</p>` : null}
    </div>
  </div>`;
}

/** The domain of a platform key (`dbs:aircraft:rafale-m` → aircraft), for the unit card. */
function edDomain(key) { return String(key || '').split(':')[1] || ''; }

if (typeof module !== 'undefined') module.exports = { EDCAT_MIME, edCatDragStart, edCatDropped, edDomain };
