# Next BIO I2S serializer design — evidence-based implementation plan

**Date:** 2026-12-05  
**Status:** design review only; no new executable transmitter built or qualified.

## Evidence consolidated

The previous phase-balanced candidate's 45-case Verilator run produced 2 passes and 43 failures. Its dominant in-frame BCLK intervals improved to approximately 114 cycles, but the candidate precomputed a 128-word GPIO edge table before output. The run budget cut execution off before complete frames, and frame-start spacing was approximately 25,000 cycles rather than the approximately 14,592-cycle target. It is not a continuous 48 kHz transmitter.

The candidate's simulator FIFO ABI is mono: one sample word per frame, sample in bits [31:16], duplicated to left/right. The existing Xous streaming wrapper sends separate left and right words. They are not drop-in compatible.

See BIO_SIM_PHASE_BALANCED_RUN_RESULTS_2026-12-01.md, BIO_SIM_PHASE_BALANCED_BUILD_REVIEW_2026-12-01.md and BIO_SIM_TX_PHASE_SKEW_ANALYSIS_2026-12-01.md.

## Design direction

Do not use per-frame GPIO edge-table precomputation. The next candidate must be a streaming fixed-cycle serializer:

1. Keep current/next sample, bit index, slot index and LRCLK state in registers or a small bounded FIFO.
2. Make zero and one data bits execute identical instruction paths.
3. Establish DIN before the rising BCLK sampling edge and hold it after that edge.
4. Generate rising and falling BCLK edges at fixed offsets.
5. Change LRCLK only at exact 32-BCLK slot boundaries.
6. Emit exactly one complete BCLK delay period after an LRCLK transition before the next slot's MSB.
7. Maintain continuous frame cadence; no per-frame software preparation pause.
8. Define FIFO underrun behaviour explicitly; never pause clocks unexpectedly mid-frame.
9. Use a single documented producer/consumer ABI shared by BioSim and Xous.
10. Derive all timing from actual BIO instruction and quantum semantics, then verify against RTL. Do not equate source instruction count with pin timing without checking memory stalls and GPIO semantics.

## Timing contract

The previous harness used a nominal 114-cycle half-cell band of 112–116 cycles. Preserve it only if the selected BIO clock and RTL establish that it corresponds to the chosen audio rate.

Measure BCLK high, BCLK low, full BCLK period, LRCLK/frame cadence, DIN and LRCLK setup/hold, I2S one-bit delay, startup and shutdown.

The MAX98357A datasheet remains the release contract: BCLK high/low >=15 ns; DIN/LRCLK setup/hold >=10 ns; BCLK/LRCLK ratio 32/48/64; supported discrete LRCLK rates; standard I2S one-bit delay; compliant startup/stop sequence.

## Why executable source work is blocked

BaoBAB contains design notes and an old candidate C file, but not the user's current BioSim RTL checkout, build toolchain, complete matrix runner or the source used to produce the latest local transmitter binary.

The previous phase-balanced C file is explicitly diagnostic and has known architecture/ABI defects. Editing it and calling it a fix would repeat the mistake this conformance effort is intended to prevent.

Required files from the working BioSim checkout:
- sw/i2s_tx/main.c (or actual source currently built);
- sw/i2s_tx/bio.h and relevant BIO API headers;
- exact build command, Zig version and BIO compiler support files;
- 45-case matrix runner and expected-cycle assertions;
- simulator RTL/build tree and configuration used for recorded results.

With these files: rebuild from source, inspect generated assembly, run the complete regression and record exact binary hash. No candidate is flashed until all simulator tests pass.

## Physical evidence boundary

The recent physical BaoScope run captured 256 GPIO edges, decoded 8/8 samples, and estimated BCLK around 1.0235 MHz and LRCLK around 15.992 kHz. This is internal BIO/GPIO evidence for the autonomous diagnostic kernel. It is not a scope/logic-analyser measurement at the MAX98357A input pads and does not prove the separate streaming candidate's waveform or sustained frame continuity.

The MAX98357A remains silent. Do not raise amplitude further. SD_MODE-to-VIN now measures 3.3 V, but that did not produce audible output and is not a complete diagnosis.

## Release decision

**HOLD — no new transmitter binary, Xous integration or flash.**

Next action: obtain the exact BioSim source/build/test files above, then implement the streaming fixed-cycle serializer against the actual BIO instruction set and test harness.