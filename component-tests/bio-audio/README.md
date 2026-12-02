# BIO-powered I2S audio experiment (Xous / Dabao)

**Audio suite plan:** see [AUDIO_EXPERIMENT_SUITE.md](AUDIO_EXPERIMENT_SUITE.md) for the single-firmware multi-backend test design (BIO I2S, dedicated UDMA I2S, hardware PWM, BIO PWM and GPIO tone). Hardware-incompatible routes are reported as SKIP rather than incorrectly exercised.

**Status (updated 2026-12-01):** clock-only BIO test completed; GPIO pad readback passed 4/4; user reports all three static far-end line-hold voltage checks passed; BIO 440 Hz PCM/FIFO path completed and released resources, but user heard no audible sound at PCM amplitudes 512, 1024, 2048 and 4096. Dynamic I2S waveforms have not been measured. See [RESEARCH_SUMMARY.md](RESEARCH_SUMMARY.md) for the consolidated test ledger and architecture decisions.

## Unified multi-backend audio suite

The unified console command is implemented in `audiosuite_cmd.rs`. Install it once into the local Xous checkout (the existing BIO-I2S audio modules must already be installed):

```bash
cd ~/Documents/Code/BaoBAB
git pull

cd ~/Documents/Code/xous-core
python3 ~/Documents/Code/BaoBAB/component-tests/bio-audio/install_audiosuite.py "$PWD"
git diff --check
git status --short
git diff
cargo xtask dabao dabao-console
```

This makes one Xous image with the following command surface:

```text
audiosuite help
audiosuite status
audiosuite all
audiosuite bio-i2s
audiosuite udma-i2s
audiosuite pwm
audiosuite bio-pwm
audiosuite gpio-tone
```

`audiosuite all` makes one bounded attempt through the currently wired BIO-I2S / MAX98357A path, then reports every other backend. The output states `TRANSFER COMPLETE` when the BIO FIFO/kernel work completes; it explicitly does **not** label that as audible success. A human listening check and preferably a scope/logic-analyser capture are still required.

The other backends currently report `SKIP` with their precise prerequisite:
- UDMA-I2S: no Xous TX driver and dedicated master-pad header routing is unverified.
- Hardware PWM: requires a PB1 PWM output, RC low-pass and an analogue-input amplifier. It cannot drive the MAX98357A's digital DIN input.
- BIO-PWM: requires a validated BIO PWM generator, free output pin, filter and analogue amplifier.
- GPIO tone: requires a separate safe output and suitable piezo/amplifier; never connect a speaker directly to a GPIO.

**One firmware, one `audiosuite all` run; unavailable backends are not silently counted as passes.** This first command integration does not claim all five audio output engines are implemented. It provides the common CLI and a usable current-hardware BIO-I2S attempt while identifying which backend code and hardware support remain to be added.

## 1. Verified wiring

| MAX98357A | Dabao |
|---|---|
| VIN | 3V3 |
| GND | GND |
| DIN | PC8 / BIO24 |
| LRC | PC10 / BIO26 |
| BCLK | PC11 / BIO27 |
| GAIN | Leave open for initial bring-up |
| SD_MODE | Preserve the breakout's existing resistor network |
| OUT+ / OUT- | 8-ohm speaker across both outputs; neither side to GND |

PC9 / BIO25 was proposed first for DIN, but it is excluded from the Dabao console BIO loader allow-list. Use PC8 / BIO24 instead. Physical Dabao pinout: https://github.com/baochip/dabao/blob/main/docs/pinout/index.html

## 2. Clock-only test already passed

The user successfully ran:
```text
i2sclock start
i2sclock status
i2sclock stop
```

Reported divider-derived frequencies:
- BIO quantum: 3,070,175 Hz
- BCLK: 1,535,087 Hz
- LRCLK: 47,971 Hz
- stop: BIO core stopped and pins reported released

These values came from the configured BIO divider calculation, not an oscilloscope/logic-analyser measurement. This demonstrated BIO core start/stop and resource release, not valid audio data.

## 3. 440 Hz tone implementation

The new prototype attempts standard I2S with 32-bit channel slots carrying 16-bit PCM:
- Target BIO quantum: 6.144 MHz.
- Target BCLK: 3.072 MHz.
- Target LRCLK: 48 kHz.
- 32 BCLKs per channel slot; 64 BCLKs per stereo frame.
- Standard I2S one-BCLK delay after each LRCLK transition. This was added after the first attempt omitted it.
- 16-bit signed sample occupies the upper 16 data bits after the delay; remaining 15 slot bits are zero.
- 250 ms tone with 10 ms fade-in/out.
- 64-entry sine table, peak magnitude 512 / 32767 (about 1.6% full scale).
- Mono sample duplicated to left and right channels.
- FIFO1 streams the frame count and sample words to BIO; FIFO2 provides a completion token. The host preloads three stereo frames (7 words including count) before starting BIO to reduce startup starvation risk.
- TX FIFO timeout now reports the FIFO level observed at timeout.
- BIO stops sample output after a full stereo frame, drives the outputs low, signals completion, then remains in a quiet loop until host cleanup.
- Xous producer checks FIFO water level and has a bounded FIFO/completion timeout.
- Resource manager claims one BIO core, FIFO1, FIFO2 and pins 24, 26, 27.

Manufacturer datasheet: https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf

The MAX98357A supports standard I2S and 8–96 kHz sample rates. Its timing diagram requires a one-BCLK delay from LRCLK transition to the next word's MSB. The 32-bit slot target is selected to make the 16-bit sample alignment explicit and give a conventional 3.072 MHz BCLK at 48 kHz.

## 4. Source files

- `i2s_clock_kernel.rs`: clock-only BIO kernel, DIN low.
- `i2s_clock.rs`: clock-only Xous resource-managed wrapper.
- `i2s_audio_kernel.rs`: BIO I2S data transmitter, 32-bit channel slots.
- `i2s_audio.rs`: bounded 440 Hz PCM generator and BIO FIFO interface.
- `i2s_clock_cmd.rs`: console commands, including `i2sclock tone440`.
- `install_audio.py`: installer for audio API/kernel and updated command.

## 5. Install into local Xous checkout

First update BaoBAB:
```bash
cd ~/Documents/Code/BaoBAB
git pull
```

From the local `xous-core` directory:
```bash
python3 ~/Documents/Code/BaoBAB/component-tests/bio-audio/install_audio.py "$PWD"
git diff --check
git status --short
git diff
```

The installer refuses to overwrite existing audio source files or patch a source tree with unexpected module declarations.

Then compile:
```bash
cargo xtask dabao dabao-console
```

Do not flash until compiler output and the diff have been reviewed. This prototype has not yet been compiled in the user's local checkout.

## 6. First tone run — user hardware result

The user reported this console output after rebuilding and flashing the FIFO/register corrections:

```text
i2sclock status
STOPPED

i2sclock tone440
Played 440 Hz test tone: quantum=6140351 Hz, BCLK=3070175 Hz, LRCLK=47971 Hz, frames=11992, peak_sample=512.
BIO resources released.
```

Interpretation:
- The audio command completed instead of timing out.
- The producer successfully wrote all requested sample words.
- The BIO kernel reached its end-of-buffer path and delivered the completion token.
- Xous reported BIO resource cleanup complete.
- Calculated sample rate was 47,971 Hz; calculated BCLK was 3,070,175 Hz. These are divider-derived values, not physical measurements.
- The run establishes that the BIO/FIFO sample-transfer path completed. It does not alone prove that the MAX98357A produced audible output or that I2S waveforms were measured.

Audible sound check: user reports no sound. Amplifier VIN measured 3.3 V, SD_MODE-to-GND measured 1.5 V, and disconnected speaker DC resistance measured 8.6 ohms. The user's DIN jumper is confirmed on PC8. This points to a need for pin-level/waveform and amplifier-input diagnosis; successful FIFO completion alone is not audible-output proof.
Logic-analyser/oscilloscope validation: pending.

## 7. First playback precautions

Before running `i2sclock tone440`:
1. Verify DIN is connected to PC8 / BIO24, LRC to PC10 / BIO26, BCLK to PC11 / BIO27.
2. Confirm amplifier VIN is 3.3 V relative to amplifier GND and there is no supply short.
3. Speaker must connect only between OUT+ and OUT-. Never ground either output.
4. Keep GAIN open and preserve the breakout's SD_MODE resistor network.
5. Start with the committed bounded 250 ms tone only; do not loop or increase amplitude.
6. Stop if speaker output is unexpectedly loud/distorted, or if the amplifier/board heats, smells, or supply voltage droops.
7. Ideally use a logic analyser/oscilloscope to verify BCLK, LRCLK and DIN; divider readback is not a physical waveform measurement.

## 8. Limitations and known risks

- The original audio transmitter compiled and was flashed, but its first tone command failed with `Timeout(\"BIO TX FIFO did not drain\")`. The next revision adds a correct I2S delay bit, preloads three frames before BIO starts, corrects the sample MSB bit mask, and reports FIFO level on timeout. This revision has not yet been compiled or run.
- BIO FIFO underrun behavior during audio streaming has not been measured. The kernel waits at frame boundaries for sample words; host-side FIFO refill timing may cause clock pauses if the producer cannot keep up.
- The target quantum and actual frequencies must be checked on hardware. Console-reported BCLK/LRCLK values are divider-derived estimates, not measurements.
- No separate MCLK is required by MAX98357A.
- The first tone is a bring-up test, not a general-purpose PCM player.
- The exact breakout variant and its onboard GAIN/SD_MODE resistor network should be verified against its vendor schematic if the first test is silent.

## 8. Software pin readback audit

Xous's BIO instruction set defines:
- x21: read GPIO pad input state into x21.
- x22: set output bits selected by x26.
- x23: clear output bits selected by x26 using clear-on-zero semantics.
- x24: configure selected bits as outputs.

The new `i2s_pin_audit_kernel.rs` drives BIO24, BIO26 and BIO27 individually and reports four actual pad-input snapshots through BIO FIFO2:
1. All three outputs low -> expected 0x00000000.
2. DIN high only -> expected 0x01000000.
3. LRCLK high only -> expected 0x04000000.
4. BCLK high only -> expected 0x08000000.

`i2s_pin_audit.rs` reserves one BIO core, FIFO2 and pins 24/26/27 through Xous resource manager, reads all four snapshots with a 500 ms timeout, and releases resources. The console command is `i2sclock pintest`; expected output is four PASS lines.

Install the pin audit after the clock/audio modules:
```bash
python3 /path/to/BaoBAB/component-tests/bio-audio/install_pin_audit.py "$PWD"
git diff --check
git status --short
git diff
```

Then compile with `cargo xtask dabao dabao-console`. Inspect the diff and compiler output before flashing.

**Safety:** run the pin audit with MAX98357A VIN disconnected or its supply otherwise disabled. The audit deliberately generates short static logic-high levels on each audio signal pin; it is not an audio test. It checks BIO-to-pad output and readback, not the wire from the Dabao header to the amplifier input. A logic analyser or direct voltage test at the amplifier pad is needed to verify the external jumper path and signal waveform.

## 9. What this audit can and cannot prove

- PASS verifies the selected BIO bit controls the corresponding Dabao GPIO pad and that the pad input readback sees the expected level.
- FAIL points toward BIO output mask, pad mux/direction, or BIO kernel semantics.
- PASS does not prove that the breadboard jumper reaches the amplifier's DIN/BCLK/LRC pin.
- PASS does not prove 3.072 MHz BCLK timing, 48 kHz LRCLK framing, valid I2S data alignment, SD_MODE threshold margin, sufficient amplifier gain, or audible speaker output.
- After the pin audit, the next software test should drive a repetitive deterministic pattern on one pin at a time and compare it with a logic analyser / multimeter. A multimeter can show static levels but cannot validate MHz clocks.


## 10. User-reported silent-output diagnosis

User reports no audible sound after the command reported successful 440 Hz transmission. Additional measurements:
- MAX98357A VIN-to-GND: 3.3 V.
- SD_MODE-to-GND: 1.5 V (near the upper mode-selection threshold; exact board resistor network/threshold margin should be checked).
- Speaker disconnected resistance: 8.6 ohms, consistent with an 8-ohm nominal speaker.
- User confirms DIN jumper moved to PC8.

A new readback test was committed:
- `i2s_pin_audit_kernel.rs`: toggles the three BIO pins one at a time and uses BIO x21 to read the GPIO pad input state.
- `i2s_pin_audit.rs`: claims BIO core/FIFO2/pins using Xous resource management, reads four snapshots with a timeout and releases resources.
- `i2s_clock_cmd.rs`: exposes `i2sclock pintest`.
- `install_pin_audit.py`: installs the files and updates the command/module registry.

Expected pad readbacks:
| Snapshot | Expected |
|---|---:|
| all-low | 0x00000000 |
| DIN high (PC8/BIO24) | 0x01000000 |
| LRCLK high (PC10/BIO26) | 0x04000000 |
| BCLK high (PC11/BIO27) | 0x08000000 |

The test confirms BIO-to-pad output/readback. It does not test the external breadboard jumper continuity to the amplifier input, high-speed timing, I2S correctness at the IC pin, amplifier gain, or the SD_MODE threshold margin.

## 10. Staged tone amplitude control

The console tone command now accepts only four predefined peak PCM amplitudes:
```text
i2sclock tone440 512
i2sclock tone440 1024
i2sclock tone440 2048
i2sclock tone440 4096
```
Bare `i2sclock tone440` remains the default 512 level. The API rejects zero and values above 4096; the console also rejects values not in the four-step list.

| Step | Peak PCM magnitude | Percent of signed 16-bit positive full scale |
|---|---:|---:|
| 1 | 512 | 1.6% |
| 2 | 1,024 | 3.1% |
| 3 | 2,048 | 6.2% |
| 4 | 4,096 | 12.5% |

Each playback remains a 250 ms 440 Hz tone with 10 ms fades. The 4096 ceiling is a conservative software test limit, not a calibrated loudness or guaranteed speaker power limit. Actual output depends on amplifier gain, supply, breakout design and speaker; stop for harsh distortion, abnormal heating or supply droop. Do not infer that 100% PCM is safe for the 0.5 W speaker.

This change has been committed but not yet installed, compiled or flashed on the user's device.


## 11. External jumper line-hold diagnostic

The on-chip `i2sclock pintest` passed 4/4, proving the BIO signal masks and pad readback. It does not prove that each breadboard jumper reaches the MAX98357A input.

The new optional `i2sclock linehold` test holds one selected signal at a static logic HIGH while holding the other two LOW:
- `i2sclock linehold din` -> PC8 / BIO24 high.
- `i2sclock linehold lrclk` -> PC10 / BIO26 high.
- `i2sclock linehold bclk` -> PC11 / BIO27 high.
- `i2sclock linehold stop` -> stop BIO, unmap pins and release resources.

The BIO test is resource-managed and has no audio clocks. It is intended for a DMM continuity/voltage check at the far end of each jumper. The three module pins are input-only from the amplifier side; a steady high from Dabao is a normal logic level while VIN is powered.

Install after the existing audio and pintest support:
```bash
python3 /path/to/BaoBAB/component-tests/bio-audio/install_line_hold.py "$PWD"
git diff --check
git status --short
git diff
```
Build with `cargo xtask dabao dabao-console`, inspect the diff/compiler output, then flash.

Suggested test procedure:
1. Leave MAX98357A VIN powered at 3.3V and keep common GND connected. Keep the speaker connected as usual; no tone is being played.
2. Run `i2sclock linehold din`. Measure from the DIN signal at the amplifier-side header to amplifier GND. Expect close to 3.3V. Then run `i2sclock linehold stop`.
3. Repeat for `lrclk` and `bclk`, stopping after each test. Expect close to 3.3V at the corresponding amplifier-side input.
4. If an input does not read high, inspect that wire/jumper and its breadboard row; do not adjust firmware audio amplitude.
5. Do not use the DMM to infer a MHz clock; this diagnostic holds a static level only.

A successful far-end static voltage test proves continuity and DC level, not high-speed signal integrity. If all three pass and audio remains silent, the next decisive test is an oscilloscope/logic-analyser capture at the amplifier input pins (BCLK, LRCLK and DIN) during a tone. That validates actual waveform, frequency, timing and data framing.


## 12. External static-level test — user reports all pass

The user ran the `linehold` tests and reports that all three signal wires measured the expected HIGH voltage at the amplifier end:
- DIN / PC8 / BIO24: expected HIGH level observed.
- LRCLK / PC10 / BIO26: expected HIGH level observed.
- BCLK / PC11 / BIO27: expected HIGH level observed.

Together with the earlier BIO pad readback 4/4 PASS, this establishes:
1. BIO can drive the three selected pad outputs.
2. The selected pad-to-header jumper paths pass a static DC HIGH test.
3. The three external wires are not simply open or connected to an entirely different row.

It still does **not** verify dynamic waveforms, clock frequency, duty cycle, I2S framing at the amplifier pin, or the amplifier's analog output. Next decisive evidence is a logic-analyser/oscilloscope capture of BCLK, LRCLK and DIN during the 440 Hz command. A software-only BIO readback can add an internal dynamic self-check, but it cannot replace an external timing measurement.


## 13. Code review after all three far-end static voltages passed

The user reports that the static `linehold` measurements at the MAX98357A end of all three wires are correct. Combined with the BIO pad-readback test, DC pin mapping and continuity checks pass.

A source audit identified a software timing defect in the current `i2s_audio_kernel.rs`:
- The command reports `BCLK = actual_quantum_hz / 2` and `LRCLK = actual_quantum_hz / 128` as though each BCLK period were exactly two BIO quantum waits.
- The serializer does not actually place BCLK edges exactly two quantum waits apart. Between successive BCLK edges, the loop executes data-test instructions, conditional branches, data set/clear instructions, shifts, counter updates and a loop branch. Some paths have different instruction counts for 0 and 1 bits.
- Therefore the reported BCLK/LRCLK values are divider-derived estimates, **not measured or guaranteed output frequencies**. The bit-cell low time is not explicitly bounded to match the high time, and data-dependent branch paths may introduce clock duty-cycle/jitter variation.
- Successful FIFO completion proves that BIO consumed the supplied words and reached the completion path; it does not validate that the resulting clock waveform meets the MAX98357A timing requirements.

This is a credible software-side explanation for silence. Do not increase the tone amplitude further. The next firmware revision should redesign the serial bit-cell timing so every bit has a deterministic, balanced BCLK high/low period, with data prepared outside the timing-critical edge sequence. The host must report only a calculated target until a physical timing measurement is available.

MAX98357A Rev. 16 (February 2026) specifies 10 ns setup and 10 ns hold for DIN and LRCLK relative to BCLK (electrical characteristics). It accepts I2S, with a one-BCLK delay after LRCLK transition; BCLK is sampled on rising edge and LRCLK low indicates left channel. It supports 8–96 kHz, with specifically enumerated LRCLK frequencies including 48 kHz. See:
- https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf
- Table 5 / Figure 4: SD_MODE channel/shutdown selection and B0/B1/B2 thresholds.
- Figure 8: 32-bit I2S resolution timing.

SD_MODE measured at 1.5 V is **not shutdown** (B0 max 0.355 V), but it is at the B2 maximum comparator threshold (B2 min 1.245 V, typ 1.4 V, max 1.5 V). The selected channel mode is therefore not guaranteed by that measurement alone. Since the current tone duplicates identical samples to both L/R slots, channel selection alone should not explain silence; nevertheless, SD_MODE should be given a clear margin above B2 or set to a deliberate supported selection after checking the exact breakout circuit.

Recommended next validation:
1. Rewrite the BIO serializer to generate a deterministic bit cell with symmetric BCLK high and low intervals and balanced 0/1 paths; keep DIN stable before the BCLK rising edge.
2. Add a short dynamic pad-readback self-test (x21) that checks BCLK and LRCLK transitions and bit counts at the pad; this is an on-chip internal check, not a substitute for scope/logic-analyser capture.
3. Once available, capture BCLK, LRCLK, DIN at the MAX98357A inputs and check 3.072 MHz BCLK (for 48 kHz, 32-bit/channel slots), 48 kHz LRCLK, one-bit I2S delay, 32 BCLKs per channel, and DIN setup/hold.
4. Only after waveform validation, re-test the amplifier at a low fixed amplitude.


## Engineering research

Additional comparative research on Baochip BIO examples, RP2040 PIO I2S implementations, current transmitter timing, MAX98357A requirements, and the four-terminal speaker observation is documented in [ENGINEERING_RESEARCH.md](ENGINEERING_RESEARCH.md). The research distinguishes confirmed facts from hypotheses and recommended next tests.


## 14. Consolidated current status

The full test ledger, interpretation and decisions are maintained in [RESEARCH_SUMMARY.md](RESEARCH_SUMMARY.md). Additional comparative material:
- [ENGINEERING_RESEARCH.md](ENGINEERING_RESEARCH.md): BIO examples from Armstrong Subero, RP2040 PIO timing design, BIO serializer timing audit, speaker terminals and MAX98357A.
- [UDMA_I2S_AND_PWM_AUDIO_RESEARCH.md](UDMA_I2S_AND_PWM_AUDIO_RESEARCH.md): UDMA I2S RTL, register map, current Xous HAL status, physical pinout cross-check and Armstrong's PWM analogue-output approach.

The user's reports establish that the static wiring and BIO FIFO transfer work, but do not establish valid I2S waveforms or successful amplifier output. No more amplitude increase is recommended until the live signals are measured.



## 15. Reconstructed Xous integration and successful build — 2026-12-01

The audio experiment was integrated into a clean linked worktree at `~/Documents/Code/xous-recovery`, while the original `xous-core` checkout (which contained uncommitted e-paper, haptic and BIO experiments) was preserved untouched.

The BaoBAB component-test sources were taken from `angyts/BaoBAB` commit `674c935`. The first clock installer copied the newer shared command dispatcher, which already contained command arms for `tone440`, `pintest` and `linehold`. The older `install_audio.py` then refused to proceed because it expected the old clock-only command file. No existing command file was overwritten. The remaining six source files were copied into `libs/bio-lib/src/` and the six module declarations were added to `libs/bio-lib/src/lib.rs`.

Final BIO module registration:

```rust
pub mod i2s_clock_kernel;
pub mod i2s_clock;
pub mod i2s_audio_kernel;
pub mod i2s_audio;
pub mod i2s_pin_audit_kernel;
pub mod i2s_pin_audit;
pub mod i2s_line_hold_kernel;
pub mod i2s_line_hold;
```

The command dispatcher imports and calls `I2sTone`, `I2sPinAudit` and `I2sLineHold`. `git diff --check` passed before compilation.

The initial `cargo xtask dabao dabao-console` compiled the BIO library, console and kernel but failed during packaging because of the misplaced `SVD_PATH` manifest described in the getting-started guide. After copying the generated manifest to the path expected by this xtask revision, the same command completed:
- Xous services compiled.
- Loader compiled and was signed.
- Detached Dabao console app was created and signed.
- Xous kernel + services image was assembled and signed.
- All three UF2 files were created.

Recorded image identities for that exact build:

| Image | SHA-256 |
|---|---|
| `loader.uf2` | `f0460c2c58a549d49f6b4ab1c9d6eeb504b61d4782780197c4076e1826bb294e` |
| `xous.uf2` | `7794b0273801515b0985520f0416af7159fd7114be0d44936f3be3e8ef95b86c` |
| `apps.uf2` | `2af2842b5c705253ae4d8f533501670cdcafcfb35242fa836e584f0866c8987e` |

The files were identified by macOS `file` as UF2 firmware images with family ID `0xa7d76373`; the reported start addresses were loader `0x60060000`, Xous `0x6009fd00` and apps `0x602ffd00`.

**Build success is not hardware validation.** At the time of this record, these new images had not yet been flashed and the new command set had not been exercised on the Dabao. The existing audio evidence still shows that static GPIO and far-end line-hold tests passed, while a correct dynamic I2S waveform and audible output remain unverified.

For the human-readable Boot1 update-mode button sequence, image transfer order, checksums and recovery precautions, see the [getting-started-baochip main README](https://github.com/angyts/getting-started-baochip#flashing-a-rebuilt-dabao-xous-firmware-human-readable-procedure).


## 16. Boot1 UF2 transfer method — macOS mass-storage hang and serial alternative

During the 2026-12-01 reconstruction session, copying `loader.uf2` to `/Volumes/BAOCHIP/` using macOS `cp` hung. A second `ls /Volumes/BAOCHIP` and `system_profiler SPUSBDataType` also blocked while the device remained connected. Unplugging Dabao released the host terminal processes. Boot1 serial console remained available after re-entering update mode; the audit and Boot1 prompt worked. The same hang recurred on a second `cp loader.uf2` attempt. No evidence shows that any complete UF2 block was accepted from those mass-storage attempts; treat the mass-storage transfer as failed/incomplete.

Source inspection of the exact Xous checkout (`bcfdca404`) found a purpose-built serial transfer tool at `bao1x-boot/uf2send.py`. It:
- Reads a UF2 file as 512-byte records.
- Checks UF2 magic fields and extracts target address, payload size and block index.
- Base64-encodes each record and sends `uf2 <base64>` over the Boot1 serial REPL.
- Waits for the matching `Wrote <size> to <address>` acknowledgement.
- Retries each block (default three attempts) and stops after a configured failure threshold.
- Uses 1,000,000 baud by default and depends on `pyserial` and `progressbar2`.

The Boot1 REPL at `bao1x-boot/boot1/src/repl.rs` implements the matching `uf2 [base64 data]` command; it decodes the record, checks the UF2 family and allowed address range, writes the payload through the RRAM driver, and prints the byte count/address acknowledgement. The USB mass-storage handler also recognizes UF2 records from 512-byte block writes, so mass storage is a supported Boot1 path in source; the problem observed here is specifically the macOS mass-storage interaction, not proof the protocol is unsupported.

Recommended next attempt is the serial sender, one image at a time, while Boot1 is at its serial REPL and no terminal application has the serial port open:

```sh
python3 -m pip install pyserial progressbar2
python3 bao1x-boot/uf2send.py --list-ports
python3 bao1x-boot/uf2send.py -p /dev/cu.usbmodemHKCZN01 target/riscv32imac-unknown-xous-elf/release/loader.uf2
python3 bao1x-boot/uf2send.py -p /dev/cu.usbmodemHKCZN01 target/riscv32imac-unknown-xous-elf/release/xous.uf2
python3 bao1x-boot/uf2send.py -p /dev/cu.usbmodemHKCZN01 target/riscv32imac-unknown-xous-elf/release/apps.uf2
```

Replace the serial port with the current Boot1 port. Do not run `tio`/screen simultaneously on that port. Wait for the sender's all-blocks-success message before sending the next image. **This serial transfer method has not yet been run in the user's session**; it is the source-supported next method to try, not a claimed successful flash.

References:
- [Boot1 UF2 sender](https://github.com/betrusted-io/xous-core/blob/bcfdca404/bao1x-boot/uf2send.py)
- [Boot1 REPL UF2 command](https://github.com/betrusted-io/xous-core/blob/bcfdca404/bao1x-boot/boot1/src/repl.rs)
- [Boot1 USB mass-storage UF2 handler](https://github.com/betrusted-io/xous-core/blob/bcfdca404/bao1x-boot/boot1/src/platform/bao1x/usb/handlers.rs)


## 17. Post-flash runtime verification — 2026-12-01

All three serial UF2 transfers completed with every block acknowledged and zero retries. The device was then booted from Boot1 and re-enumerated on macOS as `/dev/cu.usbmodemHKCZN03`.

The Xous console reported:

```text
Commands: echo, ver, trng, i2cdetect, i2sclock, test, usb, ws2812, touch

Xous version: v0.10.1-0-gbcfdca404
Tue, 1 Dec 2026 11:52:07 +0630

[console] i2sclock status
STOPPED
```

This confirms:
- The newly transferred Xous image booted successfully.
- The rebuilt BaoBAB console application is running.
- The `i2sclock` command is registered and responds.
- BIO I2S resources are idle at the time of the status query.

The static pin audit passed 4/4; the clock-only lifecycle test then passed start/status/stop/final-status. See sections 18 and 19 below. The reported clock rates are divider-derived estimates, not physical measurements.


## 18. Post-flash BIO pin readback audit — 2026-12-01

After the new firmware booted, the user ran `i2sclock pintest` from the BaoBAB Xous console. All four snapshots matched the expected values:

```text
[console] i2sclock pintest

all-low: readback=0x00000000, expected=0x00000000 PASS
DIN-high: readback=0x01000000, expected=0x01000000 PASS
LRCLK-high: readback=0x04000000, expected=0x04000000 PASS
BCLK-high: readback=0x08000000, expected=0x08000000 PASS

Pin readback audit: 4/4 PASS
```

This confirms the current Xous BIO test can drive the selected BIO24/PC8, BIO26/PC10 and BIO27/PC11 outputs and read back the expected pad states. It does not verify the external jumper path (the earlier static far-end line-hold checks are separately user-reported), dynamic BCLK/LRCLK frequency, duty cycle, I2S framing, DIN setup/hold, or amplifier output.

Next stage: run the clock-only BIO test and verify its start/status/stop and resource cleanup. Do not infer valid audio or audible output from this static pin audit alone.


## 19. Post-flash BIO clock-only lifecycle test — 2026-12-01

After the 4/4 static pin readback audit, the user ran the clock-only test from the Xous console:

```text
[console] i2sclock start
BIO clock test running: quantum=3070175 Hz, BCLK=1535087 Hz, LRCLK=47971 Hz; DIN held low.

[console] i2sclock status
RUNNING: quantum=3070175 Hz, BCLK=1535087 Hz, LRCLK=47971 Hz; DIN low.

[console] i2sclock stop
BIO clock test stopped; pins released.

[console] i2sclock status
STOPPED
```

Result: start, running-state query, stop and final stopped-state query all behaved as expected. The driver reported that pins were released after stopping.

The reported values (quantum 3,070,175 Hz; BCLK 1,535,087 Hz; LRCLK 47,971 Hz) are calculated from the configured divider/clock model. They are **not** measurements from a frequency counter, oscilloscope or logic analyser and do not prove the actual output frequency, duty cycle or I2S timing.

This test demonstrates the BIO clock test's Xous lifecycle and resource cleanup. It does not prove a valid DIN data stream or audible MAX98357A output.

Next: before enabling tone playback, reconfirm the amplifier supply/SD_MODE wiring and speaker is connected only across OUT+ and OUT-. Then use the already bounded low-amplitude 250 ms `i2sclock tone440 512` test. Do not increase amplitude if silent; the next meaningful diagnostic for silence is dynamic waveform capture at the amplifier input pins.


## 20. Post-flash low-level 440 Hz playback attempt — 2026-12-01

After the BIO pin audit (4/4) and clock-only lifecycle test passed, the user ran:

```text
[console] i2sclock tone440 512

Played 440 Hz tone: peak=512 / 32767 (1.5%), quantum=6140351 Hz, BCLK=3070175 Hz, LRCLK=47971 Hz, frames=11992.

BIO resources released.
```

The command completed and reported BIO resource cleanup. The user could not confidently hear the tone and noted that the surrounding environment was noisy.

Interpretation:
- This demonstrates that the Xous tone command completed its producer/kernel path and reported resource release.
- It does **not** demonstrate audible amplifier output.
- At 512/32767 (about 1.56% of full scale) and a 250 ms duration, a quiet output could be masked by ambient noise; this is only one possible explanation, not a diagnosis.
- The printed clock rates are divider/instruction-derived estimates, not physical measurements.
- The earlier source audit identified non-uniform, data-dependent instruction timing in the BIO serializer. Therefore valid BCLK pulse widths, duty cycle and DIN setup/hold at the MAX98357A input remain unverified.

**Do not increase the PCM amplitude or repeatedly run louder tones yet.** The next decisive test is to capture BCLK, LRCLK and DIN at the MAX98357A input pins during playback with an oscilloscope or logic analyser. Verify the actual clock frequency, duty cycle, 32-bit channel slots, I2S one-bit data delay, and stable DIN around the sampling edge. If no analyser is available, the current multimeter can only check static levels and cannot validate MHz I2S timing. A quiet-room listening check at the same low amplitude may help distinguish masking by ambient noise, but a negative result still cannot distinguish software timing from amplifier configuration or speaker problems.


## 21. Quiet-environment repeat — still no audible output (2026-12-01)

The user repeated the bounded `i2sclock tone440 512` attempt and still could not hear sound. This follows the previously recorded successful software completion and resource release. Audible output remains **not working / not confirmed**; do not attribute the silence solely to ambient noise.

The current transmitter source (`i2s_audio_kernel.rs`) contains data-dependent control flow inside each serial bit cell:

- `and` + `beq` followed by either the one-bit path (`mv x22`; `j`) or zero-bit path (`mv x23`).
- Both paths then proceed to the BCLK rising edge, but they have different instruction counts.
- Consequently, the time from one BCLK edge to the next is data-dependent; the serializer does not establish a fixed, balanced bit period.
- The reported BCLK/LRCLK are calculated from the target quantum/divider and must not be treated as measured frequencies.

The MAX98357A samples serial data on the BCLK rising edge and requires standard I2S framing, including a one-BCLK delay after the LRCLK transition. A completed FIFO transfer is not proof that these electrical timing requirements are met. See the Analog Devices datasheet: https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf

**Decision:** no further amplitude increases or repeated playback attempts until the serializer timing is corrected and/or the live signals are captured with a logic analyser/oscilloscope. A multimeter cannot validate MHz BCLK pulse widths or DIN setup/hold. Before future playback, remeasure SD_MODE to amplifier GND because earlier reported SD_MODE readings in the session were inconsistent (0.27 V and 1.5 V); determine the board's actual state against the breakout schematic/datasheet rather than guessing.


## 22. Community BIO I2S reference and revised one-flash diagnostic plan — 2026-12-01

The user shared a 26 November discussion:
- Armstrong Subero described PWM + low-pass + analogue-input amplifier as the simplest inexpensive audio-out path for basic beeps, tones, voice prompts and game sounds.
- Bunnie clarified that dedicated UDMA I2S is not pinned out in the Baochip package, but BIO can place I2S signals on suitable Port B/Port C pins. Reference: https://github.com/baochip/bio-sim/tree/main/sw/i2s.

The linked bio-sim I2S example was inspected: `sw/i2s/main.c` configures WS and SCK as outputs but SD as an input, samples SD through x21, and pushes captured data to FIFO0. `clients/i2s.py` describes its external peer as an I2S microphone. It is an RX/master-clock example, not a drop-in TX/speaker driver. It is valuable for I2S framing, clocking, simulation and BIO API patterns. MAX98357A playback requires BIO to output BCLK, LRCLK/WS and DIN/SD.

### Revised architecture
Keep the existing MAX98357A and BIO I2S route; do not abandon it because dedicated UDMA I2S pads are unavailable. The current PC8/PC10/PC11 wiring is on Port C and remains the working BIO pin assignment. PWM + RC is a valid simpler alternative only with an analogue-input amplifier; filtered PWM must not be connected to the MAX98357A's digital DIN.

### Required simulator-first workflow
Before compiling the next Xous firmware:
1. Implement the BIO TX kernel and test it in https://github.com/baochip/bio-sim.
2. Simulate zero, ones, 0x55, 0xAA, walking-one, walking-zero and PRBS patterns.
3. Check bit-cell instruction-cycle invariance, BCLK high/low symmetry, LRCLK framing, 1-bit I2S delay, MSB-first order, 32-bit slots and 64 clocks/stereo frame.
4. Reconstruct captured DIN bits and assert exact input/output sample equality in a host-side test.
5. Run the BIO erratum checker against the generated assembly.

Only once simulation passes should the kernel be integrated into BaoBAB. Then perform one Xous build/flash containing `i2sdiag` commands for pins, clocks, deterministic patterns, internal timing/pad diagnostics, conservative bounded tones, selftest and report. Every on-device test must have bounded FIFO operations/timeouts and guaranteed BIO stop, deinit, IO pin clear and resource release.

Simulator and internal pad checks cannot certify the physical waveform at the amplifier or prove speaker output. Do not add automatic loudness sweeps; retain conservative bounds until the signal path is validated.


## 23. Streaming BIO transmitter candidate — 2026-12-02

A second implementation was developed after rejecting the frame-precompute candidate:
the frame-precompute loop gave stable in-frame intervals but inserted a 2,735-cycle
gap between frames. The streaming candidate computes each DIN bit in its serial
loop, with a fixed instruction path for zero and one data values.

The candidate consumes the same host FIFO1 format used by `i2s_audio.rs`:

```text
frame_count
left_sample_0
right_sample_0
left_sample_1
right_sample_1
...
```

The 188-byte executable payload has SHA-256
`bb7ce65686423efa951457368e0bda5a50f43a57f4d973f23054d077c587360f`.
Its local instruction-level suite was rerun on 2026-12-02:
- C++ RV32IMC/BIO test suite: 49/49.
- Python FIFO starvation/refill/resume: 1/1.
- Combined: 50/50.

The two-second stream comprises 95,942 stereo frames at 47,971 frames/s.
The model reconstructed all 6,140,288 BCLK rising edges and reported 113–114
modelled core cycles per half-edge, including frame boundaries, with no sample
or LRCLK mismatches.

**Qualification boundary:** these are instruction-level model results, not
Baochip Verilator RTL results, Xous target build results, external pin
measurements or audible hardware verification. The candidate must not be flashed
until its actual Xous `bio_code!` payload has been compared byte-for-byte with
the reference payload and the full RTL gate has been completed.

See:
- [STREAMING_CANDIDATE_2026-12-02.md](STREAMING_CANDIDATE_2026-12-02.md)
- [NEXT_GATE_2026-12-02.md](NEXT_GATE_2026-12-02.md)
- [Simulator suite README](sim-artifacts/streaming-candidate-2026-12-02/TEST_SUITE_README.md)
- [Candidate status](sim-artifacts/streaming-candidate-2026-12-02/STATUS.md)
- [Archived simulator sources, fixtures and results](sim-artifacts/streaming-candidate-2026-12-02/bio-i2s-test-suite.tar.xz)
