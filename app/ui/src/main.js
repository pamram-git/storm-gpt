// STORM UI — lot L0: Baltic map (offline), a few APP-6 symbols, engine check through Tauri.
const map = new maplibregl.Map({
  container: 'map', center: [19.0, 55.6], zoom: 5.6, minZoom: 3.5, maxBounds: [[-12, 40], [48, 72]], attributionControl: false,
  style: { version: 8, sources: { land: { type: 'geojson', data: 'land.json' } },
    layers: [
      { id: 'sea', type: 'background', paint: { 'background-color': '#12304a' } },
      { id: 'land', type: 'fill', source: 'land', paint: { 'fill-color': '#3d4a36' } },
      { id: 'coast', type: 'line', source: 'land', paint: { 'line-color': '#8fa3b5', 'line-width': 0.7 } } ] } });

const demo = [
  ['SFSPCLFF--', 'HNoMS Skjold', 14.6, 55.2], ['SFAPMFF---', 'F-35A', 16.5, 56.2],
  ['SHSPCLCO--', 'Soobrazitelny', 19.6, 54.75], ['SHGPUCD---', 'S-400 Baltiysk', 19.9, 54.65],
];
map.on('load', () => {
  for (const [sidc, name] of demo) {
    const c = new ms.Symbol(sidc, { size: 26 }).asCanvas();
    map.addImage(sidc, c.getContext('2d').getImageData(0, 0, c.width, c.height));
  }
  map.addSource('units', { type: 'geojson', data: { type: 'FeatureCollection', features: demo.map(([s, n, lo, la]) => (
    { type: 'Feature', properties: { s, n }, geometry: { type: 'Point', coordinates: [lo, la] } })) } });
  map.addLayer({ id: 'units', type: 'symbol', source: 'units', layout: { 'icon-image': ['get', 's'], 'icon-allow-overlap': true } });
  // Labels need offline glyphs (lot P2); names are shown on hover meanwhile.
  const pop = new maplibregl.Popup({ closeButton: false, closeOnClick: false });
  map.on('mousemove', 'units', e => pop.setLngLat(e.lngLat).setText(e.features[0].properties.n).addTo(map));
  map.on('mouseleave', 'units', () => pop.remove());
});

async function engineCheck() {
  const t = window.__TAURI__;
  if (!t) { document.getElementById('ver').textContent = 'engine: not available (browser preview)'; return; }
  const r = await t.core.invoke('engine_check');
  document.getElementById('ver').textContent = `${r.version} · ${r.units} units × ${r.seconds} s · hash ${r.hash}`;
}
engineCheck();
