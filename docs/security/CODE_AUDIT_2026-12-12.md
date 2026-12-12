
## Hackathon submission freeze — 12 December 2026

Owner reports proceeding with submission. Freeze feature development; only release-blocking fixes with explicit owner approval. Source checkpoint before this documentation-only commit: 20d26490f9d26e014c4a08084122a0349ad10932. Prior owner-reported working firmware and companion checkpoints are recorded below/in the audit history. Final build hashes, detailed final UAT and npm audit output have not been supplied in this conversation; do not claim final qualification. Artwork completed separately by owner direction. Outstanding: engineering-profile regression, remaining resource/documentation review, obsolete remote branch cleanup, dependency vulnerability review and production security requirements. Preserve known-good firmware and use disposable testnet assets only. Submission acceptance is not yet confirmed.

---
# BaoBAB code audit — 12 December 2026 (SGT)

Status: initial source walkthrough and owner decisions; remediation not started. Experimental testnet prototype only, no real funds. This is not an exhaustive security audit or certification. Prior physical observations are owner-reported or historical evidence, not new tests. No source changes or builds performed during walkthrough.

## Audit register

| ID | Finding / decision | Status |
|---|---|---|
| AUD-001 | Licence completed per owner; reconcile README and verify actual licence/notices | Owner reports complete |
| AUD-002 | Candidate flashed; final regression alongside video | Pending UAT |
| AUD-003 | CRC32 retained for accidental corruption, not authentication; test invalid, incomplete and subsequent valid requests | Source reviewed, UAT pending |
| AUD-004 | Independent device decoding, review and signing of same immutable transaction; verify all entry points | Accepted architecture |
| AUD-004A | Multi-chain support intentional; Sepolia is tested/demo network, not general firmware restriction; swaps currently restricted | Documentation cleanup |
| AUD-004B | Full addresses and clipping checks; owner reports robust physical display | Accepted, extreme values/refresh regression pending |
| AUD-004C | Contract execution cannot be guaranteed by decoding | Accepted limitation |
| AUD-005 | Remove native audio code, stubs, obsolete diagnostics and exclusive resource claims; preserve browser audio, haptics and research | Approved cleanup |
| AUD-006A-C | BIP39/BIP32, wrapped 32-byte entropy, three-slot record with metadata last and readback | Retain |
| AUD-006D | Open app slots and shared AES-KWP service lack demonstrated caller isolation; pinned KWP ignores domain | Prototype accepted; production blocker |
| AUD-006E | Retain zeroize; preallocate recovery strings (24 bytes per line); shorten decrypted root lifetime with wallet identity binding; investigate IPC buffers and library internals | Minor hardening; exhaustive remanence deferred |
| AUD-006F | Xous TRNG adapter fails closed; previous five benchmarks passed, 160 KiB, 20 fingerprints; not entropy certification | Retain; optional multi-board cold-boot tests with public diagnostic samples only |
| AUD-006G | Triple physical confirmation, metadata-first logical zero overwrite and readback; not forensic erase | Retain; interrupted reset recovery future |
| AUD-006H | Normal wallet functionality incorrectly gated by debug-tools; remove EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED and inappropriate cfg gates | Required cleanup |
| AUD-007 | Retain RustCrypto software signing; verify exact RFC6979/low-S dependency behavior, RLP boundaries and independent vectors | Accepted for prototype; SCE/PKE and side-channel qualification deferred |
| AUD-007E | Restricted transaction model intentional; generic contracts, NFT transfers/approvals future | Accepted scope |
| AUD-008 | Fresh raw-state physical holds, neutral rearm, double approval, stale sample rejection | Preserve; BIO FIFO freshness, all IPC entry points, ghosting and disconnect behavior outstanding |
| AUD-008G | Joystick navigation/selection; tactile buttons for functions; UL+UR security chord; one scanner, owner and shared API | Approved refactor |
| AUD-009 | Remove unnecessary stock and custom console commands, including ping; normal firmware restricted protocol only | Approved |
| AUD-010A | Feature-first Vue architecture, precompiled components, minimal dependencies | Approved |
| AUD-010B/C | Remove legacy birdsong diagnostics, raw console and engineering logs from normal UI; retain user-facing speech/audio | Cleanup |
| AUD-010D/E | Independent signed transaction verification and exact integer arithmetic | Retain |
| AUD-010F | 8 bytes/40 ms USB pacing workaround | Investigate; do not remove without regression |
| AUD-010G | Automatic broadcast after verification currently implemented | UX decision not explicitly confirmed; preserve current behavior pending decision |
| AUD-010H | Real RPC simulation plus educational honeypot fixture, not generic detection; advisory only | Accepted; future external APIs and AI source analysis |
| AUD-010I | Chain/address identity, issuer/curated/user provenance, independent firmware registry | Retain; future reviewed registry generation |
| AUD-010J | localStorage for contacts and custom tokens only, untrusted; pin dependencies, audit transitive dependencies, CSP and dedicated origin | Cleanup; branding BaoBabConn |
| AUD-011 | Remove feedback placeholders and misleading logs; preserve qualified haptics, packed bitmap sprites; modularise launcher | Cleanup |
| AUD-011G | Use existing separated elephant artwork; preserve rough hand-drawn aesthetic; improve composition and expressive poses | Approved; inspect actual asset before implementation |
| AUD-012 | Consolidate build scripts, normal default, locked builds, build provenance, repository cleanup and final regression | Approved direction |
| AUD-013 | Prototype architecture accepted; production security not qualified | Initial walkthrough complete |

## Normal USB allowlist

Only `?`, `version`, `eth app status`, `eth wallet status`, `eth wallet address`, `eth sign ...`. Remove ping, stock shell commands, hardware manipulation and diagnostics, USB wallet create/restore/reset/receive entry points. Lifecycle and configuration are physical-device actions. Remove unused handlers from compiled normal firmware, not merely help text. Verify upstream console inventory and compiled behavior. Engineering tools separate, explicitly compiled, no runtime switch. Preserve bounded CRC transport and physical activation/approval. Future authenticated IPC caller/session ownership.

## Ordered remediation

- [x] Phase 1 micro-step: removed `EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED` and its debug-feature-dependent storage guards in `wallet_storage.rs` (commit `88abaf2`). Existing slot bounds, record validation, KWP round-trip verification and readback checks remain. Not yet target-built. Remaining: classify all `debug-tools` gates; normal default; restricted console; audio cleanup; build consolidation and locked provenance. Preserve pinned Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 and pre-#1021 USB patch.
- [ ] Phase 2: preallocate sensitive strings; move unwrap closer to signing only with wallet identity bound to review; consolidate input worker/API and common hold validation, preserve fresh neutral, exact chord, timestamps, debounce, ambiguity, cancellation, independent holds and qualified peripheral ownership; remove feedback stubs and correct logs. Separate launcher logically, not necessarily new process before deadline.
- [ ] Phase 3: BaoBabConn feature-first src/app, shared, features/device, ethereum, contacts, audio, assets, main.js. App wiring only; features own components/composables/lib/stores/pages as needed; device owns serial/protocol/CRC; shared domain-agnostic. No empty directories or gratuitous dependencies. Vue SFCs, retain JS/Vite/viem; Pinia/router only when justified. Remove diagnostic UI; rename npm package baobabconn, title/header BaoBabConn; pin reviewed versions and use npm ci; CSP compatible with precompiled templates; investigate pacing.
- [ ] Phase 4: inspect separated elephant artwork, export packed individual sprites with attachment coordinates and limited e-paper-friendly poses; preserve original artwork; no graphics engine. Preserve display refresh/cleanup policy.
- [ ] Phase 5: trace dependencies before removing historical code; preserve reusable drivers and research in hardware-tests/history; reconcile README, licence, build instructions, security claims and network scope; CI inventory, dependency audits, clean build comparison and final UAT.

Use small reviewable commits. No automatic flashing. Preserve rollback and qualified hardware behavior. If deadline tight, prioritise normal firmware, restricted USB and regression over cosmetic changes.

## Release checks

- [ ] Normal and engineering target builds; Rust and JS tests; npm/cargo vulnerability reports reviewed; lockfiles and exact toolchain recorded.
- [ ] Verify command allowlist and absence of diagnostics; all signing entry points; RLP boundary tests; BIO sample freshness.
- [ ] Verify UF2 magic, RRAM bounds, process inventory, matching kernel/loader ABI, hashes, source cleanliness, flags and build provenance; compare equivalent clean builds. Development signing key is not production authenticity.
- [ ] Physical cold boot, launcher, wallet create/restore/receive/wipe, native ETH/ERC20, exact/unlimited approvals, revoke, swap, cancellation, continuous hold rejection, CRC failure/recovery, full display and haptics, motion sleep/wake, USB disconnect behavior.
- [ ] Final video and submission documentation. Do not report unexecuted tests as passed.

## Production gates and roadmap

Per-app Keystore and IPC authorization, hardware root of trust, authenticated boot and firmware updates, private production signing keys, anti-rollback, debug restrictions, application trust classes, memory/peripheral isolation, recovery policy, TRNG health and min-entropy qualification, forensic erase, side-channel/fault resistance and IPC zeroisation. Malicious firmware compromises the device trust boundary. No real funds until qualified. Multi-board TRNG tests are sanity checks only. Future generic EVM/NFT operations, optional security providers (RPC, local fork, external simulation APIs, verified source, static analysis and AI); all host reports advisory, never automatic authorization. No arbitrary untrusted apps until isolation is established.

## Source references

- [Wallet storage](../../firmware/apps/ethereum/src/wallet_storage.rs), [crypto](../../firmware/apps/ethereum/src/wallet_crypto.rs), [transaction](../../firmware/apps/ethereum/src/transaction.rs), [UI/input](../../firmware/apps/ethereum/src/wallet_ui.rs), [main](../../firmware/apps/ethereum/src/main.rs), [entropy](../../firmware/apps/ethereum/src/entropy.rs).
- [Pinned Xous KWP implementation](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/platform/baosec/store.rs#L317-L378).
- [Storage design](../design/XOUS_UPGRADE_AND_WALLET_STORAGE_SPEC.md), [security model](../SECURITY.md), [hardware research](https://github.com/angyts/baobab-hardware-tests).
- [Client](../../companion/web/src.js), [transfer](../../companion/web/transfer.js), [registry](../../companion/web/contract-registry.js), [honeypot](../../companion/web/honeypot.js), [exporter](../../artwork/export_sprites.py).

Next action: Phase 1, inspect current source and build gates, implement in bounded steps. This document records decisions, not completed remediation.


## AUD-012I — Remote branch retirement and repository hygiene

Owner decision: retain only main; retire all obsolete remote branches. Branch deletion deferred because connected GitHub tooling does not support deleting refs. No branches deleted. Inventory at audit time (14 non-main branches):

- audio/max98357a-rev16-conformance
- bio-i2s-streaming-candidate-2026-12-02
- docs/xous-upgrade-wallet-storage-spec
- feat/trusted-display-mvp
- feat/xous-upgrade-app-keys
- feature/device-developer-signing
- fix/usb-cdc-regression
- perf/bio-epaper-spi
- refactor/component-drivers
- refactor/repository-layout
- research/silicon-diagnostics-2026-12
- verify/epaper-host-tests-2026-11-29
- wallet-storage-spec-migration
- work/bio-audio-sim-first

Before retirement, refresh inventory, compare branch tips against main, identify unique commits and preserve valuable research or rollback references as appropriate. Owner can delete remote refs using git push origin --delete <branch>; never delete main. Branch retirement does not clean the main tree.

Owner also explicitly requests a thorough repository cleanup, beyond build script consolidation. Inventory the entire tracked tree, classify active product code, canonical drivers, build inputs, tests, documentation and obsolete experiments. Trace Cargo modules/features, scripts, CI, imports and documentation references before deleting. Remove dead code, duplicate drivers, obsolete Welcome/diagnostic applications where unused, superseded overlays, native audio remnants, stale generated artifacts and redundant development notes where safe. Preserve original artwork, licence notices, required lockfiles, qualified drivers, rollback evidence and useful research (move standalone experiments to baobab-hardware-tests where appropriate). Do not delete generated sprite source if required by the build. Update references and verify normal/debug builds and tests after cleanup. No blanket deletion based on filenames; report actual removals and remaining dependencies. This is an explicit Phase 5 deliverable, with obvious dead code removable in earlier phases.

## Phase 1 — interactive firmware checkpoint

Commits `d6bc80c`, `d99ef99`, `3151240`: remove remaining retired storage flag reference; enable haptic feedback and interactive wallet/launcher/signing compilation independently of debug-tools. Diagnostic IPC handlers remain feature-gated. Info logging retained because signed transaction delivery currently depends on it. Normal console overlay and default build switch remain pending. Source only; no compilation or physical tests executed. Do not flash this intermediate checkpoint.

## Phase 1 — restricted console source checkpoint

`9e25b55` separates public address query from physical wallet UI; `9b894fb` adds console-normal.rs with approved allowlist and existing CRC/chunk protocol. Inspected pinned upstream cmds.rs and ver.rs. New dispatcher is not yet integrated into build; verify upstream integration interface, browser address parsing and target compilation. Legacy patch remains active. No tests or flashing performed. Next: guarded overlay installer, normal defaults, build verification. Do not flash intermediate source.

## Phase 1 — normal build integration checkpoint

Commits `fee5717`, `1e41ce0`, `03a49f4`, `706338f`: guarded installer accepts exact normal overlay and installs it for profile 0; Cargo and both signer scripts default to normal; signer cargo build uses --locked; incremental platform cache includes normal console source. Legacy replacement chain remains for engineering profile and migration; full upstream lock enforcement and build consolidation pending. No compilation or physical testing executed. Owner should run host tests and normal target build, without flashing; inspect compiler output, inventory and hashes. Explicit engineering profile BAOBAB_DEBUG_TOOLS=1. Pinned Xous and USB workaround unchanged.

## Normal firmware UAT — 12 December
Owner reports normal firmware working after build and physical UAT request. Individual case transcripts not supplied; record as aggregate owner-reported pass, not independently verified per-case evidence. Preserve working candidate before further changes. Next: native audio and build cleanup.

## Feedback cleanup checkpoint

`74a0205` removes inert reset speech/vibration calls without changing three-stage approval or final risk haptics. `982d4ca` deletes unused native speech and feedback stubs and misleading playback logs; preserves nonblocking haptic mailbox. No files deleted, no new tests executed. Browser audio untouched. Native audio inventory and build consolidation remain pending.

## Phase 1 — build consolidation checkpoint

`7deabc3` adds --clean and --debug to canonical signer build, retains historical flags, locks direct packaging cargo run calls, records toolchain, lockfile and overlay hashes, cache key and working-tree status. `a18f156` replaces duplicated build-clean.sh with a four-line wrapper. --clean forces platform rebuild, not cargo clean. Upstream xtask internal dependency locking remains unverified. No tests or target compilation performed for these commits. Preserve owner-confirmed working firmware; next simplify console installer and audit remaining native audio references.

## Build verification checkpoint

`762a8cf` adds forbidden normal console ELF string checks and upstream Cargo.lock to platform cache key. These are supplementary checks, not proof of handler absence. No tests executed; no files deleted. Legacy console patch chain remains pending; preserve exact migration guards and known-good engineering profile when replacing it.

## Console installer simplification checkpoint

`d627a4d` materializes engineering console source by replaying historical replacement expressions; `e8b96a6` replaces chain with guarded source selection; `9c30751` hashes both console sources. Exact upstream blob guard and tracked-change guard retained. Older intermediate generated console variants are no longer accepted; use a fresh pinned signer worktree if guard rejects, never overwrite local changes. Engineering source equivalence not independently verified byte-for-byte with Python; both profiles need compilation. No tests executed or files deleted. Remaining audio inventory, upstream xtask locking and final regression pending.

## Phase 1 — residual audio and dependency checkpoint

`8e6ea72` declares optional debug-boot feature for shared driver traces; default remains empty. `6452dce` rejects upstream Cargo.lock drift during xtask platform build (not equivalent to passing --locked to every internal Cargo invocation). Audio inventory: no dedicated native audio driver or audio dependency in active Ethereum package; remaining birdsong paths in obsolete Welcome/overlay and browser diagnostics deferred to their approved removal phases. Historical research retained. No files deleted or tests executed. Next: consolidated normal and engineering regression builds; preserve current working artifacts outside target first. Do not flash until hashes and installed platform compatibility verified.

## Phase 1 regression checkpoint

Owner reported 20/20 host tests passed, then target syntax failure in reset array corrected by `1d20454`. Owner subsequently reports successful build, flash and working firmware. Aggregate owner report only; engineering profile rebuild and individual regression transcripts not confirmed. Proceed to Phase 2 while retaining rollback artifacts.

## Phase 2 — recovery allocation checkpoint

`9faa6ae` preallocates four zeroizing recovery display rows, 24 bytes each (two numbered English BIP39 words at 12 bytes each). Existing cleanup and approval logic unchanged. No files deleted or tests executed for this change. Next: shorten signing entropy lifetime while preserving wallet identity binding; review creation readback against generated address. Phase 1 aggregate owner regression recorded in `4f5aecf` / `ee5da10`; engineering rebuild not separately confirmed.

## Phase 2 — wallet identity and entropy lifetime checkpoint

`9fa2786` derives public address before physical review in a short zeroizing scope, reloads entropy after approval, compares derived identity and signs only on match. Creation retains generated public address, drops wallet object after save, and compares reloaded address before success. Existing transaction review and authorization untouched. No files deleted or tests executed. Target compilation and signing/creation regression, including mismatch rejection, pending. Next: standardize input semantics and inspect duplicate scanners.

## Phase 2 — input semantics checkpoint

`4d4d1f4` removes tactile navigation aliases from Ethereum tile menu, wallet submenu and idle settings. Joystick directions navigate; centre selects; upper-left submenu back remains contextual. Inspected RecoveryInput: one BIO scanner worker feeds raw samples and strict/keyboard events; diagnostic consumers use cached raw state. Existing CPU matrix module and diagnostic debounce consumers require further dependency review. No changes to approval timing, scanner or queue in this commit. No tests executed or files deleted. Remaining: update UI hints, standardize recovery/review controls, extract scanner API and separate launcher.

## Phase 2 — physical input extraction

`442dfbc` atomically extracts RecoveryInput as PhysicalInput in physical_input.rs, updates main and wallet UI consumers, and passes keyboard movement policy as a callback. Scanner, timing and queue algorithms retained. Transitional crate-visible fields remain; next encapsulate sample/event access and remove keyboard-specific consumption from input owner where practical. No files deleted, compilation or physical tests executed. Target regression required before flashing.

## Phase 2 — input encapsulation

`b47ca3a` makes scanner fields private and exposes stopped(), pop_event(), raw_sample(), last_event_ms() accessors. Wallet consumers no longer directly access synchronization primitives. Queue lock failure in transaction review now rejects rather than panics. Existing timing and gesture checks retained. No tests executed or files deleted. Target compilation and physical regression pending; remaining keyboard policy separation, control hints and launcher extraction.

## Phase 2 — keyboard policy separation

`34754d1` moves keyboard event interpretation and cursor movement into wallet_ui.rs; physical_input.rs exposes generic atomic matching-event drain and event timestamp recording. Existing FIFO boundaries and strict-event filtering retained by source inspection; poisoned queue rejects. No files deleted or tests executed. Next: launcher extraction, remaining control hints and consolidated target regression.

## Phase 2 — launcher animation extraction

`1366b3c` moves elephant pose and animation state to launcher.rs and corrects inactivity settings navigation hint. Foreground event loop and signing activation policy remain in main.rs. No files deleted or tests executed. Next: consolidated target regression before further control or launcher changes; verify recovery, signing, cancellation and haptics. Remaining control standardization and full launcher separation not complete.

## Phase 3 — BaoBabConn initial checkpoint

Phase 2 target compiler errors corrected in `adbd9e8`; owner reports flashed successfully and physical testing in progress, not yet final UAT pass. `18232e6` renames browser package/title to BaoBabConn and pins Vue/Vite to existing lockfile versions; viem unchanged. No dependency upgrades, files deleted or tests executed. Next: precompiled SFC and feature-first source migration; preserve USB pacing and transaction protocol. Vulnerability review pending.

## Phase 3 — feature-first source migration

`8c6cc4b` moves existing companion JS modules, tests and stylesheet into src/app, src/assets and src/features/{device,ethereum,contacts}, updates relative imports and HTML entry point. Old flat paths removed as moves, not functionality deletion. Legacy Vue root remains transitional; SFC compilation, audio extraction, diagnostics removal and CSP pending. No tests executed. Check README/dev script references to old paths. Firmware unchanged; owner Phase 2 UAT ongoing.

## Phase 3 — root SFC checkpoint

`d627fd9` replaces legacy-app.js with App.vue and a runtime-only Vue entry point; adds minimal Vite transform using existing vue/compiler-sfc for conventional script/template components. No new dependencies. Custom transform is intentionally limited and untested; prefer standard Vue plugin if broader SFC support becomes necessary. Existing USB and transaction logic retained. No tests executed. Next: npm ci, npm test, npm run build; then remove legacy diagnostics and extract feature composables. Firmware unchanged.

## Phase 3 — browser diagnostic removal

Owner reports prior SFC build/test worked without issues (aggregate report). `d888e6a` removes raw command UI, serial log export and birdsong UI/oscillator/request handling from App.vue; preserves speech and signing pacing. Connection errors surfaced in UI. Development-only debug panel and legacy protocol helpers remain pending review. No files deleted or tests executed for latest change. Firmware unchanged. Next extract device and speech features, remove obsolete protocol helpers and harden CSP.

## Phase 3 — serial transport extraction

Owner reports previous diagnostic removal working without issues. `8eef6a4` extracts Web Serial lifecycle, framing and paced writes into src/features/device/serial.js; application retains transaction policy and line interpretation. Existing 8-byte/40-ms pacing preserved. No files deleted or tests executed for this commit. Browser connection/reconnection and signing regression pending. Firmware unchanged.

## Phase 3 — speech and protocol cleanup

Owner reports previous serial extraction working without issues. `ca66acd` moves review speech into features/audio/speech.js and removes obsolete birdsong parsing/result formatting, replacing obsolete tests with rejection coverage. Recipient readout remains in App.vue. No files deleted, dependencies added or tests executed for latest change. Firmware unchanged. Next extract remaining speech and UI components, CSP and vulnerability review.

## Phase 3 — speech extraction completion

Owner reports previous audio/protocol batch working without issues. `450d841` centralizes recipient readout and speech cancellation in features/audio/speech.js, preserving local voice selection and readout rate; adds visual fallback on readout failure. No files deleted or tests executed for latest commit. Firmware unchanged. Next extract feature UI components and review CSP/dependencies.

## Phase 3 — device connection component

Owner reports prior speech extraction working without issues. `180cac3` extracts DeviceConnection.vue with explicit props and connect/disconnect events; transport and transaction logic unchanged. No files deleted or tests executed for latest change. Verify SFC component rendering and connection events. Next wallet balance panel extraction. Firmware unchanged.

## Phase 3 — wallet balance component

Owner reports previous device component working without issues. `96efdc1` extracts WalletBalance.vue with props and events; parent retains network/RPC changes and review invalidation. No files deleted, dependencies added or tests executed for latest commit. Verify network switching, RPC editing, address retrieval and balance refresh. Firmware unchanged. Next contacts and transaction panels.

## Phase 3 — contacts component

Owner reports wallet balance component working without issues. `a6282fb` extracts ContactsPanel.vue, separates contacts and transaction panels, retains chain filtering, storage keys and parent review invalidation. No files deleted or tests executed for latest change. Verify contact add/remove/select and network switching. Firmware unchanged. Next transaction and simulation panels, CSP and dependency review.

## Phase 3 — transaction panel extraction

Owner reports contacts component working without issues. `f5ebaf4` extracts TransactionPanel.vue with explicit props and events; parent retains transaction state, field-change review invalidation, asset-change operation reset and signing/broadcast policy. No files deleted, dependencies added or tests executed for latest change. Verify all field edits, review steps, speech, signing and broadcast. Firmware unchanged. Next contract/simulation panels and CSP/dependency review.

## Phase 3 — contract and simulation panel extraction

Owner reports previous transaction panel working without issues. `e589d78` extracts ContractsPanel, SwapPanel, GuardianPanel and HoneypotPanel with props/events. Existing domain algorithms retained; numeric input event behavior and component bindings need regression verification. No files deleted, dependencies added or tests executed for latest commit. Firmware unchanged. Next CSP, vulnerability review and final browser regression.

## Phase 3 — production CSP

Owner reports prior contract/swap/simulation panel extraction working without issues. `47ec6f1` adds production HTML CSP and preview security headers; no unsafe-eval or inline scripts, HTTPS RPC and loopback HTTP retained, inline CSS temporarily allowed. Production hosting must supply frame-ancestors and other HTTP headers independently. No files deleted or tests executed. Run npm ci, npm test, npm run build, npm audit and production preview UAT. Dependency vulnerability review pending actual audit output. Firmware unchanged.

## Phase 4 — original artwork extraction

Owner reports production browser regression working; npm audit output not supplied, vulnerability review remains pending. Inspected actual 1536x1024 elephant breakdown PNG. `2a2c341` adds Pillow-based artwork-only crop exporter for eleven original part cells, thresholding to transparent black ink. Crop coordinates chosen visually and not executed or verified; generated PNGs and packed sprite integration pending. No firmware changes or files deleted. Next run exporter, inspect crops and compose fixed-coordinate poses.

## Phase 5 — initial repository cleanup

Owner explicitly skipped Phase 4 because artwork already redone. `c9b29ea` removes unused crop exporter introduced in `2a2c341`; artwork and renderer untouched. Inventory confirms Ethereum directly depends on services/system (baobab-system-core); retain it and trace API dependencies. Welcome, welcome-device, system-device and old overlay are removal candidates pending CI/script references and preservation of useful tests/research. No tests executed. Browser audit output still outstanding.

## Phase 5 — obsolete firmware retirement

`42510c0` removes 31 files: Welcome and Welcome-device packages, standalone system-device service, historical console overlay and old Welcome CI. Root workspace/lock remove Welcome; new firmware host-test workflow covers retained core/API and Ethereum. Shared core and API retained, current signer and artwork untouched. Previous source/tests recoverable from parent `743559ef346fe6629b7128b68b4ab4e5bea998fe`; useful legacy tests have not yet been ported or archived separately. No tests executed by assistant; target CI replacement and historical documentation references pending. Next inspect remaining drivers/scripts and preserve useful research before further deletion.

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
