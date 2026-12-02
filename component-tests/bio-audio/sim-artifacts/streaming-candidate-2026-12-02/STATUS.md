# Streaming candidate status — 2026-12-02

- Candidate BIO payload: 188 bytes.
- Payload SHA-256: `bb7ce65686423efa951457368e0bda5a50f43a57f4d973f23054d077c587360f`.
- Local instruction-level tests: 49/49 C++ + 1/1 Python starvation/refill = 50/50.
- Two-second stream: 95,942 stereo frames, 6,140,288 BCLK rising edges,
  12,280,576 transitions, zero reconstructed data mismatches, 113–114
  modelled core cycles per half-edge including frame boundaries.
- Verilator RTL test: not run.
- Xous target integration build: not run.
- Actual output pins measured: no.
- Audible sound verified: no.
- Firmware flashed: no.

The candidate is experimental. Keep it on this branch and do not flash until
the target-build, payload-equivalence and RTL verification gates pass.
