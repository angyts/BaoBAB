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


## 23. Consolidated simulator evidence and full regression suite — 2026-12-01

### Latest uploaded run (build with 56-word BIO image)

The 2026-12-01 uploaded simulator log was analysed directly, not inferred from the verifier's first error. It records:
- BIO simulator configuration self-test PASS.
- BIO image loaded: 56 words.
- Requested quantum: 6.144 MHz; reported actual: 6.14393 MHz (-11 ppm).
- All six configured run windows completed: five × 105,792 fclk cycles and one × 76,608 cycles; total 605,568 cycles.
- Completion FIFO returned `0x00093a8d`; no BIO trap/error line.
- GPIO monitor recorded 5,112 BCLK transitions: 2,556 rising and 2,556 falling edges, versus 2,560 expected.
- 80 WS transitions and 340 DIN transitions.
- Five batch refill gaps of approximately 3,318–3,539 fclk cycles.
- The ordinary per-frame boundary interval was approximately 342–344 fclk cycles, longer than the normal bit-cell cadence.
- The initial BCLK rising edge appears at simulator cycle 1 while WS is still LOW; the first WS LOW-to-HIGH transition occurs later at cycle 7,113. Thus the intended initial WS-high condition was not observed ahead of the first clock edge.
- High pulse widths ranged from 20 to 116 fclk cycles; ordinary low widths were approximately 113–115 cycles, with extended frame/refill gaps. The median alone must not be used to qualify timing.

The user's verification error, `Invalid stereo-frame boundary (114 cycles): WS before park fall=0...`, is therefore not a mere parser issue. The trace shows a startup phase/alignment problem and repeated frame-boundary timing extension. The prior verifier synthetic trace passing only demonstrated that its own idealized fixture satisfied the expected protocol; it did not validate the kernel.

### Decisions

- Keep the work on `work/bio-audio-sim-first`; do not merge to BaoBAB main or integrate into Xous.
- Do not flash another firmware image and do not increase tone amplitude.
- Keep protocol correctness and FIFO starvation tests separate. First validate one complete, unstarved frame per simulation process; then run the 40-vector pattern matrix; then test deliberate FIFO starvation/resume; then run the 7-sample, peak-512 440 Hz PCM window. The seven-sample digital window is a signal-integrity test, not an audible-tone test.
- Invalid frame-count tests must verify the documented `0xBAD00001` sentinel for counts 0 and 65.
- A simulator pass does not certify board routing, physical pin waveform, MAX98357A mode or audible speaker output.

### New one-command test suite

- `test_suite.py`: host-only unit tests for pattern inventory, 32-bit slot encoding, I2S delay/padding, config chunk sizes and verifier rejection behaviour.
- `run_suite.py`: invokes Verilator in isolated simulator instances for each of the 40 single-frame vectors, a seven-frame low-level 440 Hz PCM window, a deliberate two-frame FIFO starvation/resume case, the full 40-pattern chunked stream, and invalid frame-count cases 0 and 65. It writes each case's config, stdout log and stderr progress log under `/tmp/baobab-i2s-suite`. It continues through the matrix after failures and exits nonzero if any case fails.
- The waveform verifier now accepts a pattern subset, counts both BCLK edges, requires BCLK to finish LOW, and checks that LRCLK was observed HIGH then LOW before the first BCLK rising edge. It retains strict data, framing and pulse-width checks.
- The current simulator trace is expected to fail one or more real waveform cases until the BIO kernel is corrected. The suite is intentionally diagnostic; it must not weaken acceptance criteria to manufacture a pass.

Run the host tests:

```sh
cd ~/Documents/Code/BaoBAB/component-tests/bio-audio/simulator-tx
python3 -m unittest -v test_suite
```

Run the complete simulator matrix from the bio-sim root after rebuilding the BIO image:

```sh
cd ~/Documents/Code/bio-sim
python3 ~/Documents/Code/BaoBAB/component-tests/bio-audio/simulator-tx/run_suite.py
```

For a local simulator alternative:

```sh
python3 ~/Documents/Code/BaoBAB/component-tests/bio-audio/simulator-tx/run_suite.py --simulator ./simulate
```

The test runner expects `sw/i2s_tx/i2s_tx.bin` to exist and will not build firmware or flash Dabao. Review all individual logs in `/tmp/baobab-i2s-suite`. The current kernel is not yet audio-qualified.


## 24. Timing-aware regression matrix refinement — 2026-12-01

The first all-tests runner used a seven-sample 440 Hz excerpt. This was expanded to a 64-sample, peak-512 PCM segment at 48 kHz, the current BIO probe's maximum accepted frame count. The 64 samples are fed in seven-word FIFO chunks (nine refill boundaries). This is a useful digital serializer/PCM payload test, not a complete 440 Hz period and not proof of audible output.

The verifier's timing rules were refined:
- Fractional-divider quantum periods are expected around 114 fclk cycles (700 MHz / 6.144 MHz), allowing +/-2 cycles per high or ordinary in-frame low pulse.
- A normal parked-low frame boundary is expected around two quantum periods (228 cycles), allowing +/-4 cycles.
- A true FIFO starvation/refill pause is counted only when the frame-boundary low interval exceeds the normal two-quantum boundary window, and it must remain <=20,000 fclk cycles.
- The regression runner asserts exact refill counts: 0 for each isolated frame vector, 9 for the 64-sample tone stream, 1 for the deliberate two-frame starvation test, and 5 for the 40-pattern chunked stream.
- Invalid frame counts 0 and 65 must return 0xBAD00001 and must not toggle BCLK.
- Startup LRCLK HIGH then LOW must be observed in strictly earlier simulator cycles than the first BCLK rising edge; same-cycle LRCLK/BCLK transitions do not satisfy setup ordering.

This prevents the verifier from confusing normal fractional divider jitter, a routine frame boundary, and a true FIFO starvation interval. The actual BIO kernel remains unqualified until all applicable simulator cases pass.


### Current all-in-one test count

The runner executes 45 independent simulator cases:
- 40 one-frame vector cases (no FIFO starvation).
- 1 64-frame 440 Hz, peak-512 PCM segment (nine expected seven-word FIFO refills).
- 1 deliberate two-frame FIFO starvation/resume case (one expected refill pause).
- 1 complete 40-vector chunked stream (five expected refills).
- 2 invalid frame-count cases (0 and 65), each requiring the `0xBAD00001` sentinel and no BCLK toggling.

Host-only test count is 10. These tests exercise the current TX probe and its simulator harness only. They are not evidence that the transmitter currently passes: the 2026-12-01 uploaded trace has 2,556 rather than 2,560 BCLK rising edges and fails startup framing. The next run should report the failing cases explicitly rather than being described as successful audio.


## 25. Full nominal 440 Hz PCM cycle and frame-count range — 2026-12-01

The one-period PCM test is now exactly 110 samples at 48 kHz, peak amplitude 512. At 440 Hz, one period is 48,000 / 440 ≈109.09 samples; 110 samples cover one nominal sine cycle. The current BIO probe's accepted frame-count range was increased from 64 to 128 so this vector fits in one BIO invocation. The runner feeds the 110 samples in seven-word FIFO batches: fifteen batches of seven and a final batch of five, with fifteen expected FIFO refill pauses.

Invalid frame-count coverage now tests 0 and 129 (just above MAX_FRAMES=128). The 64-frame maximum was not sufficient for a full nominal 440 Hz cycle.


The 2026-12-01 revision supersedes the earlier 64-sample/invalid-65 descriptions above: the current C probe accepts up to 128 frames, the tone vector is 110 samples, and the invalid upper-bound test is 129.


## 26. Test-suite log review — 2026-12-01

The uploaded `baobab-i2s-suite.zip` contained all 45 case logs and progress logs. Independent analysis found:

- The two invalid-frame-count cases (0 and 129) returned `0xBAD00001` and emitted no BCLK edges. These are the two passing cases reported in the user's 2/45 result.
- All 40 isolated single-frame pattern cases emitted exactly 64 BCLK rising and 64 falling edges. LRCLK startup was observed as LOW→HIGH→LOW before the first BCLK rising edge, and DIN/LRCLK sampled on all 64 rising edges exactly reconstructed the requested 16-bit sample in both 32-bit slots. The data/framing path therefore passed for these isolated cases.
- All 40 isolated pattern cases failed BCLK pulse timing: HIGH pulse widths ranged from 49 to 115 fclk cycles; LOW pulse widths ranged from 61 to 115 cycles. The anomaly positions were the same across all 40 sample patterns, indicating loop/scheduling latency rather than a sample-value-specific data error. A median of 114 cycles does not make these traces acceptable.
- The deliberate two-frame starvation case produced 128 rising and falling edges (both frames' edge counts), but its pulse timing remains subject to the same strict verifier and is not a pass.
- The 110-sample tone and 40-pattern chunked logs were generated with the first sample batch written **after** the BIO core's `start` command. In those logs, BCLK toggled at cycle 1 before the expected WS startup transitions. This was a test-harness ordering flaw: the single-frame and FIFO-starvation configs preload their data before `start`, and their startup sequence is correct. The streaming generator is corrected to preload its first sample batch before starting the BIO core.
- The 110-sample run produced 7,026/7,040 rising edges: its first seven-frame batch produced 448 edges, the next fourteen seven-frame batches produced 447 each, and the final five-frame batch produced 320. The 40-pattern run similarly produced 448 edges in its first seven-frame window, 447 in each of the next four windows, and 320 in the final five-frame window. The per-window budget is increased from 32 to 34 quantum periods (one additional full BCLK period) to cover the repeatable one-edge shortfall. This is a test-run budget correction, not a claim that the BIO serializer is fixed.
- The runner now writes `summary.json` in the output directory, so the case-by-case pass/fail result and first failure reason are retained alongside the individual logs.

### Engineering conclusion

The single-frame traces show data/framing can be correct when the sample is preloaded, but the bit-cell timing is not deterministic. The C loop performs loop-counter/sample-shift work between the HIGH GPIO update of one bit and the LOW update of the next bit. The existing compiler barrier only precomputes the current bit's LOW/HIGH GPIO words; it does not precompute the *next* bit before the current BCLK rising edge. The BIO kernel should be redesigned to pipeline the next DIN/WS value before raising BCLK, or use a fixed instruction schedule/explicit BIO assembly. Do not weaken the pulse-width acceptance criteria.

The streaming trace's missing initial LRCLK transition is attributed to the observed runner command order and will be checked again after preloading the first chunk before `start`. The 34-quantum run budget must also be re-evaluated against the fresh trace.

No physical firmware was flashed as part of this test run. The transmitter remains unqualified for audible playback.


## 27. Second full-suite ZIP forensic review — 2026-12-01

The uploaded `baobab-i2s-suite(1).zip` contains 45 per-case simulator logs/configs plus progress logs and a `summary.json`. The runner result is 2/45: only invalid frame counts 0 and 129 pass. The summary file itself has a literal backslash-n after the closing JSON object (not a newline); the runner was corrected to write valid JSON.

### Confirmed observations from the 40 isolated pattern logs

All 40 pattern cases produce exactly 64 BCLK rising and 64 falling edges. Independent decoding of the DIN bits on BCLK rising edges reconstructs the requested 16-bit sample in both WS-low and WS-high slots for all 40 patterns. Thus the isolated data order, 16-bit MSB-first payload, one-bit delay and zero padding are correct for this run.

Clock timing is the common failure:
- Each case shows the same distribution of BCLK edge-to-edge intervals.
- Most intervals are 112–115 fclk cycles, consistent with the fractional quantum around 114 cycles.
- Eleven anomalous intervals recur at the exact same edge positions in every vector. Their values are 50, 52, 49, 63, 101, 76, 87, 90, 74, 103 and 61 cycles (edge order). The first group consists of shortened HIGH pulses; later pairs include shortened HIGH/extended LOW phases.
- Because the positions are identical across all-zero, all-one, alternating, walking-bit and PRBS samples, the glitch is data-independent. It points to the per-bit/per-slot loop instruction scheduling and/or loop-boundary instruction path, not sample-dependent logic.
- The previous compiler barrier precomputed LOW/HIGH GPIO words for the current bit, but sample shifting, slot loops and loop branches still happened between clock transitions.

### Confirmed streaming/FIFO observations

- The 110-sample tone log has 7,025 BCLK rising/falling edges instead of 7,040; the 40-pattern chunked case has 2,556 instead of 2,560. Their initial seven-frame batch is complete, while subsequent batches are one clock short. The run budget margin was +32 in the config used for this run.
- At cycle 106,021 in both multi-batch traces, WS changes on the same timestamp as BCLK rises after a FIFO write. That is not acceptable I2S setup timing and the verifier correctly rejects it.
- The dedicated two-frame starvation log has 128 rising and 128 falling edges, but its clock timing still fails due to the same deterministic pulse-width anomalies.
- These logs distinguish (1) isolated data/framing correctness, (2) nonuniform clock scheduling, and (3) a separate host-simulator pause/refill/resume WS setup issue.

### Transmitter architecture change

The current branch's `main.c` has been replaced with a two-phase frame implementation:
1. While BCLK is parked LOW, read one sample from FIFO1 and prepare all 64 GPIO words in a 64-word local frame array.
2. Emit that array using one fixed 64-iteration loop with the same wait-LOW-wait-HIGH GPIO sequence for every bit. No sample shifting, slot-specific loop or data-dependent computation remains in the BCLK-critical loop.
3. Park BCLK LOW with WS HIGH after each complete frame before requesting the next sample.

The local frame array is 256 bytes. The upstream bio-sim `bio.h` initializes the BIO stack pointer at `0x1000`, and the BIO RAM model is 1K x 32-bit (4 KiB). The array is within that nominal address space, but the resulting assembly and stack frame must still be inspected after compilation. The new design has not yet been compiled locally by the user or verified in Verilator. Do not claim it fixes timing until a fresh build and trace prove it.

### Next experiment

The generator already has the +34 quantum-period run-window margin and preloads the first sample batch before BIO start. The runner's summary output has now been corrected to write valid JSON with a real newline.

Rebuild the current `main.c`, inspect generated `i2s_tx.rs` to confirm the output loop has a constant per-bit instruction schedule, run the host tests and complete suite, then inspect the new waveform. Pay special attention to:
- Whether the 11 recurring short pulses disappear.
- Whether all 64 clocks appear in every isolated frame.
- Whether LRCLK is stable before BCLK rises after each FIFO refill.
- Whether the +34 run window produces complete edge counts.
- Whether invalid-count sentinels still behave correctly.

No firmware was flashed. Digital audio output remains unqualified.
