// STORM Editor — the context menu of the map (P, 14/12/2026): the look of STORM's orders menu
// (.ctxmenu of style.css), with sub-menus. Items { label, run, disabled, danger } or
// { label, sub: [items] }; '-' separates. Arrows move, Right or Enter opens a sub-menu, Left
// closes it, Enter runs, Escape closes everything; the menus stay inside the window.

const XEMENU = { stack: [], onKey: null, onDown: null };

function xeMenuClose() {
  for (const m of XEMENU.stack) m.el.remove();
  XEMENU.stack = [];
  if (XEMENU.onKey) { window.removeEventListener('keydown', XEMENU.onKey, true); XEMENU.onKey = null; }
  if (XEMENU.onDown) { window.removeEventListener('pointerdown', XEMENU.onDown, true); XEMENU.onDown = null; }
}

/** Drops the sub-menus deeper than `level`. */
function xeMenuTrim(level) {
  while (XEMENU.stack.length > level + 1) XEMENU.stack.pop().el.remove();
}

function xeMenuFocus(level, idx) {
  const m = XEMENU.stack[level];
  if (!m) return;
  const btns = [...m.el.querySelectorAll('.ctx-item:not(:disabled)')];
  if (!btns.length) return;
  m.cur = (idx + btns.length) % btns.length;
  btns[m.cur].focus();
}

/** Opens a menu at window point (x, y); `level` 0 is the menu, 1… its sub-menus. */
function xeMenuOpen(x, y, items, level = 0) {
  if (level === 0) xeMenuClose(); else xeMenuTrim(level - 1);
  const el = document.createElement('div');
  el.className = 'ctxmenu xe-ctx';
  el.setAttribute('role', 'menu');
  const entry = { el, items, cur: -1 };
  for (const it of items) {
    if (it === '-') { const s = document.createElement('div'); s.className = 'ctx-sep'; el.appendChild(s); continue; }
    const b = document.createElement('button');
    b.className = `ctx-item${it.sub ? ' has-sub' : ''}${it.danger ? ' danger' : ''}`;
    b.setAttribute('role', 'menuitem');
    b.disabled = !!it.disabled || (it.sub && !it.sub.length);
    b.textContent = it.label;
    const openSub = () => {
      const r = b.getBoundingClientRect();
      xeMenuOpen(r.right - 2, r.top - 4, it.sub, level + 1);
    };
    b.onmouseenter = () => { if (it.sub && !b.disabled) openSub(); else xeMenuTrim(level); };
    b.onclick = (ev) => {
      ev.stopPropagation();
      if (it.sub) { openSub(); xeMenuFocus(level + 1, 0); return; }
      xeMenuClose();
      if (it.run) it.run();
    };
    el.appendChild(b);
  }
  document.body.appendChild(el);
  XEMENU.stack[level] = entry;
  // Kept inside the window: a sub-menu without room on the right opens on the left.
  const r = el.getBoundingClientRect();
  let left = x, top = y;
  if (left + r.width > window.innerWidth - 4) left = level > 0 ? Math.max(4, x - r.width - (XEMENU.stack[level - 1].el.getBoundingClientRect().width) + 4) : window.innerWidth - r.width - 4;
  if (top + r.height > window.innerHeight - 4) top = Math.max(4, window.innerHeight - r.height - 4);
  el.style.left = `${Math.max(4, left)}px`;
  el.style.top = `${top}px`;
  if (level === 0) {
    XEMENU.onKey = (e) => {
      const lv = XEMENU.stack.length - 1, m = XEMENU.stack[lv];
      if (!m) return;
      const btns = [...m.el.querySelectorAll('.ctx-item:not(:disabled)')];
      const at = btns.indexOf(document.activeElement);
      if (['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight', 'Enter', 'Escape', 'Home', 'End'].includes(e.key)) { e.preventDefault(); e.stopPropagation(); }
      if (e.key === 'Escape') xeMenuClose();
      else if (e.key === 'ArrowDown') xeMenuFocus(lv, at + 1);
      else if (e.key === 'ArrowUp') xeMenuFocus(lv, at < 0 ? -1 : at - 1);
      else if (e.key === 'Home') xeMenuFocus(lv, 0);
      else if (e.key === 'End') xeMenuFocus(lv, -1);
      else if (e.key === 'ArrowLeft' && lv > 0) { xeMenuTrim(lv - 1); xeMenuFocus(lv - 1, XEMENU.stack[lv - 1].cur); }
      else if ((e.key === 'ArrowRight' || e.key === 'Enter') && at >= 0) {
        const b = btns[at];
        if (b.classList.contains('has-sub')) { b.click(); } else if (e.key === 'Enter') b.click();
      }
    };
    XEMENU.onDown = (e) => { if (!XEMENU.stack.some((m) => m.el.contains(e.target))) xeMenuClose(); };
    window.addEventListener('keydown', XEMENU.onKey, true);
    window.addEventListener('pointerdown', XEMENU.onDown, true);
    xeMenuFocus(0, 0);
  }
  return el;
}

if (typeof module !== 'undefined') module.exports = { xeMenuOpen, xeMenuClose };
