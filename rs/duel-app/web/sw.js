// SOUL DUEL's service worker: the installed app starts offline (the manual too). build.sh replaces the version below
// with a hash of the build and the page files, so every new build installs a fresh cache; pwa.js reloads the page once when the new worker takes
// over, and the old caches are deleted (the old 'soulduel-fonts' cache of the HTML menus' web fonts too: the HUD's text is baked into
// index.wasm since 2026-11-11, docs/duel/DUEL_LISP_HUD.md §16). Everything is served cache-first from ONE version, so index.html,
// index.js and index.wasm always come from the same build (a network-first index.html could pair a new page with an old
// index.js / index.wasm until the reload).
var VERSION = 'soulduel-@VERSION@';
var FILES = @FILES@;   // build.sh: './' plus every file in the build's dist directory except sw.js
self.addEventListener('install', function (e) {
  e.waitUntil(caches.open(VERSION)
    .then(function (c) { return c.addAll(FILES.map(function (f) { return new Request(f, { cache: 'reload' }); })); })
    .then(function () { return self.skipWaiting(); }));
});
self.addEventListener('activate', function (e) {
  e.waitUntil(caches.keys()
    .then(function (ks) { return Promise.all(ks.filter(function (k) { return k !== VERSION; }).map(function (k) { return caches.delete(k); })); })
    .then(function () { return self.clients.claim(); }));
});
self.addEventListener('fetch', function (e) {
  if (e.request.method !== 'GET') return;
  var u = new URL(e.request.url);
  if (u.origin !== location.origin) return;
  if (/\/data\//.test(u.pathname)) return;   // the data files (BEVY_PORT §7.3): never the cache, always the network (the page fetches them no-store); no data/ is a plain 404
  e.respondWith(caches.open(VERSION).then(function (c) {
    return c.match(e.request, { ignoreSearch: true }).then(function (r) { return r || fetch(e.request); });
  }));
});
