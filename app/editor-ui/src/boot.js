// Start of STORM Editor (lot P18.1): MapLibre GL JS 6 is an ES module only, so it is imported here
// and exposed as the `maplibregl` global, then the classic scripts load in order (as STORM's map).
import * as maplibregl from './lib/maplibre-gl.mjs';

maplibregl.setWorkerUrl(new URL('./lib/maplibre-gl-worker.mjs', import.meta.url).href);
window.maplibregl = maplibregl;

const SCRIPTS = ['lib/tauri.js', 'lib/htm-preact.js', 'lib/milsymbol.js', 'lib/pmtiles.js', 'lib/basemaps.js', 'i18n.js', 'sound.js', 'photos.js',
  'components.js', 'themes.js', 'edcat.js', 'edoob.js', 'edcheck.js', 'edwizard.js', 'mapsearch.js', 'edlogic.js', 'edmission.js', 'edframe.js', 'edevents.js', 'edroute.js', 'edactions.js', 'edmenu.js', 'edmap.js', 'edhelp.js', 'editor.js'];
for (const src of SCRIPTS) {
  const s = document.createElement('script');
  s.src = src;
  s.async = false;   // executed in list order
  document.body.appendChild(s);
}

// Lot P21: interface sounds only (shared module of STORM's interface): a soft tick on each button and
// the first gesture of the user starts the audio. Preferences are the editor's own (storm.sound.*).
window.addEventListener('click', (e) => {
  if (typeof SOUND === 'undefined' || !SOUND || !e.target || !e.target.closest) return;
  const b = e.target.closest('button, [role="button"], summary');
  if (b && !b.disabled) SOUND.play('click');
}, true);
