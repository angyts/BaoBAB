# BIO button matrix scanner — experimental implementation

> **Current checkpoint — 10 December 2026:** Observed loader conflict: Core0/FIFO0 reserved, 17 dynamic pins reserved. FIFO3-only fix 8366f5c is untested. CPU debounce and approval remain authoritative; verify sample freshness and all contact masks. See [10 December wallet/BIO checkpoint](../research/WALLET_BIO_CHECKPOINT_2026-12-10.md) for evidence, current allocation and next UAT. Historical sections below are retained for provenance where applicable.

Historical proposal: 9 December. Updated 10 December: experimental scanner implemented; FIFO3-only revision awaits build and hardware test.

## Motivation
Offload periodic matrix scanning and debounce from the main RISC-V CPU to one of Baochip's four BIO cores. Potential benefits: deterministic sampling, fewer GPIO IPC calls, lower CPU/thread overhead and a Baochip-specific demonstration. No savings have been measured.

## Proposed design
Reuse canonical matrix wiring, masks and debounce semantics from firmware/drivers/buttons/matrix.rs. Preserve high-impedance inactive rows, pull-ups, 1 ms settling and 20 ms debounce. Verify exact BIO pin routing, electrical configuration, timing, instruction memory, FIFO and event resources against pinned Xous and manufacturer documentation before implementation. BIO emits bounded press/release events or raw samples to the trusted application; main CPU retains transaction-bound approval policy. No host-generated approval.

Historical allocation superseded: Core0/FIFO0 belong to BIO loader; display observed Core1/FIFO1/2; buttons prefer Core2/FIFO3 only; Core3 has no dedicated free FIFO. Audit existing allocations and shared resources before assigning any core. No concurrent CPU/BIO ownership of matrix pins.

## Qualification
- Compare all nine contact masks against known CPU scanner; bottom-right is unreliable and must never authorize signing.
- Test neutral, bounce, held buttons, simultaneous keys, ghosting, invalid masks, FIFO overflow, stale events, reset, cancellation and handoff.
- Require fresh debounced press/release after successful transaction display and neutral state; fail closed on unexpected input or event loss.
- Measure CPU usage, IPC traffic, latency, SRAM/RRAM and BIO resource consumption against CPU baseline.
- Preserve CPU fallback and rollback; never switch owners while approval is pending.

## Current decision
Superseded: use persistent on-demand BIO scanner in experimental Ethereum app; retain CPU driver for rollback, not concurrent ownership.


## Mapping resolution — 10 December 2026

The older bcfdca404 source-level PB mapping disagreement is resolved in the current pinned ce9a96e16 HAL (xous-core#1018). Both set_ports_from_bio_bitmask and set_bio_bit_from_port_and_pin use PB[n] = BIO[n], PC[n] = BIO[n+16]. The API prose about reversed PB numbering is stale. Source: https://github.com/betrusted-io/xous-core/blob/ce9a96e16c18aaff69a3a17635c177c3e4026df6/libs/bao1x-hal/src/iox.rs

Matrix rows PB5/PB1 map to BIO5/1; columns PC12/PC9/PC7/PC1/PB14 map to BIO28/25/23/17/14. Combined mask 0x12824022. Display mask 0x000d001c and audio mask 0x0d000000 do not overlap the matrix. Display uses FIFO1/2; scanner now uses FIFO3 only; FIFO0 is reserved by BIO loader. Audio currently also uses FIFO1/2, so concurrent audio/display requires a revised FIFO protocol or scheduling.

This resolves the software mapping discrepancy, not physical electrical qualification. Proceed with experimental BIO scanner implementation using the canonical matrix wiring; compare against CPU scanner before trusting approval events. Preserve CPU fallback and exclusive pin ownership.
