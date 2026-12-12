# Client-side audio and browser companion

## Decision
Use the existing Vue 3 + Vite application in `companion/web/` as the official BaoBaB desktop companion. No Python service, local daemon, account, database or backend is required.

## Browser
- Web Serial API for the USB CDC connection.
- Web Audio API for client-side birdsong playback.
- Desktop Chrome/Edge on localhost or HTTPS for the first supported experience.
- User explicitly chooses the serial port and grants permission.
- Audio context is unlocked during the Connect click to comply with autoplay restrictions.
- Safari and Firefox are not part of the initial supported matrix.

## Audio
The initial client sound is a short original synthesized bird-call sequence generated with Web Audio oscillators. It is not a field recording and does not use an external URL. This keeps the application self-contained and usable offline. If a natural birdsong recording is later preferred, add a properly licensed, locally bundled audio asset and retain the same protocol.

The client audio result is strictly separate from native BaoBaB speaker hardware qualification.

## Protocol
See `companion/web/PROTOCOL.md`. The Vue app can parse HELLO and AUDIO_PLAY events and return a bounded result. Device-side event emission, response routing through the custom console overlay, and structured report integration are now implemented in source. They remain uncompiled and require end-to-end UAT. The client code must not be considered a working firmware integration until those pieces are implemented and tested.

## Cloudflare R2 deployment
The GitHub Actions workflow builds and tests `companion/web/`. If all four repository secrets exist, it uploads `dist/` to the configured R2 bucket:
- `CF_ACCOUNT_ID`
- `CF_R2_BUCKET`
- `CF_R2_ACCESS_KEY_ID`
- `CF_R2_SECRET_ACCESS_KEY`

Create an R2 S3-compatible token restricted to the deployment bucket. Store its access key and secret as GitHub Actions repository secrets; never commit them. Configure the bucket's custom domain in Cloudflare separately. R2 upload does not itself create DNS, HTTPS, a custom domain or SPA fallback routing.

If secrets are absent, CI succeeds with deployment explicitly skipped. The workflow does not delete or change other buckets.

## Deployment scope
Only changes under `companion/web/**` and its workflow trigger this build/deploy. Firmware compilation and flashing are separate workflows and are not triggered by the web companion deployment.
