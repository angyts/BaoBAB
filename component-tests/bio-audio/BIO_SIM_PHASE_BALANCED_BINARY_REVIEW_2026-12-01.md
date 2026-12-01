# BIO I2S regenerated mono candidate build review — 2026-12-01

## Supplied artifacts

The user uploaded the newly generated `i2s_tx(5).rs` and `i2s_tx(1).bin`.

- Binary size: 262 bytes (65 32-bit words).
- Assembly listing timestamp: 2026-12-01 20:03:13 local build timestamp.
- Binary SHA-256: `3dbd6f75287eaf9233caa1bcfa429ca901f5fa7779df71cc023f227786960a9d`.
- Assembly SHA-256: `89e97e4c017d4d28ee9a279f21aff0684d0759bc582bf6ec14edd856ceaf1d1f`.

This is a new binary relative to the earlier 298-byte candidate.

## Protocol verification from generated assembly

Per frame, the listing has a single FIFO1 read:

```asm
mv      s0, x17
...
srli    s0, s0, 16
```

This confirms one sample word per frame, extracting bits [31:16]. That matches the archived simulator JSON vectors (e.g. 1,900,544 = 0x001D0000). The candidate duplicates the sample across left and right I2S slots.

## Timing loop

The steady output loop in the listing is:

```asm
28:
    lw      a0, 0(a3)
    li      x20, 0       # wait_quantum()
    mv      x21, a0      # write_gpio_pins()
    addi    a3, a3, 4
    bne     a3, a2, 28b
```

Between successive GPIO writes in the loop, the same four instruction operations execute: pointer increment, loop branch, next GPIO word load, quantum wait. The stored words alternate BCLK-high and BCLK-low states; GPIO state calculation and data-dependent branches happen before the output loop.

This supports the design claim that the in-frame edge cadence is instruction-path invariant. **It does not establish the actual measured cycle interval**. The existing simulator matrix must verify the required 114 +/- 2 cycles and reconstruct the data.

## Remaining functional risk: inter-frame gap

For each frame, the kernel:
1. Reads one sample word.
2. Computes all 128 GPIO states for that frame.
3. Emits all 128 states through the fixed output loop.
4. Repeats the full precomputation for the next frame.

Therefore the output loop is fixed-cadence *within a frame*, but the next frame is not prepared in parallel. There is a potentially substantial gap between frame 0's last BCLK edge and frame 1's first edge. The 110-frame tone and FIFO starvation/resume cases must check the frame cadence and pause behavior. A single-frame pattern cannot expose this issue.

The code also retains a 1..128 frame limit matching the matrix's invalid-count checks. It is a simulator probe, not a production 250 ms / ~12k-frame audio streamer.

## Test disposition

No new Verilator results have been supplied yet. The archive from the earlier run contains only the old 45-case result (2 passed, 43 failed); it is not evidence for this regenerated binary. This environment does not have Zig or Verilator, and the previously uploaded source ZIP lacks the RTL tree and regression runner. Therefore no claim is made that this binary passed any simulator cases.

**Next gate:** run the existing 45-case matrix using this exact 262-byte binary. Report per-case results and especially:
- in-frame BCLK HIGH/LOW intervals;
- data reconstruction for all zero/one/alternating/walking/PRBS patterns;
- 110-frame tone sample count and frame cadence;
- FIFO starvation/resume;
- invalid frame count 0 and 129.

Do not relax the timing threshold, and do not flash the board until the matrix passes and the inter-frame cadence is understood.
