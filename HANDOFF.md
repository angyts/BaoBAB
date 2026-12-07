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
