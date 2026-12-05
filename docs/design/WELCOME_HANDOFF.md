# Welcome development handoff — 2026-12-04

## Resume point
Pause Welcome UI development until the physical e-paper display is qualified. The owner will test the screen separately and return with bench results. Do not assume partial refresh works.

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
