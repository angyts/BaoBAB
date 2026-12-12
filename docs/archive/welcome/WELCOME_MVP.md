# BaoBaB Welcome MVP

## Device-first architecture
BaoBaB runs native Rust/Xous diagnostics independently of the host. The Python companion starts at a welcome screen, shows connection status, and follows the active device application. It cannot launch security apps or decide test outcomes. Welcome, Debug Console and future MicroPython Console are separate applications.

## Storyboard
Use monochrome baobab tree and bird artwork, landscape device screens and portrait companion screens. Launcher includes ETH, BTC, physical security key, first-boot tests, debug and MicroPython. Future wallet flow: waiting, amount and network review, full recipient address, fees, explicit physical confirm/cancel, signed, broadcast, and independently distinguished blockchain confirmation. Host labels and fiat estimates are advisory. Wallet screens are concepts, not MVP signing functionality.

## Welcome diagnostic sequence
1. Welcome and firmware version.
2. Fly the bird: the first screen is a small interactive monochrome bird playground. Up flies/jumps, Down squats, Select eats, the four diagonal contacts move wings/feet, and Left/Right navigate between Welcome screens. The device UI shows no diagnostic counters; the USB console records each debounced button gesture. All nine press/release contacts remain part of the explicit button qualification report.
3. Shake the tree: haptic driver response plus human confirmation.
4. Day/night: black, white, checkerboard and supported refresh modes; human confirmation.
5. Balance the bird: accelerometer/gyroscope if fitted, verify axis changes and gravity; unsupported sensors explicitly marked.
6. Birdsong: request client-side browser playback through the USB companion and require human confirmation. Record this as ClientAudio evidence; it does not qualify the BaoBaB native speaker, amplifier or codec. Native audio output remains subject to separate bench verification and must stay unavailable until physically qualified.
7. Know your roots: read-only device identity, version, available memory, bounded SRAM test, TRNG basic health checks, RTC and expected peripheral responses, USB round trip if connected.
8. Results: pass, fail, skipped, unavailable, pending; continue after failures, allow reruns. No simulated results represented as physical measurements.

Reuse existing component-test drivers after checking pin ownership, bus sharing and current board configuration. Audio output remains subject to bench verification. No automatic flashing, fuse writes, destructive audit commands, secret reads or production wallet keys.

## Integrity evidence
Distinguish archived pre-development Boot1 audit, live self-reported measurements, build manifest hashes and independently verified signatures. Development-signed firmware is not production trusted. Do not assume Boot1 audit is available after developer flashing. Never export seeds, private keys or unrestricted memory. Optional future nonce-bound signed report requires a separately established trust root; self-signing is not attestation. Basic TRNG tests are not proof of cryptographic quality.

## Companion and USB
Host is untrusted. Default screen: welcome, connection status, choose application on BaoBaB. Optional diagnostic report only after explicit device consent, with a bounded allowlisted schema. Separate consent for interactive debug console. Debug console available only while its dedicated device app is open and explicitly enabled; revoke on exit, disconnect or reset. Do not run security-sensitive apps concurrently. Enforce at device USB/console service, not merely GUI. Existing unrestricted development console is a bring-up tool, not a production security boundary.

Implement a tio-like terminal using pyserial initially: port selection, raw serial output, ANSI handling, command history, configurable line endings/baud, local log export and reconnect without restoring permission. Optional external tio launch with exclusive port ownership. No automatic command replay. Debug commands must be allowlisted and bounded; no destructive boot commands or secret export.

## Implementation milestones
- Confirm actual wiring and driver interfaces against component tests.
- Native diagnostic state machine with mock hardware adapters and host-side tests.
- Monochrome graphics (editable masters and packed 1-bit device assets).
- Integrate display, controls, haptic, motion and audio individually.
- Add read-only integrity evidence and permission-gated USB reports.
- Minimal companion and serial terminal.
- Bench acceptance: each real peripheral tested, failures accurately reported, permission revocation verified.

References: https://github.com/angyts/getting-started-baochip and https://github.com/clawdbotatg/wedgie-welcome (concept inspiration).



## Display orientation and layout contract

The physical e-paper panel is **landscape: 250 pixels wide × 122 pixels high** in the application UI. The controller's native packed framebuffer is 122 × 250, 16 bytes per native row, 4,000 bytes total; the drawing API must rotate logical landscape coordinates into that native storage. This storage orientation must never be mistaken for a portrait user interface.

- Device Welcome, test pages, result summaries and all device-side menus are landscape 250×122.
- The Python companion is portrait; it is a separate layout and must not dictate device layout.
- Use the Patrick Hand typeface for friendly labels and instructions; use a legible monospaced face for exact firmware hashes, addresses, cryptographic identifiers and other security-critical values.
- Keep essential controls and status visible within the 250×122 bounds. Do not scale a portrait mockup onto the device.
- Validate all typography, contrast, clipping and refresh behaviour on the actual e-paper panel. The host renderer is not physical qualification.



## Device display orientation and layout (authoritative)

The physical e-paper UI is **landscape / horizontal**, logical **250 × 122 pixels**. It must never be designed as a portrait 122 × 250 application screen.

The controller's native RAM geometry is 122 × 250, stored as 16 bytes per native row (4000 bytes total). The rendering API deliberately maps the landscape 250 × 122 user coordinate system onto that native controller orientation using a 90-degree rotation. This is a storage/controller detail, not a reason to rotate the UI into portrait.

Layout rules:
- Device screen: landscape 250 × 122, monochrome 1-bit.
- Companion client: portrait layout.
- Use short horizontal compositions: mascot/illustration, concise heading, compact progress/status, and a clear bottom action area.
- Keep labels and buttons readable at the actual 250 × 122 resolution; do not scale a desktop/mobile layout down blindly.
- Patrick Hand is the friendly UI font; exact addresses, hashes, firmware identifiers and numeric diagnostic values use a legible monospaced face.
- Use the display framebuffer's landscape coordinates and tested rotation mapping. Do not change the controller's native byte layout to force a landscape framebuffer.
- Physical e-paper acceptance must separately verify orientation, clipping, edges and text legibility.

## Silicon diagnostics — required, not optional

The Welcome integrity/“Know your roots” stage includes the silicon inventory in [SILICON_SELF_TEST_PLAN.md](SILICON_SELF_TEST_PLAN.md), subject to APIs and resources actually exposed by the selected Xous build:

- CPU arithmetic/control flow and scheduler/IPC smoke tests.
- Bounded allocated-SRAM scratch tests and read-only RRAM/build evidence.
- TRNG availability, documented health/status and bounded output handling. Statistical smoke tests are anomaly detection only, not entropy certification.
- Cryptographic known-answer tests for supported hash, HMAC, AES, public-key/ECC and modular arithmetic operations, using public test vectors and disposable test keys only. Test only algorithms for which a supported driver exists.
- Four BIO cores and four FIFO queues as separate resources, using the resource manager.
- Peripheral uDMA, BIO BDMA and SCE DMA as distinct paths, only where supported.
- Read-only security/firmware identity and peripheral presence.

A test must report UNAVAILABLE when the hardware/API/driver is absent. Do not silently omit TRNG or crypto from the report, and never claim a test passed because a register block exists. Never export entropy state, seeds, private keys, production key slots or unrestricted memory. These tests are part of the intended MVP report, even if some are initially UNAVAILABLE.



## System information screen versus diagnostic actions

Keep passive system information separate from tests. The Welcome flow should include a dedicated **System information** screen that simply displays read-only values already available from trusted Xous/device metadata. Opening this screen must not invoke hardware self-tests or touch diagnostic hardware.

Display only values with a supported source, for example:
- Device/board identity and board revision, if known.
- Baochip silicon stepping/revision, if safely exposed.
- Xous/kernel version and firmware build identifier.
- Bootloader/Boot1 version and build identity, if available.
- Application/Welcome version.
- Total and currently available memory, with the memory region/source clearly identified.
- Build/manifest hash and signature/provenance status, clearly distinguishing build metadata from independent device attestation.

If a value is unavailable, show “Unknown” or “Unavailable”; do not infer it from the board name or host. Avoid raw register dumps and sensitive security state.

Keep active tests as explicit user actions on a separate **Diagnostics / Run tests** screen. The user presses an individual action (or a clearly labelled “Run selected tests” action) to invoke the relevant trusted device-side adapter. Results are added to the report only after the test actually runs. Merely displaying system information must never create a PASS result.

This separates three kinds of information:
1. **Static/read-only system information** — displayed immediately without a test.
2. **On-demand diagnostics** — user-initiated hardware/software tests.
3. **Integrity/provenance evidence** — read-only metadata with explicit trust limitations.


## Current delivery scope — console-first (2026-12-06)

Builder decision: defer the Mac/Python companion, custom serial terminal, report transport and production debug application/USB permission integration to a later milestone. Complete native Welcome diagnostics, on-device results and existing USB development-console commands/logs first, using tio. Keep existing portable report serialization and decoder dormant. The unrestricted development console is not a production security boundary; no security-sensitive applications or production keys are in this milestone. Deferred consent and revocation requirements remain mandatory before production debug or companion report export. Do not treat deferral as implementation or acceptance.

## Development audio fallback

The builder approves local browser audio playback as a temporary fallback. The minimal Vue client may use existing development CDC for logs and bounded PCM transfer. Browser playback and successful PCM receipt are not evidence of physical speaker operation. Native audio remains unavailable until qualified; production USB consent remains deferred, not waived.
