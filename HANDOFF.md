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
