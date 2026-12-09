// Tauri API of the interface (lot D1, hardening): `app.withGlobalTauri` is off, so the webview no
// longer carries the whole `window.__TAURI__` object. This module takes from the `@tauri-apps/api`
// package only the functions STORM uses; build.mjs bundles it (esbuild) into lib/tauri.js, a
// classic script loaded first in both pages. The classic scripts read `window.STORM_TAURI`, with
// the same shape as before (`core.invoke`, `event.listen`…), or null outside Tauri (preview of
// the pages in a browser).
import { invoke, convertFileSrc, Channel } from '@tauri-apps/api/core';
import { listen, emit, emitTo } from '@tauri-apps/api/event';

const inTauri = typeof window.__TAURI_INTERNALS__ === 'object' && window.__TAURI_INTERNALS__ !== null;
const api = inTauri
  ? Object.freeze({
    core: Object.freeze({ invoke, convertFileSrc, Channel }),
    event: Object.freeze({ listen, emit, emitTo }),
  })
  : null;
Object.defineProperty(window, 'STORM_TAURI', { value: api, writable: false, configurable: false, enumerable: false });
