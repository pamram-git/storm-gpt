// Assemble editor-ui/dist (lot P18.1): STORM Editor's own sources, the modules shared with STORM's
// interface (one source: ../ui/src) and the same vendored libraries and map assets (offline, no
// CDN), taken from ../ui/node_modules (npm install in ../ui first).
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';

const UI = '../ui';
if (!existsSync(`${UI}/node_modules/esbuild`)) { console.error('editor-ui: run "npm install" in app/ui first'); process.exit(1); }
const { buildSync } = createRequire(import.meta.url)(`${UI}/node_modules/esbuild`);
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist/lib', { recursive: true });
cpSync('src', 'dist', { recursive: true });
// Modules of STORM's interface reused as they are (lots ED1 to ED4 kept them apart for this).
export const SHARED = ['i18n.js', 'sound.js', 'photos.js', 'components.js', 'themes.js', 'edcat.js', 'edoob.js', 'edcheck.js', 'edwizard.js', 'mapsearch.js', 'land.json', 'style.css', 'panel.css'];
for (const f of SHARED) cpSync(`${UI}/src/${f}`, `dist/${f}`);
// Tauri API: the same bridge as STORM (lot D1), bundled into one classic script.
buildSync({ entryPoints: [`${UI}/tauri-bridge.mjs`], bundle: true, format: 'iife', outfile: 'dist/lib/tauri.js', legalComments: 'inline', logLevel: 'warning' });
const NM = `${UI}/node_modules`;
for (const f of ['maplibre-gl.mjs', 'maplibre-gl-worker.mjs', 'maplibre-gl.css']) cpSync(`${NM}/maplibre-gl/dist/${f}`, `dist/lib/${f}`);
cpSync(`${NM}/milsymbol/dist/milsymbol.js`, 'dist/lib/milsymbol.js');
cpSync(`${NM}/htm/preact/standalone.umd.js`, 'dist/lib/htm-preact.js');
cpSync(`${NM}/pmtiles/dist/pmtiles.js`, 'dist/lib/pmtiles.js');
cpSync(`${NM}/@protomaps/basemaps/dist/basemaps.js`, 'dist/lib/basemaps.js');
cpSync(`${UI}/vendor`, 'dist', { recursive: true });
mkdirSync('dist/fonts-ui', { recursive: true });
for (const sub of ['latin', 'latin-ext']) for (const w of [400, 500, 600, 700]) {
  const f = `ibm-plex-sans-condensed-${sub}-${w}-normal.woff2`;
  cpSync(`${NM}/@fontsource/ibm-plex-sans-condensed/files/${f}`, `dist/fonts-ui/${f}`);
}
// Each script and style sheet asked for with a hash of its content (as in ../ui/build.mjs).
const hash = (f) => createHash('sha256').update(readFileSync(`dist/${f}`)).digest('hex').slice(0, 10);
const boot = readFileSync('dist/boot.js', 'utf8').replace(/'((?:lib\/)?[\w.-]+\.js)'/g, (_, f) => `'${f}?h=${hash(f)}'`);
writeFileSync('dist/boot.js', boot);
const stamp = (text) => text.replace(/(src|href)="([^":?]+\.(?:js|mjs|css))"/g, (_, a, f) => `${a}="${f}?h=${hash(f)}"`);
writeFileSync('dist/index.html', stamp(readFileSync('dist/index.html', 'utf8')));
console.log('editor-ui/dist ready');
