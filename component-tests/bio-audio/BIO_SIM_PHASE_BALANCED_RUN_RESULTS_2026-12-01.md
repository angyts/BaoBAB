# BIO I2S phase-balanced candidate — actual 45-case Verilator run

**Run:** `i2s-matrix-results-20261201-201351.zip`  
**Candidate SHA-256 recorded by runner:** `3dbd6f75287eaf9233caa1bcfa429ca901f5fa7779df71cc023f227786960a9d`  
**Firmware loaded:** 66 words (confirmed in per-case logs)  
**Result:** 2 passed, 43 failed, 45 total  
**Timing acceptance band:** 112–116 cycles

## What improved

The new binary is the phase-balanced precomputation candidate. During the intervals it did emit, the measured steady-state BCLK durations were mostly 114 cycles for both polarities. For example, the all-zero case recorded:

- LOW intervals: 30 at 114 cycles, plus two partial/boundary intervals at 90 and 103 cycles and two at 113.
- HIGH intervals: 28 at 114 cycles, plus some startup/boundary intervals at 50, 61, 74 and 228 cycles.

The 114-cycle dominant phases are within the 112–116 cycle acceptance band. The previous 109/118 phase asymmetry is no longer the dominant in-frame behavior. Do not interpret the abnormal initial/final/boundary intervals as normal steady-state bit cells.

## Why the 43 cases failed

The test configuration stopped the simple single-frame cases after 18,240 cycles:

```text
[run] up to 18240 cycles (stop on trap)
```

The first GPIO BCLK transition in the all-zero case did not occur until cycle 10,430, after the per-frame GPIO-state table had been computed. The log ended at cycle 18,150 with only 35 BCLK rising edges observed, where 64 were required.

The expected 128 GPIO edge states need approximately 128 × 114 = 14,592 cycles to emit, before adding the table-generation cost. The existing case cycle budget was sized for the old direct serializer, not this precompute-based implementation. Thus the runner cuts execution off before a complete frame is output.

This explains the common data errors:
- expected 64 BCLK rising edges, observed 35;
- LRCLK changes around bit 31 while the test expects a full 64-clock stereo frame;
- the same cutoff repeats across all pattern tests.

The two PASS cases are the invalid frame-count rejection tests (0 and 129), which do not execute the frame serializer.

## The second real problem: inter-frame throughput

The summary's frame-start deltas for multi-frame tests are around 25,000 cycles (for the chunked stream, min 25,065 and max 25,521), not the nominal 14,592-cycle stereo frame period implied by 114-cycle half-cell intervals and 128 edge writes. The per-frame precomputation introduces a long gap between frames.

This is not solved by increasing the simulator run limit. More cycles would allow the configured tests to observe more frames, but the transmitter would still deliver frames too slowly for the intended 48 kHz cadence. The current candidate is therefore a useful proof that a fixed output loop can produce the target 114-cycle edge cadence, but it is **not a viable continuous I2S transmitter**.

The 110-sample tone and 40-frame chunked-stream cases also terminate before their full expected edge counts. A larger test timeout would expose the remaining data but would not repair the frame cadence.

## Decision

**Do not flash this candidate. Do not just increase the test timeout and call it fixed.**

Keep the 114-cycle loop as a timing reference, but redesign the frame producer so the next frame is ready without a 10k-cycle precomputation pause. Viable next direction: keep the bit/slot state in registers and compute the next DIN/WS level in a fixed-cycle, branch-free serializer loop, or use a small pipelined/two-buffer arrangement that prepares subsequent output while the current frame is being emitted. The limited BIO RAM means precomputing a large multi-frame edge table is not a suitable fix.

For the next iteration use a **single-pattern quick test** first, but ensure the test run cycle budget is large enough to complete the candidate's declared frame count. Then test frame-start delta against the 14,592-cycle target and run the full matrix only after the short test passes.

## Conclusion

The phase-balancing concept improved the in-frame BCLK interval: the dominant intervals are now 114 cycles on both phases. The precompute architecture adds a long per-frame gap and the existing simulator cycle budgets cut the tests off mid-frame. This candidate is a useful diagnostic stepping stone, not a working I2S TX solution.
