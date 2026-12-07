# BaoBaB Security Architecture Specification

**Document ID:** BB-SEC-001  
**Version:** 0.1.0  
**Date:** 2026-12-07  
**Status:** Proposed architecture; implementation and security qualification pending  
**Target:** Baochip-1x / Dabao / Xous  
**Pinned Xous reference:** `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`

This specification defines the intended security architecture for BaoBaB. It is the design authority for future implementation work. It does not claim that the proposed mechanisms already exist or that the device is production-secure.

Normative terms **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** express requirements.

---

## 1. Purpose and security objectives

BaoBaB is a native Rust/Xous application platform for Baochip-1x. It is intended to run ordinary applications alongside security-sensitive applications such as Bitcoin and Ethereum wallets, a physical authentication key, and a password manager.

The system MUST ensure that:

1. Trust is established from the hardware/boot chain and carried into the operating system.
2. Application identity is authenticated, not self-declared.
3. Application permissions are granted explicitly and enforced outside the requesting application.
4. Ordinary applications receive no privileged security or key access by default.
5. Security-sensitive operations require the appropriate application capability and, where specified, explicit physical user presence.
6. Hardware resources have a single trusted owner; applications access them through narrow services.
7. Developer exceptions are bounded, visible, revocable and absent from production policy.
8. Firmware-signing keys, application-publisher keys, device-attestation keys and transaction keys are cryptographically and operationally separate.
9. Failure to establish identity, policy, key ownership, transaction intent or user approval results in denial.
10. Security claims are supported by source evidence, tests and physical qualification appropriate to the claim.

The security architecture MUST be a core platform property. It MUST NOT depend on cooperative applications or optional checks implemented only in user-interface code.

## 2. Scope

This specification covers:
- hardware and boot trust assumptions;
- Xous process identity and application provenance;
- COREUSER hardware privilege classes;
- capability manifests and the capability policy manager;
- trusted hardware services, initially crypto and key operations;
- developer-mode policy and diagnostic exceptions;
- user-presence and transaction confirmation;
- key lifecycle and storage boundaries;
- process termination, revocation and recovery;
- security testing, qualification and release gates.

It does not specify complete Bitcoin or Ethereum transaction serialization algorithms, cryptographic protocol implementations, the UI design system, or a production certification regime. Those require separate detailed specifications.

## 3. Existing platform facts and limits

The following are source-audit findings for the pinned Xous revision, not physical qualification claims.

### 3.1 Boot and image verification

The inspected Baochip loader:
- verifies the kernel image using the Baochip signature-validation path;
- verifies the detached application image on Dabao;
- applies developer-key/developer-lifecycle checks to relevant signed images;
- passes a detached-image validation result into boot sequencing.

The inspected loader validates the detached application image as a whole. The source comments identify individual sub-image validation as a possible future enhancement. Therefore the existing whole-image signature check MUST NOT be described as individual application publisher authentication.

A valid signature establishes provenance relative to the selected signing key and boot policy. It does not by itself grant application capabilities.

### 3.2 COREUSER

The pinned HAL defines four COREUSER classifications:
- `Boot0`
- `Boot1`
- `Fw0`
- `Fw1`

The inspected configuration identifies PID 3 as the trusted keystore process, maps it to `Fw0`, and defaults other Xous processes to `Fw1`. Boot1 configures and protects the COREUSER mapping before handing off to the next stage.

COREUSER protects hardware key/data-slot access according to hardware-enforced user classifications. It is not a general-purpose application capability manifest and MUST NOT be treated as proof that a process is an approved Bitcoin wallet or Ethereum wallet.

The upstream comments explicitly identify privileged kernel/bootloader execution and address-space identity manipulation as security-critical attack surfaces. COREUSER does not make a compromised bootloader or kernel safe.

**Invariant:** Existing PID 3 / Fw0 keystore ownership MUST remain unchanged unless a separate, reviewed platform security design explicitly changes it. New BaoBaB applications and services MUST NOT be assigned Fw0 merely to make hardware access easier.

### 3.3 Xous IPC identity

The pinned kernel creates IPC sender metadata using the current sending PID. Xous exposes the sender PID to a receiving service.

This is useful kernel-originated immediate-sender identity. It is not, by itself:
- an application publisher identity;
- a signed executable identity;
- a durable process-instance identity;
- proof that a request queued earlier still belongs to the currently running process with that PID.

### 3.4 Process lifecycle

The inspected kernel releases process memory and IRQs when terminating a process, marks its process slot free, and allocates a free slot for later processes. PID reuse is therefore possible.

Any capability design indexed only by PID is unsafe. Process-instance binding and stale-message handling are mandatory requirements.

### 3.5 Storage on Dabao

The pinned Dabao board definitions specify no external SPI flash and zero PDDB capacity. The existing Xous keystore has security-sensitive RRAM/key-slot and one-way-counter responsibilities. Its presence does not establish a safe generic persistent wallet-key database.

No wallet-key persistence mechanism is currently qualified for this BaoBaB target. No implementation may assume that PDDB is available on Dabao or repurpose security lifecycle storage without a separate audit and approval.

### 3.6 Source references

All Xous paths below refer to commit `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`:
- `loader/src/main.rs`
- `loader/src/secboot.rs`
- `kernel/src/syscall.rs`
- `kernel/src/services.rs`
- `xous-rs/src/definitions/messages/sender.rs`
- `libs/bao1x-hal/src/coreuser.rs`
- `bao1x-boot/boot1/src/secboot.rs`
- `libs/bao1x-api/src/offsets/dabao.rs`
- `services/keystore/src/main.rs`
- `services/keystore/src/platform/baosec/server.rs`
- `services/keystore/src/platform/baosec/store.rs`
- `xtask/src/main.rs`

BaoBAB supporting audits:
- `docs/design/COREUSER_CAPABILITY_AUDIT.md`
- `docs/design/APPLICATION_IDENTITY_AUDIT.md`
- `docs/design/TRUSTED_SCE_DIAGNOSTIC_ARCHITECTURE.md`
- `docs/design/DEVICE_DEVELOPER_SIGNING.md`

## 4. Threat model

### 4.1 In-scope threats

Assume an ordinary application may be malicious or compromised. It may:
- lie about its application name, security class, network or requested operation;
- submit malformed, oversized, replayed or stale IPC requests;
- attempt to access another application's keys or memory;
- attempt to call privileged hardware services directly;
- terminate/restart to exploit PID reuse or stale grants;
- attempt to trick a user with misleading transaction summaries;
- try to enable developer privileges in a production build;
- try to use a permitted test-network key for a mainnet transaction;
- exploit parser ambiguity, integer overflow, timeout or cleanup failures.

Assume an external host connected over USB may be malicious and may alter unsigned transactions, metadata, network responses, encrypted blobs or relay data.

Assume a signed development application may still contain bugs or malicious code. Developer signing is not equivalent to production publisher trust.

### 4.2 Trust assumptions

The design relies on:
- correct silicon security mechanisms;
- correct Boot0/Boot1 and loader verification;
- integrity of the running kernel and trusted service code;
- correct COREUSER setup and hardware lock state;
- correct Xous memory isolation and IPC sender metadata;
- trustworthy user-facing display/input path for security confirmation.

Compromise of the hardware root, boot chain, privileged kernel, trusted service, or physical confirmation path may defeat higher-level application policy. These risks MUST be documented rather than hidden behind an application-level permission check.

### 4.3 Out of scope

This initial specification does not claim resistance to invasive silicon attacks, fault injection, side-channel analysis, compromised manufacturing, coercion, malicious firmware accepted by an intentionally trusted signing authority, or a compromised host operating system. These may be addressed by later threat-model extensions.

## 5. Security domains and trust chain

The intended trust chain is:

```text
Baochip hardware root of trust
          |
          v
Boot0
          |
          v
Boot1 -- signature checks, lifecycle policy, COREUSER protection
          |
          v
Xous loader -- verifies kernel and signed application image
          |
          v
Xous kernel -- process isolation and authenticated IPC sender
          |
          v
BaoBaB identity / capability policy
          |
          v
Trusted hardware services
          |
          v
Applications with explicitly granted capabilities
```

Each stage MUST authenticate the next stage according to the platform's supported boot protocol. A stage MUST NOT infer trust merely because the next stage started successfully.

The system MUST distinguish:
- **image integrity:** the loaded image matches a verified signed image;
- **publisher identity:** which authorized signing identity approved the image;
- **application identity:** which specific executable/package is requesting service;
- **authorization:** which operations that identity is permitted to perform;
- **user intent:** whether the user approved this particular sensitive action.

These are separate checks.

## 6. Application identity and signed manifests

### 6.1 Required identity

Every security-relevant process MUST have a kernel/loader-established identity record containing at least:
- stable application identifier;
- verified executable identity (cryptographic digest or equivalent authenticated image reference);
- publisher/signing identity and trust class;
- manifest version;
- process-instance identifier unique for the lifetime of the boot;
- process PID as a routing attribute, not as the sole identity;
- approved capability set;
- development/production provenance.

Applications MUST NOT supply or override these fields through IPC arguments, environment variables, display names or local configuration.

### 6.2 Manifest binding

A capability manifest MUST be cryptographically bound to the executable it describes and included in, or authenticated by, the trusted signed-image process. The loader or kernel MUST verify the binding before any capability is granted.

For the current static detached-app model, the design must account for the fact that the loader currently verifies a whole detached application image. A per-application manifest MUST NOT be trusted until its entries are bound unambiguously to the actual executable boundaries and identities inside that image.

A future independently installed application model additionally requires:
- trusted publisher policy;
- signature and executable hash verification;
- manifest validation;
- version and rollback policy;
- installation authorization;
- explicit capability review.

A signed application receives no privilege by default.

### 6.3 Example manifest (illustrative only)

```toml
[application]
id = "baobab.wallet.bitcoin"
manifest_version = 1

[capabilities]
public_hash = true
bitcoin_testnet4_sign = true
ethereum_sepolia_sign = false
protected_key_use = true
private_key_export = false

[policy]
requires_foreground = true
requires_physical_confirmation = true
```

The manifest is a request/authorization input to the trusted policy process, not a self-enforcing permission file.

## 7. Process-instance identity and capability lifecycle

The kernel or another trusted kernel-integrated component MUST assign a process-instance identifier that:
- is not supplied by the application;
- cannot be forged by another process;
- is unique for the lifetime of the boot;
- is never reused during that boot;
- fails closed if its finite identifier space is exhausted.

A capability grant MUST be bound to the process instance, not only its PID.

On process termination, the system MUST:
1. revoke all capabilities and pending physical approvals for that process instance;
2. invalidate outstanding signing challenges and key-use authorizations;
3. ensure queued messages cannot be interpreted as requests from a later process that reuses the PID;
4. prevent delayed replies from restoring a revoked grant;
5. release owned resources and report cleanup failures.

The service MUST revalidate the caller instance and grant at the point the protected operation is executed, not only when a connection is first established.

A service connection or server name is not a durable authorization credential.

## 8. Capability policy manager

### 8.1 Responsibility

BaoBaB MUST have a trusted capability policy component, integrated with the kernel/loader trust model. It is the authoritative source of application grants and revocations.

The component MUST:
- validate authenticated application identity;
- validate manifest authenticity and schema;
- compare requested capabilities with trusted publisher/application policy;
- grant the minimum permitted capability set;
- bind grants to a process instance;
- support expiry and revocation;
- provide an auditable decision reason without exposing secrets;
- deny by default when identity or policy cannot be established.

It MUST NOT trust application names, caller-provided PID fields, local files, environment variables or self-asserted security classes.

### 8.2 Capability granularity

Capabilities MUST identify operations and scope, not broad access to a peripheral. For example:
- `PublicHash(SHA256)`
- `PublicVerify(algorithm)`
- `DeveloperTransactionSign(BitcoinTestnet4)`
- `DeveloperTransactionSign(EthereumSepolia)`
- `ProtectedKeyUse(key_namespace, operation)`
- `UsbHidAuthentication(profile)`
- `DisplayControl`
- `InputRead`
- `SandboxStorage(quota, namespace)`

A grant for one network or operation MUST NOT imply a grant for another. A grant to request a service MUST NOT imply direct register, MMIO, DMA or memory access.

### 8.3 Denial and errors

Authorization MUST fail closed. Unknown identity, malformed manifest, missing policy, stale process instance, revoked grant, service failure, timeout, invalid network, invalid key namespace or failed user confirmation MUST deny the operation.

The service SHOULD return stable error categories that do not disclose secret key existence, key contents or sensitive internal state.

## 9. COREUSER and hardware ownership

COREUSER is a hardware access-control layer for specific hardware key/data-slot resources. It complements, but does not replace, application capabilities.

Requirements:
1. Preserve Boot0/Boot1/Fw0/Fw1 semantics and the existing Boot1 protection sequence.
2. Preserve PID 3 as the existing trusted keystore owner under the current platform arrangement.
3. Keep ordinary Xous processes in the least-trusted hardware class.
4. Do not assign new BaoBaB applications to Fw0 to bypass service authorization.
5. Do not expose key-slot, RRAM or security-controller MMIO to ordinary applications.
6. Do not change COREUSER mappings, protection locks, OTP, eFuses, IFR, one-way counters or secure-boot policy as part of application development.
7. Hardware services MUST have one documented owner for each exclusive peripheral/resource.
8. Any proposed change to hardware privilege assignments requires a separate threat model, boot-chain review, source review, negative tests and explicit project-owner approval.

The Crypto Service may be a least-trusted Xous process that requests narrowly defined operations from the existing trusted keystore. Whether a given SCE operation is accessible through that arrangement must be established from the exact hardware/API design; do not assume COREUSER Fw0 is a general SCE privilege.

## 10. Developer and debug policy

### 10.1 Two different meanings of developer mode

The implementation MUST distinguish:

**Silicon developer lifecycle:** Baochip's hardware/one-way-counter lifecycle state, which affects boot policy and secret erasure. This state is security-sensitive and may be irreversible.

**BaoBaB development policy:** a software/firmware policy that enables explicitly scoped development conveniences in a development build.

The BaoBaB development policy MUST NOT be implemented by changing the silicon developer lifecycle state. It MUST NOT write one-way counters or trigger secret erasure.

### 10.2 Development exception

A development build MAY permit a narrow diagnostic capability for Welcome. The exception MUST:
- be established by trusted build/boot/kernel policy;
- be impossible for an application to enable itself;
- be explicitly allowlisted by operation;
- require explicit physical user approval when accessing restricted diagnostics;
- be temporary, one-shot or short-lived;
- be revoked on completion, timeout, app exit, disconnect or reset;
- be unavailable in production builds;
- never grant signing, private-key export, firmware signing, key administration or mainnet access.

The global development flag changes eligibility for a specific capability; it does not disable identity checks, capability checks, resource ownership or user confirmation.

A local `DEBUG=true`, Cargo feature in an ordinary app, environment variable or editable config file is not a trusted authorization source.

### 10.3 Welcome restrictions

Welcome is a standard/non-security application. In a development build it MAY request fixed public hardware diagnostic operations through the trusted service after an explicit user confirmation. It MUST NOT:
- receive private-key or seed material;
- generate or export wallet keys;
- sign Bitcoin or Ethereum transactions;
- invoke arbitrary cryptographic hardware operations;
- elevate its own security class;
- persist a privileged grant across sessions or reboot.

## 11. Trusted hardware services

### 11.1 General requirements

Each sensitive hardware service MUST:
- authenticate the actual IPC caller using trusted identity;
- validate capability and process-instance binding;
- validate all request fields and bounds;
- serialize exclusive hardware use;
- own hardware buffers and resource lifecycle;
- enforce bounded operations and timeouts;
- zeroize temporary secret material where applicable;
- return only the minimum required result;
- record non-secret audit evidence;
- release or safely quarantine resources on failure;
- deny by default.

Clients MUST NOT access SCE/BIO/uDMA/keystore registers, shared hardware memory or protected key slots directly.

### 11.2 Crypto Service

The Crypto Service is the only public BaoBaB API for cryptographic operations that require trusted hardware or protected keys.

It MUST separate:
- public hashing and verification;
- development diagnostic KATs;
- developer transaction signing;
- production protected-key operations;
- key administration.

These operations MUST have distinct capabilities. Diagnostic access MUST NOT imply transaction signing. Transaction signing MUST NOT imply key export or arbitrary signing.

The service MUST identify the actual backend used (software CPU, CPU ISA acceleration, SCE or protected keystore operation). A software fallback MUST NOT be reported as a hardware PASS.

The existing `sha2-bao1x` boot implementation MUST NOT be called directly from Welcome or an ordinary Xous process. A safe runtime SCE owner and memory/serialization model require separate implementation review.

### 11.3 Existing keystore

The existing Xous keystore is security-critical and must remain the exclusive owner of its protected resources. Its current API includes wrapping/unwrapping and AES operations, but the inspected source contains a TODO about limiting server connections and notes that incoming operation structures need hardening.

Before relying on it for wallet protection:
- define and enforce caller authorization inside the keystore service;
- prevent unauthorized wrap/unwrap and AES-oracle access;
- authenticate domain/namespace ownership independently of a client-provided domain string;
- validate message lengths, enum values and all serialized structures;
- define key lifecycle, zeroization and error behavior;
- verify the master-key lifecycle across relevant boot modes.

No wallet implementation may treat the current API as an already-qualified application ACL.

## 12. User presence and trusted confirmation

Physical user confirmation is required for:
- developer transaction signing;
- production transaction signing;
- key creation, deletion, recovery or reset;
- changes to security-sensitive capability grants;
- any exceptional diagnostic access outside the ordinary application policy.

The confirmation UI MUST be rendered and controlled by a trusted system component, not merely by the requesting application. The service MUST bind approval to:
- authenticated process instance;
- operation and capability;
- network;
- key handle/namespace;
- exact parsed transaction digest or diagnostic request;
- expiry and one-time nonce.

Approval MUST be one-shot and consumed by the exact operation. Any changed field invalidates approval.

The system MUST show the actual transaction data parsed by the trusted signer. It MUST NOT trust client-supplied summaries, recipient labels, token metadata, fiat values, network names or change-output labels.

## 13. Developer transaction signing

The initial device-side developer signing scope is:
- Bitcoin Testnet4;
- Ethereum Sepolia (chain ID 11155111);
- secp256k1;
- device-generated keys;
- no private-key or seed export;
- physical confirmation for every transaction;
- explicit test-network-only signing.

The Bitcoin Testnet4 signer and Ethereum Sepolia signer MUST have separate key namespaces and network policies. The signer MUST reject mainnet and wrong-network transactions independently of UI.

Firmware image signing, application publisher signing, device attestation and transaction signing MUST use distinct key material, derivation domains, storage namespaces, access controls and operational processes. No cross-role key reuse is permitted.

The signing service MUST parse and validate transactions internally, display the exact parsed transaction, bind approval to its digest, and return only a signature or signed transaction. The host may construct unsigned transactions and relay signed transactions but MUST NOT receive private key material.

### 13.1 Key storage gate

No persistent device developer keys may be generated until a safe Dabao storage backend is designed and qualified.

The following are not acceptable substitutes:
- assuming PDDB exists on Dabao;
- arbitrary RRAM writes;
- reuse of boot/attestation/root key slots;
- changing one-way counters or lifecycle state;
- storing plaintext keys in ordinary app memory or logs;
- silently falling back from persistent to RAM-only storage.

A RAM-only disposable test mode MAY be separately proposed, but must be clearly labelled ephemeral, require explicit user acknowledgement, warn that reset loses funds permanently, and be restricted to valueless disposable tests. It MUST NOT be an automatic fallback.

## 14. Storage, recovery and key lifecycle

Every key namespace MUST have a documented owner, purpose, network, origin, lifecycle and recovery policy.

Key generation MUST use a qualified cryptographic entropy source through its supported owner/API. Raw TRNG MMIO or an unbounded HAL read loop MUST NOT be called by an application.

Temporary secret buffers MUST be zeroized where feasible. Secret values MUST NOT appear in logs, console output, panic messages, IPC metadata, telemetry or crash reports.

Key deletion/reset MUST be explicit, physically confirmed and documented as irreversible where no backup exists. A backup/restore design requires a separate threat model, authentication, anti-rollback strategy and user-facing recovery procedure.

## 15. Resource ownership and isolation

The platform MUST maintain a single documented owner for exclusive resources, including:
- COREUSER and protected key slots;
- SCE;
- TRNG;
- BIO cores and FIFOs;
- BIO BDMA;
- peripheral uDMA channels;
- display controller and pins;
- I2C buses and device drivers;
- USB endpoints and permission state.

Applications access these resources through narrow APIs. They MUST NOT bypass Xous resource ownership using raw MMIO, arbitrary physical addresses, forged process identities or direct shared-memory mappings.

No generic DMA API may accept arbitrary client-provided physical addresses. DMA buffers require explicit ownership, mapping, alignment, bounds, endpoint and completion validation.

## 16. Logging and audit evidence

Security logs MUST be useful without revealing secrets. They MAY include:
- application identifier and process-instance reference;
- capability decision and non-sensitive reason code;
- operation class and network;
- user approval/decline/timeout;
- backend identity;
- result category and duration;
- resource cleanup outcome.

They MUST NOT include:
- private keys, seeds, mnemonics or key derivation intermediates;
- raw entropy or TRNG output;
- plaintext protected-key data;
- unrestricted memory dumps;
- sensitive transaction data beyond what is necessary for the user's local history.

Audit logs are not a substitute for authorization.

## 17. Required negative security tests

The security system is not accepted based only on successful operations. At minimum, test:

### Identity and process lifecycle
- unknown/unsigned application denied;
- signed application without a capability denied;
- renamed application denied;
- forged identity fields denied;
- altered executable or manifest denied;
- PID reuse does not inherit old grants;
- stale queued message after process exit denied;
- delayed response cannot restore revoked capability;
- process-instance exhaustion fails closed.

### Capability and development policy
- ordinary application cannot access crypto hardware;
- Welcome cannot sign even in development mode;
- Welcome diagnostic grant cannot access protected keys;
- diagnostic capability cannot be converted into signing capability;
- production build rejects all development exceptions;
- app cannot change global development policy;
- expired, revoked, mismatched and replayed approvals denied.

### Transaction signing
- Bitcoin mainnet and unsupported Bitcoin formats denied;
- Testnet4 request with wrong chain context denied;
- Sepolia transaction with any chain ID other than 11155111 denied;
- key/network mismatch denied;
- altered transaction after review invalidates approval;
- malformed PSBT/RLP, duplicate inputs, overflow and unsupported script/type denied;
- host-supplied display summary mismatch detected;
- no private key or seed returned over IPC/USB or written to logs.

### Hardware and resource ownership
- direct client access to protected resources denied;
- concurrent access serialized or rejected;
- timeout and cleanup failures are visible;
- hardware unavailable never becomes PASS through software fallback;
- no diagnostic test writes OTP, eFuse, IFR, secure-boot state, security locks, one-way counters or arbitrary RRAM.

## 18. Development, qualification and release gates

### Gate A — architecture
- [ ] Project-owner approval of this specification.
- [ ] Confirm exact pinned Xous APIs and boot/loader process layout.
- [ ] Define application identity record and signed manifest binding.
- [ ] Define process-instance lifecycle and stale IPC handling.
- [ ] Define capability schema, policy ownership and revocation API.
- [ ] Audit keystore callers, wrap/unwrap and domain authorization.
- [ ] Design safe Dabao key persistence without lifecycle mutation.

### Gate B — host-verifiable policy
- [ ] Implement hardware-independent capability policy crate.
- [ ] Unit-test allow/deny matrix and all negative cases.
- [ ] Test process-instance reuse, expiration, revocation and replay.
- [ ] Test manifest schema and signature-binding logic.
- [ ] No private-key implementation is required at this gate.

### Gate C — Xous integration
- [ ] Add trusted kernel/loader identity handoff.
- [ ] Add kernel-owned process-instance IDs or equivalent non-reusable binding.
- [ ] Add trusted policy manager and narrow IPC API.
- [ ] Integrate caller checks inside each sensitive service.
- [ ] Preserve PID 3/Fw0 keystore ownership and COREUSER lock configuration.
- [ ] Verify existing console and Welcome application remain packaged and runnable.

### Gate D — developer signing
- [ ] Qualify entropy path.
- [ ] Qualify persistent key storage and recovery.
- [ ] Implement per-network device-generated keys.
- [ ] Implement trusted transaction parsing and review.
- [ ] Implement Testnet4 and Sepolia signing.
- [ ] Independently verify signatures and transaction network binding.
- [ ] Physically qualify approval, cancellation, timeout and revocation.

### Gate E — production readiness
- [ ] Remove development-only exception from production policy and artifacts.
- [ ] Verify publisher trust and update/rollback policy.
- [ ] Review kernel/loader attack surface and privilege separation.
- [ ] Conduct independent security review.
- [ ] Complete physical, fault-path and recovery qualification.
- [ ] Document residual risks and supported device lifecycle.

A CI pass, host test, source audit, successful IPC request or development signature is not physical qualification or production security certification.

## 19. Change control

Changes to the following require a separate security review and explicit project-owner approval:
- Boot0/Boot1 source or configuration;
- OTP, eFuse, IFR, one-way counters or security locks;
- COREUSER mapping or protection;
- key-slot layout or root-key derivation;
- loader signature and developer lifecycle policy;
- kernel identity/IPC security boundary;
- trusted keystore authorization;
- capability schema or production trust policy.

Security-sensitive changes MUST be made on a separate branch, include threat analysis and negative tests, preserve a known-good recovery path, and document failures and limitations.

The existing Welcome display implementation and qualified display drivers MUST remain stable during security architecture work unless a separate change is approved.

## 20. Current implementation status

As of this specification:

| Component | Status |
|---|---|
| Baochip boot signature verification | Existing platform mechanism; source audited |
| COREUSER hardware classification | Existing platform mechanism; source audited |
| Kernel-originated IPC sender PID | Existing platform mechanism; source audited |
| Per-application signed identity manifest | Not implemented |
| Non-reusable process-instance capability binding | Not implemented |
| BaoBaB Capability Policy Manager | Not implemented |
| Trusted Crypto Service | Not implemented |
| Keystore caller ACL for BaoBaB wallet operations | Not established |
| Persistent Dabao developer wallet storage | Not qualified |
| Bitcoin Testnet4 signing on device | Not implemented |
| Ethereum Sepolia signing on device | Not implemented |
| Welcome development-only crypto diagnostics | Not implemented |

This specification is a design baseline. It intentionally does not authorize hardware lifecycle changes, key generation, wallet signing or production security claims.
