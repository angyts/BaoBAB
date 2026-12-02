# Reproducible BIO I2S streaming test suite

The complete simulator source archive is stored as seven base64 fragments
under `bundle-parts/`. From this directory on macOS, run:

```sh
./rebuild_bundle.sh
```

The output archive is `bio-i2s-simulator-source.tar.xz` and its SHA-256 is
verified by the reconstruction script.

## Re-run

```sh
mkdir -p /tmp/bao-bio-i2s-source
tar -xJf bio-i2s-simulator-source.tar.xz -C /tmp/bao-bio-i2s-source
cd /tmp/bao-bio-i2s-source
c++ -O3 -std=c++17 bio_sim_cpp.cpp -o bio_sim_cpp
python3 run_bio_code_payload_suite.py
python3 run_starvation.py
```

The user's 2026-12-02 run reports:
- Primary C++/instruction-level suite: `SUMMARY 50 / 50`.
- Separate Python starvation/refill/resume rerun: `SUMMARY 1 / 1`.

The separately invoked Python script repeats the starvation case independently;
it is not a 51st unique case in the primary 50-case suite.

## Two-second stream

- 95,942 stereo frames at 47,971 frames/s.
- 6,140,288 BCLK rising edges.
- 12,280,576 BCLK transitions.
- Zero sample/DIN/LRCLK mismatches in the model.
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
