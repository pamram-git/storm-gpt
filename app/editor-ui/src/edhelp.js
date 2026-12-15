// STORM Editor — the help window (lot P18.7): a short guide to the editor, in English (the
// interface's language) or French, opened by the Help button or F1. The guide is Markdown
// (help-en.md, help-fr.md beside this script), read once and shown with a small reader (the
// same subset as STORM's help pages: titles, paragraphs, lists, tables, code). Volume 4 of the
// manual, chapter 13, describes the editor in full.

// `var`: a global of the page, also read by the tests.
var XE_HELP = { text: {}, lang: 'en' };

// On a Mac (lot P18.8) the shortcuts are written with ⌘, the key they use there (Ctrl+click is a
// right click on a Mac; the editor takes ⌘ wherever it takes Ctrl).
var XE_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform || navigator.userAgent || '');
/** `s` with « Ctrl+… » written « ⌘… » on a Mac (`mac`: forced, for the tests). */
function xeKeys(s, mac = XE_MAC) { return mac ? String(s).replace(/\bCtrl ?\+ ?/g, '⌘') : String(s); }

function xeMdInline(s) {
  return esc(s).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<b>$1</b>').replace(/\*([^*]+)\*/g, '<i>$1</i>');
}

/** Markdown (the help's subset) as HTML. */
function xeMdToHtml(md) {
  const out = [], lines = String(md || '').replace(/\r/g, '').split('\n');
  let i = 0;
  while (i < lines.length) {
    const l = lines[i];
    if (l.startsWith('```')) {
      const code = []; i += 1;
      while (i < lines.length && !lines[i].startsWith('```')) { code.push(lines[i]); i += 1; }
      out.push(`<pre>${esc(code.join('\n'))}</pre>`); i += 1; continue;
    }
    const h = /^(#{1,3}) (.*)$/.exec(l);
    if (h) {
      const id = h[2].toLowerCase().replace(/[^a-z0-9à-ÿ]+/g, '-').replace(/^-|-$/g, '');
      out.push(`<h${h[1].length} id="xh-${id}">${xeMdInline(h[2])}</h${h[1].length}>`); i += 1; continue;
    }
    if (l.startsWith('|')) {
      const rows = [];
      while (i < lines.length && lines[i].startsWith('|')) { rows.push(lines[i]); i += 1; }
      const cells = (r) => r.split('|').slice(1, -1).map((c) => c.trim());
      const body = rows.filter((r) => !/^\|[-\s|:]+\|$/.test(r));
      out.push(`<table><tr>${cells(body[0]).map((c) => `<th>${xeMdInline(c)}</th>`).join('')}</tr>${body.slice(1).map((r) => `<tr>${cells(r).map((c) => `<td>${xeMdInline(c)}</td>`).join('')}</tr>`).join('')}</table>`);
      continue;
    }
    if (/^\s*(-|\d+\.) /.test(l)) {
      const ordered = /^\s*\d+\. /.test(l), items = [];
      while (i < lines.length && /^\s*(-|\d+\.) /.test(lines[i])) {
        const deep = /^\s{2,}/.test(lines[i]), text = lines[i].replace(/^\s*(-|\d+\.) /, '');
        items.push(deep ? `<li class="sub">${xeMdInline(text)}</li>` : `<li>${xeMdInline(text)}</li>`); i += 1;
      }
      out.push(`<${ordered ? 'ol' : 'ul'}>${items.join('')}</${ordered ? 'ol' : 'ul'}>`); continue;
    }
    if (!l.trim()) { i += 1; continue; }
    const para = [];
    while (i < lines.length && lines[i].trim() && !/^(#|```|\||\s*(-|\d+\.) )/.test(lines[i])) { para.push(lines[i]); i += 1; }
    out.push(`<p>${xeMdInline(para.join(' '))}</p>`);
  }
  return out.join('\n');
}

/** The titles of level 2 of a guide (its contents): [id, title]. */
function xeHelpToc(md) {
  return String(md || '').split('\n').filter((l) => /^## /.test(l)).map((l) => {
    const t0 = l.slice(3).trim();
    return [`xh-${t0.toLowerCase().replace(/[^a-z0-9à-ÿ]+/g, '-').replace(/^-|-$/g, '')}`, t0];
  });
}

/** The guide in `lang` ('en' or 'fr'), read once; `done` is called when it arrives. */
function xeHelpLoad(lang, done) {
  if (XE_HELP.text[lang] != null) return XE_HELP.text[lang];
  XE_HELP.text[lang] = '';
  fetch(`help-${lang}.md`).then((r) => r.text()).then((s) => { XE_HELP.text[lang] = s; if (done) done(); })
    .catch((e) => { XE_HELP.text[lang] = `# Help\n\n${e}`; if (done) done(); });
  return '';
}

/** The help window: contents on the left, the guide on the right, English or French. */
function HelpWindow({ close }) {
  const [lang, setLang] = useState(XE_HELP.lang);
  const [, tick] = useState(0);
  const md = xeHelpLoad(lang, () => tick((n) => n + 1));
  const pick = (l) => { XE_HELP.lang = l; setLang(l); };
  const go = (id) => { const el = document.getElementById(id); if (el && el.scrollIntoView) el.scrollIntoView({ block: 'start' }); };
  return html`<div class="xe-modal xe-modal-full" onClick=${(e) => { if (e.target === e.currentTarget) close(); }}>
    <div class="xe-dialog xe-help" role="dialog" aria-label="STORM Editor help">
      <div class="xe-help-bar"><b>STORM Editor · ${lang === 'fr' ? 'Aide' : 'Help'}</b>
        <${Chips} value=${lang} options=${[['en', 'English'], ['fr', 'Français']]} onPick=${pick} />
        <span class="xe-fill"></span><small class="xe-hint">${lang === 'fr' ? 'Manuel complet : volume 4, chapitre 13' : 'Full manual: volume 4, chapter 13'}</small>
        <button class="btn" onClick=${close}>${lang === 'fr' ? 'Fermer' : 'Close'}</button></div>
      <div class="xe-help-body">
        <nav class="xe-help-toc">${xeHelpToc(md).map(([id, t0]) => html`<a href="#" onClick=${(e) => { e.preventDefault(); go(id); }}>${t0}</a>`)}</nav>
        <div class="xe-help-text" dangerouslySetInnerHTML=${{ __html: md ? xeMdToHtml(xeKeys(md)) : '…' }}></div>
      </div>
    </div></div>`;
}

if (typeof module !== 'undefined') module.exports = { xeMdToHtml, xeHelpToc, HelpWindow };
