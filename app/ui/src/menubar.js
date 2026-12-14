// STORM — menu bar drawn by the page (lot P9.2 bis, proposal E): it replaces the native menu of
// the window, which Windows draws light and STORM cannot style. Same menus, same ids, same
// shortcuts; a choice calls doMenu(id) in main.js. Labels: dictionary key "menu." + id with "."
// for ":"; items of later tasks are greyed with "(coming)".
const MENUBAR = (() => {
  // [id, kind, shortcut]; kind: 'act' (default), 'check', 'later'; '-' is a separator;
  // { sub: key, items: [...] } a submenu.
  const L = 'later', C = 'check';
  // Fixed shortcut labels on macOS (lot P13.2): ⌘ for Ctrl, ⌘Q to quit.
  const MAC = /Mac/i.test(navigator.platform || navigator.userAgent || '');
  const macKey = (k) => !MAC ? k : k === 'Alt+F4' ? '⌘Q' : k.replace('Ctrl+', '⌘').replace('Alt+', '⌥').replace('Shift+', '⇧');
  const TREE = [
    ['game', [[ 'game:home' ], [ 'game:new' ], [ 'game:create' ], [ 'game:open' ], [ 'game:briefing' ], '-',
      [ 'game:save', 'act', 'Ctrl+S' ], [ 'game:load', 'act', 'Ctrl+O' ], '-', [ 'game:debrief' ], [ 'game:replay' ], '-', [ 'game:quit', 'act', 'Alt+F4' ]]],
    ['time', [[ 'time:play', 'act', 'Space' ], [ 'time:faster', 'act', '+' ], [ 'time:slower', 'act', '−' ], '-', [ 'time:until', 'act' ], [ 'time:stops', 'act' ]]],
    ['view', [{ sub: 'menu.view.ui', items: [[ 'view:ui:nuit' ], [ 'view:ui:jour' ], '-', [ 'view:ui_theme_next' ], [ 'view:ui_theme_prev' ]] },
      { sub: 'menu.view.theme', items: [[ 'view:theme:standard' ], [ 'view:theme:modern' ], [ 'view:theme:futurist' ], [ 'view:theme:jour' ], '-', [ 'view:theme:graphite-nuit' ], [ 'view:theme:graphite-jour' ], '-', [ 'view:map_theme_next' ], [ 'view:map_theme_prev' ]] },
      { sub: 'menu.view.symbols', items: [[ 'view:symb:ntds' ], [ 'view:symb:app6' ]] }, [ 'view:3d', C ], { sub: 'menu.view.exag', items: [[ 'view:exag:1', C ], [ 'view:exag:1.5', C ], [ 'view:exag:2', C ], [ 'view:exag:3', C ], [ 'view:exag:5', C ]] }, { sub: 'menu.view.fly', items: [[ 'view:fly:0.6', C ], [ 'view:fly:6', C ], [ 'view:fly:10', C ], [ 'view:fly:15', C ]] }, [ 'view:altstalk', C ], '-',
      [ 'layer:night', C ], [ 'layer:weather', C ], { sub: 'menu.view.weather', items: [[ 'wx:precip', C ], [ 'wx:cloud', C ], [ 'wx:wind', C ], [ 'wx:fronts', C ]] }, [ 'layer:landcover', C ], [ 'layer:nets', C ], [ 'layer:gnss', C ], [ 'layer:space', C ], [ 'layer:territories', C ], [ 'layer:roezones', C ], [ 'layer:ai', C ], [ 'layer:ranges', C ], '-',
      [ 'view:legend', C ], [ 'view:ares', C ], [ 'view:banner', C ], '-', [ 'act:search', 'act' ], [ 'act:ruler', 'act' ], [ 'act:sight', C ], [ 'act:track', 'act' ], [ 'act:labels', 'act' ], [ 'act:zoom_in', 'act' ], [ 'act:zoom_out', 'act' ]]],
    ['windows', [[ 'panel:oob', 'act', 'F6' ], [ 'panel:card', 'act', 'F2' ], [ 'panel:contacts', 'act', 'F3' ], [ 'panel:journal', 'act', 'F4' ], [ 'panel:ai', 'act', 'F5' ], '-',
      [ 'panel:table', 'act', 'F7' ], [ 'panel:todo', 'act', 'F8' ], [ 'panel:losses', 'act', 'F12' ], [ 'panel:space', 'act' ], [ 'panel:geo', 'act' ], [ 'panel:dbsheet', 'act', 'Ctrl+I' ], '-', [ 'panel:missions', 'act', 'F9' ], [ 'panel:plan', 'act' ], [ 'panel:objectives', 'act' ], [ 'panel:doctrine', 'act', 'F11' ], [ 'panel:why', 'act', 'F10' ]]],
    ['command', [[ 'cmd:mission', 'act' ], [ 'cmd:plan', 'act' ], [ 'cmd:objectives', 'act' ], [ 'cmd:doctrine', 'act' ], [ 'cmd:delegate', 'act' ], [ 'cmd:posts', 'act' ], [ 'cmd:emcon', 'act' ], '-', [ 'act:goto', 'act' ], [ 'act:attack', 'act' ], [ 'act:attack_with', 'act' ], [ 'act:cancel_attack', 'act' ], [ 'act:stop', 'act' ], [ 'act:roe_hold', 'act' ], [ 'act:leave_mission', 'act' ], [ 'act:next_unit', 'act' ], [ 'act:prev_unit', 'act' ]]],
    ['editors', [[ 'edit:scenario' ], [ 'edit:missions' ], [ 'edit:formations' ], [ 'edit:objectives' ], [ 'edit:weather' ]]],
    ['options', [[ 'opt:settings' ], [ 'opt:geo' ], '-', [ 'opt:realism' ], [ 'opt:display' ], [ 'opt:units' ], [ 'opt:time' ],
      { sub: 'menu.opt.lang', items: [[ 'opt:lang:fr', C ], [ 'opt:lang:en', C ]] }, [ 'opt:compact', C ], [ 'opt:flashes', C ], [ 'opt:keys' ]]],
    ['help', [[ 'help:windows' ], [ 'help:space' ], [ 'help:geo' ], [ 'help:scenarios' ], [ 'help:keys' ], [ 'help:palette', 'act', 'Ctrl+K' ], [ 'panel:dbsheet', 'act', 'Ctrl+I' ], '-', [ 'help:update' ], [ 'help:log' ], [ 'help:about' ]]],
  ];
  const checks = new Map();
  let bar = null, open = null, onChoose = () => {};
  const label = (id) => t(`menu.${id.replace(/:/g, '.')}`);

  function item(def) {
    if (def === '-') { const hr = document.createElement('div'); hr.className = 'mb-sep'; return hr; }
    if (def.sub) {
      const wrap = document.createElement('div');
      wrap.className = 'mb-item mb-sub';
      wrap.tabIndex = -1;
      wrap.innerHTML = `<span class="mb-check"></span><span class="mb-label">${escapeHtml(t(def.sub))}</span><span class="mb-key">›</span>`;
      const box = document.createElement('div');
      box.className = 'mb-drop mb-side';
      def.items.forEach((d) => box.appendChild(item(d)));
      wrap.appendChild(box);
      return wrap;
    }
    const [id, kind = 'act'] = def;
    // Shortcuts come from the key map, which the player may change (lot P9.9).
    const key = id in KEYS.defaults ? KEYS.label(KEYS.map()[id]) : macKey(def[2] || '');
    const b = document.createElement('button');
    b.className = 'mb-item';
    b.dataset.id = id;
    b.disabled = kind === L;
    b.innerHTML = `<span class="mb-check${kind === C ? ' box' : ''}"></span><span class="mb-label">${escapeHtml(kind === L ? t('menu.later', label(id)) : label(id))}</span><span class="mb-key">${escapeHtml(key)}</span>`;
    if (kind === C) { b.setAttribute('role', 'menuitemcheckbox'); b.classList.toggle('on', !!checks.get(id)); }
    b.onclick = (e) => { e.stopPropagation(); close(); onChoose(id); };
    return b;
  }

  function close() {
    if (open) { open.classList.remove('open'); open = null; }
  }

  function render() {
    bar.replaceChildren();
    for (const [key, items] of TREE) {
      const top = document.createElement('div');
      top.className = 'mb-top';
      const b = document.createElement('button');
      // The first menu (simulation: home, new, save, debriefing, quit) is the STORM mark itself (P, 21/11/2026).
      b.className = key === 'game' ? 'mb-title mb-brand' : 'mb-title';
      b.textContent = key === 'game' ? 'STORM' : t(`menu.${key}`);
      b.setAttribute('aria-haspopup', 'true');
      const drop = document.createElement('div');
      drop.className = 'mb-drop';
      items.forEach((d) => drop.appendChild(item(d)));
      b.onclick = (e) => { e.stopPropagation(); const was = open === top; close(); if (!was) { top.classList.add('open'); open = top; } };
      b.onmouseenter = () => { if (open && open !== top) { close(); top.classList.add('open'); open = top; } };
      top.append(b, drop);
      bar.appendChild(top);
    }
    const k = document.createElement('span');
    k.className = 'mb-hint';
    k.textContent = `${t('menu.help.palette')}  ${macKey('Ctrl+K')}`;
    bar.appendChild(k);
  }

  return {
    /** Draw the bar in `el`; `choose(id)` carries out a choice. */
    mount(el, choose) {
      bar = el; onChoose = choose;
      render();
      document.addEventListener('click', close);
      document.addEventListener('keydown', (e) => { if (e.key === 'Escape') close(); });
      onLang(render);
    },
    /** Redraw (after a change of the shortcuts). */
    refresh() { if (bar) render(); },
    /** Every available choice of the menus, for the command palette: { id, label, path, key, check }. */
    actions() {
      const out = [];
      const walk = (defs, path) => {
        for (const d of defs) {
          if (d === '-') continue;
          if (d.sub) { walk(d.items, [...path, t(d.sub)]); continue; }
          const [id, kind = 'act'] = d;
          if (kind === L) continue;
          out.push({ id, label: label(id), path: path.join(' › '), key: KEYS.label(KEYS.map()[id]), check: kind === C ? !!checks.get(id) : null });
        }
      };
      for (const [top, items] of TREE) walk(items, [label(top)]);
      return out;
    },
    /** Tick or untick a check item. */
    check(id, on) {
      checks.set(id, on);
      const b = bar && bar.querySelector(`button[data-id="${id}"]`);
      if (b) b.classList.toggle('on', on);
    },
  };
})();
