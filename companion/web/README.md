# BaoBaB browser companion

A static Vue 3 + Vite application for connecting to BaoBaB over USB serial. No Python service, local daemon, user account, database or backend is required.

## Requirements

- Node.js 20 or newer and npm, for local development only.
- Desktop Chrome or Edge for Web Serial.
- The BaoBaB device connected over its USB CDC serial interface.

## One-command local setup and launch

From the repository root:

```sh
cd companion/web
bash dev.sh
```

The script checks Node/npm, installs or updates dependencies, runs the protocol tests and starts Vite on localhost. Open the URL printed by Vite (normally `http://127.0.0.1:5173`) in desktop Chrome or Edge.

Useful commands:

```sh
bash dev.sh install  # install dependencies (uses lockfile when present)
bash dev.sh update   # update dependencies within package.json version ranges\nbash dev.sh test     # install dependencies and run tests
bash dev.sh build    # install/update, test and create production dist/
bash dev.sh          # install/update, test and start local development server
```

The first `npm install` creates `package-lock.json` locally. Review and commit that generated lockfile. Thereafter the script and CI use `npm ci` for reproducible installs; use `bash dev.sh update` when you deliberately want to refresh dependencies within the declared version ranges.

## Connecting the device

Click **Connect device**, choose the BaoBaB USB serial port and grant permission. Close `tio` or any other serial terminal first: only one application can own the USB serial port at a time. The Connect gesture also unlocks Web Audio for the session.

Web Serial requires a secure context: localhost during development or HTTPS in production.

## Client-side birdsong

Start the test from Hardware tests -> Audio -> Select, or use `app test audio` in the device console. The browser receives the device request, plays an original synthesized bird-call sequence using Web Audio and asks the user to confirm whether it was audible. The result is returned through `app audio-result <id> PASS|FAIL|INCONCLUSIVE`.

This tests the computer's speakers only. It does not qualify BaoBaB's native speaker, amplifier or codec. See [PROTOCOL.md](PROTOCOL.md).

## Production build and Cloudflare R2

```sh
bash dev.sh build
```

The static output is `dist/`. GitHub Actions builds and tests this directory and can upload it to Cloudflare R2 when the required repository secrets are configured. See [DEPLOYMENT.md](DEPLOYMENT.md).

The browser companion is deployed independently of firmware. Updating Vue does not require compiling or flashing BaoBaB.
