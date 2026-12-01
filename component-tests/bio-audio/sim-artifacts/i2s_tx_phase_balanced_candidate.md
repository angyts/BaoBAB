# Phase-balanced BIO I2S TX candidate — 2026-12-01

**Status: candidate only. Not validated in Verilator; do not flash.**

The current failing loop puts the pointer update, branch, next-word load and output-word preparation after the BCLK rising edge. The supplied candidate changes the simulator probe to precompute 128 ordered GPIO edge words per stereo frame, then emits every edge with one common `load -> wait_quantum -> write_gpio_pins -> increment -> branch` loop. This places the loop-control overhead in every half-cell rather than only one polarity.

The candidate source is [i2s_tx_phase_balanced_candidate.c](i2s_tx_phase_balanced_candidate.c).

## Build and test

In the local `bio-sim` checkout, copy the candidate to `sw/i2s_tx/main.c`, then build with the official project pipeline:

```bash
cd ~/Documents/Code/bio-sim/sw
python3 -m ziglang build "-Dmodule=i2s_tx" "-Demit-listing=false"
```

Verify that `i2s_tx.rs` and `i2s_tx.bin` are regenerated. The uploaded source archive's `.rs` and `.bin` are stale relative to its `main.c`; do not test the old binary.

Run the complete existing 45-case simulator matrix. Require all 45 cases to pass, including both steady-state BCLK phase widths, 32 clocks per slot, 64 clocks per stereo frame, I2S delay, DIN reconstruction, FIFO pause/resume, and invalid input rejection. Do not loosen the existing timing assertion.

## Important integration limitation

This simulator candidate consumes one sample word per frame and duplicates it into both L/R slots. BaoBAB's current Xous audio wrapper sends separate left and right FIFO words. Reconcile the FIFO contract before attempting to integrate this kernel into Xous.

The current analysis environment has Clang 17, but not Zig, Verilator, the BIO RTL tree or the custom 45-case runner. A Clang 17 assembly inspection was performed and the timed loop has the intended common instruction path; that inspection is not a substitute for the official build, erratum patching or simulator regression. Hardware flashing and MAX98357A testing remain blocked until the simulator matrix passes.
