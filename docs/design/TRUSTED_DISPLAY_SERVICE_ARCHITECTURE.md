# BaoBaB trusted display transport — service architecture decision

**Date:** 2026-12-05  
**Status:** architecture proposal; no Xous source or hardware changes.  
**Hardware source of truth:** `hardware/WIRING_PLAN.md`, first section, current blue V1.5 prototype. Historical HAT/SPIM2 tables are not applicable.

## 1. Decision summary

Do not implement SoftSPI by calling `IoxHal` once per GPIO edge. In the inspected Xous revision, `IoxHal::set_gpio_pin_value`, `get_gpio_pin_value`, and `IoSetup::setup_pin` each send synchronous IPC to the Bao1x HAL service. Per-bit calls would turn a 4000-byte frame into a very large number of IPC messages and produce poor, unpredictable timing.

The hardware boundary must be privileged and bulk-oriented:

- Applications, including Welcome, submit a validated frame or drawing request to a trusted display service.
- The display service owns controller state, framebuffer snapshots, refresh policy, sensitive-screen state and cleanup policy.
- A single authoritative pin-ownership mechanism prevents every other HAL client from changing or driving display pins while leased.
- A low-level transport executes a complete bounded transfer without one IPC round trip per edge.
- BIO acceleration is a separate backend, not a prerequisite for correctness.

**Important unresolved implementation gate:** the inspected Xous source does not establish a safe way for a separate process to access the in-process IOX CSR object, nor a safe worker/thread arrangement for long GPIO transfers. Do not assume a dedicated service can simply instantiate `Iox` or share its CSR pointer. Verify the Xous memory mapping and service execution model before choosing that implementation.

## 2. Authoritative physical pin map

Current assembly is the blue Chinese V1.5 24-pin FPC adapter, not the Raspberry Pi 40-pin HAT configuration.

| Signal | Dabao pad | Physical header | Ownership |
|---|---|---:|---|
| SCK | PC0 | 14 | Display |
| Bidirectional SDA/DIN | PC2 | 11 | Display |
| CS1 | PC3 | 10 | Display |
| DC | PB2 | 31 | Display |
| RESET | PB3 | 32 | Display |
| BUSY, active high | PB4 | 34 | Display |
| 3V3 | 3V3 | 36 | Power |
| GND | GND | 3 | Ground |
| CS2 | — | — | Unconnected |

Use 3.3 V only. PC2 and PC3 are exclusively reserved for the display. Disconnect any joystick/button wiring that shares those pads. Do not apply the historical joystick matrix unchanged.

Current audio pins are PC8/BIO24, PC10/BIO26 and PC11/BIO27. The documented I2S BIO claim [24,26,27] is distinct from candidate display BIO pins [16,18,19], but the runtime resource manager must still confirm availability. Do not assume BIO0/FIFO0 are free; the Xous BIO README notes a TRNG reservation on some platforms.

## 3. Xous source facts at inspected revision

Inspected Xous commit: `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`.

- `IoxHal` is an IPC client to `SERVER_NAME_BAO1X_HAL`.
- GPIO set/get operations are synchronous scalar IPC calls.
- Pin setup is a memory-message `ConfigureIox` request.
- The HAL service itself holds an in-process `bao1x_hal::iox::Iox` object and handles `SetGpioBank`, `GetGpioBank`, `ConfigureIox` and `ConfigureBio`.
- The HAL service currently performs generic IOX writes without an evident per-pin lease check in the inspected dispatch arms.
- Xous has a BIO service and a resource manager for cores, FIFOs and BIO pins.
- BIO resources do not automatically reserve the six IOX GPIO control/data pads from generic IOX operations.
- PC0/PC2/PC3 map consistently to BIO16/BIO18/BIO19 in the inspected PC mapping.
- PB mapping helpers are inconsistent in this revision. Keep PB2/PB3/PB4 on IOX/GPIO and do not route them through BIO until resolved against RTL and verified.
- SPIM2's MOSI is PC1 and is incompatible with the current physical PC2 bidirectional data wiring.

Relevant source:
- `libs/bao1x-api/src/iox.rs`
- `libs/bao1x-hal/src/iox.rs`
- `services/bao1x-hal-service/src/main.rs`
- `libs/bao1x-api/src/bio_resources.rs`
- `libs/bao1x-api/src/bio.rs`
- `libs/bio-lib/README.md`

## 4. Pin ownership must be enforced at the authority

A separate display service alone does not prevent another process from using `IoxHal` to reconfigure the same pads. Pin ownership must be enforced where all generic IOX operations converge: the HAL service (or a lower-level central IOX manager used by every caller).

Proposed lease model:

1. Display service requests an exclusive lease for exactly PC0, PC2, PC3, PB2, PB3 and PB4.
2. The authority validates that the requester is the registered trusted display service, not merely a caller-supplied string.
3. The authority returns an opaque lease capability/token bound to that service instance.
4. While the lease is active, generic `ConfigureIox`, `SetGpioBank`, `ConfigureBio` and any other mux/direction/output path that could affect leased pads must reject conflicting operations.
5. Display-only operations require the lease capability and are limited to the fixed display pin set. No caller-supplied arbitrary port/pin or BIO bitmask.
6. Lease release/failure restores a documented safe state: CS high, SCK low, PC2 input/high impedance, RESET high, DC in a defined idle state; do not blindly release while a transfer is active.
7. On display service crash, the authority revokes the lease and performs best-effort safe pin restoration. The display controller state and framebuffer snapshot become invalid; next owner must reinitialise/full refresh.
8. Denials are explicit errors and diagnostic events; do not silently allow a conflicting write.

The lease must be checked for bank writes by mask intersection, not just exact single-pin requests. A bank write to PB or PC that includes any leased bit is conflicting unless it is an authorised display operation. BIO mapping requests must be checked by their resulting physical pads, not only BIO bit number.

### Identity and crash handling are implementation gates

The inspected snippets do not yet establish the correct Xous API for authenticating the sender PID or receiving process-death notifications. Do not implement security using a client-provided name, a predictable token, or an unverified PID field. Inspect Xous message sender identity and process lifecycle APIs in the exact local checkout first.

## 5. Recommended service topology

Logical ownership:

```text
Welcome / other apps (untrusted clients)
             |
             | validated frame / display request
             v
Trusted BaoBaB Display Service
  - caller authorization
  - framebuffer + FrameTracker
  - controller state machine
  - refresh budget / 180 s normal policy
  - secure-screen state + mandatory cleanup
             |
             | narrow display transport API
             v
Central IOX ownership authority (HAL service)
  - exclusive fixed-pin lease
  - reject conflicting generic IOX operations
  - safe-state/revoke handling
  - bulk transport execution OR dispatch to a bounded worker
             |
             +---- IOX GPIO: PB2 DC, PB3 RESET, PB4 BUSY
             |
             +---- PC0 SCK, PC2 bidirectional data, PC3 CS1
                    GPIO baseline first; BIO candidate later
```

This is a logical diagram, not a decision that all code must live in one process. There are two implementation options to evaluate:

### Option A — HAL-owned bulk GPIO backend

Extend the HAL service with a narrow, fixed-purpose display transport endpoint. It already owns the in-process IOX object and can enforce the lease in the same place as generic IOX operations.

Advantages:
- No second process needs direct CSR mapping.
- Pin arbitration and raw IOX writes share one authority.
- No per-edge IPC; the client sends a whole byte buffer or transaction.

Risks:
- A long synchronous transfer could block the HAL service's main message loop and delay unrelated GPIO, clock and peripheral requests.
- Do not implement until a separate worker or nonblocking transfer design is established and its scheduling behavior is measured.
- The worker must not race generic IOX requests; lease and hardware access need one serialization mechanism.

### Option B — dedicated display transport worker with an IOX capability

A separate trusted worker performs bulk GPIO transfers while the HAL service remains responsive.

Advantages:
- Long waveform generation need not block the general HAL request loop.
- Display-specific timing and BUSY handling can be isolated.

Risks / gates:
- The inspected source does not prove that a separate Xous process may safely map/share the IOX CSR.
- Do not pass a raw CSR pointer across process boundaries or assume shared access is permitted.
- The HAL service must still enforce the pin lease for all other callers.
- Need a verified capability handoff, crash revocation and exclusive hardware serialization mechanism.

**Preferred direction:** keep the HAL service as the authoritative IOX/pin-lease manager. Choose Option A or B only after verifying Xous thread/process mapping and scheduling primitives. If neither can meet timing without blocking core HAL work, move the serial waveform to BIO and use the HAL service only for pin mux/lease and PB controls.

## 6. GPIO SoftSPI baseline contract

The portable `apps/welcome/src/softspi.rs` core defines the intended behavior. The eventual hardware adapter must implement it using bulk/direct operations, not per-edge `IoxHal` IPC.

- SPI mode 0, MSB first.
- Start SCK low.
- Set SDA while SCK low; wait half-period; raise SCK; wait half-period; lower SCK.
- DC low for command bytes, high for data bytes.
- CS low for one command/data transaction and high on every exit path.
- Initial half-period 5 us, matching known-good MicroPython 100 kHz. The 1 us/500 kHz setting is a candidate only; remeasure on Xous.
- Reset waveform: RESET high 20 ms, low 2 ms, high 20 ms, then bounded BUSY-idle wait.
- BUSY is active high. Physical refresh completion requires observing assertion then release, each with a finite deadline. Internal init may use bounded idle waits. Include the reference 10 ms settle delay.
- BUSY waits must yield/sleep or use an IRQ, not spin for seconds on the application thread.
- On any transport failure, deassert CS, stop clocks, leave PC2 input/high impedance where safe, latch controller fault and invalidate the frame snapshot.

### PC2 bidirectional readback extension

Readback is required for the later controller-RAM verification tests, but is not yet in the current SoftSpiIo trait.

- Keep CS low across command and read phase as required by the panel protocol.
- Transmit command with DC low.
- Release PC2 to input before read clocks.
- Set DC high for data.
- Clock data and sample while SCK is high, before the falling edge.
- Discard the documented dummy byte.
- Deassert CS before restoring PC2 output.
- On any error, guarantee CS high and leave PC2 in a safe input state until the service re-establishes ownership/direction.

Do not expose raw readback bytes to applications; compare in the trusted display service.

## 7. BIO acceleration phase

Only after GPIO SoftSPI protocol correctness is reproduced on Xous:

1. Request one available BIO core and the minimum required FIFOs through `BioResources`.
2. Request static BIO pins 16, 18 and 19 (PC0, PC2, PC3); never hard-code Core0/FIFO0.
3. Check the resource grant before configuring pins.
4. Keep PB2/PB3/PB4 on IOX initially.
5. Implement a bounded BIO program for mode-0 writes and PC2 turnaround/readback.
6. Verify waveforms and RAM readback physically before switching the production transport.
7. Release all BIO resources on every exit path; test process crash/revocation.
8. Compare CPU use, transfer speed, latency and reliability against the GPIO baseline.

The audio BIO allocation [24,26,27] is physically distinct from the display candidate pins [16,18,19]. Still rely on the resource manager, not this static observation, for actual allocation.

## 8. Implementation sequence and acceptance gates

1. Inspect exact local Xous checkout again, including uncommitted changes. The owner previously reported detached HEAD at the audited commit with valuable untracked e-paper/audio/button/haptic work. Do not reset, clean, switch branches or overwrite.
2. Verify message sender identity, server registration/allowlisting and process-death notification APIs.
3. Decide where bulk GPIO executes without blocking the general HAL server.
4. Specify and unit-test the pin lease state machine, including bank-mask overlap, BIO mapping overlap, unauthorized caller, double claim, release, crash and safe-state behavior.
5. Implement the HAL-side lease/transport API on a separate Xous branch only after owner approval and backup verification.
6. Reproduce the known-good MicroPython PC2 SoftSPI baseline at 100 kHz. Test reset, F7 full, FC regional + second 0x24, strict BUSY, PC2 readback and both RAM planes.
7. Verify error paths and pin cleanup on real hardware.
8. Benchmark 500 kHz only after 100 kHz passes. Keep the 180-second normal refresh policy and documented waveform limits.
9. Prototype BIO acceleration separately; do not change wiring.
10. Integrate the trusted display service with Welcome only after the hardware transport is qualified.

No firmware flashing until the user's backup at `~/Documents/Code/firmware-backups/xous-epaper-v5` has been independently verified (files and SHA256SUMS) and the owner explicitly approves a hardware test.

## 9. Tests required before hardware

- Lease: exact six pins, bank mask intersection, wrong service identity, wrong/expired token, duplicate acquire, release while busy, crash revocation.
- IOX: no generic configure/write/BIO mux can alter leased pins; unrelated audio pins continue working.
- Transfer: mode-0, MSB-first, command/data DC, CS framing, reset waveform, no per-edge IPC.
- Timing: bounded BUSY assertion/release and scheduler responsiveness during a 4000-byte transfer.
- PC2: output-to-input turnaround before clocks; sample on high phase before falling edge; restore output only after CS high.
- Controller: F7 full, FC regional with post-write, D7 explicit-only, 0x83 power-off, sleep/reinitialise.
- Faults: GPIO/worker error at every stage, BUSY never asserts, BUSY never releases, process crash, cleanup and snapshot invalidation.
- Regression: audio BIO remains available and no display pin is touched by other drivers.

## 10. Non-goals for this phase

- No new pin wiring.
- No PC1/SPIM2 transport.
- No direct IOX CSR access from Welcome or any untrusted app.
- No general-purpose raw GPIO IPC API for applications.
- No production BIO program until the GPIO baseline and ownership contract pass.
- No secure-clean implementation until trusted ownership, PC2 readback and fail-closed lifecycle are proven.
- No firmware flashing or changes to the user's Xous checkout as part of this architecture document.



## 11. Worker lifecycle and application sessions

The display worker is a long-lived trusted system component, not an application-owned worker.

- Start/register the display worker when the trusted HAL/display service starts during Xous boot.
- Keep the worker and its exclusive physical pin lease alive across application launches and exits.
- Applications connect to the already-running display API and submit validated display requests. They never create BIO workers, claim physical pins, configure IOX, or stop the worker.
- Application open/close creates and releases only a logical client/display session (foreground ownership, request attribution, per-client state). It does not acquire/release the physical IOX pin lease.
- When no application is using the panel, the trusted service may put the controller into its qualified low-power/sleep state. The worker and pin ownership remain resident; the next request triggers reinitialisation and a full refresh.
- A client crash must not terminate the worker or release physical pins. Outstanding requests must be cancelled or completed safely; the client's logical session must be reclaimed using a verified Xous process-lifecycle mechanism. Do not assume a disconnect alone proves process death.
- The service releases the physical lease only during controlled system shutdown, service restart, or an explicit fault-recovery path after forcing safe pin states and invalidating controller/framebuffer state.
- If BIO acceleration is eventually selected, the trusted service claims its BIO core/FIFOs/pins at worker startup and retains those resources for the worker lifetime; it does not allocate them per application launch.

For the MVP, keep one display worker and one controller state machine. A future multi-app UI/window manager may arbitrate which client is allowed to present, but that logical arbitration is separate from hardware worker lifetime.
