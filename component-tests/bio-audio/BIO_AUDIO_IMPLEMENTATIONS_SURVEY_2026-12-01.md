# BIO audio implementation survey — 2026-12-01

## Executive answer

A public, proven, drop-in BIO I2S **transmitter** for the Baochip-1x / Dabao and MAX98357A was not found in the sources reviewed.

There are useful examples, but their scope matters:

1. Baochip's official `bio-sim/sw/i2s` program is an I2S **receiver**. BIO generates BCLK and WS/LRCLK, configures SD as an input, samples SD through `read_gpio_pins()`, and pushes received sample data into FIFO0. The corresponding Python client simulates an external I2S microphone. This is a good reference for BIO-generated clocks, frame timing and sampling, but it is not a speaker-output driver.
   - Source: https://github.com/baochip/bio-sim/tree/main/sw/i2s
   - C source: https://github.com/baochip/bio-sim/blob/main/sw/i2s/main.c
   - Python client: https://github.com/baochip/bio-sim/blob/main/clients/i2s.py
   - Official repo / simulator workflow: https://github.com/baochip/bio-sim

2. Armstrong Subero's public `dabao-sdk` provides a PWM driver, GPIO/BIO support and a `bio_blink` BIO example. The repository documents the PWM example as an LED breathing demo; it is not an audio player. The PWM driver source documents the PWM registers and reports the PWM pin alternate-function setup as hardware tested.
   - SDK: https://github.com/ArmstrongSubero/dabao-sdk
   - PWM driver: https://github.com/ArmstrongSubero/dabao-sdk/blob/main/src/bao1x/hardware_pwm/pwm.c
   - SDK README: https://github.com/ArmstrongSubero/dabao-sdk#readme

3. A separate Baochip project, `ryancnelson/baoregon-trail`, contains `src/bio_audio.S` and `src/bunnie_audio.h` for an Apple-II-style one-bit speaker toggle concept. However, the assembly file explicitly says it does not yet touch a real PWM hardware pin; it only updates a software pin-state value and was validated with QEMU/host logic tests. It is not a working hardware audio implementation.
   - Source: https://github.com/ryancnelson/baoregon-trail/blob/main/src/bio_audio.S
   - Header: https://github.com/ryancnelson/baoregon-trail/blob/main/src/bunnie_audio.h
   - Project status: https://github.com/ryancnelson/baoregon-trail

4. Community guidance from Armstrong recommends PWM plus a low-pass filter and an analogue-input amplifier as a simpler route for beeps/tones/voice prompts. That is a different analogue-audio topology, not a way to drive the existing MAX98357A's digital DIN pin.

## Why the existing hardware constrains the answer

The current BaoBAB hardware is already wired to a MAX98357A digital I2S amplifier:

- BIO24 / PC8 -> DIN
- BIO26 / PC10 -> LRCLK
- BIO27 / PC11 -> BCLK

The MAX98357A is a digital PCM Class-D amplifier. It requires DIN, BCLK and LRCLK; samples are clocked on BCLK rising edges. It supports I2S at supported LRCLK rates including 48 kHz, with 16/24/32-bit I2S data and 32/48/64 BCLKs per frame. It does not accept analogue audio as an input.
- Manufacturer datasheet: https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf
- Product page: https://www.analog.com/en/products/max98357a.html

Therefore, filtered PWM cannot be connected to MAX98357A DIN as a substitute for I2S. To use PWM audio, the hardware would need an analogue-input amplifier (and suitable filter/leveling) instead of the MAX98357A.

## Recommendation for BaoBAB

**Continue with BIO-generated I2S into the existing MAX98357A. Do not pivot to PWM unless the user deliberately changes the amplifier hardware.**

But stop treating the precomputed-per-frame candidate as the route to a continuous player:

- The candidate did show that its repeated GPIO output loop can produce dominant 114-cycle HIGH and LOW intervals.
- It failed the full matrix because it spends too long preparing a GPIO edge table before each frame and the configured run budget stops the frame partway through.
- Merely increasing the simulator cycle budget would not solve the audio frame cadence.

The next implementation should be a **small direct I2S transmitter**, not a per-frame edge-table generator:
1. Keep the current PC8/PC10/PC11 wiring and MAX98357A.
2. Use the public BIO I2S receiver's clock/frame organization as a reference, reversing the SD data direction.
3. Feed one mono 16-bit PCM sample per frame in the simulator test protocol; duplicate the sample into left and right channel slots.
4. Generate the one-BCLK Philips I2S delay, MSB-first sample bits and zero padding as a streaming bit/slot loop. Do not build a 128-word GPIO table every frame.
5. Make the timing-critical output loop branchless with respect to the PCM data bit; maintain equal high/low edge intervals.
6. First test a tiny fixed 440 Hz tone and a single-frame all-zero/all-one vector. Then test a few patterns and multi-frame continuity. Only run the full matrix after the quick checks pass.
7. Once simulator behaviour is correct, port the same serializer to the Xous BIO kernel and run a conservative short hardware tone. Do not increase amplitude as a workaround.

The official I2S receiver example is a useful reference, not a finished transmitter. The current BaoBAB implementation remains experimental; no successful audible playback has yet been demonstrated.
