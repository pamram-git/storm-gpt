# STORM application shell — security settings (lot D1)

The interface runs offline in the Tauri 2 webview (WebView2 on Windows, WebKit elsewhere). Its
pages, scripts, styles, fonts and map assets are all served by the application itself; the only
other sources are STORM's two file protocols (`storm:` and `stormimg:`, see `src-tauri/src/main.rs`)
and Tauri's IPC. The settings below let nothing else in.

## Content security policy (`src-tauri/tauri.conf.json`, `app.security.csp`)

JSON has no comments, so each directive is explained here. On Windows a custom protocol `x` is
served as `http://x.localhost`; on Linux and macOS as `x://localhost`. Both spellings are listed.

| Directive | Value | Why |
|---|---|---|
| `default-src` | `'self'` | Anything not listed below comes from the application only. |
| `script-src` | `'self'` | The application's own scripts (`boot.js`, the classic scripts it loads, `lib/*`, the dynamic `import()` of MapLibre in `imagery.js`). No inline script, no `eval`, no handler written in the markup (`onclick="…"`: replaced by listeners in `panels.js`). Tauri adds the SHA-256 of every bundled `.js`/`.mjs` file to this directive at build time; it injects its own IPC scripts outside the CSP. |
| `style-src` | `'self'` | Style sheets of the application (`style.css`, `panel.css`, `lib/maplibre-gl.css`). No `<style>` element is created anywhere (checked in `app/ui/src`, MapLibre GL JS 6.19, milsymbol, htm/Preact, pmtiles). |
| `style-src-attr` | `'unsafe-inline'` | The cards, legends and windows built as HTML strings carry `style="…"` attributes (bar widths, colours of a side or a ring). Only attributes are allowed: a `<style>` element stays blocked. Styles set from script (`el.style.x = …`, Preact's `style` prop, MapLibre's markers) are not covered by CSP and need nothing. |
| `img-src` | `'self' data: blob: stormimg: http://stormimg.localhost storm: http://storm.localhost` | Interface pictures (`img/`, sprites); platform photos through `stormimg:` (`photos.js`, `convertFileSrc(…, 'stormimg')`); `storm:` for map files read as pictures; `data:` for the SVG icons of `maplibre-gl.css`, the milsymbol symbols (`toDataURL`) and the night and weather canvases; `blob:` for MapLibre's image decoding fallback. |
| `font-src` | `'self'` | IBM Plex Sans Condensed in `fonts-ui/`. Map labels use the glyph files in `fonts/`, fetched (see `connect-src`), not fonts. |
| `connect-src` | `'self' ipc: http://ipc.localhost storm: http://storm.localhost stormimg: http://stormimg.localhost data: blob:` | `'self'`: sprites, `land.json`, `world.json`, glyphs. `ipc:`: Tauri's command channel (without it Tauri falls back to a slower path). `storm:`: the PMTiles archives, terrain and bathymetry read by the `pmtiles://` protocol. `stormimg:`: pictures fetched by script. `data:`: MapLibre fetches the night and weather overlays given as `data:` URLs. `blob:`: object URLs read back by MapLibre. No address outside the computer. |
| `worker-src` | `'self' blob:` | MapLibre's worker (`lib/maplibre-gl-worker.mjs`, given by `setWorkerUrl`); `blob:` for the module wrapper MapLibre builds when the worker URL is on another origin. |
| `child-src` | `'self' blob:` | Same as `worker-src`, for engines that still read workers from `child-src`. |
| `frame-src` | `'none'` | No frame anywhere in the interface. |
| `object-src` | `'none'` | No plug-in content. |
| `base-uri` | `'self'` | A `<base>` element cannot redirect relative addresses. |
| `form-action` | `'none'` | No form is ever submitted (inputs are read by script). |

A violation is written to the session log (`Help > Diagnostic log`, `securitypolicyviolation`
listener in `ui/src/i18n.js`) in every build; in a debug build (`cargo build -p storm-app`, without
`--release`) it also shows in the developer tools console (right click > Inspect).

## No global Tauri object (`app.withGlobalTauri: false`)

`ui/tauri-bridge.mjs` takes from `@tauri-apps/api` (pinned to the minor version of the `tauri`
crate) only `invoke`, `convertFileSrc`, `Channel`, `listen`, `emit` and `emitTo`. `ui/build.mjs`
bundles it with esbuild into `dist/lib/tauri.js`, loaded first by both pages; the classic scripts
read the frozen `window.STORM_TAURI` (null in a plain browser).

## Capabilities (`src-tauri/capabilities/default.json`)

Only the four event commands (`core:event:allow-listen`, `-unlisten`, `-emit`, `-emit-to`) for the
map window and the panel windows. STORM's own commands are not gated by capabilities (no app ACL
manifest); the window-state plugin restores windows from Rust and needs no JS permission. There is
no file system, dialog, shell, HTTP or opener plugin: scenarios, saves and geographic packs are read
and written by STORM's commands in its own folders, and the lists the player chooses from are built
by those commands.

## Text inserted as HTML

Every value read from a file (scenario, save, database, log) that goes into an HTML string passes
through `escapeHtml` (`ui/src/i18n.js`: `& < > " '`), used as `esc`/`escHtml` in `main.js` and
`panels.js` and as `PHOTO.esc` in `photos.js`. Preact/htm templates escape by themselves; the four
`dangerouslySetInnerHTML` blocks of `panels.js` receive HTML already escaped (sheet sources, ranges,
help pages through `mdToHtml`).
