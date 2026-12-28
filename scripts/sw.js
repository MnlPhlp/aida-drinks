// Precaches the whole app so it starts without a network. finish_build.py fills in both placeholders and copies
// this file into the build. It is not in public/ because dx would minify the placeholders away.
const PREFIX = "bordgetraenke-";
const CACHE = PREFIX + "__VERSION__";
const FILES = [/*FILES*/];

self.addEventListener("install", (event) => {
  // addAll is all or nothing: a half finished download never replaces a working version.
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) => cache.addAll(FILES.map((file) => new Request(file, { cache: "reload" }))))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  // The origin is shared with other GitHub Pages projects, so only touch our own caches.
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith(PREFIX) && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.method !== "GET" || new URL(request.url).origin !== location.origin) return;
  event.respondWith(
    caches
      .open(CACHE)
      .then((cache) => cache.match(request.mode === "navigate" ? "./" : request, { ignoreSearch: true }))
      .then((hit) => hit ?? fetch(request)),
  );
});
