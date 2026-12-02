# Reconstruct the BIO I2S simulator source archive

GitHub's text-file write interface cannot attach a binary TAR.XZ asset directly.
The archive is therefore stored here as seven consecutive base64 text fragments.

From the BaoBAB repository root on macOS:

```sh
cd component-tests/bio-audio/sim-artifacts/streaming-candidate-2026-12-02
./rebuild_bundle.sh
```

The script writes `bio-i2s-simulator-source.tar.xz` only after checking its
SHA-256 against:

```text
31b26e7bacbb6451e40d2bc45a9a8f78b98c56cad1efd9d96aa03cd87a2892ed
```

Extract and run:

```sh
mkdir -p /tmp/bao-bio-i2s-source
tar -xJf bio-i2s-simulator-source.tar.xz -C /tmp/bao-bio-i2s-source
cd /tmp/bao-bio-i2s-source
c++ -O3 -std=c++17 bio_sim_cpp.cpp -o bio_sim_cpp
python3 run_bio_code_payload_suite.py
python3 run_starvation.py
```

The C++ runner executes 49 tests; the summary adds the Python starvation/
refill/resume case as case 50. Running `run_starvation.py` separately repeats
that Python test independently.

The bundle includes the Rust kernel, C reference, generated assembly, exact
188-byte payload, C++ and Python instruction-level simulators, all fixtures
(including the two-second tone), summaries and the full report.

This is instruction-level simulation, not Baochip Verilator RTL or hardware
qualification.
