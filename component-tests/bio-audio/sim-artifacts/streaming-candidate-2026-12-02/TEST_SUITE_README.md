# Reproducible BIO I2S streaming test suite

The full source archive is stored as seven base64 fragments under
`bundle-parts/`. Reconstruct it on macOS with `./rebuild_bundle.sh`, then
extract `bio-i2s-simulator-source.tar.xz`.

Expected archive SHA-256:
`31b26e7bacbb6451e40d2bc45a9a8f78b98c56cad1efd9d96aa03cd87a2892ed`.

## Re-run

From the extracted archive:

```sh
c++ -O3 -std=c++17 bio_sim_cpp.cpp -o bio_sim_cpp
python3 run_bio_code_payload_suite.py
python3 run_starvation.py
```

The C++ instruction-level model executes 49 cases. The runner adds the Python
FIFO starvation/refill/resume case as case 50, reporting 50/50. The separate
`run_starvation.py` invocation repeats that Python case independently.

## Two-second stream

- 95,942 stereo frames at 47,971 frames/s.
- 6,140,288 BCLK rising edges.
- 12,280,576 BCLK transitions.
- Zero sample/DIN/LRCLK mismatches.
- Modelled BCLK half-edge interval: 113–114 core cycles, including frame
  boundaries.
- Reference BIO payload: 188 bytes.
- Payload SHA-256:
  `bb7ce65686423efa951457368e0bda5a50f43a57f4d973f23054d077c587360f`.

## Qualification boundary

This is an independent RV32IMC/BIO instruction-level model, not Baochip
Verilator RTL. It does not prove Xous target compilation, physical Dabao
waveforms, MAX98357A operation, or audible output. Do not flash until the
Xous macro-generated payload is compared with the reference and the remaining
build/RTL gates have passed.
