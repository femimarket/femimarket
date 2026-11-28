// The app's own files kept in the browser, so the app opens with no connection. SHELL is every file of this build,
// written by the web build: install keeps them all, activate drops what an older build left. Online, every file
// comes from the server and the copy is refreshed, so a new build is used the moment it is served. Offline, the
// copy is used. Everything under /api is the app's data and passes straight through: the app keeps its own copies.
const SHELL = ['/index.html', '/webApp.js', '/styles.css'];
self.addEventListener('install', event => {
    event.waitUntil(caches.open('shell').then(cache => cache.addAll(SHELL)).then(() => self.skipWaiting()));
});
self.addEventListener('activate', event => {
    event.waitUntil(caches.open('shell')
        .then(cache => cache.keys().then(keys => Promise.all(keys.filter(r => !SHELL.includes(new URL(r.url).pathname)).map(r => cache.delete(r)))))
        .then(() => self.clients.claim()));
});
self.addEventListener('fetch', event => {
    const url = new URL(event.request.url);
    if (event.request.method !== 'GET' || url.origin !== self.location.origin || url.pathname.startsWith('/api/')) return;
    const key = event.request.mode === 'navigate' ? '/index.html' : url.pathname;
    event.respondWith(
        fetch(event.request)
            .then(response => {
                if (response.ok) {
                    const copy = response.clone();
                    caches.open('shell').then(cache => cache.put(key, copy));
                }
                return response;
            })
            .catch(() => caches.match(key).then(held => held || Response.error()))
    );
});
