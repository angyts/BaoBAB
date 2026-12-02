# Reproducible BIO I2S streaming test suite

## Test status

The 2026-12-02 local rerun produced:
- C++ RV32IMC/BIO instruction-level tests: 49/49 passed.
- Python FIFO starvation/refill/resume test: 1/1 passed.
- Combined: 50/50.

The 95,942-frame / two-second test reconstructed 6,140,288 BCLK rising
edges with zero DIN/LRCLK mismatches. Modelled half-edge intervals were
113–114 core cycles, including frame boundaries.

## Source-bundle availability

The complete simulator source, 50 JSON test inputs, starvation/refill case,
188-byte `bio_code_payload.bin`, and detailed results were packaged locally
as `baochip-bio-i2s-streaming-candidate.zip`. The repository archive upload
attempt did not preserve the full binary bytes, so **the full simulator source
bundle is not yet committed in this directory**. Do not treat this README or
the 50/50 summary as a substitute for the actual source/test fixtures.

The candidate source and generated assembly already committed alongside this
file are still available:
- `main.c`
- `streaming_kernel_asm.S`
- `results/summary.json`
- `STATUS.md`

## Model and qualification boundary

The result is from independent RV32IMC/BIO instruction-level models. It is not
a Baochip Verilator RTL simulation, Xous target build, electrical measurement,
or audible hardware qualification.

The BIO kernel deliberately parks after sending its FIFO2 completion token.
Runners must stop on the token rather than wait for the BIO core to exit.
