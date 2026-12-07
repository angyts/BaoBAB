# Mistakes made — BaoBAB engineering log

## DRV2605L bring-up (2026-11-26 Singapore time)

Observed: initial NACK with VIN 0.7 V and SDA/SCL 3.3 V; after correcting supply connection, ACK at 0x5A, VIN 3.3 V, ID 7/status E0, 31 register reads and 10/10 identity tests. One earlier console freeze recovered after reboot. Spare motor 38.5 ohms, installed output pair 38.8 ohms. Motor rating unknown; similar 1027 datasheet is not proof of identity. Pulse commands returned Ok but no vibration. Subsequent dump showed clamp 8C and control3 A0 instead of programmed 40/A8. No proof of cause; standby should retain registers (TI datasheet section 8.4.1.4). Brownout, transport, firmware or other reset remain hypotheses.

Mistakes: treated successful bus transactions as physical success; accepted any Ack count on writes; omitted wake delay, mode/amplitude and post-stop readback; used magic register constants and unverified voltage interpretation; wrote playback before mock tests and full datasheet audit; did not establish regulator headroom or motor ratings; implied software duration was a hard safety bound despite blocking HAL calls. Earlier NACK was not a successful device test. No evidence warrants resoldering yet.

Xous bcfdca404: PB11/PB12 AF1 channel0 400kHz. UDMA write constructs address/register/data/STOP and awaits completion; read resets controller as documented workaround. Busy loops without timeout can hang; no evidence yet that writes are broken. Do not modify upstream HAL speculatively.

Corrective action: disable pulse command, test harmless waveform slot while GO=0, verify immediate/delayed/standby/rewake retention, restore original value, report cleanup independently. New audit not compiled or hardware tested. A blocked HAL can still prevent cleanup. Next: mock transport tests, audit exact register definitions and timing, establish power headroom and motor ratings, then bounded playback with independent physical observation. Do not claim hardware validation until observed.

Reference: https://www.ti.com/lit/ds/symlink/drv2605l.pdf

## General rules

Read primary datasheet and pinned HAL before implementation; separate measured facts from assumptions; test no-load register access before actuation; use named constants, explicit state transitions, checked writes and error reporting; test mock failure paths; compile before claiming readiness; record hardware results and failures; breadboard before permanent soldering. No irreversible security changes or real wallet funds.

## Follow-up: register audit and RTP encoding

Hardware audit passed immediate, delayed, standby and rewake readback and restoration. TI section 8.5.8.1.1 figure 26 exposes a specific prior mistake: unsigned open-loop RTP uses midpoint as neutral, not zero. Old stop wrote zero before standby, potentially commanding negative drive; old 10–30% unsigned commands were not positive low-intensity pulses. New diagnostic uses signed RTP, zero neutral, 0x7F forward, disables startup boost, sets clamp 0x64, enters standby before clearing RTP, and traces configuration retention. Motor and regulator ratings still unverified; trace is experimental, not a hard timed safety bound. New revision not compiled or hardware tested. No OTP writes.

## Speaker bring-up: I2S pin accessibility assumption

We found UDMA_I2S in the Baochip SVD and initially treated its existence as if it could be wired directly to the Dabao expansion header. RTL inspection showed UDMA I2S master signals are AF1 on Port D pins PD10 (SD), PD11 (WS/LRCLK), PD12 (SCK/BCLK), while the official Dabao 40-pin GPIO pinout lists PB and PC header GPIOs, not those PD pins. The exact accessibility of PD pins on test pads/other connectors is not yet known. Do not wire guessed PC9/PC10/PC11 as UDMA I2S. If using accessible PB/PC pads, we must explicitly implement/validate a BIO-generated I2S stream and check resource/timing conflicts. Lesson: a peripheral's register map and presence in RTL do not imply its pads are exposed on the dev-board header; trace SoC AF mux, package pads, board routing and header pinout before proposing wiring.


## Welcome device integration: console removal and incorrect application packaging (2026-12-05)

### What happened

The first physical Welcome candidate was packaged with the standalone `xous-app-uf2` tool. Its output contained only `baobab-welcome-device`. It replaced the previous detached-app image and removed `dabao-console`, the USB serial REPL and hardware-debugging interface.

After flashing, the board continued to enumerate as a USB serial device, but the familiar console commands were gone. Reset caused the USB TTY to disconnect and reconnect. That only establishes USB re-enumeration; it does not prove that Xous or either application reached its entry point. We had removed the diagnostic interface needed to distinguish kernel boot, app-loader startup, console startup and Welcome startup.

### Mistakes

- Treated a valid standalone app UF2 as equivalent to integrating the app into the existing Dabao detached-app layout.
- Did not inspect and verify the final process inventory before recommending a flash.
- Failed to preserve `dabao-console` as a mandatory recovery/debug process in the development image.
- Did not make console presence a hard build acceptance requirement before the first flash.
- Initially assumed that passing a named `name:path` prebuilt binary to `cargo xtask dabao` would include it. Inspection of the pinned Xous revision showed that although the cratespec parser recognizes `BinaryFile`, the Dabao `create_detached_image()` path receives only app ELF paths returned by `builder(&self.apps, ...)`; it does not append the external binary file. The proposed invocation was therefore not a reliable way to include Welcome.
- Initially made Welcome panic if display transport initialization failed. That would terminate the app instead of leaving a stable process and useful diagnostic trail.
- Treated USB disconnect/reconnect during reset as if it could indicate successful Xous/application startup. USB enumeration alone cannot prove that the kernel, detached-app loader, console or Welcome process started.
- A README initially described the first page as Software when the entry point rendered `SystemInfoPage::Device`; corrected the documentation.
- Added a local verification check that searched `strings candidate/apps.uf2` for `dabao-console`, then encountered a local false negative / unexplained mismatch even though CI's equivalent check passed. The check was not sufficiently diagnostic: it did not report whether the console ELF existed, whether its bytes were in `app-presign.img` and `apps.img`, or whether process-name metadata was correct. A single opaque grep failure is not enough to identify the packaging stage that failed.

### Corrective implementation

Inspected pinned upstream Xous source at `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`, including `xtask/src/main.rs`, `xtask/src/builder.rs`, `tools/src/bin/xous-create-detached-app.rs`, `tools/src/bin/xous-sign-image.rs`, `apps-dabao/dabao-console`, `apps/hello`, `apps/app-loader`, `services/xous-log` and `services/usb-bao1x`.

The corrected build flow:

1. Builds the matching Dabao loader/kernel and upstream `dabao-console` ELF using `cargo xtask dabao dabao-console --no-timestamp`.
2. Builds the Welcome Xous ELF with the explicit `debug-boot` feature.
3. Invokes the upstream `xous-create-detached-app` tool with two `--inif` entries: the console ELF and Welcome ELF.
4. Signs the combined detached image with upstream `xous-sign-image`, using pinned Dabao constants: `APP_RRAM_START - KERNEL_START = 0x260000`, `SIGBLOCK_LEN = 768`, minimum Xous version `v0.9.8-791`.
5. Requires both process names in the final app image and verifies ELF/UF2 SHA-256 checksums before accepting a candidate.

Welcome now has an explicit `debug-boot` feature and ordered `[WELCOME-BOOT]`, `[WELCOME-BOOT BIO]` and `[WELCOME-BOOT FAIL]` checkpoints. They cover log service, Ticktimer, BIO/IOX resource acquisition, BIO core initialization, pin mapping, FIFO handles, framebuffer rendering and initial display presentation. If display transport initialization fails, Welcome logs the error and remains resident rather than panicking. The upstream USB console hooks the Xous log server's USB mirror, so Welcome log records can be observed over the console while retaining the REPL.

### Verification and remaining limits

GitHub Actions run 29 (`47511665764`) passed portable host tests and the Xous device build. Its log confirms that the combined detached image contains both `dabao-console` and `baobab-welcome-device`, and confirms the ELF/loader/Xous/apps checksums. Artifact ID: `15928534760`. This verifies compilation and packaging in CI only; it does not prove physical boot, USB log mirroring or e-paper operation.

A subsequent local run reached signing and produced `apps.uf2`, but the local post-build marker check reported `dabao-console marker missing`. This is unresolved and must be diagnosed before flashing. Do not weaken or remove the check. Improve it to inspect the console ELF, unsigned detached image (`app-presign.img`), signed image (`apps.img`) and final UF2 independently, and verify the actual Xous process-name tag rather than relying solely on a generic strings grep. Compare the local process inventory with the successful CI artifact.

Do not flash a development `apps.uf2` unless both process entries are positively verified and checksums pass. Keep the console in every development image until a separate recovery interface is designed and tested. Never interpret USB enumeration alone as proof of successful app startup. Capture console boot output before diagnosing a blank display.

Relevant BaoBAB commits include `45fbe46` (debug-boot feature), `1811b85` (Welcome boot checkpoints), `85a9972` and `dc1ecdd` (BIO diagnostics), `ef0bd9d` (corrected detached-app packaging), `c7d79be` (packaging documentation correction) and `1870086` (successful CI handoff).


### Follow-up: false-negative console marker check caused by shell pipefail (2026-12-05)

The local build printed `ERROR: dabao-console marker missing`, but the user's immediate follow-up showed that `strings candidate/apps.uf2` contains both `dabao-console` and `baobab-welcome-device`. The marker check was:

```sh
strings "$CANDIDATE_DIR/apps.uf2" | grep -q "dabao-console"
```

The script uses `set -o pipefail`. `grep -q` exits as soon as it finds a match; `strings` can then receive SIGPIPE while still writing. With pipefail enabled, the pipeline may return non-zero even though grep found the marker. This created a false failure and incorrectly suggested the console was absent. Corrected in commit `78ac66d`: capture the complete `strings` output to a temporary file, then search that file, avoiding the early-exit pipeline.

The user's first four diagnostic commands also used the wrong relative path: from `BaoBAB-clean/apps/welcome-device`, `../xous-core-clean` points inside `apps/`; the sibling checkout is `../../xous-core-clean`. Those four missing-file errors were path mistakes, not evidence of missing build artifacts.

The final `strings candidate/apps.uf2` output did show both application name markers. This is positive evidence that both names occur in the image, but a generic strings match alone is not a complete validation of the Xous `PNam` process-name argument or runtime launch. Keep the stronger image/process inventory check and inspect the detached-image tool's reported process names before flashing. Do not claim the board will boot either process solely from strings output.


## First combined-image physical boot: application starts, display transport times out (2026-12-05)

The combined image with both `dabao-console` and `baobab-welcome-device` booted far enough to provide the console and emit Welcome logs. The Welcome app reached its idle/event loop, so this was **not** an application-launch failure. The initial display operation failed with:

```text
[WELCOME-BOOT FAIL] initial e-paper present failed:
    Controller(Transport(BusyTimeout))
[WELCOME] Startup sequence finished; entering idle/event loop
[WELCOME-BOOT 09] application remains resident; console remains available
```

The console process listing also showed Xous services and the running Welcome process. This confirms the app is resident, but the display did not complete its first present.

The error alone does not identify the failing stage. In this transport, `BusyTimeout` can arise from either:
- waiting for the BIO program's FIFO2 completion token after a CS-release control word, or
- waiting for the active-high panel BUSY pin to reach its requested level.

The portable controller also distinguishes failure to observe BUSY assertion (`ActivationNotObserved`) from a timeout waiting for BUSY to return low. The observed raw `BusyTimeout` therefore must not be simplistically described as "panel BUSY never asserted" without the new stage-specific trace.

Corrective action: added debug logs for BIO FIFO completion waits (sequence number, completion token, elapsed time or timeout), CS control enqueue, DC mode, SPI transfer length/first byte, RESET transitions, and PB4 BUSY wait sequence (requested level, initial sample, reached level or timeout/last sample). Commits: `4b376e4` and `27ab3ec`. These logs are intended to distinguish a stalled BIO FIFO program from an incorrect/stuck BUSY input and to identify which controller wait fails.

Do not yet change BUSY polarity, pin mapping, timing, BIO program or wiring based only on the generic error. The physical wiring plan defines PB4 as active-high BUSY. First collect the new trace. If FIFO completion times out, audit BIO instruction/FIFO semantics and queue handling. If PB4 wait times out, compare sampled level against a direct electrical measurement and verify IOX setup/pin routing. If all BUSY waits pass but refresh is visually absent, then inspect SPI waveform, CS/DC framing, reset and controller command sequence.

This is the first physical runtime confirmation that the combined Xous image launches Welcome; it is **not** evidence that the BIO SPI transport or e-paper refresh works. Keep the USB console in all development images.


## Screen framebuffer bit-order mismatch with MicroPython MONO_HLSB (2026-12-05)

### What happened

The first Rust framebuffer implementation documented and tested MSB-first pixel packing within each byte. The authoritative MicroPython reference, `component-tests/epaper/micropython/epaper_v4.py`, constructs the panel framebuffer with:

```python
framebuf.FrameBuffer(buf, 122, 250, framebuf.MONO_HLSB, 128)
```

The MicroPython fallback pixel helper also uses `1 << (x & 7)`, confirming that pixel x=0 occupies bit 0 (LSB) of each byte. The advanced landscape renderer maps logical (x,y) to native (y,249-x), matching the Rust clockwise landscape transform. SPI itself remains MSB-first on the wire; that is a separate setting and must not be confused with the pixel bit order inside framebuffer bytes.

### Mistake

The Rust framebuffer used `0x80 >> (x & 7)` and preserved the two high bits of the final byte as visible, which did not match `MONO_HLSB`. This was a source-derived mismatch that could produce horizontally bit-reversed pixels within each byte even if SPI timing and controller commands were otherwise correct. The previous host test name explicitly asserted the wrong MSB-first pixel format.

### Correction

Changed native pixel masks and reads to `1 << (x & 7)`, changed the last-byte visible mask to `0b0000_0011` (the first two LSBs are visible for 122 pixels in a 128-pixel stride), and changed padding canonicalization to force the upper six bits white. Updated corner-rotation and bit-order tests. Commits: `b8bed16` and `eec07fb`.

This corrects the source-level format mismatch. It does not prove physical rendering; the updated image must still be tested on the panel and compared with the known-good MicroPython pattern.

## Development console diagnostics removed during Welcome bring-up (2026-12-05)

The previous experimental console had extra e-paper, button and haptic diagnostics. The clean upstream console did not contain these local/uncommitted extensions, so they disappeared when we deliberately rebuilt from the GitHub-pinned Xous source. The first combined image retained only upstream console commands. This was another source-of-truth gap: the hardware test modules were in BaoBAB, but the corresponding console integration had not been preserved as a source-controlled overlay.

Correction: added `patches/xous-console-overlay` to BaoBAB. The build script applies it only to the pinned Xous revision and verifies the exact set of modified files. It adds `app`, `epaper`, `buttons`, and `haptic` commands and console boot checkpoints. The e-paper console commands use IPC to the Welcome owner rather than manipulating display GPIO directly. The overlay itself must pass clean CI target compilation before flashing.

## App start semantics and unsafe dynamic-loader shortcut avoided (2026-12-05)

Xous detached applications are registered in the process-name argument and launched by the normal boot loader. The console's `app start welcome` command activates the already resident Welcome process over IPC; it does not create a new process. The upstream `app-loader` fetches ELF files over HTTP and uses a spawn stub. We did not add this unmodified network loader as the mechanism for launching wallet/OTP/password-manager/security apps because arbitrary downloaded executable loading is not an acceptable trust boundary for those applications. A true on-demand launcher must verify signed, allowlisted packages before spawning.

## Advanced screen-test features still missing from the Xous BIO adapter (2026-12-05)

The advanced MicroPython qualification includes PC2 bidirectional readback (switch to input before read clocks, discard the dummy byte), selector 0x41, register 0x27 reads, exhaustive patterns for both 0x24/0x26 RAM planes, controller RAM wipe verification, and an experimental secure-clean sequence. The current Xous BIO adapter is write-only and does not implement these. We must not describe its visual white/black/graphics selftests as RAM integrity tests or secure erasure. Implement and physically qualify bidirectional readback before adding any wipe/secure-clean API.


## Development console debug feature was declared but not enabled (2026-12-05)

The console overlay added a `debug-boot` feature and used `#[cfg(feature = "debug-boot")]` around verbose startup logging, but the overlay left the package's default feature list unchanged. The build helper invokes `cargo xtask dabao dabao-console` without a feature override, so the new console boot checkpoints would not have been compiled in. The Welcome executable did enable its own `debug-boot` feature, which could make the documentation appear correct while the console remained at Info level.

Correction: the source-controlled overlay now includes `debug-boot` in the development console's default features. This preserves the upstream command REPL and USB log mirror while compiling the detailed console startup checkpoints. The overlay remains pinned to Xous revision `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`. Commit: `7cc830c`.

## E-paper power-off used the strict refresh BUSY assertion rule (2026-12-05)

The MicroPython advanced qualification's `gx_poweroff()` calls `activate(0x83, strict=False)`: it permits the short BUSY assertion pulse to be absent within 20 ms, but if BUSY does assert it still waits for bounded release. The Rust power-off path initially reused the strict physical-refresh BUSY assertion wait. That was not an exact port of the reference behaviour.

Correction: `Controller::power_off_and_sleep()` now calls the transport's `wait_busy_release()` hook, whose BIO implementation uses the 20 ms optional assertion window and bounded release, then retains the required 2-second post-sleep settling delay. Normal F7/FC physical refreshes continue to require strict BUSY assertion and release. Commit: `dd53d1d`.


## Build metadata shell script used escaped literal newlines (2026-12-05)

The final candidate metadata block in `apps/welcome-device/build-clean.sh` contained literal backslash-`n` sequences between several `echo` commands. This did not affect the firmware image itself, but it could concatenate the metadata lines and make the build report difficult to parse.

Correction: each metadata field and the process-inventory summary now has its own shell command line. Commit: `8760120`.


## CI caught two more development-build verification mistakes (2026-12-05)

A GitHub Actions run was deliberately used as the next validation gate after the screen-spec changes. It caught:

1. The edge-pixel host test still expected the old bit mask. Under the confirmed `MONO_HLSB` layout, logical landscape pixel (249,121) maps to native (121,0), i.e. bit 1 of the last byte. Clearing it produces `0xFD`; the six padding bits (2..7) remain white. The test expected `0xFF` in the low six bits and was stale. Corrected to assert the exact `0xFD` byte.
2. The console-overlay verifier sliced Git porcelain status lines from index 3. The checkout produced a status layout where that dropped the first character of the path. The parser now starts after the two status columns and strips the separator whitespace.

The first CI run also exposed that the already-applied overlay needs a migration path when enabling the console debug feature. That migration and its feature-anchor correction are now in `patches/xous-console-overlay/apply.py`. Do not flash any candidate until the new full CI run passes. Relevant correction commits: `8dad3b7`, `5377ad6`, `cdd3548`, plus overlay migration commits `976b532`, `67190b4`, `03f8a0b`.


The first attempt to make the status parser more robust introduced a literal `\\n` inside a Python comment, which commented out the subsequent `path = ...` assignment and raised `UnboundLocalError` in CI. The source now contains a real newline and the assignment is active. This was caught by the full clean-checkout workflow before any firmware was produced. Fix: `f7524e9`.


## Console haptic submodule used the wrong Rust path (2026-12-05)

The overlay stored `haptic_api.rs` as a sibling of `haptic.rs` under `src/cmds/`, but `mod haptic_api;` inside `src/cmds/haptic.rs` makes Rust search under `src/cmds/haptic/haptic_api.rs`. The clean Xous CI build caught this before producing firmware.

Correction: `haptic.rs` now declares the sibling explicitly with `#[path = "haptic_api.rs"] mod haptic_api;`. Commit: `4d1cbda`.


## Welcome control endpoint was registered only after successful BIO initialization (2026-12-05)

The first Welcome main loop registered `_BaoBaB Welcome Control_` only after `BioSpiIo::new()` succeeded. If resource acquisition or BIO setup failed, the process remained resident but blocked in a sleep loop without registering the endpoint. This meant `app status welcome`, `epaper status` and explicit retry could not reach the app precisely when they were needed most.

Correction: register the control server before display hardware acquisition. Store the display owner as an `Option`; if BIO/IOX setup fails, keep the process responsive and report state `uninitialized` plus the transport error. `epaper retry` / `app start welcome` now attempts to create the display transport again, while a latched controller fault uses the explicit recovery path. No automatic retry loop is introduced. Commit: `ae14834`.


## Development USB console keypress logging flooded the USB mirror (2026-12-05)

The source-controlled overlay enabled Debug logging for ordered console boot checkpoints. The pinned upstream `apps-dabao/dabao-console/src/shell.rs` also logs the full console operation at Debug level in its input loop. Because the console mirrors Xous logs over the same USB serial path used by the REPL, logging every keypress at Debug can flood the diagnostic stream and interfere with interactive use.

Correction: the BaoBAB overlay changes only that per-keypress record to Trace, keeps boot checkpoints at Debug, adds `src/shell.rs` to its exact modified-file allowlist, and verifies the expected Trace marker. This is a source-level fix; verify the clean-checkout overlay and console build in CI.

## Rust e-paper reset pin levels differed from the qualified MicroPython baseline (2026-12-05)

The archived `KNOWN_GOOD_SOFTSPI_2026-11-28.md` explicitly initializes PC0/SCK low, PC2/DIN low, PC3/CS high, PB2/DC low and PB3/RESET high. The portable Rust `SoftSpiTransport::hardware_reset()` previously drove DC and DIN high before pulsing RESET, and `BioSpiIo::new()` initialized PB2/DC high. That was an unnecessary mismatch with the known-good electrical idle state.

Correction: the Rust reset path now sets DC and DIN low before reset, the BIO adapter initializes PB2 low, and its tracked initial DC mode is Command. A mock test asserts the DC/DIN levels. This does not prove physical SPI operation; CI and board qualification remain required.


## Experimental BIO SPI audit (2026-12-06)

At the pinned Xous revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9, libs/bio-lib/src/lib.rs documents x23 as clear-on-zero and x31 as core ID plus elapsed clocks. The experimental assembly incorrectly used positive clear masks and returned x31 while the host expected fixed tokens. Corrected complemented masks and explicit 0xA5 completion. Duplicate GPIO diagnostics also prevented compilation. Local target build passed after these corrections; 102 portable tests passed before the assembly changes, not hardware qualification. Global output snapping is shared (libs/bao1x-hal/src/bio_hw.rs); do not enable it for this driver. Preserve F7 timestamp on fallback. First BIO benchmark deliberately excludes hybrid RAM readback, whose CS continuity remains unqualified. Retain ownership on controller fault or failed shutdown rather than automatically switching. Cleanup failure paths and physical timing remain unverified. No production security or hardware success claimed.


### First physical BIO write qualification (2026-12-06)
Candidate 596fb9c0827e41ed890c6dd0b76ed3a7918d91f5 was built locally with pinned Xous bcfdca404, both detached applications verified, and deployed apps-only. User confirmed walking bird and FPS screen visually correct. Reported average 1.45 FPS, maximum 1.53 FPS versus historical GPIO 0.62/1.33; starting conditions may differ. Hybrid RAM readback and cleanup remain unqualified. Preserve this checkpoint before optimizing. Do not increase clock or change waveform based on this result.


## BIO DC acceleration gate and BUSY polling optimization (2026-12-06)

The 2.37 FPS 100-frame FC benchmark was visually confirmed by the user. Do not move PB2/DC into BIO as a speculative optimization: `docs/design/XOUS_DISPLAY_TRANSPORT.md` records contradictory PB mapping helpers in pinned Xous `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`; `docs/design/TRUSTED_DISPLAY_SERVICE_ARCHITECTURE.md` independently says to keep PB2/PB3/PB4 on IOX until resolved against RTL and verified. The current safe mapping remains BIO16/18/19 for PC0/PC2/PC3 only, with PB2/DC, PB3/RESET, PB4/BUSY on IOX.

Instead, a low-risk experiment reduces Ticktimer IPC in the PB4 BUSY wait loop. PB4 is still sampled every 1ms; elapsed-time deadline IPC is checked every eight polls, bounding additional timeout overshoot to seven 1ms polling intervals. Physical BUSY assertion and release checks remain mandatory; no electrical timing, pin mapping, waveform or refresh policy changed. Commit `8b56f345` is source-only until the target build and physical timing are requalified. Do not claim an FPS gain before the next board run.

The FC region/activation/post-rewrite messages were also emitted at Debug level in every frame when `debug-boot` set the global log level to Debug. They are now Trace-only, preserving detailed diagnostics when explicitly enabled without sending routine per-frame log IPC during normal qualification. Commit `e2d281e`; no measured performance gain until the next physical run.


## Third physical BIO FC benchmark and remaining log overhead (2026-12-06)

Candidate `6d21f82` passed 104 portable tests and the clean combined target build; the user flashed apps-only and visually confirmed the 100-frame animation. Log result: 100 frames, `present_ms=40918`, `wall_ms=40938`, sustained 2.44 FPS, max 2.45 FPS; BIO retained. This is a modest increase from 2.37 FPS, not 3 FPS. The log still contained one Debug-level `[WELCOME-BUSY] wait PB4=...` message for each BUSY wait (hundreds per run), despite completion logs already Trace. Corrected in `db81308` by demoting the entry message to Trace. Do not attribute that change to the already-tested 2.44 FPS image; it needs the next build and physical comparison.


## Final BIO e-paper write-path benchmark (2026-12-06)

The user requested one final screen-driver iteration. Candidate `e1da6751c56db251e7c62ea7f85f55aaafa8ea02` passed 104 host tests, the pinned Xous target build and combined detached-app packaging. The candidate contained both detached apps, all candidate hashes passed, and the loader was byte-identical to the known-good backup. Only apps.uf2 was flashed. User visually confirmed the 100-frame animation/result. Device log: 100 frames, `present_ms=40622`, `wall_ms=40642`, average 2.46 FPS, maximum 2.46 FPS, BIO test PASS. The per-wait PB4 Debug log flood was absent after `db81308`.

This is the final FPS iteration for this screen-driver workstream. Do not chase 3 FPS by bypassing BUSY or changing unqualified LUT/voltage/timing. FC BUSY takes about 357–362ms, already longer than the 333.3ms frame budget for 3 FPS. Host software optimization alone cannot overcome that floor while retaining FC. A faster result requires a separate manufacturer-supported waveform and physical qualification, or a different panel.

The BIO run is write-only qualification. It does not qualify BIO PC2 RAM readback, complete resource teardown/failure cleanup, authoritative HAL pin leasing, long-run ghosting/endurance, power/temperature margins, or production trusted-service integration. The 100-update test is a bounded opt-in laboratory exception; normal policy remains five partial updates and the normal F7 cooldown remains unchanged. See `docs/performance/BIO_Epaper_SPI.md` for the complete evidence record and future research/test backlog.


## Passive System Information boot presentation (2026-12-06)

The Welcome app previously registered its control endpoint and rendered the Device System Information framebuffer but deliberately left the panel untouched until an explicit console activation. The product decision is now explicit: the passive, read-only System Information page is the sole permitted boot-time display operation. This is ordinary UI, not a diagnostic.

Implementation: after registering `_BaoBaB Welcome Control_` and rendering the existing landscape page, Welcome constructs the physically qualified GPIO/IOX transport and attempts exactly one normal F7 presentation. It does not select BIO, scan buttons, run RAM patterns, invoke TRNG/crypto, or run any peripheral tests at boot. The display owner is retained even if the first presentation fails so `app status welcome` and `epaper retry` can inspect/recover it. If transport creation itself fails, the process remains resident with a recorded transport error and the USB console remains available. There is no automatic retry loop.

The default remains GPIO because it is the physically qualified baseline; BIO is an explicit lab backend and is not promoted to default by the 2.46 FPS write-path benchmark. This source change does not prove the new boot-time System Information page is physically visible. Require portable host tests, clean pinned target build, combined app inventory and artifact hashes before flash, then separately record the board's visual result.


## Stale combined application image flashed after overlay upgrade aborted (2026-12-06)

The user pulled BaoBAB `main` at `c88ddd5` and the portable suite passed 106/106. The clean Xous build then stopped with `Overlay file differs from BaoBAB source: src/cmds/buttons.rs`. The already-applied overlay migration path updated the manifest and shell logger but did not synchronize source-controlled overlay files. Because the previous `candidate/apps.uf2` remained in place, the subsequent manual flash command transferred the previous valid artifact (2323 blocks, no transfer errors), not the requested current build. This explains the missing bird/navigation changes; it was not a branch or target-selection problem.

Correction: the overlay migration now checks that the Xous worktree contains exactly the expected BaoBAB-managed paths, then upgrades a changed overlay file only when its Git blob hash matches the specifically recorded immediately previous BaoBAB version. Unknown local edits are never overwritten. The build script now archives any previous app candidate outside the flashable candidate directory, removes stale app-image outputs and manifests before applying the overlay/build, leaves a `BUILD-INCOMPLETE.txt` sentinel on failure, runs the portable host tests, and requires the current `[WELCOME-INPUT]` marker in the combined signed apps image. The sentinel is removed only after successful packaging and checksum verification.

Evidence boundary: this fixes the stale-overlay/stale-artifact path in source. The user must rerun the clean build and confirm the installer reports the button overlay upgraded, 106+ host tests pass, the target ELF compiles, the process inventory contains console and Welcome, and the new marker is present before flashing apps-only. Do not interpret a successful UF2 transfer as proof the candidate is current.


## Welcome input felt laggy and display sleep was hard to verify (2026-12-06)

The first physical bird/navigation build polled the matrix owner loop every 50ms and emitted a gesture only after the debounced press/release cycle. This added avoidable software latency before the e-paper BUSY/FC update time. Correction: navigation gestures now emit once on a debounced single-button press, remain disarmed while held, and rearm only after a neutral sample. Ambiguous chords cancel the gesture. The owner loop poll interval is reduced to 10ms; the 20ms matrix debounce, 1ms row settle, measured e-paper BUSY cycle and refresh cooldown are unchanged. The optional screen-test confirmation deliberately remains a separate Select press followed by release.

The panel's power-off path is the qualified sequence 0x22/0x83, master activation 0x20, bounded BUSY handling, then deep sleep 0x10/0x01 and the documented two-second settle. Welcome now attempts this after 180 seconds of inactivity, aligned with the conservative normal F7 interval so an ordinary wake after idle does not immediately incur a cooldown wait. An explicit `app sleep display` console command now allows a controlled pre-unplug test and reports whether the controller reached Sleeping. Deep sleep invalidates controller RAM/frame base; the next presentation requires initialization and a normal F7 full refresh, so do not shorten or bypass the 180-second conservative F7 interval to make wake appear faster. E-paper pigment should retain its optical image without power; apparent fading/ghosting after unplug is not by itself proof that the controller failed to power off. Compare visual retention after a logged successful sleep against a known-good full refresh and record the elapsed time and panel state. Physical sleep and retention remain unverified by this source change.


### Follow-up: avoid per-poll IOX reconfiguration for button scanning

A second review found that the navigation loop constructed and dropped `ButtonMatrix` on every 10ms poll. Its constructor configured seven pins and Drop released them, causing repeated IOX setup traffic and avoidable input latency. Correction: Welcome now owns one persistent `ButtonMatrix` for the process lifetime. Navigation, the USB console's raw/read/watch IPC, and bounded physical tests all reuse that same instance synchronously. The scanner is released only when the Welcome process exits. The test runner no longer creates a competing matrix. The loop logs elapsed time from debounced input recognition through completion of the resulting display action, so the next hardware run can separate software input latency from e-paper BUSY/refresh time. This source change is target-build and physical-latency pending.
