// STORM — panel windows (lot P9.1): unit card, contacts, engagement journal, AI decisions, each
// in a window of its own (panel.html?p=…), moved and resized at will. The map window publishes
// its selection and the Ares mode (`ui` event); a panel asks the engine through the same commands
// as the map, and sends its orders the same way.
const tauri = window.__TAURI__;
const { html, render, useState, useEffect } = window.htmPreact;
const PANEL = window.STORM_PANEL || new URLSearchParams(location.search).get('p');
const invoke = (cmd, args) => tauri.core.invoke(cmd, args);
const esc = (x) => String(x).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const ST = { info: null, meta: new Map(), formations: new Map(), ui: { selected: [], formation: null, ares: false }, subs: [] };
const CLASS_FR = ['détecté', 'classé', 'identifié'];
const SENSOR_FR = ['radar', 'ESM', 'visuel', 'IR', 'sonar passif', 'sonar actif'];
const DOM_FR = { 1: 'air', 2: 'surface', 4: 'sous-marin', 8: 'terrestre' };

function report(what, e) { console.error(what, e); document.title = `STORM · erreur ${what}`; }
window.addEventListener('error', (e) => report('script', e.error || e.message));

try { document.body.dataset.theme = localStorage.getItem('storm.theme') || 'modern'; } catch { /* storage unavailable */ }
// The theme follows the map window's choice (localStorage is shared between the windows).
window.addEventListener('storage', (e) => { if (e.key === 'storm.theme' && e.newValue) document.body.dataset.theme = e.newValue; });

function fmtClock(tick) {
  if (ST.info && ST.info.start > 0) {
    const d = new Date((ST.info.start + tick / 100) * 1000), p2 = (n) => String(n).padStart(2, '0');
    return `${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}:${p2(d.getUTCSeconds())}`;
  }
  const s = Math.floor(tick / 100);
  return `${String(Math.floor(s / 3600) % 24).padStart(2, '0')}:${String(Math.floor(s / 60) % 60).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
}

/** Re-render a component every `ms` and when the shared state changes. */
function useTick(ms) {
  const [, set] = useState(0);
  useEffect(() => {
    const t = setInterval(() => set((x) => x + 1), ms);
    const f = () => set((x) => x + 1);
    ST.subs.push(f);
    return () => { clearInterval(t); ST.subs = ST.subs.filter((g) => g !== f); };
  }, []);
}

/** Poll a command; `args` is computed at each call. */
function usePoll(cmd, args, ms) {
  const [data, setData] = useState(null);
  useEffect(() => {
    let live = true, timer = null;
    const go = () => invoke(cmd, args()).then((d) => { if (live) setData(d); }).catch((e) => report(cmd, e))
      .finally(() => { if (live) timer = setTimeout(go, ms); });
    go();
    const f = () => { clearTimeout(timer); go(); };
    ST.subs.push(f);
    return () => { live = false; clearTimeout(timer); ST.subs = ST.subs.filter((g) => g !== f); };
  }, []);
  return data;
}

// ---- Engagement journal ---------------------------------------------------------------------
function Journal() {
  const lines = usePoll('sim_log', () => ({ god: ST.ui.ares, max: 300 }), 1000);
  if (!lines) return html`<div class="pane"></div>`;
  return html`<div class="pane" id="englog"><div class="hd"><b>Engagements</b><span>${lines.length}</span>${ST.ui.ares ? html`<span>· mode Ares</span>` : ''}</div>
    ${lines.length ? lines.slice().reverse().map((l) => html`<div class=${`l ${l.kind}${l.own ? ' own' : ''}`}><span>${fmtClock(l.tick)}</span> ${l.text}</div>`)
      : html`<div class="empty">Aucun engagement</div>`}</div>`;
}

// ---- AI decisions -----------------------------------------------------------------------------
function AiLog() {
  const v = usePoll('sim_ai', () => ({ god: ST.ui.ares }), 2000);
  if (!v) return html`<div class="pane"></div>`;
  if (!ST.ui.ares) return html`<div class="pane" id="ailog"><div class="hd"><b>Décisions de l'IA</b></div><div class="empty">Les intentions de l'IA ne se voient qu'en mode Ares (menu Affichage), puis au débriefing.</div></div>`;
  return html`<div class="pane" id="ailog"><div class="hd"><b>Décisions de l'IA</b><span>${v.decisions.length}</span></div>
    ${v.decisions.length ? v.decisions.slice().reverse().map((d) => html`<div class=${`l ${d.level}`}><span>${fmtClock(d.tick)} ${d.side === 0 ? 'bleu' : 'rouge'}</span> ${d.text}</div>`)
      : html`<div class="empty">Aucune décision</div>`}</div>`;
}

// ---- Contacts -----------------------------------------------------------------------------------
function Contacts() {
  const list = usePoll('sim_contacts', () => ({}), 1000);
  const [sort, setSort] = useState('contact');
  if (!list) return html`<div class="pane"></div>`;
  const key = { contact: (c) => c.contact, age: (c) => c.age, error: (c) => c.error, cls: (c) => -c.cls };
  const rows = [...list].sort((a, b) => key[sort](a) - key[sort](b) || a.contact - b.contact);
  const th = (k, t) => html`<th class=${sort === k ? 'on' : ''} onClick=${() => setSort(k)}>${t}</th>`;
  const focus = (c) => tauri.event.emit('focus', { lon: c.lon, lat: c.lat });
  return html`<div class="pane" id="contactlist"><div class="hd"><b>Contacts</b><span>${list.length}</span></div>
    <table><thead><tr>${th('contact', 'N°')}<th>Type</th>${th('cls', 'Classe')}<th>Vitesse · cap</th>${th('error', 'Erreur')}<th>Capteurs</th>${th('age', 'Âge')}</tr></thead>
    <tbody>${rows.length ? rows.map((c) => {
      const what = c.platform || (c.cls > 0 && c.domain ? DOM_FR[c.domain] || '?' : 'inconnu');
      const err = c.passive ? 'relèvement' : c.error >= 1000 ? `${(c.error / 1000).toFixed(1)} km` : `${Math.round(c.error)} m`;
      const kin = c.passive || c.spd < 0.5 ? '—' : `${Math.round(c.spd * 1.94384)} kt · ${String(Math.round(c.hdg) % 360).padStart(3, '0')}°`;
      const age = c.age < 5 ? 'actif' : c.age < 120 ? `${Math.round(c.age)} s` : `${Math.round(c.age / 60)} min`;
      return html`<tr data-c=${c.contact} class=${`c${c.cls}${c.age > 60 ? ' old' : ''}`} onClick=${() => focus(c)}><td>C${c.contact}</td><td>${what}</td><td>${CLASS_FR[c.cls] || ''}</td><td>${kin}</td><td>${err}</td><td>${SENSOR_FR.filter((_, i) => c.by & (1 << i)).join(', ') || '—'}</td><td>${age}</td></tr>`;
    }) : html`<tr><td colspan="7" class="empty">Aucun contact</td></tr>`}</tbody></table></div>`;
}

// ---- Unit card (moved from the map window; rebuilt with the doctrine panel in P9.3) ---------------
const CARD = { timer: null, pending: new Map(), last: null };
const ROE_BUTTONS = [['armes libres', 'Libres'], ['armes restreintes', 'Restreintes'], ['armes tenues', 'Tenues']];
const order = (unit, args, what) => invoke('sim_order', { seq: 0, unit, ...args }).then(() => refreshCard()).catch((err) => report(what, err));

async function formationCard(el) {
  const s = ST.ui, group = s.formation == null;
  const fm = group ? { name: `Groupe de ${s.selected.length} unités`, echelon: 'sélection', side: 0, units: s.selected, group: true } : ST.formations.get(s.formation);
  if (!fm) { el.innerHTML = '<div class="empty">Aucune sélection</div>'; return; }
  const brief = new Map((await invoke('sim_brief', { ids: fm.units })).map((b) => [b.id, b]));
  const by = new Map();
  let alive = 0, moving = 0;
  for (const id of fm.units) {
    const u = brief.get(id), m = ST.meta.get(id), k = m ? m.platform : '?';
    const r = by.get(k) || { n: 0, alive: 0 };
    r.n += 1;
    if (u && u.alive) { r.alive += 1; alive += 1; if (u.spd > 1) moving += 1; }
    by.set(k, r);
  }
  const own = fm.side === 0;
  const list = [...by].map(([k, r]) => `<li class="${r.alive ? 'on' : 'off'}">${esc(k)} <i>${r.alive}/${r.n}</i></li>`).join('');
  const orders = own ? `<div class="emcon">${ROE_BUTTONS.map(([k, t]) => `<button data-froe="${k}">${t}</button>`).join('')}</div>`
    + '<div class="emcon"><button data-fstop="1">Arrêter</button><button data-fsmoke="1">Fumigènes</button></div>'
    + '<div class="hint">Cliquer sur la carte pour envoyer la sélection.</div>' : '';
  el.innerHTML = `<div class="hd"><b>${esc(fm.name)}</b> <span>${fm.echelon}</span><span class="side s${fm.side}">${fm.side === 1 ? 'rouge' : 'bleu'}</span></div>${orders}`
    + `<table><tr><th>Véhicules</th><td>${alive} / ${fm.units.length}${moving ? ` · ${moving} en mouvement` : ''}</td></tr>`
    + `<tr><th>Composition</th><td><ul class="sensors">${list}</ul></td></tr></table>`;
}

function vehicleRows(v, own, row) {
  const F = ['caisse av.', 'caisse fl.', 'caisse ar.', 'tour. av.', 'tour. fl.', 'tour. ar.', 'toit'];
  row('Classe', v.class);
  const cells = F.map((f, i) => `<tr><td>${f}</td><td>${v.ke[i]}</td><td>${v.ce[i]}</td></tr>`).join('');
  row('Blindage', `<table class="armour"><tr><td></td><td>flèche</td><td>ch. creuse</td></tr>${cells}</table><i class="unit">mm équivalent acier</i>`);
  if (v.era) row('Réactif', `${esc(v.era)} · ${v.bricks} briques${v.era_in_armour ? ' (comprises dans le blindage)' : ''}`);
  if (v.aps) row('Protection active', `${v.aps} · ${v.aps_shots} charge${v.aps_shots > 1 ? 's' : ''}`);
  row('Fumigènes', `${v.smoke} salve${v.smoke > 1 ? 's' : ''}${own && v.smoke > 0 ? ' <button class="mini" data-smoke="1">Tirer</button>' : ''}`);
  row('Conduite de tir', `${esc(v.sights)} · qualité ${v.fire_control}/100`);
  row('Équipage', `${v.crew - Math.min(v.crew, v.crew_lost)} / ${v.crew}`);
  if (v.damage.length || v.hits) row('État', `${v.hits} coup${v.hits > 1 ? 's' : ''} reçu${v.hits > 1 ? 's' : ''}${v.damage.length ? ' · ' + v.damage.map(esc).join(' · ') : ''}`);
  if (v.guns.length) {
    const rounds = (g) => g.kind === 'missile antichar' ? `${g.he + g.ap + g.heat + g.sabot} missiles`
      : [[g.sabot, 'flèche'], [g.ap, 'perf.'], [g.heat, 'ch. creuse'], [g.he, 'expl.']].filter(([n]) => n > 0).map(([n, k]) => `${n} ${k}`).join(' · ') || 'vide';
    row('Tir direct', `<ul class="sensors weapons">${v.guns.map((g) => `<li class="${g.ready ? 'on' : 'off'}" title="${esc(g.kind)} · ${g.range_km.toFixed(1)} km">${esc(g.name)} <i>${rounds(g)}</i></li>`).join('')}</ul>`);
  }
}

async function refreshCard() {
  const el = document.getElementById('card');
  clearTimeout(CARD.timer);
  CARD.timer = setTimeout(refreshCard, 500);
  const s = ST.ui;
  try {
    if (s.formation != null || s.selected.length > 1) { await formationCard(el); return; }
    const id = s.selected.length ? s.selected[0] : null;
    if (id == null) { el.innerHTML = '<div class="empty">Sélectionnez une unité sur la carte.</div>'; CARD.last = null; return; }
    const u = await invoke('sim_unit', { id });
    const m = ST.meta.get(id);
    if (!u || !m) { el.innerHTML = '<div class="empty">Unité inconnue de votre camp.</div>'; return; }
    const kt = u.spd * 1.94384, rows = [];
    const row = (k, v) => rows.push(`<tr><th>${k}</th><td>${v}</td></tr>`);
    row('Type', `${esc(u.category)}${u.nations ? ' · ' + esc(u.nations) : ''}`);
    row('Tâche', esc(u.task));
    row('Position', `${u.lat.toFixed(3)}° N ${u.lon.toFixed(3)}° E`);
    if (u.kind === 'air') row('Altitude', `${Math.round(u.alt).toLocaleString('fr-FR')} m · FL${String(Math.max(0, Math.round(u.alt / 30.48))).padStart(3, '0')}${Math.abs(u.vs) > 1 ? ` · ${u.vs > 0 ? '↑' : '↓'} ${Math.round(Math.abs(u.vs) * 196.85)} ft/min` : ''}`);
    else if (u.kind === 'sea' && u.alt < -1) row('Immersion', `${Math.round(-u.alt)} m`);
    row('Vitesse', `${Math.round(kt)} kt · ${Math.round(u.spd * 3.6)} km/h`);
    row('Cap', `${String(Math.round(u.hdg) % 360).padStart(3, '0')}°`);
    let gauge = '';
    if (u.fuel_max > 0) {
      const f = Math.max(0, Math.min(1, u.fuel / u.fuel_max)), b = u.bingo > 0 ? Math.min(1, u.bingo / u.fuel_max) : 0;
      const cls = b > 0 && f <= b ? 'low' : f < 0.25 ? 'warn' : '';
      gauge = `<div class="gauge ${cls}"><div class="fill" style="width:${(100 * f).toFixed(1)}%"></div>${b > 0 ? `<div class="bingo" style="left:${(100 * b).toFixed(1)}%" title="bingo"></div>` : ''}</div>`;
      row('Carburant', `${Math.round(u.fuel).toLocaleString('fr-FR')} / ${Math.round(u.fuel_max).toLocaleString('fr-FR')} kg (${Math.round(100 * f)} %)${b > 0 ? ` · bingo ${Math.round(u.bingo).toLocaleString('fr-FR')} kg` : ''}`);
    }
    if (u.battery_max > 0) row('Batterie', `${Math.round(100 * u.battery / u.battery_max)} %`);
    const own = m.side === 0 && u.alive;
    let emcon = '';
    if (u.sensors.length) {
      const LEVELS = [['silence', 'Silence'], ['navigation', 'Nav.'], ['radars', 'Radars'], ['tout actif', 'Tout actif']];
      if (CARD.pending.get(id) === u.emcon) CARD.pending.delete(id);
      const pending = CARD.pending.get(id);
      const note = pending ? '<div class="note">ordre envoyé : appliqué à la reprise du temps si la partie est en pause</div>' : '';
      emcon = own ? `<div class="emcon">${LEVELS.map(([k, t]) => `<button data-emcon="${k}" class="${pending === k ? 'pending' : !pending && u.emcon === k ? 'on' : ''}">${t}</button>`).join('')}</div>${note}` : '';
      if (!emcon) row('Émissions', u.emcon);
      row('Capteurs', `<ul class="sensors">${u.sensors.map((x) => `<li class="${x.on ? (x.emits ? 'emit' : 'on') : 'off'}" title="${esc(x.kind)} · ${Math.round(x.range_km)} km">${esc(x.name)} <i>${esc(x.kind)}</i></li>`).join('')}</ul>`);
    }
    let roe = '';
    if ((u.weapons && u.weapons.length) || (u.vehicle && u.vehicle.guns.length)) {
      roe = own ? `<div class="emcon roe">${ROE_BUTTONS.map(([k, t]) => `<button data-roe="${k}" class="${u.roe === k ? 'on' : ''}">${t}</button>`).join('')}</div>` : '';
      if (!own) row('Règles', u.roe);
    }
    if (u.formation) row('Formation', `${esc(u.formation[1])} <button class="mini" data-selform="${u.formation[0]}">Sélectionner</button>`);
    if (u.vehicle) vehicleRows(u.vehicle, own, row);
    if (u.comms) {
      const c = u.comms;
      const st = c.state === 'relié' ? (c.is_root ? 'relié · racine du réseau' : `relié · ${esc(c.quality)} · ${Math.round(c.delay_s)} s${c.via ? ` · par ${esc(c.via)}` : ''}`) : esc(c.state);
      row('Réseau', `${st}${own ? ` <button class="mini" data-radio="${c.silent ? 'off' : 'on'}">${c.silent ? 'Émettre' : 'Silence radio'}</button>` : ''}`);
      if (c.delays !== 'aucun') row('Délais d\'ordres', esc(c.delays));
      const km = (r) => r > 0 ? `${Math.round(r)} km` : 'sans limite';
      const means = c.means.filter((x) => x.role !== 'liaison d\'arme').map((x) => `<li class="on" title="${esc(x.role)} · ${km(x.range_km)} · ${esc(x.quality)} · ${Math.round(x.delay_s)} s par relais${x.jam_resistant ? ' · résiste au brouillage' : ''}${x.relay ? ' · relais' : ''}">${esc(x.name)} <i>${esc(x.role)}${x.relay ? ' · relais' : ''}</i></li>`).join('');
      if (means) row('Communications', `<ul class="sensors">${means}</ul>`);
    }
    if (u.jamming != null) row('Brouillage', own ? `<button class="mini" data-jam="${u.jamming ? 'off' : 'on'}">${u.jamming ? 'en marche — arrêter' : 'arrêté — mettre en marche'}</button>` : (u.jamming ? 'en marche' : 'arrêté'));
    if (u.damage) {
      const d = u.damage;
      row('Dégâts', `${Math.round(100 * d.lost)} %${d.fires ? ` · incendie (${d.fires} zone${d.fires > 1 ? 's' : ''})` : ''}${d.flooding > 0.005 ? ` · envahissement ${Math.round(100 * d.flooding)} %` : ''}`);
      if (d.systems.length) row('Avaries', `<ul class="sensors">${d.systems.map((x) => `<li class="off">${esc(x)}</li>`).join('')}</ul>`);
    }
    if (u.weapons && u.weapons.length) {
      const km = (r) => { const m2 = Math.max(...r); return m2 > 0 ? `${Math.round(m2)} km` : ''; };
      const list = u.weapons.filter((w) => w.kind !== 'leurre' || w.ready + w.reserve > 0).map((w) => {
        const canFire = own && !w.out && w.ready > 0 && w.kind !== 'leurre' && Math.max(...w.range_km) > 0;
        return `<li class="${w.out ? 'off' : w.ready > 0 ? 'on' : 'off'}" title="${esc(w.kind)} · ${km(w.range_km)}">${canFire ? `<button class="mini" data-fire="${w.launcher}">Tirer</button> ` : ''}${esc(w.name)} <i>${w.ready}${w.reserve ? `+${w.reserve}` : ''}${w.busy ? ' · salve' : ''}${w.out ? ' · hors service' : ''}</i></li>`;
      }).join('');
      row('Armement', `<ul class="sensors weapons">${list}</ul>`);
    }
    CARD.last = u;
    el.innerHTML = `<div class="hd"><b>${esc(m.name)}</b> <span>${esc(m.platform || '')}</span><span class="side s${m.side}">${m.side === 1 ? 'rouge' : 'bleu'}</span></div>${gauge}${emcon}${roe}<table>${rows.join('')}</table>`;
  } catch (e) { report('card', e); }
}

function haversineKm(a, b) {
  const R = Math.PI / 180, dl = (b.lat - a.lat) * R, dn = (b.lon - a.lon) * R;
  const h = Math.sin(dl / 2) ** 2 + Math.cos(a.lat * R) * Math.cos(b.lat * R) * Math.sin(dn / 2) ** 2;
  return 12742 * Math.asin(Math.sqrt(h));
}

async function openFirePanel(launcher) {
  const el = document.getElementById('firepanel'), u = CARD.last;
  if (!u) return;
  const w = u.weapons.find((x) => x.launcher === launcher);
  if (!w) return;
  const DOMI = { 1: 0, 2: 1, 8: 2, 4: 3 };
  const contacts = await invoke('sim_contacts', {});
  const list = contacts.filter((c) => !c.passive).map((c) => {
    const dk = c.domain ? DOMI[c.domain] : null;
    return { c, d: haversineKm(u, c), reach: dk != null ? w.range_km[dk] : Math.max(...w.range_km) };
  }).filter((x) => x.reach > 0).sort((a, b) => a.d - b.d);
  const rows = list.map(({ c, d, reach }) => {
    const ok = d <= reach;
    return `<tr class="${ok ? '' : 'far'}"><td>C${c.contact}</td><td>${esc(c.platform || CLASS_FR[c.cls] || '')}</td><td>${d.toFixed(0)} km</td><td>${ok ? [1, 2, 4].map((n) => `<button class="mini" data-c="${c.contact}" data-n="${n}">${n}</button>`).join(' ') : 'hors de portée'}</td></tr>`;
  }).join('');
  el.innerHTML = `<div class="hd"><b>Tirer : ${esc(w.name)}</b> <span>${w.ready} prêt${w.ready > 1 ? 's' : ''}</span> <button class="mini close">✕</button></div>`
    + `<table>${rows || '<tr><td>Aucun contact à portée de cette arme.</td></tr>'}</table><div class="note">Le tir obéit aux règles d'engagement : en « restreintes », seul un contact identifié peut être visé.</div>`;
  el.style.display = 'block';
  el.onpointerdown = (e2) => {
    if (e2.target.closest('.close')) { el.style.display = 'none'; return; }
    const b = e2.target.closest('button[data-c]');
    if (!b || !ST.ui.selected.length) return;
    invoke('sim_order', { seq: 0, unit: ST.ui.selected[0], kind: 'fire', launcher, contact: Number(b.dataset.c), salvo: Number(b.dataset.n) })
      .then(() => { el.style.display = 'none'; refreshCard(); }).catch((err) => report('fire', err));
  };
}

function startCard() {
  document.getElementById('root').innerHTML = '<div class="pane"><div id="card"></div><div id="firepanel" style="display:none"></div></div>';
  // pointerdown, not click: the card is redrawn twice a second.
  document.getElementById('card').addEventListener('pointerdown', (ev) => {
    const s = ST.ui, b = (sel) => ev.target.closest(sel);
    const fr = b('button[data-froe]'), fs = b('button[data-fstop]'), fk = b('button[data-fsmoke]');
    if (fr || fs || fk) {
      ev.preventDefault();
      if (s.formation != null) {
        const args = fr ? { kind: 'formation_roe', level: fr.dataset.froe } : fs ? { kind: 'formation_stop' } : { kind: 'formation_smoke' };
        invoke('sim_order', { seq: 0, unit: s.formation, ...args }).catch((err) => report('formation', err));
      } else {
        for (const unit of s.selected) {
          const args = fr ? { kind: 'roe', level: fr.dataset.froe } : fs ? { kind: 'stop' } : { kind: 'smoke' };
          invoke('sim_order', { seq: 0, unit, ...args }).catch(() => { /* units without smoke refuse it */ });
        }
      }
      return;
    }
    const sf = b('button[data-selform]');
    if (sf) {
      const fid = Number(sf.dataset.selform), fm = ST.formations.get(fid);
      invoke('ui_select', { ids: fm ? fm.units : [], formation: fid }).catch((err) => report('select', err));
      return;
    }
    const id = s.selected.length ? s.selected[0] : null;
    if (id == null) return;
    if (b('button[data-smoke]')) { order(id, { kind: 'smoke' }, 'smoke'); return; }
    const rd = b('button[data-radio]'), r = b('button[data-roe]'), j = b('button[data-jam]'), fb = b('button[data-fire]'), em = b('button[data-emcon]');
    if (rd) order(id, { kind: 'radio', level: rd.dataset.radio }, 'radio');
    else if (r) order(id, { kind: 'roe', level: r.dataset.roe }, 'roe');
    else if (j) order(id, { kind: 'jam', level: j.dataset.jam }, 'jam');
    else if (fb) openFirePanel(Number(fb.dataset.fire));
    else if (em) { CARD.pending.set(id, em.dataset.emcon); order(id, { kind: 'emcon', level: em.dataset.emcon }, 'emcon'); }
  });
  ST.subs.push(() => { document.getElementById('firepanel').style.display = 'none'; refreshCard(); });
  refreshCard();
}

async function start() {
  try {
    ST.info = await invoke('sim_info');
    for (const u of ST.info.units || []) ST.meta.set(u.id, u);
    ST.formations = new Map((ST.info.formations || []).map((x) => [x.id, x]));
    ST.ui = await invoke('ui_get');
  } catch (e) { report('start', e); }
  tauri.event.listen('ui', (e) => { ST.ui = e.payload; for (const f of ST.subs) f(); });
  const root = document.getElementById('root');
  switch (PANEL) {
    case 'card': startCard(); break;
    case 'journal': render(html`<${Journal} />`, root); break;
    case 'contacts': render(html`<${Contacts} />`, root); break;
    case 'ai': render(html`<${AiLog} />`, root); break;
    default: root.textContent = `Panneau inconnu : ${PANEL}`;
  }
}
start();

// Menu shortcuts typed in a panel window go to the map window, which carries them out.
window.addEventListener('keydown', (e) => {
  if (!tauri || ['SELECT', 'INPUT', 'TEXTAREA'].includes(e.target.tagName)) return;
  const ctrl = e.ctrlKey || e.metaKey;
  const id = ctrl ? { s: 'game:save', o: 'game:load' }[e.key.toLowerCase()]
    : e.altKey ? null
    : { ' ': 'time:play', '+': 'time:faster', '=': 'time:faster', '-': 'time:slower', '_': 'time:slower',
      F2: 'panel:card', F3: 'panel:contacts', F4: 'panel:journal', F5: 'panel:ai' }[e.key];
  if (!id) return;
  e.preventDefault();
  tauri.event.emitTo('main', 'menu', id).catch(() => {});
}, true);
