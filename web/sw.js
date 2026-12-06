var CACHE = "blip-v1032";

// The control deck, from jsDelivr at a pinned tag (github.com/jacobandresen/blip-deck): cached like our own files.
var DECK = "https://cdn.jsdelivr.net/gh/jacobandresen/blip-deck@v3.1.1/";
// Pairing and the link for Play with a friend (github.com/jacobandresen/blip-net), the same way.
var NET = "https://cdn.jsdelivr.net/gh/jacobandresen/blip-net@v1.3.0/";

var ASSETS = [
  "/blip/",
  "/blip/index.html",
  "/blip/home.html",
  "/blip/home.css",
  "/blip/home.js",
  "/blip/blip-logo.svg",
  "/blip/blip-manual-cover.svg",
  "/blip/arcade.css",
  "/blip/arcade.js",
  "/blip/guide.html",
  "/blip/guide.css",
  "/blip/guide.js",
  "/blip/guide-manifest.json",
  "/blip/guide-icon-180.png",
  "/blip/guide-icon-192.png",
  "/blip/guide-icon-512.png",
  "/blip/guide-icon-maskable-512.png",
  "/blip/about.html",
  "/blip/api.html",
  "/blip/history.html",
  "/blip/games.html",
  "/blip/make.html",
  "/blip/manual/alcorn-pong.jpg",
  "/blip/manual/amiga-1200.jpg",
  "/blip/manual/arcade-museum.jpg",
  "/blip/manual/bubble-bobble-cabinet.jpg",
  "/blip/manual/bushnell.jpg",
  "/blip/manual/capcom-hq.jpg",
  "/blip/manual/computer-space.jpg",
  "/blip/manual/ed-logg.jpg",
  "/blip/manual/gremlin-hustle.jpg",
  "/blip/manual/gun-fight-ad.jpg",
  "/blip/manual/idestam.jpg",
  "/blip/manual/nishikado.jpg",
  "/blip/manual/nokia-6110.jpg",
  "/blip/manual/p38.jpg",
  "/blip/manual/paperboy-row.jpg",
  "/blip/manual/pong-prototype.jpg",
  "/blip/manual/sf2-cabinet.jpg",
  "/blip/manual/snake-museum.jpg",
  "/blip/manual/space-invaders-cabinet.jpg",
  "/blip/manual/taito-station.jpg",
  "/blip/manual/wozniak-1983.jpg",
  "/blip/controls.html",
  "/blip/manifest.json",
  DECK + "dist/blip-deck.js",
  NET + "dist/blip-net.js",
  "/blip/blip.css",
  "/blip/blip_core.js",
  "/blip/controller.js",
  "/blip/cabinet.js",
  "/blip/aisle.js",
  "/blip/room.js",
  "/blip/machine-deck.html",
  "/blip/press-start-2p.woff2",
  "/blip/caveat.woff2",
  "/blip/mrs-saint-delafield.woff2",
  "/blip/game.html",
  "/blip/game.js",
  "/blip/blip_net.js", "/blip/lobby.html", "/blip/wifi.html",
  "/blip/howler.min.js",
  "/blip/mq_js_bundle.js",
  "/blip/howler_audio_plugin.js",
  "/blip/favicon.ico",
  "/blip/favicon.svg",
  "/blip/favicon-32.png",
  "/blip/icon.svg",
  "/blip/icon-192.png",
  "/blip/icon-512.png",
  "/blip/apple-touch-icon.png",
  "/blip/operator-jacob.jpg",
  "/blip/operator-bjorn.jpg",
  "/blip/claude-avatar.svg",
  "/blip/codex-avatar.svg",
  "/blip/copilot-avatar.svg",
  "/blip/bouncer/index.html",
  "/blip/bouncer/index.wasm",
  "/blip/bouncer/manifest.json",
  "/blip/bouncer/icon-180.png",
  "/blip/bouncer/icon-192.png",
  "/blip/bouncer/icon-512.png",
  "/blip/bouncer/icon-maskable-512.png",
  "/blip/bouncer/screenshot.png",
  "/blip/bouncer/attract.webp",
  "/blip/bouncer/attract.png",
  "/blip/defender/index.html",
  "/blip/defender/index.wasm",
  "/blip/defender/manifest.json",
  "/blip/defender/icon-180.png",
  "/blip/defender/icon-192.png",
  "/blip/defender/icon-512.png",
  "/blip/defender/icon-maskable-512.png",
  "/blip/defender/screenshot.png",
  "/blip/defender/attract.webp",
  "/blip/defender/attract.png",
  "/blip/rally/index.html",
  "/blip/rally/index.wasm",
  "/blip/rally/manifest.json",
  "/blip/rally/icon-180.png",
  "/blip/rally/icon-192.png",
  "/blip/rally/icon-512.png",
  "/blip/rally/icon-maskable-512.png",
  "/blip/rally/screenshot.png",
  "/blip/rally/attract.webp",
  "/blip/rally/attract.png",
  "/blip/serpent/index.html",
  "/blip/serpent/index.wasm",
  "/blip/serpent/manifest.json",
  "/blip/serpent/icon-180.png",
  "/blip/serpent/icon-192.png",
  "/blip/serpent/icon-512.png",
  "/blip/serpent/icon-maskable-512.png",
  "/blip/serpent/screenshot.png",
  "/blip/serpent/attract.webp",
  "/blip/serpent/attract.png",
  "/blip/meteors/index.html",
  "/blip/meteors/index.wasm",
  "/blip/meteors/manifest.json",
  "/blip/meteors/icon-180.png",
  "/blip/meteors/icon-192.png",
  "/blip/meteors/icon-512.png",
  "/blip/meteors/icon-maskable-512.png",
  "/blip/meteors/screenshot.png",
  "/blip/meteors/attract.webp",
  "/blip/meteors/attract.png",
  "/blip/brawler/index.html",
  "/blip/brawler/index.wasm",
  "/blip/brawler/manifest.json",
  "/blip/brawler/icon-180.png",
  "/blip/brawler/icon-192.png",
  "/blip/brawler/icon-512.png",
  "/blip/brawler/icon-maskable-512.png",
  "/blip/brawler/screenshot.png",
  "/blip/brawler/attract.webp",
  "/blip/brawler/attract.png",
  "/blip/brawler/card.png",
  "/blip/bubbler/index.html",
  "/blip/bubbler/index.wasm",
  "/blip/bubbler/manifest.json",
  "/blip/bubbler/icon-180.png",
  "/blip/bubbler/icon-192.png",
  "/blip/bubbler/icon-512.png",
  "/blip/bubbler/icon-maskable-512.png",
  "/blip/bubbler/screenshot.png",
  "/blip/bubbler/attract.webp",
  "/blip/bubbler/attract.png",
  "/blip/raider/index.html",
  "/blip/raider/index.wasm",
  "/blip/raider/manifest.json",
  "/blip/raider/icon-180.png",
  "/blip/raider/icon-192.png",
  "/blip/raider/icon-512.png",
  "/blip/raider/icon-maskable-512.png",
  "/blip/raider/screenshot.png",
  "/blip/raider/attract.webp",
  "/blip/raider/attract.png",
  "/blip/adder/index.html",
  "/blip/adder/index.wasm",
  "/blip/adder/manifest.json",
  "/blip/adder/icon-180.png",
  "/blip/adder/icon-192.png",
  "/blip/adder/icon-512.png",
  "/blip/adder/icon-maskable-512.png",
  "/blip/adder/screenshot.png",
  "/blip/adder/attract.webp",
  "/blip/adder/attract.png",
  "/blip/warlock/index.html",
  "/blip/warlock/index.wasm",
  "/blip/warlock/manifest.json",
  "/blip/warlock/icon-180.png",
  "/blip/warlock/icon-192.png",
  "/blip/warlock/icon-512.png",
  "/blip/warlock/icon-maskable-512.png",
  "/blip/warlock/screenshot.png",
  "/blip/warlock/attract.webp",
  "/blip/warlock/attract.png",
  "/blip/warlock/card.png",
  "/blip/rounds/index.html",
  "/blip/rounds/index.wasm",
  "/blip/rounds/manifest.json",
  "/blip/rounds/icon-180.png",
  "/blip/rounds/icon-192.png",
  "/blip/rounds/icon-512.png",
  "/blip/rounds/icon-maskable-512.png",
  "/blip/rounds/screenshot.png",
  "/blip/rounds/attract.webp",
  "/blip/rounds/attract.png",
  "/blip/kubo/index.html",
  "/blip/kubo/index.wasm",
  "/blip/kubo/manifest.json",
  "/blip/kubo/icon-180.png",
  "/blip/kubo/icon-192.png",
  "/blip/kubo/icon-512.png",
  "/blip/kubo/icon-maskable-512.png",
  "/blip/kubo/screenshot.png",
  "/blip/kubo/attract.webp",
  "/blip/kubo/attract.png",
  "/blip/coast/index.html",
  "/blip/coast/index.wasm",
  "/blip/coast/manifest.json",
  "/blip/coast/icon-180.png",
  "/blip/coast/icon-192.png",
  "/blip/coast/icon-512.png",
  "/blip/coast/icon-maskable-512.png",
  "/blip/coast/screenshot.png",
  "/blip/coast/attract.webp",
  "/blip/coast/attract.png",
];

self.addEventListener("install", function (e) {
  e.waitUntil(
    caches.open(CACHE).then(function (cache) {
      // cache: 'reload' skips the HTTP cache (Pages serves max-age=600), or a
      // new version can install the previous version's files.
      return cache.addAll(ASSETS.map(function (u) {
        return new Request(u, { cache: "reload" });
      }));
    }),
  );
  self.skipWaiting();
});

self.addEventListener("activate", function (e) {
  e.waitUntil(
    caches.keys().then(function (keys) {
      return Promise.all(
        keys
          .filter(function (k) {
            return k !== CACHE;
          })
          .map(function (k) {
            return caches.delete(k);
          }),
      );
    }),
  );
  self.clients.claim();
});

// Cache-first for same-origin assets and the pinned deck and link. Other cross-origin
// requests bypass the cache entirely so they always hit the network.
self.addEventListener("fetch", function (e) {
  if (e.request.method !== "GET") return;
  var url = new URL(e.request.url);
  if (url.origin !== self.location.origin && url.href.indexOf(DECK) !== 0 && url.href.indexOf(NET) !== 0) return;
  // PR previews live inside this worker's scope; cache-first would pin a
  // preview to its first version.
  if (url.pathname.indexOf("/pr-preview/") !== -1) return;
  var key = url.origin + url.pathname;
  e.respondWith(
    caches.open(CACHE).then(function (cache) {
      return cache.match(key).then(function (cached) {
        if (cached) return cached;
        return fetch(e.request).then(function (response) {
          if (response.ok) cache.put(key, response.clone());
          return response;
        });
      });
    }),
  );
});
