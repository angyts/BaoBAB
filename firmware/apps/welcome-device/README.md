# BaoBaB Welcome — standalone Dabao device application

**Status:** runnable Xous detached application; clean pinned target build and combined console+Welcome packaging have passed. Development boot uses the physically qualified GPIO/IOX PC2 SoftSPI path, matching candidate `e1da675`. BIO PC0/PC2/PC3 is entered only through the explicit post-boot `app test bio` handoff. The user-confirmed 100-frame FC animation at candidate `e1da675` (2.46 FPS, visible output, final PASS) qualifies that handoff benchmark, not direct BIO boot. BIO remains write-only qualified, not production-qualified; RAM readback, full lifecycle/failure cleanup and HAL-enforced pin ownership remain outstanding.

This package is deliberately separate from the host-test workspace. It is an out-of-tree Xous application pinned to Xous Core commit `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`.

## What this executable does

- Starts as a standalone Xous application alongside the upstream USB `dabao-console`.
- Connects to the existing Xous Ticktimer, logging, names and IOX/BIO services.
- Reads the Xous build version from Ticktimer and renders the existing `blitstr2` small and monospace fonts.
- Renders the Device page of the portable landscape 250×122 System Information view.
- Uses the portable framebuffer, e-paper controller, transactional display orchestration and shared GPIO/BIO transport abstraction.
- Uses the physically qualified GPIO/IOX PC2 SoftSPI transport at boot; `app test bio` explicitly switches to the BIO PC0/PC2/PC3 backend for its benchmark, and `app test gpio` switches back.
- Attempts exactly one normal F7 presentation of the passive System Information page during boot. This is ordinary read-only UI, not a diagnostic. If transport setup or presentation fails, Welcome remains resident and the USB console can query status or explicitly retry. No automatic retry loop runs.
- Keeps all RAM, button, ghosting, animation and BIO qualification tests behind explicit console commands or physical confirmation. No tests run automatically at boot.

## Explicit MVP limitations

This is a working Xous application with a user-confirmed BIO write-only display result and GPIO fallback, but not the final trusted multi-client display architecture.

- The BIO resource manager leases PC0/PC2/PC3. PB2/PB3/PB4 remain IOX GPIO and do not yet have a general HAL-enforced display pin lease. The minimal image assumes no competing app or service reconfigures these pins while Welcome is running.
- GPIO PC2 bidirectional controller RAM readback has passed the eight-pattern/two-plane physical test. The BIO hybrid readback path exists in source but is not yet qualified as part of the BIO backend.
- The BIO write-only FC animation path has been physically confirmed at 2.46 FPS after explicit GPIO-to-BIO handoff. This does not qualify direct BIO boot, RAM readback, teardown, failure cleanup or production ownership paths.
- The app currently displays the Device information page at boot. Three pages and console-driven next/previous controls exist; continuous physical-button page navigation is not integrated into the normal event loop.
- Board identity is build metadata. Silicon stepping, board revision, Boot1 version, memory totals, firmware hash and signature status remain Unknown/Unavailable unless a supported runtime source is added.
- Patrick Hand is not included. The renderer uses the existing Xous blitstr2 small and monospace fonts.
- No separate resident HAL display service exists yet. This app is the sole display client/owner in the minimal Dabao app image. A future HAL-resident worker and comprehensive PB/PC pin lease are required before multiple applications can share the panel safely.
- The BIO SPI program has not yet been target-compiled or electrically qualified. The 100 kHz timing is derived from the BIO quantum configuration and must be measured on the physical board.

## Clean build prerequisites

1. A clean BaoBAB clone.
2. A clean Xous Core clone beside it, pinned to the exact revision below.
3. Rust toolchain matching the pinned Xous source.
4. The Xous custom target toolkit installed with `cargo xtask install-toolkit`.
5. `xous-app-uf2` from `xous-tools`.

The helper script checks the Xous commit and refuses a dirty or mismatched Xous checkout.

## Build

From the BaoBAB repository root:

```sh
bash apps/welcome-device/build-clean.sh
```

Or set an explicit clean Xous checkout:

```sh
XOUS_CORE_DIR="$HOME/Documents/Code/xous-core-clean" \
  bash apps/welcome-device/build-clean.sh
```

The script:
- Verifies the Xous checkout is clean and pinned.
- Installs the matching Xous compiler toolkit.
- Builds a clean matching Dabao `loader.uf2` and `xous.uf2` using `cargo xtask dabao --no-timestamp`.
- Builds `baobab-welcome-device` for `riscv32imac-unknown-xous-elf`.
- Packages the ELF with `xous-app-uf2`.
- Collects all three UF2 files in `apps/welcome-device/candidate/` and writes SHA-256 checksums for the ELF and all firmware images.
- Compares the candidate loader with the known-good backup when that backup directory exists.

The script does **not** flash the device.

## Firmware compatibility and update

The Xous kernel and application must use the same pinned ABI revision. The currently running device reported Xous `v0.10.1-0-gbcfdca404`, matching the source revision used here, but the previously flashed kernel was built from a dirty local tree. Before treating it as a reproducible pairing, rebuild/verify the matching kernel from the clean pinned source or inspect the exact candidate build metadata.

The currently running Xous image was built from a local worktree that contained uncommitted changes, even though its version string matches the pinned revision. Therefore the first reproducible candidate must use the clean `xous.uf2` built by this script, not assume the running image is byte-for-byte equivalent. Compare the candidate loader with the known-good backup; if identical, retain it. Flash the clean Xous image and Welcome `apps.uf2` only after the target build succeeds, the hashes are recorded, and the Boot1 update mechanism/partition mapping is confirmed. Do not update Boot0 or Boot1. Preserve the known-good firmware backup.

## Source links

- [Xous out-of-tree application guidance](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/README-baochip.md)
- [BIO API and resource manager](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src)
- [BIO HAL client](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/bio.rs)
- [blitstr2 font API](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/blitstr2/src)
- [Authoritative physical wiring plan](../../hardware/WIRING_PLAN.md)
- [Xous display transport design](../../docs/design/XOUS_DISPLAY_TRANSPORT.md)

## Acceptance gates

- [ ] Host portable tests pass.
- [ ] Xous target app compiles from a clean checkout.
- [ ] App ELF and apps.uf2 are produced and hashed.
- [ ] The app image contains a unique BaoBaB Welcome marker.
- [ ] The running kernel/service ABI is verified against the pinned revision.
- [ ] First boot succeeds without a panic.
- [ ] E-paper reset, BUSY assertion/release and full refresh are measured.
- [ ] The Software System Information page appears in landscape orientation.
- [ ] No unrelated audio/BIO resource is disturbed.
- [ ] PB2/PB3/PB4 ownership is upgraded before multi-app production use.

Until these gates are complete, this package must be described as a candidate, not a working physical MVP.

## Xous application packaging convention: keep the console

The pinned Xous source at revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9 uses the Dabao detached-app builder. The upstream xtask dabao path builds the local dabao-console ELF and creates a detached image. Its current implementation does not pass prebuilt BinaryFile cratespecs into create_detached_image, so the BaoBAB build script follows the exact upstream packaging tools directly: xous-create-detached-app accepts repeated --inif ELF arguments, then xous-sign-image signs the combined app image.

The development image therefore includes both:
- dabao-console — the upstream USB serial REPL and hardware diagnostics.
- baobab-welcome-device — the BaoBaB System Information / e-paper application.

The build helper first compiles Welcome, then runs cargo xtask dabao dabao-console to build the matching kernel/loader and upstream console ELF. It then calls the same xous-create-detached-app and xous-sign-image tools used by the pinned xtask, passing both the console ELF and Welcome ELF. It does NOT call xous-app-uf2 for the final image. That standalone tool produced a single-process app image and was the reason the console disappeared in the previous hardware test.

The console is a permanent development/recovery app in this development image. Welcome must never replace it. The combined app image is checked for both process-name markers before it is accepted.

## Boot logging

Build with Cargo feature `debug-boot` (enabled by `build-clean.sh` for Welcome and by the console overlay's development default feature). Both processes set the Xous log level to Debug and emit ordered checkpoints:

- [BAOBAB_CONSOLE_BOOT 00..06] for console startup, HAL connection, preemption, shell and USB serial readiness.
- [WELCOME-BOOT 00..09] for log service, Ticktimer, system information, transport, framebuffer, refresh and resident state.
- [WELCOME-BOOT BIO 00..07] for BIO/IOX connection, resource grant, pin setup, BIO core, mapping, run state and FIFO handles.
- [WELCOME-BOOT FAIL] for initialization or display failures.

The application no longer panics merely because the BIO display transport cannot initialize. It registers its control endpoint before attempting hardware setup, logs the failure, and remains resident. The console can still query status; an explicit `epaper retry` or `app start welcome` attempts to reacquire BIO/IOX resources and initialize the display again. The console itself is a separate process in the same detached image and continues to provide the USB serial REPL.

The Xous log service is initialized before Welcome's structured boot messages. Use the console's USB serial connection to inspect the boot output. The console remains the recovery interface even when the e-paper is blank.

## Current candidate build

Run:

```sh
XOUS_CORE_DIR="$HOME/Documents/Code/xous-core-clean" \
  bash apps/welcome-device/build-clean.sh
```

The resulting candidate/apps.uf2 must contain both dabao-console and baobab-welcome-device. The script checks both markers and records source revisions and SHA-256 checksums. It builds a complete matched loader/kernel/application set but does not flash it.

**Do not flash an apps image that contains only Welcome.** The console marker is a mandatory acceptance gate.

The pinned upstream USB console hook requests the Xous log server's USB mirror when the console starts. With the console included, Welcome's Debug-level records are mirrored to the same USB serial console, while the console REPL remains available for commands.


## MicroPython screen specification mapping

The physical reference is `component-tests/epaper/micropython/epaper_v4.py`, `qualification_advanced_20261204.py`, `qualification_20261204_extended.py`, and `KNOWN_GOOD_SOFTSPI_2026-11-28.md`. The current Rust target follows these requirements:

- Panel: 122×250 native, logical UI: 250×122 landscape.
- Framebuffer: 128-pixel stride = 16 bytes/row = exactly 4,000 bytes.
- Pixel format: MicroPython `framebuf.MONO_HLSB`; pixel x=0 is bit 0 (LSB) of byte 0. This is distinct from SPI's MSB-first byte transmission. Rust framebuffer storage was corrected to LSB-first in commits `b8bed16` and `eec07fb`.
- White=1, black=0; the six unused bits at the right edge of each native row remain white.
- Rotation: logical (x,y) maps to native (y,249-x), matching the MicroPython `lrect()` 90-degree landscape transform.
- SoftSPI: PC0/SCK, PC2/DIN, PC3/CS1; PB2/DC, PB3/RESET, PB4/BUSY; mode 0, 8-bit, MSB-first on the SPI wire. The current BIO quantum generates the 100 kHz known-good baseline (5 µs half-period).
- Reset: HIGH 20 ms, LOW 2 ms, HIGH 20 ms.
- Controller init: software reset 0x12; driver output control 0x01/F9 00 00; data entry 0x11/03; X/Y window and cursor 0x44/0x45/0x4E/0x4F; border 0x3C/05; display update control 0x21/00 80; internal temperature sensor 0x18/80; bounded idle wait.
- F7 normal full base: write 0x24 and 0x26 planes before 0x22/F7 + 0x20 activation; require BUSY active-high assertion then release; settle 10 ms.
- Normal F7 refresh cooldown: 180,000 ms between successfully completed normal full refreshes.
- FC regional update: wait idle; set 0x11/03, 0x44/0x45/0x4E/0x4F; write 0x24 payload; wait idle; 0x22/FC + 0x20; strict BUSY assertion/release; repeat the same window/cursor and rewrite 0x24 payload after activation.
- Force a normal F7 full refresh after five consecutive FC/fast updates.
- Power management: explicit 0x22/83 power-off activation followed by 0x10/01 deep sleep and 2-second settling; after sleep, reinitialize and establish a new full base.

### Explicitly not yet ported from the advanced MicroPython qualification

The BIO adapter is currently write-only. It does not yet switch PC2 to input, implement the read command 0x27 with its dummy byte, read selector 0x41, verify both 0x24/0x26 controller RAM planes, run the eight-pattern RAM exhaustive test, or implement the experimental secure-clean sequence. Those tests are present in the MicroPython source but are not claimed as Xous features. Do not expose a RAM wipe or secure-clean command until bidirectional PC2 transfer, readback verification, timing, and power-off behaviour are implemented and physically qualified. The `epaper selftest` commands below are visual full-refresh patterns only; they are not RAM-integrity or secure-erasure tests.

## Development console commands

The pinned Xous console is built with a BaoBAB source-controlled overlay in `patches/xous-console-overlay`. It keeps the upstream USB console and adds:

| Command | Behaviour |
|---|---|
| `app list` | Lists resident apps known to the development launcher. |
| `app status welcome` | Queries Welcome state and hardware diagnostics. |
| `app start welcome` | Explicitly activates/redraws the already-resident Welcome process; it does not dynamically load an arbitrary binary. |
| `epaper status` / `epaper diag` | Read-only controller state, PB4 BUSY and BIO FIFO levels. |
| `epaper retry` | Explicitly asks Welcome to restore its System Information screen and retry/reinitialize after a latched fault. |
| `epaper selftest white` | Explicit full-frame white F7 test. |
| `epaper selftest black` | Explicit full-frame black F7 test. |
| `epaper selftest graphics` | Explicit Hello World, rectangle and diagonal landscape F7 test. |
| `buttons read` | One-shot matrix scan. |
| `buttons watch` / `buttons raw` | Bounded 30-second diagnostics. |
| `haptic probe` / `audit` / `stop` | Read-only probe, register audit, or explicit stop. |
| `haptic pulse <0..127> <1..200>` | Explicit bounded RTP motor pulse. |

Each normal F7 test obeys the 180-second cooldown, so a subsequent full refresh may wait up to three minutes. The console's e-paper commands use IPC to the Welcome owner; they do not directly toggle display pins. Button and haptic tests are explicit and do not run at boot. The button matrix uses PB14 as a column and temporarily muxes it to GPIO; do not run it if a PB14 UART diagnostic session is needed.

## App launch model

All apps in the detached development image are resident Xous processes started by the normal Xous detached-app loader. `app start welcome` is an explicit IPC activation of a resident process, not a second process creation. Future applications should expose a small launch/status IPC endpoint and remain dormant until the user explicitly invokes them. Xous's upstream `app-loader` downloads an ELF over HTTP and spawns it through a loader stub; that is not used here because it is not an appropriate trust boundary for wallet, OTP, password-manager or other security-sensitive apps. A future true load-on-demand manager must verify signed, allowlisted packages before spawning.

## Debug logging

The `debug-boot` feature now logs controller stages, command/data transfer summaries, reset transitions, BUSY requested level/initial level/elapsed timeout, BIO FIFO completion tokens/levels, and explicit recovery/selftest requests. The console overlay logs its own startup checkpoints and retains the upstream USB log mirror. Never interpret USB enumeration alone as proof of Xous or app startup.

## Current screen navigation and rendering optimization

The device exposes three System Information pages through the Welcome control endpoint. Until the physical button matrix is integrated into the Welcome event loop, use the retained USB console: `app page next` and `app page prev`. The page change redraws into the existing framebuffer and is submitted through DisplayService, which skips unchanged frames and uses the qualified FC regional path for changed content (with its existing five-update full-refresh budget). The footer labels these console commands; do not claim physical left/right buttons are connected yet.

The renderer avoids a full 250-row padding canonicalization pass after every rectangle and draws glyph pixels directly into the framebuffer. Padding is canonicalized on clear; drawing APIs clip to visible coordinates. These are CPU-side optimizations and have not yet been benchmarked on target. Physical nine-button matrix wiring and a tested scanner exist in `component-tests/buttons`, but safe event-loop integration and ownership arbitration are still outstanding; do not enable the matrix concurrently with another owner of its pins.


## Interactive hardware lab (2026-12-05; target qualification pending)

The Welcome control endpoint now exposes explicit USB-console commands:
- app test menu: establishes a display base, shows a D7 diagnostic confirmation screen, and waits up to 30 seconds for a debounced Select press followed by release. It then runs the complete display/RAM suite and walking-bird FPS benchmark synchronously in the original console request. It does not self-queue another IPC request. No screen tests start on boot.
- app test display: opt-in D7 full-screen white and black diagnostic refreshes using the measured 0x1A=0x64 temperature override, FC clipping/bottom-edge and two regional-square updates, eight RAM patterns across both planes with framebuffer restoration, and a final D7 base. It logs per-stage elapsed milliseconds and stops on the first failure. It does not invalidate the frame tracker before each pattern or force repeated normal F7 refreshes. If the controller is already Ready, this avoids the 180-second normal F7 cooldown. D7 is a test-only waveform, not ordinary UI policy.
- app test ghost: runs four alternating filled/outline patterns through FC regional refresh, logs each presentation time and leaves the panel awake. This is a short visual ghosting check, not a long-term endurance test.
- app clean display: invokes the trusted DisplayService secure_clean sequence: full black F7, full white F7 (each respecting the 180-second normal-refresh interval), verifies both RAM planes as all-0xFF through PC2 readback, powers off/deep-sleeps, and zeroizes framebuffer, snapshot, scratch and readback buffers. Failure latches a service SecurityFault and blocks later presents. Use dummy content only; this prototype does not survive sudden power loss or prove erasure of copies outside the trusted service.
- app test fast: runs the MicroPython B1/91 optional-pulse fast initialization followed by strict C7 full-frame fast partial refresh, records timings and leaves the controller ready. This is an opt-in hardware experiment, not the default UI waveform.
- app test ff: runs the reset-based 1ms/1ms FF full-frame partial sequence, records timing and leaves the controller ready. This is also opt-in pending physical image-quality qualification.
- app test ram: writes zeros, ones, alternating AA/55 and incrementing-byte patterns to both controller RAM planes, reads them back through bidirectional PC2 with the dummy byte discarded, and restores the current framebuffer to both planes. This verifies logical controller RAM only; it does not refresh the panel or prove optical pixels.
- app test buttons: uses a D7 button-test screen, then scans the documented 2x5 nine-button matrix for 30 seconds, 1ms row settle, 20ms debounce, rejects absent/ghost combinations, logs stable masks, and shows at most three live state updates before restoring the information page. The scanner owns PB1/PB5/PC1/PC7/PC9/PC12/PB14 only during this explicit test and releases them on exit.
- app test animation: draws four original walking-bird frames, measures each DisplayService presentation in milliseconds, displays average and maximum observed FPS in hundredths, and leaves the panel awake for the next test. This measures complete Xous presentation latency (render + GPIO IPC + transfer + controller BUSY), not a theoretical pixel clock or pure panel FPS.

Page controls remain app page next and app page prev.

Important qualification limits: these features are committed source but must pass the pinned target build and physical tests before deployment. The button matrix was independently tested through the console driver; its integration into Welcome is new and not yet physically verified. There is not yet continuous physical-button page navigation. The USB console command app test menu displays a confirmation page; the physical Select button must be pressed and released to run the full display suite synchronously in that same console request. PC1 is a button-matrix column, while display MOSI remains PC2. Never run the separate console button scanner concurrently with Welcome's matrix test.

The suite now includes the eight-pattern/two-plane RAM readback and framebuffer restore, but not RAM wipe or production secure_clean(), QR generation/scan, every MicroPython refresh mode (B1/91/C7/FF), four-pattern ghosting endurance, or 100-cycle stress. Those remain explicit porting/qualification tasks. D7 is opt-in and uses a fixed temperature register override; it must not be treated as a normal UI refresh policy. No animation loop runs automatically.

The 180-second F7 cooldown is preserved for normal refreshes and secure_clean. Do not shorten it globally. The interactive hardware test suite uses explicit D7 full-screen diagnostic refreshes and a bounded number of FC partial updates to avoid forcing repeated F7 waits. A successful full-screen D7 refresh resets the controller partial-update budget and commits the matching framebuffer snapshot. The suite leaves the panel awake after the FPS result; power/sleep and secure_clean remain separate explicit operations.


## Test runner architecture and panic correction

All display, RAM, button, ghosting and animation routines are implemented in `src/test_runner.rs`; the Xous main loop only dispatches a command, invokes one routine, updates status and replies. The physical Select confirmation path runs the suite synchronously in the original request. Never queue a self-message and disconnect its CID before the receiving branch replies: the 2026-12-05 test panicked with `DoubleFree` because it attempted to reply to that already-disconnected sender. Replies to a console that has disconnected are best-effort and must not panic Welcome.

The first full suite log showed all display operations and all 8/8 RAM patterns passing, followed by the reply-path panic. Treat the hardware tests as successful and the control-flow bug as separate. The bottom-edge marker now explicitly touches logical row 121 and preserves the existing physically qualified native x=121 bit/padding convention; the reported one-row visual issue still requires visual confirmation on the next flash.


## Experimental BIO performance backend

The boot default backend is the physically qualified GPIO/IOX transport, matching candidate `e1da675`. Welcome presents the passive Device System Information page once during boot through GPIO; this is ordinary read-only UI, not an automatic diagnostic. If transport or presentation fails, Welcome remains resident and the USB console can query status and explicitly retry; no automatic retry loop runs. Use `app test bio` to switch explicitly to BIO for its write-only FC benchmark; use `app test gpio` to return to GPIO.

BIO maps PC0/SCK to bit 16, PC2/SDA to bit 18, and PC3/CS to bit 19. PB2/DC, PB3/RESET and PB4/BUSY remain IOX GPIO. The BIO core shifts bytes MSB-first locally at a 1MHz output quantum (two quanta per bit, target 500kHz SCK), matching the latest MicroPython SoftSPI baseline. FIFO1 is host-to-BIO, FIFO2 is completion; FIFO depth is eight and the host applies explicit backpressure.

The BIO path has an explicit flush marker for register reads: after the register command is queued, it waits for the BIO completion token while CS remains low, then deinitializes BIO, temporarily maps PC0/PC2/PC3 to GPIO for SDA input sampling, and restores the BIO program and pin mux. This is required for controller RAM readback; switching SDA direction before the command has shifted is a protocol error.

The BIO performance qualification runs B1/91 fast initialization, a full-frame C7 activation, all eight RAM patterns across both planes with framebuffer restoration, then the walking-bird benchmark. It reports FIFO transfer, CS transaction, BUSY and end-to-end frame timings. The GPIO backend remains the fallback if anything fails.

The 500kHz clock is intentionally conservative. The measured MicroPython baseline transfers a 4,000-byte plane in about 103ms and the FC BUSY interval is about 361.5ms. A 144-byte region transfers in about 5ms plus BUSY (~367ms total). Thus 300ms end-to-end is below the observed FC panel activation floor; the practical target is approximately 365ms for a small region and 465ms for a full 4,000-byte plane. No faster waveform or clock should be assumed safe without physical qualification.


BIO remains an explicit development lab backend selected after GPIO startup, based on the demonstrated write-only benchmark. It is not production-qualified until target build, physical speed, RAM readback, teardown, failure cleanup and ownership tests pass. This is a release gate, not a claim of complete hardware qualification.


## Overlay upgrades and stale-candidate protection

The clean build script runs `patches/xous-console-overlay/apply.py` on every build. If the pinned Xous checkout already contains the BaoBAB overlay, the installer verifies the complete expected dirty-file set before updating any file. It upgrades only previously known BaoBAB overlay blobs whose exact Git blob hash is allowlisted; any unknown local modification causes a hard stop and is never overwritten.

Before compiling, the build script archives an older `candidate/apps.uf2` outside the flashable candidate directory, removes stale application images/manifests and writes `candidate/BUILD-INCOMPLETE.txt`. It runs `cargo test -p baobab-welcome` and, after packaging, checks that the combined signed image contains both resident applications and the current Welcome input marker. The incomplete sentinel is removed only after all candidate hashes verify. If the script exits early, do not flash anything from `candidate/`.


## Display idle power-off and wake behavior

Welcome attempts the qualified analogue power-off and deep-sleep sequence after 180 seconds without navigation or control activity, aligned with the conservative normal F7 refresh interval to avoid a short idle sleep followed by a cooldown-blocked wake. The visible e-paper image is expected to remain bistable without supply power; this source-level sequence does not prove optical retention or eliminate ghosting. The development console also exposes `app sleep display` for an immediate, observable pre-unplug test. A successful request should log `[WELCOME-POWER] explicit display power-off and deep sleep completed` and report controller state `sleeping`. The next display presentation after deep sleep requires controller reinitialization and a normal full F7 base; preserve the 180-second conservative normal-refresh cooldown. Do not use sleep as a way to bypass refresh timing. Physical power-off, wake and image-retention behavior must be measured separately.


## Physical button navigation

Welcome owns one persistent `ButtonMatrix` for the life of the process. Navigation, console `buttons read/watch/raw` requests and bounded button tests reuse this exact instance; the console does not configure matrix GPIO directly. The owner loop samples every 10ms, uses the qualified 1ms row settle and 20ms debounce, rejects ambiguous chords, and emits one action on the debounced press. A neutral sample rearms the gesture. The console logs the input mask and elapsed time through completion of the corresponding display action. The panel's BUSY/refresh time remains a separate physical latency component. All nine contacts and visible response time still require board-level verification.


## Firmware footprint profiles

The standard development candidate keeps the USB console, Welcome UI, peripherals and system process. Both standalone device packages explicitly match the pinned Xous release profile (`opt-level = "s"`, one codegen unit, fat LTO, no debug information). The build excludes optional software cryptographic known-answer diagnostics and verbose Welcome boot logging by default. These checks remain available as explicit build-time options:

```sh
BAOBAB_DEBUG_BOOT=1 bash firmware/apps/welcome-device/build-clean.sh
BAOBAB_SOFTWARE_CRYPTO_DIAGNOSTICS=1 bash firmware/apps/welcome-device/build-clean.sh
BAOBAB_DEBUG_BOOT=1 BAOBAB_SOFTWARE_CRYPTO_DIAGNOSTICS=1 bash firmware/apps/welcome-device/build-clean.sh
```

The software crypto checks use public known-answer fixtures. They are diagnostic-only and are not the device signing implementation. Disabled checks are reported as UNAVAILABLE rather than PASS. The default candidate remains a development image with the upstream USB console.
