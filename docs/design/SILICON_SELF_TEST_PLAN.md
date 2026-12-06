# BaoBaB silicon self-test plan

**Status:** proposed test matrix; no new silicon tests are implemented or claimed to have passed. This plan is for the Dabao / Baochip-1x development board and must be qualified against its exact stepping, Xous revision, driver availability and board configuration.

## Purpose and boundaries

BaoBaB Welcome should report both physical-peripheral health and on-chip silicon capability. Tests must be bounded, repeatable, non-destructive and explicit about what they actually establish. A software test passing is not proof of silicon authenticity, cryptographic assurance or production security.

Use existing Xous services, HAL drivers and component tests wherever possible. Do not write peripheral registers directly from the application when a shared service/resource manager owns them. Keep each test isolated and release resources on every exit path.

## Terminology

- The chip documentation describes **four BIO cores** and **four BIO FIFO queues (FIFO0–FIFO3)**. These are not "four BIOS channels".
- **SRAM** is volatile working memory; **RRAM** is nonvolatile storage. Do not treat them as interchangeable or run destructive memory patterns over live system memory.
- **uDMA** (peripheral DMA) and **BIO BDMA** are distinct mechanisms. SCE DMA, if exposed by the relevant driver, is another separate path.
- The exact CPU implementation, clock configuration, crypto algorithms and usable APIs must be confirmed against the selected silicon revision and Xous source before writing test code.

## Test result vocabulary

Every test reports one of:
- PASS: the stated bounded check completed and met its explicit acceptance condition.
- FAIL: the check ran and an acceptance condition was not met.
- SKIP: prerequisites are not present or the test is intentionally not run.
- UNAVAILABLE: hardware or driver API is not exposed in this build.
- INCONCLUSIVE: output cannot establish the property being tested.
- NOT_RUN: no attempt has been made.

Never turn a missing driver, human confirmation, timeout, or unverified assumption into PASS. Include test ID/version, firmware/build identity, silicon stepping if safely available, start/end time, duration, outcome, error code, and whether evidence is software-reported, hardware-measured or human-confirmed.

## A. CPU and execution environment

1. Run bounded integer arithmetic, multiplication, shifts, comparisons and branch test vectors.
2. Exercise aligned and unaligned accesses only where the architecture and API define safe behavior; do not deliberately trigger fatal exceptions in normal Welcome.
3. Exercise a bounded timer/scheduler/IPC round trip through supported Xous APIs.
4. Verify test process exits cleanly and releases resources.
5. Optional benchmark is informational only; never use a fixed speed threshold without a controlled clock/configuration baseline.

A passing arithmetic test establishes only that the tested instructions and code paths produced expected results.

## B. SRAM

1. Request a bounded scratch allocation through the supported allocator/service.
2. Test address-aligned walking-bit, inverse-pattern and pseudorandom data patterns within that allocation.
3. Read back and compare, including boundaries inside the allocation.
4. Release allocation and verify clean resource handling.
5. Keep the test small enough not to starve Xous or other processes.

Never scan or overwrite arbitrary physical addresses, kernel memory, another process's memory, DMA-owned buffers, stacks or memory-mapped peripherals. A user-space scratch test is not a full-chip SRAM qualification.

## C. RRAM and firmware image integrity

Start read-only:
- Read only regions explicitly exposed by a supported API.
- Report image/build hashes calculated over accessible firmware artifacts where meaningful.
- Distinguish a host-computed build hash from an on-device measurement.
- Report unavailable or protected regions honestly.

No erase, write, program, security-bit modification, IFR manipulation, fuse operation or wear test. Do not claim full RRAM coverage from a partial image/hash measurement. Preserve the original pre-development Boot1 audit as historical evidence; do not assume a fresh audit is available or safe after development flashing.

## D. Hardware random-number generator (TRNG)

1. Identify the actual Xous/HAL API and whether it returns raw source samples, conditioned output, or a higher-level CSPRNG stream.
2. Confirm availability, documented health/status flags and bounded error behavior.
3. Request a bounded amount of output and verify length/response handling.
4. If a documented health-test/status API exists, report its result without changing persistent configuration.
5. Keep any statistical smoke tests labelled as anomaly detection only.

Do not claim entropy quality from a few samples, a frequency test, a histogram or a passing statistical suite. Do not expose internal seeds, entropy state or key material. Do not inject faults, disable health checks or alter persistent TRNG configuration. Any formal entropy-source qualification is a separate specialist exercise.

## E. Cryptographic engines / SCE

First inventory the exact Xous services, HAL APIs and algorithms supported by this firmware and stepping. Do not assume that a register block implies a usable driver.

For each exposed operation, use published known-answer test vectors and public test keys only:
- Hash function(s): known message to expected digest.
- HMAC: public test key/message to expected tag.
- AES: documented supported mode and published encryption/decryption vectors.
- PKE/ECC: only algorithms and curves actually supported by the implementation; use published public test vectors.
- ALU/modular arithmetic: bounded documented test vectors where exposed.

For every test, verify expected output, error handling, timeout behavior and resource cleanup. If the API exposes DMA, test that as a separate transfer path with valid bounded buffers. Compare hardware and trusted software reference outputs where practical.

Never read/export production key slots, dump intermediate key state, use real wallet secrets, alter key provisioning, exercise destructive key erasure, or infer that a key is protected merely because a hardware operation succeeds. A known-answer test verifies the tested operation/path, not side-channel resistance, key isolation or full cryptographic certification.

## F. BIO coprocessors and FIFOs

The Baochip documentation describes four BIO cores and four FIFO queues. Test these as separate resources.

For each BIO core, if the current resource manager exposes it:
1. Claim one core and only the pins/FIFOs required for a safe isolated test.
2. Run a tiny bounded program that performs a known operation without driving external pins.
3. Verify a host/BIO handshake using a documented FIFO path.
4. Exercise timeout, stop and resource-release behavior.
5. Release all resources before testing another core.

For FIFO0–FIFO3, test supported host-to-BIO and BIO-to-host transfers, bounded queue-full/empty handling and completion. Do not assume every FIFO is independently assignable to every core without checking RTL/driver semantics. Test synchronisation/events only through documented interfaces.

Only after internal tests pass should a separate BIO pin test be considered, and only on verified unconnected/safe pads. A FIFO transfer is not proof of an external waveform. The existing audio experiment is a useful example: transfer completion and audible output are separate results.

## G. DMA

Treat these as distinct test targets:
- Peripheral uDMA endpoints actually exposed by Xous drivers.
- BIO BDMA, with its explicit memory whitelist and documented permissions.
- SCE DMA only if a supported service/driver exists.

Use bounded buffers allocated and owned for the duration of the transfer. Verify content, completion/error signaling, timeout, alignment rules and resource cleanup. Do not grant broad BIO BDMA memory access or test arbitrary addresses. Do not run simultaneous DMA tests until shared channels, arbitration and buffer ownership are understood.

## H. Security and system status (read-only)

Where a safe supported API exists, report:
- Boot/firmware identity and version.
- Firmware signing/build metadata and whether provenance was independently verified.
- Key-store service availability without revealing key contents.
- Process isolation smoke-test outcome using harmless test processes.
- Security-monitor/tamper status only if read-only and documented.
- Safely readable monotonic counter/status values only where their semantics are established.

Do not write one-way counters, change security policy, trigger tamper alarms, manipulate mesh/sensor/voltage monitors, access IFR destructively, or invoke Boot1 commands such as self-destruct/lockdown. Presence of a security peripheral or status bit is not proof that a protection policy is enabled or effective.

## I. Physical peripherals (separate report section)

Continue the existing e-paper qualification handoff before graphics work. Then qualify buttons/joystick, haptic, motion sensor(s), audio, USB, I2C, SPI, UART and RTC where physically fitted. Record board wiring and pin sharing. Human-confirmed vibration, display visibility and audible output must remain distinct from electrical/software test results.

## J. Execution order and dependencies

1. Confirm chip stepping, Xous revision, board wiring and current service/driver inventory.
2. CPU and scheduler smoke tests.
3. Bounded SRAM scratch test; read-only RRAM/image evidence.
4. TRNG API/status smoke test.
5. Individual SCE known-answer tests, one engine at a time.
6. BIO cores and FIFO tests, one resource allocation at a time.
7. DMA paths individually, only after buffer and whitelist semantics are reviewed.
8. Read-only security/system status.
9. Physical peripherals after the separate e-paper qualification gate.
10. Integrated report and regression suite.

Do not run tests concurrently where they share clocks, SRAM, DMA, BIO resources, pins, interrupts or service locks.

## K. Proposed repository organisation

    component-tests/
      silicon/
        README.md
        cpu/
        sram/
        rram-readonly/
        trng/
        crypto-kat/
        bio/
        dma/
        security-readonly/
      epaper/                 # existing display qualification
      bio-audio/              # existing audio component tests
    apps/
      welcome/                # orchestration and presentation only

Keep hardware-specific test drivers and low-level experiments in component-tests/silicon/. The Welcome app should call narrow, reviewed device-side APIs and aggregate structured outcomes; it should not become a privileged raw-register test harness.

## Sources and evidence

- Baochip peripheral field notes: https://github.com/angyts/getting-started-baochip/tree/main/peripherals
- Baochip register reference: https://ci.betrusted.io/bao1x/
- Baochip RTL and documentation: https://github.com/baochip/baochip-1x
- Xous core and Baochip drivers: https://github.com/betrusted-io/xous-core
- Existing BaoBAB e-paper and BIO audio test records: https://github.com/angyts/BaoBAB/tree/main/component-tests

This is a test plan, not a claim that all listed blocks are currently supported by Xous or have passed on the user's board. Driver availability and exact APIs remain to be verified before implementation.

## Memory isolation acceptance

Use two disposable unprivileged processes and a supervisor. Test only synthetic canaries in dedicated test pages. Verify private mappings remain isolated, authorized lending works and access after return is denied. A fault is evidence only if the supervisor observes the expected fault and the owner confirms its canary is unchanged. Never probe live kernel, wallet or arbitrary physical memory. Protected mapping denial tests require a documented reserved test region and verified kernel permission semantics. Record unsupported cases as UNAVAILABLE. Do not run fault probes in Welcome itself.

### Pinned kernel mapping audit

At Xous revision `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`, `kernel/src/syscall.rs` MapMemory rejects non-kernel virtual addresses at or above USER_AREA_END and delegates physical ownership to `kernel/src/mem.rs` map_range/claim_page. Successful explicit main-memory physical mappings are zeroed by the syscall. Therefore a negative ownership test must use only a disposable synthetic page, never a live application page. An unexpected successful mapping is a failure even without reading it. Do not infer that all unclaimed peripheral mappings are forbidden. Source review is not runtime evidence.

### Minimal MMU same-virtual-address test

Use the existing separate Dabao Console and Welcome processes. Select a documented unused page-aligned user virtual address after reviewing both process layouts. Request anonymous private read/write pages at that identical virtual address, verify the returned address exactly matches, write distinct synthetic canaries, and keep both mappings alive simultaneously. Exchange only scalar control messages; verify both canaries after each process writes. Unmap only the pages allocated by the test. If either mapping is refused, report INCONCLUSIVE rather than PASS. This demonstrates independent virtual address spaces, not comprehensive physical memory or peripheral isolation. No explicit physical address requests are needed.
