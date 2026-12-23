// The service worker of KORU, written into the site by src/server/pwa.rs (a browser only
// takes a script here). Every site of the author lives on the same address, so the caches
// are shared: this worker only reads and deletes the ones named after KORU.
const PREFIX = 'koru-';
const CACHE = PREFIX + '__VERSION__';
const BASE = '__BASE__/';
const LANGS = __LANGS__;
// Enough to open the home page without network, in every language.
const PRECACHE = __PRECACHE__;

// The language of an address, else the browser's, else French.
function langOf(url) {
  const asked = [url.pathname.slice(BASE.length).split('/')[0], ...(navigator.languages || [])];
  return asked.map((l) => l.slice(0, 2).toLowerCase()).find((l) => LANGS.includes(l)) || LANGS[0];
}

self.addEventListener('install', (event) => {
  // 'reload': an old copy kept by the browser must not enter the new cache.
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    await cache.addAll(PRECACHE.map((url) => new Request(url, { cache: 'reload' })));
    // The page open during the first visit was loaded before this worker: kept too.
    const pages = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
    await Promise.all(pages
      .map((client) => client.url.split('#')[0])
      .filter((url) => url.startsWith(self.location.origin + BASE))
      .map((url) => cache.add(url).catch(() => {})));
    await self.skipWaiting();
  })());
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith(PREFIX) && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

async function fetchAndKeep(event) {
  const response = await fetch(event.request);
  if (response.ok && response.type === 'basic') {
    const copy = response.clone();
    event.waitUntil(caches.open(CACHE).then((cache) => cache.put(event.request, copy)).catch(() => {}));
  }
  return response;
}

// Pages: the network first (the latest version), then the copy, then the offline page.
async function page(event, url) {
  try {
    return await fetchAndKeep(event);
  } catch {
    const cache = await caches.open(CACHE);
    const home = BASE + langOf(url) + '/';
    if (url.pathname === BASE) return Response.redirect(home);
    return (await cache.match(event.request, { ignoreSearch: true }))
      || (await cache.match(home + 'offline/'))
      || Response.error();
  }
}

// Files (styles, game, pictures): the copy at once, refreshed behind.
async function file(event) {
  const cache = await caches.open(CACHE);
  const copy = await cache.match(event.request);
  const fresh = fetchAndKeep(event);
  if (!copy) return fresh;
  event.waitUntil(fresh.catch(() => {}));
  return copy;
}

self.addEventListener('fetch', (event) => {
  const url = new URL(event.request.url);
  if (event.request.method !== 'GET' || url.origin !== self.location.origin || !url.pathname.startsWith(BASE)) return;
  event.respondWith(event.request.mode === 'navigate' ? page(event, url) : file(event));
});
