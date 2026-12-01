# BaoBAB combined audio experiment suite

**Date:** 2026-12-01  
**Goal:** one Xous firmware build containing all plausible Baochip-1x audio-output backends, selected or batch-run from one console command. Avoid rebuilding firmware for every backend experiment.

## User-facing command design

Add one console namespace:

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

`audiosuite all` runs every backend that is compiled and whose hardware route is marked available. It prints a compact per-backend PASS / FAIL / SKIP table and always continues to the next backend after a recoverable failure. Backend resource cleanup is mandatory before starting the next one.

A backend marked SKIP is not a test failure. It must include the concrete missing prerequisite (e.g. UDMA pad not routed to a header, or analogue amplifier not connected).

## All output options to include

| Backend | Output technology | Existing MAX98357A? | Hardware prerequisites | Implementation state |
|---|---|---:|---|---|
| `bio-i2s` | BIO-generated BCLK/LRCLK/DIN | Yes | Existing PC8/PC10/PC11 wiring | Existing experimental Xous implementation; does not yet produce audible sound |
| `udma-i2s` | Dedicated I2S master + uDMA TX | Yes | Dedicated I2S master pads must be physically accessible; pad mux and Xous driver required | Silicon RTL exists; Xous driver and Dabao header route are not established |
| `pwm` | Hardware PWM duty modulation | No | PB1 / PWM1 channel 1 (physical header pin 29), RC low-pass, analogue-input amplifier | SDK PWM driver and LED demo exist; PCM sample streaming/player must be implemented |
| `bio-pwm` | BIO core generates PWM / pulse-density stream | No | Free BIO-capable header pin, RC low-pass, analogue-input amplifier | New experimental backend to implement; no public, finished player found |
| `gpio-tone` | BIO toggles a GPIO at an audio rate (1-bit tone / click) | No | Free output pin, signal-level amplifier or suitable piezo; do not drive speaker directly | New diagnostic backend to implement |

### Important electrical boundary

The current MAX98357A has a digital I2S input. It can be used with `bio-i2s` or `udma-i2s`, not with PWM/GPIO analogue-like output. Filtered PWM must go to an analogue-input amplifier. Never connect a Baochip GPIO or an RC-filtered GPIO signal directly to the speaker; the signal needs a suitable amplifier stage.

For the PWM path, Armstrong Subero's suggested first-pass filter is 1 kOhm series and 100 nF to ground, followed by an analogue-input amplifier. This is a low-bandwidth experiment, not a hi-fi filter design. The SDK's 1 kHz LED PWM setting is not an audio carrier setting.

## The single-command batch sequence

When all required hardware routes are present, `audiosuite all` should execute:

1. **Inventory:** print available resources and compiled backends, check pin ownership, and identify which outputs are physically marked available in the build configuration.
2. **BIO I2S:** run digital pin self-check, send a conservative 250 ms 440 Hz tone to PC8/PC10/PC11 / MAX98357A, capture internal edge/frame counters, and clean up.
3. **UDMA I2S:** only if the board-level route has been proven and the driver is compiled; send the same tone with identical PCM samples. Otherwise SKIP with a reason.
4. **Hardware PWM:** only if the user has declared the analogue amplifier and RC filter connected to PB1; emit a short conservative 440 Hz tone and report carrier/sample timing statistics.
5. **BIO PWM:** only if a free BIO pin and analogue amplifier route have been declared; emit the same tone through the BIO-generated PWM path.
6. **GPIO tone:** only if the dedicated test output and suitable amplifier/piezo route have been declared; emit a brief low-duty tone/click pattern.
7. **Summary:** print a per-backend table with PASS / FAIL / SKIP, actual clock/cadence measurements (not divider calculations labelled as measurements), resource-release results, and any missing external measurement.

The batch should never automatically play every output backend into an unknown connected load. It may run electrical self-tests without a load, but actual sound output is only enabled for backends explicitly marked wired to the compatible amplifier. Each actual tone remains short and fixed at a conservative level. No automatic amplitude sweep.

## Timing and audio test coverage (one build, not one build per test)

The suite contains the same PCM test material and instrumentation for every applicable backend:

- 440 Hz, 250 ms, mono, duplicated left/right when the backend is stereo.
- 16-bit PCM samples.
- Silence, full-zero, full-one, alternating 0x55/0xAA, walking-one, walking-zero, PRBS.
- Frame count and PCM bit-position checks.
- FIFO starvation / resume where the backend uses a FIFO.
- Startup, steady-state, inter-frame and shutdown timing.
- Hard timeout and resource cleanup on all error paths.

The test runner inside the device is not the only evidence: I2S electrical conformance ultimately needs a scope/logic-analyser capture at the MAX98357A inputs. Internal BIO readback and calculated divider values are not external waveform measurements.

## Firmware architecture

Keep a shared PCM generator, and give each backend a small adapter:

```text
                 shared PCM source
              440 Hz / patterns / silence
                         |
          +--------------+--------------+
          |              |              |
       BIO I2S        UDMA I2S       PCM sampler
          |              |              |
       MAX98357A      MAX98357A       +------+
                                       |      |
                                  HW PWM   BIO PWM/GPIO
                                       |      |
                                     RC LPF  RC LPF
                                       |      |
                                  analogue-input amplifier
                                       |
                                     speaker
```

The backend interface should define:
- `capabilities()`: physical output type, pins, sample format, stereo/mono, availability reason.
- `prepare(config)`: claim resources, configure clocks/pins and buffer.
- `play(samples)`: stream identical shared PCM material.
- `stop()`: place outputs in safe idle state.
- `release()`: release pins, BIO cores, FIFOs, DMA and clocks even on error.
- `report()`: return measured/observed counters and explicit unmeasured properties.

Do not let one backend hold a pin/core/resource while the next backend starts. The `all` sequence is serial, with full cleanup between backends.

## What is not being claimed

- The official BIO I2S sample in `baochip/bio-sim/sw/i2s` is a receiver, not a finished playback kernel.
- The public Dabao SDK's PWM demo is an LED breathing demo, not a PCM player.
- The Baochip UDMA I2S RTL exists, but an accessible Dabao board header route and complete public Xous TX driver have not been confirmed.
- The old precompute-per-frame BIO candidate is retired as a playback architecture. It demonstrated near-114-cycle in-frame intervals but inserted long frame gaps and is not suitable as a continuous audio player.
- No backend is declared successful until the user hears audio on the matching hardware path and, for MAX98357A I2S, the dynamic waveforms are verified.

## Delivery strategy

Implement and compile every backend and the shared console command into one Xous image. Missing hardware routes are compiled as explicit `SKIP` capability entries, never silently omitted. The user's current wiring should allow immediate execution of the BIO I2S option after the serializer is repaired; the PWM options become audible only after an analogue-input amplifier is available; UDMA becomes testable only after its pads are proven accessible.

Do not ask the user to rebuild or flash between backend choices. Only a new firmware version should be needed when the suite itself changes.
