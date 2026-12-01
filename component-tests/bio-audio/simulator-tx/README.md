# BIO I2S TX simulator-first experiment

Simulation-only BIO transmitter probe for the Baochip BIO RTL. It does not install into Xous and does not touch the Dabao.

Pins:
- BIO24 / PC8: DIN
- BIO26 / PC10: WS/LRCLK
- BIO27 / PC11: BCLK

It emits 32-bit stereo slots: one I2S delay bit, 16 sample bits MSB-first, then 15 zero pad bits. The C source uses a branchless data-value path. Actual timing is accepted only after Verilator trace analysis.

## Files

- \`main.c\`: BIO TX probe. FIFO1 word 0 is frame count; subsequent words carry 16-bit sample in bits 31:16. Samples are duplicated left and right.
- \`generate_config.py\`: makes a simulator batch config for 40 patterns: zero, ones, 0x55, 0xAA, walking one/zero, four pseudorandom vectors.
- \`verify_sim_log.py\`: parses GPIO monitor events, checks rising-edge bitstream, slot framing and BCLK interval/duty consistency. Its \`--self-test\` uses a synthetic ideal trace only; that is not a simulator pass.

## Build and run

Prerequisites: local checkouts of BaoBAB and [baochip/bio-sim](https://github.com/baochip/bio-sim), Zig (bio-sim documents 0.15.2), and Verilator or the bio-sim container runner.

\`\`\`sh
cd ~/Documents/Code
git clone https://github.com/baochip/bio-sim.git
mkdir -p bio-sim/sw/i2s_tx
cp BaoBAB/component-tests/bio-audio/simulator-tx/main.c bio-sim/sw/i2s_tx/main.c

cd bio-sim/sw
python3 -m ziglang build -Dmodule=i2s_tx -Demit-listing=false

python3 ~/Documents/Code/BaoBAB/component-tests/bio-audio/simulator-tx/generate_config.py \\
  --output ~/Documents/Code/bio-sim/configs/baobab-i2s-tx.jsonc

cd ~/Documents/Code/bio-sim
./container-run configs/baobab-i2s-tx.jsonc \
  > /tmp/baobab-i2s-tx.log 2> /tmp/baobab-i2s-tx-progress.log
\`\`\`

Use \`./simulate\` instead of \`./container-run\` if you built the local Verilator executable.

Verify the log:

\`\`\`sh
python3 ~/Documents/Code/BaoBAB/component-tests/bio-audio/simulator-tx/verify_sim_log.py --self-test
python3 ~/Documents/Code/BaoBAB/component-tests/bio-audio/simulator-tx/verify_sim_log.py /tmp/baobab-i2s-tx.log
\`\`\`

The self-test validates only the Python verifier. A real simulator pass is required.

## Pass criteria

1. Exactly 40 stereo frames and 2,560 BCLK rising edges (40 × 64).
2. Correct WS state for left/right slots.
3. One zero I2S delay bit after every WS transition.
4. Exact MSB-first reconstruction of all supplied sample patterns.
5. Fifteen zero pad bits after each 16-bit sample.
6. BCLK high-pulse widths are consistent within two fclk cycles.
7. BCLK low-pulse widths within each frame are consistent within two fclk cycles.
8. Any FIFO refill pause occurs with BCLK held LOW, WS changing from right (1) to left (0), and DIN low. The verifier reports these frame-boundary pauses separately; they are harness gaps, not continuous audio output.

The target quantum defaults to 6.144 MHz: ideal BCLK 3.072 MHz and ideal LRCLK 48 kHz for 64 BCLK periods/frame. The simulator trace—not the requested divider—decides whether those values are achieved.

If the simulator reports missed quantum deadlines, instruction errata, incorrect framing or data mismatch, do not integrate or flash this kernel. Inspect \`i2s_tx.dis\` and \`baobab-i2s-tx.fst\`, correct it and rerun the whole matrix.

## Limitations

A simulation pass checks the BIO RTL and program timing model. It does not prove Dabao board routing, jumper integrity, MAX98357A SD_MODE, amplifier operation, analogue output or audible sound. Physical waveform measurement remains necessary for hardware qualification.

Do not flash this experiment. The current working Xous firmware remains unchanged until simulator results and Xous resource/cleanup integration have been reviewed.
