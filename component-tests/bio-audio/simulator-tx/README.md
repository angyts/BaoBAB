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


## First simulator run analysis — 2026-12-01

The first uploaded run log was 5,796 lines. The Verilator simulator completed; the hardware configuration self-test passed, the 48-word BIO program loaded, the fractional clock was configured for 6.144 MHz (reported actual 6.14393 MHz, -11 ppm), and the BIO program returned a completion token in FIFO2. No trap or explicit error was reported.

However, this is **not a passing waveform test**.

The first generated config used `run_cycles = max(350_000, batch_frames * 128 * qperiod * 4)`. For seven-frame batches this advanced 408,576 fclk cycles, while the BIO program had already emitted the batch by about cycle 101,679. The remaining simulation time was idle, with BCLK left HIGH by the original kernel. The log shows approximately 306,900 fclk-cycle pauses (~438 microseconds at 700 MHz) between batches, with the corresponding BCLK falling edge only when the next run command began. There are five such batch boundaries. This made the original trace unsuitable as a continuous I2S waveform.

The uploaded terminal command merged stderr progress bars into stdout using `2>&1 | tee`. Since bio-sim writes progress bars to stderr and GPIO monitor events to stdout, the two streams interleaved; several event lines were visibly mangled. Keep the streams separate on subsequent runs.

The experimental branch was revised:
- Park BCLK LOW, with DIN LOW and WS HIGH, at each completed right-slot/frame boundary before the next FIFO1 sample read. This gives any FIFO refill wait a safe clock state. The next left-slot delay bit transitions WS low while BCLK remains low.
- Reduce each simulation run to the calculated frame budget plus a small margin instead of 4x overrun.
- Update the verifier to check expected sample bits and per-frame BCLK pulse widths while recognizing explicitly safe LOW-clock FIFO refill gaps.
- Keep stdout and stderr separate during capture.

The next run must be treated as a new experiment. Build the updated `main.c`, regenerate the JSON config, run bio-sim, and run the verifier. Do not infer success from the prior completion token. Even a passing Verilator trace remains a simulation result, not physical MAX98357A waveform or speaker qualification.


## Second simulator run analysis — 2026-12-01

The second run used the corrected 49-word BIO program. The progress log shows six runs: five batches of seven samples and one batch of five.

Raw GPIO counts:
- 2,555 BCLK rising edges and 2,555 BCLK falling edges.
- 40 WS low-to-high transitions and 40 WS high-to-low transitions.
- 170 DIN transitions in each direction.
- No GPIO state discontinuities.

Each seven-frame run emitted 447 BCLK periods instead of 448 (7 × 64). The final five-frame run emitted all 320 periods. Thus the configured 16-quantum run margin stopped each seven-frame batch one BCLK edge before completion. Five long LOW intervals (1,476–1,606 fclk cycles) occurred at those batch boundaries. The C kernel had not yet been shown to reach its complete-frame park instruction at every boundary; the old verifier correctly rejected mid-slot pauses, but its handling of same-cycle WS/BCLK changes was also too sensitive to text line order.

The experimental branch is revised:
- Increase the per-batch run margin from 16 to 32 quantum periods so the final bit and frame-end BCLK-low park can execute before the run stops.
- Group GPIO monitor transitions by simulator cycle, validating all old states first and applying same-cycle updates atomically before sampling WS/DIN at a BCLK rising edge.
- Require any FIFO pause to begin after a completed right slot (WS high at the preceding BCLK fall) and resume with WS low and DIN low.
- The verifier synthetic self-test now includes five safe batch gaps and deliberately reordered same-cycle WS/BCLK changes.

Rebuild the BIO C program, regenerate the config, run the simulator with stdout/stderr separate, run the verifier self-test, then run the real trace verifier. The prior trace remains a failure and is not a transmitter pass. Firmware remains unchanged.


## Initial I2S framing alignment correction — 2026-12-01

The user-provided edge sample showed:
- Edge 64: WS/LRCLK=LOW, DIN=0.
- Edge 65: WS/LRCLK=LOW, DIN=1.

This is consistent with edge 64 being the I2S one-bit delay and edge 65 being the sample MSB. The earlier verifier was classifying the low interval before edge 65 as a frame boundary, one rising edge too late. It now classifies the interval before rising edges 64, 128, ... as the stereo-frame boundary.

The trace also revealed startup WS was initialized LOW and therefore there was no initial HIGH-to-LOW channel transition before the first left-slot delay bit. The BIO probe now idles with WS HIGH, BCLK LOW, DIN LOW before the first FIFO sample, so the first left-slot transition can occur before its delay bit. The synthetic verifier test starts from the same idle state.

IMPORTANT: the uploaded run used a 103,968-cycle budget for each seven-frame chunk, which corresponds to the earlier +16 quantum margin. The generator was subsequently changed to +32 quantum periods (105,792 cycles at 700 MHz/6.144 MHz). Regenerate the config after pulling current branch changes. Rebuild because `main.c` changed. Then run synthetic verifier self-test and the actual simulator. Do not use the previous log as a current-build waveform result.


## Startup WS and frame-boundary verifier correction — 2026-12-01

The user inspected the earlier simulator trace and found that the first left slot began with WS already LOW. The TX program now initializes the three pins to BCLK LOW, DIN LOW and WS HIGH before consuming the first sample. This lets the first left-slot delay bit be preceded by the normal HIGH-to-LOW WS transition.

The verifier now treats the boundary interval as the LOW interval immediately before the first rising edge of the next stereo frame (rising edges 65, 129, ...), because each sample's emitted frame contains 64 rising edges. It checks that WS was HIGH before the frame-end BCLK park, and is LOW with DIN=0 at the next frame's first rising edge. WS is allowed to change during the LOW phase after BCLK has been parked; it need not change on the same timestamp as the BCLK falling edge.

The synthetic trace was updated to model the actual GPIO operation order: BCLK LOW, establish DIN and WS while LOW, then BCLK HIGH. It starts from WS HIGH and includes 39 frame boundaries and five FIFO refill gaps.

The user’s immediately preceding real-log verification failure was from a trace generated before the latest WS-high startup correction. Do not use that old trace to qualify the changed kernel. Pull the latest branch, rebuild `main.c`, regenerate the JSON config (which includes the +32 quantum run margin), run `verify_sim_log.py --self-test`, then produce a fresh simulator trace. No Xous firmware flash is authorized until the fresh simulation is accepted.


## Third simulator run analysis — 2026-12-01 (uploaded GPIO/progress logs)

The uploaded run completed all six configured simulator run windows:
- Five windows of 105,792 fclk cycles (seven sample words each).
- One final window of 76,608 fclk cycles (five sample words).
- Total run budget: 605,568 cycles.
- The BIO core returned a FIFO2 completion counter `0x00093a8e`; no trap/error line appears.
- Clock setup: requested 6.144 MHz, reported 6.14393 MHz (-11 ppm).
- BIO image loaded by the simulator: 48 words.

But the GPIO trace is **not a pass**:
- BCLK rising edges: 2,555; expected 2,560.
- BCLK falling edges: 2,555.
- WS transitions: 80; DIN transitions: 340.
- Five low-clock pauses at the five seven-sample batch boundaries: 3,304–3,428 fclk cycles (approximately 4.7–4.9 µs at 700 MHz).
- Ordinary BCLK high durations vary from 24 to 124 fclk cycles; low durations vary from 107 to 227 fclk cycles, in addition to the five multi-thousand-cycle refill pauses. Do not certify timing based on the median alone.

The run was launched after pulling the branch and generating the new configuration, but the transcript does not show the required C-source copy and BIO rebuild after the startup-WS change. The simulator log's 48-word load matches the prior documented binary build. The GPIO sequence also begins with BCLK activity and its first WS transition is `0 -> 1` after 31 BCLK rising edges; there is no recorded initial WS-high-to-low transition before the first left-slot delay bit. This is consistent with the stale pre-startup-fix binary being loaded. It cannot be conclusively proven from image word count alone, so record it as a likely stale-image cause.

Next action:
1. Copy the current branch's `simulator-tx/main.c` to `bio-sim/sw/i2s_tx/main.c`.
2. Rebuild using the active bio-sim venv: `python -m ziglang build -Dmodule=i2s_tx -Demit-listing=false`.
3. Confirm the output binary modification timestamp/hash changed after the latest C commit.
4. Regenerate the simulator config and rerun with stdout/stderr separated.
5. Re-evaluate the entire GPIO trace. Do not interpret completion token alone as successful framing or bit timing.

The real uploaded run is a completed simulation of an unconfirmed/likely stale image, not a validation of the current startup-WS correction. No Xous firmware was flashed.
