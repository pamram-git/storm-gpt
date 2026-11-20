// STORM map themes. Each theme = a Protomaps flavor + post-processing of its layers + relief,
// hillshade, coastline, graticule, military areas, unit and weather colours; the window colours
// follow the same theme name in style.css (body[data-theme=…]).

const QUIET = ['pois', 'address_label', 'roads_oneway'];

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

// Proposal E (validated by P, 20/11/2026): graphite night and graphite day. Neutral greys, low
// luminance, colour kept for tactical meaning: steel-blue friend, brick hostile, ochre unknown and
// routes, sage neutral. The earlier standard, "modern military", "futuristic" and day themes are
// retired; an old choice kept in storage falls back to night.
const THEMES = {
  nuit: {
    label: 'Graphite nuit',
    flavor: (dark) => ({
      ...dark,
      background: '#16181b', earth: '#23262a', water: '#1a1f24',
      park_a: '#212428', park_b: '#212428', wood_a: '#202327', wood_b: '#202327', scrub_a: '#222529', scrub_b: '#222529',
      industrial: '#25282c', hospital: '#25282c', school: '#25282c', aerodrome: '#272a2f', runway: '#43484f',
      buildings: '#1c1f22', pier: '#30343a',
      highway: '#5c626a', highway_casing_early: '#23262a', highway_casing_late: '#23262a',
      major: '#484d54', minor_a: '#33373c', minor_b: '#303439', minor_service: '#2c3035', link: '#484d54', other: '#2c3035',
      bridges_highway: '#5c626a', bridges_major: '#484d54', bridges_minor: '#33373c', bridges_link: '#484d54', bridges_other: '#2c3035',
      railway: '#5a5f66', boundaries: '#7d838a',
      city_label: '#d0d3d7', city_label_halo: '#16181b', subplace_label: '#8b9097', subplace_label_halo: '#16181b',
      state_label: '#7f848b', state_label_halo: '#16181b', country_label: '#b3b8be', ocean_label: '#56606b',
      roads_label_major: '#8b9097', roads_label_major_halo: '#16181b', roads_label_minor: '#6d7279', roads_label_minor_halo: '#16181b',
      landcover: { grassland: '#232629', barren: '#26282b', urban_area: '#25282c', farmland: '#24272a', glacier: '#2e3236', scrub: '#222529', forest: '#202327' },
    }),
    post: (layers) => restyle(layers, { upper: [], spacing: 0, hide: QUIET }),
    shallow: '#1d242a',
    relief: ['interpolate', ['linear'], ['elevation'],
      -700, '#0d1114', -300, '#11161a', -100, '#151b20', -40, '#192026', -10, '#1b2228', -4, '#1d242a', -3, 'rgba(29, 36, 42, 0)'],
    hill: { 'hillshade-exaggeration': 0.45, 'hillshade-shadow-color': '#0a0b0d', 'hillshade-highlight-color': '#8b9097' },
    coast: [{ color: '#5a636c', width: 0.8, opacity: 0.9 }],
    graticule: { step: 0.5, line: '#262b31', width: 0.6, text: '#6a7179' },
    military: '#c7a458',
    unitHalo: '#16181b',
    select: '#dfe1e4',
    contactText: '#e0a093',
    unitText: { color: '#dfe1e4' },
    landcoverOpacity: 0.22,
    ntds: { line: ['#9cc0dc', '#e0806e', '#d8b866'], fill: ['#86a6bf', '#c9705f', '#c7a458'] },
    weather: { text: '#c6c9cd', halo: '#16181b', line: '#6d7882', fill: '#4d5663' },
  },

  jour: {
    label: 'Graphite jour',
    base: 'light',
    flavor: (light) => ({ ...light, water: '#c9d2da', earth: '#e4e3de', background: '#dcdbd5',
      park_a: '#dcddd6', park_b: '#dcddd6', wood_a: '#d6d8d0', wood_b: '#d6d8d0', scrub_a: '#dedfd8', scrub_b: '#dedfd8',
      buildings: '#cfcfca', industrial: '#dadad5', highway: '#f7f7f8', major: '#f1f1f2', minor_a: '#ebebec', minor_b: '#ebebec', link: '#f1f1f2',
      highway_casing_early: '#a3a8ae', highway_casing_late: '#a3a8ae', bridges_highway: '#f7f7f8', bridges_major: '#f1f1f2',
      city_label: '#16181b', subplace_label: '#3a3e43', state_label: '#474c52', boundaries: '#7d838a',
      landcover: { grassland: '#dcddd6', barren: '#e2e1dc', urban_area: '#dadad5', farmland: '#e0e0da', glacier: '#eef0f1', scrub: '#dedfd8', forest: '#d6d8d0' } }),
    post: (layers) => restyle(layers, { upper: [], spacing: 0, hide: QUIET }),
    shallow: '#c9d2da',
    relief: ['interpolate', ['linear'], ['elevation'],
      -700, '#7f93a4', -300, '#93a5b4', -100, '#a7b6c3', -40, '#b6c3ce', -10, '#c2ccd5', -4, '#c9d2da', -3, 'rgba(201, 210, 218, 0)'],
    hill: { 'hillshade-exaggeration': 0.5, 'hillshade-shadow-color': '#596067', 'hillshade-highlight-color': '#f7f7f8' },
    coast: [{ color: '#6d7882', width: 0.8, opacity: 0.9 }],
    graticule: { step: 0.5, line: '#c0c4c9', width: 0.6, text: '#596067' },
    military: '#8a6a1a',
    unitHalo: '#f7f7f8',
    select: '#1f2226',
    contactText: '#9c3424',
    unitText: { color: '#1f2226' },
    landcoverOpacity: 0.18,
    ntds: { line: ['#2f5f86', '#b0432f', '#8a6a1a'], fill: ['#5f88ad', '#c9705f', '#c7a458'] },
    weather: { text: '#1f2226', halo: '#f7f7f8', line: '#596067', fill: '#7a8594' },
  },
};
/** Theme shown when none, or a retired one, is stored. */
const DEFAULT_THEME = 'nuit';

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
window.STORM_THEMES = { THEMES, graticule, DEFAULT_THEME };
