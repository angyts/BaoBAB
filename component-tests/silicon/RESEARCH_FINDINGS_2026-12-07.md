# Baochip-1x silicon diagnostics research — 2026-12-07

**Repository:** angyts/BaoBAB  
**Base:** main at fd8ce95e620063488ed07b771eb1e7eb4774bc48  
**Xous/HAL/PAC pin:** bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9  
**Board:** Dabao / Baochip-1x development board; exact silicon stepping is not safely reported by current runtime APIs.  
**Status:** source audit and test-gap analysis. No new physical qualification is claimed by this document.

## 1. Executive findings

The existing diagnostic inventory is useful but overstates the amount of silicon qualification currently available. There are real hardware blocks and useful APIs, but many Welcome records are either software-only checks, smoke tests, partial internal loopbacks, or explicitly unavailable.

The most important conclusions are:

1. **TRNG:** one kernel-owned physical ring-oscillator TRNG exists. Normal Xous TRNG service output is conditioned/whitened ChaCha8 output seeded from kernel entropy, not raw TRNG output. Dabao's TRNG health/error IPC operations are explicitly unimplemented in the pinned revision. The low-level HAL raw reader has unbounded BUFREADY loops. Welcome must not access TRNG MMIO or run a second owner.
2. **SCE SHA:** Baochip SCE ComboHash SHA-256/SHA-512 hardware exists and is used by the boot-time image-signature path. The existing `sha2-bao1x` crate explicitly relies on single-threaded machine-mode assumptions and fixed SCE segment-memory mappings. It is not safe to call from Welcome. No runtime Welcome-facing SCE service exists.
3. **HMAC/PKE/SCE DMA:** ComboHash selector definitions do not constitute a complete HMAC driver. The inspected revision exposes no ordinary Xous PKE operation API suitable for this test, and no supported SCE DMA diagnostic adapter. These remain UNAVAILABLE, not FAIL.
4. **AES:** a RISC-V Zkn AES instruction backend exists in Xous, but it is CPU ISA acceleration, not an SCE AES peripheral operation. The final target feature graph must prove that the selected binary uses the Baochip backend before a KAT can be labelled accelerated/hardware.
5. **BIO:** four BIO cores, four FIFO queues and a resource manager are exposed in Xous. The current BaoBAB loopback is useful, but its FIFO0/FIFO3 tests do not isolate FIFO0 and FIFO3 independently: they test a paired FIFO path on the first core for which a result is returned. Core loopback and FIFO ownership tests need separate acceptance definitions. The current resource-release check only verifies core grants.
6. **uDMA:** peripheral uDMA hardware and channel APIs exist. The HAL explicitly describes unsafe physical-buffer requirements and warns of footguns. A generic Welcome DMA test is not safe until a specific endpoint, ownership, physical buffer mapping, alignment, completion and cleanup path are selected. Do not pass arbitrary addresses from Welcome.
7. **SRAM:** the current 1 KiB heap scratch pattern is a valid bounded software-allocation test. It is not a physical SRAM-region scan or full-chip memory qualification. Both SRAM IDs currently execute essentially the same 256-word/32-bit walking/inverse pattern.
8. **RRAM/security:** no approved read-only live RRAM adapter or runtime read-only security-status API was found in the current Welcome path. Preserve build artifact hashes as build evidence only. Do not use HAL APIs that reconfigure the controller or claim IRQ merely to probe it.
9. **Software crypto:** SHA-256, HMAC-SHA256, AES-256, Keccak-256 and secp256k1 checks in Welcome are software-library tests. They are not evidence of SCE execution, hardware key isolation or cryptographic certification.
10. **Physical tests:** UAT has meaningful human-confirmed e-paper/haptic evidence, partial motion evidence and button interaction evidence. Motion six-axis qualification remains inconclusive. Native speaker output remains unqualified. USB echo requires an independent host-side comparison. MMU smoke test is inconclusive and is not a comprehensive isolation proof.

No undocumented register address or guessed peripheral pin is introduced here. All proposed tests below use existing Xous service/resource ownership or remain research-only until a safe owner is established.

## 2. Rules applied

- Manufacturer documentation and exact pinned Xous source take precedence over comments, mocks, or a newer branch.
- A peripheral register block does not prove that pads are routed to the Dabao header or that a usable Xous API exists.
- No raw MMIO from Welcome, no bypass of Xous ownership, no competing BIO/TRNG/uDMA owners.
- No OTP, eFuse, IFR, Boot0/Boot1, secure-boot policy, one-way counter, security-lock, key-slot or arbitrary RRAM writes.
- Never probe arbitrary physical addresses or live kernel/other-process memory.
- Every operation is bounded, has an explicit owner and cleans up resources. Where the pinned HAL itself has an unbounded wait, do not invoke it as a Welcome diagnostic.
- A software KAT is labelled software. Hardware evidence requires positive proof of the actual hardware execution path.
- Human confirmation, hardware readback, electrical measurement, software report and build artifact are different evidence types.
- No physical result is inferred from CI, source review, console IPC acknowledgement, a low BUSY pin, or a host simulation.

## 3. Source and document audit

### BaoBAB source reviewed

- `docs/design/WELCOME_MVP.md`
- `docs/design/SILICON_SELF_TEST_PLAN.md`
- `docs/design/WELCOME_UAT_2026-12-07.md`
- `AGENTS.md`, `agents.py`, `MISTAKES_MADE.md`
- `apps/welcome/src/diagnostics.rs`
- `apps/welcome-device/src/integrity.rs`
- `apps/welcome-device/src/main.rs`
- `apps/welcome-device/src/test_runner.rs`
- `drivers/README.md`, `drivers/bio_diagnostic.rs`, `drivers/motion.rs`
- `docs/design/TRNG_CRYPTO_API_AUDIT.md`
- `docs/design/TRUSTED_SCE_DIAGNOSTIC_ARCHITECTURE.md`

### Pinned Xous source reviewed

All links below are pinned to `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`.

- Kernel TRNG owner: `kernel/src/platform/bao1x/rand.rs`
- HAL TRNG: `libs/bao1x-hal/src/sce/trng.rs`
- Dabao TRNG server: `services/bao1x-hal-service/src/servers/trng.rs`, `services/bao1x-hal-service/src/trng/dabao.rs`
- BIO API/resource manager: `libs/bao1x-api/src/bio.rs`, `libs/bao1x-api/src/bio_resources.rs`, `libs/bao1x-hal/src/bio.rs`
- uDMA API/HAL: `libs/bao1x-api/src/udma.rs`, `libs/bao1x-hal/src/udma/mod.rs`
- SCE ComboHash selectors: `libs/bao1x-api/src/sce/combohash.rs`
- SCE SHA backend: `bao1x-boot/sha2-bao1x/src/lib.rs`, `bao1x-boot/sha2-bao1x/src/core_api.rs`
- AES Zkn backend: `services/aes/src/zkn.rs`, `services/aes/Cargo.toml`
- Signature verification integration: `libs/bao1x-hal/src/sigcheck.rs`

Primary project references listed by the self-test plan:
- Baochip RTL and documentation: https://github.com/baochip/baochip-1x
- Baochip register reference: https://ci.betrusted.io/bao1x/
- Baochip field notes: https://github.com/angyts/getting-started-baochip/tree/main/peripherals
- Pinned Xous tree: https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9

## 4. Per-diagnostic disposition

The status below describes what can be established from source and current UAT. It is not a claim that every item has been physically rerun on the current candidate.

| Diagnostic ID | Hardware/API reality | Current evidence and gap | Safe next action |
|---|---|---|---|
| CpuArithmetic | CPU arithmetic instructions exist; ordinary user-mode code is the supported test surface. | UAT PASS, software-reported. Small arithmetic vector only. | Keep bounded multi-vector arithmetic and overflow/shift cases; label software-reported CPU execution, not silicon certification. |
| CpuControlFlow | CPU branch/control flow exists. | UAT PASS, software-reported; small loop only. | Add deterministic branch vectors and compare checksums. |
| SchedulerIpc | Xous scheduler, timer and IPC exist. | UAT PASS; current 2 ms timer sleep is a scheduler/timer smoke check, not a measured IPC round trip. | Add explicit self/peer IPC request-response with deadline and process cleanup. |
| SramScratch | Allocator-backed SRAM is available to the process. | UAT PASS; current 256 x u32 (1 KiB) heap vector. | Keep allocation bounded; test boundaries, inverse and address-derived patterns; release by scope. |
| SramWalkingBits | Same allocated SRAM surface. | UAT PASS; implementation duplicates the SramScratch loop. | Give this ID a distinct, documented pattern set or remove the duplicate ID in a versioned schema change. |
| RramReadOnly | RRAM exists, but no safe live read-only Welcome adapter is present. | UNAVAILABLE by source; candidate SHA files are build artifacts only. | Remain UNAVAILABLE. Research a documented immutable metadata API only; no controller probing, writes, erase, IFR or arbitrary address reads. |
| TrngAvailability | Single kernel-owned physical TRNG; normal Xous service exposes conditioned output. | UAT PASS for service request path. Does not prove raw-source health or entropy quality. | Use the documented TRNG manager IPC with a bounded response and explicit connection cleanup; label service/CSPRNG availability. |
| TrngBoundedOutput | Same conditioned service API. | UAT PASS for repeated scalar responses; current implementation uses eight fixed scalar requests, not a bounded FillTrng buffer test. | Replace with a documented bounded fill-buffer request if its IPC contract is verified; validate length and timeout. Never log output. |
| TrngHealthStatus | Health/error opcodes exist in shared API, but Dabao server handlers are `unimplemented!()`. | UNAVAILABLE. Low-level HAL has generation count/status fields but no supported Dabao health API; raw wait loops are unbounded. | Keep UNAVAILABLE. Do not call health opcodes or raw HAL reader. A separate kernel-owned bounded status design needs review. |
| CryptoHashKat | SCE ComboHash has SHA selectors; boot-only SHA implementation exists. | Existing Welcome software KATs do not exercise SCE. | Hardware test unavailable until safe exclusive SCE owner; software SHA KAT belongs in SoftwareSha256. |
| CryptoHmacKat | HMAC selector constants exist, no complete Xous SCE HMAC driver found. | No hardware KAT. | UNAVAILABLE; do not treat software HMAC as SCE. |
| CryptoAesKat | AES Zkn CPU instruction backend exists behind feature selection; not SCE AES. | Existing AES software KAT only. | First prove final target feature graph selects Zkn; otherwise keep software result separate. |
| CryptoPublicKeyKat | ECC software libraries exist; no safe general SCE PKE operation API found. | No hardware public-key KAT. | UNAVAILABLE as hardware. Software secp256k1 remains separate. |
| BioCore0..3 | Four BIO cores and resource manager exist. | UAT PASS for internal FIFO round-trip on each requested core; no external pins or DMA. | Preserve single-core-at-a-time, claim exact core+FIFO pair, bounded loop, stop/deinit/release. Add failure-path tests. |
| BioFifo0..3 | Four FIFOs exist; API exposes FIFO enum/handles. | Existing mapping tests FIFO1->FIFO2 or FIFO0->FIFO3 as pairs. FIFO0/FIFO3 IDs do not independently isolate their named FIFO. | Redesign as four explicit FIFO cases with documented supported host/core directions and per-FIFO empty/full/round-trip criteria. |
| PeripheralUdma | Peripheral uDMA hardware and HAL exist. | UNAVAILABLE in Welcome. HAL requires physical buffers in permitted memory and unsafe API use. | Pick one supported endpoint already owned by its driver. Do not build a generic raw uDMA test. Test through endpoint service only. |
| BioBdma | BIO BDMA exists, with memory-window filtering and explicit resource configuration. | UNAVAILABLE in Welcome. No isolated bounded DMA adapter. | Review DmaFilterWindows and current resource manager semantics; only test a private scratch buffer in a narrow whitelist after separate design approval. |
| SecurityStatusReadOnly | Security hardware and boot policy exist, but no approved runtime read-only status adapter identified. | UNAVAILABLE; dev build is not production attestation. | Keep unavailable; use only documented read-only public status APIs if found. |
| FirmwareIdentity | Xous Ticktimer version and Cargo package version APIs exist. | UAT PASS; only basic nonempty version check. | Record exact source/build identity separately; no authenticity claim or inferred silicon stepping. |
| Buttons | Board matrix hardware/wiring and scanner exist. | Normal input observed all nine press/release pairs. Dedicated test was INCONCLUSIVE in first UAT (41.37 s). Later repair commits address capture/rendering; second acceptance still required. | Run dedicated test, confirm all nine persistent marks and timeout semantics; never run competing scanner. |
| Haptic | DRV2605L I2C device and shared haptic adapter exist. | UAT PASS with human-confirmed vibration; previous mistakes document bus ACK is not physical output. | Keep read-only probe separate from actuation. Physical test remains explicit, bounded, human-confirmed; verify cleanup/readback. |
| Epaper | Display controller and qualified transport exist. | UAT PASS human-confirmed; 8/8 RAM patterns previously read back. | Preserve driver and cooldown policy. Do not conflate RAM readback with optical refresh or secure erase. |
| MotionSensor | MPU6050-compatible device at 0x68 is used by shared driver. | Gravity detected; six-axis movement masks varied and overall test is INCONCLUSIVE. Driver temporarily changes PWR_MGMT_1 then restores it. | Re-run with controlled one-axis-at-a-time movement; log raw deltas and masks without claiming calibration. Verify restoration even on I2C failure. |
| Audio | Board audio hardware may exist in component experiments; native path not qualified in Welcome. | Native speaker UNAVAILABLE/unqualified. Browser audio is not device evidence. | Keep unavailable until a client-side native audio adapter is integrated and electrically/audibly qualified. Avoid assuming I2S pads are header-routed. |
| UsbRoundTrip | USB CDC console and host IPC path exist. | UAT echo observed; requires host comparison. | Run `app test usb <hex-u32>`, compare exact challenge/echo on host, record transport and host evidence. |
| Rtc | Xous SystemTime uses PL031 in this target. | UAT PASS for ~1.1 s progression, not epoch accuracy. | Keep read-only progression test; no set-time/alarm writes. |
| BioResourceRelease | BIO resource manager supports claims/releases. | UAT PASS; current check tests core grant/release only, not FIFO/pin/IRQ resource combinations or failure cleanup. | Extend only via resource manager with exact test grants; ensure release on all exits. |
| EpaperRamReadback | Display controller exposes RAM read path via qualified bidirectional PC2 sequence. | Prior physical test 8/8 patterns over both planes; current UAT says eight patterns passed. | Preserve as hardware readback; no arbitrary controller memory addresses. |
| IoxLeaseEnforcement | IOX pin/resource ownership API exists in Xous. | No direct runtime enforcement test in Welcome; UNAVAILABLE/NOT_RUN. | Source audit ownership model first. Do not attempt deliberate lease bypass. |
| I2cBusHealth | I2C HAL/service exists. | No isolated bus electrical test; device ACK alone is not bus health. | UNAVAILABLE as a general bus test. Could report only bounded transaction to a known fitted device, with precise semantics. |
| UartLoopback | UART/uDMA peripherals exist. | No known safe external loopback wiring; UNAVAILABLE. | Do not short pins or guess header mapping. Requires verified board routing and explicit jumper procedure. |
| UartConsoleStatus | USB serial console operates in current development setup. | Console status/IPC is not a UART silicon loopback. | Keep as console availability observation only, not UART loopback. |
| DisplayBusySignal | BUSY GPIO is wired for display. | Display driver already uses BUSY assertion/release; a standalone test ID is not separately implemented. | Reuse controller's bounded wait and record observed active+idle transitions; never treat idle-only as PASS. |
| DisplayControllerRam | Same controller RAM path as EpaperRamReadback. | Duplicate semantic test ID. | Consolidate or define a distinct non-overlapping criterion in a future schema version. |
| UsbPermissionRevocation | Production consent/revocation boundary is deferred. | NOT_RUN/UNAVAILABLE in development console architecture. | Do not test as passed until a production USB permission service exists. Verify revoke on app exit/disconnect/reset. |
| I2cDevicePresence | Existing DRV2605L probe. | UAT PASS; proves expected identity response over I2C only. | Keep read-only identity test and report exact device ID/status evidence; no actuation claim. |
| CryptoSha256Kat | Software SHA-256 KAT is implemented. | UAT software PASS. Same semantic test as CryptoHashKat but different ID. | Rename/define as software-only in schema v2; no SCE attribution. |
| CryptoHmacSha256Kat | Software HMAC-SHA256 KAT is implemented. | UAT software PASS. Same semantic operation as CryptoHmacKat but different ID. | Keep software-only; hardware HMAC unavailable. |
| CryptoEd25519Kat | Ed25519 implementation is pure Rust; SHA may be hardware-backed in some boot-oriented dependency variants, but no safe Welcome hardware service. | No dedicated Welcome Ed25519 KAT. | Software KAT may be added under software ID only after public vectors and target build. |
| CryptoModularArithmeticKat | CPU modular arithmetic is possible; no SCE PKE API identified. | Code calculates a software vector but returns None, so record becomes UNAVAILABLE despite successful computation. | Fix semantic mismatch: either create software-only test ID and record PASS, or keep hardware ID unavailable without doing the unused calculation. |
| SceDma | SCE register/DMA definitions do not establish a supported Xous transfer API. | UNAVAILABLE. | Remain unavailable pending official programming model, owner, mapping and completion semantics. |
| SoftwareSha256 | RustCrypto SHA-256 software implementation. | UAT PASS, CPU/sha2. | Keep as software KAT. |
| SoftwareHmac | RustCrypto HMAC-SHA256 software implementation. | UAT PASS, CPU/hmac. | Keep as software KAT. |
| SoftwareAes | RustCrypto AES-256 software implementation. | UAT PASS, CPU/aes; no Zkn proof. | Keep software-labelled; add separate Zkn test only after target feature verification. |
| SoftwareKeccak | RustCrypto Keccak-256 software implementation. | UAT PASS, CPU/sha3. | Keep software-labelled. |
| SoftwareSecp256k1 | k256 software ECDSA sign/recovery plus known public fixture/address. | UAT PASS, software path. | Keep software-labelled; never use real funds/keys. |

## 5. Concrete implementation defects to address before expanding tests

### 5.1 Inventory and result semantics

- The inventory has 52 records, while the enum discriminants deliberately leave value 44 unused and use 48–52 for software tests. This is legal but fragile; the schema has no explicit name/version migration strategy for IDs.
- Several IDs duplicate semantics: CryptoHashKat/CryptoSha256Kat, CryptoHmacKat/CryptoHmacSha256Kat, EpaperRamReadback/DisplayControllerRam, SramScratch/SramWalkingBits (same implementation).
- CryptoModularArithmeticKat computes a software result but returns `None`, which the adapter records as UNAVAILABLE. That is internally inconsistent.
- Most adapter `Some(false)` outcomes are recorded as FAIL, while errors such as name lookup, IPC errors, missing service and unavailable resource are often collapsed into false. This loses the distinction between failed test, unavailable prerequisite, timeout and inconclusive evidence.
- Several paths use `expect()` for local report transitions. A malformed inventory or duplicate registration can panic the diagnostic process. Validate inventory/enum consistency with host tests before relying on it.
- The TRNG path opens a named connection and does not explicitly disconnect it. It uses repeated scalar requests, not the documented bounded fill-buffer path; response/timeout and connection cleanup need review.
- The adapter's software crypto calculations run before the inventory loop, so the corresponding records are not timed from their own attempt start. Keep each test's setup and measurement inside its own bounded attempt.
- FirmwareIdentity passes on a non-empty version string; that is availability of a version API, not validation of a firmware identity/hash.
- SchedulerIpc currently checks timer sleep only; it is not a separate IPC round-trip.
- SRAM tests use a Vec allocation and compare memory in place. This checks a 1 KiB allocator-backed region but does not prove physical SRAM bank coverage or address-bus faults.

### 5.2 BIO resource ownership and test correctness

- BIO loopback currently claims exact core plus FIFO pair through ResourceSpec and releases on success. On failure it intentionally quarantines the grant until reboot; this is safer than returning uncertain hardware state, but should be explicitly reported as a resource leak/quarantine outcome.
- The loopback program is a tiny internal FIFO transformation, not a pin-level BIO test and not a BDMA test.
- FIFO0/FIFO3 test IDs currently invoke FIFO0->FIFO3 as a pair; FIFO1/FIFO2 IDs invoke FIFO1->FIFO2. They are not four independent FIFO qualification tests.
- The FIFO test iterates cores and stops on the first non-None result. This is a capability probe for a paired route, not an exhaustive FIFO/core matrix.
- BioResourceRelease claims/releases each core only; it does not test FIFO, pin, IRQ or DMA-window release.

### 5.3 Motion and I2C cleanup

- The motion adapter uses raw HAL I2C construction rather than a shared named I2C owner/lease in the visible driver. Verify the pinned HAL's resource arbitration before any concurrent use.
- The sample path restores the prior power register after the data read, but early errors before entering the closure (or during subsequent reads) can return before restoration. Use a cleanup guard/structured result so restoration is attempted on every path.
- The movement thresholds are smoke-test thresholds at the documented default range, not calibrated engineering limits. Record axis deltas and controlled movement procedure.

### 5.4 Result/report model

- The result model supports NotRun, Pending, Pass, Fail, Skipped, Unavailable and Inconclusive. Preserve these distinctions.
- Hardware-only claims need stricter provenance rules than generic nonempty evidence. SoftwareReported must never satisfy a hardware diagnostic acceptance rule.
- Include per-test stable error codes for unavailable API, missing service, timeout, invalid response, resource busy, readback mismatch and cleanup failure. Do not store raw entropy, secrets, unrestricted register values or memory dumps.

## 6. Physical qualification console workflow

The development console is the supported control surface. Commands are explicit and user initiated.

1. Connect using the existing USB serial console (for example `tio /dev/cu.usbmodem...` on macOS). Confirm the REPL prompt; USB enumeration alone is not proof that Welcome started.
2. Check `app status welcome`.
3. Run the integrity suite with `app test integrity`. It is a source-level diagnostic run, not a substitute for the individual physical tests below.
4. Run `app test mmu` only as the bounded synthetic mapping smoke test; record INCONCLUSIVE when either mapping is refused. Do not describe it as full isolation qualification.
5. Run `app test usb deadbeef` (or another public challenge) and compare the exact echo independently at the host.
6. Run the display/button confirmation flow using `app test menu`; follow the on-device Select prompt. The dedicated button result is not accepted until all nine contacts are visibly and persistently marked.
7. Run `app test buttons` only when the device's current test flow requires it and never concurrently with Welcome's matrix owner. Prefer the single owner path.
8. Run `app test display` for the qualified visual/refresh suite and `app test ram` for controller RAM readback. Keep normal F7 cooldown and explicit D7 diagnostic policy unchanged.
9. Run `app test bio` only for the explicitly selected experimental display BIO backend; it is not the general BIO core/FIFO diagnostic.
10. Run `app test animation` for bounded display presentation timing; do not interpret it as silicon CPU performance.
11. Run the motion screen and record controlled per-axis observations; current source uses a bounded 40-sample movement check. The menu flow is the physical qualification path; there is no separate `app test motion` command in the current overlay.
12. Run haptic only through the explicit on-device confirmation flow. Do not treat I2C ACK as vibration.
13. Native audio remains unavailable. Do not use browser/host audio as evidence for the on-device speaker.

**Important:** `app test bio` is the experimental display transport benchmark in `test_runner.rs`; it is not the BIO silicon FIFO suite. The BIO core/FIFO/resource checks run as part of `app test integrity`.

## 7. Future work, ordered by safety

### P0 — correctness before adding hardware coverage

- Add host tests asserting one-to-one uniqueness between TEST_INVENTORY and TestId, stable IDs, no duplicate semantics without an explicit alias, and complete report transitions.
- Correct the modular-arithmetic test mismatch.
- Split test result mapping into Pass/Fail/Unavailable/Skipped/Inconclusive/timeout and never map an IPC/transport error to a hardware FAIL without evidence.
- Make TRNG connection cleanup explicit and replace scalar smoke loop with the documented bounded FillTrng IPC if the exact request/response contract is confirmed.
- Fix motion cleanup on every early-return path; verify I2C owner/lease semantics.
- Correct BIO FIFO tests to test the four FIFOs as distinct resources and make cleanup/quarantine visible.
- Add per-test evidence source/backend fields or a schema-versioned equivalent.

### P1 — source-level API and ownership research

- Audit Xous resource manager for BIO FIFO, pin, IRQ, DMA-window claim/release and failure semantics.
- Identify supported peripheral uDMA endpoint services and their buffer lifetime/alignment contracts.
- Review BIO BDMA memory whitelist API and existing Xous BDMA service tests; do not add Welcome DMA yet.
- Verify AES target feature unification and runtime Zkn ISA availability before adding a hardware/accelerated KAT.
- Review kernel syscall and boot ordering for possible safe SCE SHA KAT owner. No runtime SCE service yet.
- Review documented MPU6050 register semantics and I2C owner/lease before motion retry.
- Search for supported read-only chip/board/silicon revision metadata; if absent, preserve Unknown.

### P2 — physical and integrated qualification

- Rebuild a combined candidate using the existing clean build script; retain both dabao-console and Welcome.
- Run portable host tests and pinned target build before any flash.
- Verify candidate hashes, loader identity and app process markers. Do not flash a candidate that fails any packaging check.
- Run physical tests one resource at a time; capture raw console logs and human confirmation separately.
- Repeat tests after reboot to verify no stale result is carried forward.
- Keep all untested paths explicitly UNAVAILABLE/NOT_RUN/INCONCLUSIVE.

## 8. Known limitations

- This is a source audit and analysis of UAT evidence. It is not a fresh board measurement.
- No silicon stepping was inferred.
- No new driver, register programming, SCE service, DMA test, raw TRNG test, RRAM test, security test or physical pin test is implemented by this document.
- Official documentation for several blocks is distributed across the Baochip RTL repository, generated PAC/SVD and register reference. Each future implementation must cite exact register/field definitions and board routing in its own test record.
- A successful KAT validates one implementation and vector only; it does not establish cryptographic certification or side-channel properties.
- A passing BIO FIFO loopback validates only the tested internal route and core program, not external pin waveforms, BDMA or arbitrary FIFO assignment.
- A bounded SRAM allocation validates only the allocated virtual memory pages, not all physical SRAM.
- A normal TRNG manager response validates service availability, not raw entropy quality.

## 9. Change log

- 2026-12-07: initial source audit of Welcome diagnostic inventory, device adapter, shared BIO/motion drivers, pinned Xous TRNG/BIO/uDMA/SCE/AES APIs and current UAT evidence.
