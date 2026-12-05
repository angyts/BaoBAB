# MAX98357A Rev. 16 conformance audit and release gate

**Status: AUDIT / HOLD — no new transmitter is declared compliant or ready to flash.**  
**Target:** MAX98357A on Dabao / Baochip-1x / Xous  
**Datasheet:** Analog Devices MAX98357A/MAX98357B, Rev. 16 (February 2026)  
**Purpose:** make the manufacturer's requirements explicit, separate verified facts from assumptions, and define the evidence required before the next firmware flash.

## 1. Decision

Do not make another transmitter rewrite by intuition. Do not treat a successful BIO FIFO completion, a simulator decode, or an internal GPIO capture as proof that the amplifier receives a conforming electrical waveform.

The next candidate must pass all source, simulator, waveform and physical-input gates in this document. Existing known-good diagnostics remain available as a comparison baseline.

The Linux `max98357a.c` driver is a codec/control driver: it declares formats/rates and optionally controls SD_MODE. It does not generate BCLK/LRCLK/DIN. Baochip BIO must generate the serial interface, so the Linux driver is a reference for control policy, not a drop-in transmitter implementation.

## 2. Exact device and mode

- Confirmed user-reported IC marking: **MAX98357A**.
- MAX98357A accepts **standard I2S**. MAX98357B is the left-justified variant.
- For I2S, the device samples DIN on the **rising edge of BCLK**.
- LRCLK low denotes left; LRCLK high denotes right.
- Standard I2S requires a one-BCLK delay between an LRCLK transition and the next word's MSB.
- No external MCLK is required.
- Do not use the MAX98357B left-justified waveform as a MAX98357A compatibility test.

Source: datasheet §§ Detailed Description, BCLK Polarity, LRCLK Polarity, I2S and Left Justified Mode; Figures 7 and 8.

## 3. Digital interface requirements

The candidate shall state and test one exact supported configuration. Initial reference configuration:

| Item | Reference choice | Requirement / rationale |
|---|---:|---|
| Protocol | Standard I2S | Required for MAX98357A |
| LRCLK | 16 kHz initially, or 48 kHz if deliberately selected | Datasheet-supported discrete rates: 8, 16, 32, 48, 88.2, 96 kHz |
| Slot width | 32 BCLKs per channel | Supported BCLK/LRCLK ratio |
| Stereo frame | 64 BCLKs | 64 × LRCLK |
| PCM | Signed 16-bit | Supported resolution |
| Sample alignment | MSB-first, in the upper 16 bits of the 32-bit slot | Must match Figure 8 exactly |
| Sampling edge | Rising BCLK | MAX98357A |
| LRCLK polarity | Low = left, high = right | MAX98357A |

Datasheet electrical/timing limits:

- BCLK must be 32, 48 or 64 times LRCLK.
- BCLK high pulse width: at least 15 ns.
- BCLK low pulse width: at least 15 ns.
- DIN setup and hold: at least 10 ns each.
- LRCLK setup and hold: at least 10 ns each.
- Digital input VIH: at least 1.3 V; VIL: at most 0.6 V.
- Supported LRCLK frequencies are discrete values listed above; do not assume every frequency between 8 and 96 kHz is supported.

The current 16 kHz / 64× test reports divider-derived BCLK ≈1.023 MHz and LRCLK ≈15.99 kHz. The 48 kHz receiver simulation reports ≈3.072 MHz and ≈47.99 kHz. Those are observations/calculations for particular tests, not a substitute for measuring the waveform at the amplifier input.

## 4. SD_MODE and GAIN_SLOT — current hardware facts

Datasheet Table 5 / Table 6 and § SD_MODE and Shutdown Operation:

- SD_MODE low: shutdown.
- SD_MODE directly driven high: left channel.
- SD_MODE pulled up through RSMALL: right channel.
- SD_MODE pulled up through RLARGE: left/2 + right/2.
- For 3.3 V VDDIO, RSMALL = 210.2 kΩ and RLARGE = 634 kΩ.
- A direct SD_MODE-to-VDD connection is a valid left-channel selection, subject to the datasheet absolute-maximum warning.
- If VDD is below 3.0 V while VDDIO is 3.3 V, datasheet guidance calls for approximately 2 kΩ series resistance to limit SD_MODE input current. Do not generalize direct connection to that supply condition.
- GAIN_SLOT floating selects nominal 9 dB gain.

Latest user-reported hardware state (2026-12-05):
- VIN-to-GND: 3.3 V.
- SD_MODE-to-GND: 3.3 V after the user soldered SD_MODE to VIN.
- GAIN_SLOT-to-GND: approximately 1.49 V (consistent with a floating input; nominal gain setting is 9 dB).
- Amplifier remains cool.
- No audible output at requested peaks 512, 4096 or 9096.
- User reports no DC voltage across speaker terminals; this is not a valid test of a switching differential Class-D output.

**Important history:** SD_MODE-to-VIN was tried earlier and did not produce sound. It must not be presented as a newly discovered guaranteed fix. The current 3.3 V measurement confirms the present static pin voltage, not amplifier operation.

## 5. Startup, steady-state and shutdown

For normal BCLK frequencies (not the special 256 kHz case), datasheet startup requirement:

1. Enable the amplifier (SD_MODE high).
2. Start BCLK.
3. Start LRCLK no later than one-half LRCLK period after BCLK starts.
4. LRCLK must complete a full cycle; do not present a partial LRCLK cycle.
5. During operation, keep BCLK and LRCLK switching continuously.
6. Do not remove/interrupt LRCLK while BCLK remains present. The datasheet warns this can cause unexpected output behaviour, including a large DC output voltage.
7. If clocks must stop, first drive SD_MODE low, then stop the clocks.
8. For the special BCLK = 256 kHz / LRCLK = 8 kHz mode only, apply all additional sequencing steps in datasheet § Startup (including the 10 µs wait). Do not incorrectly apply that special sequence as a universal requirement.

The implementation must explicitly document the start and stop edge sequence and test it. A BIO program that stops at an arbitrary point or leaves BCLK running after LRCLK stops is not acceptable.

## 6. Current BaoBAB implementation audit

The current repository source `component-tests/bio-audio/i2s_audio_kernel.rs` has several correct protocol-level intentions:

- PC8/BIO24 = DIN; PC10/BIO26 = LRCLK; PC11/BIO27 = BCLK.
- LRCLK low left / high right.
- One-BCLK I2S delay.
- 32 BCLKs per channel slot; 64 per stereo frame.
- 16-bit sample placed in the upper part of each slot and duplicated L/R.

However, the current serial bit path is not cycle-invariant:

- A data-dependent branch distinguishes zero and one bits.
- The one-bit and zero-bit paths execute different instruction counts.
- Sample shifting and loop control add instruction cycles between output changes.
- The Xous report calculates BCLK = quantum/2 and LRCLK = quantum/128, but those formulas omit ordinary BIO instructions between quantum waits. These are nominal divider-derived estimates, not measured output frequencies.

This is a confirmed source-level defect in timing determinism/reporting. It is **not proven to be the sole cause of silence**. At a nominal multi-megahertz clock, several BIO instruction cycles may still leave pulse widths above the 15 ns minimum. Actual high/low widths, setup/hold and jitter must be measured.

The separate autonomous diagnostic kernel currently in the user's local Xous checkout is not automatically the same source as BaoBAB's canonical streaming kernel. Keep their results and source revisions distinct. A physical BaoScope capture of 256 edges validates the captured GPIO pattern for that short test; it does not establish long-duration continuity or measure the amplifier pad.

## 7. Required BIO transmitter design constraints

The next candidate must:

1. Use a fixed-cycle bit cell for both DIN=0 and DIN=1. No data-dependent branch may change BCLK edge timing.
2. Establish DIN before the rising sampling edge and keep it stable after that edge for at least the datasheet setup/hold requirements.
3. Give BCLK high and low phases explicit, counted cycle budgets.
4. Include every BIO instruction cycle in the timing calculation; do not derive pin frequency from quantum waits alone.
5. Make LRCLK transitions occur at exact 32-BCLK slot boundaries.
6. Insert exactly one full BCLK period between LRCLK transition and the next word's MSB.
7. Ensure the sample's 16 MSBs occupy the intended positions of the 32-bit slot; unused bits must be explicitly defined.
8. Prepare/refill sample data without unbounded or data-dependent timing in the serial edge loop.
9. Define what happens on FIFO starvation. For this amplifier, clock continuity is important; a pause policy must not silently violate the datasheet's steady-state requirement. Prefer a bounded, deterministic underrun response and document its audible/clock consequences.
10. Start and stop BCLK/LRCLK in the datasheet-defined order, with a complete LRCLK cycle.
11. Report measured or instrumented pin rates separately from divider-derived nominal values.
12. Preserve BIO resource ownership and cleanup on every success/error path.

A phase-balanced/precomputed candidate already exists in `sim-artifacts/`, but previous review records explicitly say it was not yet validated, has an ABI mismatch with the existing Xous producer, and may introduce inter-frame gaps. It is not a drop-in replacement and must not be flashed without rebuilding and testing.

## 8. Mandatory simulator and waveform test gate

Run against the exact candidate binary and record its SHA-256. Do not widen tolerances to make a candidate pass.

Required patterns:
- all zero and all one;
- 0xAAAA and 0x5555;
- walking-one and walking-zero across all 16 sample bits;
- several deterministic pseudorandom samples;
- positive and negative PCM extrema within the selected safe test level;
- 440 Hz sine tone;
- multiple consecutive stereo frames;
- FIFO starvation and recovery;
- invalid frame counts and malformed configuration;
- startup and shutdown boundary cases.

For each case verify:
- exactly 32 BCLK periods per slot and 64 per stereo frame;
- left/right LRCLK polarity;
- exactly one-BCLK I2S delay;
- exact MSB-first PCM reconstruction;
- fixed-cycle BCLK high and low phases, independent of data;
- DIN setup/hold and LRCLK setup/hold;
- no unexpected partial frames;
- no unexplained inter-frame gap;
- correct FIFO completion/error signalling;
- bounded termination and resource cleanup.

**Gate: 100% of deterministic cases pass.** Preserve the failing 2026-12-01 45-case baseline (2/45 passed) as a regression record. Do not claim the old phase-balanced candidate passes; its review says no fresh simulator result was available.

Inspect FST waveforms for BCLK, LRCLK and DIN. Compare bit-by-bit with datasheet Figure 7/8. Simulation success is necessary but not sufficient.

## 9. Mandatory physical verification gate

The decisive instrument capture must be taken at the MAX98357A breakout input pads, not only at the Baochip GPIO source.

Capture simultaneously:
- BCLK;
- LRCLK;
- DIN;
- SD_MODE if a spare channel is available.

Verify:
- BCLK frequency and 64× LRCLK ratio;
- BCLK high and low pulse widths;
- DIN setup/hold around rising BCLK;
- LRCLK setup/hold;
- first BCLK/LRCLK startup relationship;
- one-bit I2S delay and left/right alignment;
- continuity during a sustained tone;
- correct stop sequence.

The current multimeter has no frequency mode. Its static readings (BCLK 0.01 V, LRCLK 3.26 V, DIN 3.26 V) cannot establish or refute a MHz waveform. BaoScope currently captures the BIO GPIO internally; it does not independently measure the electrical waveform at the amplifier input pad.

If no scope/logic analyser is available, state this limitation. Do not convert an internal GPIO capture into a claim of external pin-level electrical conformance.

## 10. Power, speaker and output-stage checks

- VDD operating range: 2.5–5.5 V.
- Datasheet recommends local 10 µF and 100 nF supply bypass capacitors.
- Speaker must connect between OUTP and OUTN. Neither output is ground.
- A DC multimeter reading across OUTP/OUTN is not a meaningful dynamic Class-D output test.
- Speaker DC resistance around 8–9 Ω is compatible with a nominal 8 Ω speaker but does not establish its power rating or inductance.
- Do not increase PCM amplitude further until the speaker rating and waveform are established.
- The user reports the amplifier remains cool; this is an observation, not proof that the output stage is enabled.
- If the I2S waveform is proven correct at the IC pins but there is still no audio, investigate the breakout schematic, SD_MODE threshold margin, supply behaviour, speaker connection/rating and amplifier output with suitable instrumentation or a known-good analogue source/test fixture.

## 11. Release checklist

A new candidate may be called **simulator-qualified** only when:
- [ ] Source reviewed against every relevant datasheet clause.
- [ ] BIO instruction paths cycle-counted.
- [ ] Exact candidate binary SHA-256 recorded.
- [ ] Official BIO errata checker passes.
- [ ] All deterministic simulator cases pass.
- [ ] PCM and frame decoder independently verifies the vectors.
- [ ] FST traces visually reviewed against datasheet Figures 7/8.
- [ ] Startup, underrun and shutdown cases pass.

A candidate may be called **hardware-qualified** only when:
- [ ] Simulator-qualified.
- [ ] Build succeeds in the user's actual Xous checkout.
- [ ] Linked symbols and exact binary are verified.
- [ ] Physical waveform measured at amplifier input pads.
- [ ] Electrical timing and startup requirements pass.
- [ ] Audible output confirmed with the documented speaker/load.
- [ ] No abnormal heating or supply droop.
- [ ] Resource cleanup and repeat playback tested.

Until these are checked, label the code experimental and do not describe it as "manufacturer-compliant" or "ready to flash."

## 12. Primary references

- Analog Devices, MAX98357A/MAX98357B datasheet, Rev. 16 (February 2026): https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf
- Datasheet §§ Electrical Characteristics, Pin Description, Detailed Description, SD_MODE and Shutdown Operation, Startup, I2S and Left Justified Mode; Tables 2, 3, 5, 6, 8; Figures 7 and 8.
- Linux ASoC codec driver supplied for this investigation: control/format reference only; it does not implement the serial bit clock/data generator.
- BaoBAB BIO audio source and regression records in this directory.
