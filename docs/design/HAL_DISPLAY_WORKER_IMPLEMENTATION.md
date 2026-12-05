# HAL display worker and IOX ownership implementation proposal

**Date:** 2026-12-05  
**Inspected Xous revision:** `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`  
**Status:** source-backed proposal; no Xous source edits or hardware changes made.

## Decision under evaluation

Use a dedicated display worker thread **inside the existing trusted Bao1x HAL process**, with the HAL message dispatcher remaining the authority for pin ownership and generic IOX access. This avoids creating a second process that would need an unsupported direct IOX mapping, and avoids bit-level IPC through `IoxHal`.

This is a proposed implementation route, not yet validated on the user's locally modified checkout. Verify all APIs and local modifications before coding.

## Source facts

1. `services/bao1x-hal-service/src/main.rs` creates a HAL service process, maps `HW_IOX_BASE` into that process, constructs `bao1x_hal::iox::Iox`, and runs its main request dispatcher in a `std::thread::spawn` closure.
2. The HAL dispatcher receives `MessageEnvelope` values. The envelope exposes `sender`; the sender type has a `pid()` method returning `Option<PID>`. Thus the HAL can distinguish requests originating outside its own process from its own internal worker thread. Threads in one Xous process share the process PID; do not pretend this authenticates one thread from another.
3. `xous::create_thread_0` exists for RISC-V, and the HAL already uses standard threads. The HAL service's own Cargo configuration and local changes must still be checked before relying on any particular thread primitive.
4. `bao1x_hal::iox::Iox` wraps `SharedCsr`, which contains a raw pointer. It is not an ordinary safely shareable `Send + Sync` device object. Do not pass an `Iox` instance or raw pointer across processes. If a worker thread is used, pass only the mapped address as an integer within the same process and construct its local IOX wrapper there; the safety of this same-process mapping arrangement must be explicitly reviewed. Better, introduce a narrow HAL-owned operation interface that keeps unsafe pointer handling in one module.
5. `SharedCsr` performs volatile register reads/writes. Its comments explicitly acknowledge global shared state and that the borrow checker does not enforce pin sharing. A mutex/arbiter is therefore required around IOX operations.
6. Generic HAL operations currently include `ConfigureIox`, `SetGpioBank`, `GetGpioBank`, and `ConfigureBio`. Pin leasing must cover all routes that can change mux, direction, output or read state of the leased pads.

## Proposed topology

```text
Untrusted applications
      |
      | validated frame / display API
      v
Trusted display worker thread (inside HAL process)
      |  - controller + framebuffer state
      |  - fixed pin map only
      |  - bulk SoftSPI transfer
      |  - PC2 direction turnaround/readback
      |  - BUSY wait / timeout
      v
HAL-owned IOX arbiter and pin lease
      |  - shared IOX serialization
      |  - reject conflicting external IOX requests
      |  - safe state on release/fault
      v
IOX registers and blue V1.5 display
```

This does not mean applications call the HAL worker's raw GPIO API. The display worker exposes only a high-level display service: submit frame, refresh, sleep, secure-clean (later, only after separately qualified).

## Process identity and privilege

- Capture the HAL process PID from `xous::process::id()` at startup.
- In the HAL dispatcher, inspect `msg.sender.pid()` for each message.
- External callers must not be allowed to claim the internal display lease or issue fixed-pin writes. Only internal HAL-process code may request the reserved-pin lease.
- A client-supplied name, PID field, token, or BIO claimer string is not identity proof.
- Since all threads in the HAL process share the same PID, PID checks distinguish external processes from internal HAL code but do not distinguish HAL threads. Keep the internal worker interface private to the HAL process; do not publish its server name as a general raw GPIO endpoint.
- The display API itself must validate client requests and never forward arbitrary pin numbers, register addresses, BIO bitmasks or raw waveforms.

## IOX serialization and service responsiveness

A transfer must not race with generic IOX bank writes. The initial safe implementation may hold a dedicated IOX mutex for the duration of one bounded SPI transaction (not the multi-second BUSY refresh wait). The main HAL dispatcher must acquire the same arbiter before any IOX register access.

However, blindly blocking the HAL dispatcher on that mutex could delay unrelated HAL requests. Before implementation, choose and test one of:
1. Defer/queue IOX-affecting requests while the worker owns the bus, while continuing to service non-IOX HAL requests.
2. Have the HAL dispatcher reject/defer conflicting IOX operations while a display transaction is active, with an explicit retry/busy response.
3. Use a single HAL IOX worker/arbiter that serializes all IOX operations and allows the main message loop to continue.

Do not let the worker hold the IOX lock during a 0.5–2 second BUSY wait. Release the GPIO/IOX bus after each command/data transaction, then wait for BUSY using the existing IRQ path or a scheduler-friendly wait. Reacquire the bus for the next transaction. Ensure the controller state prevents another display client from interleaving commands between those transactions.

The HAL process's timer preemption may let other Xous processes run, but it does not make a blocked HAL message dispatcher responsive. Measure both OS-level responsiveness and HAL service latency.

## Pin lease

Fixed physical pins:
- PC0 SCK
- PC2 bidirectional SDA/DIN
- PC3 CS1
- PB2 DC
- PB3 RESET
- PB4 BUSY

The lease is internal and fixed. It cannot be requested with arbitrary pins. While active:
- Reject external `ConfigureIox` on any leased pin.
- Reject `SetGpioBank` when the supplied port/mask intersects a leased pin.
- Reject external BIO mapping that can mux a leased pin.
- Reject other HAL paths that alter pin mux or direction.
- Keep unrelated pins and BIO24/26/27 audio allocation operational.
- On release/fault, CS high, SCK low, PC2 input/high impedance, RESET high, DC known idle; controller/frame tracker invalidated.

Do not silently ignore conflicts. Return a defined busy/permission error and log a non-sensitive diagnostic.

## BUSY handling

BUSY is active high on PB4. The current HAL service has IOX IRQ registration and routes notifications to registered servers. Prefer a dedicated worker server/IRQ registration and a finite deadline. If an interrupt registration cannot be obtained, use a scheduler-friendly polling interval and yield/sleep; never tight-spin for the full refresh. A refresh is complete only after BUSY assertion then release. Internal init idle waits remain separate and bounded. Include the documented 10 ms settling delay after release.

## Bulk GPIO transfer

The worker sends a complete command or data buffer as one high-level request. Within the trusted worker it toggles:
- PC0 SCK low idle, then high, then low (mode 0).
- PC2 data MSB first.
- PB2 DC low for command and high for data.
- PC3 CS low for one command/data transaction and high in all exit paths.

Known-good baseline: 100 kHz, mode 0, MSB-first. The 500 kHz setting is a separate qualification target. RESET: high 20 ms, low 2 ms, high 20 ms. PC2 readback later must switch PC2 to input before read clocks, sample while SCK high before falling edge, discard the documented dummy byte, raise CS before restoring output.

## First implementation scope

Do not add BIO acceleration yet. First build the HAL-side GPIO baseline and a host-testable IOX arbiter model:
- exact pin-mask overlap checks for PB and PC bank writes;
- reject external configure/write/BIO mux on leased pads;
- permit unrelated pins;
- internal lease acquire/release and double-acquire handling;
- transaction serialization and fault cleanup;
- worker cannot issue arbitrary pin operations;
- command/data transfer and PC2 turnaround contract;
- BUSY IRQ registration failure fallback and deadline.

Then port to hardware and reproduce the MicroPython PC2 SoftSPI 100 kHz baseline: reset, F7 full, FC regional + second 0x24, BUSY assertion/release, PC2 RAM readback and both RAM planes. Only after that prototype BIO on PC0/PC2/PC3 with resource manager pins 16/18/19 and a dynamically granted core/FIFOs.

## Implementation blockers

- Verify `std::sync::Mutex` or the chosen synchronization primitive is supported and behaves correctly in the target Xous runtime.
- Verify whether `Iox` / `SharedCsr` may be safely reconstructed from the same process's existing IOX mapping in a worker thread; keep unsafe code tightly encapsulated.
- Audit every `iox.*` call in the modified local HAL dispatcher and all pin-mux paths, not just the obvious ConfigureIox arm.
- Determine how to register the worker's BUSY IRQ endpoint and how the HAL dispatcher's existing IRQ forwarding behaves while the worker is busy.
- Inspect the local modified `main.rs` before patching; it contains the user's GPIO diagnostics and e-paper experiments.
- Preserve the user's branch, modified files, untracked files and verified firmware backup. No force-push, reset, clean or flashing.

## Source links pinned to inspected revision

- [HAL service main](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/services/bao1x-hal-service/src/main.rs)
- [IOX HAL implementation](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/iox.rs)
- [Shared CSR](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/shared_csr.rs)
- [IOX API and IoxHal IPC](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/iox.rs)
- [Xous message envelope](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/xous-rs/src/definitions/messages/envelope.rs)
- [Xous message sender PID](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/xous-rs/src/definitions/messages/sender.rs)
- [BIO resource manager](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src/bio_resources.rs)
