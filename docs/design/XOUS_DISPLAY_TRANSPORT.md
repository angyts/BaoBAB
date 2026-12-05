# BaoBaB e-paper Xous transport design

**Status:** source inspection and proposed design only. No Xous source changes, hardware driver, BIO program or physical test has been made by this document.

## Source revision inspected

Xous Core commit: `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9` (the revision recorded in the 2026-12-04 e-paper handoff). Re-check the user's local checkout before implementation; the handoff says it is detached and contains valuable uncommitted GPIO/audio/button/e-paper work. Never reset, clean, switch branches or overwrite that checkout.

Relevant source files at that revision:
- `libs/bao1x-hal/src/bio.rs`
- `libs/bao1x-hal/src/bio_hw.rs`
- `libs/bao1x-hal/src/iox.rs`
- `libs/bao1x-hal/src/udma/spim.rs`
- `libs/bao1x-api/src/bio.rs`
- `libs/bao1x-api/src/bio_resources.rs`
- `libs/bio-lib/README.md`
- `libs/bio-lib/src/ws2812.rs`
- `services/bao1x-hal-service/src/servers/bio.rs`
- `services/bao1x-hal-service/src/main.rs`

## Findings from Xous source

### 1. There is already a BIO service and resource manager

`bao1x_hal::bio::Bio` connects to `BIO_SERVER_NAME` (`_BIO server_`). The service is started by the Bao1x HAL service. The client API supports core initialization/deinitialization, run-state control, clock configuration, I/O configuration, FIFO handles, and resource claims/releases.

The `BioResources` API and `ResourceSpec` let an application request:
- one or more BIO cores (any core or a specific core),
- specific FIFO queues,
- static BIO pins (numbered 0–31),
- a best-effort count of dynamic pins.

The BIO library README explicitly requires resource-aware applications to implement `Resources`, claim resources before configuring hardware, and release resources in `Drop`. The README notes that resources are first-come, first-served.

**Compatibility caveat:** the README says the baosec platform reserves FIFO0 and Core0 for TRNG output. A portable display driver should not assume Core0/FIFO0 are available. Ask the resource manager for an available core and explicitly claim only the FIFOs and pins needed. Never bypass the manager.

### 2. FIFO access is provided by scoped handles

`BioApi::get_core_handle(fifo)` returns an optional `CoreHandle`. The handle maps the selected FIFO's register page into the caller's process and releases the mapping/handle on Drop. Xous source examples keep the handle alive for as long as the CSR wrapper is used.

The existing WS2812 driver is a useful lifecycle example: it claims a core/FIFOs/pin, initializes the core, configures I/O, obtains FIFO handles, and deinitializes/releases resources on Drop. It is an example of the API pattern, not a ready-made e-paper transport.

A candidate display transport may need one BIO core and a host-to-BIO data FIFO plus a completion/status FIFO. FIFO1/FIFO2 are plausible candidates because existing examples use them, but the exact assignment must be claimed dynamically and validated; do not assume those queues are free or uniquely coupled to a core.

### 3. BIO can support the PC-side serial data path

The current board wiring from the e-paper qualification is:
- PC0: SCK
- PC2: bidirectional SDA/DIN
- PC3: CS1
- PB2: DC
- PB3: RESET
- PB4: BUSY (active high)
- 3.3 V

The Xous HAL's BIO mapping helper and BIO pin conversion source map PC pins directly:
- PC0 = BIO16
- PC2 = BIO18
- PC3 = BIO19

These are consistent with the BIO bit mapping in the Baochip field notes. The current e-paper uses PC2 as bidirectional data, so a BIO program could in principle switch that pin between output and input using the documented BIO direction registers, while generating SCK and CS timing. BIO supports GPIO reads, masked writes, direction control and a programmable quantum.

This is a **candidate**, not yet a proven transport. The exact BIO instruction program, SPI mode-0 edge timing, PC2 turnaround, CS/DC relationship, controller read dummy byte, and BUSY completion must be validated on the real board. The existing MicroPython SoftSPI test remains the reference baseline.

### 4. Important PB mapping discrepancy: do not map the control pins to BIO yet

The inspected Xous source has inconsistent PB mapping helpers:
- `bio_bit_to_port_and_pin` maps BIO0–BIO15 directly to PB0–PB15.
- `port_and_pin_to_bio_bit` and `Iox::set_bio_bit_from_port_and_pin` calculate PB BIO bit as `15 - pin`.
- `Iox::set_ports_from_bio_bitmask` uses a direct PB0–PB15 mapping.

This is a source-level discrepancy, and the Xous source itself comments that parts of the BIO I/O mapping are lightly tested. Do not infer BIO bit assignments for PB2/PB3/PB4 until the discrepancy is resolved against RTL and board-level readback. In particular, do not move DC, RESET or BUSY to BIO based only on one helper.

**Safer initial split:** use BIO only for the PC0/PC2/PC3 signals whose mapping is consistent, and use the existing Xous IOX/HAL service path for PB2 (DC), PB3 (RESET) and PB4 (BUSY). This still needs resource ownership and pin configuration checks in the exact local checkout. If this split proves too complex, start with a GPIO-driven transport behind the same Rust trait and benchmark BIO later.

### 5. Hardware SPI2 is not compatible with current wiring

The existing qualification explicitly records hardware SPI2 MOSI on PC1 and MISO on PC2. The actual blue V1.5 board was successfully tested with SoftSPI using PC2 as the bidirectional data line and PC0 as clock. Therefore do not instantiate the existing SPIM2 driver using the historical HAT V4 PC1 MOSI pin table.

The HAL SPIM driver is a uDMA-backed peripheral and uses configured channel/CS, clock polarity/phase, transfer buffers and IFRAM. It is not a software-SPI abstraction and does not automatically solve the PC2 bidirectional turnaround. A different pin mux/board revision would be required to use that route safely.

### 6. BUSY must not block the Xous scheduler

The panel BUSY signal is active high. The physical refresh wait must observe a bounded BUSY assertion and then a bounded release. A read that sees BUSY low before and after a short operation is not proof that a refresh occurred.

The HAL service has IOX pin configuration and interrupt-registration facilities. Investigate a BUSY edge interrupt or a service-managed bounded wait that yields to Xous rather than a tight application spin loop. The transport trait's `wait_busy_cycle` should be implemented asynchronously or with a scheduler-friendly wait and a deadline. Keep internal initialization idle checks distinct from physical refresh completion checks.

## Proposed initial transport architecture

```text
Welcome / future applications
        |
        | validated frame + refresh request
        v
Trusted BaoBaB display service
        |
        +-- Framebuffer + FrameTracker
        |
        +-- Controller state machine
        |
        +-- Xous transport adapter
               |
               +-- BIO resource manager
               |      +-- one available BIO core
               |      +-- explicitly claimed FIFOs
               |      +-- BIO16 / PC0 (SCK)
               |      +-- BIO18 / PC2 (bidirectional SDA)
               |      +-- BIO19 / PC3 (CS)
               |
               +-- IOX/HAL service
                      +-- PB2 (DC)
                      +-- PB3 (RESET)
                      +-- PB4 (BUSY)
```

The trusted display service, not the Welcome app and never the Mac client, owns the transport and controller. No untrusted application gets raw GPIO, BIO, SPI, readback or waveform access.

### Recommended implementation stages

1. **Local source audit:** inspect the user's exact local Xous revision, `git status`, and modified HAL/service files. Preserve all uncommitted work. Confirm whether the BIO and IOX APIs match the inspected upstream commit.
2. **Pin-ownership audit:** inspect current board pin claims, audio/button/joystick use and HAL service routing. Confirm no simultaneous use of PC0/PC2/PC3 or PB2/PB3/PB4. The old joystick matrix proposal must not be applied unchanged because PC2/PC3 are used by the display.
3. **Transport trait tests:** keep the current mock controller. Add an adapter-independent command trace and explicit transfer contract for command/data DC changes, CS boundaries, BUSY and PC2 input/output turnaround.
4. **GPIO baseline adapter:** if permitted by the existing service/resource model, first reproduce the known-good MicroPython protocol using Xous-managed GPIO operations. Do not map raw IOX registers from the Welcome process.
5. **BIO prototype:** after the baseline is safe, claim resources via `BioResources`, implement a tiny bounded transfer, verify PC0/PC2/PC3 electrically, then run a display RAM read/write and visual pattern test. Keep PB control pins on the IOX path until their BIO mapping discrepancy is resolved.
6. **Physical regression:** verify full F7, D7 only with explicitly reviewed temperature override, FC regional + post-activation 0x24 rewrite, PC2 bidirectional RAM readback, BUSY timeout and sleep/wake. Compare against the archived MicroPython results.
7. **Production integration:** only after physical regression, expose a narrow capability-checked API from a trusted display service. Fail closed on any transport error and invalidate the frame tracker.

## Open questions before writing hardware code

- Does the user's local Xous checkout still match commit `bcfdca4`, or are there later local HAL/BIO changes?
- Which process/service currently owns the e-paper and related GPIO pins in the local tree?
- Can the current BIO resource manager grant one core, two FIFOs and static pins 16, 18 and 19 without conflicting with existing BIO audio work?
- Which IOX service API should own PB2/PB3/PB4, and is BUSY IRQ registration already used by another local driver?
- Does the actual V1.5 adapter expose PC2 as true bidirectional SDA at the logic level in both host-to-panel and panel-to-host directions under the proposed BIO mux?

Until these are answered, do not add a Xous transport implementation or flash firmware.

## Source links

All links are pinned to the inspected Xous revision:
- [BIO API](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/bio.rs)
- [BIO resource API](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/bio_resources.rs)
- [BIO HAL client](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/bio.rs)
- [BIO hardware implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/bio_hw.rs)
- [IOX HAL](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/iox.rs)
- [BIO library guidance](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bio-lib/README.md)
- [BIO service](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/servers/bio.rs)
- [SPIM HAL](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/udma/spim.rs)



## Authoritative wiring-plan reconciliation — 2026-12-05
This document's transport discussion must be read together with the current source of truth: hardware/WIRING_PLAN.md, especially its first section, **Current physical prototype — confirmed 2026-12-04**. That section supersedes the historical Waveshare HAT pin table. The current physical assembly is the blue Chinese V1.5 24-pin FPC adapter, not the Raspberry Pi 40-pin HAT wiring.

Current display wiring is fixed: PC0/SCK (Dabao physical 14), PC2/bidirectional SDA/DIN (physical 11), PC3/CS1 (physical 10), PB2/DC (31), PB3/RESET (32), PB4/BUSY (34), 3V3 (36), GND (3); CS2 is unconnected. Use 3.3 V only. PC2 and PC3 are exclusively reserved for the display; isolate any joystick/button connections on those pads. Do not use the historical joystick matrix unchanged. PC1 is unused MISO in the MicroPython SoftSPI baseline; the existing console Xous PC1 MOSI/SPIM2 code is incompatible and is not a porting baseline.

The current audio wiring uses PC8/BIO24 (DIN), PC10/BIO26 (LRC) and PC11/BIO27 (BCLK). The local I2S pin-audit resource claim [24,26,27] therefore does not overlap the display's candidate BIO bits [16,18,19]. This is based on the current wiring plan and inspected BIO pin mapping; still verify runtime resource claims and pin mux in the exact local checkout before allocating. PB2/PB3/PB4 remain IOX-controlled initially; do not infer their BIO mapping because the inspected Xous helpers disagree.

For display protocol behavior, follow the later DISPLAY_HANDOFF.md and EPAPER_HANDOFF.md: the earlier qualification's failed FF regional experiments are superseded by the later bounded FC regional sequence with the post-activation 0x24 rewrite. The physical Xous transport remains unverified. Keep the known-good MicroPython SoftSPI mode-0, MSB-first, 100 kHz baseline as reference; 500 kHz was also visually qualified. PC2 must be released to input before read clocks; sample while SCK high before falling edge; restore output only after CS is high.

The recommended port sequence is now explicit: (1) preserve local Xous work; (2) use Xous-managed IOX/GPIO to reproduce the proven PC2 SoftSPI baseline first, not SPIM2 PC1; (3) qualify command/data/CS, BUSY and bidirectional RAM readback; (4) benchmark BIO acceleration using resource-manager claims for a core, required FIFOs and pins 16/18/19, without changing physical wiring; (5) keep PB control pins on IOX until mapping is resolved. Do not write a BIO program or configure pins until conflicts are checked and the user has reviewed the proposed allocation.



## GPIO SoftSPI API finding and ownership requirement — 2026-12-05

At the inspected Xous revision, `IoxHal` is an IPC client. Each `set_gpio_pin_value` call sends a blocking `SetGpioBank` message; each `get_gpio_pin_value` call sends a blocking `GetGpioBank` message; pin setup sends `ConfigureIox`. Therefore, do **not** implement 8-bit SoftSPI by calling `IoxHal` once or twice per edge. A 4000-byte frame would create tens of thousands of synchronous IPC calls and unpredictable timing.

The in-process `bao1x_hal::iox::Iox` object performs direct IOX CSR operations, including masked bank writes and bank reads. A viable GPIO baseline needs a trusted service-side bulk transfer path that uses the in-process IOX object (or an equivalently bounded hardware mechanism), not per-edge IoxHal IPC. Options to evaluate:
1. A dedicated display service started by the HAL service and given a controlled IOX handle, with explicit pin ownership.
2. A bounded bulk SoftSPI request handled inside a service that already owns IOX, accepting that a long transfer blocks that service; measure impact before choosing this for production.
3. BIO acceleration after the GPIO protocol is proven.

There is currently no general GPIO pin-ownership manager in the inspected API equivalent to the BIO resource manager. Before reserving PC0/PC2/PC3 and PB2/PB3/PB4, add or identify a single authoritative ownership mechanism. All other ConfigureIox, SetGpioBank and alternate-function requests touching those pins must be rejected while the display owns them. Do not assume that putting the display code in its own process automatically prevents another HAL client from reconfiguring the same pads.

## Portable SoftSPI core in BaoBAB

`apps/welcome/src/softspi.rs` provides a no_std `SoftSpiTransport` implementing the existing controller `Transport` trait over a small `SoftSpiIo` interface. It encodes mode 0, MSB-first transfers, command/data DC selection, CS framing, reset pulse, bounded BUSY-level waits, and CS release on transfer errors. Default half-period is 5 us (100 kHz known-good baseline); 1 us (nominal 500 kHz) is only a candidate and must be measured on Xous. The hardware adapter must implement BUSY waits using an IRQ or scheduler-friendly blocking mechanism, not a multi-second spin loop.

Reset timing now follows the committed MicroPython reference: RESET high 20 ms, low 2 ms, high 20 ms, then bounded idle wait. Both idle completion and physical BUSY release include the 10 ms settling delay used by the reference driver. A physical activation requires BUSY assertion followed by release; missing assertion is reported as ActivationNotObserved. This portable module does not configure pins, access IOX, perform PC2 readback, or constitute a Xous hardware driver.

The MicroPython reference uses CS-low for each command/data transaction and releases CS after the transfer. PC2 bidirectional readback remains a separate required extension: set PC2 input before read clocks, sample on SCK high before falling edge, deselect CS before restoring output. Do not enable readback until the Xous pin-ownership/direction path is implemented.


## 11. Exact MicroPython display format and diagnostic console
The authoritative MicroPython driver uses native 122×250 `framebuf.MONO_HLSB`, 128-pixel stride (16 bytes), 4,000 bytes, with pixel x=0 in bit0 (LSB). This is separate from SoftSPI's MSB-first wire transmission. The first Rust framebuffer incorrectly used MSB-first pixel packing; fixed in `display.rs` and tests. The landscape transform `(x,y)->(y,249-x)` matches the MicroPython `lrect()` transform.

The Rust implementation now encodes the 180-second minimum between successful normal F7 full refreshes, the FC regional sequence with idle waits and mandatory post-activation 0x24 rewrite, a forced F7 after five consecutive FC/fast updates, and explicit 0x83 power-off / 0x10/01 deep sleep. It includes visual white, black and graphics smoke tests. Advanced MicroPython RAM readback and secure-clean are not implemented; do not claim those guarantees.

A source-controlled console overlay adds explicit `app`, `epaper`, `buttons` and `haptic` commands and console startup logging. `app start welcome` activates the already resident Welcome process via IPC; it does not dynamically spawn arbitrary binaries. The upstream HTTP app-loader is not used for security apps.