// Assemble ui/dist: our sources + vendored libraries and map assets (offline, no CDN).
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { buildSync } from 'esbuild';
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist/lib', { recursive: true });
cpSync('src', 'dist', { recursive: true });
// Tauri API (lot D1): the few functions of @tauri-apps/api the interface uses, bundled into one
// classic script (no global `window.__TAURI__`; see tauri-bridge.mjs).
buildSync({ entryPoints: ['tauri-bridge.mjs'], bundle: true, format: 'iife', outfile: 'dist/lib/tauri.js', legalComments: 'inline', logLevel: 'warning' });
// MapLibre GL JS 6: ES module and its worker (loaded by boot.js).
for (const f of ['maplibre-gl.mjs', 'maplibre-gl-worker.mjs']) cpSync(`node_modules/maplibre-gl/dist/${f}`, `dist/lib/${f}`);
cpSync('node_modules/maplibre-gl/dist/maplibre-gl.css', 'dist/lib/maplibre-gl.css');
cpSync('node_modules/milsymbol/dist/milsymbol.js', 'dist/lib/milsymbol.js');
// Preact with htm (MIT), one file without a build step: the panel windows (lot P9).
cpSync('node_modules/htm/preact/standalone.umd.js', 'dist/lib/htm-preact.js');
cpSync('node_modules/pmtiles/dist/pmtiles.js', 'dist/lib/pmtiles.js');
cpSync('node_modules/@protomaps/basemaps/dist/basemaps.js', 'dist/lib/basemaps.js');
// Protomaps basemaps-assets: Noto Sans glyphs (Latin, Latin Extended, Cyrillic, punctuation; OFL) and dark sprites.
cpSync('vendor', 'dist', { recursive: true });
// Interface font (lot P9.2 bis, proposal E): IBM Plex Sans Condensed (OFL-1.1), Latin and Latin Extended.
mkdirSync('dist/fonts-ui', { recursive: true });
for (const sub of ['latin', 'latin-ext']) for (const w of [400, 500, 600, 700]) {
  const f = `ibm-plex-sans-condensed-${sub}-${w}-normal.woff2`;
  cpSync(`node_modules/@fontsource/ibm-plex-sans-condensed/files/${f}`, `dist/fonts-ui/${f}`);
}
// Each script and style sheet is asked for with a hash of its content, so that a webview never
// keeps an old copy after an update (lot P10.107: a panel window ran a stale script).
const hash = (f) => createHash('sha256').update(readFileSync(`dist/${f}`)).digest('hex').slice(0, 10);
const stamp = (text) => text.replace(/(src|href)="([^":?]+\.(?:js|mjs|css))"/g, (_, a, f) => `${a}="${f}?h=${hash(f)}"`);
for (const page of ['index.html', 'panel.html']) writeFileSync(`dist/${page}`, stamp(readFileSync(`dist/${page}`, 'utf8')));
const boot = readFileSync('dist/boot.js', 'utf8').replace(/'((?:lib\/)?[\w.-]+\.js)'/g, (_, f) => `'${f}?h=${hash(f)}'`);
writeFileSync('dist/boot.js', boot);
writeFileSync('dist/index.html', readFileSync('dist/index.html', 'utf8').replace(/boot\.js\?h=\w+/, `boot.js?h=${hash('boot.js')}`));
console.log('ui/dist ready');
