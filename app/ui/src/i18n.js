// STORM — texts in the chosen language (lot P9.2). The dictionary comes from the application
// (data/i18n/<lang>.toml, compiled in): one source for the menus, the logs and the pages.
// t('key', a, b) fills {0}, {1}…; tm('@key|a|~k') puts an engine message into words.
// Static texts of a page: data-i18n="key" (content) and data-i18n-title="key" (tooltip).
const I18N = { lang: 'fr', dict: {}, listeners: [] };

function t(key, ...args) {
  let s = I18N.dict[key];
  if (s == null) return key;
  args.forEach((a, i) => { s = s.split(`{${i}}`).join(a); });
  return s;
}

/** Text made safe for HTML built as a string (lot D1): `&`, `<`, `>`, `"` and `'` become
 *  entities, so that a name, a briefing or a message read from a scenario, a save or the base can
 *  neither add markup nor leave an attribute. null and undefined give an empty text. The one
 *  escape function of the interface (photos.js, main.js and panels.js use it). */
const HTML_ENTITIES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
function escapeHtml(x) { return String(x ?? '').replace(/[&<>"']/g, (c) => HTML_ENTITIES[c]); }

/** The AI's doctrine, profile and level of a scenario summary in words (raw keys otherwise). */
function aiWords(doc, prof, diff) {
  const w = (k, v) => (v ? (I18N.dict[k] != null ? t(k) : v) : '—');
  return [w(doc === 'russie' ? 'ed.russia' : 'ai.doctrine.nato', doc), w(`ed.prof_${prof}`, prof), w(`ed.diff_${diff}`, diff)];
}

/** An engine message (`@key|arg|~key…`) in words; other text unchanged. */
function tm(s) {
  if (typeof s !== 'string' || s[0] !== '@') return s;
  const [key, ...args] = s.slice(1).split('|');
  return t(key, ...args.map((a) => (a[0] === '~' ? t(a.slice(1)) : a)));
}

function applyStatic(root = document) {
  root.querySelectorAll('[data-i18n]').forEach((el) => { el.textContent = t(el.dataset.i18n); });
  root.querySelectorAll('[data-i18n-title]').forEach((el) => { el.title = t(el.dataset.i18n_title || el.dataset.i18nTitle); });
}

/** Load the dictionary of the application's current language. */
async function loadDict() {
  const tauri = window.STORM_TAURI;
  if (!tauri) return;
  const r = await tauri.core.invoke('ui_dict');
  I18N.lang = r.lang;
  I18N.dict = r.dict;
  document.documentElement.lang = r.lang;
  applyStatic();
  I18N.listeners.forEach((f) => { try { f(r.lang); } catch (e) { console.error('lang', e); } });
}

/** Run `f(lang)` after each change of language. */
function onLang(f) { I18N.listeners.push(f); }

/** Decimal number in the page's language (comma in French). */
function fmtNum(x, digits = 0) {
  return Number(x).toLocaleString(I18N.lang === 'fr' ? 'fr-FR' : 'en-GB', { minimumFractionDigits: digits, maximumFractionDigits: digits });
}

if (window.STORM_TAURI) window.STORM_TAURI.event.listen('lang', () => loadDict().catch((e) => console.error('lang', e)));

// ---- Player options shared by all windows (lot P9.9) -------------------------------------------
// Kept in localStorage (shared by the windows of the application); a change in the options
// window reaches the other windows by the `storage` event.
const OPTS = {
  read(k, d) { try { return localStorage.getItem(`storm.${k}`) ?? d; } catch { return d; } },
  write(k, v) { try { localStorage.setItem(`storm.${k}`, v); } catch { /* storage unavailable */ } },
  /** 'mixed' (default: km and m, knots at sea and in the air, km/h on land), 'metric', 'nautical', 'imperial'. */
  get units() { return OPTS.read('units', 'mixed'); },
  /** 'zulu' (default) or 'local' (time zone of this computer). */
  get time() { return OPTS.read('time', 'zulu'); },
  /** Range rings: 'both' (default), 'weapons', 'sensors'. */
  get ranges() { return OPTS.read('rangekinds', 'both'); },
};

/** A distance in metres in the chosen units. */
function fmtDist(m) {
  const u = OPTS.units;
  if (u === 'nautical') return m < 926 ? `${Math.round(m)} m` : `${fmtNum(m / 1852, m < 18520 ? 1 : 0)} NM`;
  if (u === 'imperial') return m < 1609 ? `${fmtNum(Math.round(m / 0.3048 / 10) * 10)} ft` : `${fmtNum(m / 1609.344, m < 16093 ? 1 : 0)} mi`;
  return m < 1000 ? `${Math.round(m)} m` : `${fmtNum(m / 1000, m < 10000 ? 1 : 0)} km`;
}
/** A distance for the ruler: in mixed units, nautical miles then kilometres (P, 26/11/2026). */
function fmtDistBoth(m) {
  if (OPTS.units !== 'mixed' || m < 926) return fmtDist(m);
  return `${fmtNum(m / 1852, m < 18520 ? 1 : 0)} NM · ${fmtDist(m)}`;
}
/** An altitude or a depth in metres in the chosen units. */
function fmtAlt(m) {
  return OPTS.units === 'nautical' || OPTS.units === 'imperial' ? `${fmtNum(Math.round(m / 0.3048))} ft` : `${fmtNum(Math.round(m))} m`;
}
/** Lot M15 (point 24.36): an energy in joules (a battery) in Wh, kWh or MWh. The unit and the
 *  decimals follow `ref` (by default the value itself), so that a reserve and its capacity read in
 *  the same unit; `unit: false` leaves the unit out. */
function fmtEnergy(j, ref = j, unit = true) {
  const r = Math.abs(ref);
  const [div, u] = r < 3.6e6 ? [3600, 'Wh'] : r < 3.6e9 ? [3.6e6, 'kWh'] : [3.6e9, 'MWh'];
  const rv = r / div, digits = rv < 10 ? 2 : rv < 100 ? 1 : 0;
  return `${fmtNum(j / div, digits)}${unit ? ` ${u}` : ''}`;
}
/** A speed in m/s in the chosen units (`ground`: a land vehicle). */
function fmtSpd(ms, ground) {
  const u = OPTS.units;
  if (u === 'metric' || (u === 'mixed' && ground)) return `${fmtNum(Math.round(ms * 3.6))} km/h`;
  if (u === 'imperial') return `${fmtNum(Math.round(ms * 2.23694))} mph`;
  return `${fmtNum(Math.round(ms * 1.94384))} kt`;
}

/** Simulated time in the chosen zone: a Date to read with the UTC getters, and the zone letter
 *  of the military date-time group (Z, A = UTC+1, B = UTC+2…, N = UTC−1…). */
function simTime(unixSec) {
  if (OPTS.time !== 'local') return { d: new Date(unixSec * 1000), z: 'Z', off: 0 };
  const off = -new Date(unixSec * 1000).getTimezoneOffset();
  const h = Math.round(off / 60);
  const z = h === 0 ? 'Z' : h > 0 ? 'ABCDEFGHIKLM'[Math.min(h, 12) - 1] : 'NOPQRSTUVWXY'[Math.min(-h, 12) - 1];
  return { d: new Date((unixSec + off * 60) * 1000), z, off };
}

/** macOS (lot P13.2): shortcut labels with ⌘; the keys themselves are the same. */
const IS_MAC = /Mac/i.test(navigator.platform || navigator.userAgent || '');

/** Keyboard shortcuts (lot P9.9, customisable): menu id → key. `Ctrl+x` for a control key. */
// Lot P9.7: two sets of keys. « wargame » (default): the usual keys of naval and air wargames
// (function keys for the unit's panels, letters for orders), adapted by P on 21/11/2026;
// « storm »: the keys of STORM before (one function key per window).
const KEYSETS = {
  wargame: { 'time:play': ' ', 'time:faster': '+', 'time:slower': '-', 'game:save': 'Ctrl+s', 'game:load': 'Ctrl+o', 'help:palette': 'Ctrl+k', 'panel:dbsheet': 'Ctrl+i',
    'act:attack': 'F1', 'act:attack_with': 'Shift+F1', 'panel:card': 'F2', 'panel:contacts': 'F3', 'panel:journal': 'F4', 'act:card_weapons': 'F5',
    'panel:oob': 'F6', 'panel:table': 'F7', 'act:card_mounts': 'F8', 'panel:todo': 'Shift+F8', 'act:card_sensors': 'F9', 'panel:doctrine': 'Ctrl+F9',
    'act:card_state': 'F10', 'panel:why': 'Shift+F10', 'panel:missions': 'F11', 'cmd:mission': 'Ctrl+F11', 'panel:losses': 'F12', 'panel:ai': 'Shift+F5', 'panel:geo': 'Shift+F12',
    'view:ares': 'Ctrl+Shift+a', 'act:oob_contacts': 'o', 'act:roe_hold': 'a', 'act:roe_hold_all': 'Ctrl+a', 'act:cancel_attack': 'e', 'act:cancel_attack_all': 'Ctrl+e',
    'act:stop': 'l', 'act:stop_all': 'Ctrl+l', 'act:leave_mission': 'u', 'act:track': 't', 'act:next_unit': 'Home', 'act:prev_unit': 'End', 'act:labels': '*',
    'act:zoom_in': 'PageUp', 'act:zoom_out': 'PageDown', 'act:goto': 'Insert', 'act:ruler': 'r', 'act:sight': 'v', 'act:search': 'Ctrl+f',
    // Themes in a loop (P, 26/11/2026): Ctrl + arrows.
    'view:map_theme_next': 'Ctrl+ArrowRight', 'view:map_theme_prev': 'Ctrl+ArrowLeft', 'view:ui_theme_next': 'Ctrl+ArrowUp', 'view:ui_theme_prev': 'Ctrl+ArrowDown', },
  storm: { 'view:ares': '', 'time:play': ' ', 'time:faster': '+', 'time:slower': '-', 'game:save': 'Ctrl+s', 'game:load': 'Ctrl+o', 'help:palette': 'Ctrl+k', 'panel:dbsheet': 'Ctrl+i',
    'panel:card': 'F2', 'panel:contacts': 'F3', 'panel:journal': 'F4', 'panel:ai': 'F5', 'panel:oob': 'F6', 'panel:table': 'F7', 'panel:todo': 'F8',
    'panel:missions': 'F9', 'panel:why': 'F10', 'panel:doctrine': 'F11', 'panel:losses': 'F12', 'panel:geo': '',
    'act:zoom_in': 'PageUp', 'act:zoom_out': 'PageDown', 'act:next_unit': 'Home', 'act:prev_unit': 'End', 'act:track': 't', 'act:labels': '*', 'act:goto': 'Insert', 'act:ruler': 'r', 'act:sight': 'v', 'act:search': 'Ctrl+f',
    'view:map_theme_next': 'Ctrl+ArrowRight', 'view:map_theme_prev': 'Ctrl+ArrowLeft', 'view:ui_theme_next': 'Ctrl+ArrowUp', 'view:ui_theme_prev': 'Ctrl+ArrowDown', },
};
/** Second keys of the wargame set (Ctrl+Enter also runs the clock, as in those games). */
const KEY_ALIASES = { wargame: { 'Ctrl+Enter': 'time:play', 'Ctrl+Shift+F9': 'panel:doctrine', 'Ctrl+Shift+m': 'panel:journal' }, storm: {} };
/** Digit 1–9 of a numeric keypad key, Num Lock on or off, or null (lot P9.7: map views). Web views
 *  differ: the key's place (code) when they give it, else the keypad location and what it types. */
function padDigit(e) {
  const c = /^Numpad([1-9])$/.exec(e.code || '');
  if (c) return c[1];
  if (e.location !== 3) return null;
  if (/^[1-9]$/.test(e.key)) return e.key;
  return { End: '1', ArrowDown: '2', PageDown: '3', ArrowLeft: '4', Clear: '5', ArrowRight: '6', Home: '7', ArrowUp: '8', PageUp: '9' }[e.key] || null;
}
const KEYS = {
  get set_name() { try { return localStorage.getItem('storm.keyset') || 'wargame'; } catch { return 'wargame'; } },
  get defaults() { return KEYSETS[KEYS.set_name] || KEYSETS.wargame; },
  /** Choose a set of keys: the player's own changes are dropped. */
  use(name) { try { localStorage.setItem('storm.keyset', name); localStorage.removeItem('storm.keys'); } catch { /* storage unavailable */ } },
  map() {
    let own = {};
    try { own = JSON.parse(localStorage.getItem('storm.keys') || '{}'); } catch { own = {}; }
    return { ...KEYS.defaults, ...own };
  },
  set(id, key) {
    const own = (() => { try { return JSON.parse(localStorage.getItem('storm.keys') || '{}'); } catch { return {}; } })();
    // One key, one action: the action that had it loses it.
    const all = KEYS.map();
    for (const [k, v] of Object.entries(all)) if (v === key && k !== id) own[k] = '';
    own[id] = key;
    try { localStorage.setItem('storm.keys', JSON.stringify(own)); } catch { /* storage unavailable */ }
  },
  reset() { try { localStorage.removeItem('storm.keys'); } catch { /* storage unavailable */ } },
  /** The key of a keydown event, in the same notation. */
  of(e) {
    const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    // Shift counts with letters and named keys (F1, Home…), not with the signs it types (*, +).
    const shift = e.shiftKey && (e.key.length > 1 || /^[a-z]$/i.test(e.key)) ? 'Shift+' : '';
    return `${(e.ctrlKey || e.metaKey) ? 'Ctrl+' : ''}${shift}${k}`;
  },
  /** The menu id a key press stands for, or null (= and _ stay with + and −). */
  action(e) {
    if (e.altKey) return null;
    // Keypad digits are the map views (lot P9.7), Num Lock on or off (off, they read as Home, End…).
    if (padDigit(e)) return null;
    let k = KEYS.of(e);
    if (k === '=') k = '+';
    if (k === '_') k = '-';
    for (const [id, v] of Object.entries(KEYS.map())) if (v && v.toLowerCase() === k.toLowerCase()) return id;
    const al = KEY_ALIASES[KEYS.set_name] || {};
    for (const [key, id] of Object.entries(al)) if (key.toLowerCase() === k.toLowerCase()) return id;
    return null;
  },
  /** How a key is shown in the menus. */
  label(k) {
    if (!k) return '';
    // macOS (lot P13.2): the Command key plays the part of Ctrl (both are read), shown as ⌘ and ⌥.
    if (IS_MAC) {
      const m = k.match(/^(?:(?:Ctrl|Alt|Shift)\+)+/);
      if (m && m[0].length < k.length) {
        return m[0].replace('Ctrl+', '⌘').replace('Alt+', '⌥').replace('Shift+', '⇧') + KEYS.label(k.slice(m[0].length));
      }
    }
    if (k === ' ') return t('key.space');
    if (k === '-') return '−';
    if (k.length === 1) return k.toUpperCase();
    const named = { Home: t('key.home'), End: t('key.end'), PageUp: t('key.pgup'), PageDown: t('key.pgdn'), Insert: t('key.insert'), ArrowRight: '→', ArrowLeft: '←', ArrowUp: '↑', ArrowDown: '↓' };
    return k.replace(/(^|\+)([a-z])$/, (_, p, c) => `${p}${c.toUpperCase()}`).replace(/(Home|End|PageUp|PageDown|Insert|ArrowRight|ArrowLeft|ArrowUp|ArrowDown)$/, (x) => named[x] || x);
  },
};

/** Point 27.54: how to send the selection, as the Options set it: a plain click when « Move by
 *  plain click » is on, else the « Go to » key then a click, or the radial menu (left button held). */
function moveHint(key) {
  const on = OPTS.read('clickmove', '0') === '1';
  const k = KEYS.label(KEYS.map()['act:goto'] || '') || t('key.insert');
  if (key === 'card') return on ? t('card.hint_send') : t('card.hint_send_nomove', k);
  return on ? t('sel.hint') : t('sel.hint_nomove', k);
}

// ---- Diagnostic log (P, 21/11/2026): errors of every window go to the session log file --------
function diagLog(level, text) {
  const tauri = window.STORM_TAURI;
  if (!tauri) return;
  const win = window.STORM_PANEL || new URLSearchParams(location.search).get('p') || 'main';
  tauri.core.invoke('ui_log', { level, window: win, text: String(text).slice(0, 2000) }).catch(() => {});
}
window.addEventListener('error', (e) => diagLog('error', `${e.message} (${e.filename || ''}:${e.lineno || 0}:${e.colno || 0}) ${e.error && e.error.stack ? e.error.stack : ''}`));
// Content security policy (lot D1): anything the policy blocks goes to the session log, so that a
// violation shows in the release build too (Help > Diagnostic log), not only in the developer tools.
document.addEventListener('securitypolicyviolation', (e) => diagLog('warn', `CSP: ${e.effectiveDirective || e.violatedDirective} blocked ${e.blockedURI || '(inline)'} (${e.sourceFile || ''}:${e.lineNumber || 0})`));
window.addEventListener('unhandledrejection', (e) => diagLog('error', `unhandled promise: ${(e.reason && (e.reason.stack || e.reason.message)) || e.reason}`));

/** Lot diffusion 2: texts of the orbit download, shared by the start-up question (map window) and
 *  Options › Space (panel window). Dates « AAAA-MM-JJ » are shown JJ/MM/AAAA in French. */
const ORBITS_TEXT = {
  date(iso) {
    const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso || '');
    if (!m) return iso || '';
    return I18N.lang === 'fr' ? `${m[3]}/${m[2]}/${m[1]}` : `${m[1]}-${m[2]}-${m[3]}`;
  },
  /** State line: the file in use, or the reference orbits. */
  state(info) { return info && info.file ? t('opt.orbits_file', ORBITS_TEXT.date(info.date)) : t('opt.orbits_ref'); },
  /** A download refused before it starts (error code of orbits_download). */
  refused(e) {
    const s = String(e);
    if (s.startsWith('wait:')) return t('orb.wait', s.slice(5));
    if (s === 'busy') return t('orb.busy');
    if (s === 'nobase') return t('orb.nobase');
    return t('orb.failed', s);
  },
  progress(p) { return p.system ? t('orb.progress_sys', p.done, p.total, p.system) : t('orb.progress', p.done, p.total); },
  done(d) {
    if (!d.ok) return t('orb.failed', d.error === 'unreachable' ? t('orb.err_unreachable') : d.error === 'empty' ? t('orb.err_empty') : d.error);
    const m = t('orb.done', ORBITS_TEXT.date(d.date), d.sets, d.systems, d.total);
    return d.missing && d.missing.length ? `${m} ${t('orb.missing', d.missing.join(', '))}` : m;
  },
};

/** Registry 48.3: progress of an objective in figures (`progress` of `sim_plans`): targets
 *  destroyed or out of action, units alive, enemy units in the zone against those allowed, how
 *  long it has held, minutes left. Shared by the missions window and the map labels. */
function objProgress(o) {
  const p = o && o.progress;
  if (!p) return '';
  if (p.type === 'time') return t('obj.prog_left', fmtNum(p.left_s / 60));
  if (p.type === 'count') {
    if (!p.total) return t('obj.prog_no_target');
    return t(o.kind === 'obj.protect' ? 'obj.prog_alive' : o.kind === 'obj.neutralize' ? 'obj.prog_neutralised' : 'obj.prog_destroyed', p.done, p.total);
  }
  const parts = [p.own != null ? t('obj.prog_take', p.own, p.enemies) : t('obj.prog_zone', p.enemies, p.allowed)];
  if (p.held_s != null && o.hold_min) parts.push(t('obj.prog_held', fmtNum(Math.floor(p.held_s / 60)), fmtNum(o.hold_min)));
  return parts.join(' · ');
}
