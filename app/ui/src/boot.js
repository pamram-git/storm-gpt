// Start of the map window (lot P10.107): MapLibre GL JS 6 is an ES module only, so it is imported
// here and exposed as the `maplibregl` global the classic scripts use, then they load in order.
import * as maplibregl from './lib/maplibre-gl.mjs';

// The worker sits next to the bundle; given explicitly because the automatic lookup only works
// on http(s) pages (Windows serves the app from http://tauri.localhost, Linux from tauri://).
maplibregl.setWorkerUrl(new URL('./lib/maplibre-gl-worker.mjs', import.meta.url).href);
window.maplibregl = maplibregl;

const SCRIPTS = ['lib/tauri.js', 'lib/milsymbol.js', 'lib/pmtiles.js', 'lib/basemaps.js', 'i18n.js', 'sound.js', 'photos.js', 'themes.js', 'menubar.js', 'mapsearch.js', 'main.js', 'weather.js', 'packs.js', 'legend.js'];
for (const src of SCRIPTS) {
  const s = document.createElement('script');
  s.src = src;
  s.async = false;   // executed in list order
  document.body.appendChild(s);
}
