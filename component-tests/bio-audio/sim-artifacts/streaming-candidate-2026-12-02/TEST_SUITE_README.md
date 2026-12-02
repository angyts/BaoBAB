# Reproducible BIO I2S streaming test suite

This directory contains the simulator source, test-vector fixtures, reference
BIO payload and result summaries for the experimental Xous BIO I2S kernel.

## Run it

Extract this directory's `bio-i2s-test-suite.tar.xz` somewhere writable, then:

```sh
c++ -O3 -std=c++17 bio_sim_cpp.cpp -o bio_sim_cpp
python3 run_bio_code_payload_suite.py
python3 run_starvation.py
```

The first runner executes 49 cases in the C++ RV32IMC/BIO instruction-level
model. The second executes FIFO starvation/refill/resume in the Python
RV32IMC/BIO instruction-level model. Expected combined outcome: 50/50.

## What is included

- `bio_sim_cpp.cpp`: C++ RV32IMC/BIO instruction-level model.
- `rv32_bio_sim_stereo.py`: Python RV32IMC/BIO model used for the starvation case.
- `run_bio_code_payload_suite.py`: executes all C++ test vectors and checks
  output, including the completion FIFO token.
- `run_starvation.py`: runs the host-refill/FIFO-starvation test.
- `suite/`: 50 JSON inputs, including 40 bit-pattern cases, stereo
  separation, 110-frame tone, two-second 440 Hz stream and invalid counts.
- `starvation_suite/`: the FIFO starvation/refill/resume input.
- `bio_code_payload.bin`: 188-byte reference executable BIO payload.
- `results/summary.json` and `starvation_results_payload/summary.json`:
  detailed result records.

## Important limitations

This is an instruction-level simulator, not Baochip's Verilator gate-level RTL.
The tests model the documented BIO special registers and verify instruction
execution, FIFO sequencing, I2S bit framing, DIN/LRCLK reconstruction and
modelled BCLK timing. They do not measure the physical Dabao pins, validate
analogue output, or prove that the speaker is audible.

The BIO program deliberately parks in a quiet loop after sending the expected
FIFO2 completion token. Test runners must stop on that token; waiting for the
BIO core to exit will look like a hang.
