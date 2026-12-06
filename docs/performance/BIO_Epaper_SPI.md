# BIO-backed e-paper SPI performance experiment

**Status:** experimental branch `perf/bio-epaper-spi`; target build and physical qualification pending.

## Why

The known-good Rust GPIO transport drives PC2/SDA and PC0/SCK with separate IOX IPC operations. The physical Rust test measured approximately 4.3 seconds for a full 4,000-byte region and 794ms for a 384-byte region. The MicroPython baseline uses native SoftSPI at 500kHz: a 4,000-byte transfer took about 103ms, while a small 144-byte transfer took about 5ms.

The controller's measured FC BUSY interval is approximately 361.5ms. Therefore, the same FC waveform cannot deliver 300ms end-to-end: BUSY alone exceeds 300ms. The realistic same-waveform target is about 367ms for a small region and 465ms for a full 4,000-byte plane, before any extra software overhead.

## Design

The BIO engine shifts the SPI bits locally. The Xous process feeds bytes into a hardware FIFO; it does not make an IOX IPC call for every SCK edge.

```text
Rust / Xous
    |
    | TX FIFO1: CS control + 0x100|byte
    v
BIO core (local RISC-V program)
    |  PC2 / BIO18 = SDA
    |  PC0 / BIO16 = SCK
    |  PC3 / BIO19 = CS
    |  1MHz output quantum, 2 quanta/bit => 500kHz target SCK
    v
E-paper controller

BIO core -- FIFO2 completion token --> Rust / Xous

PB2/DC, PB3/RESET, PB4/BUSY remain IOX GPIO.
```

The default backend remains the physically proven GPIO driver. BIO is selected explicitly with `app test bio`; `app test gpio` restores the fallback. BIO construction or qualification failure attempts to restore GPIO automatically.

## FIFO protocol

- FIFO1 is eight words deep. The host checks its level before every write; never stream 4,000 words without backpressure.
- A word of the form `0x100 | byte` is a data byte, including a zero byte.
- Control word 0 asserts CS.
- Control word 1 releases CS and returns a completion token in FIFO2.
- Control word 2 drains all previously queued bytes and returns a completion token without releasing CS. This is essential for the register-read sequence.

## Bidirectional SDA readback

For register reads, the BIO core must finish shifting the command before PC2 changes direction:

1. Assert CS and queue the register command through BIO.
2. Send control word 2 and wait for the FIFO2 drain token.
3. Deinitialize the BIO core and unmap only PC0/PC2/PC3.
4. Preload GPIO latches so CS and SCK remain low; configure PC2 as input.
5. Sample SDA while SCK is high.
6. Release CS, restore safe GPIO latches, reload the BIO program, remap the pins and send the four bootstrap words.

The IOX mux is shared. In this pinned HAL, `IoConfigMode::ClearOnly` complements the supplied mask. `unmap_our_bio_pins()` uses `!BIO_PIN_MASK` to clear only PC0/PC2/PC3, clears only this driver's DATA/CS sync-bypass bits, and preserves other shared inversion/bypass settings. Do not simplify this helper.

## Explicit qualification

`app test bio`:
1. Powers down and drops the GPIO transport.
2. Claims one BIO core, FIFO1/FIFO2 and BIO pins 16/18/19.
3. Runs the MicroPython-derived B1/91 fast initialization.
4. Runs a full-frame C7 activation and commits the matching framebuffer snapshot.
5. Runs all eight RAM patterns across both planes, including bidirectional PC2 readback and framebuffer restoration.
6. Runs the bounded walking-bird benchmark and leaves the FPS result visible.

`app test gpio` switches back to the known-good GPIO backend.

The BIO backend is not the default until the pinned Xous target build succeeds and the physical test confirms correct pixels, RAM readback, BUSY handling, no ghosting/regressions, and measured transfer/refresh timings. Keep the target SCK at 500kHz until qualified; do not increase the clock speculatively.

## Timing to record

- Actual BIO quantum frequency and derived SCK.
- FIFO queue time for command and data payloads.
- CS transaction completion time (BIO byte shifting).
- BUSY assertion and release durations.
- End-to-end C7/FC presentation time.
- RAM readback time separately from write/refresh timing.

Do not report theoretical bit-clock FPS as panel FPS. The walking-bird benchmark measures end-to-end display presentation latency.
