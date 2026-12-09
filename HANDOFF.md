# Current handoff — 2026-12-09

## 2026-12-10 SGT — physical crypto checkpoint and binding requirements
Supersedes earlier accelerator availability assessments, not wallet security gates. Evidence: [physical checkpoint](https://github.com/angyts/baobab-hardware-tests/blob/4a492dee4ec2b32b7a38c5c410a59f8173a7fde7/crypto/2026-12-09/PHYSICAL_CHECKPOINT.md), experimental build d9edecd, Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with pre-#1021 USB rollback.
- Software RustCrypto remains default. CPU AES and SCE are explicit selectable backends for comparative testing; never silently substitute software when measuring hardware. CPU AES compiled in latest image, not timed in latest session.
- SCE Keccak public fixtures and eight sizes physically passed; median 0.138 ms for 3 bytes, 4.328 ms for 4096 bytes. Exact Ethereum Keccak padding, not SHA3 padding.
- Original CrossBar PKE C driver compiled, linked and executed cache workaround; preflight mode=0 clocks=0x1f busy=0 done=8 errors=0. Returned rc=-1 stage=1 status=0x8 before ECC initialization. No PKE arithmetic or ECDSA qualification. Preserve original manufacturer algorithms and audit platform adaptations against upstream Xous primordial/sce_rsa.rs. Do not enable for wallet secrets.
- One trusted HAL owner serializes shared SCE RAM and engines; kernel retains TRNG. No global reset, security downgrade, external DMA, boot/fuse/counter changes. Bounded waits, quarantine on failure, public fixtures only, no secret or keystroke logging. Mapping success is not proof of ownership.
- Require independent KATs, full-width ECC, field/order multiply and inverse, then ECDSA sign/verify/recover and negative cases, side-channel review, memory cleanup, authorization and entropy/storage gates before secret use. Record median/p95/max/raw samples, distinguish end-to-end from primitive latency. Add short/full modes and cancellation; disconnect is not cancellation.
- Next: decode FR 0x8, audit cache workaround/MIMMCR, register acknowledgements, RAM bounds and ownership; restore TRNG diagnostic (missing in latest console). Preserve verified USB rollback and matching loader. No more physical tests tonight. Restore known-good signer images before resuming signer UAT if experimental images remain installed.

---


**Ethereum Xous migration physically passed.** Keep the Ethereum diagnostic image installed. Owner explicitly deferred Welcome/System physical UAT; all three target builds passed. Full original migration acceptance remains partially open. See [migration UAT record](docs/research/XOUS_MIGRATION_UAT_2026-12-09.md) for hashes, addresses, commands, rollback, performance and USB issues. Work on main per owner direction. Next: Phase B harmless Keystore application-slot qualification, then Phase C AES-KWP qualification per [storage specification](docs/design/XOUS_UPGRADE_AND_WALLET_STORAGE_SPEC.md). No wallet entropy persistence until confidentiality is demonstrated; RAM-only fallback. No Boot0/Boot1, fuse, OWC or trust changes. Coordinate separate SCE research. Historical handoff below may contain superseded tasks.

---

# Next engineering session

## Crypto backend research gate — 9 December

Owner requests deferring further crypto implementation until native Baochip/Xous accelerator research is complete. Existing software Keccak/address vectors and ECDSA roundtrip physically passed (1 ms / 106 ms); preserve as regression reference, not final backend selection. Investigate SCE support for exact Ethereum algorithms, native APIs, key wrapping and TRNG conditioning. Pinned Dabao trng/dabao.rs initial seed nested copy loops appear to overwrite each chunk repeatedly; investigate impact and upstream fixes before wallet generation. Benchmark is conditioned service output, not raw entropy. No wallet generation or signing implementation until research reviewed. No counter/provisioning changes.

## Checkpoint — 9 December: pause signer for Xous upgrade

Owner explicitly requests pausing signer development and upgrading Xous before resuming. Preserve the old pinned revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9 and working signer source at 5053d440e0a9d3e0354799864f661461214326d4 as rollback references. Actual local HEAD and Cargo.lock must be recorded separately if different.

Physical UAT:
- Two detached processes, console and Ethereum; ping passed.
- Nine raw button contacts observed, idle monitor 5000 clean samples before/after display; navigation and partial refresh demonstrated. Earlier phantom 00a and overlapping 018 unresolved; latest menu approval/rejection not qualified.
- E-paper text rendering passed. Shared renderer in system core.
- TRNG availability and five benchmark runs passed; 20 distinct fingerprints, 160 KiB sampled. See https://github.com/angyts/baobab-hardware-tests/blob/main/trng/2026-12-09/README.md . Not entropy certification.
- Owner physical crypto UAT: eth crypto test -> Keccak vector pass=true elapsed_ms=1; curve address and signature roundtrip pass=true elapsed_ms=106; Crypto self-test OK. Public fixtures only; signature roundtrip is not independent signature KAT.
- Last measured RRAM remaining 452 KiB before k256/sha3 addition; final crypto footprint and SRAM unknown.
- No wallet generation, persistent secrets, transaction parser, qualified approval or transaction signing yet. No-debug physical UAT pending.

Before upgrade: archive actual working apps.uf2 and matching installed kernel/loader, hashes, build info, lockfile and local HEAD outside target. Candidate loader previously differed; do not assume it matches installed loader. Use separate upgrade branch/worktree, inspect upstream changes and migration requirements, preserve old rollback artifacts. No fuse, boot0/boot1, security counter or provisioning changes. Requalify boot, IPC, buttons, display, TRNG and crypto on new revision before resuming wallet work. Deadline remains night of Dec 12 Singapore time; time-box migration and revert if it threatens demo. Next signer step after upgrade: review entropy conditioning, independent signature vector, then ephemeral wallet generation.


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


## Latest checkpoint — 2026-12-08: RRAM overflow resolved; three-process startup investigation paused

Owner explicitly requested stopping this investigation and saving findings. Do not automatically resume or claim migration/UAT complete. This checkpoint supersedes earlier statements that input IPC was not implemented.

### Confirmed RRAM boundary failure and recovery

- Original signed apps.uf2: 1,992,192 file bytes, 3,891 UF2 blocks of 256 payload bytes, 996,096 payload bytes (972.75 KiB). Start 0x602ffd00, exclusive end 0x603f3000.
- First failed block 3491 targets 0x603da000, exactly the exclusive application allocation end inferred from pinned Xous Dabao offsets (APP_RRAM_LEN = 0xDA000 + 768-byte signature block). 3,491 blocks succeeded; 400 blocks / 100 KiB exceeded allocation. Application capacity 893,696 bytes (872.75 KiB). This was an application partition overflow, not proof of physical SRAM exhaustion.
- Standalone ELF sizes before optimization: Welcome 871K, System 418K, Console 534K (ls rounded file sizes, not installed sizes).
- Pinned Xous revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9 already uses opt-level=s, fat LTO, one codegen unit, debug=false, strip=false, incremental=true. Standalone BaoBaB packages did not explicitly inherit this profile; both now match it.
- Software crypto known-answer diagnostics (sha2, hmac, aes, k256, sha3) are optional via BAOBAB_SOFTWARE_CRYPTO_DIAGNOSTICS=1; disabled tests report Unavailable, not Pass. This is diagnostic code, not a production signer. Verbose Welcome boot logging initially disabled, subsequently restored by default (BAOBAB_DEBUG_BOOT=0 to disable).
- Commit 01be3e8 includes compact profile changes; 2a03cb0 permits exact verified previous protocol overlay blob ff942a487814d2ccc0b0d6b7accec9b87df6f466 from BaoBaB commit 8c547a0, preserving refusal of unknown modifications.
- Owner build at 2a03cb0 passed 122 host tests (1 API, 79 system core, 42 Welcome), target compilation, three-process inventory and SHA256 checks. Packager reported Console 303320 bytes, Welcome 250124 bytes, System 145376 bytes; combined 698820 bytes before final packaging overhead. Compiler warnings remain; optional crypto-enabled build not physically verified.
- Commit 2b465df restored verbose boot and added mandatory UF2 address validation before publishing the candidate. Owner build reported 2819 blocks, 704.75 KiB payload, exclusive end 0x603b0000, 168 KiB remaining (268 KiB recovered versus original). Loader compared IDENTICAL to known-good backup. RRAM boundary issue resolved for this image.
- Owner flashed matching xous.uf2 and apps.uf2, then tested new debug apps image. USB serial connected but no logs, console prompt or Welcome display. Restoring verbose logging did not fix startup.

### Controlled physical startup experiments

Build script commit 74495cb creates A/B/C; commits 723463d and 5ef1421 add minimal heartbeat probe and D/E. Same pinned kernel, target, compiler settings and current console overlay; signed images with individual inventory and checksums under firmware/apps/welcome-device/candidate/startup-images/. Normal apps.uf2 remains C. Owner built and flashed the experiments sequentially, reporting:

| Image | Detached order | Physical outcome |
|---|---|---|
| A-console.uf2 | Console | PASS: console ready, help, ver xous |
| B-console-system.uf2 | Console, System | PASS: console and system IPC; physical UpperLeft read |
| C-full.uf2 | Console, Welcome, System | FAIL: serial connected, no logs or Welcome |
| D-reordered.uf2 | Console, System, Welcome | FAIL: serial connected, no logs or Welcome |
| E-minimal.uf2 | Console, System, minimal probe | FAIL: serial connected, no logs |

A output: INFO:dabao_console: [BAOBAB_CONSOLE_BOOT 06] console ready; help lists echo, ver, trng, i2cdetect, test, usb, ws2812, touch, app, epaper, buttons, haptic; ver xous reports v0.10.1-0-gbcfdca404 (omitted suffix).
B output: no system startup log observed, but buttons read connects to _BaoBaB System Services_:9 and returns raw=000 ambiguous=false pressed=none; holding UpperLeft returns raw=020 ambiguous=false pressed=UpperLeft. This is real physical evidence of the resident input owner and console IPC client, not full nine-button qualification. The connection identifier 9 is not proof of a PID.
E probe registers logging, prints PID and a heartbeat every five seconds using Ticktimer; no GPIO, display, framebuffer or input IPC. Probe has not independently been qualified as a second process. No heartbeat observed in E.
Latest reported installed image is E (failed startup); do not assume device is currently operational. B is the latest demonstrated working forward candidate for console/input, but lacks Welcome. Owner did not want to flash backwards and requested pausing further debugging.

### Source findings and unresolved hypotheses

- Pinned kernel/src/arch/riscv/process.rs defines MAX_PROCESS_COUNT=64, so no evidence of hitting the ordinary kernel process-count limit.
- Pinned loader/src/main.rs read_detached_app_config iterates IniF descriptors and increments init_process_count. loader/src/phase1.rs copy_args merges detached IniF arguments into a four-page (16 KiB) destination region; process tables allocated from init_process_count+1. No obvious two-detached-app limit found in inspected code.
- Kernel bundle includes kernel, ticktimer, keystore, log, names, USB, HAL (seven initial processes); adding third detached app correlates with transition from nine to ten total processes. Not proof of PID-specific failure.
- Welcome input connection is blocking and occurs after initial display presentation, so it alone does not explain absent console and display. System registers endpoint then starts input worker; B demonstrates a valid response.
- Suspects: SRAM/page table/stack/runtime allocation, detached argument merge, image alignment/metadata, initial process scheduling, probe validity, or another shared startup failure. No measured SRAM exhaustion, no established root cause, no evidence of physical chip damage. USB enumeration alone does not prove detached app execution.
- Future optional controlled tests (not performed): Console + probe; Console + two independently named minimal probes; compare actual UF2 payloads and descriptors; inspect loader argument merge and SRAM allocation; obtain early boot diagnostics using supported interfaces. Do not alter bootloader, fuses, security settings or partition layout speculatively. If minimal reproducible upstream failure is established, consider reporting to Xous/Baochip maintainers.

### Recovery artifacts and commands

- Verified directory listing: ~/Documents/Code/firmware-backups/xous-epaper-v5/ (4 Dec; apps.uf2 682K, loader.uf2 174K, xous.uf2 2.2M, SHA256SUMS.txt). Build compared loader identical; full backup checksum verification not reported.
- ~/Documents/Code/Baobab-clean/apps/welcome-device/candidate/ (7 Dec; apps.uf2 1.6M, loader.uf2 174K, xous.uf2 2.2M); physical qualification of these exact binaries not established.
- Preserve backups and diagnostic images. Build: git pull --rebase origin main; bash firmware/apps/welcome-device/build-clean.sh. Diagnostic images can be copied to /tmp/baobab-flash/apps.uf2 if flasher requires that name. Keep kernel matched and unchanged between experiments; do not reflash identical loader.
- No production release claim. Full peripheral migration and full UAT remain incomplete. The immediate RRAM overflow is fixed; three-process runtime startup remains unresolved and investigation is paused by owner.


## Xous migration checkpoint — 2026-12-09

Owner superseded separate-branch requirement: migrate on main. Rollback checkpoint 6bb750ce6d0986bde542930120c4172a946d4201. Candidate Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6. Three application manifests, two build scripts, both console patch installers and Welcome CI updated. Default checkout is ../xous-core-ce9a96e; preserve old checkout. Source inspection only: no target builds, lockfile regeneration, overlay execution or UAT yet. CI compiler/sysroot pin remains to be verified against candidate upstream. Ethereum standalone build still requires matching kernel/loader artifacts from new checkout. Next: clean checkout, install toolkit, build stock Dabao, regenerate three lockfiles, build apps, audit old active pins and verify image addresses/hashes/ABI. No flashing until gates pass; no bootloader or wallet storage changes.

## 2026-12-09 USB baseline override (owner decision)
Use Xous ce9a96e16 with pre-#1021 USB driver only; see [USB regression evidence](docs/research/USB_CDC_REGRESSION_2026-12-09.md). Experimental stock console is currently installed; Ethereum apps must be restored separately with ABI/rollback checks. Keep experimental kernel SHA256 bbc23d670feb021f870a84ece6383be9bc47365fe85f0272942792f127902999. Existing build scripts are not yet integrated with this workaround; do not flash their unmodified kernels. Upstream issue filed by owner; permanent upstream correction and TX integrity qualification pending.

Build integration update: main now applies the guarded USB baseline in both Welcome and Ethereum build scripts; Ethereum packages the kernel/loader from its patched signer worktree. CI triggers include the patch. Target compilation and physical integration remain unverified; verify generated hashes and ABI before flashing. This supersedes earlier statements that build integration is pending.

## Closure — 2026-12-09
Owner confirmed Ethereum build at BaoBAB 0479776 completed, USB workaround verified, application RRAM boundary passed (368 KiB remaining), and all three hashes checked. Kernel SHA256 bbc23d670feb021f870a84ece6383be9bc47365fe85f0272942792f127902999 and loader SHA256 b3ee8e70c35b22b863246755b3ff54c920848de6ed31c3f3c827fd4e7c802566 match the physically tested workaround; apps SHA256 c46314565a976a2b2e471720e73ea4b0013e9acd5fe0f78469886bd5e2d2c9a9 matches the prior Ethereum image. Owner confirmed apps-only flash and operation successful; individual final test logs not supplied. Close local investigation and resume Ethereum development on this mandatory baseline. Welcome build/physical validation, extended USB integrity and upstream permanent fix remain pending. No production qualification claimed.
