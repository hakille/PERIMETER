// Service worker minimal pour la démo PWA (cache local, rien d'envoyé).
const CACHE = 'perimeter-demo-v1';
self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(['index.html', 'manifest.json', 'icon.svg', 'icon-192.png', 'icon-512.png'])));
});
self.addEventListener('fetch', (e) => {
  e.respondWith(caches.match(e.request).then((r) => r || fetch(e.request)));
});
