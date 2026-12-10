# BaoBAB Xous Upgrade and Hardware Wallet Storage Specification

> **Current checkpoint — 10 December 2026:** Experimental creation/reload, overwrite protection and triple-confirmed logical zero reset passed; restoration pending. Slots 132–134 blank in latest log. Voice/haptic placeholders do not satisfy production reset requirements; logical zeroing is not secure erase. Earlier design requirements remain production gates. See [10 December wallet/BIO checkpoint](../research/WALLET_BIO_CHECKPOINT_2026-12-10.md) for evidence, current allocation and next UAT. Historical sections below are retained for provenance where applicable.

**Date:** 9 December 2026 (Singapore time)  
**Status:** Xous migration and experimental wallet lifecycle implemented; partial hardware UAT passed; production qualification outstanding  
**Board:** Baochip-1x Dabao  
**Historical BaoBAB Xous baseline:** betrusted-io/xous-core at bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9  
**Current pinned Xous baseline:** betrusted-io/xous-core at ce9a96e16c18aaff69a3a17635c177c3e4026df6  
**RailBao source inspected:** btchip/ethereum-app at 130ed38bc340c7cdd34d055606aeb88d1eec9848  
**Ethereum Foundation source inspected:** ethereum/ethereum-app at 34512d4dd2c06514d6c8204203c0b4c935e58455

> **Decision:** Upgrade BaoBAB's Xous source/API baseline to one immutable upstream revision before deeper wallet implementation. Selectively adapt RailBao's Dabao application-slot storage abstraction, fixed-size slot interface, write-data-before-commit-marker ordering, read-back validation and storage tests. Do not fork RailBao's complete signer. Persist the 32-byte BIP39 entropy, not mnemonic words, the 64-byte BIP39 seed or an Ethereum private key. Derive those values when needed and keep transient secrets zeroized. Crucially, RailBao stores plaintext entropy and the Xous application-slot range in the inspected source is marked Open/ReadWrite; its checksum is not confidentiality. BaoBAB must qualify hardware access controls and prefer existing Xous Keystore AES-KWP wrapping before persisting wallet entropy. No OWC counter increment, boot trust change or fuse operation is part of wallet provisioning.

---

## 1. Purpose and decisions

This specification defines:

1. A coherent Xous source/API/build migration.
2. A selective RailBao source reuse plan.
3. The wallet-root data model and data-slot allocation.
4. A secure provisioning, load, corruption and reset state machine.
5. The security boundary and qualification required before wallet entropy can be persisted.
6. Build, hardware and UAT acceptance criteria.

This is a design document. It does not implement the migration or authorize changes to Boot0, Boot1, fuses, security counters, root secrets or unrelated active application work.

### 1.1 Decision summary

| Topic | Decision |
|---|---|
| Xous versioning | Pin all Xous source dependencies to one immutable SHA |
| Proposed SHA | ce9a96e16c18aaff69a3a17635c177c3e4026df6 |
| Upstream branch at research time | dev; never use a floating branch as the build pin |
| RailBao reuse | Selective storage adapter and provisioning-pattern adaptation |
| Complete RailBao application | Do not fork |
| Wallet root | 32-byte BIP39 entropy |
| Mnemonic | Regenerate 24 words from entropy when explicitly needed |
| BIP39 seed | Derive 64 bytes in RAM |
| Ethereum private key | Derive transiently through BIP32/BIP44 |
| Persistent storage | Baochip crypto data-slot RRAM through Xous Keystore app-keys API |
| Confidentiality | Must be proven; Open application slots are not automatically private |
| Preferred at-rest protection | Existing Xous Keystore AES-KWP, subject to API and access-control qualification |
| PDDB | Not available on bare Dabao; board defines PDDB_LEN = 0 |
| OWC | Never increment to indicate wallet existence or lifecycle |
| Process topology | Preserve existing console-to-Ethereum IPC; no extra process |
| Network | Sepolia only; disposable keys and test assets |
| Transaction signing | Still requires exact-byte review and trusted local display/input |

### 1.2 Why upgrade now

BaoBAB is still early in Ethereum signer implementation. Moving to the newer coherent Xous API baseline now avoids layering new storage and crypto code on top of APIs that will then need a second migration. The proposed source contains the Dabao Keystore app-keys feature and AppKeyOp read/write interface used by RailBao.

This is more than changing one dependency version. BaoBAB pins Xous in several independent applications, lockfiles, build scripts, CI and the source-controlled console overlay. Every active reference must move together.

---

## 2. Xous source baseline

### 2.1 Proposed immutable revision

Use:

- Repository: https://github.com/betrusted-io/xous-core
- Branch at lookup: dev
- Commit: ce9a96e16c18aaff69a3a17635c177c3e4026df6
- Commit date: 8 December 2026
- Commit message: merge PR #1021, fix Bao1x USB CDC TX packet duplication
- Commit URL: https://github.com/betrusted-io/xous-core/commit/ce9a96e16c18aaff69a3a17635c177c3e4026df6

The commit response reported a verified signature. The branch name is informational only. Every Cargo Git dependency and build script must pin the full SHA. If upstream advances, that is a new reviewed upgrade, not an automatic change.

### 2.2 Stable release comparison

The latest official Xous release observed in this research was v0.10.2, released on 28 August 2026. It also contains the Dabao app-keys feature, AppKeyOp and application data-slot range. Therefore app-keys itself does not require the unreleased development branch.

The owner has chosen to move to the latest upstream source before deeper implementation. This specification therefore selects the later immutable dev SHA above. This adds migration/regression responsibility; it does not imply the candidate has already been built or physically qualified with BaoBAB.

References:
- https://github.com/betrusted-io/xous-core/releases/tag/v0.10.2
- https://github.com/betrusted-io/xous-core/commit/ce9a96e16c18aaff69a3a17635c177c3e4026df6

### 2.3 API versions observed in the selected source

| Package | Version declared by candidate source |
|---|---:|
| xous | 0.9.71 |
| xous-ipc | 0.10.12 |
| xous-api-names | 0.9.73 |
| xous-api-ticktimer | 0.9.72 |
| xous-api-log | 0.1.71 |
| bao1x-api | 0.1.4 |
| bao1x-hal | 0.1.0, Xous Git source |
| blitstr2 | 0.1.0, Xous Git source |

These are observed manifest versions, not permission to mix arbitrary crates.io dependencies. Use the source/API generation that belongs to the selected Xous SHA. Avoid duplicate or incompatible Xous API versions inside a single app image.

### 2.4 BaoBAB migration inventory

Active references found in the current tree include:

- firmware/apps/ethereum/Cargo.toml
- firmware/apps/welcome-device/Cargo.toml
- firmware/services/system-device/Cargo.toml
- firmware/apps/ethereum/build-clean.sh
- firmware/apps/welcome-device/build-clean.sh
- firmware/patches/xous-console-overlay/apply.py
- .github/workflows/welcome-device.yml
- firmware/apps/ethereum/Cargo.lock
- firmware/apps/welcome-device/Cargo.lock
- firmware/services/system-device/Cargo.lock

Search all active files for the old SHA and old Xous API versions before declaring completion. Current build instructions should be updated. Historical UAT and archival records should retain their original revision and be labelled as historical; do not rewrite history to imply that old tests used the new source.

### 2.5 Migration requirements

1. Work from a clean side-by-side Xous checkout. Never reset, clean or overwrite the user's existing Xous worktree.
2. Check out the exact candidate SHA.
3. Verify clean Git status and record the SHA.
4. Install the toolchain/toolkit specified by that Xous source.
5. Update one BaoBAB Cargo manifest at a time.
6. Update all Xous Git dependencies in each package to the same SHA.
7. Update registry API package versions to the compatible generation.
8. Regenerate each independent Cargo.lock from its package directory.
9. Inspect the resulting dependency graph for duplicate Xous APIs and unsupported getrandom backends.
10. Update all clean-build scripts and CI checkout commands.
11. Update the console overlay's expected revision and source anchors. Preserve its refusal to overwrite unrecognized modifications. Do not weaken the verifier merely to make the new revision pass.
12. Rebase/adapt the overlay to the new console source using reviewed anchors if upstream structure changed.
13. Build the upstream Dabao console and BaoBAB's existing applications.
14. Keep the current process inventory and IPC boundaries.
15. Record toolchain, commit, features, lockfile state, image hashes and process inventory.

### 2.6 Required regression gates

**Gate A — source and toolchain**
- Clean Xous checkout at exact SHA.
- Toolchain installs.
- All source pins recorded.
- No accidental modifications in the checkout.

**Gate B — kernel and console**
- Dabao kernel and console build.
- Expected loader/kernel/app artifacts are generated.
- Console overlay applies and compiles.

**Gate C — BaoBAB apps**
- Welcome, System Device and Ethereum packages compile independently.
- All use coherent Xous API versions.
- Existing IPC/service discovery code builds.

**Gate D — image integrity**
- Correct process inventory.
- Signed application image contains expected process names.
- UF2 block addresses and image boundaries verified.
- SHA-256 hashes recorded.
- Known-good loader and recovery files retained.

**Gate E — physical regression**
- USB enumeration.
- Console startup and command REPL.
- eth ping returns pong through the existing console → IPC → Ethereum app route.
- Existing Welcome and System Device functions operate.
- E-paper, buttons and peripheral ownership regressions are checked.
- No unexpected startup panic, hangs or IPC failures.

Do not report migration success based only on source inspection or host tests. Target build and owner-run physical verification are required. Do not flash until artifact addresses, hashes, ABI and rollback procedure are verified.

---

## 3. Physical cryptographic data-slot RRAM

### 3.1 Baochip memory map

The Baochip-1x RRAM documentation describes a dedicated cryptographic data-slot region:

| Attribute | Value |
|---|---|
| Base | 0x603E_0000 |
| End, exclusive | 0x603F_0000 |
| Capacity | 64 KiB |
| Slot size | 32 bytes / 256 bits |
| Number of data slots | 2,048 |

Use the cryptographic data slots, not the deprecated crypto key-slot region. Do not select arbitrary addresses in the application executable RRAM region as wallet storage.

Primary manufacturer reference: https://baochip.github.io/baochip-1x/rram.html

The data-slot system has associated access-control and partition configuration. The existence of a dedicated cryptographic data-slot region does not automatically mean every slot is private from every Xous process. Effective read/write permissions and partition policy must be examined.

### 3.2 Xous application range

At the selected Xous revision, libs/bao1x-api/src/offsets/common.rs defines:

~~~rust
/// Application slots are available to end users for use, and not reserved for OS or security
pub const APPLICATION: SlotIndex =
    SlotIndex::DataRange(384..1920, PartitionAccess::Open, RwPerms::ReadWrite);
~~~

This is 1,536 application data slots, with global data-slot indexes 384 through 1919.

Important conclusions:
- These are cryptographic data slots, not the deprecated key slots.
- The selected application range is Open / ReadWrite.
- The source comment says these slots are available to application users and not reserved for OS/security.
- This is an allocation range, not evidence of per-process confidentiality.
- APPKEY_GUARD is a publicly defined API sanity value, not a secret authentication credential.

### 3.3 RailBao index arithmetic

RailBao's slot adapter defines BASE = 132 and calls the Keystore with BASE + relative_index. The Xous Keystore implementation adds APPLICATION.get_base(), which is 384.

Therefore:

| Record | RailBao-relative index | Index sent by RailBao | Global data-slot index | Physical address |
|---|---:|---:|---:|---:|
| First wallet data slot | 0 | 132 | 516 | 0x603E_4080 |
| Second wallet data slot | 1 | 133 | 517 | 0x603E_40A0 |
| Proposed third record slot | 2 | 134 | 518 | 0x603E_40C0 |

Calculation: physical address = 0x603E_0000 + (global data-slot index × 32).

This table is explanatory only. Ordinary apps must not hard-code physical addresses or map these registers. Use the Keystore AppKeyOp client API and its verified logical index semantics.

RailBao comments that Dabao BIO configuration uses its application indexes 0..123 and starts its wallet storage at relative 132. Do not generalize that comment into a claim that the entire range 0..131 is globally reserved in every Xous configuration. Search the chosen source and all app-key users for collisions before assigning 132–134.

### 3.4 Slot allocation ownership

BaoBAB must maintain one authoritative allocation table for every application slot it uses. The storage owner should:
- reserve a small fixed set of slots for the Ethereum wallet record;
- document relative and global indexes;
- prevent collision with other apps or system uses;
- add a test that verifies index bounds and prevents access outside the application data range;
- never allocate OS, firmware, root-secret or OWC slots.

---

## 4. RailBao reuse specification

### 4.1 Source and licence

RailBao device code:
- Repository: https://github.com/btchip/ethereum-app
- Branch: dabao-railgun
- Commit: 130ed38bc340c7cdd34d055606aeb88d1eec9848
- Main: dabao-app-railgun-signer/src/main.rs
- Manifest: dabao-app-railgun-signer/Cargo.toml

The signer package declares MIT OR Apache-2.0. Preserve source-file copyright/SPDX headers and the applicable licence notice whenever source is copied or adapted. Verify notices again at import time.

### 4.2 Reusable elements

| RailBao element | BaoBAB decision |
|---|---|
| Fixed Slot = [u8; 32] | Reuse |
| Slots trait with read/write | Reuse with explicit errors |
| Keystore client adapter | Adapt to the selected Xous API |
| AppKeyOp request encoding | Reuse API semantics, update exact types/version |
| Two-slot storage abstraction | Adapt; BaoBAB may need three slots when payload is wrapped |
| Magic/version metadata concept | Reuse with stronger schema |
| Write data before commit metadata | Reuse |
| Read-back validation | Reuse and expand |
| In-memory test implementation | Reuse and expand |
| Zeroizing entropy/seed handling | Reuse pattern |
| Automatic regeneration whenever load fails | Do not copy; this can overwrite a damaged existing wallet |
| Plaintext entropy in Open app slots | Do not use for confidential-wallet claims |
| USB HID transport | Do not copy; BaoBAB's existing console IPC remains |
| Railgun/Poseidon/signing implementation | Do not copy for the Ethereum MVP |
| Headless automatic approval | Prohibited for BaoBAB |

### 4.3 What RailBao's storage code does

RailBao's source implements:
- a two-slot store;
- slot zero for 32-byte BIP39 entropy;
- slot one for an 8-byte ETHBURN1 magic value plus the first 24 bytes of SHA-256(entropy);
- entropy written first;
- metadata written last as a commit marker;
- read-back verification;
- Zeroizing wrappers around entropy and the BIP39 seed.

Its load routine checks the header and checksum. Its load-or-create routine treats a missing/invalid record as a reason to make a new wallet.

The write-last-marker pattern is valuable. The automatic create-on-any-invalid-state behavior is not safe enough for BaoBAB. A corrupted header, denied access, failed read, unsupported format or damaged payload must not silently create a new wallet and overwrite a prior wallet root.

### 4.4 Why not fork the whole RailBao application

RailBao identifies itself as a no-screen, no-PIN burner. Its README/source explicitly says requests are immediately answered without review or confirmation and anyone with USB access can sign. That is incompatible with BaoBAB's defensive transaction-review purpose.

The complete application also includes Railgun-specific code and transport not required by BaoBAB. Use RailBao as an integration precedent and reuse narrowly scoped storage code. Do not transplant its blind-signing policy or unrelated dependencies.

---

## 5. Wallet root and derivation model

### 5.1 What is stored

Persist **32 bytes of BIP39 entropy**. Do not persist the 24 mnemonic words, 64-byte BIP39 seed or individual Ethereum private key.

For 256-bit entropy:
- BIP39 checksum is the first 8 bits of SHA-256(entropy).
- The resulting mnemonic contains 264 bits.
- 24 words encode the full entropy and checksum.
- BIP39 PBKDF2-HMAC-SHA512 derives a 64-byte seed from mnemonic and passphrase.

The mnemonic is a human-readable representation of the entropy. It is not a separate root. The BIP39 seed and all account keys are reproducible derivatives.

### 5.2 Data lifecycle

| Value | Size | Persistent? | Intended lifetime |
|---|---:|---|---|
| BIP39 entropy | 32 bytes | Yes, protected at rest | Across reboot |
| BIP39 mnemonic | 24 words | No separate persistent copy | Explicit backup/recovery UI only |
| BIP39 seed | 64 bytes | No | Derived in RAM |
| BIP32 master/child nodes | Library-defined | No | Derived in RAM |
| Ethereum private scalar | 32 bytes | No | Derived transiently |
| Ethereum address/public key | Public | May cache | No secrecy requirement |
| Pending review record | Bounded transaction data/digest | RAM only | One approval session |

The entropy is fully sensitive. An attacker who reads it can recreate the mnemonic and derive the wallet.

### 5.3 BIP39 passphrase policy

For the first MVP, use an empty BIP39 passphrase unless passphrase entry and recovery UX are separately designed. A wrong/forgotten BIP39 passphrase produces a different valid wallet; it does not signal an incorrect password.

Do not add a hidden device-specific BIP39 passphrase. Do not store an optional passphrase in plaintext beside the entropy. Document the passphrase policy as part of backup and recovery.

### 5.4 Ethereum account derivation

First account path:

~~~text
m/44'/60'/0'/0/0
~~~

Derive from BIP39 seed using BIP32/BIP44 and established secp256k1 libraries. Compute the Ethereum address from the uncompressed public key using Ethereum Keccak-256.

Do not persist a separate Ethereum private key. Do not return entropy, mnemonic, seed or private scalar over console IPC.

---

## 6. Confidentiality and key wrapping

### 6.1 AppKeyOp is not automatically a per-app secret vault

The selected source configures APPLICATION as PartitionAccess::Open and RwPerms::ReadWrite. The Keystore server:
- receives AppKeyOp;
- deserializes AppKey;
- checks the public APPKEY_GUARD;
- dispatches read/write requests;
- returns data or a status.

The inspected code does not establish a per-caller PID allowlist for this operation. The app-key guard is a public API sanity value, not authenticated identity.

Therefore:
- Xous process isolation is useful, but does not by itself make plaintext slots private;
- another process may be able to ask the Keystore for the same open application-slot data unless additional enforcement exists;
- a checksum detects accidental mismatch but does not provide confidentiality;
- BaoBAB must not claim hardware-protected wallet secrecy merely because bytes are stored in a cryptographic data-slot region.

### 6.2 Preferred at-rest design: Xous Keystore AES-KWP

The Xous Gen-2 Keystore exposes AES oracle/key-wrap operations with a domain argument. Investigate AES-KWP to wrap the entropy before writing to application data slots.

Conceptual flow:

~~~text
Xous random API
  -> 32-byte BIP39 entropy in RAM
  -> Xous Keystore AES-KWP with BaoBAB Ethereum domain
  -> wrapped entropy bytes
  -> application data slots
~~~

Load flow:

~~~text
application data slots
  -> retrieve wrapped bytes
  -> Xous Keystore AES-KWP unwrap with same domain
  -> 32-byte entropy in zeroizing RAM
  -> BIP39/BIP32 derivation
~~~

Requirements:
- Use the existing Xous implementation; do not write custom AES or key wrap.
- Define a stable, application-specific domain string.
- Review the exact key derivation and domain semantics in the selected source.
- Verify whether another app can ask the shared service to unwrap using the same domain.
- Verify persistence across reboot and wrong-domain failure.
- Verify error handling and the upstream comments about returned plaintext buffers not always being zeroized.
- Keep plaintext entropy only in Zeroizing RAM buffers after unwrap.
- Do not assume domain separation is authorization. If an untrusted app can request unwrap under the same domain, the scheme does not provide the desired app-level isolation.

This is a preferred design subject to qualification, not a proven security guarantee. If the current Keystore service cannot enforce or otherwise justify the confidentiality boundary, retain the RAM-only-wallet fallback rather than persisting plaintext entropy.

### 6.3 Slot budget for wrapped entropy

AES-KWP wrapping of a 32-byte input normally produces a 40-byte wrapped output. The API must be tested for exact length and supported input size before finalizing this layout.

Candidate three-slot layout:

| Relative slot | Content | Bytes |
|---:|---|---:|
| 132 | Wrapped entropy bytes 0–31 | 32 |
| 133 | Wrapped entropy bytes 32–39 plus fixed reserved/format bytes | 32 |
| 134 | Versioned metadata and commit record | 32 |

If the actual wrapping API produces a different length, recalculate the allocation from the tested output. Do not silently truncate or pad a wrapped blob.

Metadata should include a BaoBAB-specific magic identifier, format version, wrap algorithm identifier, blob length, record generation/identifier, authenticated binding where supported, and defined reserved-byte values. Do not place mnemonic words or private scalars in metadata.

---

## 7. Provisioning and storage state machine

### 7.1 Distinguish storage states

Do not represent every failure as Option::None. Use explicit states/errors equivalent to:

~~~rust
enum WalletStorageState {
    Uninitialized,
    Initialized,
    InterruptedProvisioning,
    CorruptRecord,
    UnsupportedVersion,
    AccessDenied,
    HardwareError,
    KeystoreUnavailable,
}
~~~

Exact names can change, but these cases must remain distinguishable.

### 7.2 First-time provisioning sequence

1. Connect to the Keystore using the selected Xous API and service name.
2. Confirm slot ownership and range at runtime/build time.
3. Read assigned slots using harmless test records before wallet provisioning is enabled.
4. Determine blank/erased semantics from the actual slot-manager implementation and device behavior.
5. Only classify storage as uninitialized if every assigned slot is positively known to be in the erased/blank state.
6. Treat partial data, malformed metadata, denied access, hardware failure or unknown contents as an error requiring recovery; do not overwrite automatically.
7. Request 32 random bytes from the existing Xous entropy API.
8. Fail closed on entropy service error.
9. Convert to BIP39 mnemonic in RAM for the explicit backup/recovery flow.
10. Wrap the entropy with the qualified Xous Keystore AES-KWP operation.
11. Split the wrapped blob into fixed-size slot records.
12. Write first payload slot.
13. Read it back and compare.
14. Write second payload slot.
15. Read it back and compare.
16. Write the metadata/commit slot last.
17. Read the entire record again.
18. Validate version, length, record ID and authenticated integrity.
19. Unwrap and compare the entropy with the original.
20. Zeroize temporary plaintext/wrapped buffers when no longer required.
21. Mark the wallet initialized in process state only after the complete read-back succeeds.

### 7.3 Interrupted provisioning

The metadata record is written last. A power loss before that point leaves an incomplete record.

On next boot:
- if slots are positively blank, offer first-time provisioning;
- if any payload is present but commit metadata is absent, report interrupted provisioning;
- if metadata exists but payload is missing or invalid, report corruption;
- if Keystore or IPC fails, report service/access error;
- never interpret all these states as "no wallet";
- never silently generate and write a replacement root.

### 7.4 Reset and re-provisioning

Wallet reset is destructive and must require explicit trusted local confirmation. Warn that the wallet becomes unrecoverable without a verified backup.

Reset requirements:
1. require physical trusted UI confirmation;
2. invalidate the metadata/commit record first;
3. clear payload slots only through a documented supported slot erase operation;
4. read back and verify blank state;
5. never assume writing zeroes equals hardware erase;
6. never increment an OWC;
7. only then permit new provisioning.

If slot erase semantics are not documented and tested, do not implement persistent wallet reset yet.

### 7.5 Runtime load

- read metadata and payload through Keystore;
- validate format before unwrap;
- unwrap with expected app domain/context;
- fail closed on any error;
- keep entropy in Zeroizing<[u8; 32]> or equivalent;
- derive mnemonic/seed/key only when required;
- never log or IPC-return secrets;
- zeroize transient material after operations;
- do not auto-reprovision after unlock/unwrap failure.

---

## 8. Entropy source requirements

Use the existing Xous-managed random source. Do not add another TRNG process or map raw peripheral registers.

Relevant source:
- Kernel Bao1x random implementation: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/kernel/src/platform/bao1x/rand.rs
- Dabao TRNG implementation: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/bao1x-hal-service/src/trng/dabao.rs
- TRNG server: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/bao1x-hal-service/src/servers/trng.rs

Rules:
- use the exact API exposed by the selected source and running Dabao image;
- request 32 bytes for BIP39-256;
- fail closed if the random API fails;
- do not substitute timestamps, IDs, host entropy, transaction bytes or deterministic fallback;
- do not reimplement the kernel conditioner;
- no raw TRNG MMIO in the Ethereum app;
- confirm that the relevant service is actually started in the live firmware image;
- a TRNG benchmark or successful API call is not an entropy-quality certification;
- never log entropy.

Source presence does not prove service startup. Verify service registration and runtime behavior after Xous migration.

---

## 9. OWC, boot trust and lifecycle separation

Wallet creation, loading, backup and reset must not increment any hardware counter.

OWC slots are for monotonic firmware/boot/security state. They do not point to wallet records or establish the validity of a storage write.

Prohibited:
- enabling owc-inc for wallet lifecycle;
- calling inc_owc or inc_owc_coded to mark wallet existence;
- using BOOT0, BOOT1, LOADER, KERNEL, SWAP, APP or BAREMETAL counter slots as wallet metadata;
- changing developer mode, bootwait, lockdown, revocation, key manifests or trust roots;
- writing fuses;
- updating Boot0 or Boot1 as an incidental part of app-key migration.

The ordinary application metadata commit record is the "wallet initialized" indicator. It is not a hardware security counter.

### 9.1 Xous migration does not imply a Boot1 migration

The new Xous documentation describes a Boot1 updater workflow for v0.10.2 and later. That is not a requirement to update Boot1 for this application migration.

- Build the matching Xous kernel and app image.
- Preserve the current loader backup and compare its hash.
- Do not flash loader.uf2 unless verified and explicitly required by the release/update procedure.
- Prefer kernel/apps updates where compatible.
- Verify image addresses, signatures, anti-rollback floors and recovery before flashing.
- Never use a wallet implementation task to change boot lifecycle state.

---

## 10. BaoBAB application architecture

Preserve the currently working interaction:

~~~text
Mac -> USB -> Dabao console -> Xous IPC -> Ethereum app -> pong
~~~

Do not merge the signer into the console. Do not add a new wallet-storage process. The existing Ethereum app owns the wallet lifecycle and uses the Xous Keystore service through IPC.

A suggested internal module breakdown:

~~~text
firmware/apps/ethereum/src/
  main.rs
  wallet/
    mod.rs
    entropy.rs
    mnemonic.rs
    derive.rs
    storage.rs
    record.rs
    error.rs
~~~

Responsibilities:
- entropy.rs: obtain 32 random bytes from the Xous random API;
- mnemonic.rs: BIP39 conversion and explicit backup representation;
- derive.rs: BIP39 seed, BIP32/BIP44 and Ethereum key/address derivation;
- storage.rs: Keystore client adapter and logical slot allocation;
- record.rs: versioned persistent record and validation;
- error.rs: explicit storage/provisioning states.

This is a suggested organization, not a mandate to rename the existing app modules if they already have a better structure.

### 10.1 App boundary restrictions

The Ethereum app must not:
- map physical addresses in the crypto data-slot region;
- use raw physical RRAM pointers;
- instantiate low-level slot-manager internals;
- bypass the Keystore service;
- access OWC offsets;
- modify ACLs directly at runtime;
- return mnemonic/entropy/private-key bytes over console IPC;
- expose generic hash signing or blind signing.

Use the narrow Keystore app-key and key-wrap interfaces. Keep transaction parsing, approval state and ECDSA in the existing signer process.

---

## 11. Test plan

### 11.1 Host storage tests

Use deterministic in-memory slots. Test:
- all-slots-blank state;
- valid wrapped entropy and metadata;
- wrong magic;
- unsupported format version;
- truncated wrapped payload;
- missing payload slot;
- missing metadata;
- wrap/unwrap integrity failure;
- wrong domain;
- access denied;
- hardware write failure;
- Keystore service unavailable;
- IPC serialization/lend failure;
- read-back mismatch;
- power loss after each individual slot write;
- corruption after successful initialization;
- repeated provisioning against an initialized wallet;
- reset without physical confirmation.

Expected:
- valid record loads identical entropy;
- only positively established blank state may provision;
- partial/corrupt/denied/unavailable states never auto-create or overwrite;
- failed write never produces initialized status;
- reset is explicit and never increments OWC.

### 11.2 Device Keystore tests

Use public harmless patterns only:
1. confirm Keystore service is running;
2. read chosen application slot;
3. write a test pattern;
4. read back and compare;
5. reboot and read again;
6. verify persistence;
7. test next slot;
8. test invalid index rejection;
9. verify no collisions;
10. test a second untrusted process attempting read/write;
11. inspect the effective RRAM ACL and caller identity behavior;
12. test AES-KWP wrap/unwrap and wrong-domain behavior if selected;
13. verify no plaintext data in logs.

Do not use wallet entropy in this phase.

### 11.3 Cryptographic derivation tests

- Official BIP39 entropy-to-mnemonic vectors.
- 32-byte entropy yields exactly 24 English words.
- Mnemonic-to-entropy round trip.
- Empty-passphrase BIP39 seed vector.
- Invalid word and checksum rejection.
- BIP32 derivation vector for m/44'/60'/0'/0/0.
- Known Ethereum address vector.
- No entropy, mnemonic or scalar logging.
- Zeroization wrappers for plaintext secret buffers.

### 11.4 Physical lifecycle acceptance

After trusted display/backup hardware and storage qualification:
- first boot provisions one wallet;
- reboot loads the same public address;
- mnemonic backup is shown only through trusted local UI;
- backup confirmation is explicit;
- no secret leaves through USB/console;
- corrupted storage fails closed;
- interrupted provisioning does not overwrite;
- explicit reset warns and requires physical confirmation;
- OWC values before/after wallet lifecycle are unchanged;
- transient plaintext secret buffers are zeroized.

---

## 12. Security non-goals and future hardening

This work does not qualify BaoBAB as a production wallet. It is Sepolia-only and uses disposable testnet assets.

Before any stronger security claim, assess:
- per-application access control for application slots;
- whether AppKeyOp needs caller identity policy or another restricted service boundary;
- whether a second app can read the same slot or request unwrapping with the same AES-KWP domain;
- whether the key-wrap master key and domain are isolated as assumed;
- authenticated binding of metadata and payload;
- zeroization of all Keystore response buffers;
- side-channel/fault-injection considerations;
- backup/recovery and firmware-update retention;
- parser fuzzing and transaction-review tests.

Do not invent a kernel privilege mechanism under the deadline. Prefer an existing reviewed service and document unresolved limitations.

---

## 13. Ordered implementation plan

Each step is intentionally small and should compile before the next.

### Phase A — Xous source migration
1. Create a separate migration branch from the latest BaoBAB main.
2. Preserve the currently active implementation branch.
3. Create a clean side-by-side Xous checkout.
4. Pin exact SHA ce9a96e16c18aaff69a3a17635c177c3e4026df6.
5. Verify clean status/toolchain.
6. Update Ethereum manifest; resolve and build.
7. Update Welcome manifest; resolve and build.
8. Update System Device manifest; resolve and build.
9. Regenerate each independent lockfile.
10. Update clean build scripts.
11. Update CI.
12. Adapt/verify the console overlay on the new source.
13. Search active files for old pins and duplicate Xous API versions.
14. Build stock console and matching kernel.
15. Build/package all existing BaoBAB processes.
16. Verify process inventory, image addresses and hashes.
17. Owner performs physical boot/USB/console/IPC and peripheral regression.

**Gate:** no wallet storage changes until the new Xous baseline passes build and physical regression.

### Phase B — AppKey service qualification
1. Inspect AppKey API types/opcodes.
2. Inspect board-dabao app-keys feature wiring.
3. Inspect server dispatch.
4. Inspect range-bound and base-index arithmetic.
5. Inspect underlying slot manager permissions.
6. Verify APPKEY_GUARD is not authentication.
7. Add a testable storage trait and fake.
8. Add harmless physical data-slot read/write/read-back test.
9. Reboot and verify persistence.
10. Test invalid slot indexes and second-process access.
11. Document the confidentiality boundary.

**Gate:** no wallet entropy in slots before access protection is understood.

### Phase C — AES-KWP qualification
1. Inspect exact selected Keystore API and payload size limits.
2. Inspect domain/key semantics.
3. Verify whether another app can unwrap under the same domain.
4. Add public-pattern round-trip test.
5. Verify wrapped output length.
6. Reboot and unwrap again.
7. Test wrong domain and modified blob.
8. Review response-buffer zeroization behavior.
9. Document threat model and residual exposure.
10. If confidentiality is inadequate, retain RAM-only wallet.

**Gate:** at-rest storage must meet the declared testnet-wallet threat model.

### Phase D — RailBao storage adaptation
1. Adapt Slots trait and Keystore client only.
2. Preserve upstream licence/copyright notices.
3. Keep explicit storage errors.
4. Confirm slot allocation and wrapped length.
5. Write payload first.
6. Read back and validate.
7. Write metadata/commit last.
8. Read complete record and unwrap.
9. Distinguish blank, interrupted, corrupt, denied and hardware-error states.
10. Add power-cut simulation after every write.
11. Never auto-overwrite invalid data.
12. Implement explicit reset only after erase semantics are qualified.

**Gate:** host tests and harmless physical storage tests pass.

### Phase E — wallet lifecycle
1. Add minimal BIP39 features.
2. Test official BIP39 vectors.
3. Add BIP32 account path.
4. Test Ethereum address derivation.
5. Add zeroize wrappers.
6. Connect Xous entropy source.
7. Provision exactly one wallet.
8. Add trusted mnemonic backup UI.
9. Verify reload across reboot.
10. Keep ECDSA transaction signing outside this phase.

**Gate:** derivation, persistence and backup UAT pass.

### Phase F — signing
Separate milestone: selectively use Ethereum Foundation/RustCrypto primitives, strict Sepolia EIP-1559 parsing, defensive ERC-20 decoding, exact-byte approval and trusted physical confirmation. No signing until those gates pass.

---

## 14. Completion criteria

### Xous migration is complete only when
- every active Xous source/API dependency is pinned to the selected SHA;
- no floating Xous source branch remains in production build inputs;
- all active BaoBAB packages compile;
- lockfiles are consistent;
- console overlay and CI use the new source correctly;
- expected processes appear in the packaged image;
- image address/hash checks pass;
- owner confirms physical console, eth ping/pong and existing peripheral regression;
- known-good loader and recovery path are preserved.

### Wallet storage qualification is complete only when
- application range and index mapping are verified;
- harmless test data survives reboot;
- no slot collision exists;
- read/write access policy is understood;
- at-rest confidentiality is adequate and documented;
- wrapped record length/version is validated;
- interrupted writes/corruption fail closed;
- entropy reload regenerates the same mnemonic/address;
- reset is explicit and safe;
- no OWC or boot state changes;
- no secrets appear in logs or host IPC.

A successful build alone does not satisfy either completion definition.

---

## 15. Implementation-agent handoff

Work on the migration branch, not the concurrently changing main branch. This commit contains only a specification.

Immediate order:
1. Create an isolated migration branch from latest main.
2. Build from clean Xous checkout pinned to ce9a96e16c18aaff69a3a17635c177c3e4026df6.
3. Update manifests, lockfiles, build scripts, CI and console overlay as a consistent set.
4. Build all current BaoBAB apps and console.
5. Owner physically verifies USB console and eth ping → pong.
6. Qualify AppKeyOp with harmless data only.
7. Qualify slot ACL and AES-KWP confidentiality.
8. Adapt RailBao storage pattern with fail-closed provisioning.
9. Persist only 32-byte BIP39 entropy, protected at rest.
10. Derive mnemonic, seed and private keys transiently and zeroize them.

### Junior Rust explanations

- Entropy: the 32 random bytes that are the BIP39 wallet root.
- Mnemonic: human-readable words that encode the entropy plus checksum.
- BIP39 seed: 64 bytes derived from mnemonic and passphrase.
- BIP32: derives hierarchical keys from the seed and path.
- Zeroizing: a wrapper that overwrites a secret buffer when dropped; avoid clones because copies can survive.
- Trait: a Rust interface. RailBao's Slots trait lets storage logic run with both fake memory and a real Xous Keystore.
- AppKeyOp: an IPC request to the Xous Keystore for a 32-byte application data-slot operation, not a raw physical-memory pointer.
- Commit record: metadata written last to indicate all wallet payload data was written and verified.
- OWC: an irreversible monotonic counter for firmware/boot security policy, not a wallet-exists flag.

---

## 16. Source references

### Hardware
- Baochip-1x RRAM map and permissions: https://baochip.github.io/baochip-1x/rram.html

### Xous
- Candidate commit: https://github.com/betrusted-io/xous-core/commit/ce9a96e16c18aaff69a3a17635c177c3e4026df6
- Application slot map: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/bao1x-api/src/offsets/common.rs
- Dabao offsets: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/bao1x-api/src/offsets/dabao.rs
- Gen-2 Keystore API: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/keystore-api/src/gen2_api.rs
- Keystore Cargo features: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/Cargo.toml
- Keystore API client: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/lib.rs
- Keystore app-slot store: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/platform/baosec/store.rs
- Keystore server: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/keystore/src/platform/baosec/server.rs
- Dabao TRNG implementation: https://github.com/betrusted-io/xous-core/tree/ce9a96e16c18aaff69a3a17635c177c3e4026df6/services/bao1x-hal-service/src/trng
- v0.10.2 release: https://github.com/betrusted-io/xous-core/releases/tag/v0.10.2

### RailBao
- Project repository: https://github.com/btchip/RailBao
- Signer branch: https://github.com/btchip/ethereum-app/tree/dabao-railgun/dabao-app-railgun-signer
- Inspected commit: https://github.com/btchip/ethereum-app/commit/130ed38bc340c7cdd34d055606aeb88d1eec9848
- Main storage/provisioning source: https://github.com/btchip/ethereum-app/blob/130ed38bc340c7cdd34d055606aeb88d1eec9848/dabao-app-railgun-signer/src/main.rs

### Ethereum and derivation standards
- Ethereum Foundation common signer: https://github.com/ethereum/ethereum-app/tree/34512d4dd2c06514d6c8204203c0b4c935e58455/common-eth-signer
- BIP39: https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki
- BIP32: https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki
- BIP44: https://github.com/bitcoin/bips/blob/master/bip-0044.mediawiki

---

## Final architectural statement

BaoBAB will reuse Baochip/Xous security foundations rather than invent a raw RRAM driver or custom wallet cryptography. It will selectively adapt RailBao's application-slot abstraction and crash-consistent provisioning pattern, but will improve error handling and require at-rest confidentiality before storing a wallet root. The persistent root is 32-byte BIP39 entropy; mnemonic words, BIP39 seed and Ethereum private keys are derived when needed. Xous is upgraded as one coherent, pinned source/API/build baseline. Wallet provisioning remains an ordinary application lifecycle event and never increments OWC or changes boot trust state.


## 17. Owner-approved wallet lifecycle and debug reset requirements

- Use genuine Xous TRNG entropy for first-time wallet creation. Persist only the wrapped 32-byte entropy through AppKeyOp, after storage confidentiality qualification.
- On application open, inspect all assigned slots; load an existing valid wallet rather than generating another. Display the first EIP-55 Ethereum address at m/44'/60'/0'/0/0 for independent backup verification and reboot comparison.
- Debug fresh-device simulation may use an isolated in-memory slot backend; it must never mask or overwrite a real wallet record or enable signing against the simulated state.
- A genuine wallet reset, including in debug builds, requires three distinct fresh local physical confirmations, with haptic feedback and spoken warnings of irreversible loss without a backup. Cancel on timeout, ambiguous input, or required feedback failure. No USB-only bypass.
- Invalidate the commit marker first, then use a qualified erase operation and verify all assigned slots are blank. Do not assume zero or FF writes are secure erase. If erase or trusted voice output is unavailable, destructive reset remains disabled.
- No automatic replacement on corruption, read failure, or unwrap failure. No OWC, fuse, boot trust or unrelated slot changes.
- The existing pinned Xous signer baseline is retained; continue wallet implementation directly on main as directed by the owner.
