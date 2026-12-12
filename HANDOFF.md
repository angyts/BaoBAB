
## Hackathon submission freeze — 12 December 2026

Owner reports proceeding with submission. Freeze feature development; only release-blocking fixes with explicit owner approval. Source checkpoint before this documentation-only commit: 20d26490f9d26e014c4a08084122a0349ad10932. Prior owner-reported working firmware and companion checkpoints are recorded below/in the audit history. Final build hashes, detailed final UAT and npm audit output have not been supplied in this conversation; do not claim final qualification. Artwork completed separately by owner direction. Outstanding: engineering-profile regression, remaining resource/documentation review, obsolete remote branch cleanup, dependency vulnerability review and production security requirements. Preserve known-good firmware and use disposable testnet assets only. Submission acceptance is not yet confirmed.

---

## Phase 5 — obsolete firmware retirement

`42510c0` removes 31 files: Welcome and Welcome-device packages, standalone system-device service, historical console overlay and old Welcome CI. Root workspace/lock remove Welcome; new firmware host-test workflow covers retained core/API and Ethereum. Shared core and API retained, current signer and artwork untouched. Previous source/tests recoverable from parent `743559ef346fe6629b7128b68b4ab4e5bea998fe`; useful legacy tests have not yet been ported or archived separately. No tests executed by assistant; target CI replacement and historical documentation references pending. Next inspect remaining drivers/scripts and preserve useful research before further deletion.

---

## Phase 5 — initial repository cleanup

Owner explicitly skipped Phase 4 because artwork already redone. `c9b29ea` removes unused crop exporter introduced in `2a2c341`; artwork and renderer untouched. Inventory confirms Ethereum directly depends on services/system (baobab-system-core); retain it and trace API dependencies. Welcome, welcome-device, system-device and old overlay are removal candidates pending CI/script references and preservation of useful tests/research. No tests executed. Browser audit output still outstanding.

---

## Phase 4 — original artwork extraction

Owner reports production browser regression working; npm audit output not supplied, vulnerability review remains pending. Inspected actual 1536x1024 elephant breakdown PNG. `2a2c341` adds Pillow-based artwork-only crop exporter for eleven original part cells, thresholding to transparent black ink. Crop coordinates chosen visually and not executed or verified; generated PNGs and packed sprite integration pending. No firmware changes or files deleted. Next run exporter, inspect crops and compose fixed-coordinate poses.

---

## Phase 3 — production CSP

Owner reports prior contract/swap/simulation panel extraction working without issues. `47ec6f1` adds production HTML CSP and preview security headers; no unsafe-eval or inline scripts, HTTPS RPC and loopback HTTP retained, inline CSS temporarily allowed. Production hosting must supply frame-ancestors and other HTTP headers independently. No files deleted or tests executed. Run npm ci, npm test, npm run build, npm audit and production preview UAT. Dependency vulnerability review pending actual audit output. Firmware unchanged.

---

## Phase 3 — contract and simulation panel extraction

Owner reports previous transaction panel working without issues. `e589d78` extracts ContractsPanel, SwapPanel, GuardianPanel and HoneypotPanel with props/events. Existing domain algorithms retained; numeric input event behavior and component bindings need regression verification. No files deleted, dependencies added or tests executed for latest commit. Firmware unchanged. Next CSP, vulnerability review and final browser regression.

---

## Phase 3 — transaction panel extraction

Owner reports contacts component working without issues. `f5ebaf4` extracts TransactionPanel.vue with explicit props and events; parent retains transaction state, field-change review invalidation, asset-change operation reset and signing/broadcast policy. No files deleted, dependencies added or tests executed for latest change. Verify all field edits, review steps, speech, signing and broadcast. Firmware unchanged. Next contract/simulation panels and CSP/dependency review.

---

## Phase 3 — contacts component

Owner reports wallet balance component working without issues. `a6282fb` extracts ContactsPanel.vue, separates contacts and transaction panels, retains chain filtering, storage keys and parent review invalidation. No files deleted or tests executed for latest change. Verify contact add/remove/select and network switching. Firmware unchanged. Next transaction and simulation panels, CSP and dependency review.

---

## Phase 3 — wallet balance component

Owner reports previous device component working without issues. `96efdc1` extracts WalletBalance.vue with props and events; parent retains network/RPC changes and review invalidation. No files deleted, dependencies added or tests executed for latest commit. Verify network switching, RPC editing, address retrieval and balance refresh. Firmware unchanged. Next contacts and transaction panels.

---

## Phase 3 — device connection component

Owner reports prior speech extraction working without issues. `180cac3` extracts DeviceConnection.vue with explicit props and connect/disconnect events; transport and transaction logic unchanged. No files deleted or tests executed for latest change. Verify SFC component rendering and connection events. Next wallet balance panel extraction. Firmware unchanged.

---

## Phase 3 — speech extraction completion

Owner reports previous audio/protocol batch working without issues. `450d841` centralizes recipient readout and speech cancellation in features/audio/speech.js, preserving local voice selection and readout rate; adds visual fallback on readout failure. No files deleted or tests executed for latest commit. Firmware unchanged. Next extract feature UI components and review CSP/dependencies.

---

## Phase 3 — speech and protocol cleanup

Owner reports previous serial extraction working without issues. `ca66acd` moves review speech into features/audio/speech.js and removes obsolete birdsong parsing/result formatting, replacing obsolete tests with rejection coverage. Recipient readout remains in App.vue. No files deleted, dependencies added or tests executed for latest change. Firmware unchanged. Next extract remaining speech and UI components, CSP and vulnerability review.

---

## Phase 3 — serial transport extraction

Owner reports previous diagnostic removal working without issues. `8eef6a4` extracts Web Serial lifecycle, framing and paced writes into src/features/device/serial.js; application retains transaction policy and line interpretation. Existing 8-byte/40-ms pacing preserved. No files deleted or tests executed for this commit. Browser connection/reconnection and signing regression pending. Firmware unchanged.

---

## Phase 3 — browser diagnostic removal

Owner reports prior SFC build/test worked without issues (aggregate report). `d888e6a` removes raw command UI, serial log export and birdsong UI/oscillator/request handling from App.vue; preserves speech and signing pacing. Connection errors surfaced in UI. Development-only debug panel and legacy protocol helpers remain pending review. No files deleted or tests executed for latest change. Firmware unchanged. Next extract device and speech features, remove obsolete protocol helpers and harden CSP.

---

## Phase 3 — root SFC checkpoint

`d627fd9` replaces legacy-app.js with App.vue and a runtime-only Vue entry point; adds minimal Vite transform using existing vue/compiler-sfc for conventional script/template components. No new dependencies. Custom transform is intentionally limited and untested; prefer standard Vue plugin if broader SFC support becomes necessary. Existing USB and transaction logic retained. No tests executed. Next: npm ci, npm test, npm run build; then remove legacy diagnostics and extract feature composables. Firmware unchanged.

---

## Phase 3 — feature-first source migration

`8c6cc4b` moves existing companion JS modules, tests and stylesheet into src/app, src/assets and src/features/{device,ethereum,contacts}, updates relative imports and HTML entry point. Old flat paths removed as moves, not functionality deletion. Legacy Vue root remains transitional; SFC compilation, audio extraction, diagnostics removal and CSP pending. No tests executed. Check README/dev script references to old paths. Firmware unchanged; owner Phase 2 UAT ongoing.

---

## Phase 3 — BaoBabConn initial checkpoint

Phase 2 target compiler errors corrected in `adbd9e8`; owner reports flashed successfully and physical testing in progress, not yet final UAT pass. `18232e6` renames browser package/title to BaoBabConn and pins Vue/Vite to existing lockfile versions; viem unchanged. No dependency upgrades, files deleted or tests executed. Next: precompiled SFC and feature-first source migration; preserve USB pacing and transaction protocol. Vulnerability review pending.

---

## Phase 2 — launcher animation extraction

`1366b3c` moves elephant pose and animation state to launcher.rs and corrects inactivity settings navigation hint. Foreground event loop and signing activation policy remain in main.rs. No files deleted or tests executed. Next: consolidated target regression before further control or launcher changes; verify recovery, signing, cancellation and haptics. Remaining control standardization and full launcher separation not complete.

---

## Phase 2 — keyboard policy separation

`34754d1` moves keyboard event interpretation and cursor movement into wallet_ui.rs; physical_input.rs exposes generic atomic matching-event drain and event timestamp recording. Existing FIFO boundaries and strict-event filtering retained by source inspection; poisoned queue rejects. No files deleted or tests executed. Next: launcher extraction, remaining control hints and consolidated target regression.

---

## Phase 2 — input encapsulation

`b47ca3a` makes scanner fields private and exposes stopped(), pop_event(), raw_sample(), last_event_ms() accessors. Wallet consumers no longer directly access synchronization primitives. Queue lock failure in transaction review now rejects rather than panics. Existing timing and gesture checks retained. No tests executed or files deleted. Target compilation and physical regression pending; remaining keyboard policy separation, control hints and launcher extraction.

---

## Phase 2 — physical input extraction

`442dfbc` atomically extracts RecoveryInput as PhysicalInput in physical_input.rs, updates main and wallet UI consumers, and passes keyboard movement policy as a callback. Scanner, timing and queue algorithms retained. Transitional crate-visible fields remain; next encapsulate sample/event access and remove keyboard-specific consumption from input owner where practical. No files deleted, compilation or physical tests executed. Target regression required before flashing.

---

## Phase 2 — input semantics checkpoint

`4d4d1f4` removes tactile navigation aliases from Ethereum tile menu, wallet submenu and idle settings. Joystick directions navigate; centre selects; upper-left submenu back remains contextual. Inspected RecoveryInput: one BIO scanner worker feeds raw samples and strict/keyboard events; diagnostic consumers use cached raw state. Existing CPU matrix module and diagnostic debounce consumers require further dependency review. No changes to approval timing, scanner or queue in this commit. No tests executed or files deleted. Remaining: update UI hints, standardize recovery/review controls, extract scanner API and separate launcher.

---

## Phase 2 — wallet identity and entropy lifetime checkpoint

`9fa2786` derives public address before physical review in a short zeroizing scope, reloads entropy after approval, compares derived identity and signs only on match. Creation retains generated public address, drops wallet object after save, and compares reloaded address before success. Existing transaction review and authorization untouched. No files deleted or tests executed. Target compilation and signing/creation regression, including mismatch rejection, pending. Next: standardize input semantics and inspect duplicate scanners.

---

## Phase 2 — recovery allocation checkpoint

`9faa6ae` preallocates four zeroizing recovery display rows, 24 bytes each (two numbered English BIP39 words at 12 bytes each). Existing cleanup and approval logic unchanged. No files deleted or tests executed for this change. Next: shorten signing entropy lifetime while preserving wallet identity binding; review creation readback against generated address. Phase 1 aggregate owner regression recorded in `4f5aecf` / `ee5da10`; engineering rebuild not separately confirmed.

---

## Phase 1 regression checkpoint

Owner reported 20/20 host tests passed, then target syntax failure in reset array corrected by `1d20454`. Owner subsequently reports successful build, flash and working firmware. Aggregate owner report only; engineering profile rebuild and individual regression transcripts not confirmed. Proceed to Phase 2 while retaining rollback artifacts.

---
## Welcome artwork update — 2026-12-12

The Ethereum launcher welcome screen uses packed monochrome elephant, seated elephant, tree, fruit and handwritten title assets. Left/right mirror and move eight pixels within x=0..70; Up uses a fixed-point bitmap tilt (not independently articulated head movement); Down selects the seated sprite. Idle wandering is disabled. Existing Select fruit interaction and UL+UR application launch gesture are retained. Display driver and refresh policy are unchanged.

Artwork source data: `artwork/welcome-sprites.json`; regenerate with `python3 artwork/export_sprites.py`. Host regression command: `python3 -m unittest discover -s artwork -v`. Independent source regeneration matched the five committed arrays; Python tests, target build and physical acceptance remain unverified. Full-resolution generated illustration masters are not yet archived in the repository. Verify visual fidelity, pose orientation, clipping, fruit overlap, refresh budget and app launch on hardware. Do not treat these commits as a qualified flash candidate; follow existing build, ABI, UF2 and rollback checks.

Implementation through 1a6b39b. Owner will perform testing later.


## Phase 1 — residual audio and dependency checkpoint

`8e6ea72` declares optional debug-boot feature for shared driver traces; default remains empty. `6452dce` rejects upstream Cargo.lock drift during xtask platform build (not equivalent to passing --locked to every internal Cargo invocation). Audio inventory: no dedicated native audio driver or audio dependency in active Ethereum package; remaining birdsong paths in obsolete Welcome/overlay and browser diagnostics deferred to their approved removal phases. Historical research retained. No files deleted or tests executed. Next: consolidated normal and engineering regression builds; preserve current working artifacts outside target first. Do not flash until hashes and installed platform compatibility verified.

---

## Console installer simplification checkpoint

`d627a4d` materializes engineering console source by replaying historical replacement expressions; `e8b96a6` replaces chain with guarded source selection; `9c30751` hashes both console sources. Exact upstream blob guard and tracked-change guard retained. Older intermediate generated console variants are no longer accepted; use a fresh pinned signer worktree if guard rejects, never overwrite local changes. Engineering source equivalence not independently verified byte-for-byte with Python; both profiles need compilation. No tests executed or files deleted. Remaining audio inventory, upstream xtask locking and final regression pending.

---

## Build verification checkpoint

`762a8cf` adds forbidden normal console ELF string checks and upstream Cargo.lock to platform cache key. These are supplementary checks, not proof of handler absence. No tests executed; no files deleted. Legacy console patch chain remains pending; preserve exact migration guards and known-good engineering profile when replacing it.

---

## Phase 1 — build consolidation checkpoint

`7deabc3` adds --clean and --debug to canonical signer build, retains historical flags, locks direct packaging cargo run calls, records toolchain, lockfile and overlay hashes, cache key and working-tree status. `a18f156` replaces duplicated build-clean.sh with a four-line wrapper. --clean forces platform rebuild, not cargo clean. Upstream xtask internal dependency locking remains unverified. No tests or target compilation performed for these commits. Preserve owner-confirmed working firmware; next simplify console installer and audit remaining native audio references.

---

## Feedback cleanup checkpoint

`74a0205` removes inert reset speech/vibration calls without changing three-stage approval or final risk haptics. `982d4ca` deletes unused native speech and feedback stubs and misleading playback logs; preserves nonblocking haptic mailbox. No files deleted, no new tests executed. Browser audio untouched. Native audio inventory and build consolidation remain pending.

---

## Normal firmware UAT — 12 December
Owner reports normal firmware working after build and physical UAT request. Individual case transcripts not supplied; record as aggregate owner-reported pass, not independently verified per-case evidence. Preserve working candidate before further changes. Next: native audio and build cleanup.

---

## Phase 1 — normal build integration checkpoint

Commits `fee5717`, `1e41ce0`, `03a49f4`, `706338f`: guarded installer accepts exact normal overlay and installs it for profile 0; Cargo and both signer scripts default to normal; signer cargo build uses --locked; incremental platform cache includes normal console source. Legacy replacement chain remains for engineering profile and migration; full upstream lock enforcement and build consolidation pending. No compilation or physical testing executed. Owner should run host tests and normal target build, without flashing; inspect compiler output, inventory and hashes. Explicit engineering profile BAOBAB_DEBUG_TOOLS=1. Pinned Xous and USB workaround unchanged.

---

## Phase 1 — restricted console source checkpoint

`9e25b55` separates public address query from physical wallet UI; `9b894fb` adds console-normal.rs with approved allowlist and existing CRC/chunk protocol. Inspected pinned upstream cmds.rs and ver.rs. New dispatcher is not yet integrated into build; verify upstream integration interface, browser address parsing and target compilation. Legacy patch remains active. No tests or flashing performed. Next: guarded overlay installer, normal defaults, build verification. Do not flash intermediate source.

---

## Phase 1 — interactive firmware checkpoint

Commits `d6bc80c`, `d99ef99`, `3151240`: remove remaining retired storage flag reference; enable haptic feedback and interactive wallet/launcher/signing compilation independently of debug-tools. Diagnostic IPC handlers remain feature-gated. Info logging retained because signed transaction delivery currently depends on it. Normal console overlay and default build switch remain pending. Source only; no compilation or physical tests executed. Do not flash this intermediate checkpoint.

---

## 2026-12-12 SGT — Post-audit remediation execution

First Phase 1 source change committed: `88abaf2b6c5ab32721d711ae906cf3b7b0dd4c21` removes `EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED` from `firmware/apps/ethereum/src/wallet_storage.rs`. Storage writes, provisioning, KWP transforms and logical reset are no longer silently disabled by `debug-tools`; existing slot-index bounds, record validation, wrapped-data checksum, KWP round-trip verification, commit readback and reset readback remain. This is the owner-approved experimental testnet storage path, not a production security qualification. No build or tests were run through the GitHub connector.

### Phase 1 source trace — important architecture finding

- Ethereum package currently declares `default = ["debug-tools"]` in `firmware/apps/ethereum/Cargo.toml`. Both `build.sh` and `build-clean.sh` default `BAOBAB_DEBUG_TOOLS` to `1`; clean build has separate candidate paths but normal is not default.
- `firmware/apps/ethereum/src/main.rs` gates not just diagnostics but the entire integrated physical wallet UI, wallet creation/restore/reset/receive, transaction upload/review/signing, foreground launcher/menu and input/display ownership behind `debug-tools`. The non-debug branch blocks in a different IPC loop and has no equivalent physical transaction path. Removing the feature or flipping the default now would produce a nonfunctional or incomplete wallet. Do not make that superficial change.
- The same file's debug-gated code mixes product UI and engineering diagnostics in one large state machine. The next safe step is to extract the product path (physical input, wallet lifecycle, receive display, transaction review/signing, foreground state) from diagnostic probes and test commands; then make the normal firmware compile that path while diagnostics remain separately gated.
- `firmware/apps/ethereum/console-ping.py` is an accumulated historical sequence of string replacements for upstream `cmds.rs`; it adds ping, button/display/menu tests, TRNG/crypto/storage tests, wallet lifecycle commands, receive and transaction upload/status commands. It also maintains a long list of accepted prior generated source variants. Replace this with a small auditable console implementation/overlay; do not simply delete wallet protocol commands needed by the approved allowlist.
- The audit's allowlist includes `eth app status`, `eth wallet status`, `eth wallet address` and `eth sign ...`; wallet lifecycle/configuration must remain physical-only. The current patch contains USB-side create/restore/reset/receive handlers and `eth ping`, which must be removed from normal firmware. The stock console's remaining upstream command inventory still needs direct source inspection before deciding what to strip.
- No physical hardware was accessed. No target compile, host test, JS test or build was run in this session. No changes to Xous pin, USB patch or hardware drivers.

Next action: split the Ethereum main-loop product path from diagnostics in small compilable commits, preserving all transaction/approval freshness invariants, then replace the console patch and make normal builds default. Do not flash until the owner performs the specified build/artifact/UAT checks.

---
# Current handoff — 2026-12-09

## December 12, 2026 SGT — Ethereum contract MVP and device integration handoff

Owner physical UAT: 8/10 passed; native ETH regression, ERC-20 regression, exact approval, unlimited approval, continuous-hold rejection, cancellation, Uniswap swap and honeypot probe. Revocation pending retest; browser button added in f1a4a0e. Blind signing is educational browser decoding only; unsupported hardware calldata remains disabled. No production security qualification.

Evidence (owner logs, not independently queried): ETH nonce 10 signed/submitted 0x98e2522da64946b585095261ac0385fff9d14ee300dd57dfd05b3217971d3dae (receipt absent in supplied excerpt); USDC nonce 11 receipt success 0x99d650d0e0354a05dbe9a442060db8cf80daddf5f2228485c97e6c2daf1f976f; exact approval 0.1 USDC nonce 12 receipt success 0xafd5e4394cc8560a0670cc2295d0df62860a4b1c6798da941af5e144282618aa; unlimited nonce 13 receipt success 0xc3849acda26344cd24934fff479f17169a4b76498e8f2a4d8cf2187b469d72cd; swap 0.1 USDC to WETH nonce 14 fee tier 500 receipt success 0x63c93bddc5e1dedcd396c4823265989c782c820fb1d893b27afa9fa2863e33f7. Hardware log shows chord 060, then neutral 000, then fresh 060 before unlimited signature. First USDC receipt 0xe4b65d71f1fd646a2829da4502bd67a15c79f5d6f606afd87a15264b2170c1cc; custom 100 DEMO receipt 0xc19e765f96bc8696310051ab56d324ee32b6d80a1ffa3781709915630801acbb.

Implementation: fixed big-endian requests 92 native /128 transfer /144 approval /188 swap bytes; firmware reconstructs canonical EIP-1559 calldata, no arbitrary hash signing. Approval uint256; transfer/swap amounts uint128. Swap restricted to official Sepolia SwapRouter02 0x3bFA4769FB09eefC5a80d6E87c3B9C650f7Ae48E, exactInputSingle, zero attached ETH and price limit, positive minimum output. Browser viem simulation, exact signed field/calldata/signer verification, automatic broadcast. Quote expiry host-only, no on-chain deadline. Contract registry chain+address, issuer and user provenance; Uniswap list import still pending. Custom token metadata untrusted; unknown token hardware raw units. Browser educational guardian is not universal scam detection; compromised DEX and CoW Swap/EIP-712 deferred. Revocation UI fix untested. Latest flashed build reported successful; exact hashes, RRAM and final test counts not supplied. Regression test corrected e2d0c52 after approvals became supported.

Sepolia fixtures: DEMO 0x272FB1A4C5a6429d02cdf8d493A1a915093522C9 (6 decimals); HoneypotSimulation 0x54F3fc502307c1B87267D8c6859C6e7100258e18. Owner reports source verification succeeded; compiler 0.8.39. Honeypot read-only buy succeeds/sell reverts, synthetic price/liquidity, no actual trading or custody. Foundry/OpenZeppelin local setup; verify dependency commits are pushed. Disposable wallet 0x6d70fb72bAA97FA8a06aC67881e801ea9c6FB222 was imported into Foundry; not hardware-only. Reset and generate fresh device-only test wallet for final demo; fund with test assets only.

Next phase (owner direction): boot directly into branded BaoBAB launcher, cute e-paper baobab tree animation/welcome minigame, physical menu and explicit Ethereum app activation. Inspect existing welcome/system architecture and pinned HAL first; coordinate single display/input ownership, retain console recovery in development image, no animation during trusted review. Nonsecurity apps least privilege. Accelerometer pickup activation with button fallback, then nonblocking haptics via existing hooks, then PAM8302A analog amplifier if feasible (not I2S decoder; validate actual pins, supply, motor/speaker ratings). Browser speech fallback. Owner will polish wallet UX at end. Preserve BIO scanner, crypto/storage and working build cache. UL/left prev, UR/right next, hold SELECT 2s cancel, UL+UR 1s authorize; unlimited two fresh holds with release. No speculative pin changes or irreversible provisioning. Owner declined additional backup step; record actual build inventory/checksums when available. Batch implementation and tests before flash. See existing engineering guidelines and hardware lessons. Final submission documentation, licences, reproducible build, video and limitations remain open.

---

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

## Phase 5 — shared display regression

Owner workspace test reported 78 passed, 1 failed in system core. `c7b11cd` corrects stale experimental FC test expectation: unchanged frame performs no I/O at budget; changed frame forces full refresh and resets counter. Production code unchanged. Rerun workspace tests pending; no tests executed by assistant.

## Phase 5 — dead-code cleanup checkpoint

Owner confirms corrected shared workspace tests pass. `9a6392d` removes unused GPIO display adapter module import and redundant elephant position assignments; updates stale main.rs description. Diagnostic GPIO driver retained pending hardware-tests archival. No files deleted or tests executed for latest change. Target build pending. Shared core still references softspi, framebuffer and controller; do not delete those drivers blindly. Next audit active README/build references and remaining diagnostic-only modules.

## Phase 5 — active setup documentation

`89c8f9b` updates root, firmware and BaoBabConn README files to current architecture, removes obsolete audio instructions, clarifies Sepolia-tested multi-chain signing, adds npm preview script. Owner reports previous cleanup working; exact test output not supplied. No files deleted or tests executed in this batch. Historical docs and hardware experiment archival remain pending.

## Phase 5 — diagnostic archival

Archived GPIO SPI and BIO round-trip diagnostic modules in angyts/baobab-hardware-tests commit `31cea1b8b2f9cb12b6006b39d0dce4282437ee95`; verified exact source text before removing two files in BaoBAB `c9854309e2591b979bbb059a1616f95468c7c396`. Archive is historical source, not standalone buildable firmware. Active drivers untouched. Owner reports previous documentation batch working. No tests executed for latest deletion; target regression pending. Next consolidate obsolete companion protocol and historical design docs.

## Phase 5 — companion documentation consolidation

`bc42706` replaces obsolete birdsong protocol and planned Python client requirements with current restricted console protocol and BaoBabConn requirements. Source checked against normal dispatcher; no runtime changes or tests executed. Owner reports previous archival batch working. Historical design documentation consolidation remains pending.

## Phase 5 — historical Welcome documentation

`b905304` relocates eight retired Welcome/audio design and UAT records into docs/archive/welcome using original blob IDs; archive index warns that historical relative links and commands may be stale. No evidence deleted. Owner confirms previous batch working. No runtime changes or tests executed. Active documentation links still need review; next inspect resource claims and final release checklist.

## Phase 5 — hardware documentation consolidation

`f1ce988` separates active BOM and wiring from historical audio/HAT proposals; original records archived under docs/archive/hardware. Updates driver README. Retired audio pins may remain physically wired and must not be reclaimed blindly. Display pin lease is a pure policy model with useful tests, not an audio resource claim; retained. No runtime changes, files deleted or tests executed. Actual remaining resource claims and documentation links still require review. Owner reports previous archive batch working.

## Phase 5 — security documentation consistency

`328a94a` aligns security model with approved multi-chain policy, current two-application-process architecture and outstanding production requirements; removes unsupported disconnect-cancellation guarantee. Archives old resident service proposal. Documentation only; no runtime changes or tests executed. Owner reports previous batch working. Remaining: release checklist, actual resource review, npm audit and branch cleanup.
