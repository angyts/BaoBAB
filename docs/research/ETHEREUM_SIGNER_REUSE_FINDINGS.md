# Ethereum signer reuse research findings

> **Current checkpoint — 10 December 2026:** Earlier ephemeral-only recommendation is superseded for experimental Sepolia wallet lifecycle by wrapped persistent entropy implementation. Production confidentiality, restore, signing and broadcast remain pending. See [10 December wallet/BIO checkpoint](../research/WALLET_BIO_CHECKPOINT_2026-12-10.md) for evidence, current allocation and next UAT. Historical sections below are retained for provenance where applicable.

## 2026-12-10 SGT — physical crypto checkpoint and binding requirements
Supersedes earlier accelerator availability assessments, not wallet security gates. Evidence: [physical checkpoint](https://github.com/angyts/baobab-hardware-tests/blob/4a492dee4ec2b32b7a38c5c410a59f8173a7fde7/crypto/2026-12-09/PHYSICAL_CHECKPOINT.md), experimental build d9edecd, Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with pre-#1021 USB rollback.
- Software RustCrypto remains default. CPU AES and SCE are explicit selectable backends for comparative testing; never silently substitute software when measuring hardware. CPU AES compiled in latest image, not timed in latest session.
- SCE Keccak public fixtures and eight sizes physically passed; median 0.138 ms for 3 bytes, 4.328 ms for 4096 bytes. Exact Ethereum Keccak padding, not SHA3 padding.
- Original CrossBar PKE C driver compiled, linked and executed cache workaround; preflight mode=0 clocks=0x1f busy=0 done=8 errors=0. Returned rc=-1 stage=1 status=0x8 before ECC initialization. No PKE arithmetic or ECDSA qualification. Preserve original manufacturer algorithms and audit platform adaptations against upstream Xous primordial/sce_rsa.rs. Do not enable for wallet secrets.
- One trusted HAL owner serializes shared SCE RAM and engines; kernel retains TRNG. No global reset, security downgrade, external DMA, boot/fuse/counter changes. Bounded waits, quarantine on failure, public fixtures only, no secret or keystroke logging. Mapping success is not proof of ownership.
- Require independent KATs, full-width ECC, field/order multiply and inverse, then ECDSA sign/verify/recover and negative cases, side-channel review, memory cleanup, authorization and entropy/storage gates before secret use. Record median/p95/max/raw samples, distinguish end-to-end from primitive latency. Add short/full modes and cancellation; disconnect is not cancellation.
- Next: decode FR 0x8, audit cache workaround/MIMMCR, register acknowledgements, RAM bounds and ownership; restore TRNG diagnostic (missing in latest console). Preserve verified USB rollback and matching loader. No more physical tests tonight. Restore known-good signer images before resuming signer UAT if experimental images remain installed.

---


**Research date:** 9 December 2026 (Singapore time)  
**Implementation deadline:** night of 12 December 2026 (Singapore time)  
**Scope:** Research only. No application, firmware, build, kernel, bootloader or security-policy code was changed.  
**Pinned Xous revision:** `betrusted-io/xous-core@bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`

> **Decision:** Preserve the already demonstrated Mac → USB → Dabao console → Xous IPC → Ethereum app → pong architecture. Keep the Ethereum signer in the existing app process. Selectively reuse the Ethereum Foundation `common-eth-signer` primitives and RustCrypto libraries, use Xous's existing entropy path, and keep a disposable wallet in RAM for the hackathon. Do not increment one-way counters or attempt persistence on bare Dabao. **Critical blocker:** Dabao has no trusted display. A USB serial terminal is displayed by the untrusted host and cannot support secure human-readable transaction approval. Do not enable transaction signing until an independent trusted review display/input path exists.

---

## 1. Executive summary

### 1.1 Existing architecture to preserve

BaoBAB's Ethereum application is currently a minimal detached Xous application. Its manifest pins Bao1x API to the exact Xous revision stated above and currently has no Ethereum crypto dependencies. The project reports successful physical communication:

```text
Mac → USB → Dabao console → Xous IPC → Ethereum application → pong
```

This is an important working milestone. Do not merge the signer into the console, replace the IPC boundary, add a third detached process, or upgrade the Xous revision during the final three days.

Sources:
- [BaoBAB Ethereum application manifest](https://github.com/angyts/BaoBAB/blob/main/firmware/apps/ethereum/Cargo.toml)
- [BaoBAB Ethereum application](https://github.com/angyts/BaoBAB/tree/main/firmware/apps/ethereum)
- [BaoBAB TRNG/crypto API audit](https://github.com/angyts/BaoBAB/blob/main/docs/design/TRNG_CRYPTO_API_AUDIT.md)
- [Pinned Xous commit](https://github.com/betrusted-io/xous-core/commit/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9)

### 1.2 Main findings

| Area | Finding | Recommendation |
|---|---|---|
| Baochip entropy | Xous already owns the hardware TRNG and exposes conditioned random output | Reuse the pinned Xous API; do not map TRNG registers or add a new process |
| Xous keystore | A Gen-2 keystore service exists, including hardware key-wrap/oracle functions | Do not mistake it for a general wallet database |
| Dabao persistence | The pinned Dabao board definition has no external flash and sets PDDB length to zero | RAM-only wallet for the hackathon |
| Security counters | OWC is for boot/update/developer trust state, not wallet creation | Do not increment any counter |
| Ethereum primitives | Foundation common signer has BIP39/BIP32, addresses, RLP decoding and recoverable ECDSA | Reuse selected pure modules with strict adaptation |
| Transaction review | BitBox02 has defensive ERC-20 `transfer` parsing and review examples | Reference/adapt checks, not its hardware stack |
| RailBao | Real Xous/Dabao precedent, but explicitly a blind-signing burner and uses a later Xous API | Reference only; do not fork |
| Hardware approval | Bare Dabao has no trusted display | Signing is blocked until trusted review can be displayed on-device |
| Size | App partition is 872.75 KiB; RailBao reports 805 KiB for its entire app image | Measure BaoBAB after every dependency increment; no BaoBAB size result exists yet |

### 1.3 Minimum credible hackathon target

For the remaining time, the lowest-risk direction is:

- Generate a disposable 24-word BIP39 wallet from the existing Xous-conditioned entropy source.
- Derive one fixed Ethereum account path, initially `m/44'/60'/0'/0/0`.
- Keep entropy, seed and private-key material only in zeroizing RAM buffers.
- Parse only unsigned EIP-1559 type-2 transactions for Sepolia (chain ID `11155111`).
- Derive review fields on-device from the exact transaction bytes. Never trust host-provided transaction names or summaries.
- Initially support only ETH transfer and, after dedicated testing, narrowly decoded ERC-20 `transfer(address,uint256)`. Keep `approve(address,uint256)` disabled until spender and allowance review is implemented.
- Reject legacy, replay-anywhere, EIP-7702, EIP-191, EIP-712, contract creation, unknown calldata, malformed RLP and arbitrary digests.
- Store the digest and parsed transaction as a one-use pending review. Approval must refer to that pending record, not a new host-supplied transaction.
- Do not persist the seed or change any hardware security counter.

**Hardware gate:** Without a trusted display, the device cannot reliably show the human what it is authorizing. Hash-binding a button press to bytes is not enough if the host screen can lie about those bytes. Keep the signing path disabled until this issue is resolved.

---

## 2. Research scope and evidence

### 2.1 Immutable source references inspected

| Project | Revision inspected | Source review |
|---|---|---|
| BaoBAB | Current default branch | Required project docs, Ethereum app manifest/source and TRNG/crypto audit |
| Xous core | `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9` (13 May 2026) | Dabao offsets, boot security model, kernel RNG, Dabao TRNG service, keystore API and feature flags |
| Ethereum Foundation | `34512d4dd2c06514d6c8204203c0b4c935e58455` (24 Oct 2026) | `common-eth-signer` modules, manifests, decoder, signing code, tests and DC34 application |
| RailBao | `btchip/RailBao@59b57e25a6f530962a70740af3e172491a988368`; device branch head `130ed38bc340c7cdd34d055606aeb88d1eec9848` | Project README, real device signer README, Cargo manifest, seed storage and request handling |
| BitBox02 | `cbcce4002c5617727d9b7f5d3afa82035bf25d39` | BIP39 and Ethereum transaction review implementation |
| RustCrypto | k256 0.13.x, sha3 0.10.x, bip39 2.x, bip32 0.5.x, zeroize 1.x | API/dependency direction; not compiled against BaoBAB here |

A pinned source link is the evidence anchor. Branch names are useful for navigation but should not become unreviewed dependency pins.

### 2.2 What this audit does not prove

This was source and documentation inspection, not a formal security audit, entropy certification, side-channel evaluation, fuzz run, or cross-compilation exercise. I did not build BaoBAB with the proposed dependencies, measure its SRAM high-water mark, measure stack use, measure the final image size, or prove constant-time behavior for this target. No such results are claimed below.

---

## 3. Baochip and Xous security

### 3.1 TRNG and conditioned randomness

Relevant pinned sources:

- [Kernel Bao1x random implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/kernel/src/platform/bao1x/rand.rs)
- [Dabao TRNG implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/trng/dabao.rs)
- [TRNG server](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/servers/trng.rs)
- [Bao1x SCE TRNG HAL](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/sce/trng.rs)

Xous owns the hardware random source. The kernel-side implementation maintains a ChaCha8 CSPRNG state and periodically mixes new hardware-derived random input. The Dabao service also exposes `GetTrng` and `FillTrng` operations. Its Dabao implementation seeds a ChaCha8 generator from values obtained via `xous::create_server_id()` and periodically reseeds it.

The low-level TRNG HAL source contains comments about small statistical biases and TODO paths for other modes. This reinforces that applications should use the existing Xous interface rather than operate the peripheral directly.

One limitation: in the Dabao branch of the service, `ErrorNotification`, `HealthStats` and `ErrorStats` operations are `unimplemented!()`. Do not claim that the app can query those health/error statistics on this board.

**Recommendation:** use the existing random API that the current BaoBAB/Xous image already exposes. Do not map raw TRNG registers, create a second random service, implement a home-made conditioner, or copy Foundation's external callback RNG literally. If a dependency needs `rand_core::CryptoRng`, add a small adapter around the existing Xous random-fill API only after confirming its exact pinned API compiles.

Junior Rust analogy: Xous owns the hardware and offers an OS-level random service. The Ethereum app asks for bytes, much like an ordinary application asks its operating system for randomness; it does not take direct ownership of the peripheral.

### 3.2 Keystore and application secrets

Pinned source files:

- [Keystore Cargo manifest](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/keystore/Cargo.toml)
- [Keystore library](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/keystore/src/lib.rs)
- [Dabao/Baosec keystore store implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/keystore/src/platform/baosec/store.rs)
- [Keystore IPC server](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/keystore/src/platform/baosec/server.rs)
- [Pinned Gen-2 keystore API](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/keystore-api/src/gen2_api.rs)

The pinned Xous repository contains a real Gen-2 keystore service with a `board-dabao` Cargo feature. Its implementation maps hardware RRAM and one-way counters, derives a master key and offers AES oracle/key-wrapping functionality. This is a security service, not a generic filesystem or guaranteed wallet-seed database.

The pinned Gen-2 public API exposes operations for AES oracle, AES key wrapping, ephemeral secrets, flags, one-way counters, bootwait and developer state. It does **not** expose the later `AppKey` / `AppKeyOp` API used by current RailBao. The volatile-secret client paths inspected are not a ready persistent wallet API either.

Do not invent application-slot indices or port RailBao's app-key code onto this revision. The public API and firmware revision must match.

### 3.3 Persistent storage on bare Dabao

Pinned source: [Dabao board offsets](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/offsets/dabao.rs).

The board definition explicitly notes no external SPI flash, no external RAM, no PDDB, and sets `PDDB_LEN = 0`. Therefore:

- The Foundation DC34 app's PDDB seed-storage module is not portable to bare Dabao.
- Baosec capabilities must not be assumed on a Dabao board.
- The existing keystore's hardware-root functions do not automatically provide a general persistent blob store.
- No plaintext seed should be written to a host file, ordinary storage area or unqualified RRAM location.

**Recommendation: RAM-only ephemeral wallet for the hackathon.** Use a zeroizing buffer for entropy, seed and signing key. Discard it when the signer process exits or device reboots. Clearly state that this disposable test wallet is not recoverable.

### 3.4 One-way counters, anti-rollback and developer mode

Pinned sources:

- [Common Bao1x security offsets](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/offsets/common.rs)
- [Dabao-specific offsets](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/offsets/dabao.rs)
- [Baochip security model](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/README-baochip.md#security-model)

Xous defines one-way counters for boot/update anti-rollback state and flags such as developer mode and system boot setup. The security documentation describes a developer-signed image anywhere in the boot chain causing a trust-domain transition: Baochip-managed root secrets may be erased and a developer-device counter incremented. Boot1 lockdown is another boot trust operation.

**Creating an Ethereum wallet does not require incrementing any hardware security counter.** BIP39 generation, BIP32 derivation and ECDSA signing are ordinary application operations. The inspected source gives no reason to advance a boot, firmware, developer-mode or OWC counter when creating a wallet.

The keystore manifest gates counter increments behind `owc-inc`, disabled by default, and comments that the API can be used to grief the security layer. Leave it disabled.

For the hackathon:
- do not call OWC increment APIs;
- do not change developer mode, lockdown, bootwait, Boot1 or key manifests;
- do not change fuses or bootloader state;
- do not introduce a wallet counter;
- do not conflate developer firmware trust with an Ethereum key.

### 3.5 Process isolation and IPC

Dabao runs a full Xous kernel with detached applications. Preserve the existing process boundary: the Ethereum app owns private-key buffers and accepts only typed, bounded IPC messages. The console, USB host, host-supplied transaction descriptions and all IPC values are untrusted.

A Xous server name is a rendezvous mechanism; it is not proof that the connecting caller is an authenticated trusted UI. MMU/process isolation helps separate process memory, but does not make a parser correct or a host-rendered screen trustworthy.

Signer IPC policy:
- preserve the current ping/pong and service identity;
- whitelist fixed operations;
- validate message length, ranges and trailing bytes;
- reject unknown operations;
- never return entropy, seed or private-key bytes over IPC;
- do not expose a generic `sign_hash(bytes32)` operation;
- bind any approval to the exact transaction bytes already parsed inside the signer.

### 3.6 Hardware crypto acceleration

The BaoBAB audit and pinned Xous source do not establish a normal application-level secp256k1/ECDSA hardware API. Hardware AES and low-level hash/security facilities exist in other platform services, but they are not a ready Ethereum signing engine. Do not access crypto MMIO directly or write custom curve/hash code.

**Use standard Rust crypto crates for Ethereum algorithms.**

---

## 4. RailBao source-level investigation

### 4.1 Actual project repositories

RailBao's public project page is [ETHGlobal RailBao](https://ethglobal.com/showcase/railbao-1gz22). Its source identifies these actual repositories:

- [Project README: btchip/RailBao](https://github.com/btchip/RailBao)
- [Dabao signer branch: btchip/ethereum-app/tree/dabao-railgun](https://github.com/btchip/ethereum-app/tree/dabao-railgun)
- [Host wallet branch: btchip/rsgun-wallet/tree/dabao](https://github.com/btchip/rsgun-wallet/tree/dabao)

The device signer branch head inspected was [commit `130ed38bc340c7cdd34d055606aeb88d1eec9848`](https://github.com/btchip/ethereum-app/commit/130ed38bc340c7cdd34d055606aeb88d1eec9848).

### 4.2 What the source implements

The actual device implementation is `dabao-app-railgun-signer` in the `btchip/ethereum-app` repository. Important files:

- [Signer README](https://github.com/btchip/ethereum-app/blob/130ed38bc340c7cdd34d055606aeb88d1eec9848/dabao-app-railgun-signer/README.md)
- [Cargo manifest](https://github.com/btchip/ethereum-app/blob/130ed38bc340c7cdd34d055606aeb88d1eec9848/dabao-app-railgun-signer/Cargo.toml)
- [Main signer source](https://github.com/btchip/ethereum-app/blob/130ed38bc340c7cdd34d055606aeb88d1eec9848/dabao-app-railgun-signer/src/main.rs)

The source contains:
- a storage abstraction backed by keystore application slots;
- `load()` which checks a magic header and hash derived from entropy;
- `fresh_entropy()` combining a `getrandom` buffer and kernel server-ID entropy;
- `load_or_create()`, writing the entropy slot first and validity header second, then reading back and checking;
- a `Zeroizing<[u8; 64]>` BIP39 seed;
- Ethereum address derivation, ERC-4527 request handling and signing;
- Railgun-specific key derivation/signing and USB HID/TCP emulator transports.

The two-slot write-last-header scheme is a crash-consistency pattern. It is not encryption: the entropy itself is stored in the slots. It should not be copied into BaoBAB as a “secure storage” implementation.

### 4.3 Compatibility with BaoBAB

RailBao's manifest uses Xous 0.9.71 / names API 0.9.72 and enables `keystore-api` features `gen2` and `app-keys`. Its `main.rs` calls `AppKeyOp` at application slot indices 132 and 133. The pinned BaoBAB Xous revision exposes a Gen-2 API but does not expose this later app-key interface. RailBao also patches `getrandom` to its own newer Xous checkout.

Thus its source is not a drop-in match for BaoBAB's pinned Xous tree.

The RailBao project README says it is a **burner** with no screen and no transaction review. Its signer README says there is no PIN or recovery phrase and that anyone with access to the USB port can sign arbitrary requests and export viewing keys. It explicitly recommends test networks and small amounts. It reports end-to-end Sepolia flows in the Xous emulator, while its real-hardware test checklist remains outstanding.

The signer Cargo manifest includes many Railgun-specific crypto dependencies (including Poseidon/arkworks-related components) and its own USB HID transport. BaoBAB does not need those features or a new transport boundary.

The RailBao README reports an app image of 805 KiB (824,064 bytes) against a nominal Dabao app region of about 873 KiB. It reports that a full Poseidon build reached 1,041 KiB and did not fit, so the project trimmed unused Poseidon parameter widths. This is the **whole RailBao image**, not a measurement of its Ethereum signer alone or BaoBAB. The nominal gap is small and should be treated as a warning, not a portable size prediction.

**Disposition:**
- Overall Xous/Dabao build and service pattern: **Reference only**.
- Two-slot commit-marker idea: **Reference only**, not a recommendation to persist the BaoBAB seed.
- RailBao signer protocol and signing: **Reference only**.
- Full RailBao app fork: **Avoid** (blind signing, different Xous APIs, extra unrelated crypto and transport).

The project repo uses Apache-2.0; the signer package declares MIT OR Apache-2.0. Preserve upstream notices and inspect file-level SPDX headers before reuse.

---

## 5. Ethereum Foundation signer source review

Repository: [ethereum/ethereum-app](https://github.com/ethereum/ethereum-app)  
Commit inspected: [34512d4dd2c06514d6c8204203c0b4c935e58455](https://github.com/ethereum/ethereum-app/commit/34512d4dd2c06514d6c8204203c0b4c935e58455)

### 5.1 The reusable boundary

The best target is `common-eth-signer`, not the whole repository. It is split into five crates:

| Crate | Responsibility |
|---|---|
| `signer-core` | Shared transaction/message types, digests and errors |
| `signer-decoding` | ERC-4527 CBOR and unsigned transaction decoding |
| `signer-signing` | BIP39/BIP32 derivation, Ethereum address and ECDSA signatures |
| `signer-displaying` | UI-independent confirmation view model and confirmation trait |
| `device` | End-to-end flow orchestration and host test entry point |

The workspace declares `MIT OR Apache-2.0`. Preserve upstream file headers and licence terms if reusing code.

### 5.2 Important source paths and functions

| Functionality | Exact source path | Functions / behavior |
|---|---|---|
| BIP39 entropy → seed | `common-eth-signer/crates/signing/src/seed.rs` | `seed_from_entropy()` uses `Mnemonic::from_entropy` and `to_seed()` |
| BIP32 child derivation | same | `derive()`, `key_from_seed()`, `key_from_entropy()` |
| Ethereum address | same | `address_of_public()` Keccak hashes uncompressed public-key bytes excluding `0x04` and uses the final 20 bytes |
| Transaction signing hash | `common-eth-signer/crates/signing/src/hashing.rs` | `signing_hash()` selects EIP-191, EIP-712 or tx digest |
| Recoverable ECDSA | `common-eth-signer/crates/signing/src/sign.rs` | `sign_request()` calls `sign_prehash_recoverable()`; `v_value()` maps recovery ID |
| CBOR request | `common-eth-signer/crates/decoding/src/request.rs` | `decode_sign_request()` validates request fields and chain binding |
| RLP transactions | `common-eth-signer/crates/decoding/src/tx.rs` | `decode_legacy()`, `decode_eip1559()`, `decode_eip7702()`, `decode_typed_tx()` |
| Core types and chain check | `common-eth-signer/crates/core/src/request.rs` | `DecodedTx` and `SignRequest::validate_chain_binding()` |
| Confirmation view model | `common-eth-signer/crates/displaying/src/view_model.rs` | `build_view_model()` and `tx_view()` |
| Orchestration | `common-eth-signer/crates/device/src/flow.rs` | `run_signing_flow()` does decode → derive → verify → confirm → sign |

Example from upstream seed code:

```rust
pub fn seed_from_entropy(entropy: &[u8], passphrase: &str)
    -> Result<[u8; 64], SignerError>
{
    let mnemonic = Mnemonic::from_entropy(entropy).map_err(derivation_err)?;
    Ok(mnemonic.to_seed(passphrase))
}
```

The bytes are BIP39 entropy. The library constructs a mnemonic and derives the 64-byte BIP39 seed. In BaoBAB, keep entropy and seed in zeroizing wrappers and avoid unnecessary clones.

Example from upstream signing code:

```rust
let (signature, recovery_id) = key
    .sign_prehash_recoverable(hash.as_slice())
    .map_err(|e| SignerError::Signing(e.to_string()))?;
```

The ECDSA library returns the signature plus a recovery ID. Ethereum serialization needs that recovery ID for parity/legacy `v` encoding. Do not expose this operation as a generic IPC request.

### 5.3 Important gaps and security adaptation required

The inspected Foundation implementation is a prototype with a wider signing surface than BaoBAB should expose:

- It accepts legacy transactions without EIP-155 chain ID and deliberately labels them replay-anywhere. BaoBAB must reject them.
- It accepts legacy, EIP-1559, and EIP-7702 typed transactions. BaoBAB MVP must accept only type 2 on Sepolia.
- It supports EIP-191 and EIP-712. BaoBAB MVP must reject them.
- It displays basic transaction fields, calldata hex and a calldata digest. This is not a complete human-readable ERC-20 transfer/approve review system.
- The Foundation `device/src/rng.rs` uses a `target_os = "none"` `device_trng_fill` external C callback for `getrandom`. BaoBAB has no such callback; use the Xous random API instead.
- Its end-to-end tests include headless auto-approval. Those tests are useful for software testing, not proof of physical human approval.
- The full workspace includes Alloy and UI dependencies that BaoBAB does not need.

**Parser caution:** the inspected `decode_eip1559()` and `decode_eip7702()` bodies decode fields but do not visibly enforce that the input slice has been fully consumed. Add full-consumption, canonical-encoding and trailing-byte tests before using this decoder in a security boundary.

**Recommendation:** selectively reuse/adapt the common core, BIP39/BIP32/address functions, type-2 parser and ECDSA encoding after shrinking the allowed data kinds. Do not fork the full repository or its Xous app.

### 5.4 DC34 Ethereum application is a different integration

The Foundation repository also contains `dc34-app-eth-signer`. It is not a drop-in for bare Dabao:

- It uses PDDB for persistent entropy storage in `src/storage.rs`.
- It depends on Xous/board/UI components at revision `616bf65f6e379165464f50b1e79ec42aff77a683`, not BaoBAB's pinned `bcfdca4`.
- Its actions use Modals, UX graphics, display and button-oriented flows associated with a Baosec-class device.
- Bare Dabao defines no PDDB backing storage.

Use DC34 as a reference for how to wrap the common signer in an Xous app and how BIP39 backup UX might work on a device with the required hardware. Do not port the whole application into BaoBAB's minimal app.

---

## 6. BitBox02 transaction-review reference

Repository: [BitBoxSwiss/bitbox02-firmware](https://github.com/BitBoxSwiss/bitbox02-firmware)  
Commit inspected: [cbcce4002c5617727d9b7f5d3afa82035bf25d39](https://github.com/BitBoxSwiss/bitbox02-firmware/commit/cbcce4002c5617727d9b7f5d3afa82035bf25d39)

Relevant files:

- [Ethereum transaction signing and review](https://github.com/BitBoxSwiss/bitbox02-firmware/blob/cbcce4002c5617727d9b7f5d3afa82035bf25d39/src/rust/bitbox02-rust/src/hww/api/ethereum/sign.rs)
- [BIP39 helpers](https://github.com/BitBoxSwiss/bitbox02-firmware/blob/cbcce4002c5617727d9b7f5d3afa82035bf25d39/src/rust/bitbox02-rust/src/bip39.rs)
- [Rust crate manifest](https://github.com/BitBoxSwiss/bitbox02-firmware/blob/cbcce4002c5617727d9b7f5d3afa82035bf25d39/src/rust/bitbox02-rust/Cargo.toml)

### 6.1 ERC-20 transfer parsing

The BitBox02 `parse_erc20()` helper in `ethereum/sign.rs` checks:
- outer ETH value is zero/empty;
- calldata length is exactly 68 bytes;
- method selector is `0xa9059cbb` (`transfer(address,uint256)`);
- the address ABI word has twelve leading zero bytes;
- token amount is non-zero.

The caller then verifies token metadata and builds a review flow. For unknown or ambiguous tokens it shows the contract address and does not invent a trusted token identity or unit.

This is a good defensive pattern to adapt. The BitBox review code inspected does **not** show an equivalent ERC-20 `approve` decoder. BaoBAB should not claim that approve handling is already solved by copying this file.

For `approve(address,uint256)`, selector is `0x095ea7b3`. A BaoBAB decoder must show both spender and full allowance; max `uint256` should be clearly identified as unlimited and rejected by default for the MVP.

### 6.2 BIP39 zeroization pattern

BitBox's BIP39 code uses `Zeroizing<String>`, `Zeroizing<Vec<u8>>` and `Zeroizing<[u8; 64]>` for mnemonic and seed material. It has an async seed derivation that yields during each PBKDF2 iteration for responsiveness. BaoBAB may not need that async design in the MVP, but the secret-buffer handling pattern is worth following.

The BitBox firmware is not portable as a whole: it uses its own board/HAL/UI and `bitbox-secp256k1` integration. Its inspected Rust crate is Apache-2.0. Reuse its logic as reference and preserve source attribution if adapting any code.

---

## 7. Crypto dependency guidance

### 7.1 Candidate minimal set

Start with the smallest dependency changes possible in the *existing* Ethereum app:

- `k256 0.13` with `ecdsa` only;
- `sha3 0.10` and the `Keccak256` implementation (Ethereum Keccak, not SHA3-256);
- `bip39 2.x` with English wordlist and only required features;
- `bip32 0.5.x` with the secp256k1/k256 path and minimal features;
- `zeroize 1.x` for entropy, BIP39 seed and key lifetimes;
- only the Alloy primitive/consensus/RLP crates required if adopting the Foundation decoder.

This is a proposed set, **not a proven Cargo configuration**. The exact Xous target build remains outstanding.

### 7.2 Avoid another getrandom failure

The Foundation workspace requests `getrandom = 0.2` with the `custom` feature. Its device callback uses an external `device_trng_fill` C symbol. That is not the BaoBAB Xous API. Its current dependency lock contains multiple getrandom versions; importing the workspace wholesale risks reintroducing target/backend incompatibilities already encountered by BaoBAB.

Implementation sequence:
1. Before enabling a new dependency, inspect `cargo tree -e features`.
2. If getrandom appears, run `cargo tree -i getrandom` to identify who enabled it.
3. Disable unused default features before attempting a patch.
4. If getrandom remains required, explicitly evaluate the compatible implementation in the *pinned* Xous checkout.
5. Pin the selected implementation and version, keep the lockfile, and verify the Xous target build.
6. Do not add the Foundation C callback unless a correct Xous implementation is actually supplied.

### 7.3 Use standard cryptography

Use k256 for secp256k1 ECDSA, standard BIP39/BIP32 crates for derivation, and Keccak from `sha3` or the selected Alloy implementation. The Foundation code demonstrates recoverable ECDSA signing via `sign_prehash_recoverable()`. Do not implement curve arithmetic, RFC6979 nonce generation, low-S normalization, Keccak or mnemonic algorithms yourself.

---

## 8. Defensive transaction review policy

The cryptography should be conventional and reused. BaoBAB's novel work should be the defensive review policy.

### 8.1 Host is untrusted

The host may provide raw unsigned transaction bytes and descriptive text. The signer must parse the bytes itself and derive every review field from the parsed transaction. Host labels, token symbols, recipient names and fee descriptions are never authorization data.

The signer should bind a review record to:
- the exact unsigned transaction byte string;
- a digest over those exact bytes;
- type and chain ID from the actual transaction;
- sender account derived locally;
- recipient or contract;
- value, nonce, gas limit and fee fields;
- access list if supported;
- calldata and the decoded selector/arguments, when recognized.

The raw-tx digest must not be confused with the Foundation/ERC-8213 *calldata digest*. The latter hashes a length prefix and calldata; it is a useful display digest but not an exact unsigned-transaction identity.

### 8.2 MVP allowlist

| Transaction/request | Policy |
|---|---|
| EIP-1559 type 2, body chain ID 11155111 | Eligible for parser/review |
| ETH transfer, empty calldata, non-zero destination | Eligible for review |
| ERC-20 `transfer(address,uint256)` | Eligible only after strict ABI and contract handling |
| ERC-20 `approve(address,uint256)` | Reject until dedicated spender/allowance review; reject unlimited approval by default |
| Legacy / EIP-155 / pre-EIP-155 | Reject |
| Legacy without chain ID / replay-anywhere | Reject |
| EIP-7702 type 4 | Reject |
| EIP-191 / `personal_sign` | Reject |
| EIP-712 typed data | Reject |
| Contract creation | Reject |
| Unknown transaction type / unknown calldata | Reject |
| Host-provided transaction summary | Never trusted |
| Generic hash or arbitrary digest request | No API; reject |

Require Sepolia chain ID `11155111` in the transaction itself. If an outer envelope includes a chain ID, it must agree. Reject if missing where the selected format requires it, mismatched, out of range or non-Sepolia. Do not expose a network selector for a Sepolia-only signer.

### 8.3 ERC-20 parsing rules

For `transfer(address,uint256)`:
- exact selector `0xa9059cbb`;
- exact calldata size 68 bytes;
- first 12 bytes of the ABI address word zero;
- outer ETH value zero;
- display full token-contract and destination addresses;
- only apply symbol/decimal metadata if locally trusted; otherwise show raw amount and say decimals unknown.

For `approve(address,uint256)`:
- exact selector `0x095ea7b3`;
- exact 68-byte calldata and canonical padding;
- display token contract, spender and exact allowance;
- identify max `uint256` as unlimited;
- reject unlimited approval by default;
- do not trust host-supplied token symbol or decimals.

### 8.4 Exact-byte approval state

The signer process should maintain a pending review object, not a boolean flag detached from the transaction:

```rust
enum ReviewState {
    Idle,
    Pending {
        raw_digest: [u8; 32],
        tx: ReviewedSepoliaTx,
    },
    Approved {
        raw_digest: [u8; 32],
    },
}
```

A Rust `enum` is a tagged set of possible states. This makes the allowed transitions explicit.

The approve event must refer to the stored `Pending` transaction. It must not carry a replacement transaction. Approval is single-use and expires when cancelled, timed out, replaced or mutated. Verify the digest once more immediately before signing.

**Display blocker:** this only binds the approval event to a byte string. It does not tell the user what the bytes mean. A host terminal can show one recipient while sending another. The device must display its own decoded transaction through a trusted screen, with a trusted physical input. A physical button press without a trusted display is insufficient for clear-signing.

---

## 9. Resource and build constraints

### 9.1 Known facts

- BaoBAB's current app partition is reported as approximately 872.75 KiB.
- The pinned Xous Dabao offsets define an application RRAM region and no external flash/PDDB.
- RailBao reports 805 KiB (824,064 bytes) for its full app image. This is an upstream number, not measured here.
- RailBao says full Poseidon parameter inclusion resulted in 1,041 KiB and exceeded its region, so it trimmed unused widths.
- No BaoBAB build size with k256, BIP39/BIP32 or Alloy was measured in this research.
- No SRAM high-water mark or stack-depth measurement for this signer was found.

### 9.2 Qualitative impact estimate only

| Component | Relative risk/cost | Notes |
|---|---|---|
| k256 ECDSA | Medium | Pure Rust elliptic-curve code; no BaoBAB size measurement |
| BIP39 wordlist/PBKDF2 | Medium | Wordlist data plus derivation code |
| BIP32 | Low–medium | HMAC/SHA-512 dependencies |
| Keccak | Low–medium | No final section measurement |
| Alloy decoder graph | Potentially high | Keep only required primitive/consensus/RLP crates |
| CBOR/serde | Medium | Required only if keeping ERC-4527 envelope |
| Slint/UI toolkit | High and unnecessary | No Dabao display; avoid |
| Railgun Poseidon/arkworks/BN254 | Very high and unnecessary | RailBao itself trimmed the dependency to fit |
| Full DC34 app | High and wrong board | Brings PDDB/UI/board dependencies |

Turn off unused default features only where the dependency's API permits it. Do not add Slint, Railgun crypto, wallet networking, or broad provider/client libraries. Record image size after each dependency step.

### 9.3 Keep two processes, not three

Do not introduce a new TRNG process, wallet manager process or display process. The currently working processes are:
1. Dabao console;
2. Ethereum signer application.

Use the existing Xous entropy service/client in the signer application. Preserve the current IPC path.

### 9.4 Build gates after every increment

Run and record:
- `cargo tree -e features`;
- `cargo tree -i getrandom` when relevant;
- exact Xous-target compile;
- linked ELF and final app image size;
- unit tests for the new module;
- physical console ping/pong regression.

A successful host build or unit test does not establish that the RISC-V Xous image compiles or fits.

---

## 10. Reuse recommendations

| Source/code | Disposition | Reason |
|---|---|---|
| Existing BaoBAB console↔Ethereum IPC | **Reuse unchanged** | Already physically demonstrated |
| Pinned Xous entropy API | **Reuse unchanged** | Existing board-owned random path |
| Foundation `signer-core` | **Reuse with adaptation** | Useful typed transaction structures; narrow payload surface |
| Foundation BIP39/BIP32 and address helpers | **Reuse with adaptation** | Standard derivation with reusable vectors; apply zeroization |
| Foundation recoverable ECDSA serialization | **Reuse with adaptation** | Recheck chain/transaction policy before calling |
| Foundation transaction decoder | **Reuse with adaptation** | Add full-consumption/canonical parser checks and strict type allowlist |
| Foundation view model | **Reference only** | Useful field selection, but insufficient UI for Dabao |
| Foundation generic device flow | **Reference only** | Has auto-approve/headless abstractions and broader payload set |
| Foundation RNG callback | **Avoid verbatim** | Expects a C symbol Xous does not provide |
| Full Foundation workspace / DC34 app | **Avoid** | Too many dependencies, different Xous revision and board/storage |
| RailBao signer | **Reference only** | Valuable Dabao precedent, but blind signer and later Xous APIs |
| RailBao app-key storage | **Avoid on pinned Xous** | `AppKeyOp` not present in pinned public Gen-2 API |
| BitBox02 ERC-20 parser/review | **Reference only / adapt** | Good canonical ABI and review model; HAL/UI not portable |
| Full BitBox02 app/HAL | **Avoid** | Different MCU, board and custom crypto bindings |
| RustCrypto k256/sha3/zeroize | **Reuse as dependencies** | Established standard implementations; trim features and verify Xous build |
| Custom crypto implementations | **Avoid** | No reason to invent cryptographic algorithms |

---

## 11. Ordered integration plan (micro-steps)

Each step should compile before proceeding. Preserve a known-good commit after every successful increment.

### Phase 0 — freeze the existing milestone
1. Verify the physical `eth ping` still returns `pong`.
2. Record the exact known-good commit and current image size.
3. Confirm Ethereum app still uses Xous `bcfdca4`.
4. Make no architecture changes.

**Acceptance:** original IPC ping/pong still works.

### Phase 1 — dependency probes
1. Add only `k256 0.13` with the `ecdsa` feature.
2. Cross-compile the current Ethereum app.
3. Inspect the feature graph and getrandom dependencies.
4. Add `sha3` separately and compile.
5. Add `zeroize` separately and compile.
6. Record final ELF/app image size after each step.

**Acceptance:** each isolated dependency change builds without breaking ping/pong.

### Phase 2 — fixed crypto vectors
1. Use a test-only fixed scalar, never compiled into release firmware.
2. Verify the expected uncompressed public key and Ethereum address.
3. Test Ethereum Keccak vectors (not SHA3-256).
4. Sign a known 32-byte prehash using recoverable ECDSA.
5. Verify recovered public key/address.
6. Verify low-S normalization and deterministic signature behavior.

**Acceptance:** host vectors pass and cross-target build passes.

### Phase 3 — BIP39/BIP32
1. Add BIP39 with only the English wordlist and minimal features.
2. Test 16-byte and 32-byte entropy to 12/24-word mnemonic.
3. Test BIP39 seed derivation against official vectors.
4. Add BIP32 derivation for `m/44'/60'/0'/0/0`.
5. Compare the known all-zero test vector address `0x9858EfFD232B4033E47d90003D41EC34EcaEda94` (test vector only).
6. Ensure entropy and derived seed buffers are zeroized.

**Acceptance:** deterministic vectors pass; no seed material is logged.

### Phase 4 — device entropy, RAM only
1. Use the existing pinned Xous-conditioned random API.
2. Fill a fixed-size entropy buffer and fail closed on error.
3. Generate the BIP39 mnemonic only for a disposable test wallet.
4. Do not write it to PDDB, app keys, host files or plaintext storage.
5. Confirm a reboot produces a new wallet and that the old wallet is unrecoverable.

**Acceptance:** random generation uses an existing Xous API, with no raw MMIO, new process or custom conditioner.

### Phase 5 — parse before signing
1. Add the minimum Foundation core/decoder source or the smallest required adapted modules.
2. Accept only EIP-1559 type 2.
3. Require body chain ID 11155111.
4. Reject contract creation and all unrecognized types.
5. Require full RLP consumption, canonical integers and fixed allocation ceilings.
6. Fuzz malformed/truncated RLP on host.
7. Do not call ECDSA from this phase.

**Acceptance:** parser rejects all out-of-policy transaction kinds and trailing bytes.

### Phase 6 — strict ERC-20 decoders
1. Add `transfer(address,uint256)` decoder with exact selector, length and padding.
2. Check outer ETH value is zero.
3. Add `approve(address,uint256)` only if spender/allowance review is possible; otherwise reject.
4. Reject unlimited approve by default.
5. Do not trust host token metadata.
6. Test malformed selectors, lengths, padding, zero address, unknown token, zero value and max allowance.

**Acceptance:** accepted calldata maps to one deterministic, bounded review structure.

### Phase 7 — exact-byte review state
1. Enforce maximum transaction length before allocation.
2. Hash the exact unsigned transaction bytes.
3. Build the review structure from the on-device parsed transaction.
4. Store parsed transaction and digest in pending state.
5. Bind approve/reject to that pending record only.
6. Make approval one-use and expire/cancel it on replacement or timeout.
7. Reject if raw bytes/digest change before signing.

**Acceptance:** a one-byte mutation invalidates review; replayed approval cannot sign.

**Hardware gate:** do not enable signing without trusted display/input on the device.

### Phase 8 — restricted ECDSA
Only proceed if the trusted display gate is satisfied.
1. Revalidate Sepolia chain ID immediately before signing.
2. Revalidate raw transaction digest against approved pending state.
3. Compute signing hash using the standard EIP-1559 implementation.
4. Sign with k256 recoverable ECDSA.
5. Check recovery result corresponds to the locally derived account.
6. Serialize the signed type-2 transaction using established code.
7. Zeroize transient secrets.

**Acceptance:** signed transaction independently decodes and recovers to the expected disposable test key.

### Phase 9 — existing IPC integration
1. Add typed IPC operations one at a time; keep ping unchanged.
2. Public address operation only (no secret return).
3. Parse/review operation returning public derived review fields.
4. Approve/reject only over a trusted physical review path.
5. Sign operation only after the hardware gate.
6. Test malformed buffers, unknown opcodes, replay, ordering and concurrency.

**Acceptance:** no third process; physical console still uses the same existing IPC route.

### Phase 10 — Sepolia UAT
1. Generate disposable test key on device.
2. Compare public address with independent offline derivation.
3. Use faucet-funded Sepolia ETH only.
4. Test a controlled minimal ETH transfer.
5. Test ERC-20 transfer only with a known test token.
6. Test approve only with a bounded test allowance if the UI is complete.
7. Independently decode the signed bytes and verify all fields.
8. Test mutation, replay, malformed inputs and reboot.
9. Do not use mainnet RPCs, production seeds or real funds.

---

## 12. Blockers and questions

### Must resolve before enabling signing

1. **Trusted display:** Is this build running on a bare Dabao without a display? The pinned Xous documentation describes bare Dabao as a minimal chip board, while Baosec provides display/buttons. If no independent trusted display is connected, secure clear-signing is blocked.
2. **TRNG service startup:** Confirm the exact running Dabao image starts the expected kernel random service. The source API exists, but this research did not inspect the live process table.
3. **Keystore runtime status:** Confirm the Gen-2 Keystore server is present if documenting service availability; do not assume its presence from Cargo features alone.
4. **Boot trust state:** Determine the flashed image's known trust/build status from existing history. Do not change Boot1, fuses or counters to investigate.
5. **Dependency compatibility:** Build the trimmed k256/sha3/BIP39/BIP32 feature set against BaoBAB's exact Rust toolchain and target. Not yet verified.
6. **Actual app image budget:** Capture current BaoBAB `apps.img` size before and after dependency additions. No current measurement was obtained in this research.

### Later work, not a three-day task

- Qualify encrypted persistent seed storage on a board that has an appropriate durable storage facility.
- Review Gen-2 keystore access control and app-key API on a future compatible Xous revision.
- Add a trusted display/input path or use Baosec-class hardware.
- Fuzz CBOR, RLP, ABI and IPC parsers.
- Perform independent code review, side-channel assessment and dependency/SBOM review.

---

## 13. Licence and attribution notes

- **Ethereum Foundation common signer:** workspace states MIT OR Apache-2.0. Preserve exact source headers and relevant licence files.
- **RailBao:** project root Apache-2.0; its signer package declares MIT OR Apache-2.0. Preserve notices.
- **BitBox02:** inspected Rust crate declares Apache-2.0. Preserve copyright and licence headers.
- **RustCrypto:** check the exact selected crate version's dual MIT/Apache-2.0 metadata and retain dependency notices.
- Before source import, inspect the exact file SPDX header and repository `LICENSE` / `NOTICE`. This is an engineering note, not legal advice.

---

## 14. Implementation-agent handoff

**Keep the IPC architecture. Do not fork RailBao or import the full Foundation app.**

Immediate action order:
1. Freeze and re-test `eth ping → pong`.
2. Resolve whether trusted review display/input exists. Without it, do not enable transaction signing.
3. Add k256 alone, compile; then sha3 alone, compile; then zeroize alone, compile.
4. Inspect getrandom activation before BIP39/BIP32 integration.
5. Add deterministic BIP39/BIP32/address vectors before device entropy.
6. Use the pinned Xous entropy API and keep wallet material RAM-only.
7. Parse only EIP-1559 Sepolia transactions, with strict full-consumption and bounds checks.
8. Add defensive transfer/approve decoding and review structures.
9. Bind review to exact raw transaction bytes and one-use approval state.
10. Add signing only after a trusted on-device review path is available.
11. Do not change OWC, developer mode, fuses, Boot1, key manifests or bootloader.

### Short Rust explanations

- `Result<T, E>` means a function returns either a value or an error. Check errors; do not silently substitute a default.
- `Zeroizing<T>` clears its contained secret when dropped. Avoid cloning secrets because extra copies may remain.
- `&[u8]` is a read-only byte slice. Check its length before indexing or slicing.
- A Rust `enum` is a tagged set of states/variants. It makes transaction kinds and approval states explicit.
- A trait such as `ConfirmationUi` is an interface; a headless test implementation is not a real trusted screen.
- Cargo features control which crate parts/dependencies compile. Turn off unused defaults where safe, but verify the API after trimming.
- Host tests passing do not prove the Xous RISC-V target compiles or fits.

---

## 15. Source index

### BaoBAB
- [README](https://github.com/angyts/BaoBAB/blob/main/README.md)
- [AGENTS](https://github.com/angyts/BaoBAB/blob/main/AGENTS.md)
- [HANDOFF](https://github.com/angyts/BaoBAB/blob/main/HANDOFF.md)
- [ROAD_TO_HACKATHON](https://github.com/angyts/BaoBAB/blob/main/ROAD_TO_HACKATHON.md)
- [Security](https://github.com/angyts/BaoBAB/blob/main/docs/SECURITY.md)
- [Specification](https://github.com/angyts/BaoBAB/blob/main/docs/SPECIFICATION.md)
- [Engineering guidelines](https://github.com/angyts/BaoBAB/blob/main/docs/ENGINEERING_GUIDELINES.md)
- [Earlier signer reuse proposal](https://github.com/angyts/BaoBAB/blob/main/docs/research/ETHEREUM_SIGNER_REUSE.md)
- [TRNG/crypto audit](https://github.com/angyts/BaoBAB/blob/main/docs/design/TRNG_CRYPTO_API_AUDIT.md)
- [Ethereum app](https://github.com/angyts/BaoBAB/tree/main/firmware/apps/ethereum)

### Xous core (pinned)
- [Pinned commit](https://github.com/betrusted-io/xous-core/commit/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9)
- [Kernel RNG](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/kernel/src/platform/bao1x/rand.rs)
- [Dabao TRNG](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/trng/dabao.rs)
- [TRNG server](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/servers/trng.rs)
- [SCE TRNG HAL](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/sce/trng.rs)
- [Dabao board offsets](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/offsets/dabao.rs)
- [Common security offsets](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/offsets/common.rs)
- [Keystore API](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/keystore)
- [Baochip security model](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/README-baochip.md)

### Ethereum Foundation
- [Inspected commit](https://github.com/ethereum/ethereum-app/commit/34512d4dd2c06514d6c8204203c0b4c935e58455)
- [Common signer README](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/README.md)
- [BIP39/BIP32/address source](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/signing/src/seed.rs)
- [Signature source](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/signing/src/sign.rs)
- [Signing hash source](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/signing/src/hashing.rs)
- [RLP tx decoder](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/decoding/src/tx.rs)
- [CBOR request decoder](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/decoding/src/request.rs)
- [Core request/chain binding](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/core/src/request.rs)
- [Review view model](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/displaying/src/view_model.rs)
- [Device flow](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/device/src/flow.rs)
- [Foundation RNG shim](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer/crates/device/src/rng.rs)
- [DC34 PDDB storage](https://github.com/ethereum/ethereum-app/blob/34512d4dd2c06514d6c8204203c0b4c935e58455/dc34-app-eth-signer/src/storage.rs)

### RailBao
- [ETHGlobal showcase](https://ethglobal.com/showcase/railbao-1gz22)
- [RailBao project repository](https://github.com/btchip/RailBao)
- [Device signer branch](https://github.com/btchip/ethereum-app/tree/dabao-railgun)
- [Device branch commit](https://github.com/btchip/ethereum-app/commit/130ed38bc340c7cdd34d055606aeb88d1eec9848)
- [Signer README](https://github.com/btchip/ethereum-app/blob/130ed38bc340c7cdd34d055606aeb88d1eec9848/dabao-app-railgun-signer/README.md)
- [Signer manifest](https://github.com/btchip/ethereum-app/blob/130ed38bc340c7cdd34d055606aeb88d1eec9848/dabao-app-railgun-signer/Cargo.toml)
- [Signer main](https://github.com/btchip/ethereum-app/blob/130ed38bc340c7cdd34d055606aeb88d1eec9848/dabao-app-railgun-signer/src/main.rs)

### BitBox02
- [Inspected commit](https://github.com/BitBoxSwiss/bitbox02-firmware/commit/cbcce4002c5617727d9b7f5d3afa82035bf25d39)
- [Ethereum transaction review code](https://github.com/BitBoxSwiss/bitbox02-firmware/blob/cbcce4002c5617727d9b7f5d3afa82035bf25d39/src/rust/bitbox02-rust/src/hww/api/ethereum/sign.rs)
- [BIP39 helper code](https://github.com/BitBoxSwiss/bitbox02-firmware/blob/cbcce4002c5617727d9b7f5d3afa82035bf25d39/src/rust/bitbox02-rust/src/bip39.rs)
- [Rust crate manifest](https://github.com/BitBoxSwiss/bitbox02-firmware/blob/cbcce4002c5617727d9b7f5d3afa82035bf25d39/src/rust/bitbox02-rust/Cargo.toml)

### RustCrypto and standards
- [RustCrypto k256](https://github.com/RustCrypto/elliptic-curves/tree/master/k256)
- [RustCrypto sha3](https://github.com/RustCrypto/hashes/tree/master/sha3)
- [Rust BIP39](https://github.com/rust-bitcoin/rust-bip39)
- [Rust BIP32](https://github.com/dcSpark/bip32)
- [RustCrypto zeroize](https://github.com/RustCrypto/zeroize)
- [BIP39](https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki)
- [BIP32](https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki)
- [BIP44](https://github.com/bitcoin/bips/blob/master/bip-0044.mediawiki)
- [EIP-155](https://eips.ethereum.org/EIPS/eip-155)
- [EIP-1559](https://eips.ethereum.org/EIPS/eip-1559)
- [EIP-2718](https://eips.ethereum.org/EIPS/eip-2718)
- [ERC-20](https://eips.ethereum.org/EIPS/eip-20)
- [Sepolia chain info](https://chainlist.org/chain/11155111)

---

## Final recommendation

**Reuse established security foundations, innovate on defensive transaction review.**

Keep the working BaoBAB IPC design. Selectively reuse the Foundation common signer and RustCrypto. Use Xous's current entropy path. Keep the wallet ephemeral in RAM and avoid every irreversible hardware counter. Treat RailBao as a hardware precedent, not a model to fork. Most importantly, do not enable signing on a no-display Dabao setup until a trusted on-device transaction review path exists.
