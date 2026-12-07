# BaoBaB browser companion

A static Vue 3 + Vite application. No Python service, user account, database or backend is required.

## Local development

```sh
npm install
npm test
npm run dev
```

Open the localhost URL in desktop Chrome or Edge, click **Connect device**, select the BaoBaB USB serial port and grant permission. The Connect gesture also unlocks Web Audio for the session.

## Client-side birdsong

The companion plays an original synthesized bird-call sequence using Web Audio. It does not download audio, access a microphone, or test a physical BaoBaB speaker. The user confirms whether they heard it.

## Serial protocol

See `PROTOCOL.md` at the repository docs path. The browser recognises a device line containing:

```
BAOBAB/1 HELLO OK 1
BAOBAB/1 EVENT AUDIO_PLAY <request-id> birdsong
```

It responds with:

```
BAOBAB/1 AUDIO_RESULT <request-id> PASS
BAOBAB/1 AUDIO_RESULT <request-id> FAIL
```

Firmware/console integration is a separate required step. Until the matching device-side event emitter and result command are installed, the audio card will not be triggered by the physical Welcome test. Do not treat a browser-only playback as a completed device diagnostic.

## Production build

```sh
npm run build
```

The output is `dist/`, a static directory suitable for Cloudflare R2 behind a custom domain.
