# MAX98357A MicroPython-first electrical bring-up

**Purpose:** restart the MAX98357A investigation with basic pin-level electrical checks from the user's current Baochip MicroPython REPL, before another audio transmitter attempt or permanent soldering.

**Status:** procedure prepared; the steps below have not yet been run in the current MicroPython session.

## 1. What we know from the BaoBAB history

- The user's current blue V1.5 MicroPython e-paper configuration was physically demonstrated with `machine.Pin`, `Pin.cpu.PC0/PC2/PC3`, PB2/PB3/PB4 and `SoftSPI`. The exact known-good code is in `component-tests/epaper/micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md`.
- That e-paper configuration uses PC0, PC2, PC3, PB2, PB3 and PB4. The three candidate audio pins below are not part of that saved display configuration.
- Dabao physical pinout maps:
  - PC8 = physical header pin 7 = BIO24.
  - PC10 = physical header pin 5 = BIO26.
  - PC11 = physical header pin 4 = BIO27.
- Prior BaoBAB Xous BIO audio experiments used PC8/PC10/PC11 as DIN/LRCLK/BCLK respectively. GPIO pad readback and static high-voltage far-end wire checks passed, but the user heard no sound.
- The later source review found that the old BIO transmitter's reported BCLK/LRCLK figures were divider-derived estimates. Instruction paths inside each bit cell changed timing; reported frequencies were not measured or guaranteed. The old silent test therefore does not prove the MAX98357A is defective or that all audio wiring is correct.
- The direct UDMA I2S master signals are routed to PD10/PD11/PD12 in inspected SoC RTL and are not listed on the standard Dabao 40-pin header. The accessible-header experiment is therefore the BIO route, not a guessed UDMA pin route.

## 2. Proposed accessible signal pins — candidates for this MicroPython bench check

| Audio signal | Dabao pad | Physical header pin | BIO bit | MAX98357A input | Colour |
|---|---|---:|---:|---|---|
| I2S serial data out | PC8 | 7 | BIO24 | DIN | Green |
| I2S word/frame clock | PC10 | 5 | BIO26 | LRC | Blue |
| I2S bit clock | PC11 | 4 | BIO27 | BCLK | Blue |
| Common ground | GND | 3 or other confirmed GND | — | GND | Black |
| Amplifier supply | 3V3 initially | 36 | — | VIN | Red |

This is the candidate BIO GPIO wiring, not a claim that MicroPython can produce I2S on it or that a valid waveform has been achieved. The official Dabao pinout lists these pins and their BIO associations. Their alternate functions include QSPI-related functions; this plan assumes no QSPI/SD-card peripheral is using them concurrently.

## 3. MAX98357A requirements from the manufacturer

Primary source: [Analog Devices MAX98357A/MAX98357B datasheet, Rev 16](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf).

- Supply range: 2.5V to 5.5V. Dabao 3.3V is within the IC range, but board-level current margin must still be checked.
- MAX98357A consumes standard I2S format; the MAX98357B is left-justified. The observed board marking is MAX98357A.
- No MCLK is required.
- Supported LRCLK/sample rates include 8kHz to 96kHz.
- BCLK must be 32x, 48x or 64x LRCLK.
- I2S format requires a one-BCLK delay after the LRCLK transition before the new word's MSB.
- Datasheet timing specifies minimum BCLK high and low times of 15ns and digital input VIH of 1.3V minimum under the tabulated conditions.
- Speaker output is differential OUTP/OUTN. Neither terminal is GND.
- SD_MODE is shutdown and channel-selection control; preserve the breakout's existing resistor/strap arrangement. Do not infer its state only from the header name.
- Keep the user's 8.7-ohm DC speaker load at conservative output level; its power rating remains unknown.

For a 32-bit stereo slot:
- 8kHz LRCLK gives 512kHz BCLK.
- 48kHz LRCLK gives 3.072MHz BCLK.

A DMM in DC-voltage mode cannot validate these waveforms or their I2S alignment.

## 4. Stage A — harmless MicroPython GPIO output test (amplifier disconnected)

**Do this first.** Leave MAX98357A VIN disconnected and its DIN/LRC/BCLK wires disconnected from Dabao. Do not connect a powered Dabao output to an unpowered amplifier input.

Use DMM DC-voltage mode. Connect the DMM black probe to Dabao GND. Do not use resistance, continuity or current mode on a powered board.

Paste the following flat commands into the current Baochip MicroPython REPL:

```python
from machine import Pin

din = Pin(Pin.cpu.PC8, Pin.OUT, value=0)
lrc = Pin(Pin.cpu.PC10, Pin.OUT, value=0)
bclk = Pin(Pin.cpu.PC11, Pin.OUT, value=0)

print("Audio GPIO objects created")
print("All three outputs commanded LOW")
```

With the meter red probe on the relevant Dabao header pad, check:
- PC8 / physical pin 7: near 0V.
- PC10 / physical pin 5: near 0V.
- PC11 / physical pin 4: near 0V.

Then drive only one high at a time and measure that pad:

```python
din.value(1)
```
Expected: PC8 / pin 7 near 3.3V. Then:
```python
din.value(0)
lrc.value(1)
```
Expected: PC10 / pin 5 near 3.3V. Then:
```python
lrc.value(0)
bclk.value(1)
```
Expected: PC11 / pin 4 near 3.3V. Then:
```python
bclk.value(0)
```

At the end, all three outputs should be LOW. Record actual voltages and stop if any pin cannot reach both logic levels, reads unexpectedly high while commanded LOW, or behaves as if another peripheral owns it.

This test proves that the selected MicroPython GPIO can drive a static low/high at the Dabao header. It does not prove I2S timing.

## 5. Stage B — temporary harness continuity, all power OFF

After Stage A:
1. Set all three GPIO outputs LOW.
2. Disconnect USB/power from Dabao.
3. Keep MAX98357A VIN disconnected.
4. Use the DMM continuity/ohms mode to test each temporary signal wire from its Dabao-header end to the matching MAX98357A header pad:
   - PC8 physical pin 7 -> DIN.
   - PC10 physical pin 5 -> LRC.
   - PC11 physical pin 4 -> BCLK.
   - Dabao GND -> MAX98357A GND.
5. Check that none of the three signal wires is shorted to GND, VIN, or another signal wire.
6. Do not use powered pin toggling to drive the MAX98357A while its VIN is disconnected.

Do not solder permanently until the labels and continuity are confirmed. Short removable jumpers are acceptable for this stage if available; otherwise use carefully insulated temporary wires that cannot touch adjacent header pins.

## 6. Stage C — determine what this MicroPython firmware supports

The saved BaoBAB MicroPython evidence proves `machine.Pin`, `machine.SoftSPI` and `machine.I2C` support. It does not prove `machine.I2S` exists.

Probe exports without changing any hardware:

```python
import machine
print("I2S available:", hasattr(machine, "I2S"))
print("PWM available:", hasattr(machine, "PWM"))
print("machine exports:", dir(machine))
```

If `I2S available` is false, do not try to create a high-speed I2S stream with a Python `while` loop. An interpreted MicroPython pin-toggle loop is not a deterministic 512kHz or 3.072MHz I2S engine. Use the dedicated, deterministic BIO/Xous path after repairing and validating its waveform timing, or another hardware serial-audio peripheral that is physically accessible.

If `I2S available` is true, inspect this port's actual constructor signature and supported pins before attempting a stream. Do not assume the generic MicroPython I2S API maps to Baochip pins.

## 7. What a basic DMM can and cannot prove

A basic DMM can:
- Check DC logic LOW and HIGH (Stages A).
- Check ground continuity and wire mapping with all power off (Stage B).
- Potentially show a rough frequency if it has a frequency mode and the signal is within that meter's specified bandwidth.

A basic DMM cannot reliably establish:
- A 512kHz or 3.072MHz BCLK frequency unless its frequency input is rated for that signal.
- LRCLK/BCLK ratio, exact duty cycle, rise/fall time or jitter.
- The one-bit I2S data delay, DIN setup/hold time, or correct sample framing.
- That valid audio data reaches MAX98357A at the right edge.

A 50% clock might average around half the IO supply in DC mode, but an approximate 1.65V reading is not proof of a valid clock. A logic analyser or oscilloscope is needed for definitive waveform validation.

## 8. Activation gate — do not power the amplifier until ready

Do not connect VIN or run tone playback until:
1. PC8, PC10 and PC11 pass the static output test.
2. The harness passes power-off continuity and short checks.
3. The MicroPython firmware's I2S capability is established.
4. A real deterministic I2S source (hardware or BIO) is ready to drive DIN/LRC/BCLK with valid clocks, standard-I2S one-bit delay and a low-level test stream.
5. Speaker polarity/impedance path is confirmed across OUT+ and OUT−, with neither output grounded.
6. Amplifier VIN supply/current margin and SD_MODE strap are reviewed.

When the source is ready, connect GND and the three signal wires with power OFF; then power the amplifier from 3.3V. Start with a short, low-level test, not a continuously looping tone. Keep the GAIN strap unchanged initially. Stop if the module or speaker heats, distorts abnormally, or the rail droops.

## 9. Bench results — 2026-11-30

The builder reports that the DC voltage and continuity checks passed for the three candidate pins and temporary wiring. Exact numerical voltages were not supplied, so this log records pass/fail only and does not invent readings.

MicroPython output:

```text
DIN: 0
LRC: 0
BCLK: 0
...
bclk.value() -> 1
```

The user then probed the current firmware:

```text
I2S available: False
PWM available: True
```

The machine module exports I2C, PWM, Pin, RTC, SPI, SoftI2C, SoftSPI, WDT and other runtime functions, but no I2S class. This proves that this MicroPython build does not expose a native `machine.I2S` API. It does not rule out the SoC's separate UDMA I2S peripheral being driven by Xous firmware, nor does it provide an I2S stream from Python GPIO.

The static GPIO and continuity tests establish DC pin operation and wire continuity only. They do not establish I2S waveform timing or audio output.

## 11. MAX98357A power and speaker checks — 2026-12-01

Builder's current MicroPython/bench report:
- DIN, LRC and BCLK objects initialise as outputs and each reads back LOW when commanded LOW.
- `machine.I2S` is absent; `machine.PWM` is present.
- MAX98357A VIN-to-GND measured 3.3 V.
- SD_MODE-to-GND measured 0.27 V.
- Speaker resistance reported as 8.7 ohms.
- The user says the speaker is connected to OUT+ and OUT-; polarity has not yet been identified.

Interpretation from MAX98357A datasheet Table 5 (SD_MODE control):
- SD_MODE LOW below B0 is shutdown (B0 typical 0.16 V).
- Pull-up through R_LARGE, between B0 and B1 (B1 typical 0.77 V), selects (Left/2 + Right/2).
- Pull-up through R_SMALL, between B1 and B2 (B2 typical 1.4 V), selects Right.
- SD_MODE HIGH above B2 selects Left.

Therefore the measured 0.27 V is in the nominal (Left/2 + Right/2) mono-mix region, not shutdown. This is consistent with a breakout board's default SD_MODE pull-up arrangement. It does not prove valid I2S input or audio output.

The previous notes that described 0.27 V as a near-shutdown condition were incorrect. Use the manufacturer's Table 5 and typical trip points, while recognising the actual thresholds are comparator trip points with tolerances; the measured 0.27 V is comfortably above the typical shutdown point and below the typical first channel-select boundary.

The 3.3 V VIN is within the IC's specified 2.5–5.5 V supply range. The 8.7-ohm speaker DC resistance is compatible with a nominal 8-ohm speaker but does not establish its power rating. Do not infer output power from this resistance.

Because current MicroPython lacks native I2S, these checks establish supply and default channel selection only. A valid I2S stream is still required for audible playback. Do not attempt to generate I2S using an interpreted Python GPIO/PWM loop.

## 12. Acceptance record to fill

| Item | Result |
|---|---|
| Current MicroPython firmware/build | I2S absent; PWM present |
| PC8 / pin 7 LOW voltage | User reports passed; numeric voltage not recorded |
| PC8 / pin 7 HIGH voltage | User reports passed; numeric voltage not recorded |
| PC10 / pin 5 LOW voltage | User reports passed; numeric voltage not recorded |
| PC10 / pin 5 HIGH voltage | User reports passed; numeric voltage not recorded |
| PC11 / pin 4 LOW voltage | User reports passed; numeric voltage not recorded |
| PC11 / pin 4 HIGH voltage | User reports passed; numeric voltage not recorded |
| Signal-wire continuity (power off) | User reports passed |
| Cross-signal / rail shorts (power off) | User reports continuity checks passed; individual resistance readings not recorded |
| `machine.I2S` availability | **False** in current MicroPython firmware |
| `machine.PWM` availability | **True** in current MicroPython firmware |
| Measured BCLK/LRCLK/DIN waveform | Pending |
| Amplifier VIN | 3.3 V reported |
| SD_MODE | 0.27 V reported; nominal mono-mix mode |
| Speaker DC resistance | 8.7 ohms reported |
| Audible low-level test | Pending — valid I2S source still required |

Do not mark a waveform or audio test passed on the basis of a GPIO pad readback, static HIGH/LOW voltage or successful FIFO submission alone.
