// Service worker for PERIMETER Demo PWA — 100% local offline cache, zero network telemetry.
// Network-first for code (index.html, qr.js, sdk-web/honour.js) so a returning
// visitor never runs a stale demo against a newer SDK; cache is the offline
// fallback only. Bump CACHE whenever the asset list changes.
const CACHE = 'perimeter-demo-v3';
const ASSETS = [
  './',
  'index.html',
  'manifest.json',
  'icon.svg',
  'icon-192.png',
  'icon-512.png',
  'qr.js',
  '../../sdk-web/honour.js'
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE)
      .then((cache) => cache.addAll(ASSETS))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(
        keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))
      ))
      .then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  if (event.request.method !== 'GET') return;
  const url = new URL(event.request.url);
  const isCode = event.request.mode === 'navigate' ||
    url.pathname.endsWith('.html') || url.pathname.endsWith('.js');
  if (isCode) {
    // Network-first: fresh code when online, cached copy only offline.
    event.respondWith(
      fetch(event.request)
        .then((response) => {
          const copy = response.clone();
          caches.open(CACHE).then((cache) => cache.put(event.request, copy));
          return response;
        })
        .catch(() => caches.match(event.request, { ignoreSearch: true }))
    );
    return;
  }
  event.respondWith(
    caches.match(event.request).then((cached) => cached || fetch(event.request))
  );
});
