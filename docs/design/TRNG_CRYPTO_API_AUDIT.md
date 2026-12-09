# Dabao TRNG and cryptographic hardware API audit

## 2026-12-10 SGT — physical crypto checkpoint and binding requirements
Supersedes earlier accelerator availability assessments, not wallet security gates. Evidence: [physical checkpoint](https://github.com/angyts/baobab-hardware-tests/blob/4a492dee4ec2b32b7a38c5c410a59f8173a7fde7/crypto/2026-12-09/PHYSICAL_CHECKPOINT.md), experimental build d9edecd, Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with pre-#1021 USB rollback.
- Software RustCrypto remains default. CPU AES and SCE are explicit selectable backends for comparative testing; never silently substitute software when measuring hardware. CPU AES compiled in latest image, not timed in latest session.
- SCE Keccak public fixtures and eight sizes physically passed; median 0.138 ms for 3 bytes, 4.328 ms for 4096 bytes. Exact Ethereum Keccak padding, not SHA3 padding.
- Original CrossBar PKE C driver compiled, linked and executed cache workaround; preflight mode=0 clocks=0x1f busy=0 done=8 errors=0. Returned rc=-1 stage=1 status=0x8 before ECC initialization. No PKE arithmetic or ECDSA qualification. Preserve original manufacturer algorithms and audit platform adaptations against upstream Xous primordial/sce_rsa.rs. Do not enable for wallet secrets.
- One trusted HAL owner serializes shared SCE RAM and engines; kernel retains TRNG. No global reset, security downgrade, external DMA, boot/fuse/counter changes. Bounded waits, quarantine on failure, public fixtures only, no secret or keystroke logging. Mapping success is not proof of ownership.
- Require independent KATs, full-width ECC, field/order multiply and inverse, then ECDSA sign/verify/recover and negative cases, side-channel review, memory cleanup, authorization and entropy/storage gates before secret use. Record median/p95/max/raw samples, distinguish end-to-end from primitive latency. Add short/full modes and cancellation; disconnect is not cancellation.
- Next: decode FR 0x8, audit cache workaround/MIMMCR, register acknowledgements, RAM bounds and ownership; restore TRNG diagnostic (missing in latest console). Preserve verified USB rollback and matching loader. No more physical tests tonight. Restore known-good signer images before resuming signer UAT if experimental images remain installed.

---


**Date:** 2026-12-05  
**Xous source revision inspected:** bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9  
**Board scope:** Dabao / Baochip-1x, not Baosec's external avalanche TRNG configuration.  
**Status:** source audit only. No new tests, drivers, or physical measurements have been performed.

## Executive summary

The checked-out Xous source already has a kernel-owned hardware TRNG path and an SCE ComboHash SHA-256/SHA-512 implementation. It also has a RISC-V Zkn AES instruction backend behind a feature flag. These are not all exposed as safe, ordinary Xous application APIs.

Key conclusions:

1. **TRNG:** the kernel owns the single on-chip ring-oscillator TRNG. Its normal get_u32 path mixes a raw hardware sample into a ChaCha8 state and returns CSPRNG output. A separate get_raw_u32 path returns raw, unwhitened output. The Dabao HAL TRNG service seeds its own ChaCha8 generator from kernel-generated server IDs and periodically reseeds it.
2. **TRNG health:** the shared TRNG IPC API defines health/error opcodes and data structures, but the Dabao implementation explicitly uses unimplemented!() for HealthStats, ErrorStats, and ErrorNotification. The low-level HAL driver exposes a generation counter and status bit definitions, but its current setup does not visibly enable the configured health-test bit and its raw read waits use unbounded busy loops. There is no completed, supported Dabao health-report API in this revision.
3. **SHA:** sha2-bao1x is a real SCE ComboHash SHA-256/SHA-512 backend. It directly maps SCE registers and shared segment memory. Its source explicitly says its memory access is safe only in single-threaded machine-mode environments. It is not safe to call directly from Welcome or an ordinary concurrent Xous process.
4. **HMAC:** ComboHash defines HMAC-256/HMAC-512 function phases, but this audit found no complete Xous HMAC-to-SCE driver/service. The Vault HMAC helper is software and uses the Vault SHA-256 implementation, which imports the generic sha2 crate.
5. **AES:** Xous has a RISC-V Zkn instruction implementation in services/aes/src/zkn.rs, gated by the bao1x feature. This is CPU cryptographic ISA acceleration, not the SCE AES engine. The generic software AES implementation remains available. The Vault ctap-crypto manifest depends on services/aes without explicitly enabling bao1x; inspect the final feature graph before claiming Vault is using the Zkn backend.
6. **Ed25519/ECC:** ed25519-dalek-bao1x uses a pure-Rust Curve25519 implementation and the hardware-backed sha2-bao1x hasher. This is mixed CPU ECC + SCE SHA, not a dedicated SCE public-key engine. The Vault P-256 ECDSA implementation uses the RustCrypto p256 crate; it is not evidence of SCE PKE acceleration.
7. **PKE/modular arithmetic:** this source audit found PKE SRAM trim definitions but no ordinary Xous PKE operation API/driver suitable for a Welcome self-test. Do not infer a usable PKE interface from the existence of PKE SRAM or register definitions.

## 1. Dabao TRNG architecture

### Kernel owns the physical source

Source: kernel/src/platform/bao1x/rand.rs.

The kernel maps the TRNG hardware and creates one bao1x_hal::sce::trng::Trng instance. The source comments explicitly state that this driver owns the hardware TRNG because Baochip-1x has only one TRNG port.

The kernel initialization sequence:
- Maps the TRNG registers into the kernel's shared mapping.
- Calls setup_raw_generation(256).
- Seeds an eight-word state array from raw TRNG output.
- Warms/mixes the state through 64 additional CSPRNG reseed rounds.

The normal get_u32 operation:
- Pulls raw hardware samples into a 256-bit seed/state.
- Mixes the samples with ChaCha8 state.
- Advances ChaCha8 and folds its output back into the state.
- Returns a ChaCha8-derived 32-bit output.

The separate get_raw_u32 function returns the low-level unwhitened/unprocessed TRNG value.

The kernel's RawTrng syscall returns four calls to platform::rand::get_raw_u32() in a Scalar5 result. This is a privileged low-level raw-data path; it is not the normal application random-number API.

### Dabao HAL TRNG service

Sources:
- services/bao1x-hal-service/src/trng/dabao.rs
- services/bao1x-hal-service/src/servers/trng.rs
- services/bao1x-hal-service/src/trng/mod.rs

The Dabao service:
- Seeds its own ChaCha8 CSPRNG from xous::create_server_id(). The code comments describe these server IDs as already conditioned/whitened output from the kernel hardware entropy pool.
- Returns ChaCha8 output from GetTrng and FillTrng.
- Periodically reseeds the service CSPRNG from fresh kernel-generated server IDs. The source uses a global request counter and a reseed interval constant of 128.

Therefore, a normal call to the TRNG service tests the working random service and its response path, but the bytes returned are CSPRNG output, not raw ring-oscillator samples.

### Raw diagnostic mode is not exposed as a normal IPC operation

The Dabao Trng struct has a get_test_data() method. In its Raw mode it obtains a 2048-byte buffer by repeatedly invoking SysCall::RawTrng. However, the Dabao server dispatcher shown in servers/trng.rs does not expose an opcode that sets this test mode or returns this raw test buffer to a client.

Do not assume the existence of this method means Welcome can currently call it.

### Health/error API gap on Dabao

The shared TRNG API defines:
- HealthStats
- ErrorStats
- ErrorNotification
- NistTests, HealthTests, and TrngErrors structures.

But in the Dabao-specific branch of servers/trng.rs, the handlers for HealthStats, ErrorStats, and ErrorNotification are unimplemented!(). The Baosec branch has health/error reporting because it uses a different external-avalanche-TRNG configuration. Do not confuse that Baosec implementation with the Dabao board.

### Low-level SCE TRNG driver limitations

Source: libs/bao1x-hal/src/sce/trng.rs.

The low-level driver:
- Configures source selection, analog generators, parity filtering, option selection and chain enable registers.
- Reads raw output from the TRNG buffer.
- Exposes get_raw_count(), which reads the generation-count field.
- Defines a HEALTHTEST_ERRCNT_MASK status field.
- Defines a HEALTHTEST_EN configuration bit, but setup_raw_generation() currently writes Config::PARITY_FILTER_EN to SFR_PP; it does not visibly set HEALTHTEST_EN in that setup path.
- Waits for BUFREADY using unbounded busy loops in get_raw().
- Has _Lfsr and _Aes modes marked TODO; the AES mode explicitly panics via todo!.

The source comment says the adjusted raw output is still imperfect, with subtle biases and further analysis required. It describes the output as suitable for mixing into a CSPRNG, not as a formally qualified entropy source.

The separate hardening::Csprng::new() performs a small repeated-value sanity check over eight initial samples and eight subsequent samples. This is a boot/security-hardening quick check, not a complete NIST health-test implementation or entropy certification. Boot1's ManagedTrng has a similar startup stuck-value check; it is not a runtime Dabao Welcome health API.

### Safe Welcome interpretation

| Welcome test | What can honestly be reported now |
|---|---|
| TRNG service available | Test the existing TRNG manager IPC and bounded FillTrng response. This verifies service availability and output handling. |
| Kernel raw TRNG syscall available | Requires a trusted device-side diagnostic path; do not hand raw samples to the companion. |
| Raw-source anomaly smoke test | Possible only in a trusted serialized owner. Report anomaly-detection result, not entropy quality. |
| Documented health/error status | UNAVAILABLE on the current Dabao service until the health/error API is implemented and its hardware semantics are verified. |
| Entropy quality/certification | Out of scope for a short Welcome self-test. Requires separate specialist characterization. |

The raw TRNG is a single kernel-owned resource. Any future diagnostic that consumes raw samples must coordinate with the kernel's normal CSPRNG reseed path. Do not add a second direct MMIO TRNG owner.

## 2. SCE ComboHash SHA implementation

Sources:
- libs/bao1x-api/src/sce/combohash.rs
- bao1x-boot/sha2-bao1x/src/core_api.rs
- bao1x-boot/sha2-bao1x/src/sha256.rs
- bao1x-boot/sha2-bao1x/src/sha512.rs
- libs/bao1x-hal/src/sigcheck.rs

The ComboHash API defines function selectors for SHA-256, SHA-512, RIPEMD, Blake2s, Blake2b, Blake3, SHA3 and HMAC-256/HMAC-512 phases. Selector constants alone do not prove a complete usable driver exists for every algorithm.

The sha2-bao1x crate is explicitly described as the Baochip SHA-2 hardware accelerator. It:
- Maps HW_COMBOHASH_BASE.
- Writes input blocks to HW_SEG_MSG_MEM.
- Configures the ComboHash registers and selects SHA-256 or SHA-512.
- Starts the engine and waits for its completion flag.
- Reads the result from the SCE output segment memory.

**Critical concurrency/privilege limitation:** sha2-bao1x/src/core_api.rs explicitly comments that its fixed segment-memory access is safe only in single-threaded, machine-mode environments. It uses direct memory-mapped hardware and shared SCE segment buffers. Do not call it directly from the Welcome application or from multiple concurrent Xous clients. A safe Xous-facing design needs a privileged single owner, explicit serialization of the SCE and segment-memory windows, bounded completion handling, and a narrow request API.

The HAL's sigcheck.rs imports sha2_bao1x::{Sha256, Sha512} and ed25519_dalek. That is evidence that the boot/security image-validation path uses the hardware SHA-2 backend. It is not evidence that the normal Vault app or Welcome has a safe user-space SCE hashing API.

## 3. HMAC status

The ComboHash selector enum defines HMAC-256 and HMAC-512 key-hash/pass1/pass2 phases. In the inspected source, no complete HMAC driver wrapper or public Xous service API was found.

The Vault HMAC helper in apps/vault/libraries/crypto/src/hmac.rs implements the ipad/opad construction in Rust and invokes a generic Hash256 implementation. The Vault SHA-256 implementation in apps/vault/libraries/crypto/src/sha256.rs imports the generic sha2::Sha256 crate, not sha2-bao1x.

Therefore, the Vault HMAC tests are software HMAC tests. They do not demonstrate that the SCE HMAC phases were exercised.

## 4. AES status: Zkn instructions, not SCE AES

Sources:
- services/aes/src/lib.rs
- services/aes/src/zkn.rs
- services/aes/Cargo.toml
- apps/vault/libraries/crypto/src/aes256.rs
- apps/vault/libraries/crypto/Cargo.toml

Xous has an AES implementation using RISC-V Zkn cryptographic instructions. The implementation is in services/aes/src/zkn.rs and includes AES instruction mnemonics such as aes32esi and aes32dsmi. The services/aes crate selects this implementation on RISC-V when its bao1x feature is enabled; otherwise it exports the software implementation.

This is CPU instruction-set acceleration, not an SCE AES operation. Do not confuse it with the Mode::_Aes placeholder in the SCE TRNG driver, which is explicitly unimplemented.

The Vault ctap-crypto manifest depends on the local services/aes crate without explicitly enabling bao1x. Its SHA-256 dependency is also the generic sha2 crate. The actual final Cargo feature-unification graph must be checked before claiming that a particular app binary uses the Zkn backend.

A hardware AES KAT is feasible if the final target build is proven to select the Zkn backend. Use the NIST AES-256 block vector already present in apps/vault/libraries/crypto/src/aes256.rs, but instrument or otherwise prove the selected backend. A passing test through the software fallback is not an AES hardware test.

## 5. Ed25519, P-256 and modular arithmetic

### Ed25519

The ed25519-dalek-bao1x package describes itself as a pure-Rust Ed25519 implementation. Its Cargo manifest deliberately substitutes sha2-bao1x as its SHA implementation. The Curve25519 operations are implemented by curve25519-dalek-bao1x, which describes itself as pure Rust and selects the Fiat backend on the relevant Baochip build.

The HAL image validator uses this stack. This means the existing Ed25519 validation path is a mixed implementation:
- SHA-512 hashing: SCE ComboHash hardware backend.
- Curve25519/Edwards arithmetic and signature verification: Rust software.

It is not evidence of a dedicated SCE PKE/Ed25519 engine. Also, the SCE SHA backend's machine-mode/single-threaded constraint still applies.

### P-256 ECDSA and modular arithmetic

The Vault ecdsa.rs uses the RustCrypto p256 crate for key generation, signing and verification. The curve25519 library is pure Rust. The inspected source did not reveal a safe public Xous API for a Baochip SCE PKE/modular-arithmetic operation.

The HAL SRAM trim table contains SCE PKE RAM trim entries. These are memory/trim configuration facts, not a PKE operation driver.

For Welcome:
- A software P-256 or Ed25519 KAT can validate the software crypto library.
- A mixed Ed25519 KAT can validate the existing trusted boot/security path only after a safe privileged test harness is designed.
- A hardware PKE/modular arithmetic test must report UNAVAILABLE until an actual driver/API is identified.

## 6. Recommended diagnostic implementation matrix

| Diagnostic ID | Existing implementation evidence | Next safe action |
|---|---|---|
| TrngAvailability | Kernel-owned TRNG + Dabao HAL TRNG service | Add bounded service request/response test. |
| TrngBoundedOutput | FillTrng returns ChaCha8 CSPRNG output | Verify exact bounded length and successful completion; label as conditioned service output. |
| TrngHealthStatus | Shared API exists; Dabao handlers are unimplemented | Report UNAVAILABLE until read-only health/error reporting is implemented and validated. |
| CryptoSha256Kat | SCE SHA-256 implementation exists in sha2-bao1x | Requires privileged serialized SCE owner; don't call from Welcome directly. |
| CryptoHmacSha256Kat | ComboHash selectors exist; no complete wrapper found | Hardware HMAC UNAVAILABLE pending driver; software HMAC KAT can be separately labelled. |
| CryptoAesKat | Zkn AES backend exists behind services/aes/bao1x | Confirm final target feature selection, then NIST AES-256 KAT through the hardware backend. |
| CryptoEd25519Kat | Pure-Rust Ed25519 with SCE SHA-512 in boot/security stack | Separate software KAT from any privileged mixed SCE+CPU KAT. |
| CryptoModularArithmeticKat | Pure-Rust Curve25519/P-256 paths found; no SCE PKE API found | Software KAT only; hardware PKE UNAVAILABLE. |
| SceDma | No public SCE DMA self-test API found in this audit | UNAVAILABLE pending a supported driver/resource API. |

## 7. Required architecture before implementation

1. Keep the kernel as the only owner of the physical TRNG. Add a bounded, read-only diagnostic interface at the trusted owner; do not create a second MMIO driver.
2. Distinguish normal conditioned random-service output from raw source samples in the report schema.
3. Do not expose raw entropy buffers to the companion or log them. Compute bounded diagnostic summaries in trusted code and zero temporary buffers.
4. Do not claim health-test status while Dabao's health/error opcodes are unimplemented.
5. Do not call sha2-bao1x from Welcome. First establish a privileged, single-owner SCE service/arbiter for ComboHash and its segment RAM, or run the test in an appropriate boot-time machine-mode context.
6. For AES, establish the final target's Cargo feature selection and prove the Zkn backend was selected before reporting a hardware PASS.
7. Treat HMAC, PKE and SCE DMA as unavailable until a complete supported driver is found.
8. Run public KAT vectors with disposable test keys only. Never read production key slots or use wallet secrets.
9. Keep software crypto KAT results distinct from hardware-accelerator KAT results.

## Source links pinned to the inspected Xous revision

- [Kernel Bao1x TRNG owner](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/kernel/src/platform/bao1x/rand.rs)
- [Kernel RawTrng syscall](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/kernel/src/syscall.rs)
- [Dabao TRNG service implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/trng/dabao.rs)
- [TRNG service dispatcher](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/servers/trng.rs)
- [Low-level SCE TRNG driver](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/sce/trng.rs)
- [SCE ComboHash selectors](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/sce/combohash.rs)
- [Hardware SHA-2 core](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/bao1x-boot/sha2-bao1x)
- [Baochip Ed25519 implementation](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/bao1x-boot/ed25519-dalek-bao1x)
- [Zkn AES backend](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/aes/src/zkn.rs)
- [Vault SHA-256 implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/apps/vault/libraries/crypto/src/sha256.rs)
- [Vault HMAC implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/apps/vault/libraries/crypto/src/hmac.rs)

This audit describes source-code capabilities and limitations only. It does not establish that any KAT has been run on the user's physical Baochip.




## Addendum: generic TRNG client test opcodes are not wired into Dabao
A follow-up source check found that services/trng/src/lib.rs exposes generic client methods set_test_mode() and get_test_data(), and services/trng/src/api.rs defines TestSetMode=8 and TestGetData=9 plus the broader Av/Ro/Both/Cprng test-mode enum. That generic client/server pair is used by the separate services/trng implementation (notably the precursor/renode implementation in services/trng/src/main.rs).

The Dabao HAL service uses a different local API in services/bao1x-hal-service/src/trng/mod.rs. Its Opcode enum contains only GetTrng, FillTrng, ErrorNotification, ErrorSubscribe, HealthStats and ErrorStats; it has no TestSetMode or TestGetData opcodes. Its Dabao Trng struct has an internal get_test_data() helper, but the Dabao server dispatcher does not call it or expose it. Therefore the generic client methods do not establish that raw test mode is available on the Dabao service. The generic client API and the Dabao server's local opcode/type definitions must not be conflated.



## 8. Existing known-answer and unit-test coverage audit

Inspected the pinned source files and repository tree for the exact revision above.

### AES

- `apps/vault/libraries/crypto/src/aes256.rs` contains NIST AES-256 ECB encrypt/decrypt vectors and additional software AES implementation tests.
- Its test imports `aes::Aes256`, and the `services/aes` crate selects the Zkn implementation only when the `bao1x` feature is enabled on RISC-V (or `vexii-test` is enabled).
- The `services/aes/src/zkn.rs` file contains the actual Zkn instruction implementation (`aes32esi`, `aes32dsmi`, etc.) but no local `#[cfg(test)]` KAT module was found in that file.
- The owner's `cargo tree -p vault -e features -i aes@0.8.4 --target riscv32imac-unknown-xous-elf` output shows `aes feature "default"` flowing through pddb/ctap-crypto, with no `aes feature "bao1x"`. Therefore the Vault build shown is not selecting the Baochip Zkn implementation. Its NIST vector tests are software AES tests for that feature graph.
- A separate BaoBaB hardware AES test should call the Zkn backend only after a build-level assertion proves `bao1x` is selected, and should use public NIST vectors for both encrypt and decrypt. Keep software AES KAT and Zkn AES KAT as separate report IDs/evidence.

### SHA-256 / SHA-512

- `apps/vault/libraries/crypto/src/sha256.rs` contains empty-message, split-update and multi-length known-answer tests, but it imports the generic `sha2::Sha256`.
- The owner's `cargo tree -p vault -e features -i sha2 --target riscv32imac-unknown-xous-elf` shows the generic sha2 crate used by Vault, including P-256 and ctap-crypto. This does not select `sha2-bao1x`.
- `bao1x-boot/sha2-bao1x/src/lib.rs` explicitly warns: "DO NOT USE IN ENVIRONMENTS WITH CONCURRENCY OR VIRTUAL MEMORY!!!" Its `core_api.rs` comments restrict unsafe fixed segment-memory access to single-threaded machine-mode environments.
- No `#[cfg(test)]` KAT suite was found in `sha2-bao1x` itself. Its public Digest interface is used by trusted boot/security code, but that is not a callable Welcome diagnostic API.
- Thus the existing Vault SHA vectors validate software SHA-256. A hardware SCE SHA-256/SHA-512 KAT requires a trusted single owner of ComboHash and its segment RAM, serialized requests, bounded completion and an explicit Xous IPC contract. Do not run it directly from Welcome.

### HMAC

- Vault `hmac.rs` has RFC-style software HMAC tests and imports the Vault `Hash256` trait; its test instantiates `hmac_256::<Sha256>` where `Sha256` is the generic software SHA implementation.
- No SCE HMAC driver or KAT was found. The ComboHash HMAC phase selectors are not a complete callable engine API.

### Ed25519

- `bao1x-boot/ed25519-dalek-bao1x/tests/ed25519.rs` contains extensive reference-vector and RFC8032-style tests.
- Its manifest depends on `sha2-bao1x` for SHA and `curve25519-dalek-bao1x` for curve arithmetic. The package describes itself as a pure-Rust Ed25519 implementation; it is not a dedicated PKE/Ed25519 hardware engine.
- These are crate tests and are not an ordinary runtime Xous diagnostic service. They can validate the software curve implementation and integration with the SCE SHA backend only in an appropriate controlled execution environment. Do not assume the test suite can run directly on the physical Xous target without checking its std/dev-dependency and MMIO requirements.

### Conclusion

The inspected source contains reusable public vectors for AES, SHA-256, HMAC and Ed25519, but most existing app-level tests are software tests. The actual Zkn AES implementation has no obvious local KAT module, and the SCE SHA crate has no ordinary safe Xous runtime KAT interface. The right next step is to create a trusted diagnostic adapter/service with backend identity and bounded requests—not to simply copy the existing Vault tests into Welcome.
