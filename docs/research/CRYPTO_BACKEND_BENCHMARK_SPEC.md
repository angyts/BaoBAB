# BaoBAB cryptographic backend qualification specification

## 2026-12-10 SGT — physical crypto checkpoint and binding requirements
Supersedes earlier accelerator availability assessments, not wallet security gates. Evidence: [physical checkpoint](https://github.com/angyts/baobab-hardware-tests/blob/4a492dee4ec2b32b7a38c5c410a59f8173a7fde7/crypto/2026-12-09/PHYSICAL_CHECKPOINT.md), experimental build d9edecd, Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with pre-#1021 USB rollback.
- Software RustCrypto remains default. CPU AES and SCE are explicit selectable backends for comparative testing; never silently substitute software when measuring hardware. CPU AES compiled in latest image, not timed in latest session.
- SCE Keccak public fixtures and eight sizes physically passed; median 0.138 ms for 3 bytes, 4.328 ms for 4096 bytes. Exact Ethereum Keccak padding, not SHA3 padding.
- Original CrossBar PKE C driver compiled, linked and executed cache workaround; preflight mode=0 clocks=0x1f busy=0 done=8 errors=0. Returned rc=-1 stage=1 status=0x8 before ECC initialization. No PKE arithmetic or ECDSA qualification. Preserve original manufacturer algorithms and audit platform adaptations against upstream Xous primordial/sce_rsa.rs. Do not enable for wallet secrets.
- One trusted HAL owner serializes shared SCE RAM and engines; kernel retains TRNG. No global reset, security downgrade, external DMA, boot/fuse/counter changes. Bounded waits, quarantine on failure, public fixtures only, no secret or keystroke logging. Mapping success is not proof of ownership.
- Require independent KATs, full-width ECC, field/order multiply and inverse, then ECDSA sign/verify/recover and negative cases, side-channel review, memory cleanup, authorization and entropy/storage gates before secret use. Record median/p95/max/raw samples, distinguish end-to-end from primitive latency. Add short/full modes and cancellation; disconnect is not cancellation.
- Next: decode FR 0x8, audit cache workaround/MIMMCR, register acknowledgements, RAM bounds and ownership; restore TRNG diagnostic (missing in latest console). Preserve verified USB rollback and matching loader. No more physical tests tonight. Restore known-good signer images before resuming signer UAT if experimental images remain installed.

---

2026-12-09. Owner-approved native SCE core feature. Research/design only. Companion to [hardware crypto findings](BAOCHIP_HARDWARE_CRYPTO_FINDINGS.md). Deadline night Dec 12 SGT; report risk rather than silently dropping SCE.

## 1. Scope and immediate safety
While Xous migration compiles, use existing installed firmware for non-mutating diagnostics. Do not flash, reset, change counters, provision, alter bootloader, edit migration workspace or share its build output. Coordinate exclusive serial access with owner. Record actual installed revision if available; otherwise label unknown, do not infer from main. Existing eth crypto test and eth trng test are known historical commands; discover help and exact installed source before assuming others. Existing test reports 1 ms empty Keccak and 106 ms combined curve test; not isolated latency. Repeat existing test 10 times if available, record raw output, no new build required. If installed firmware unavailable, stop physical work and prepare host vectors. New benchmark firmware requires separate worktree/checkout, separate target directory and owner approval before flash; do not disrupt migration. Prefer standalone benchmark source/results in angyts/baobab-hardware-tests; no BaoBAB firmware edits during research. Never use real secrets/funds.

## 2. Backend contract
Software = ordinary CPU RustCrypto reference, verified no specialized crypto instructions for measured operation. CpuCrypto = verified RISC-V crypto ISA instructions, no SCE peripheral. Sce = dedicated Baochip engine via authorized exclusive owner. Per-algorithm capability matrix; unsupported distinct from unavailable/fail. Hybrid profile allowed; report actual backend per operation. No silent fallback. Software reference retained. CPU AES zkn source confirmed; SHA ISA support unverified; no assumed CPU-specific Keccak/ECC backend. SCE Keccak and secp256k1 are core objectives; manufacturer Daric SDK provides reusable drivers, physical compatibility and Xous access unqualified.

## 3. Workloads and independent correctness
All fixtures public and never funded. Record vector source/version, full expected result and pass/fail; do not log secret material. Use full known-answer comparisons, not merely roundtrips.
| Operation | Inputs/tests |
|---|---|
| SHA256 | empty, abc, 55/56/63/64/65 bytes, 256/1024/4096 bytes |
| SHA512 | empty, abc, 111/112/127/128/129 bytes, 256/1024/4096 bytes |
| Keccak256 | empty, abc, 135/136/137, 256/1024/4096 bytes; distinguish SHA3 |
| Keccak permutation | full 200-byte zero and nonzero state against independent reference |
| HMAC256/512 | RFC4231, short and long keys, multi-block |
| PBKDF2-HMAC512 | BIP39 official vector, 2048 iterations |
| secp256k1 public key | scalar 1, 2, n-1, independent public vectors; reject zero/n |
| modular arithmetic | field p and scalar n, boundary cases, inversion zero rejected |
| ECDSA | independent deterministic r/s/parity vector, verify/recover separately, reject invalid/high-s per Ethereum policy |
| Address | known public key/address, full 20-byte comparison |
| AES128/256 | NIST block KAT, optional CPU backend proof |
| BIP32/BIP39 | official vectors, derivation and checksum separately |
Sources: https://www.rfc-editor.org/rfc/rfc4231 ; https://www.rfc-editor.org/rfc/rfc6979 ; https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki ; https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki ; https://github.com/C2SP/wycheproof ; https://csrc.nist.gov/projects/cryptographic-algorithm-validation-program . Independent reference may be host library with pinned version; avoid comparing implementation to itself.

## 4. Measurement protocol
Record board, installed loader/kernel/HAL/app hashes where known, source revision, Cargo.lock hash, compiler version, target ISA/features, optimization/LTO, clocks, timer resolution, power supply, debug state and concurrent load. Keep identical inputs and build settings except backend. Run 5 warmups, then 30 timed batches per operation; cold initialization separately (do not reset device without approval). Choose batch size to exceed timer resolution by at least 100x where practical, bound duration, consume outputs with black_box or equivalent and check outside timing. Report batch size, total elapsed, per-op median/p95/max, throughput for hashes, raw samples and failures. No logging inside timing loop. Include empty IPC baseline and SCE setup/transfer/compute/return timing where instrumentation supports it. Do not subtract unrelated medians as exact accelerator time. Compare end-to-end application latency first. No fabricated sub-ms precision. Measure RRAM via actual UF2 address ranges and ELF sections, separate builds per backend, peak SRAM/stack using supported instrumentation, energy via external measured voltage/current integral; unavailable metrics explicitly N/A. Keep hardware clocks identical or report differences. Run concurrent TRNG/display/USB regression after isolated tests, never during initial baseline.

## 5. Evidence of backend utilization
Software: inspect final linked ELF disassembly and dependency resolution for actual measured functions, not just manifest; no crypto-specific opcodes or SCE calls for reference path. CPU: inspect linked instructions (e.g. aes32esi for AES), verify ISA support and execution via public KAT; no SCE calls. SCE: trusted owner reports operation-specific submit/completion/error/timeout deltas, observes fresh completion after start, verifies output from hardware path, no software fallback; correlate with public KAT. Counters alone not proof; source/disassembly and hardware completion evidence together. Never deliberately disable/reset shared SCE or TRNG to prove backend. No raw MMIO from ordinary app, no global resets/security-mode changes, no arbitrary DMA addresses. Use existing authorized HAL owner or request owner decision if none. No secrets until correctness, isolation and cleanup gates pass.

## 6. Proposed diagnostic interface (not implemented)
eth crypto capabilities
eth crypto test software|cpu|sce|all
eth crypto bench software|cpu|sce|all
Each command only fixed public fixtures, bounded operations, no arbitrary hash signing. Report requested/actual backend, operation, vector ID, status, iterations, elapsed, timer resolution, hardware counter deltas where applicable. No raw keys, entropy, nonce or intermediate secret dumps. Keep debug-only. Preserve existing eth crypto test compatibility.

## 7. Execution gates
A: Existing firmware read-only diagnostic repeat and raw log capture; no new build.
B: Post-migration repeat A; add isolated per-op software tests in separate approved experiment, CPU ISA probe and KAT, record exact binary. If unsupported, mark explicitly.
C: SCE authorized owner, read-only capability inventory, vendor full-state Keccak KAT, scalar multiplication and modular arithmetic KAT, deterministic ECDSA/recovery, SHA2/HMAC, combined regression. Compare exact output before speed. SCE driver reuse from CrossBar Daric SDK; audit global reset, stale arithmetic state, endian, DMA, timeouts, debug logs, modular reduction and recovery. Do not copy ARM startup or unreviewed signer. No secret tests or persistence until approved.
D: Publish raw logs and README with date, source revision, method, results and limitations to hardware-tests repository. No migration branch changes. Owner performs physical commands; agent cannot claim hardware execution without logs.

## 8. Research closure
Research assignment closes as a source-based feasibility and benchmark design handoff, not a complete silicon/security qualification. Confirmed: corrected Dabao seed copy in candidate, CPU AES source, SCE full-state SHA3 RTL and vendor driver, explicit vendor secp256k1/PKE and HMAC. Open: exact SVD/register mapping, authorized SCE owner, CPU SHA ISA support, vendor SDK immutable commit/dependencies, physical tests, TRNG health/entropy, secure RRAM authorization, side-channel and licensing review. These are implementation/qualification gates, not permission to drop native SCE scope. Existing app-keys is not demonstrated application-isolated; no plaintext wallet entropy persistence.
