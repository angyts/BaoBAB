# BaoBabConn

Static Vue 3 / Vite companion for BaoBAB over Web Serial. No daemon, account or backend required.

## Local setup

Use Node.js 20 or newer and desktop Chrome or Edge.

```sh
cd companion/web
npm ci
npm test
npm run dev
```

Open the localhost URL printed by Vite. Close other serial terminals, click Connect device and physically open Ethereum on BaoBAB. Read the public address and use disposable Sepolia testnet funds only.

## Production build

```sh
npm run build
npm run preview -- --host 127.0.0.1
```

The static output is `dist/`. Web Serial requires localhost or HTTPS. Production hosting should provide CSP frame-ancestors 'none', Referrer-Policy: no-referrer and X-Content-Type-Options: nosniff headers. The built HTML includes a script-restricting CSP; custom HTTPS RPC and loopback HTTP remain supported.

Transaction speech uses local browser voices. Host simulation and speech are advisory; verify the actual transaction on the device. No raw console or native audio test is exposed.

Use `npm audit` to review dependencies before changing pinned versions. Browser updates do not require firmware flashing.
