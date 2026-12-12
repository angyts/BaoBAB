# Welcome development handoff — 2026-12-04

## Resume point
**Resume point (updated 2026-12-05):** The owner has completed the standalone MicroPython e-paper qualification. Results are documented in component-tests/epaper/QUALIFICATION_2026-12-04.md, docs/design/EPAPER_HANDOFF.md, docs/design/DISPLAY_HANDOFF.md, and the proposed Rust service contract in docs/design/EPAPER_RUST_API.md. We can now begin host-testable graphics and Rust display-driver work. This is not a completed Xous production driver qualification: experiments used the blue V1.5 adapter and standalone MicroPython SoftSPI, and exact panel model remains probable rather than confirmed.

## Completed
- Device-first architecture and permission-controlled companion/debug console: [WELCOME_MVP.md](WELCOME_MVP.md).
- Patrick Hand, monochrome hand-drawn tree/bird identity, monospace security-critical values: [VISUAL_IDENTITY.md](VISUAL_IDENTITY.md).
- Root Cargo workspace and standalone no_std Welcome diagnostic core in apps/welcome.
- Owner ran cargo test -p baobab-welcome on Mac: 3 passed, 0 failed (all seven press/release pairs required; failures do not block subsequent stages; stray releases ignored). This verifies logic only, not hardware.
- Generated storyboard approved as temporary artwork; owner plans final Wacom illustrations. Binary storyboard upload and runtime assets remain pending.

## Display qualification gate
Extend component-tests/epaper rather than creating another driver. Identify actual panel/driver revision and wiring; do not conflate standard HAT V4 with blue V1.5 SoftSPI baseline. Record firmware revision, backend, pin map and test conditions.
- Full white/black, checkerboard, orientation and edge clipping/bit ordering.
- Measure full refresh latency and BUSY behavior.
- Verify supported partial refresh and regional update separately; record actual affected region and latency.
- Move a bird sprite against a stationary tree; erase old position and update union of old/new bounds, aligned to controller requirements.
- Assess ghosting across bounded repeated updates; establish full-refresh recovery policy according to panel guidance.
- Test sleep/wake, repeated refresh, bounded BUSY timeout and safe recovery/resource release.
- Record pass/fail/unavailable, measured timings, visible artifacts and logs; no fabricated results. Stop on abnormal behavior.

Engineering qualification is separate from the short user-facing Welcome display test. Both should share the same validated driver. No automatic flashing or destructive security operations.

## Graphics architecture after qualification
Inspect existing Xous graphics facilities before selecting embedded-graphics or another dependency. Prefer reusable no_std primitives and thin BaoBaB UI layer, not a new full graphics engine. Convert Patrick Hand and artwork offline into packed monochrome assets; retain font licensing notices. Keep editable originals separate from generated assets. No runtime PNG/WebP/SVG/TTF decoding on chip. A 250x122 row-aligned 1-bit buffer is 3904 bytes (logical landscape assumption; confirm native controller stride). Measure actual memory and code size. Event-driven rendering, no continuous frame loop; partial updates only when qualified. Trusted display service owns hardware. Preserve device-first permissions.

## Passive System Information boot screen — 2026-12-06

The agreed MVP behavior is to present the passive Device System Information page once during Welcome startup. This is the only automatic display action; it is not a diagnostic. Use the physically qualified GPIO/IOX transport as the boot default, matching candidate `e1da675`. BIO is selected only through the explicit `app test bio` handoff after GPIO startup. The user-confirmed 100-frame FC run at `e1da675` (2.46 FPS, visible output, final PASS) validates that post-startup BIO benchmark path, not direct BIO boot. BIO remains write-only qualified, not production-qualified, until its RAM readback, lifecycle and ownership gates pass. Register the Welcome control endpoint before touching display hardware. On initial transport or F7 presentation failure, keep the Welcome process resident, preserve the error/status for the console, and do not retry automatically. No RAM tests, TRNG/crypto tests, peripheral tests or button-matrix scans run at boot. Explicit console activation remains the recovery path.

## Resume checklist
1. Review bench results and update canonical display driver/API.
2. Select graphics dependency after inspecting Xous and measure resource use.
3. Implement asset converter, bitmap font and placeholder tree/bird graphics, desktop preview using same rendering logic.
4. Integrate physical display and controls, then haptics, motion and audio.
5. Add read-only integrity evidence, optional consent-gated reports and separate debug console; client remains untrusted.
6. Replace temporary art with owner Wacom artwork when available.

## Local workflow
Check git status before switching branches. Welcome is on main, not the bio-i2s-streaming-candidate branch. From main run git pull --ff-only origin main and cargo test -p baobab-welcome. Actual Xous firmware build remains in separate checkout. No physical hardware integration has been verified by the Welcome tests.


## Expanded silicon diagnostics
The owner requested that Welcome cover on-chip silicon, not just attached peripherals. The detailed safe test matrix is now in [SILICON_SELF_TEST_PLAN.md](SILICON_SELF_TEST_PLAN.md). It covers CPU/execution, bounded SRAM scratch testing, read-only RRAM/image evidence, TRNG API/status, cryptographic known-answer tests, all four BIO cores and four BIO FIFOs as distinct resources, DMA variants, read-only security status and the separate physical-peripheral suite.

Important terminology: four BIO cores and four BIO FIFO queues, not four "BIOS channels". Driver/API availability must be checked against the exact Xous revision and silicon stepping before implementation. No test is claimed to have run or passed. All tests must be bounded and non-destructive; no key export, destructive RRAM/fuse/IFR/security operations, tamper triggering, or arbitrary memory/DMA access. Execute shared-resource tests sequentially. Preserve the e-paper qualification pause until physical screen testing is complete.


## E-paper qualification update — 2026-12-05
The standalone MicroPython screen qualification is complete enough to unblock the next software phase. Key evidence from the committed qualification/handoff:
- Current assembly: blue Chinese V1.5 adapter, PC2 bidirectional SDA/DIN, PC0 SCK, PC3 CS, PB2 DC, PB3 RESET, PB4 BUSY, 3.3 V. Do not use the historical HAT V4 PC1 MOSI mapping; it does not match current wiring.
- Logical landscape 250x122; native 122x250; 16-byte stride and 4000-byte framebuffer.
- Full F7 visual refresh passed (~1.953 s BUSY); fast D7 visual refresh passed (~1.710 s BUSY); regional FC + write/activate/rewrite path passed aligned, odd-sized, overlapping and edge updates (~361.5 ms BUSY). Earlier FF regional variants produced duplicate squares; do not use them.
- Four ghost-pattern updates showed no visible ghosting in that bounded test; recovery from actual ghosting and long endurance remain untested.
- Both controller RAM planes passed four patterns each: 8/8, 32,000 bytes, zero readback errors. This verifies controller RAM readback, not optical pixel correctness or authenticity.
- Clipping test, single-pixel/edge updates, menu rendering and host-generated QR scan passed. Landscape direct renderer was substantially faster than per-pixel rotated rendering.
- secure_clean dummy-content experiment passed using conservative 180-second interval, black/white refreshes, both-plane FF wipe/readback and host-buffer checks. This is not production-grade secure erasure: MicroPython heap copies and physical remnants/power loss are not guaranteed erased. Shorter interval remains unqualified.
- Exact panel identity remains a hypothesis (GDEY0213B74 / SSD1680); confirm before relying on panel-specific lifetime/waveform guidance.

## What is now unblocked
1. Implement pure Rust framebuffer geometry, rotation, clipping, stride/padding canonicalisation and dirty-region calculation with host unit tests. Use 250x122 logical landscape and 4000-byte native frame storage; reconcile canonical padding with the REPL reference.
2. Implement a transport-independent controller state machine and mock SPI/BUSY transport tests. Preserve the proven MicroPython sequences as behavioral reference: F7 full, D7 fast full, FC regional with 0x24 rewrite, 0x83 power-off and sleep. Strict bounded BUSY assertion/release for physical activations; do not mistake short internal pulses for full refresh completion.
3. Inspect Xous HAL/resource manager and current uncommitted local xous-core work before integrating. Current PC2 wiring is bidirectional; hardware SPI2 MOSI PC1 is incompatible. Keep display GPIO/SPI/BIO ownership in a trusted service, not Welcome app or host.
4. Port to Xous only after pure-core tests and a verified firmware backup. Run physical regressions on the actual panel; no production claim until Xous path reproduces the MicroPython results.
5. Implement secure display session/cleanup contract only in trusted service, with fail-closed fault state and dummy secrets. Do not describe RAM wipe/readback as optical or forensic erasure.

## Remaining e-paper qualification limitations
- Xous driver path and short fast-init BUSY handling are not yet qualified.
- BIO acceleration is a candidate, not implemented/benchmarked.
- Power-off-only resume, physical power-loss retention, longer endurance, actual ghost-recovery and power/current/temperature qualification remain open.
- Exact commercial panel identity and waveform guarantee remain unconfirmed.
- No production Rust driver or secure display service is implemented yet.


## Pure Rust framebuffer foundation — 2026-12-05
Added `apps/welcome/src/display.rs`, exported as `pub mod display`. This is a host-testable, allocation-free `no_std` core only; it does not access Xous, SPI, GPIO, BIO or the panel. It uses logical landscape coordinates 250x122 and native controller storage 122x250, stride 16, 4000 bytes. White=1, black=0, MSB-first. Rotation mappings follow EPAPER_RUST_API.md. It provides clipped pixel/rectangle drawing, padding canonicalisation, byte-aligned dirty-region detection and region payload copying.

The last native byte contains two visible pixels (bits 7 and 6) and six padding bits (bits 5..0); padding is forced white. This mask was explicitly corrected during review. Tests cover dimensions, bit order, both rotations/corners, negative/offscreen clipping, large rectangle arithmetic, padding, dirty region extraction, last visible edge and undersized output buffers.

Commits: 0e21b44 (module), 3233bfcb (export), 8eb9a80 (padding correction and defensive helpers), 9735109 (crate doc ordering). These changes have been committed to main. **They have not yet been compiled or run in this environment.** Next local step: `git pull --ff-only origin main` then `cargo test -p baobab-welcome`. Review the output before proceeding to mock controller command sequencing. Do not flash hardware at this stage.


## Mock e-paper controller — 2026-12-05
Added apps/welcome/src/epaper.rs and exported pub mod epaper. This is a transport-independent controller state machine with a mock transport in unit tests; it does not drive the display or own Xous hardware resources. It starts Uninitialized and refuses partial refresh until a trusted service explicitly marks a verified full-frame base as ready.

The FC path encodes the measured protocol: data-entry mode 0x11/0x03; X/Y windows and counters (0x44/0x45/0x4E/0x4F); initial image write 0x24; update control 0x22/0xFC; master activation 0x20; strict BUSY assertion/release via the transport; then same window/cursor and second 0x24 write. It deliberately does not use the failed FF regional variants or substitute a 0x26 post-sync write. Invalid regions/payload sizes are rejected before I/O. Any transport or BUSY failure latches Fault so no subsequent refresh is accepted.

Mock tests assert the exact command/data/BUSY event trace, state gating, full-height and edge regions, 16-bit Y addressing, invalid bounds and payload sizes, and fail-closed behavior across transport failures. Commits: 9d8214d (controller), 0fa2702 (module export), ba8820d (test assertion/import cleanup). **These new tests have not yet been run locally.** Next: pull main and run cargo test -p baobab-welcome; review any failures before extending protocol coverage. No hardware flashing or physical display access is required.


### no_std test-harness correction — 2026-12-05
The first local compile of epaper.rs exposed that the mock transport's test-only event log uses Vec and vec! while the crate is no_std. Added `#[cfg(test)] extern crate std;` at crate root and `use std::{vec, vec::Vec};` only inside the epaper test module. Production code remains no_std and has no std dependency. Commits: 97ac78f and d959d62. Re-run `cargo test -p baobab-welcome`; further compile/test feedback is expected before considering the controller complete.


### Mock controller test result — owner verified 2026-12-05
Owner ran `cargo test -p baobab-welcome` on macOS after commit 37319f7. Result: **20 passed, 0 failed, 0 ignored**; doc-tests 0. Breakdown: 3 diagnostic state-machine tests, 10 framebuffer/geometry tests, 7 mock e-paper controller tests. This verifies the pure Rust logic and mock command trace only; no Xous transport or physical e-paper operation was exercised by this run.

Next implementation phase: extend the mockable controller with explicit full-frame initialization/base establishment, full F7 refresh, fast D7 refresh only as a separately qualified policy, power-off/sleep/wake state transitions, bounded recovery/fault behavior, and command trace tests. Preserve the current FC regional sequence and its post-activation 0x24 rewrite. Then add dirty-frame orchestration that only commits the previous-frame snapshot after successful activation and post-write. Keep Xous GPIO/SPI/BIO integration out until these host tests pass.


### Controller lifecycle expansion — 2026-12-05
Extended apps/welcome/src/epaper.rs with explicit transport reset/idle/deep-sleep hooks and three lifecycle operations:
- initialize_and_refresh(frame): documented hardware reset, bounded idle checks, software reset, vendor register setup, full window/cursor, both image RAM planes (0x24 and 0x26), then normal F7 activation with strict BUSY cycle.
- refresh_fast_full_with_temperature_override(frame): explicit opt-in D7 path, including the experimentally used 0x1A=0x64 setting. This is deliberately not selected automatically because it overrides the controller temperature setting.
- power_off_and_sleep(): 0x83 power-off activation, strict BUSY cycle, then 0x10/0x01 deep sleep; controller state becomes Sleeping and partial refresh is rejected until reinitialisation.

All operations latch Fault after transport/BUSY errors. Added mock tests for full-frame setup, both RAM planes, F7, bad frame length, sleep/base invalidation and explicit D7 temperature override. This remains a protocol model; no Xous transport or physical panel operation has been implemented. The new tests have not yet been run locally. Next action: pull main and run cargo test -p baobab-welcome; fix compiler/test feedback before adding dirty-frame orchestration. Do not flash.


### Controller lifecycle tests passed — owner verified 2026-12-05
Owner reports all expanded controller tests passed after the latest lifecycle commits. The earlier 20-test run was green; exact count for the expanded run was not included in the message, so do not invent a count. The new controller operations are still mock-only and have not been tested against Xous or physical hardware.

### Transactional frame tracking — 2026-12-05
Added `FrameTracker` in apps/welcome/src/display.rs. It starts invalid and therefore requires a full refresh before incremental updates. It compares a candidate framebuffer against the last committed 4000-byte snapshot, computes a byte-aligned dirty region and prepares the corresponding row-major payload into caller-owned storage. It does not commit automatically: the display-service caller must call `commit()` only after the controller confirms the entire update succeeded. Call `invalidate()` after reset, sleep or any uncertain transport/controller failure. Four new unit tests cover initial full-refresh requirement, delayed commit semantics, invalidation and right-edge payload extraction. These tests have not yet been run locally.

Next local step: pull main and run `cargo test -p baobab-welcome`. After tests pass, implement a small orchestration function that combines FrameTracker with Controller: full refresh when tracker invalid; no-op when unchanged; FC region update when dirty; commit snapshot only after success; invalidate on controller error. Keep hardware transport out of this stage.


### Transactional display orchestration — 2026-12-05
Added `apps/welcome/src/display_service.rs` and exported it from lib.rs. `DisplayService` combines `Framebuffer`, `FrameTracker` and the mockable `Controller`:
- Invalid snapshot + Uninitialized/Sleeping controller: initialise and F7 full refresh.
- Invalid snapshot + Ready controller: F7 full refresh without resetting the panel.
- Valid snapshot + identical frame: no transport I/O.
- Valid snapshot + changed frame: calculate byte-aligned dirty region, copy into caller-owned scratch, run FC regional sequence including the post-activation 0x24 rewrite.
- Commit the frame snapshot only after controller success; invalidate on controller error.
- Check scratch capacity before any hardware I/O.

Added seven mock tests for initial full refresh, unchanged no-op, partial update, failed-update invalidation, explicit invalidation/full refresh, undersized scratch and wake/reinitialise. `Controller::refresh_full` was added for the valid-controller/invalid-snapshot case. Commits: 8c291d7 (refresh_full), 1672359 (orchestrator), cd0362f (module export). **These new tests have not yet been run locally.** Next: pull main and run `cargo test -p baobab-welcome`; fix any compile/test feedback. This is still a host-side model, not a Xous display service and not physical hardware integration.


### Transactional display orchestration tests passed — owner verified 2026-12-05
Owner confirms the latest `cargo test -p baobab-welcome` run completed successfully after the display-service orchestration was added. Exact test count/output was not included in the confirmation, so no count is recorded here. The passing result covers host-side logic and mocks only; it does not qualify the Xous transport or physical display path.

Next phase: inspect the exact Xous checkout/revision and existing HAL/resource-manager services before writing hardware transport. The current physical panel wiring is PC2 bidirectional SDA, PC0 SCK, PC3 CS, PB2 DC, PB3 RESET and PB4 BUSY. Hardware SPI2 MOSI PC1 is incompatible with this wiring; the proven bench path was MicroPython SoftSPI. Investigate whether BIO can safely own PC2/PC0 timing and bidirectional turnaround, or whether a supported GPIO bit-bang transport is preferable. Do not assume an SPI2 mapping or write a driver until the existing Xous GPIO/BIO ownership model and the user's local uncommitted xous-core changes are inspected. No flashing or direct peripheral access from the Welcome app.


## Xous transport source audit — 2026-12-05
Inspected Xous Core at the revision recorded in the e-paper handoff: bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9. Detailed findings and proposed split transport are in [XOUS_DISPLAY_TRANSPORT.md](XOUS_DISPLAY_TRANSPORT.md).

Key findings: Xous already has a BIO service, resource manager, BioResources/BioApi traits, FIFO handles with Drop, and examples demonstrating claim/init/configure/start/release. BIO resource claims should reserve a core, FIFOs and static pins; do not assume Core0/FIFO0 because the bio-lib README says baosec reserves them for TRNG. Current PC signals map consistently to BIO16/PC0, BIO18/PC2 and BIO19/PC3, so BIO is a plausible candidate for SCK, bidirectional SDA and CS. Keep PB2/DC, PB3/RESET and PB4/BUSY on the IOX/HAL path initially.

Critical finding: inspected Xous source contains inconsistent PB-to-BIO mapping helpers (`bio_bit_to_port_and_pin` uses direct PB mapping, while `port_and_pin_to_bio_bit` and `Iox::set_bio_bit_from_port_and_pin` reverse PB bits; `set_ports_from_bio_bitmask` is direct). Do not map PB control pins to BIO until resolved against RTL and verified on board. Hardware SPI2 MOSI PC1 remains incompatible with current PC2 bidirectional wiring. BUSY waits must be bounded and scheduler-friendly, not tight application spin loops.

No Xous source or firmware has been modified. Before writing the transport, inspect the user's exact local xous-core checkout and uncommitted work, pin ownership, audio/button/joystick conflicts, and local HAL/BIO API changes. Do not reset/clean the checkout or flash firmware.



## Authoritative wiring correction — 2026-12-05
The owner explicitly directed that hardware/WIRING_PLAN.md and the latest display notes govern all display work. Its first section, **Current physical prototype — confirmed 2026-12-04**, supersedes historical HAT/SPIM2 tables. Current display pins: PC0 SCK, PC2 bidirectional SDA/DIN, PC3 CS1, PB2 DC, PB3 RESET, PB4 BUSY, 3V3 and GND; CS2 unconnected, 3.3 V only. PC2 and PC3 are exclusively reserved for display; isolate any joystick/button wires sharing them. Historical joystick matrix and PC1 MOSI code must not be reused. The console PC1/SPIM2 attempt is incompatible with this assembly; MicroPython SoftSPI PC2 is the known-good reference.

Audio uses PC8/BIO24, PC10/BIO26 and PC11/BIO27. The local I2S pin audit claims BIO24/26/27, which is distinct from candidate display BIO16/18/19. Still verify exact resource-manager claims and pinmux in local Xous before use. Keep PB2/PB3/PB4 on IOX pending resolution of inconsistent PB-to-BIO mapping helpers.

For panel behavior, later DISPLAY_HANDOFF.md and EPAPER_HANDOFF.md supersede the earlier QUALIFICATION_2026-12-04.md statement that regional updates should be disabled: bounded FC regional updates with the post-activation 0x24 rewrite subsequently passed. Preserve the PC2 bidirectional read protocol and BUSY rules documented in those handoffs. First Xous port should reproduce the MicroPython SoftSPI baseline using PC2, then separately benchmark BIO acceleration. Do not use hardware SPIM2 PC1 or modify physical wiring.



## Portable GPIO SoftSPI core — 2026-12-05
Added apps/welcome/src/softspi.rs and exported pub mod softspi. This is a no_std transport core over a SoftSpiIo trait, not yet a Xous GPIO implementation. It implements mode-0/MSB-first byte writes, DC command/data selection, CS framing and release after transfer errors, hardware reset pulse, bounded BUSY wait contract and deep-sleep bus idle. Default half-period 5 us matches the known-good 100 kHz baseline. 1 us is only a 500 kHz candidate pending Xous measurement. Reset sequence was checked against the committed MicroPython reference and corrected to RESET high 20 ms, low 2 ms, high 20 ms; idle and BUSY completion include the reference 10 ms settle delay. BUSY waits are delegated to the hardware adapter so it can use IRQ/scheduler-friendly waits rather than spin for seconds. Tests cover mode-0/MSB-first bit ordering, command/data DC, CS cleanup, reset timing, BUSY assertion/release, timeout and configuration. New tests have not yet been run locally.

Important Xous source finding: IoxHal is an IPC client. set_gpio_pin_value and get_gpio_pin_value each send a synchronous HAL message. Do not call these per SPI edge. A 4000-byte frame would cause tens of thousands of IPCs. A GPIO baseline needs a trusted service-side bulk transfer using the in-process IOX CSR object or equivalent. The inspected Xous API has no general GPIO pin ownership manager; we must add/identify authoritative ownership for PC0/PC2/PC3 and PB2/PB3/PB4, rejecting conflicting configuration/writes while display owns them. BIO resource manager can arbitrate BIO cores/FIFOs/pins but does not by itself reserve the IOX control pins. PC2 readback is not implemented yet.

Next: pull BaoBAB main and run cargo test -p baobab-welcome. If green, design the service-side bulk GPIO ownership boundary before adding any Xous code. Do not flash or modify local xous-core yet.


### Clean-main recovery and SoftSPI tests — owner verified 2026-12-05
The owner reset the BaoBAB working tree to GitHub main after discovering the earlier apparent divergence came from being in a different directory/branch. Verified local branch `main`, clean working tree, and identical local/remote HEAD `3ae64d61410c446be94bd1dff142742ada409d9f`. The owner confirms the latest `cargo test -p baobab-welcome` run passed. Exact test count was not provided; do not infer it. This validates the committed portable SoftSPI mock tests in addition to prior display tests, but does not validate a Xous GPIO adapter or physical panel operation.

Next engineering task: design the trusted Xous-side bulk GPIO/IOX service boundary and exclusive pin ownership for PC0/PC2/PC3 and PB2/PB3/PB4. Do not implement bit-banging through per-edge `IoxHal` IPC. Inspect the existing HAL service architecture and local Xous modifications again before touching Xous; the user's local Xous checkout is separate and must remain untouched until an explicit implementation plan is agreed. A bulk service must prevent other HAL clients from reconfiguring/writing owned display pins, restore safe pin state on release/fault, use scheduler-friendly BUSY IRQ/deadline handling, and support PC2 direction turnaround for later readback. First establish whether the existing HAL service can host a narrow privileged display transport or whether a dedicated display service needs a safe IOX capability. No flashing.




## Trusted display service architecture decision — 2026-12-05
Added [TRUSTED_DISPLAY_SERVICE_ARCHITECTURE.md](TRUSTED_DISPLAY_SERVICE_ARCHITECTURE.md). Decision: applications submit validated frames to a trusted display service; a central IOX authority must enforce an exclusive fixed-pin lease for PC0/PC2/PC3/PB2/PB3/PB4 and reject conflicting generic ConfigureIox, SetGpioBank and BIO mux operations. A separate display process alone is not sufficient. IoxHal performs synchronous IPC per GPIO operation, so never bit-bang each edge through IoxHal. Need a bulk/direct backend.

Critical unresolved gate: upstream source inspection does not establish safe IOX CSR sharing/mapping for a separate worker or the correct Xous scheduling primitive. Evaluate HAL-owned bulk transfer vs a dedicated trusted worker only after confirming memory mapping, worker model, process identity and crash notifications. If bulk GPIO cannot meet timing without blocking the HAL service, use BIO for serial waveform after a GPIO protocol baseline. PC2 readback needs a safe input turnaround extension. Do not write Xous code or flash yet; the owner's separate Xous checkout has uncommitted work and must be re-inspected/preserved before implementation.




## HAL display worker implementation proposal — 2026-12-05
Added [HAL_DISPLAY_WORKER_IMPLEMENTATION.md](HAL_DISPLAY_WORKER_IMPLEMENTATION.md), based on the inspected Xous source at bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9. New direction under evaluation: a dedicated display worker thread inside the trusted Bao1x HAL process, using a narrow bulk GPIO path and a central IOX arbiter. The HAL service already maps IOX and uses std::thread::spawn for its dispatcher; Xous message envelopes expose sender.pid(). This can distinguish external processes from trusted internal HAL code, but not distinguish threads within the same process. Do not use client-provided PID/name/token as identity.

IOX is a SharedCsr raw pointer wrapper, not safely shareable by default. Do not pass Iox or raw pointers across process boundaries. If a worker thread reconstructs a local Iox wrapper from the same process mapping, tightly encapsulate and review the unsafe boundary. Serialize all register access. Do not hold the IOX bus lock across the multi-second BUSY wait; release it after each SPI transaction. Keep the worker's endpoint private to the HAL process. The main dispatcher must reject external IOX configure/bank writes/BIO mux operations intersecting the fixed display lease. Need to decide how to defer IOX requests without stalling unrelated HAL messages, and verify Mutex/runtime semantics and IRQ handling in the local checkout.

No Xous source modifications made. Next: re-inspect the exact local modified HAL main.rs and enumerate every IOX access path, then implement and host-test a pin-lease/arbiter state model before touching the HAL service. No firmware flashing.




## GPIO lease policy model — 2026-12-05
Added `apps/welcome/src/pin_lease.rs`, exported as `pub mod pin_lease`. This is a pure no_std policy model, not yet wired into Xous. It models an internal lease acquired/released only by the trusted HAL process PID and checks generic IOX operations against the fixed display pin set. It checks ConfigureIox and IRQ pin operations individually, SetGpioBank by mask intersection, blocks whole-bank PB/PC reads because current GetGpioBank returns unmasked full-bank data, and checks BIO mapping requests. Due the inspected PB mapping inconsistency, BIO PB mappings are conservatively blocked while the display lease is active; PC display bits 16/18/19 are blocked precisely. Audio BIO24/26/27 remains allowed in the model.

Ten unit tests cover trust/PID gating, double acquisition, wrong-owner release, unleased access, display-pin configure/IRQ denial, unrelated pins, bank masks, whole-bank reads, BIO masks/pins and release. These tests have not yet been run locally. Important integration caveat: the HAL dispatcher must derive sender PID from the kernel MessageEnvelope; never accept a PID from client payload. The model is not security enforcement until every relevant HAL operation path calls it.

Commits: c100d68 (HAL worker architecture), 076712e (handoff link), 2299b53 (lease model), f2b5f71 (module export). Next: pull BaoBAB main and run `cargo test -p baobab-welcome`. Then inspect the user's local modified Xous `main.rs` and enumerate every direct IOX/BIO path before implementing enforcement. Do not flash.




### GPIO lease policy verification — owner verified 2026-12-05
Owner ran `cargo test -p baobab-welcome` after pulling commit c6f60fb. Result: **55 passed, 0 failed, 0 ignored**; doc-tests 0. This includes the 10 new `pin_lease` policy tests and all display, controller, orchestration and SoftSPI tests. Two compiler warnings were reported: an unused `Color` import in display_service.rs and an unnecessary `mut` in a display.rs test. Both have been corrected in commits 98ef54f and a8ec34c. Re-run tests after pulling those warning-only fixes.

Next: inspect local modified Xous `services/bao1x-hal-service/src/main.rs` in detail, especially all `iox` calls and generic HAL opcode arms (ConfigureIox, SetGpioBank, GetGpioBank, ConfigureBio, IRQ setup). The existing untracked epaper/buttons/haptic/audio work is backed up as `~/Documents/Code/xous-backups/pre-display-integration-untracked.tar.gz`, and tracked diffs are in `pre-display-integration.patch`. The verified firmware backup is `~/Documents/Code/firmware-backups/xous-epaper-v5` with all three SHA256 checks passing. Current Xous branch is `feature/baobab-display-service` at bcfdca4 with working changes preserved. No Xous code has yet been changed for display lease enforcement; do not assume the pure policy model enforces hardware access.



## Local HAL dispatcher review — 2026-12-05
Owner supplied excerpts from the modified local HAL main.rs. Confirmed exact guards needed: ConfigureIox before all configuration calls; ConfigureIoxIrq before slot allocation/INTCR write; UpdateIoxIrq must also reject updates for a stored PB4 registration and must not rely on the client-supplied `server` string as authentication; SetGpioBank guard before the hardware write using mask intersection; GetGpioBank guard before whole-bank read; ConfigureBio guard in both port/pin and bitmask modes. The local trace helper directly reads GPIOOUT/IN/OE/PU/AFSEL/BIO registers and bypasses generic read guards if enabled; it is currently disabled. Its trace masks mention PC1 (old wiring), not current PC2 SDA. The user does not have ripgrep installed; use grep/sed, do not ask to install rg.

No Xous source has been changed. Next implement the pure lease policy in the local HAL service and insert guards before hardware operations, preserving all existing uncommitted e-paper/audio/button/haptic code. Re-inspect local `main.rs` and API definitions before patching. Do not use client-provided IRQ server names as identity.



## Display worker lifecycle decision — 2026-12-05
Owner asked whether workers should be started/stopped with each application. Decision: **long-lived trusted system worker started at Xous boot**. Applications connect to the existing display service and submit validated frames; they never create workers, claim physical pins/BIO resources, configure IOX or stop the worker. App launch/close only acquires/releases a logical client/display session. The physical six-pin lease remains held for the service lifetime. When idle, the service may sleep the panel while retaining worker and pin ownership; next request reinitialises and performs full refresh. Client crash must not terminate worker or release pins; reclaim the logical session only through a verified Xous process-lifecycle mechanism. Physical lease release is reserved for controlled service shutdown/restart or explicit fault recovery after safe-state cleanup and state invalidation. If BIO is selected later, its core/FIFO/pin resources are held for the worker lifetime, not per app.




## Landscape and silicon coverage correction — 2026-12-05
Owner correctly reiterated that the physical e-paper UI is horizontal/landscape. Authoritative WELCOME_MVP and EPAPER_RUST_API define logical 250×122 device coordinates and native 122×250 controller RAM; the 90-degree mapping is a storage transform, not portrait UI. Companion is portrait. Keep all device layouts, mockups and renderer coordinates landscape. Test orientation physically through the Xous renderer.

The silicon self-test plan's TRNG and cryptographic requirements are mandatory parts of the intended report, not optional embellishments. The report inventory has now been expanded to 48 IDs, with distinct bounded TRNG output and health/status, SHA-256/hash, HMAC-SHA256, AES, Ed25519/public-key, modular arithmetic, SCE DMA, BIO, uDMA and peripheral test identifiers. IDs only represent inventory; they do not implement the device tests. Next, audit exact Xous APIs, SCE support and crypto algorithms for this silicon stepping. Implement bounded public known-answer tests only, using disposable test material. Report UNAVAILABLE when an API/driver is absent. Statistical TRNG tests are anomaly detection, never entropy certification. Never expose entropy internals, production key slots or wallet secrets.

Owner's 2026-12-05 test run after pulling dfa57c0 found 65 passed / 1 failed: `diagnostics::tests::full_report_rejects_more_records` expected 40 but the enum contained 41 IDs. The inventory subsequently grew to 48 IDs and the test was corrected to assert that all 48 fit the fixed report capacity (`remaining_capacity()==0`). This correction has been committed; owner must pull and rerun the suite. Do not claim the corrected test passes until confirmed.




### Diagnostic report capacity test correction — 2026-12-05
Owner reran the suite after the duplicate AES variant fix: 65 passed, 1 failed. The remaining failure was a stale expectation: the report capacity is 48 slots, while the actual inventory has 47 distinct test IDs. There is intentionally one spare slot; no 48th fake test should be added. Corrected `complete_inventory_fits_fixed_report_capacity` to assert 47 inventory entries, uniqueness of numeric IDs, report length equal to the inventory length, and exactly one remaining slot. Commit: `ed7e2a9`. This is a source correction only; owner must pull and rerun before the suite can be called green.




### Diagnostic inventory regression verified — owner confirmed 2026-12-05
Owner reports `cargo test -p baobab-welcome` now passes after commit `ed7e2a9`, which corrected the inventory-capacity test to assert 47 distinct IDs in a 48-slot report. This closes the prior 65-pass/1-fail checkpoint. Exact final test count was not included in the confirmation; do not infer or restate 66 unless the test output is available. Host tests validate portable report/state/framebuffer/controller/lease/SoftSPI logic only; they do not implement or validate Xous hardware tests.

Next engineering task: inspect the exact local Xous checkout at `~/Documents/Code/xous-core` (branch `feature/baobab-display-service`, dirty changes preserved) for the supported TRNG API and crypto/SCE operation APIs. Map each exposed hardware operation to a public known-answer vector, and distinguish hardware engine from software fallback. Implement only safe bounded KATs and TRNG availability/status/output handling; unavailable drivers return UNAVAILABLE. No entropy-quality certification, raw entropy export, production keys, key-slot reads, destructive RRAM/fuse operations or firmware flashing. Preserve all local Xous modifications.




## Dabao TRNG and crypto API audit — 2026-12-05
Added [TRNG_CRYPTO_API_AUDIT.md](TRNG_CRYPTO_API_AUDIT.md), based on the owner's grep output and exact Xous source at bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9. Findings: the kernel owns the sole physical ring-oscillator TRNG. Normal get_u32 mixes raw source samples into a ChaCha8 state; RawTrng syscall returns raw unwhitened samples. Dabao HAL TRNG service seeds/reseeds its own ChaCha8 from kernel-generated server IDs. The shared health/error IPC opcodes are unimplemented in the Dabao service. Low-level TRNG driver has a health error-count status mask, but setup_raw_generation visibly enables parity filter rather than HEALTHTEST_EN; get_raw uses unbounded BUFREADY busy loops. Boot1/hardening repeated-sample checks are limited startup anomaly checks, not formal entropy qualification.

Crypto findings: sha2-bao1x is a real SCE ComboHash SHA-256/SHA-512 backend but directly maps shared SCE memory and explicitly documents single-threaded machine-mode-only safety. Do not call it from Welcome or concurrent Xous clients. ComboHash enum has HMAC phase selectors but no complete Xous HMAC service found; Vault HMAC and SHA256 use software sha2. services/aes has RISC-V Zkn AES instruction backend behind bao1x feature, distinct from SCE; Vault's aes dependency does not explicitly enable that feature, so inspect final Cargo feature unification before claiming hardware use. Ed25519 uses pure-Rust curve arithmetic with hardware SHA-512 in the boot/security implementation; P-256 uses RustCrypto software; no safe PKE/modular arithmetic or SCE DMA service API found in this audit. Do not infer operation support from SCE RAM trim or selector constants.

Next: add a bounded TRNG service availability/output test using the existing FillTrng API (label it conditioned CSPRNG output), and mark Dabao health status UNAVAILABLE until implemented. Design a single trusted SCE owner/arbiter before any hardware SHA KAT; verify the actual AES Zkn feature graph before an AES hardware KAT. Keep software and hardware KAT outcomes separate. No raw entropy export, production keys, direct MMIO from Welcome, or firmware flashing.




## Crypto KAT/backend test audit — 2026-12-05
Inspected AES, SHA-2, HMAC and Ed25519 source tests at Xous revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9. Vault AES-256 NIST encrypt/decrypt tests exist in `apps/vault/libraries/crypto/src/aes256.rs`, but owner's Cargo feature tree showed `aes` default only, not `aes/bao1x`; thus Vault uses software AES in the inspected build. The Zkn instruction backend in `services/aes/src/zkn.rs` has no obvious local KAT test module. Vault SHA-256 KAT tests in `sha256.rs` use generic `sha2`, not `sha2-bao1x`. Vault HMAC KATs likewise instantiate the software SHA. `sha2-bao1x` explicitly prohibits concurrent/virtual-memory environments and comments its fixed segment memory access is safe only in single-threaded machine mode. Ed25519 crate has extensive reference/RFC vector tests, but uses pure-Rust curve operations plus sha2-bao1x; it is not a dedicated PKE engine or normal runtime Xous diagnostic API. No direct KAT should be copied into Welcome. Audit details in `TRNG_CRYPTO_API_AUDIT.md`, commit 6702e02. Next design one trusted serialized SCE owner and a separately verified Zkn AES backend test; report software and hardware outcomes separately.




## Trusted SCE diagnostic architecture gate — 2026-12-05
Added [TRUSTED_SCE_DIAGNOSTIC_ARCHITECTURE.md](TRUSTED_SCE_DIAGNOSTIC_ARCHITECTURE.md), commit e668465. Existing sha2-bao1x explicitly forbids concurrency/virtual-memory use and documents fixed SCE output-memory access as single-threaded machine-mode only. The existing HAL service maps IOX/OSTIMER/IRQ, not ComboHash or SCE segment memory. Do not call sha2-bao1x directly from Welcome or assume a mutex makes it safe. Options to investigate: narrow kernel-owned KAT syscall (strict ownership but kernel complexity), a properly authorized single-owner service only if Xous mapping/privilege semantics can support a safe port, or boot-time machine-mode KAT result published to Xous. Next audit exact syscall dispatch, Boot1 sigcheck call order, SCE mapping/interrupt and completion semantics; no implementation until this is proven. This is a design proposal, not a completed service or hardware test.





## Passive system information versus on-demand tests — owner decision 2026-12-05
Owner confirms system information should simply be displayed on its own screen; no test invocation is needed to show it. Updated WELCOME_MVP to distinguish a read-only System information screen from the separate Diagnostics / Run tests screen. Static metadata can include board/device identity, silicon stepping only if exposed, Xous/kernel and Boot1 versions, firmware/build ID, Welcome version, memory totals/availability where supported, and build/signature provenance with clear trust limits. Unknown fields show Unknown/Unavailable; do not infer. Viewing system information must not mark any test PASS. TRNG, crypto/SCE, CPU/SRAM and peripheral diagnostics remain explicit user-triggered actions, executed by the correct trusted service/adapter. Landscape device layout remains 250×122; companion remains portrait.





## System Information model implementation — 2026-12-05
Added `apps/welcome/src/system_info.rs` (commit 0b713cf) and exported it in `lib.rs` (commit d87056f). The module is a passive, no-hardware snapshot with Known/Unknown/Unavailable states, provenance tags, memory-source labels, and three page groups (Device, Software, Memory/Provenance). Six host tests cover no guessed defaults, provenance distinction, unavailable vs unknown, page navigation and memory-source discipline. It is not yet a renderer or live Xous metadata adapter.

Source audit: Xous ticktimer `get_version()` exposes the build-generated Xous SEMVER and timestamp. The Vault `IncreaseHeap(0, R)` pattern reports the current process heap range, not total/free system RAM, so do not show it as global memory availability. Boot1 version is generated into Boot1 source but no normal runtime Welcome API was found. Board revision, silicon stepping, firmware hash/signature status must remain Unknown/Unavailable until a real source is established. Next: wire the Xous ticktimer version into a future metadata adapter, then audit supported device/board identity and memory information APIs. Do not hardcode unverified fields.




## System Information model tests confirmed — 2026-12-05
Owner confirms all tests passed after `system_info.rs` landed. This is host verification of the portable model only. Next implementation: landscape 250×122 view/layout over existing framebuffer; inspect existing Xous graphics/font facilities and avoid inventing a font engine. Preserve Patrick Hand for friendly UI, monospace for exact values. Connect Xous Ticktimer `get_version()` through an adapter; leave unsupported board/silicon revision, Boot1 version, total/free RAM and signature provenance as Unknown/Unavailable. No physical display acceptance yet.




## System Information renderer implementation — 2026-12-05
Added `apps/welcome/src/system_info_view.rs` and exported it. Renderer uses 250×122 landscape framebuffer, five compact rows per page, header/footer, 3-page label, clipped text and a `GlyphSource` injection boundary. It performs no hardware access. Added borrowed metadata lifetimes and setters for Ticktimer's dynamically returned Xous version string / Welcome build version. Existing Xous font library `blitstr2` has regular/small/bold/mono/tall styles; no Patrick Hand asset was found in its font modules, so custom Patrick Hand generation/integration remains separate. Existing FrameTracker can compare rendered page frames and derive partial regions. Source commits: renderer `1c1811d`, export `8ceb882`, borrowed metadata `6193309`, provenance `073104e`, lifetime fix `ab06f3b`, Xous version setters `db1dd6d`, layout fit `b57f804`, memory/test lifetime `1c8c817`. Next: update README/status, owner pulls and runs host suite; then build Xous-side GlyphSource adapter with blitstr2 and connect Ticktimer version. No physical display acceptance yet.




### System Information renderer implementation checkpoint — 2026-12-05
The host-testable landscape renderer is now in `apps/welcome/src/system_info_view.rs` (commit 1c1811d, exported in `lib.rs` commit 8ceb882). It draws 3 pages into the 250×122 logical framebuffer with five rows, bounded glyph dimensions/cursor arithmetic, clipping, explicit Unknown/Unavailable states and build provenance. It uses a `GlyphSource` interface; Xous should adapt `blitstr2`, not add a parallel font engine. `blitstr2` has regular/small/bold/mono/tall glyphs; Patrick Hand is not present and needs a future generated font asset. The model now borrows dynamic Ticktimer version strings through `set_xous_version()` and `set_welcome_version()` (commit db1dd6d). Footer/rows were tightened to fit 122px (b57f804). README and implementation status were corrected to 47 distinct diagnostic IDs. Added 8 tests since the owner's last 72-test confirmation (7 view tests and 1 dynamic-version test), so expected suite count is 80; this has not yet been run by the owner. Remaining: implement Xous blitstr2 adapter, populate Ticktimer version while keeping backing String alive, connect navigation input, and physically verify orientation/text/partial refresh. This is still a library renderer, not a registered Xous application.




## System Information renderer compile error — 2026-12-05
Owner attempted host compilation and found lifetime errors in `system_info.rs`: `SystemInfoSnapshot<'a>` setters accepted borrowed `&'a str`, but `xous_version` and `welcome_version` fields were still declared `InfoField<&'static str>`. Corrected those two fields to `InfoField<&'a str>` (commit c938095). This is the minimal fix; owner must rerun `cargo test -p baobab-welcome` before considering the renderer build green.

Owner proposes pausing feature development after compilation and testing on physical hardware. Agree with that sequencing, with an important current limitation: the repository README still explicitly says Welcome is not yet a runnable Xous application. The new renderer is a host-testable framebuffer module, not yet connected to a Xous entry point, real blitstr2 adapter, display worker or input event loop. Therefore first verify the host suite, then determine the smallest Xous application integration needed for a real panel test. Do not flash this module as though it were a runnable app. Keep firmware backup and existing Xous experimental branch/worktree intact.




## System Information renderer host tests confirmed — 2026-12-05
Owner confirms `cargo test -p baobab-welcome` passes after the runtime-version lifetime correction (commit c938095). This verifies the portable System Information model and landscape framebuffer renderer tests only. It does not establish a runnable Xous app or physical display operation. Feature development is paused. Next: inspect the current Xous experimental checkout without disturbing its dirty worktree, identify the smallest supported Xous application entry point/build registration, connect the existing display worker and a `blitstr2` GlyphSource adapter, then build a test image. Only after a successful target image build and recovery backup verification should we flash and test the physical 250×122 panel, navigation and partial redraws.




## Source-of-truth decision — owner instruction 2026-12-05
Owner explicitly directs that GitHub is the source of truth and the local console experiments should be ignored. Welcome must be built from committed BaoBAB source and an exact pinned upstream Xous revision, not from uncommitted local `dabao-console`/HAL changes. Added [SOURCE_OF_TRUTH_AND_CLEAN_BUILD.md](SOURCE_OF_TRUTH_AND_CLEAN_BUILD.md), commit 04b583e. It prescribes clean side-by-side clones and explicitly prohibits destructive `git reset --hard`, `git clean -fdx`, deleting the old checkout, or rewriting its history. The current Welcome crate is still only a host-testable library, not a Xous executable; next engineering work is to convert it into a pinned out-of-tree Xous app with entry point, actual HAL-backed e-paper transport, font adapter, button event loop, and package it as apps.uf2. Do not flash the current library. First clean-checkout build candidate must carry BaoBAB SHA, Xous SHA, ELF and UF2 hashes.




## First standalone Xous Welcome executable candidate — 2026-12-05
Owner directs GitHub as the sole source of truth and to ignore local console experiments. Added an out-of-tree app package `apps/welcome-device` pinned to Xous `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`. It reuses the portable framebuffer, `DisplayService`, `SoftSpiTransport`, System Information model and renderer. New BIO-backed bulk transport claims any available BIO core, FIFO1/FIFO2 and BIO pins 16/18/19; it uses BIO16=PC0/SCK, BIO18=PC2/DIN, BIO19=PC3/CS1 and IoxHal for PB2/DC, PB3/RESET, PB4/BUSY. A BIO kernel streams MSB-first mode-0 at 100kHz (200kHz quantum with two quanta per bit). blitstr2 small/mono glyphs adapt to fixed-size `GlyphBitmap`; app renders the Device page and requests one full F7 refresh. It stays resident and does not run diagnostics.

Files: `apps/welcome-device/Cargo.toml`, `.cargo/config.toml`, `src/main.rs`, `src/bio_spi.rs`, `build-clean.sh`, `README.md`; GitHub Actions workflow `.github/workflows/welcome-device.yml`. Portable `GlyphBitmap` changed to fixed `[u16;16]` rows and `SoftSpiIo` gained an overridable bulk `transfer_bytes` hook so BIO can stream bytes without per-edge IPC. Root workspace excludes target-only package so host test suite remains isolated.

**Critical status: source candidate only, NOT compiled.** No Xous target compiler or local filesystem is available in this chat. The BIO assembly, crate graph, and target binary need first build validation. PB2/PB3/PB4 are not protected by a general IOX lease in the pinned Xous revision; only BIO PC pins are resource-managed. This app is acceptable only as a single-app hardware bring-up candidate, not a multi-app production display service. It has no button navigation, no PC2 readback, no partial-refresh UI path yet, and no Patrick Hand asset. Build using `bash apps/welcome-device/build-clean.sh` from a clean BaoBAB clone with sibling clean Xous checkout. Verify generated ELF marker and apps.uf2 hashes. Do not flash until build succeeds and the exact running kernel/service ABI is confirmed.




### First CI target-build feedback — 2026-12-05
GitHub Actions run 8 (`47507041097`) passed the portable host tests but failed while compiling the pinned Xous `blitstr2` dependency. The cause was target feature selection: on `target_os=xous`, font bitmap data is gated behind `blitstr2/bao1x`, and the font style macros also reference emoji wrapper functions gated behind `blitstr2/emoji`. Added both features to the pinned `blitstr2` dependency in commit `a30dd40`. A separate local Xous build check had previously shown that `bao1x-hal` needs its `security` feature enabled for the pinned Dabao configuration; added `security` to the target app's HAL features in commit `b866436`. GitHub Actions run 10 is now rebuilding from the clean source. Its target compile result is pending; do not treat the app as compiled until the run completes.




## Clean full firmware candidate requirement — 2026-12-05
Important correction to flashing plan: the device's currently running Xous image reported the pinned source revision, but it was built from a local Xous worktree containing uncommitted changes. We cannot treat that binary as a reproducible build of the GitHub source. Updated `apps/welcome-device/build-clean.sh` to build the matching clean Dabao loader and Xous kernel via `cargo xtask dabao --no-timestamp`, then build/package the standalone Welcome app, collect all three UF2 images and hash them. The loader is compared against the known-good backup; if identical, do not reflash it. First release candidate should flash the clean Xous image and Welcome app image only after target build succeeds and the exact Boot1 partition update procedure is verified. This is safer and genuinely matches GitHub source of truth. Script and workflow updated in commits 5f6903e and 5c5db38; candidate directory added to .gitignore in ce15a68.


## Recovery-console packaging correction and debug boot logging — 2026-12-05
Owner correctly pointed out that removing the console made the first physical Welcome failure impossible to diagnose. The prior standalone xous-app-uf2 output explicitly contained only one process, baobab-welcome-device, and replaced the previous detached-app image, removing dabao-console. This was a deployment mistake.

Inspected pinned upstream Xous source:
- xtask/src/main.rs Some("dabao") arm sets board-dabao, detached-app features and calls builder.add_apps for positional cratespecs.
- xtask/src/builder.rs says Dabao apps are built separately, calls create_detached_image, and passes all detached ELF paths to xous-create-detached-app.
- The builder's cratespec parser supports a named prebuilt binary in name:path form.
- apps-dabao/dabao-console is the upstream USB serial REPL application. Its main initializes log service, starts shell and USB serial input injection.
- apps/hello shows normal Xous app entry point/logging style; apps/app-loader shows another resident Xous app using a server/message loop.

Corrected build policy: do not use standalone xous-app-uf2 for the final Dabao development image. Compile the Welcome ELF with debug-boot, then invoke pinned cargo xtask dabao dabao-console baobab-welcome-device:<absolute-ELF-path> --no-timestamp. This produces a single signed detached-app image containing both processes. The build script verifies both process-name markers in candidate/apps.uf2. Console is mandatory in every development image and must not be replaced by Welcome.

Added debug-boot feature. It raises the Xous log level to Debug and records ordered [WELCOME-BOOT], [WELCOME-BOOT BIO] and [WELCOME-BOOT FAIL] checkpoints. BIO/IOX claim, setup, core initialization, mapping, FIFO acquisition, display initialization and initial present are logged. On transport initialization failure, Welcome logs the error and stays resident instead of panicking/restarting, leaving the independent console available.

Relevant commits: debug feature 45fbe46; Welcome boot checkpoints 1811b85; BIO diagnostics 85a9972 and syntax correction dc1ecdd; combined detached-app build 9656ed4; ignore generated metadata a083298; CI updated 73dd39e.

**Not yet validated:** the combined Xous target build and app image need to be run locally/CI. Do not flash until candidate/apps.uf2 contains both app markers, all checksums pass, and target build succeeds. This fixes the console-removal packaging error; it does not yet prove the BIO SPI waveform or panel refresh.

### Packaging implementation refinement — 2026-12-05
Inspection of pinned xtask/src/builder.rs found that while CrateSpec parses named BinaryFile entries, the Dabao branch passes only ELF paths returned by builder(&self.apps, ...) into create_detached_image. BinaryFile entries are omitted from that returned list and are not appended before create_detached_image. Therefore simply passing a name:path positional cratespec to cargo xtask dabao would still omit Welcome. Corrected build-clean.sh to build the upstream console and matching firmware via cargo xtask dabao dabao-console, then invoke the same upstream xous-create-detached-app tool with two repeated --inif arguments (dabao-console ELF and Welcome ELF), followed by the same xous-sign-image app-signing step. Pinned constants are APP_RRAM_START - KERNEL_START = 0x260000, SIGBLOCK_LEN = 768, MIN_XOUS_VERSION = v0.9.8-791. The script verifies both app names in the resulting apps.uf2. This avoids modifying xous-core and avoids the single-app xous-app-uf2 path. Target build still pending.


### Combined console + Welcome candidate CI validation — 2026-12-05
GitHub Actions run 29 (`47511665764`) completed successfully for host tests and the Xous device build. The job built the pinned Dabao loader/kernel, compiled the Welcome ELF with `debug-boot`, built the upstream `dabao-console` ELF, used `xous-create-detached-app` with both ELF inputs, signed the combined detached image with `xous-sign-image`, verified both `dabao-console` and `baobab-welcome-device` markers in `apps.uf2`, verified all four SHA-256 entries, and uploaded artifact `baobab-welcome-device-ef0bd9df0de6bd0b4c7e267e048a20bec033fbe3` (artifact ID 15928534760). This validates the combined image build/packaging path, not physical boot or e-paper operation. A subsequent CI run 32 was triggered by README corrections and was still running at handoff.


## MicroPython screen specification reconciliation and next development console — 2026-12-05

Reviewed the exact MicroPython reference sources: `epaper_v4.py`, `qualification_advanced_20261204.py`, `qualification_20261204_extended.py`, and `KNOWN_GOOD_SOFTSPI_2026-11-28.md`. Found a critical framebuffer mismatch: MicroPython uses `framebuf.MONO_HLSB` (pixel x=0 is bit0/LSB), while the first Rust framebuffer used MSB-first pixel packing. This is distinct from the SPI wire order, which remains MSB-first. Corrected framebuffer masks, padding and rotation tests in commits `b8bed16` and `eec07fb`. The logical landscape map `(x,y)->(y,249-x)` matches the MicroPython `lrect()` 90-degree transform.

Added explicit display policy to match tests/manual: 180s between successfully completed normal F7 full refreshes; FC partial sequence now waits idle before region writes and before activation, then does the required post-activation 0x24 rewrite; force F7 after five consecutive FC/fast updates; explicit 0x83 power-off then 0x10/01 sleep path remains available. Added test coverage for cooldown ordering and the five-partial refresh budget. `debug-boot` now logs controller reset/init, RAM plane writes, activation, BUSY and FIFO phases.

Added an explicit landscape smoke pattern (BaoBaB V1.5 / Hello World, rectangle, diagonal) and console-driven full-frame tests `epaper selftest white|black|graphics`. Each test uses F7 and therefore obeys the 180s normal-refresh interval. These are visual tests only.

Added a Welcome control IPC endpoint. The retained console can query controller state, PB4 BUSY and BIO TX/RX FIFO levels (`epaper status/diag`), explicitly retry the Welcome page (`epaper retry` / `app start welcome`), and invoke the three visual full-frame patterns. Console does not access display pins directly.

Added source-controlled console overlay at `patches/xous-console-overlay/`: `app list/status/start`, `epaper status/diag/retry/selftest`, `buttons read/watch/raw` (30s bounded), and `haptic probe/audit/stop/pulse` (pulse bounded to 0..127 amplitude and 1..200ms). Console startup logs use `[BAOBAB_CONSOLE_BOOT]`. `build-clean.sh` applies this overlay only to the exact pinned Xous revision and verifies that the worktree contains only the expected overlay files. The image still includes `dabao-console` and `baobab-welcome-device` and now verifies the actual `PNam` inventory output before signing.

App launch model: `app start welcome` activates an already resident process through IPC. It does not spawn a new process. The upstream `app-loader` fetches arbitrary ELF binaries over HTTP and uses a spawn stub; do not use it for security apps. A trusted on-demand launcher requires signed, allowlisted package verification.

Not yet implemented from advanced MicroPython tests: PC2 input turnaround, 0x27 register read with dummy byte, 0x41 plane selector, 0x24/0x26 RAM readback, 8-pattern exhaustive RAM test, verified RAM wipe and secure-clean. Do not claim secure erasure or RAM-integrity qualification. Physical BIO SPI waveform, BUSY readings and visual screen tests still require hardware validation.

## Follow-up source audit — 2026-12-05

A focused audit of the pinned MicroPython baseline and the source-controlled Xous console overlay found two startup discrepancies:

1. The upstream console's USB input path logged each keypress at Debug level. The BaoBAB development overlay enables Debug logging, so this could flood the same USB log stream used for REPL input and boot diagnostics. The overlay now changes only that per-keypress record to Trace, adds `src/shell.rs` to its exact modified-file allowlist, and verifies the Trace-level source marker. The existing Debug boot checkpoints and USB mirror remain enabled.
2. The portable Rust SoftSPI reset setup previously drove DC and DIN high. The archived known-good V1.5 MicroPython setup explicitly initializes MOSI/DIN low, SCK low, CS high, DC low, RESET high. The Rust reset sequence and BIO adapter's initial PB2/DC level now match that source. A host mock assertion checks the DC/DIN initial levels.

These are source corrections only. No physical panel result is claimed. The next clean GitHub Actions run is the compile/test gate. The current display transport remains an MVP candidate rather than the final trusted display service: BIO resource claims cover PC0/PC2/PC3, but PB2/PB3/PB4 still lack central HAL pin leasing; PC2 readback is absent; and the screen has not yet been physically requalified through this Rust BIO transport. Preserve the USB console in the image and do not flash until CI, image inventory, checksums, and the hardware recovery plan are reviewed.
