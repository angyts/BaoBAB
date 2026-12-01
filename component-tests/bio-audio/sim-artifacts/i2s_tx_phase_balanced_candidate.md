# Phase-balanced BIO I2S TX candidate — updated protocol review

**Status: source/build inspection only; no Verilator pass claimed. Do not flash.**

## What this build demonstrates

The generated output loop in the user's 2026-12-01 19:53 build has a uniform instruction path between GPIO writes:

```asm
35:
    lw      a3, 0(a2)
    li      x20, 0       # wait_quantum()
    mv      x21, a3      # write_gpio_pins()
    addi    a2, a2, 4
    bne     a2, s1, 35b
```

This removes the data-dependent/sample-construction logic from the repeated GPIO output loop. It is a useful structural change, but exact 114 +/- 2 cycle intervals are not established until the simulator measures them.

## FIFO ABI correction

Inspection of the archived regression JSON shows the matrix supplies one sample word per frame. Example: `pattern-01-all-zero.json` sends FIFO1 data `[1, 0]` (one frame count, then one sample). The previously built stereo candidate popped two sample words per frame, so it would block waiting for a right-channel word that the regression case never sends.

The candidate source is therefore corrected to match the matrix ABI:

- FIFO1 word 0: frame count, 1..128.
- One following mono sample word per frame.
- Sample duplicated in the left and right I2S slots.

The current Xous wrapper instead sends two equal sample words per frame. This simulator-only candidate is not drop-in compatible with that wrapper until the producer ABI is changed or a separately tested stereo variant is supplied.

## Other limitation: frame limit and inter-frame gap

The 128-frame cap is intentional for this regression harness (the archived matrix also tests rejection of 129). It does not support the current 250 ms Xous tone length of approximately 11,992 frames at 47,971 samples/s.

The code builds an entire 64-bit-frame GPIO table before emitting it. That preparation occurs once per frame, so there is an inter-frame gap. The output loop is uniform *within* a frame, but continuous-rate sample cadence is not yet established. The multi-frame and FIFO-starvation cases must measure this gap; the design likely needs ping-pong buffering or another pipeline so the next frame is prepared while the current one is emitted.

## Build and next test

Copy this source to `sw/i2s_tx/main.c` and rebuild:

```bash
cd ~/Documents/Code/bio-sim/sw
python3 -m ziglang build -Dmodule=i2s_tx -Demit-listing=false
```

Then run the 45-case matrix with the regenerated `i2s_tx.bin`. Require:
- single-frame patterns pass bit reconstruction and timing;
- tone / multi-frame tests preserve the expected frame cadence;
- FIFO starvation pauses only at the documented boundary and resumes correctly;
- invalid counts 0 and 129 are rejected.

Do not widen the timing tolerance. Simulator success is still not a physical measurement at the MAX98357A pins.


## PCM bit-field correction

The archived 440 Hz test JSON encodes samples in bits [31:16] (for example decimal 1,900,544 is 0x001D0000). The candidate now extracts `(sample_word >> 16) & 0xffff`. Masking the low 16 bits would silently turn the provided tone samples into zero. This is a source review correction; it still needs a fresh build and simulator run.
