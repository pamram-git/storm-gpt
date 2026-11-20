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
  const tauri = window.__TAURI__;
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

if (window.__TAURI__) window.__TAURI__.event.listen('lang', () => loadDict().catch((e) => console.error('lang', e)));
