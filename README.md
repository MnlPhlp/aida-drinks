# Bordgetränke

Offline web app to log drinks on an AIDA cruise. It stores which drink and when, never what it cost, so the cost with
each drink package can be worked out later from the catalog in [`data/drinks.csv`](data/README.md).
Private project, not affiliated with AIDA Cruises.

- Dioxus (Rust, WebAssembly), data in IndexedDB on the device, no server.
- A service worker caches the whole app. "Protokoll" shows "Offline bereit" once it works without a network.
- "Kosten" charts three running totals: every drink paid separately, and ALL IN and FUN with their price plus what they
  do not cover.
- "Daten teilen" exports the log joined with current prices, and the catalog including corrections, as CSV.

## Install before the cruise

Open the site once with internet, install it, open it from the home screen and wait for "Offline bereit".

- Android: Chrome menu, "App installieren".
- iPhone: Safari, share button, "Zum Home-Bildschirm". The installed app has its own storage, so log only there.

Clearing the browser's site data deletes the log. Export now and then.

## What to log

Everything charged to the cabin card or covered by a package: bars, cafés, à la carte restaurants. Not the free drinks
in the buffet restaurants.

## Development

Needs `dx` 0.8.0-alpha.4 and the `wasm32-unknown-unknown` target.

```sh
just serve   # hot reload
just test
just build   # finished site in dist/public
```

A push to `main` deploys to GitHub Pages (`.github/workflows/deploy.yml`).
