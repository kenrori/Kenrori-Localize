const key = "kenrori-localize-web-1";
const files = [
  "./",
  "index.html",
  "style.css",
  "app.js",
  "icon.svg",
  "app.webmanifest",
];
self.addEventListener("install", (e) =>
  e.waitUntil(caches.open(key).then((c) => c.addAll(files))),
);
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));
self.addEventListener("fetch", (e) => {
  if (
    e.request.method === "GET" &&
    files.some(
      (p) => new URL(p, self.registration.scope).href === e.request.url,
    )
  ) {
    e.respondWith(
      caches
        .open(key)
        .then((c) => c.match(e.request))
        .then((v) => v || fetch(e.request)),
    );
  }
});
