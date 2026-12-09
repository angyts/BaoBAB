# BIO button matrix scanner — future research

9 December 2026. Proposed optimization, not implemented. Defer until native ETH signing works and the December 12 submission is secured.

## Motivation
Offload periodic matrix scanning and debounce from the main RISC-V CPU to one of Baochip's four BIO cores. Potential benefits: deterministic sampling, fewer GPIO IPC calls, lower CPU/thread overhead and a Baochip-specific demonstration. No savings have been measured.

## Proposed design
Reuse canonical matrix wiring, masks and debounce semantics from firmware/drivers/buttons/matrix.rs. Preserve high-impedance inactive rows, pull-ups, 1 ms settling and 20 ms debounce. Verify exact BIO pin routing, electrical configuration, timing, instruction memory, FIFO and event resources against pinned Xous and manufacturer documentation before implementation. BIO emits bounded press/release events or raw samples to the trusted application; main CPU retains transaction-bound approval policy. No host-generated approval.

Tentative allocation only: BIO 0 buttons, BIO 1 display SPI, BIO 2 audio, BIO 3 reserved. Audit existing allocations and shared resources before assigning any core. No concurrent CPU/BIO ownership of matrix pins.

## Qualification
- Compare all nine contact masks against known CPU scanner; bottom-right is unreliable and must never authorize signing.
- Test neutral, bounce, held buttons, simultaneous keys, ghosting, invalid masks, FIFO overflow, stale events, reset, cancellation and handoff.
- Require fresh debounced press/release after successful transaction display and neutral state; fail closed on unexpected input or event loss.
- Measure CPU usage, IPC traffic, latency, SRAM/RRAM and BIO resource consumption against CPU baseline.
- Preserve CPU fallback and rollback; never switch owners while approval is pending.

## Current decision
Keep the physically verified CPU raw scanner and integrate on-demand debounced polling for the hackathon. No new BIO firmware, pin changes or third process now. Revisit after the critical signing workflow is qualified.
