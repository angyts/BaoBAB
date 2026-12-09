# Baochip hardware cryptography findings

## 2026-12-10 SGT — physical crypto checkpoint and binding requirements
Supersedes earlier accelerator availability assessments, not wallet security gates. Evidence: [physical checkpoint](https://github.com/angyts/baobab-hardware-tests/blob/4a492dee4ec2b32b7a38c5c410a59f8173a7fde7/crypto/2026-12-09/PHYSICAL_CHECKPOINT.md), experimental build d9edecd, Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with pre-#1021 USB rollback.
- Software RustCrypto remains default. CPU AES and SCE are explicit selectable backends for comparative testing; never silently substitute software when measuring hardware. CPU AES compiled in latest image, not timed in latest session.
- SCE Keccak public fixtures and eight sizes physically passed; median 0.138 ms for 3 bytes, 4.328 ms for 4096 bytes. Exact Ethereum Keccak padding, not SHA3 padding.
- Original CrossBar PKE C driver compiled, linked and executed cache workaround; preflight mode=0 clocks=0x1f busy=0 done=8 errors=0. Returned rc=-1 stage=1 status=0x8 before ECC initialization. No PKE arithmetic or ECDSA qualification. Preserve original manufacturer algorithms and audit platform adaptations against upstream Xous primordial/sce_rsa.rs. Do not enable for wallet secrets.
- One trusted HAL owner serializes shared SCE RAM and engines; kernel retains TRNG. No global reset, security downgrade, external DMA, boot/fuse/counter changes. Bounded waits, quarantine on failure, public fixtures only, no secret or keystroke logging. Mapping success is not proof of ownership.
- Require independent KATs, full-width ECC, field/order multiply and inverse, then ECDSA sign/verify/recover and negative cases, side-channel review, memory cleanup, authorization and entropy/storage gates before secret use. Record median/p95/max/raw samples, distinguish end-to-end from primitive latency. Add short/full modes and cancellation; disconnect is not cancellation.
- Next: decode FR 0x8, audit cache workaround/MIMMCR, register acknowledgements, RAM bounds and ownership; restore TRNG diagnostic (missing in latest console). Preserve verified USB rollback and matching loader. No more physical tests tonight. Restore known-good signer images before resuming signer UAT if experimental images remain installed.

---

2026-12-09 — research only; preliminary source audit, not security qualification. Internal deadline: night of Dec 12 SGT. No firmware changes.

## 1. Executive summary
Keep the working software Keccak and k256 regression baseline. Native SHA-2 exists but its boot implementation is explicitly machine-mode-only. The migration candidate fixes the old Dabao seed-copy defect. Do not generate wallet secrets until the installed HAL/kernel and entropy policy are reviewed. No real funds, Sepolia only. Do not add a process or raw MMIO for the MVP.

## 2–3. Silicon and Xous availability
Evidence anchors: [manufacturer guide](https://baochip.github.io/baochip-1x/), [RTL tree](https://github.com/baochip/baochip-1x/tree/main/rtl/modules/crypto_top/rtl), [candidate combohash enum](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/bao1x-api/src/sce/combohash.rs). RTL and SDK/SVD exhaustive review remains outstanding; silicon claims below are leads, not independent physical verification.

| Capability | Evidence | Xous/app status | Decision |
|---|---|---|---|
| SHA256/512 | ComboHash enum and boot driver | Boot driver direct MMIO; ordinary app IPC not established | Retain software; investigate adaptation |
| SHA3 | Enum Sha3=6 and SHA3 constants | No qualified app driver found | Defer |
| Keccak256 | SHA3 permutation promising; padding control unverified | No reviewed app backend found | Retain sha3 |
| HMAC256/512 | KeyHash, Pass1, Pass2 enum operations | No qualified app service found | Retain software |
| AES | RTL aes.sv lead; Xous aes 0.8.4 | bao1x and loader features exist; app ownership unverified | Defer |
| Modular multiply/inverse | PKE/ALU RTL leads | Reviewed app interface not found | Defer |
| ECC scalar multiply | PKE and dalek boot implementations | Curve25519 is not secp256k1 | Retain k256 |
| ECDSA secp256k1 | No exact backend located | No physical demonstration established | Retain k256 |
| TRNG | Kernel RO driver and ChaCha8 pools | Existing _TRNG manager_ IPC physically exercised | Use existing hardware-backed API after gates |
| Key wrap/storage | Gen2 keystore and app-keys | Read/write 32-byte client API exists; authorization and storage lifecycle unverified | Defer |
| DMA/crypto RAM | SCE RTL scedma_pkg.sv, sce.sv, cryptoram_verilate.sv leads | Privileged ownership and cleanup not established | Defer |

No independent physical accelerator benchmarks were verified. Generic ECC, SHA3 or hardware key wrapping does not prove Ethereum compatibility or secure persistent custody.

## 4. Ethereum compatibility
| Operation | Recommendation |
|---|---|
| Keccak256 | Retain software sha3 0.10.8 Keccak256, not Sha3_256 |
| Public key derivation | Retain k256 0.13.4 secp256k1 |
| Address | Retain software: uncompressed SEC1 point without prefix, Keccak, final 20 bytes |
| Deterministic ECDSA | Retain k256 recoverable prehash signing; RFC6979 |
| Low-s and parity | Retain k256; verify normalized signature and matching recovery parity; reject unrepresentable recovery IDs |
| Recovery | Retain k256 recover_from_prehash |
| BIP39 SHA256 checksum | Retain software sha2 |
| SHA512/HMAC512 | Retain software; hardware adaptation later |
| PBKDF2-HMAC512 | Retain reviewed software, 2048 rounds per BIP39 |
| BIP32 | Retain reviewed bip32 implementation with secp256k1 |
| BIP39 | Retain reviewed bip39 crate; defer mnemonic UI until entropy and approval gates |

A hybrid backend is plausible in principle, but k256 does not gain PKE support by changing the hash crate. Do not implement scalar arithmetic, inversion or nonce generation ourselves. Need exact curve parameters, exceptional point behavior, constant-time guarantees and reviewed backend before adapting PKE.

## 5. Reuse and exact sources
Candidate revision ce9a96e16c18aaff69a3a17635c177c3e4026df6 is in the current BaoBAB Ethereum manifest. Actual installed images and lockfile not verified.
- [sha2-bao1x manifest](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/bao1x-boot/sha2-bao1x/Cargo.toml): 0.10.9, digest ^0.10.7, bao1x feature.
- [core_api.rs](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/bao1x-boot/sha2-bao1x/src/core_api.rs): Sha256VarCore and Sha512VarCore access shared hardware state; comments explicitly restrict safety to single-threaded machine mode. Clone does not establish independent hardware contexts.
- [sha256.rs](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/bao1x-boot/sha2-bao1x/src/sha256.rs): compress256 writes message RAM, configures endianness and waits for completion without timeout. Debug feature can print input. Never enable for secrets.
- [workspace manifest](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/Cargo.toml): patches sha2 to betrusted-io/hashes branch sha2-v0.10.8-xous, aes to services/aes, curve25519-dalek and getrandom. Cargo patches apply at workspace root, not transitively to standalone BaoBAB workspace. Current BaoBAB patches xous only. Do not infer acceleration from crate name or version. Inspect patched hash backend and target cfg before adopting.
- [AES manifest](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/aes/Cargo.toml): aes 0.8.4, bao1x, loader-baosec, loader-dabao features.
- [keystore API](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/keystore-api/src/gen2_api.rs), [client](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/lib.rs): app-keys feature, read_app_key/write_app_key. Do not enable until authorization, slot ownership, atomicity, erasure, rollback and actual RRAM mapping are reviewed. Client returning bytes is not a non-exportable signing key.

## 6–7. Entropy and revision comparison
[Old Dabao source](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/trng/dabao.rs), [candidate](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/bao1x-hal-service/src/trng/dabao.rs), [dev](https://github.com/betrusted-io/xous-core/blob/dev/services/bao1x-hal-service/src/trng/dabao.rs). Old blob e3c0792d0a5a997e86ce472862bfd11253e7d7a1; candidate and retrieved dev blob 8b3f9745147ef188bd0f0af850cde62d6159cd32. Old nested copy loop is defective; candidate/dev use zip and preserve each word. Initial seed diversity was reduced despite kernel whitening; subsequent reseeding uses all words and can mitigate for future outputs, not retroactively protect earlier secrets. Exact entropy cannot be inferred from seed width. Fix commit and issue history not yet identified. Privately discuss remaining concerns with maintainers before public vulnerability claims.

[Candidate kernel rand.rs](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/kernel/src/platform/bao1x/rand.rs): kernel owns RO TRNG, setup_raw_generation(256), eight initial words and 64 warm-up pool updates. Each get_u32 mixes eight raw words into a 256-bit pool, diffuses using ChaCha8 and returns one word. Comments recommend supplementary noise source for user applications. Raw sample count is not entropy bits. HAL setup, startup timing, characterization, health tests and old kernel comparison still need review.

Dabao service uses ChaCha8 seeded from two create_server_id calls; reseeds periodically by XORing new conditioned kernel words into prior seed. RESEED_INTERVAL=128; counter comparison is strictly greater and counts RNG calls, not elapsed time. Scalar IPC count=2 invokes get_u32 twice. Do not rely on consuming a certain number of outputs as a security workaround. No explicit seed zeroization demonstrated in this code.

[Server](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/bao1x-hal-service/src/servers/trng.rs): Dabao HealthStats, ErrorStats, ErrorNotification unimplemented; do not invoke in UAT. Baosec external avalanche path differs. No evidence of complete health-test reporting on Dabao. Kernel raw diagnostic syscall is not preferred wallet API.
[Getrandom](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/imports/getrandom/src/xous.rs): standard wrapper uses same service, scalar for small requests and memory IPC for large ones; inspect panic/error behavior and bulk boundaries before adoption. Existing bounded scalar probe is a useful reference. Manufacturer-preferred supplementary source design remains unresolved. No production wallet qualification.

## 8–9. Performance and security
Owner-reported physical results: Keccak empty KAT 1 ms; combined address/sign/verify/recover/wrong-message test 106 ms. Not isolated signing time. Conditioned random throughput 47.7 KiB/s, not raw entropy rate. App partition 872.75 KiB, 452 KiB free before crypto addition. Final RRAM, stack, SRAM, IPC/DMA overhead, CPU, energy and hardware initialization cost unknown. Hardware may be slower for short messages. Shared state, concurrent clients, preemption, cancellation, DMA bounds, residual key material and side channels require review. Software constant-time intent does not establish physical side-channel resistance. Do not log entropy, keys, HMAC inputs or intermediate secret values. No raw MMIO, boot/fuse/counter changes.

## 10–11. Architecture and integration gates
Preserve console and Ethereum processes, exclusive peripheral ownership, trusted e-paper and physical buttons. Host submits typed transaction, device validates Sepolia chain and canonical encoding, displays exact fields, binds one-use approval to immutable transaction, signs internally only after approval. No arbitrary hash signing or blind signing. RAM-only disposable test wallet if entropy gate passed; persistence and mnemonic optional after MVP. If entropy gate cannot be cleared, use public fixed fixtures for demonstration only, never fund them.
1. Finish migration separately; record actual kernel/HAL/app revision and rollback images.
2. Re-run existing diagnostics, measure final installed size and stack.
3. Add independent public signature KAT in separate future commit.
4. Review entropy with maintainer; verify correct deployed service, failure policy and supplementary source requirement.
5. Qualify trusted display and approval, then narrowly scoped transaction parsing and signing in small compilable steps.
6. After deadline, investigate authorized hash service and hardware HMAC, then exact PKE backend. No new implementation in this research commit.

## 12. Tests
Public Rust example (existing API pattern, not newly compiled):
```rust
use sha3::{Digest, Keccak256};
let digest = Keccak256::digest(b"");
assert_eq!(&digest[..4], &[0xc5, 0xd2, 0x46, 0x01]);
// Full 32-byte comparison required in actual KAT.
```
Existing crypto_test.rs checks full empty hash, scalar-one address, recoverable signature roundtrip and wrong digest. Add independent RFC6979/secp256k1 fixture from reviewed implementation, exact r/s/parity, high-s rejection, invalid scalar and point tests, independent EIP1559 serialization/recovery. SHA2 NIST vectors including padding boundaries; RFC4231 HMAC; BIP39 official vectors and BIP32 vectors. Compare Keccak and SHA3 distinct empty outputs and multi-block inputs. Sources: https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki ; https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki ; https://www.rfc-editor.org/rfc/rfc4231 ; https://www.rfc-editor.org/rfc/rfc6979 ; https://eips.ethereum.org/EIPS/eip-1559 ; https://github.com/C2SP/wycheproof .
Benchmark each operation separately, cold and warm, 30 repetitions, batch short hashes to overcome millisecond resolution, report median/p95/max and exact build configuration. Measure identical payloads on software/hardware, include IPC and initialization, compare installed UF2 address usage and ELF sections, stack high-water and peak SRAM. Measure energy with external instrument, not estimated clock cycles. Test concurrent requests and cleanup only in authorized lab service. TRNG smoke tests are not entropy certification; no actual wallet entropy in logs.

## 13. Licensing
Preserve upstream copyright/SPDX and notices. Kernel rand.rs Apache-2.0. RustCrypto commonly MIT/Apache-2.0; verify exact versions and all transitive dependencies, boot forks, SDK and RTL separately before redistribution. BaoBAB README says project licence not yet selected. No code copied into firmware. Record exact source revisions and modifications.

## 14. Outstanding blockers
This is an interim audit, not exhaustive requested RTL/SVD/SDK review. Required BaoBAB docs were requested from GitHub; not all full contents were reviewed in this pass. Old and candidate Dabao TRNG source directly compared; latest dev blob compared but immutable dev head and fix commit history not independently established. Need old/candidate HAL RNG and raw characterization, patched sha2 backend, PKE exact secp256k1 support, AES ownership, key-wrap/slot mapping, physical third-party evidence, full license audit and hardware benchmarks. No build, flash, UAT or security certification performed. Prior signer findings referring to absent display are historical: external e-paper now exists, but trusted approval remains unqualified. Deadline favors keeping software primitives and completing security gates rather than porting accelerators.


## 15. Follow-up source inspection — 9 December
### PKE programmable arithmetic
Directly inspected [PKE RTL](https://github.com/baochip/baochip-1x/blob/main/rtl/modules/crypto_top/rtl/pke.sv). Instruction names include ECINIT, ECMM, ECMA, ECMS, ECINV, ECPA, ECPD, ECPM, MODINV and X25519. Separate ECCSEG_A, ECCSEG_P, ECCSEG_K and point coordinate storage provide evidence for programmable curve arithmetic, not proof of secp256k1 compatibility. Confirm a=0 handling, field and scalar modulus support, point infinity, exceptional cases, timing and masking before any backend selection. RTL header explicitly CERN-OHL-W-2.0, CrossBar 2024. No driver or physical secp256k1 demonstration established.

### Patched SHA2 is not Baochip SCE acceleration
[Actual fork lib.rs](https://github.com/betrusted-io/hashes/blob/sha2-v0.10.8-xous/sha2/src/lib.rs) selects hardware SHA512 variants only for precursor or renode features. Other configurations use Sha512VarCore, including aliases named Hw. Thus do not infer hardware from alias names or transplant the patch expecting Baochip SCE acceleration. Branch source inspected; immutable fork commit not yet recorded.

### CPU crypto instructions are a separate opportunity
[Candidate zkn.rs](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/aes/src/zkn.rs) and old revision have identical blob b3789822f8915a9bd82692f530c6d90e5c3da522. Uses target_feature(enable="zkn"), inline assembly including aes32esi, and RustCrypto cipher traits. [lib.rs](https://github.com/betrusted-io/xous-core/blob/dev/services/aes/src/lib.rs) selects zkn for bao1x. CPU instructions do not require SCE MMIO; verify actual target ISA, user-mode availability, compiler output and KAT before adoption. Investigate SHA instruction support and existing RV32 RustCrypto backends separately; AES support alone is not proof of SHA support. AES not required for ephemeral Ethereum signing. Reference assembly attribution: https://github.com/riscv/riscv-crypto/tree/main/benchmarks/aes/zscrypto_rv32 .

### TRNG HAL follow-up
[Candidate HAL](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/bao1x-hal/src/sce/trng.rs) and [old HAL](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/sce/trng.rs) share blob c8836ea4878cfc653271ec99861c24d71ade2228. setup_raw_generation enables analog sources and parity filter but does not set HEALTHEST_EN. get_raw polls BUFREADY without bounded timeout, reads SFR_BUF into 16-word cache, does not check HEALTHTEST_ERRCNT_MASK. LFSR and AES conditioning modes are TODO. Verilator-only returns deterministic 4, never use for entropy qualification. Upstream comments acknowledge remaining bias analysis; not a measured min-entropy guarantee. Guardband comment says discard two entries, implementation reads SFR_SR rather than SFR_BUF; verify hardware semantics privately before claiming a defect. Kernel conditioning does not replace source health monitoring. Migration fixes service seed copy but does not change this HAL. Recommend maintainer consultation on health-test policy, guardband semantics, raw characterization, supplementary entropy and fail-closed behavior. Do not expose raw diagnostic data or generate actual wallet entropy for logs.

### Keccak follow-up
Third-party [Renode model](https://github.com/nahualito/bao1x-renode) describes ComboHash mode 6 as a 136-byte block Keccak-f1600 permutation. This is an emulator claim, not silicon proof. If actual hardware accepts caller-padded blocks, Ethereum domain suffix 0x01 rather than SHA3 suffix 0x06 may be sufficient; verify real RTL/SDK, state and endian semantics, multi-block and boundary KAT. No new cryptographic implementation authorized. Keep software Keccak until proven.

### Status
No firmware changes, builds or physical tests. Exact RTL revision, SDK examples, full PKE datapath, SHA ISA availability, keystore and fix history still outstanding. These findings refine the earlier matrix: CPU AES acceleration is source-confirmed, generic PKE operations source-confirmed, exact Ethereum acceleration remains unqualified.


## 16. Owner-approved selectable cryptographic backend specification
Research/design only; no implementation in this commit. Preserve three independently selectable backends: Software (RustCrypto reference), CpuCrypto (verified RISC-V crypto instructions), Sce (authorized dedicated accelerator). Selection is per algorithm, not a claim that every backend supports every algorithm. A hybrid profile is permitted. Default to existing software for deterministic primitives until alternatives qualify; entropy remains a separate hardware-backed service and security gate.

Illustrative Rust design (not compiled):
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CryptoBackend {
    Software,
    CpuCrypto,
    Sce,
}
```
Use a small typed capability interface for each algorithm, fixed-size buffers where practical, explicit Unsupported/Unavailable/Timeout/HardwareFault errors. Prefer existing RustCrypto traits where compatible; avoid inventing cryptographic algorithms. No raw MMIO in ordinary apps. SCE requires authorized exclusive ownership, serialized operations, bounded waits, context isolation and cleanup. CPU backend requires verified ISA and target feature selection. No silent fallback after hardware failure; any permitted fallback must be explicit policy and observable in non-secret diagnostics. Production selection is trusted build/config policy, not host-controlled or mutable during transaction review. Do not expose arbitrary hash signing or private-key operations via diagnostic IPC.

Proposed future diagnostic syntax (not implemented): eth crypto test software; eth crypto test cpu; eth crypto test sce; eth crypto test all; eth crypto bench all; eth crypto capabilities. Use only public fixtures, report requested and actual backend per algorithm, unsupported separately from pass/fail, never report a software fallback as hardware success. Compare full digest, deterministic signature r/s/recovery parity, public key and address against independent KAT and software reference. Test empty/multi-block/boundary inputs, invalid inputs, concurrent requests, timeout and cleanup. Benchmark cold/warm latency, median/p95/max, RRAM delta, stack/SRAM, IPC/DMA cost and measured energy. Keep identical compiler settings and payloads; report exact revisions and feature flags. Separate build profiles for footprint attribution, optional multi-backend diagnostic build for differential tests. No secret logging or runtime backend changes during pending approval. Backend mismatch blocks qualification; do not vote between implementations.

Initial capability policy: Software supports existing SHA2/Keccak/k256; CPU AES source-confirmed but not physically qualified here, SHA2 ISA support pending, Keccak/secp256k1 CPU-specific backend unverified; SCE SHA2 boot driver confirmed but app access pending, Keccak/HMAC/PKE exact compatibility pending. Unsupported is not failure of a supported operation. No additional process for MVP; if no existing authorized SCE service is suitable, defer SCE integration rather than violate ownership. Before Dec 12 prioritize software baseline, entropy and approval gates; implement alternative backends in small separately qualified steps after migration. This section supersedes any earlier implication that one backend must be permanently selected.


## 17. Application RRAM storage authorization audit
Candidate ce9a96e16c18aaff69a3a17635c177c3e4026df6:
- [Client](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/lib.rs#L392-L416): read_app_key and write_app_key transfer 32-byte data via mutable IPC.
- [Server](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/platform/baosec/server.rs#L166-L199): checks APPKEY_GUARD, then forwards index to store. No per-caller slot authorization in inspected handler.
- [Store](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/platform/baosec/store.rs#L465-L512): offsets relative index into APPLICATION region, checks bounds, uses SlotIndex::Data with PartitionAccess::Open and RwPerms::ReadWrite. No per-application ownership check in these functions.
- [Registration](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/main.rs#L20-L27): board-baosec connection limit 5, other boards permissive None. Connection limit is not authentication.
- [Existing Dabao BIO client](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/apps-dabao/dabao-console/src/cmds/bio.rs): app slots already used for BIO code, clock, pin configuration and validity metadata. Do not allocate arbitrary indices or overwrite existing slots.

Conclusion: app-keys is not demonstrated to be an application-isolated secret store. Do not store plaintext wallet entropy there under BaoBAB multi-app threat model. Hardware MMU/COREUSER protection is distinct from IPC authorization. Verify actual build features, full slot map and physical behavior; no cross-process test performed. Future design may reuse authorized hardware wrapping with app-bound policy, authenticated metadata, integrity and rollback handling, but encryption alone does not establish caller isolation. No persistence implementation until reviewed. Use disposable RAM-only test wallet if entropy gate passes. CPU SHA instruction search in Xous yielded no matching backend for sha256sum0 or sha512sum0r; absence of search results is not proof of absent ISA support. Manufacturer ISA and toolchain verification remain pending.


## 18. Owner correction: native SCE is a core feature
Supersedes earlier scheduling recommendations in sections 10–11, 14 and 16 that defer SCE integration until after the hackathon. Native Baochip acceleration is a primary engineering objective, not merely an optional optimization. Prioritize immediate research and qualification of SCE Keccak-256 and secp256k1/PKE arithmetic, including reusable vendor SDK drivers, exact curve compatibility, padding and state semantics, authorized Xous access, and independent public-vector tests. CPU crypto remains an alternative selectable backend; software remains the reference and explicit fallback profile, not a substitute for completing native acceleration research. SHA2/HMAC hardware support is also a core wallet derivation objective. These are requirements to investigate and implement where supported, not claims that silicon compatibility or safe application access is established. If a hardware operation is unsupported or blocked, document exact evidence and seek owner decision rather than silently deferring or substituting software. Preserve no raw MMIO from ordinary apps, exclusive ownership, no custom crypto mathematics, no real keys/funds, and physical approval. No implementation changes in this research assignment. Deadline risk must be reported, not used to silently change scope.


## 19. Native Keccak permutation research
Direct manufacturer RTL inspection: [combohasha.sv](https://github.com/baochip/baochip-1x/blob/main/rtl/modules/crypto_top/rtl/combohasha.sv) blob 180261b18e5ade8484a72f90335127d660f51a33, lines 311–326 SHA3 state machine loads message, executes hash, writes HOUT and optionally SOB; lines 525–535 set MSGSIZE=50 and STSIZE=50 for SHA3; lines 706–720 route output from HASHSEG_MSG with STSIZE transfer. [hashcore.sv](https://github.com/baochip/baochip-1x/blob/main/rtl/modules/crypto_top/rtl/hashcore.sv) blob 36096c84bcacdbce722046e1abbe505a718e41a1 lines 414–426 instantiates hashcore_sha3 with RAMBASE_A=RAMSEG_MSG and RAMBASE_B=RAMSEG_MSG+50. [hashcore_sha3.sv](https://github.com/baochip/baochip-1x/blob/main/rtl/modules/crypto_hash/rtl/hashcore_sha3.sv) blob e425813cbf894aa34addd23625f23fef8f0c3197 retrieved, detailed round logic not yet audited.
Interpretation: controller appears to transfer full 50-word (200-byte) Keccak state, not just 136-byte rate block. This supersedes earlier emulator-based interface assumption. Strong candidate for replacing only permutation in established RustCrypto sponge, preserving Ethereum domain suffix and padding. Verify word/lane ordering, DMA transfer units, all 24 rounds, full-state output and absence of implicit padding on real silicon before declaring support. Locate reviewed permutation abstraction and vendor SDK example; no custom cryptographic mathematics. Test full zero-state permutation against independent reference, then empty/abc and 135/136/137-byte Keccak256 messages and multi-block vectors; compare SHA3 domain separation. Authorized SCE owner required; no ordinary app MMIO. PKE exact curve support and reusable SDK still outstanding. No code or hardware tests performed.


## 20. Manufacturer SDK breakthrough: explicit secp256k1 and SHA3
[Daric SDK](https://github.com/crossbar-inc/daric-sdk) README describes ARM GNU toolchain, Apache-2.0 project licensing and separate third-party notices. Directory listing confirms drivers/Src/sce and middleware/crossbar/crypto. Related Daric hardware is not automatically identical to Baochip; compare registers, DMA, endian and clock/reset behavior before porting. Upstream Xous primordial/src/sce_rsa.rs references this SDK for a Verilator RSA experiment, not physical qualification.

Directly inspected SDK files (default branch, blob hashes):
- [pke_curve.c](https://github.com/crossbar-inc/daric-sdk/blob/main/drivers/Src/sce/pke_curve.c) 2fc721eac43a2c2ec25f4d925f951a90eb2cb788: low-level ECC point multiply and data formatting.
- [ll_api.c](https://github.com/crossbar-inc/daric-sdk/blob/main/middleware/crossbar/crypto/ll_api.c) 8af562282d87f336a0f94d7248a3295274b4861b: CT_SECP256K1 explicit prime/order/generator, a=0 and b=7, cv_init dispatch to secp256k1_init, modular operations call sce_Sysinit_Pke and hardware curve routines under lock.
- [ecdsa.c](https://github.com/crossbar-inc/daric-sdk/blob/main/middleware/crossbar/crypto/ecdsa.c) f899b8f06ef708758e5b6798f7672503f34fcdac: ecdsa_get_pubkey, ecdsa_sign_digest, ecdsa_verify_ext; signing uses scalar_multiply_le, cv_modulo_mul_le/add_le, modulo_inverse_le, low-s normalization. Returns r/s, not demonstrated recovery parity. Explicit TODO about reducing r.x modulo order, secret-dependent comparison documented as not time consistent, debug dumps include private key and intermediate secrets. Audit digest reduction, exceptional cases, nonce handling, cleanup and error propagation; do not adopt entire signer unreviewed.
- [rfc6979.c](https://github.com/crossbar-inc/daric-sdk/blob/main/middleware/crossbar/crypto/rfc6979.c) 299a4da1560914df53a7785f78b4001ee678770a: deterministic nonce via hardware HMAC SHA256 step APIs; debug dumps secret state. Review bits2octets reduction, retries, zeroization and locks.
- [hash.c](https://github.com/crossbar-inc/daric-sdk/blob/main/drivers/Src/sce/hash.c) 8e7c50d34ae9f78295efbc7336734ce3d6440087: sha3_init/update/final, full 200-byte state transfer, software domain suffix 0x06 and terminal 0x80 before HF_SHA3 hardware invocation. Confirms SDK exposes permutation semantics; combine established Ethereum sponge/padding with adapted hardware permutation. Hardware HMAC step functions also exist.

Recommendation: prioritize reuse of low-level manufacturer PKE and hash drivers behind authorized Xous owner; retain reviewed high-level RustCrypto signing and recovery where feasible, rather than wholesale vendor ECDSA adoption. C SDK targets ARM, so adapt platform glue or compile portable C for RV32 ILP32 after audit; no bare-metal startup/MMIO in ordinary apps. First public-vector KAT: full Keccak state, scalar-one and scalar-two points, modular arithmetic under field prime and group order, then independent ECDSA vectors and recovery parity. No secret tests until safety review. Verify immutable SDK commit, per-file licensing, exact Baochip compatibility and Xous owner integration. No physical tests or firmware edits. Manufacturer software support is confirmed; Baochip physical secp256k1 support remains to be demonstrated.


## 21. Xous SCE ownership and safe integration
Manufacturer introduction https://github.com/baochip/baochip-1x/tree/main/docs/src describes Daric as the same silicon with ARM instead of RISC-V enabled. This strengthens SDK reuse rationale but does not establish identical runtime security configuration or ABI.
Candidate [HAL sce.rs](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/bao1x-hal/src/sce.rs) exports only trng. Search did not locate a general authorized SCE IPC service; absence not exhaustively proven. [Loader](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/loader/src/platform/bao1x/bao1x.rs#L204-L210) configures global SCE registers for kernel TRNG. [PKE experiment](https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/primordial/src/sce_rsa.rs#L191-L220) is standalone Verilator-oriented RSA KAT; its initialization changes security mode, resets global configuration and clears shared RAM. Do not transplant these actions into running Xous. It also reports physical silicon stale arithmetic state causing wrong RSA output when vendor cache workaround omitted; independent reproduction and ECC applicability unknown. Do not assume RAM clearing clears all arithmetic state.

Proposed owner: first inspect existing bao1x-hal-service and keystore ownership/mappings; prefer extending an authorized existing HAL owner if compatible, preserving two BaoBAB app processes. If unavailable, request owner decision on trusted dedicated service or upstream HAL extension; no ordinary app MMIO and no security mode bypass. Kernel retains TRNG ownership. SCE global state and shared RAM require coordination across hash/PKE/other users; use bounded serialized operations, checked buffers, explicit errors, no caller-controlled DMA addresses, no global resets or mode changes as routine cleanup. Avoid external DMA initially; use bounded internal state transfers through authorized owner. Verify MMU page ownership and actual SCE hardware security mode; DMA isolation is separate from CPU MMU. Do not alter boot/fuses/counters or provisioning. No claim that SCE service exists yet.

Minimal implementation sequence after owner approval and migration: (1) inventory exact SVD/register/segment definitions and existing owners, (2) establish authorized mapping and read-only capability probe without global writes, (3) public Keccak full-state KAT using vendor transfer sequence and preserved boot constants, (4) public PKE scalar multiplication KAT with reviewed initialization and cache handling, (5) independent modular arithmetic and ECDSA KAT, (6) cross-backend comparison and concurrent TRNG regression, (7) only then secret-handling review. Stop on hardware fault, unexpected reset or mismatch. No code, build or physical tests in this research commit. Full SVD comparison, exact SDK dependency inventory and service authorization design remain open.


## 22. Research handoff and closure
See [CRYPTO_BACKEND_BENCHMARK_SPEC.md](CRYPTO_BACKEND_BENCHMARK_SPEC.md) for the full physical qualification protocol. Owner requests immediate CPU baseline while migration compiles. Existing installed firmware may be exercised with read-only public-vector diagnostics; no competing flash/build or migration workspace changes. Native SCE remains core, CPU crypto alternative, software reference. Source-based feasibility research is closed for handoff; unresolved SVD/ownership/ISA/SDK/security questions are explicit qualification gates, not completed claims. No physical test or firmware change performed by research agent. Save benchmark results in angyts/baobab-hardware-tests.
