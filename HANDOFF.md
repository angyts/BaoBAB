# Next engineering session

Repository layout cleanup merged at owner request before local build/UAT. Do not flash until verified. Standalone hardware experiments (73 files, matching Git blob hashes and modes) and MicroPython CI moved to https://github.com/angyts/baobab-hardware-tests. Original history remains in BaoBaB.

## First: verify layout
- Audit all old paths in source, scripts, CI and Markdown: apps/, drivers/, patches/, component-tests/, hardware/, agents.py, MISTAKES_MADE.md, moved companion docs and implementation status. Historical records may retain original paths if clearly labelled. Fix destination repository links too.
- Run cargo test -p baobab-welcome from root, companion protocol tests, and pinned target build via bash firmware/apps/welcome-device/build-clean.sh. Check CI and artifact hashes; no flash until build gate. Preserve known-good loader and kernel.

## Next: consolidate drivers and extract services
Read AGENTS.md and docs/architecture/SYSTEM_SERVICES.md. Group canonical drivers under firmware/drivers/display (controller, framebuffer, GPIO/BIO SPI), buttons (matrix), haptic (DRV2605L), motion (MPU6050), audio, BIO diagnostics. Inventory portable modules in firmware/apps/welcome/src and device modules in welcome-device/src, plus console overlay haptic/button/display code. Move shared hardware logic into canonical modules; keep UI and application workflow separate. Preserve host-testable pure logic, algorithms, pin assignments, timing, GPIO boot default and explicit BIO lab mode. Do not create duplicate owners.

Create resident baobab-system executable under firmware/services/system, with shared versioned IPC API under firmware/api. Extract display/input ownership first, then haptic/motion/audio. Console and Welcome become peer clients; remove direct hardware access only after equivalent IPC paths work. Coordinate readiness, authorization, foreground ownership, bounded requests, cleanup and memory budget. Package independent processes into apps.uf2; verify process inventory and physical UAT. Separate baobab-crypto process for keys and signing; enforce transaction-bound physical approval before Ethereum Sepolia signing. No real keys or funds.

## Known limitations
No local PC build or physical UAT performed for this layout migration. Documentation links and dependency audit may remain incomplete. Native audio and BIO readback are not qualified. Service extraction is not implemented. Do not treat this merge as a release candidate.

## Status checkpoint — 2026-12-07

Completed: repository layout, canonical display/controller/framebuffer/SPI, button, haptic, motion and BIO adapter relocation; portable baobab-system-core crate; versioned discovery API; independent baobab-system executable; three-process packaging (console, Welcome, system). Owner reported successful build and committed lockfiles. Terminal output and physical UAT were not independently verified.

Not completed: runtime ownership transfer. System executable only handles discovery and advertises zero capabilities. Welcome still owns display and input and directly imports hardware adapters; console still has legacy diagnostic paths. No input IPC migration was committed. Do not mistake library extraction or packaging for runtime isolation.

### Resume implementation
1. Move existing input_worker.rs implementation to system-device; preserve scanner, debounce, queue, raw diagnostic guard and cancellation semantics. Replace Welcome worker with IPC client; use shared API definitions and verify pinned Xous sender identity and readiness. Ensure diagnostic mode is released on failure/disconnect. No second scanner.
2. Move display owner and existing controller operations into system-device; preserve framebuffer packing, GPIO boot default, BIO explicit handoff, refresh cooldown, diagnostics and cleanup. Replace direct calls with equivalent IPC; keep application rendering/workflow in Welcome.
3. Move haptic, motion and other existing peripheral operations; route console diagnostics through service rather than direct hardware access. Remove application private driver dependencies after equivalent paths work.
4. Verify old paths, build and CI, process inventory, hashes and physical UAT. Delete this handoff only when migration requirements are satisfied. Work directly on main as owner requested. No new features or signer implementation during this refactor; separate crypto architecture remains subsequent work.

### Roadblock / limitations
No demonstrated compiler failure blocked the migration. The assistant stopped before implementing the coordinated IPC changes, citing uncertainty about pinned Xous sender identity and lack of local target compilation. Sender authorization API still needs source verification; no evidence of a platform limitation preventing the refactor. The owner has a working target build environment. Do not repeat planning or request architecture approval; implement existing behavior migration and use build feedback. Build command already runs host tests: bash firmware/apps/welcome-device/build-clean.sh.

## Atomic implementation checklist (resume here)

Each numbered item is deliberately small. Commit coherent changes on main; do not activate a second hardware owner. Keep preparatory changes inert until the corresponding client/server cutover. No new features, signer, wiring or waveform changes.

### Input
- [ ] Reserve input IPC opcode constants 0x100–0x105 and CAP_INPUT bit 0 in firmware/api/system/src/lib.rs; leave advertised CAPABILITIES zero until implemented.
- [ ] Define and test scalar reply encoding for no event, press, release, cancellation and overflow; reject malformed masks and versions.
- [ ] Inspect pinned Xous revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9 for blocking scalar calls, sender PID and name-service readiness.
- [ ] Add system-device dependencies using exact Welcome pins: bao1x-api, bao1x-hal if required, ticktimer, system-core.
- [x] Expose portable Button enum, masks and ambiguity predicate without importing physical scanner into clients (module export and comment fix committed; local matrix-driver integration still requires owner build verification).
- [ ] Move input_worker.rs from welcome-device/src to system-device/src; change input_events import to system-core; retain 1ms settling, 20ms debounce, 10ms poll, queue size 32, 100ms stale limit.
- [ ] Add canonical matrix module to system-device; instantiate worker only at coordinated cutover.
- [ ] Implement scan_raw, next, reset, raw begin/end and diagnostic_completed IPC handlers.
- [ ] Bind raw diagnostic session to verified sender identity; bounded lease and cleanup on failed reply/abandonment; require neutral after reset.
- [ ] Implement Welcome client with same public methods and RAII guard; invalid scan 0x200, cancellation on failed event, zero on failed diagnostic completion.
- [ ] Switch Welcome to client and remove physical matrix import; ensure readiness before polling.
- [ ] Audit console matrix commands and route through system or existing Welcome workflow without a second scanner.
- [ ] Advertise CAP_INPUT only after handler and worker readiness; build and verify nine-button diagnostics, ambiguity, overflow, stale samples and cancellation.

### Display
- [ ] Read EPAPER_HANDOFF.md, EPAPER_RUST_API.md, BIO_Epaper_SPI.md and relevant UAT evidence.
- [ ] Inventory all display constructors, state, calls and diagnostics in Welcome main.rs/test_runner.rs and console overlay.
- [ ] Verify pinned Xous memory-message API, length/alignment and ownership rules.
- [ ] Define bounded frame IPC for canonical 4000-byte plane; retain 122x250 native, 16-byte stride, MSB-first white padding.
- [ ] Move physical display owner, GPIO/BIO adapters and existing display service/schedule state into system-device; retain canonical driver files.
- [ ] Implement normal present, interactive update, status, sleep and backend selection IPC.
- [ ] Implement existing RAM readback, animation, ghosting and secure-clean diagnostic operations; preserve failure and cleanup results.
- [ ] Replace Welcome physical calls with IPC; retain font, menu and framebuffer composition locally.
- [ ] Preserve GPIO boot default, explicit experimental BIO, 180s F7 cooldown, five partials, BUSY checks, FC regional sequence, timestamps across switches and sleep/power behavior.
- [ ] Remove competing display owners and advertise capability only after readiness; build and physical UAT.

### Remaining peripherals and console
- [ ] Inventory haptic and motion constructors and existing diagnostic operations.
- [ ] Move haptic ownership to system-device; expose existing bounded operations and cleanup via IPC.
- [ ] Move motion ownership to system-device; expose existing readings and diagnostics via IPC.
- [ ] Route Welcome and console calls to those services; remove competing instances.
- [ ] Preserve browser audio protocol; do not implement native audio. Keep process-local silicon diagnostics where required.
- [ ] Audit console overlay commands, responses and installer verification; preserve local Xous modifications.
- [ ] Remove Welcome private hardware dependencies only after equivalent paths exist; retain portable rendering and host-testable logic.

### Integration and completion
- [ ] Audit old apps/drivers/patches/component-tests/hardware paths, agents.py, MISTAKES_MADE.md and relocated docs; distinguish historical evidence.
- [ ] Update manifests, lockfiles, build script and CI as needed; preserve pinned Xous and three independent processes.
- [ ] Update README and SYSTEM_SERVICES.md to actual implemented ownership and IPC, not intended architecture.
- [ ] Run bash firmware/apps/welcome-device/build-clean.sh (already runs host tests); check companion tests and CI.
- [ ] Verify apps.uf2 process inventory, hashes, addresses, ABI and rollback; no boot0/boot1/fuse changes or unverified flash.
- [ ] Physical UAT: navigation, all nine buttons, diagnostic cancellation, display normal/interactive/diagnostic/backend/sleep, haptic, motion, browser audio and console compatibility; record actual observations.
- [ ] Delete HANDOFF.md only after all gates pass. No production security claim.

For owner build feedback: git pull --rebase origin main, then bash firmware/apps/welcome-device/build-clean.sh. Do not request redundant host tests. No force push.

## Progress notes
- apparently as of this current build it does not flash properly. maybe did we run out of space already? is there some sort of limit to this?
============================================================
UF2 Transfer Starting
============================================================
File: apps.uf2
Port: /dev/cu.usbmodemHKCZN01 @ 1000000 baud
Total blocks: 3891
Retry limit: 3 attempts per block
Failure threshold: 5 blocks
============================================================

Transfer: 100% [████████████████████████████████████████████████████████████████████████████████] Time:  0:00:50 | Failed: 5

============================================================
Transfer Summary
============================================================
Total blocks: 3891
Successful: 3491 (89.7%)
Failed: 5
Total retries: 0

============================================================
Failed Blocks Details
============================================================
Block 3491: 3 attempts - Timeout (0.5s) - no valid response received
Block 3492: 3 attempts - Timeout (0.5s) - no valid response received
Block 3493: 3 attempts - Timeout (0.5s) - no valid response received
Block 3494: 3 attempts - Timeout (0.5s) - no valid response received
Block 3495: 3 attempts - Timeout (0.5s) - no valid response received

[ABORTED] Transfer stopped - exceeded failure limit (5 blocks)
