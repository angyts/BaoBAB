# BIO I2S phase-balanced candidate build review — 2026-12-01

## User build reviewed

The user's uploaded files are from a successful Zig/BIO build at 19:53 local time:

- `i2s_tx.rs`: 123 instructions in the labelled BIO code; 2 errata patches; post-link errata PASS (298 executable bytes).
- `i2s_tx.bin`: 298 bytes (74 words).
- `i2s_tx.s`: generated Clang assembly for `main.c`.

This is a genuine change from the previous 81-instruction / 200-byte build.

## Output-loop inspection

The generated listing has the following repeated output loop:

```asm
35:
    lw      a3, 0(a2)
    li      x20, 0       # wait_quantum()
    mv      x21, a3      # write_gpio_pins()
    addi    a2, a2, 4
    bne     a2, s1, 35b
```

For ordinary iterations, the instruction sequence from one GPIO write to the next is common to both BCLK polarities: pointer increment, taken loop branch, next-word load, quantum wait, GPIO write. This is the structural change needed to eliminate the former data-dependent / phase-dependent bookkeeping between edges.

The build listing alone cannot certify the exact 114 +/- 2 interval. The BIO RTL simulator must measure the transitions using the regenerated binary. The last loop iteration and inter-frame preparation are separate paths and must be checked separately.

## Confirmed test protocol mismatch and correction

The supplied 45-case regression JSON encodes each case as:

- FIFO1 word 0: frame count.
- One sample word per frame.
- PCM sample in bits [31:16].

For example, the 110-sample 440 Hz test includes values such as decimal 1,900,544 (0x001D0000). The just-uploaded build was generated from a two-channel candidate that popped two FIFO words per frame and selected the low 16 bits. It therefore does not match the regression protocol.

The current candidate source in the repository has been corrected to:
- Pop one FIFO sample word per frame.
- Extract `(sample_word >> 16) & 0xffff`.
- Duplicate that mono value into left and right slots.

**The uploaded .rs/.bin do not contain these latest corrections.** A fresh build is required before regression. Do not use the 298-byte binary for the 45-case matrix.

## Remaining concerns

1. The candidate precomputes 128 GPIO edge words for each frame before emitting them. This creates an inter-frame processing gap. The waveform matrix must measure frame-to-frame LRCLK cadence; an equal steady-state BCLK interval within a frame is not sufficient for continuous 48 kHz audio.
2. The simulator probe is bounded to 128 frames because the matrix checks 0 and 129 as invalid. This is not a production audio-streaming limit or a drop-in replacement for the current ~11,992-frame 250 ms Xous tone.
3. The Xous wrapper currently sends separate left and right sample words. The simulator-only mono candidate duplicates one word. Reconcile the producer/consumer FIFO ABI before integration.
4. The 45-case source archive includes sim_main.cpp and per-test logs/JSON, but not the Python runner that executes and judges the matrix. The uploaded prior suite logs are baseline results, not new candidate test results.

## Next action

Rebuild from the updated repository C source. Confirm the new generated assembly only pops one sample per frame and extracts the upper 16 bits, then run the complete 45-case matrix with the newly generated `i2s_tx.bin`. Require all timing, data reconstruction, LRCLK cadence, FIFO starvation/resume and invalid-count tests to pass. Do not flash hardware until the simulator gate passes.
