// STORM map themes (lot P2.6, proposal of 18/11/2026): standard (Protomaps dark), "modern military"
// (C2 console: slate, restrained, technical labels) and "futuristic military" (holographic: black,
// cyan glow, banded sea floor). Each theme = a Protomaps flavor + post-processing of its layers +
// relief, hillshade, coastline, graticule and military-area settings + header colours.

const UPPER = ['places_country', 'places_region', 'water_label_ocean', 'earth_label_islands'];
const QUIET = ['pois', 'address_label', 'roads_oneway'];

// color-relief needs interpolate: near-duplicate stops make flat bands (a contour-like look).
function bands(stops) {
  const out = ['interpolate', ['linear'], ['elevation']];
  for (let i = 0; i < stops.length; i++) {
    const [h, c] = stops[i];
    out.push(h, c);
    if (i + 1 < stops.length) out.push(stops[i + 1][0] - 0.01, c);
  }
  return out;
}

function restyle(layers, { upper, spacing, hide, textColor }) {
  return layers
    .filter((l) => !hide.includes(l.id))
    .map((l) => {
      if (l.type !== 'symbol') return l;
      const layout = { ...l.layout };
      if (upper.includes(l.id) || upper === 'all') {
        layout['text-transform'] = 'uppercase';
        layout['text-letter-spacing'] = spacing;
      }
      const paint = textColor ? { ...l.paint, ...textColor(l) } : l.paint;
      return { ...l, layout, paint };
    });
}

const THEMES = {
  standard: {
    label: 'Standard',
    flavor: (dark) => dark,
    post: (layers) => layers,
    shallow: '#1f4f77',
    relief: ['interpolate', ['linear'], ['elevation'],
      -700, '#03101e', -300, '#071d33', -100, '#0c2c4a', -40, '#123b5f', -10, '#1b4c74', -4, '#1f4f77', -3, 'rgba(31, 79, 119, 0)'],
    hill: { 'hillshade-exaggeration': 0.45, 'hillshade-shadow-color': '#000000', 'hillshade-highlight-color': '#9aa7b4' },
    coast: [],
    graticule: null,
    military: '#d08a3c',
    unitHalo: '#0b1520',
    unitText: { color: '#e6edf3' },
  },

  modern: {
    label: 'Militaire moderne',
    flavor: (dark) => ({
      ...dark,
      background: '#0d1218', earth: '#1a2027', water: '#16293b',
      park_a: '#1a221f', park_b: '#1a221f', wood_a: '#1a221f', wood_b: '#1a221f', scrub_a: '#1c2222', scrub_b: '#1c2222',
      industrial: '#1d2228', hospital: '#1d2228', school: '#1d2228', aerodrome: '#1f262e', runway: '#3a444f',
      buildings: '#161b21', pier: '#2a323b',
      highway: '#56616d', highway_casing_early: '#1a2027', highway_casing_late: '#1a2027',
      major: '#414b56', minor_a: '#2c333b', minor_b: '#2a3038', minor_service: '#262c33', link: '#414b56', other: '#262c33',
      bridges_highway: '#56616d', bridges_major: '#414b56', bridges_minor: '#2c333b', bridges_link: '#414b56', bridges_other: '#262c33',
      railway: '#5b636d', boundaries: '#9aa8b6',
      city_label: '#c9d3dc', city_label_halo: '#0d1218', subplace_label: '#7d8995', subplace_label_halo: '#0d1218',
      state_label: '#6e7c89', state_label_halo: '#0d1218', country_label: '#a9bccd', ocean_label: '#6f93b4',
      roads_label_major: '#7d8995', roads_label_major_halo: '#0d1218', roads_label_minor: '#5f6a75', roads_label_minor_halo: '#0d1218',
      landcover: { grassland: '#1b2220', barren: '#1f2226', urban_area: '#1d2228', farmland: '#1b2121', glacier: '#2a3036', scrub: '#1c2222', forest: '#19211f' },
    }),
    post: (layers) => restyle(layers, { upper: UPPER, spacing: 0.25, hide: QUIET }),
    shallow: '#1b3a55',
    relief: ['interpolate', ['linear'], ['elevation'],
      -700, '#060c14', -300, '#0a1522', -100, '#0f1f31', -40, '#142a40', -10, '#19334c', -4, '#1b3a55', -3, 'rgba(27, 58, 85, 0)'],
    hill: { 'hillshade-exaggeration': 0.5, 'hillshade-shadow-color': '#05080b', 'hillshade-highlight-color': '#8c9aa8' },
    coast: [{ color: '#7fa3c0', width: 0.8, opacity: 0.85 }],
    graticule: { step: 1, line: '#2b3a49', width: 0.6, text: '#6a7f93' },
    military: '#d9a441',
    unitHalo: '#0d1218',
    unitText: { color: '#dfe7ef', upper: true, spacing: 0.08 },
  },

  // Day theme (request of P, 18/11/2026): Protomaps light basemap, light sea-floor shades, dark
  // labels; the night shading shows clearly on it.
  jour: {
    label: 'Jour (clair)',
    base: 'light',
    // Muted, less luminous than the stock light flavor (P's review, 18/11/2026).
    // Darker and more contrasted again (P's review, 20/11/2026): earth one step down, roads kept
    // lighter than the land so they stand out, stronger relief shading.
    flavor: (light) => ({ ...light, water: '#7495b2', earth: '#b6b9b0', background: '#aaaea6',
      park_a: '#a9b2a0', park_b: '#a9b2a0', wood_a: '#a1ab95', wood_b: '#a1ab95', scrub_a: '#adb3a5', scrub_b: '#adb3a5',
      buildings: '#9c9f97', industrial: '#aeafa8', highway: '#d3d0c5', major: '#cbc8bd', minor_a: '#c2c0b6', minor_b: '#c2c0b6', link: '#cbc8bd',
      highway_casing_early: '#8f8e86', highway_casing_late: '#8f8e86', bridges_highway: '#d3d0c5', bridges_major: '#cbc8bd',
      city_label: '#1d262e', subplace_label: '#3b464f', state_label: '#4a5560',
      landcover: { grassland: '#a9b09f', barren: '#b3b2aa', urban_area: '#adaea8', farmland: '#b0b3a3', glacier: '#c3c6c6', scrub: '#aab0a1', forest: '#9ea895' } }),
    post: (layers) => restyle(layers, { upper: UPPER, spacing: 0.15, hide: QUIET }),
    shallow: '#7495b2',
    relief: ['interpolate', ['linear'], ['elevation'],
      -700, '#24496b', -300, '#355c80', -100, '#476f94', -40, '#5a82a5', -10, '#6a90b0', -4, '#7495b2', -3, 'rgba(116, 149, 178, 0)'],
    hill: { 'hillshade-exaggeration': 0.6, 'hillshade-shadow-color': '#353d44', 'hillshade-highlight-color': '#d4d8db' },
    coast: [{ color: '#4f7da6', width: 0.8, opacity: 0.9 }],
    // Dark labels on a light halo (P's review, 20/11/2026: light text on a white halo was unreadable).
    graticule: { step: 1, line: '#a9b5bf', width: 0.6, text: '#2f3a44' },
    military: '#b4561c',
    unitHalo: '#f4f5f1',
    contactText: '#9b0f1c',
    unitText: { color: '#1b2733' },
    landcoverOpacity: 0.18,
    // Darker NTDS colours: the console palette (light blue, light red) vanishes on a light map.
    ntds: { line: ['#0050b4', '#c4102c', '#a87a00'], fill: ['#3d8be0', '#d9343f', '#e0b020'] },
    weather: { text: '#1b2733', halo: '#ffffff', line: '#36597a', fill: '#5d7f9e' },
  },

  futurist: {
    label: 'Militaire futuriste',
    flavor: (dark) => ({
      ...dark,
      background: '#010306', earth: '#040a0f', water: '#021018',
      park_a: '#05100f', park_b: '#05100f', wood_a: '#05100f', wood_b: '#05100f', scrub_a: '#050d0f', scrub_b: '#050d0f',
      industrial: '#061017', hospital: '#061017', school: '#061017', aerodrome: '#071319', runway: '#0e3a44',
      buildings: '#06131a', pier: '#0b2a33',
      highway: '#118592', highway_casing_early: '#040a0f', highway_casing_late: '#040a0f',
      major: '#0c5560', minor_a: '#08343b', minor_b: '#072e35', minor_service: '#062a30', link: '#0c5560', other: '#062a30',
      bridges_highway: '#118592', bridges_major: '#0c5560', bridges_minor: '#08343b', bridges_link: '#0c5560', bridges_other: '#062a30',
      railway: '#0c5560', boundaries: '#ffb13b',
      city_label: '#8ff7ff', city_label_halo: '#010306', subplace_label: '#3fb6c4', subplace_label_halo: '#010306',
      state_label: '#2a8a97', state_label_halo: '#010306', country_label: '#4fe6ff', ocean_label: '#2bb3cc',
      roads_label_major: '#3fb6c4', roads_label_major_halo: '#010306', roads_label_minor: '#2a8a97', roads_label_minor_halo: '#010306',
      landcover: { grassland: '#040c0e', barren: '#050a0d', urban_area: '#061017', farmland: '#040b0d', glacier: '#0a1a20', scrub: '#050d0f', forest: '#04100f' },
    }),
    post: (layers) => restyle(layers, { upper: 'all', spacing: 0.2, hide: QUIET }),
    shallow: '#04303d',
    relief: bands([[-700, '#000a10'], [-400, '#00121b'], [-200, '#001a25'], [-100, '#00222f'], [-60, '#012a38'],
      [-30, '#023341'], [-15, '#033a48'], [-6, '#04303d'], [-3, 'rgba(4, 48, 61, 0)']]),
    hill: { 'hillshade-exaggeration': 0.6, 'hillshade-shadow-color': '#000000', 'hillshade-highlight-color': '#2fd2f0', 'hillshade-accent-color': '#06303a' },
    // Thin coastline whose weight follows the zoom, with a faint glow (revised after P's review, 18/11/2026).
    coast: [
      { color: '#00e5ff', width: ['interpolate', ['linear'], ['zoom'], 5, 1.2, 9, 2.5, 13, 4], opacity: 0.12, blur: 2 },
      { color: '#8ff7ff', width: ['interpolate', ['linear'], ['zoom'], 5, 0.35, 9, 0.6, 13, 1], opacity: 0.75 },
    ],
    graticule: { step: 0.5, line: '#0c3a44', width: 0.5, text: '#2a8a97' },
    military: '#ff4d5e',
    unitHalo: '#010306',
    unitText: { color: '#8ff7ff', upper: true, spacing: 0.15 },
  },
};

/// Graticule lines over the theatre surroundings (GeoJSON, labels carried by the lines).
function graticule(step) {
  const features = [];
  const fmt = (v, pos, neg) => {
    const d = Math.abs(v);
    const deg = Math.floor(d + 1e-9);
    const min = Math.round((d - deg) * 60);
    return `${deg}°${min ? String(min).padStart(2, '0') + "'" : ''}${v >= 0 ? pos : neg}`;
  };
  for (let lon = 0; lon <= 40 + 1e-9; lon += step) {
    features.push({ type: 'Feature', properties: { label: fmt(lon, 'E', 'W') },
      geometry: { type: 'LineString', coordinates: [[lon, 48], [lon, 70]] } });
  }
  for (let lat = 48; lat <= 70 + 1e-9; lat += step) {
    const coords = [];
    for (let lon = 0; lon <= 40; lon += 1) coords.push([lon, lat]);
    features.push({ type: 'Feature', properties: { label: fmt(lat, 'N', 'S') }, geometry: { type: 'LineString', coordinates: coords } });
  }
  return { type: 'FeatureCollection', features };
}
window.STORM_THEMES = { THEMES, graticule };
