# Porting the supplied MAX98357A Linux codec driver to Baochip/Xous

**Reference source:** user-supplied `max98357a.c` (182 lines, Linux ASoC codec driver)  
**Target:** MAX98357A, not MAX98357B  
**Status:** source-faithful port specification; no Xous implementation or hardware qualification is claimed yet.

## 1. Scope: what this manufacturer driver actually does

The supplied file identifies itself as the MAX98357A ALSA SoC Codec Driver. It does **not** generate BCLK, LRCLK or DIN and contains no I2S bit-serializer or clock-divider implementation. The Linux audio controller's DAI supplies the digital audio stream.

The codec driver provides:
- DAI playback capability declarations (PCM formats, rates and channel count);
- optional SD_MODE GPIO acquisition;
- optional SD_MODE startup delay;
- playback-trigger handling for SD_MODE;
- DAPM speaker/power-state integration;
- device matching and platform-driver registration.

Therefore a faithful Xous port must preserve these codec-control semantics. The BIO/Xous audio-controller transport is a separate component and must not be falsely described as code ported from this Linux codec driver.

## 2. Exact source behaviour to preserve

### 2.1 Private state

The Linux driver stores:
- `sdmode`: optional GPIO descriptor;
- `sdmode_delay`: optional unsigned millisecond delay, default 0;
- `sdmode_switch`: boolean-like state updated by DAPM events.

### 2.2 Probe

At platform probe:
1. Allocate private state.
2. Acquire optional GPIO named `sdmode` with initial output LOW (`GPIOD_OUT_LOW`).
3. If GPIO acquisition reports an error, fail probe with that error.
4. Read optional `sdmode-delay` as u32.
5. If absent/unreadable, set delay to 0.
6. Store private state and register the ASoC component and DAI.

The Xous port has no Linux device tree, platform_device, devm lifetime, ALSA component registration or GPIO descriptor. These are platform-framework differences, not reasons to change the device behaviour. Represent the optional SD_MODE control and delay explicitly in a Xous configuration/constructor. If a real controllable GPIO is supplied, initialise it LOW before enabling playback. If no GPIO is supplied, preserve the driver's optional-GPIO no-op behaviour.

### 2.3 Playback trigger

Preserve this exact state/action mapping:

| ALSA trigger | Driver action |
|---|---|
| START | wait configured delay; if DAPM enabled the switch, drive SD_MODE HIGH |
| RESUME | same as START |
| PAUSE_RELEASE | same as START |
| STOP | drive SD_MODE LOW |
| SUSPEND | drive SD_MODE LOW |
| PAUSE_PUSH | drive SD_MODE LOW |
| Other commands | no action |

Important details:
- If the optional SD_MODE GPIO is absent, the trigger handler returns immediately and does nothing.
- The delay occurs before the conditional HIGH write on start/resume/pause-release.
- The delay is in **milliseconds** (`mdelay`), not microseconds.
- STOP/SUSPEND/PAUSE_PUSH drive LOW directly; they do not wait for the configured startup delay.

### 2.4 DAPM state

The driver's DAPM event handler sets:
- `sdmode_switch = 1` on `SND_SOC_DAPM_POST_PMU`;
- `sdmode_switch = 0` on `SND_SOC_DAPM_POST_PMD`.

Its widgets/routes are:
- output widget `Speaker`;
- output driver `SD_MODE`, with post-power-up and post-power-down events;
- route `SD_MODE` from `HiFi Playback`;
- route `Speaker` from `SD_MODE`.

This means a START does not unconditionally drive SD_MODE high: it does so only when the optional GPIO exists **and** DAPM has marked the switch enabled. A source-faithful port must retain this gate.

Xous does not have ALSA DAPM. The port should expose explicit power-state methods/events with equivalent state transitions; it must not silently set `sdmode_switch = true` at all times.

### 2.5 DAI capability declaration

Preserve exactly the driver's advertised playback capabilities:

Formats:
- S16
- S24
- S32

Rates:
- 8000
- 16000
- 32000
- 44100
- 48000
- 88200
- 96000 Hz

Channels:
- minimum 1
- maximum 2

The source also sets `rate_min = 8000` and `rate_max = 96000`, but the explicit supported-rate bitmask remains the authoritative list of discrete advertised rates. Do not infer support for every integer rate in that range.

The Xous codec adapter should validate requests against these exact sets and reject unsupported formats/rates/channel counts before starting the transport.

## 3. Current board wiring and SD_MODE implications

Latest user-reported physical measurements (2026-12-05):
- MAX98357A VIN = 3.3 V.
- SD_MODE = 3.3 V after user soldered SD_MODE to VIN.
- GAIN_SLOT approximately 1.49 V with no external strap.
- No audible output has yet been obtained.
- Amplifier reported cool during test.

The user has physically tied SD_MODE to VIN. This selects the MAX98357A left channel per the datasheet. It also means Xous cannot drive SD_MODE LOW/HIGH independently while that solder bridge remains.

The supplied Linux driver explicitly supports an **optional** SD_MODE GPIO. When the GPIO is absent, `max98357a_daiops_trigger` returns immediately. Therefore the current fixed-high board strap can be represented by the driver-equivalent **no controllable SD_MODE GPIO** configuration: the external strap owns channel selection, and software does not attempt GPIO power control. This preserves the source's optional-GPIO semantics, but it does not provide software shutdown.

If software-controlled start/stop is required, the physical strap must be removed and SD_MODE routed to a controllable GPIO using the datasheet-compliant electrical arrangement. Do not drive a GPIO against the existing VIN solder bridge.

## 4. Proposed Xous port API (behavioural mapping, not yet implemented)

Keep the codec-control layer independent from the BIO I2S transport. A minimal safe interface should represent:

- `PcmFormat::{S16, S24, S32}`
- `SampleRate::{8000, 16000, 32000, 44100, 48000, 88200, 96000}`
- `Channels::{Mono, Stereo}`
- optional SD_MODE control (absent or a platform GPIO abstraction);
- `sdmode_delay_ms: u32`, default 0;
- DAPM-equivalent `speaker_powered: bool` state;
- trigger events corresponding to START/RESUME/PAUSE_RELEASE and STOP/SUSPEND/PAUSE_PUSH.

The port must preserve the ordering:
- start-family event: delay first, then drive HIGH only if GPIO exists and speaker_powered is true;
- stop-family event: drive LOW if GPIO exists;
- no GPIO: no GPIO action and no delay, matching the early return in the supplied source.

The transport should accept a validated PCM configuration, but must own BCLK/LRCLK/DIN generation separately. The supplied Linux codec file does not specify BIO instructions, clock divider programming, FIFO layout, or the I2S serial bit loop.

## 5. Conformance tests for the codec-control port

Before hardware use, unit-test:
1. All three PCM formats accepted.
2. All seven listed sample rates accepted.
3. Unsupported rates rejected (e.g. 11025, 22050, 24000).
4. Mono and stereo accepted; channel counts outside 1–2 rejected.
5. Missing optional SD_MODE GPIO causes trigger handling to be a no-op.
6. GPIO present: initial state LOW.
7. DAPM-equivalent power-up sets the switch state true.
8. START with switch true waits exactly configured milliseconds, then drives HIGH.
9. START with switch false waits the configured delay but does not drive HIGH (matching source ordering).
10. STOP/SUSPEND/PAUSE_PUSH drive LOW without startup delay.
11. DAPM power-down clears the switch state.
12. GPIO acquisition/configuration errors propagate rather than being ignored.

Use a mock GPIO and mock delay provider so ordering and state are deterministic. Tests should assert action sequences, not merely final pin state.

## 6. Explicitly out of scope for this codec-driver port

Do not attribute these behaviours to the supplied `max98357a.c`:
- BCLK frequency generation;
- LRCLK generation;
- DIN serialisation or I2S one-bit delay;
- sample bit ordering;
- BIO clock divider setup;
- BIO FIFO buffering/refill;
- underrun handling;
- amplifier analogue output-stage control beyond SD_MODE.

Those belong to the audio transport and hardware interface, and must be verified against the MAX98357A datasheet and the actual Baochip peripheral.

## 7. Licensing and provenance

The supplied Linux source declares SPDX `GPL-2.0-only` and includes Linux Foundation copyright notices. A literal or derivative code port must retain applicable copyright and SPDX notices and be reviewed for GPL-2.0-only distribution obligations. Prefer a clean-room behavioural reimplementation with explicit attribution and a clear licence decision if the BaoBAB repository has a different licence. Do not copy Linux kernel code into a differently licensed module without resolving this.

## 8. Release status

**Not implemented; not built; not hardware-qualified.**

The next coding step is to implement and unit-test the small Xous codec-control adapter against the exact state/action contract above. Only after that should it be integrated with the separate BIO transport. The existing BIO transmitter remains experimental and silent on the user's hardware; this codec-driver port does not by itself fix or validate the I2S waveform.
