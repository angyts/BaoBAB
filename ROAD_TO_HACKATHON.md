
## Hackathon submission freeze — 12 December 2026

Owner reports proceeding with submission. Freeze feature development; only release-blocking fixes with explicit owner approval. Source checkpoint before this documentation-only commit: 20d26490f9d26e014c4a08084122a0349ad10932. Prior owner-reported working firmware and companion checkpoints are recorded below/in the audit history. Final build hashes, detailed final UAT and npm audit output have not been supplied in this conversation; do not claim final qualification. Artwork completed separately by owner direction. Outstanding: engineering-profile regression, remaining resource/documentation review, obsolete remote branch cleanup, dependency vulnerability review and production security requirements. Preserve known-good firmware and use disposable testnet assets only. Submission acceptance is not yet confirmed.

---
# Release candidate checklist — 12 December 2026

Current execution checklist; historical checkpoints below are evidence, not current instructions. Submission deadline December 15, 9pm ET.

- [ ] Preserve known-good UF2 bundle, hashes and installed kernel/loader compatibility.
- [ ] Run cargo test --locked --workspace and Ethereum host tests.
- [ ] Build normal firmware; verify process inventory, RRAM bounds and SHA256SUMS.
- [ ] Run npm ci, npm test, npm run build and npm audit in companion/web.
- [ ] Review vulnerability output before dependency changes.
- [ ] Verify production preview and physical testnet signing, cancellation, repeated approval, sleep/wake and wallet identity.
- [ ] Record exact release commit and owner UAT results.
- [ ] Review public repository access, license, build instructions and 2–3 minute physical demonstration video.
- [ ] Remove obsolete remote branches after checking their names and preserving any unique work; connected tools do not expose ref deletion.
- [ ] Submit hackathon entry.

No production security claim or real funds. Major feature changes frozen unless needed to resolve a defect. Remaining resource and documentation review, engineering profile regression and production security requirements remain open.

---

# Road to hackathon — BaoBAB Ethereum signer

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


Checkpoint: 9 December 2026, 01:27 Singapore time. Submission target: 15 December 2026. This is the immediate execution plan, superseding the paused Welcome migration for the hackathon only. Read AGENTS.md, docs/SECURITY.md, docs/ENGINEERING_GUIDELINES.md and HANDOFF.md. Preserve their safety rules and historical evidence. No production wallet claims, real keys or funds.

## Deadline amendment — 9 December

Owner must submit by the night of December 12 (Singapore time), ahead of travel. Dec 9 debug/buttons/display; Dec 10 TRNG and crypto; Dec 11 native ETH signing and physical approval; Dec 12 final UAT, video and submission. Defer persistence and mnemonic if necessary. Time-box debug work to 30 minutes.

Reuse candidates to inspect before implementing crypto: https://github.com/ethereum/ethereum-app (Xous DC34 signer, QR transport; upstream warns not human-audited), https://ethglobal.com/showcase/railbao-1gz22 (Dabao Xous Ethereum signer with WebHID). Check exact source, licence, dependencies, target compatibility, footprint and security assumptions before copying. Prefer existing Xous entropy and keystore APIs, reviewed crypto libraries, and portable transaction parsing. Do not replace working USB/IPC or upgrade kernel just to reuse an app. Preserve attribution and hackathon originality. No irreversible counter or provisioning changes.

## 0. What actually works tonight

Owner physical UAT after 4bfdda6:
```
[serial] connected
eth ping
[console] eth ping
pong
```
Earlier stock console + Ethereum heartbeat also physically worked. Two detached processes: upstream Dabao console with a minimal verified ping overlay, and baobab-ethereum. Xous kernel revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9. No Welcome or separate System process. The console forwards a scalar IPC request and Ethereum replies; the console prints pong. This is not yet a signer or proof of key isolation.

Earlier single-process images flashed and enumerated but had no visible response. The direct USB IPC probe compiled but did not respond physically; root cause unknown. The full USB client pulled unsupported registry getrandom 0.2.17; the pinned patch offered 0.2.12 and was unused. Do not resume that investigation now. Three detached processes previously failed even with a minimal third probe; cause unknown. Preserve those experiments.

RRAM allocation: 0x602ffd00 through exclusive 0x603da000, 872.75 KiB including signature. Earlier one-process heartbeat image 96.75 KiB; direct USB probe 100.75 KiB. Earlier full diagnostic image 704.75 KiB. Current two-process footprint not supplied; measure next build, do not extrapolate as fact. SRAM headroom unknown.

## 1. Working rules and rollback

- One coherent small change per commit; owner compiles and tests before next hardware change. No repeated acknowledgement-only turns. If blocked, state exact error and next action.
- Preserve the current working apps.uf2, matching kernel/loader, inventory, SHA256SUMS and BUILD-INFO outside target/ before rebuilding. Record actual commit and lockfile. Do not commit keys or binaries. Commit the generated Cargo.lock after successful dependency resolution.
- Build from firmware/apps/ethereum: git pull --rebase origin main; bash build-clean.sh. Candidate under target/signer-candidate. Verify checksums, inventory, RRAM bounds, pinned source, installed kernel compatibility and rollback before apps-only flashing. Never reflash identical loader or change boot0/boot1/fuses/counters.
- Record installed payload bytes and peak SRAM where supported, not just ELF file size. Keep at least 64 KiB RRAM headroom as a provisional engineering target, not a proven runtime margin.
- Reuse canonical drivers under firmware/drivers and existing qualified implementations. Do not copy divergent drivers. No raw MMIO in ordinary apps. Maintain exclusive peripheral ownership. With only two detached processes, propose console as trusted peripheral owner using mediated HAL and Ethereum as workflow/signing process. This is a temporary architecture change from separate system/crypto services; explicitly document trust limitations. Audit stock console commands for competing access and remove or disable before signing. No host command may synthesize physical approval.
- No feature creep: no Welcome, BIO acceleration, native audio, launcher, Bitcoin, FIDO, password manager, SD or kernel refactor before submission.

## 2. Next micro-step: compile-time diagnostics

Owner explicitly requests global build-time debug controls now. Implement next session, not in this final documentation checkpoint: Cargo feature debug-tools (default on for development), cfg-gate optional startup/info diagnostics and ping opcode; keep essential error handling and security checks unconditional. Coordinate console overlay and Ethereum feature selection using one build script setting (e.g. BAOBAB_DEBUG_TOOLS=0/1). Both sides must agree; release must omit ping handler and console ping command, not merely hide it. Preserve verified overlay upgrade/downgrade checks; never overwrite unknown local edits. Separate debug and release artifacts and record profile. Keep log backend if needed for errors; runtime log level is not compile-time elimination. Test debug ping, release absence, both target builds, image sizes and release functional transport. Do not disable physical approval, chain checks, parsing or entropy checks in either profile. Debug commands must never reveal secrets or sign arbitrary data. Existing ping blocking call has no timeout; design bounded failure handling before signing. Verify connection lifecycle and avoid leaking repeated connections.

## 3. Button matrix — first peripheral

Dec 9 owner UAT: debug profile eth ping passed; raw matrix diagnostic after 6c9b8bd worked except bottom-right, previously intermittent. Exclude bottom-right from navigation/approval; any unexpected or ambiguous input cancels pending approval. Exact fault cause unknown. No-debug profile not physically tested. Current raw scanner is owned by Ethereum through mediated HAL; do not instantiate a second scanner. Debounced approval remains unimplemented.

Reuse canonical scanner and previous resident input implementation. Read docs/design and AGENTS pin rules: PB5/PB1 rows, PC12/PC9/PC7/PC1/PB14 columns, 1 ms settle, 20 ms debounce. Confirm exact source and HAL access. One scanner only; no duplicate console/driver ownership. Start with explicit debug read-only command, no boot hardware tests. Verify raw neutral, all nine actions, press/release, held key, ambiguous multi-key rejection, stale events, queue overflow and cancellation. Preserve physical confirmation separate from host commands. Later implement trusted approval event bound to pending request, fresh press after display completion, neutral before arming, reject on ambiguity/reset/timeout. No auto-approval.

## 4. E-paper — second peripheral

Reuse qualified GPIO/IOX path, not experimental BIO. Read docs/design/EPAPER_HANDOFF.md, EPAPER_RUST_API.md and AGENTS. Blue V1.5 PC2 SDA, PC0 SCK, PC3 CS, PB2 DC, PB3 RESET, PB4 BUSY active high. PC1 is not MOSI. Native 122x250, 16-byte stride, 4000-byte planes, landscape 250x122, MSB-first white padding. Preserve reset/BUSY timing, F7 dual-plane base, FC same-region rewrite, five-partial budget and 180s normal cooldown. First display static BaoBAB Ethereum / Sepolia testnet. Then bounded frame IPC and review screens. Verify cold boot, actual visible pixels, button navigation, BUSY timeout, refresh budget and cancellation. Do not arm approval until required review pages are successfully displayed. E-paper retains pigment on power loss; never show mnemonic in demo recordings; do not claim secure erase on power loss. Keep rendering small; no fonts beyond necessary glyphs.

## 5. TRNG and cryptography foundations

Inspect pinned HAL/TRNG service and prior integrity.rs tests. Use conditioned manufacturer-supported entropy via authorized IPC; no raw registers, no fake entropy, no host fallback. Verify exact API, availability, error handling, bounded reads and failure behavior; do not print random words. Statistical smoke tests do not establish entropy quality. Verify Keccak-256 (not SHA3-256) and secp256k1 using reviewed small libraries and independent known-answer vectors. Prefer deterministic ECDSA RFC6979, low-s normalization and correct recovery parity. Test public key/address derivation and signature verification on host using independent viem/Foundry tooling. First use a documented public disposable fixture key for offline known-answer tests only; never fund it or treat it as secret. Do not expose an arbitrary hash-signing command. Test fixtures may be compiled only into explicit diagnostic/test builds. Actual transaction signing always requires physical approval and Sepolia restriction.

## 6. Wallet generation and persistence — staged, optional for deadline

Owner wants mnemonic generation and seed storage. Separate entropy, mnemonic, seed, derived key and persistent storage:
- BIP39: 128 bits entropy -> 12 words (or 256 -> 24), checksum from SHA-256, reviewed English wordlist. BIP39 seed is 64 bytes derived with PBKDF2-HMAC-SHA512, 2048 iterations, NFKD normalization; do not invent format. BIP32/BIP44 Ethereum path m/44'/60'/0'/0/0. Verify standard vectors and memory footprint before integration.
- Generate disposable wallet entropy on device, derive address and expose only public address. Never log or transmit mnemonic/private key. If recovery words are shown, require explicit local action, page review and secure cleanup; no video/screenshots. E-paper persistence is a risk. Zeroize secret buffers where supported; no claim of perfect erasure.
- First successful real Sepolia demo can use an ephemeral device-generated key in RAM; keep power on, fund only with testnet ETH. Reset loses wallet. Clearly label this limitation.
- Persistent seed storage is optional and only after reviewing exact pinned keystore, access control, authenticated storage, device key derivation, update boundaries, power-loss atomicity, rollback and erase behavior. No plaintext RRAM, no deprecated key slots, no ad hoc encryption. Test with disposable data, reboot recovery and interrupted writes. If not qualified, defer persistence rather than fake it.
- Hardware monotonic/security counters are not Ethereum nonces or wallet creation counters. Determine exact counter, documented semantics, provisioning state, irreversible effects and recovery before proposing use. Do not increment even once for this hackathon without separate explicit owner approval and verified manufacturer guidance. Do not change fuses or boot security state. A wallet does not inherently require a hardware counter to generate or save a seed.

## 7. Transaction signing vertical slice (critical path)

Implement portable lib.rs/modules only as needed, host tests first. Use bounded versioned protocol over existing console transport. Do not accept secrets in console, log raw sensitive payloads or retain them in shell history. Define maximum frame size, request ID, exact lengths, error codes, cancellation and timeout. Verify IPC memory-message lend/move semantics before use; scalar messages are not suitable for entire transactions. Audit console trust, restrict signing IPC and require local confirmation. Keep one pending request, immutable approved bytes/hash, no host substitution. On disconnect/reset/reject/timeout/parse error clear pending state; no signature.

Start with EIP-1559 type 0x02 native ETH transfer on Sepolia (chain ID 11155111), empty calldata and empty access list; reject contract creation, unknown types, noncanonical RLP, oversized integers, trailing bytes, unsupported fields and wrong chain. Parse exact unsigned bytes, calculate Keccak signing hash locally, show full recipient, amount, chain, nonce, gas limit and maximum fee using exact integers; handle overflow. Require fresh physical approval after complete display. Return signature or signed transaction only for approved bytes. Verify recovered sender and signed payload independently on Mac; broadcast only to verified Sepolia RPC. Test rejection, wrong chain, malformed RLP, mismatched host description, stale approval, duplicate request, disconnect, timeout and reset. No mainnet, blind signing or arbitrary hash signing.

Then add ERC-20 approve and transfer only if time. Strict selector and length checks, canonical ABI words, contract address, spender/recipient and raw amount; token decimals/symbols are untrusted unless verified. Detect uint256 max allowance and display warning; unknown contracts/operations fail closed. Browser simulation is advisory, never overrides device-derived facts. Add browser companion Web Serial integration, viem verification, optional Anvil simulation and browser speech. No native audio.

## 8. Time-boxed calendar (Singapore time)

Dec 9: debug profile, button matrix, static display. If blocked, keep working IPC baseline and use known qualified driver paths; no third process.
Dec 10: TRNG API, crypto vectors, ephemeral address generation. Start transaction parser in parallel only if manageable.
Dec 11: native ETH review, physical approval and independently verified signature. This is the go/no-go milestone.
Dec 12: Sepolia broadcast, negative tests, browser integration; ERC-20 approve only after native ETH works.
Dec 13: integration and defensive warning demo; feature freeze. Mnemonic/persistence only if all critical gates already pass.
Dec 14: record demo, write-up, build instructions, licences, limitations, backup. Dec 15 submission buffer. Verify actual deadline timezone.
Fallback: native ETH only, ephemeral key, no simulation if unavailable; never omit physical approval or chain validation. If signing cannot be qualified, demonstrate actual IPC/display/crypto test results honestly rather than claim a wallet.

## 9. Rust learning notes

See comments in firmware/apps/ethereum/src/main.rs and Cargo.toml. IPC = inter-process communication. A message envelope contains sender token and body. BlockingScalar contains opcode/id and four machine-word arguments (32-bit on RV32). Scalar means one numeric value; not a string. Console parses eth ping in console-ping.py overlay, sends opcode 0 with four zeros; Ethereum replies scalar 1, console converts to pong. Kernel routes messages; names service discovers endpoint. Blocking sender waits for reply, nonblocking sender does not; never reply to nonblocking messages. Memory messages map buffers with explicit ownership/lifetime rules; verify pinned API before implementing. The sender token is not automatically proof of authorization. The current endpoint is open and ping is harmless; signing requires stricter policy. cfg is compile-time selection, unlike runtime if; ordinary comments do not occupy firmware payload. Cargo features can remove diagnostics but must not alter security guarantees. Debug metadata and logging are distinct. Keep asking questions in source comments.

## 10. Resume checklist

- [x] Stock console + Ethereum heartbeat physically observed.
- [x] Console -> Ethereum scalar ping -> pong physically observed.
- [ ] Archive matching working firmware and measure two-process footprint.
- [ ] Implement coordinated debug profile and test both variants.
- [ ] Buttons, then display, then TRNG.
- [ ] Crypto vectors and ephemeral wallet.
- [ ] Native ETH parse/review/approve/sign and independent verification.
- [ ] Sepolia broadcast and negative tests.
- [ ] Optional ERC-20 warnings, mnemonic, qualified persistence.
- [ ] Submission.

This checkpoint changes documentation and explanatory comments only. Debug feature implementation and all future milestones are not yet completed. No hardware counter changes authorized.
