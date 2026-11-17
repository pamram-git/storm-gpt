// Assemble ui/dist: our sources + vendored libraries (offline, no CDN).
import { cpSync, mkdirSync, rmSync } from 'node:fs';
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist/lib', { recursive: true });
cpSync('src', 'dist', { recursive: true });
cpSync('node_modules/maplibre-gl/dist/maplibre-gl.js', 'dist/lib/maplibre-gl.js');
cpSync('node_modules/maplibre-gl/dist/maplibre-gl.css', 'dist/lib/maplibre-gl.css');
cpSync('node_modules/milsymbol/dist/milsymbol.js', 'dist/lib/milsymbol.js');
console.log('ui/dist ready');
