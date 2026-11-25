// Assemble ui/dist: our sources + vendored libraries and map assets (offline, no CDN).
import { cpSync, mkdirSync, rmSync } from 'node:fs';
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist/lib', { recursive: true });
cpSync('src', 'dist', { recursive: true });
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
console.log('ui/dist ready');
