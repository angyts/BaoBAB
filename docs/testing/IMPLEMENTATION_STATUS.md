# Welcome implementation status and completion gates

**Updated:** 2026-12-05  
**Scope:** device-side BaoBaB Welcome MVP described in [WELCOME_MVP.md](../../docs/design/WELCOME_MVP.md) and silicon coverage in [SILICON_SELF_TEST_PLAN.md](../../docs/design/SILICON_SELF_TEST_PLAN.md).

This document distinguishes implemented host-side logic from actual Xous application integration and physical hardware qualification. A module existing in this repository does not mean its corresponding hardware feature is working.

## Current honest status

| Area | Current implementation | Status |
|---|---|---|
| Device Welcome UI | Detached Xous app, three-page landscape 250 × 122 renderer, control IPC and one passive boot-time Device System Information presentation via GPIO | Implemented in source; boot-screen physical confirmation pending |
| Diagnostic flow | Host-side state machine for six peripheral/integrity stages | Partial |
| Input test | Nine-button matrix scanner integrated into bounded, explicit diagnostic/menu flows; continuous page navigation is not integrated | Partial; physical integration qualification pending |
| Haptic | No Welcome adapter; DRV2605L component test is not yet fully qualified for safe powered operation | Not integrated |
| E-paper | Xous GPIO SoftSPI default, opt-in BIO backend, controller state machine, frame tracker, full/partial refresh and PC2 readback path | GPIO physically qualified; BIO write path physically benchmarked; BIO readback/lifecycle and trusted ownership gates remain |
| Motion | MPU6050 component test exists; no Welcome adapter or calibration flow | Not integrated |
| Audio | BIO/I2S research and component experiments exist; MAX98357A driver/pin path remains incomplete | Not integrated |
| CPU | Test inventory defined; no device-side test runner | Not implemented |
| SRAM | Safe scratch-allocation test specified; no supported adapter | Not implemented |
| RRAM | Read-only evidence specified; no Welcome adapter | Not implemented |
| TRNG | API inventory/health test required; no Welcome adapter or entropy-quality claim | Not implemented |
| Cryptographic engines | Known-answer test inventory defined; exact supported algorithms/APIs must be established | Not implemented |
| BIO cores/FIFOs | Four cores and four FIFOs represented in test inventory; no Welcome resource-manager runner | Not implemented |
| DMA | uDMA, BIO BDMA and SCE DMA kept distinct; no Welcome runner | Not implemented |
| Integrity report | Fixed-capacity, no_std result/evidence model | Host model only; no serialization or device collection |
| USB consent/report | No device USB protocol, consent UI or host companion | Not implemented |
| Debug console | No separate Xous Debug Console application or permission enforcement | Not implemented |
| MicroPython console | Explicitly separate future application | Not implemented |
| Typography/artwork | Patrick Hand and hand-drawn identity specified; no packed device font or final Wacom artwork | Design only |

## Host-side logic now present

- `display.rs`: 250x122 landscape framebuffer, native 122x250 packed layout, clipping, rotation, padding and dirty-region calculation.
- `display_service.rs`: transactional full/partial display orchestration over a mockable controller.
- `epaper.rs`: controller command/state model and bounded transport contract.
- `softspi.rs`: mode-0/MSB-first portable transport core over a mock I/O interface.
- `pin_lease.rs`: pure policy model for the fixed six-pin display lease.
- `diagnostics.rs`: fixed-capacity no_std diagnostic report with 47 distinct test IDs, explicit outcomes and evidence kinds.
- `lib.rs`: diagnostic flow state machine; button input model now accounts for all nine matrix contacts.

The device screen is landscape 250 × 122 logical pixels; the controller's native 122 × 250 RAM orientation is handled by framebuffer rotation. The companion is portrait.\n\nThese are portable logic components. They are not registered Xous services, do not directly access hardware, and cannot produce physical PASS results by themselves.

## Diagnostic inventory represented in the report model

1. CPU arithmetic and control-flow checks.
2. Scheduler/IPC round trip.
3. SRAM bounded scratch and walking-bit test.
4. Read-only RRAM/image evidence.
5. TRNG availability, bounded output handling and documented health/status reporting (no entropy-quality claim).
6. Separate SHA-256/hash, HMAC-SHA256, AES, Ed25519/public-key and modular-arithmetic known-answer tests, only where the exact Xous build exposes a supported hardware API; use published vectors and disposable public test material.
7. BIO core 0–3 and FIFO 0–3 tests.
8. Peripheral uDMA, BIO BDMA and resource-release checks.
9. Read-only security status and firmware identity.
10. Buttons, haptic, e-paper, motion, audio, USB round trip and RTC where actually fitted.

The test IDs are an inventory, not implemented tests. Missing drivers must return UNAVAILABLE, not PASS. Statistical TRNG smoke tests must never be described as entropy qualification. Never read private key slots, raw entropy state, unrestricted memory, or destructive RRAM/security controls.

## Required implementation phases

### Phase 1 — Finish portable Welcome core

- [x] Full outcome vocabulary: NOT_RUN, PENDING, PASS, FAIL, SKIPPED, UNAVAILABLE, INCONCLUSIVE.
- [x] Evidence classification: software-reported, hardware readback, hardware-measured, human-confirmed and build-artifact.
- [x] Fixed-capacity report with schema version, firmware digest slot, silicon stepping slot, duration and stable error code.
- [x] Reject PASS without evidence.
- [x] Require human/measured evidence for visible haptic, e-paper and audio outcomes.
- [x] Nine physical input press/release tracking.
- [ ] Add versioned serialization with strict size bounds and allowlisted fields.
- [ ] Add report export tests and fuzz malformed input.

### Phase 2 — Xous application and trusted services

- [x] Create a real Xous Welcome application entry point and register it in the combined Dabao detached-app image.
- [x] Implement the landscape System Information renderer, Xous control endpoint and explicit console-driven page changes.
- [x] Present the passive Device System Information page once at boot using the GPIO/IOX display backend; physical confirmation of this new startup path remains pending.
- [ ] Integrate a persistent trusted display worker and exclusive IOX ownership in the Xous HAL. The current BaoBAB display modules are still application-owned and are not this service.
- [x] Integrate the nine-button matrix into bounded explicit test/menu flows with row settling, debounce and ambiguity rejection.
- [ ] Integrate continuous physical-button page navigation with event delivery and HAL-enforced pin ownership.
- [ ] Add haptic adapter only after supply, motor ratings, driver configuration and stop behaviour are qualified.
- [ ] Add motion adapter using the verified I2C0/MPU6050 configuration and calibrated axis mapping.
- [ ] Add audio adapter only after UDMA/BIO driver, pin mux, clocks and physical speaker output are qualified.
- [ ] Make every test bounded, cancellable where supported, and responsible for releasing resources on every exit path.

### Phase 3 — Silicon diagnostics

- [ ] CPU and scheduler/IPC smoke tests.
- [ ] SRAM scratch test using only allocated memory; no arbitrary physical scans.
- [ ] Read-only RRAM and build identity evidence.
- [ ] TRNG API/status test; no entropy-quality claim from statistical smoke tests.
- [ ] Crypto known-answer tests using public vectors and test keys only.
- [ ] BIO cores/FIFOs through the resource manager, one allocation at a time.
- [ ] DMA tests with documented whitelist, alignment and buffer ownership.
- [ ] Read-only security/system status. No fuses, one-way counters, IFR writes, tamper injection or destructive Boot1 commands.

### Phase 4 — Companion and debugging

- [ ] Separate Python companion welcome screen and connection state.
- [ ] Optional bounded allowlisted diagnostic report, only after explicit on-device consent.
- [ ] Separate consent for debug console.
- [ ] Separate Xous Debug Console app; console permission exists only while that app is open and explicitly enabled.
- [ ] Enforce debug permission in the device USB/console service, not only in the host GUI.
- [ ] tio-like serial terminal with pyserial, ANSI handling, command history, configurable line endings/baud, log export and reconnect without restoring permission.
- [ ] No automatic command replay, destructive commands or secret export.
- [ ] MicroPython console remains a separate application.

### Phase 5 — Acceptance

- [ ] Run host unit tests.
- [ ] Cross-compile the actual Xous app and HAL with the pinned Dabao/security features.
- [ ] Build the complete Dabao image.
- [ ] Verify firmware artifact hashes and known-good recovery backup.
- [ ] Test each physical peripheral and record measured vs human-confirmed evidence separately.
- [ ] Verify client consent, debug revocation on app exit/disconnect/reset, app crash handling and fail-closed display cleanup.
- [ ] Confirm failures never prevent remaining independent tests from running.
- [ ] Confirm no simulated result is represented as physical measurement.

## Trust boundaries and safety rules

- The host is untrusted and cannot decide test outcomes.
- Only a trusted device-side adapter may finish a test record.
- Applications submit graphics to the display service; they do not control GPIO, BIO or controller RAM.
- Do not run security-sensitive apps concurrently.
- A device self-report is not independent attestation. A future nonce-bound signature needs a separately established trust root.
- Development-signed firmware is not production trusted.
- No automatic flashing, fuse writes, destructive audit commands, secret reads or production wallet keys.
- Physical output tests require human confirmation or actual measurement; software API success alone is insufficient.

## Current checkpoint

### Boot-time passive System Information screen — 2026-12-06

The target Xous application now renders the existing landscape Device System Information page and attempts one initial presentation during startup using the physically qualified GPIO/IOX transport. This is the sole boot-time display exception: it performs no diagnostics, RAM patterns, TRNG/cryptographic tests, BIO selection or button scans. The Welcome control endpoint is registered before display acquisition; on transport or presentation failure the process remains resident, records a stable error code and leaves the USB console available for explicit status/retry. There is no automatic retry loop. BIO remains an opt-in performance backend. Host tests and a clean pinned Xous target build are required before flashing; physical boot-screen visibility is not yet confirmed by this source change.


The portable Welcome library has a host-test suite and a structured diagnostic report model. The Xous application and basic device display integration now exist. The next work is physical confirmation of the passive boot screen, followed by trusted HAL display ownership and safe continuous button navigation. Do not describe the complete Welcome MVP as finished until Phases 2–5 are accepted.



## Display orientation and silicon-test scope correction — 2026-12-05

The device screen is landscape **250×122 logical pixels**. The native controller buffer is rotated 122×250, 16-byte stride and 4,000 bytes. The companion client alone is portrait. Device mockups and renderer work must use 250×122; never use a portrait phone layout on the panel.

The silicon test plan explicitly includes:
- CPU arithmetic/control-flow and scheduler/IPC.
- Bounded allocated SRAM scratch patterns and read-only RRAM/image evidence.
- TRNG availability, output/health status and bounded response handling. Statistical smoke tests are not entropy qualification.
- Cryptographic engines/SCE: hash, HMAC, AES, public-key/ECC and modular arithmetic only where supported, using published known-answer vectors and public test keys.
- Four BIO cores, four FIFO queues, peripheral uDMA, BIO BDMA and SCE DMA only if exposed.
- Read-only security/firmware identity and process-isolation smoke tests.
These must be real device-side tests using supported services and drivers. The current `diagnostics.rs` identifiers and report model are only inventory/reporting infrastructure; they do not implement or pass these hardware tests. No raw entropy, key slots, arbitrary memory, destructive RRAM/security operations or production wallet keys.


## Explicit display orientation and silicon coverage correction — 2026-12-05
The device panel UI remains **horizontal / landscape 250×122**. `display.rs` already exposes 250×122 logical coordinates and rotates them into the controller's native 122×250 packed RAM; do not change this into a portrait UI. The companion client is portrait only. Existing corner/rotation tests validate the coordinate transform in host logic; the physical screen orientation still needs the Xous renderer test on the actual panel.

The report inventory now has 47 distinct IDs, including TRNG availability, bounded output and documented health status; hash/SHA-256, HMAC-SHA256, AES, Ed25519/public-key and modular-arithmetic KATs; SCE DMA; four BIO cores/FIFOs; uDMA and BIO BDMA. These IDs are not implementations. The Xous/HAL driver and algorithm inventory must be inspected for the selected silicon stepping. Unsupported paths report UNAVAILABLE. Statistical tests are anomaly detection only; KATs verify only the exposed operation/path and are not a security certification.


### Duplicate diagnostic ID correction — 2026-12-05
A host build caught a duplicate enum variant: `CryptoAesKat` was already ID 8 and had accidentally been appended again as ID 44. Removed the second declaration and retained ID 8 for compatibility. Audited all 47 remaining `TestId` names and discriminants: no duplicates. The capacity test inventory array was subsequently aligned with the enum and now checks all 47 IDs exactly once. Current count is 47 distinct variants, not 48.




## TRNG and cryptographic API audit checkpoint — 2026-12-05
See [TRNG_CRYPTO_API_AUDIT.md](../../docs/design/TRNG_CRYPTO_API_AUDIT.md). Current source audit identifies a working kernel-owned Dabao TRNG plus conditioned ChaCha8 service output, but no implemented Dabao HealthStats/ErrorStats IPC handlers. SCE SHA-256/SHA-512 exists in sha2-bao1x but is documented as machine-mode/single-threaded only; not a direct Welcome API. AES has a Zkn instruction backend gated by services/aes/bao1x; verify the final target feature graph before calling it hardware accelerated. HMAC SCE selectors exist without a complete driver; Vault HMAC/SHA are software. Ed25519 is pure-Rust curve arithmetic with hardware SHA-512 in the boot/security stack; P-256 is software. No safe Xous PKE/modular arithmetic or SCE DMA operation API was identified in this audit. Keep unsupported hardware paths UNAVAILABLE, not PASS.





## System information screen — passive read-only display
Add a dedicated landscape 250×122 **System information** screen. It displays already-available read-only metadata (device/board identity, silicon stepping if exposed, Xous/kernel and Boot1 versions, firmware/build ID, Welcome version, supported memory totals/available values, and build/signature provenance). Opening this screen must not invoke TRNG, crypto, SRAM or peripheral tests. Unknown values are shown as Unknown/Unavailable, never inferred. No raw register dumps or sensitive state. Keep active self-tests on a separate Diagnostics screen with explicit user invocation; only completed tests create report records. A displayed firmware hash is build metadata, not independent attestation.





## Passive System Information model — 2026-12-05
Added `src/system_info.rs` and exported it from `lib.rs`. It is a no-hardware, no-heap snapshot model for the dedicated read-only System Information screen. Fields distinguish Known, Unknown and Unavailable, and carry provenance (device-reported, build metadata, independently verified, unavailable). It includes separate pages for Device, Software, and Memory/Provenance. It cannot invoke diagnostics or mark tests PASS.

This is a portable data model only: no Xous screen renderer, event loop or live metadata adapter exists yet. Source audit: Xous ticktimer exposes `get_version()`, returning the build-generated Xous SEMVER and timestamp. The Vault's `IncreaseHeap(0, R)` example reports the current process heap range, not total/system-wide free RAM; do not display it as system memory. Boot1 version is generated into Boot1 source, but no ordinary Welcome runtime query API was established. Silicon stepping and firmware signature-verification status likewise remain Unknown/Unavailable until a supported read-only source is identified. Do not hardcode board revision, silicon stepping, total RAM, or attestation claims.




## System Information model host verification — owner confirmed 2026-12-05
Owner reports all tests passed after adding `system_info.rs` and its six tests. This verifies the portable snapshot/provenance/navigation model only. No Xous renderer, live metadata adapter, or physical screen test is implied. Next: implement a landscape 250×122 System Information view using the existing framebuffer API and measured text/font constraints; inspect existing Xous graphics/font facilities before adding a new font engine. Keep Patrick Hand for friendly labels and monospace for exact technical values. Then connect only metadata with supported runtime sources (Xous version via Ticktimer `get_version()` is identified; board/silicon revision, Boot1 version, system-wide RAM and signature status remain unknown until sourced).




## Landscape System Information renderer — 2026-12-05
Added `src/system_info_view.rs`, exported by `lib.rs`. It renders three pages (Device, Software, Memory/Provenance) into the existing landscape 250×122 framebuffer. It uses an injected `GlyphSource` interface so Xous can adapt the existing `blitstr2` fonts without a new font engine. Xous source audit found `blitstr2` regular, small, bold, mono and tall glyph sets; Patrick Hand is not present in the inspected font list and remains a custom font asset/codegen integration task. The renderer is passive and host-testable, clips at the display edge, preserves Unknown/Unavailable and displays provenance. FrameTracker can calculate partial regions after a page render. Runtime Xous font adapter, real UI event loop, Ticktimer connection and physical e-paper verification remain outstanding.




## Standalone Xous Welcome device candidate — 2026-12-05
Added `apps/welcome-device`, an out-of-tree Xous binary pinned to Xous Core revision `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`. It connects to the existing HAL/BIO services, claims an arbitrary BIO core + FIFO1/FIFO2 + BIO pins 16/18/19, and drives the authoritative V1.5 e-paper wiring: BIO16/PC0 SCK, BIO18/PC2 DIN, BIO19/PC3 CS1, PB2 DC, PB3 RESET, PB4 BUSY. High-rate SPI is bulk-fed through BIO FIFO; control pins use IoxHal IPC. It adapts blitstr2 small/mono fonts to the fixed-size GlyphSource and renders the Device page using the existing 250×122 framebuffer, controller and DisplayService. It requests one initial F7 full refresh and does not run diagnostics.

**Not yet target-compiled or physically tested.** The new BIO assembly and Cargo manifest are source-level candidate only. PB2/PB3/PB4 do not have a general IOX lease in the pinned Xous revision; this MVP assumes no competing owner and is not the final multi-app trusted display service. It is write-only (no PC2 RAM readback), has no button navigation, and uses built-in blitstr2 rather than Patrick Hand. Clean build helper: `bash apps/welcome-device/build-clean.sh`; it checks pinned, clean Xous source and produces ELF + `apps.uf2` + SHA256 list. A GitHub Actions workflow attempts host tests and target compilation. Do not flash until the target build succeeds, app image marker and hashes are checked, and the running kernel/service ABI is verified.


## Recovery console and debug boot — 2026-12-05
The development image must always include both upstream dabao-console and baobab-welcome-device. Do not use xous-app-uf2 as final image packager: it produced a one-process image and removed the console. The official pinned cargo xtask dabao detached-app flow accepts multiple app cratespecs, including a named prebuilt ELF path, and signs them together. The build script now uses that flow and checks for both process-name markers in candidate/apps.uf2.

Welcome has an explicit debug-boot feature enabled by the clean build script. It sets log level Debug and emits ordered startup checkpoints for log service, Ticktimer, BIO resources, BIO core, pin mapping, FIFO handles, framebuffer render and initial display present. Errors are logged; display transport initialization failure leaves Welcome resident rather than panicking, so the separate USB console remains available. This source change is not yet target-build verified.

Packaging refinement: the pinned xtask parser accepts BinaryFile cratespecs but its Dabao create_detached_image path currently does not append those files. The build script instead builds dabao-console with xtask, then directly uses upstream xous-create-detached-app with console + Welcome ELF and xous-sign-image to create the combined signed apps.uf2. This exact flow is not yet target-build verified.


## Screen-spec parity and interactive diagnostics — 2026-12-05
Reviewed the exact MicroPython tests and found/corrected the Rust framebuffer pixel packing to `MONO_HLSB` LSB-first, while keeping SPI bytes MSB-first. Corrected padding bits and tests. Rust refresh policy now includes 180s normal F7 cooldown, FC idle waits + required post-write, and forced F7 after five consecutive partial/fast updates. Added visual smoke pattern and console-triggered white/black/graphics F7 tests.

Added a Welcome IPC control server for status/diagnostics/retry. Source-controlled Xous console overlay restores `app`, `epaper`, `buttons`, and `haptic` commands; console boot checkpoints are added. `app start welcome` activates an already resident process by IPC; it does not spawn a new binary. Advanced MicroPython readback (PC2 input turnaround, 0x27 read, plane selector 0x41), RAM exhaustive/wipe and secure-clean remain unported and are explicitly not claimed.

### Clean target-build verification — 2026-12-05 12:15 UTC

GitHub Actions run 93 passed on source commit `4d1cbda07347b783523fc0b85f7fded264a82e38`:

- Portable `baobab-welcome` host tests: **85 passed, 0 failed**.
- Clean Xous target build against pinned `betrusted-io/xous-core` revision `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`: passed.
- Console overlay applied to a clean checkout and compiled with `debug-boot` enabled by its development default feature.
- Combined detached app inventory: PID 1 `dabao-console`, PID 2 `baobab-welcome-device`.
- Combined `apps.uf2`, `xous.uf2`, `loader.uf2` candidate checksum verification: passed.
- Original loader comparison: identical to known-good loader (do not reflash loader).
- GitHub Actions artifact: `baobab-welcome-device-4d1cbda07347b783523fc0b85f7fded264a82e38`, run 93.

The clean target build is now verified, but this revision has **not yet been flashed or physically tested**. The previous physical run demonstrated that Welcome launches and reaches its control loop, but the first e-paper present timed out. The new BIO FIFO/BUSY instrumentation and retryable control endpoint must now be exercised on hardware.

The console command set in this development image is `app`, `epaper`, `buttons`, and `haptic`, in addition to upstream commands. `app start welcome` is an explicit IPC activation/recovery request to the resident Welcome process; it is not arbitrary dynamic process creation.

Remaining e-paper qualification gaps: PC2 bidirectional RAM readback, exhaustive 0x24/0x26 plane verification, controller RAM wipe verification, and production `secure_clean()` are not implemented in this Rust transport. No security-sensitive content may be treated as securely erased. Button matrix and DRV2605L commands are restored in the console, but their operation has not been revalidated in this new combined firmware image. The trusted multi-client display service and exclusive PB2/PB3/PB4 pin ownership remain outstanding.


## Source audit corrections — 2026-12-05

The source-controlled console overlay now downgrades the upstream per-keypress USB input log from Debug to Trace. This avoids flooding the USB log mirror when the development image enables Debug boot checkpoints. `src/shell.rs` is included in the overlay's exact dirty-file allowlist and the overlay verifier checks the new logging level.

The e-paper Rust SoftSPI reset sequence and BIO adapter startup now match the exact archived MicroPython V1.5 pin idle levels: SCK low, DIN low, CS high, DC low, RESET high. The portable mock test asserts DC and DIN low at reset entry. These changes have not yet been compiled by CI or tested on the physical panel. The final trusted display service, PB pin lease, PC2 bidirectional RAM readback, and physical Xous display qualification remain outstanding.
