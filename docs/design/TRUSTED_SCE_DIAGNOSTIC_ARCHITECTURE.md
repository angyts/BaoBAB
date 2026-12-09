# Trusted Baochip SCE diagnostic architecture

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
**Xous revision audited:** \`bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9\`  
**Status:** design gate; no SCE service or hardware test implemented.

## 1. Purpose

Define a safe route for BaoBaB Welcome to request SHA-256/SHA-512 hardware known-answer tests without calling the existing \`sha2-bao1x\` crate from an ordinary Xous application.

## 2. Why direct reuse is not currently safe

The existing \`bao1x-boot/sha2-bao1x\` crate is \`no_std\`, but \`no_std\` does not mean safe for an ordinary Xous process.

Its \`lib.rs\` explicitly warns:
- Do not use in environments with concurrency or virtual memory.
- Unsafe assumptions in the implementation depend on those constraints.

Its \`core_api.rs\`:
- Creates a CSR wrapper directly from \`HW_COMBOHASH_BASE\`.
- Creates a static slice from \`HW_SEG_HOUT_MEM\`.
- Documents that this fixed segment-memory access is safe only in single-threaded machine-mode environments.

The existing HAL service maps IOX, OSTIMER and IRQ regions, but the audited \`services/bao1x-hal-service/src/main.rs\` does not map or own the ComboHash SCE registers/segment memories.

Therefore:
- Do not add \`sha2-bao1x\` as a direct Welcome dependency.
- Do not call it from a normal Xous process, even if that process currently has one thread.
- Do not map SCE registers independently from multiple apps/services.
- Do not infer that boot-time use by \`sigcheck\` provides a runtime Xous API.

## 3. Required design properties

Any future runtime SCE path must provide all of these:

1. **One trusted owner** of ComboHash registers and all shared SCE segment memories.
2. **Explicit mapping and access control** for the SCE CSR and segment-memory regions.
3. **Serialized transactions** across SHA-256 and SHA-512; no interleaving between clients.
4. **Bounded completion**. A stuck engine must time out and latch a fault rather than spin forever.
5. **Bounded input size** and fixed output sizes.
6. **No arbitrary DMA or physical address arguments** from clients.
7. **Private test material only**. Use public KAT inputs and no production keys.
8. **Result provenance**. The response must identify the actual backend and whether it was hardware.
9. **Failure cleanup**. Clear/overwrite shared message and output buffers where supported, invalidate engine state after timeout, and refuse further operations until safe recovery.
10. **No client-visible raw SCE memory or register access**.

## 4. Architecture options

### Option A — Kernel-owned SCE syscall/service (preferred for strict ownership)

The kernel is the sole trusted owner and exposes a small, fixed diagnostic operation:
- SHA-256 known-answer test.
- SHA-512 known-answer test.
- Optional bounded hash request later, if there is a product requirement.

The kernel validates operation ID and fixed-size inputs, serializes SCE access, programs the engine, waits with a deadline/interrupt, compares against a public expected digest (for a KAT), and returns only a bounded status/result.

Advantages:
- Kernel already runs in machine mode and owns privileged memory mappings.
- No new user-mode process needs direct SCE mapping.
- A client cannot access SCE segment RAM directly.

Costs/risks:
- Adds cryptographic hardware handling to kernel code and kernel attack surface.
- Must prove syscall execution cannot block unrelated scheduling or kernel work.
- Kernel code needs a robust timeout/interrupt strategy and hardware lock.
- This should be a narrow diagnostic operation, not a general-purpose raw hash API.

### Option B — Dedicated privileged hardware service

Use only if the Xous architecture can provide a service with the necessary SCE access semantics without violating the \`sha2-bao1x\` virtual-memory/concurrency assumptions. The current HAL service does not map SCE and ordinary Xous processes are not machine mode. A normal service with a mutex alone is not sufficient if the implementation still relies on fixed physical pointers and machine-mode assumptions.

Before selecting this option, verify Xous memory mapping permissions, process address-space rules, interrupt behaviour and whether the engine can be mapped safely into one service. Do not assume that the HAL service is privileged merely because it is named HAL.

### Option C — Boot-time machine-mode self-test

Run a small SHA-256/SHA-512 KAT in an appropriate Boot1/loader/kernel initialization stage while machine-mode ownership is exclusive, then publish immutable boot-test status to Xous.

Advantages:
- Matches the documented execution assumptions of the existing SHA backend.
- Avoids exposing SCE registers to an application.

Costs/risks:
- Tests at boot, not on demand.
- Must ensure the SCE engine is not concurrently used by signature verification or other boot operations.
- A runtime Welcome rerun requires a different architecture.
- Boot-time failure handling must not brick or block recovery.

## 5. Recommendation

Do not implement a runtime SCE service until the memory map and privilege model are verified.

First create a proof-of-concept design review for Option A versus Option C, using the exact kernel syscall and boot sequence. Prefer a narrow KAT operation over exposing arbitrary hash inputs.

If a runtime service is selected, adapt the SCE driver specifically for Xous rather than importing the current machine-mode-only crate unchanged. The adapted implementation must use explicit kernel-authorized mappings, an exclusive owner, bounded completion and no fixed global slice assumptions.

## 6. Diagnostic semantics

A passing SHA KAT means only that the selected SHA operation returned the expected digest for the tested public vector.

It does not prove:
- SCE tamper resistance.
- Fault resistance.
- Correctness for all input lengths.
- Key storage security.
- HMAC availability.
- PKE availability.
- SCE DMA availability.

Use separate IDs and provenance:
- \`CryptoSha256Kat\` / \`CryptoSha512Kat\` with hardware evidence only when the SCE engine path is positively established.
- Software KATs must use separate identifiers/status metadata and never be labelled hardware PASS.
- If no safe runtime or boot-time path is available, report \`Unavailable\`.

## 7. Next audit checklist

- [ ] Inspect the Xous syscall dispatch and kernel platform module boundaries for the safest narrow KAT integration point.
- [ ] Inspect how Boot1 invokes \`sigcheck\` and when ComboHash is used during boot.
- [ ] Identify SCE CSR and segment-memory physical regions and Xous mapping permissions.
- [ ] Determine whether SCE exposes an interrupt/status path suitable for bounded completion.
- [ ] Confirm whether the ComboHash engine is shared with other runtime security operations.
- [ ] Choose Option A or C with an explicit threat-model review.
- [ ] Only then implement one SHA-256 KAT, followed by SHA-512.

## 8. Sources

All links are pinned to the inspected Xous revision:
- [sha2-bao1x crate safety warning](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/bao1x-boot/sha2-bao1x/src/lib.rs)
- [sha2-bao1x core API and fixed SCE memory](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/bao1x-boot/sha2-bao1x/src/core_api.rs)
- [Bao1x HAL service mapping and dispatcher](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/main.rs)
- [Kernel TRNG owner example](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/kernel/src/platform/bao1x/rand.rs)
- [HAL signature-checking integration](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/sigcheck.rs)

This document is a design gate only. It does not establish that any SCE KAT has run on the user's physical Baochip.



## 9. User-initiated runtime invocation from Welcome

The diagnostic is intended to be **on demand**, not an automatic boot-time test.

User interaction:
1. Welcome displays an explicit "Run cryptographic hardware tests" action.
2. The user presses it.
3. Welcome sends a fixed diagnostic request to the trusted SCE test owner.
4. The trusted owner runs the selected bounded KATs using public vectors and disposable test data.
5. The owner returns only per-test status, backend identity, duration and stable error code.
6. Welcome displays the results and records their evidence provenance.

The UI/client is the initiator, not the hardware executor. The trusted owner must not accept arbitrary register addresses, memory addresses, keys, DMA descriptors or unrestricted hash jobs from Welcome. For an initial MVP, fixed operations are preferable: SHA-256 KAT and SHA-512 KAT only.

The user's button press does not make the existing machine-mode-only `sha2-bao1x` crate safe in a user-mode service. It only controls *when* a trusted operation is requested. Runtime invocation still requires a safe execution owner:
- a narrowly scoped kernel syscall/operation, or
- another architecture proven to preserve the SCE mapping and machine-mode assumptions.

Boot-time KAT is an alternative evidence source, not the desired user interaction. If only boot-time execution is safe in the current Xous architecture, Welcome may display the recorded boot result and explain that rerunning is unavailable; do not pretend a button-triggered test ran when it only displays stale boot status.

The AES Zkn test is a separate path: it is CPU instruction acceleration, not the SCE ComboHash owner. A Welcome request can invoke a fixed AES KAT only after the Xous target build is proven to select the `bao1x` backend and the runtime execution context supports the Zkn instructions. Record its backend separately from SCE SHA.
