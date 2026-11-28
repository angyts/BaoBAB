# Test Pi Hat Screen — physically demonstrated MicroPython setup

Date: 2026-11-28
Hardware path: blue V1.5 driver board + 2.13-inch V4-compatible e-paper, MicroPython SoftSPI.

## Exact SoftSPI configuration supplied from the successful bench session

```python
spi = SoftSPI(
    baudrate=100000,
    polarity=0,
    phase=0,
    bits=8,
    firstbit=SoftSPI.MSB,
    sck=sck,
    mosi=mosi,
    miso=Pin(Pin.cpu.PC1)
)
```

In that session, `mosi` was defined as PC2. PC1 is only passed to the SoftSPI `miso` parameter and is not the display MOSI signal. The physical pin map used in the successful setup:

| Blue V1.5 driver signal | Dabao pad | Dabao physical pin | Notes |
|---|---|---:|---|
| GND | GND | 3 | Common ground |
| 3V3 | 3.3 V | 36 | Display logic supply |
| SCK | PC0 | 14 | SoftSPI clock |
| SDA / display DIN / MOSI | PC2 | 11 | SoftSPI MOSI |
| CS1 | PC3 | 10 | Active-low chip select used in this setup |
| DC | PB2 | 31 | Command/data |
| RST | PB3 | 32 | Reset |
| BUSY | PB4 | 34 | Busy input |
| CS2 | — | — | Unconnected |
| MISO input | PC1 | — | Assigned only as unused SoftSPI MISO input |

The name "SDA" is reproduced from the user's signal label. Electrically, this is the SPI MOSI/DIN data signal in this SoftSPI setup, not I2C SDA. Use the blue V1.5 board's actual connector silkscreen and continuity checks when identifying the module end of the wire.

## Physically observed results (builder-reported)

- SoftSPI at 100 kHz, mode 0, 8-bit, MSB-first.
- Full black refresh.
- Full white refresh.
- "Hello World" text.
- Rectangle and diagonal-line geometry test.

These are bench-reported visible results. This file records the supplied configuration and results; it is not an independent replay of the hardware test.

## Hardware-variant separation

This configuration is specifically the blue V1.5 MicroPython SoftSPI setup. It must not be conflated with:
- The standard Waveshare HAT V4 / Dabao Xous SPIM2 wiring documented elsewhere, which uses PC1 as MOSI in the vendor SPI2 route.
- The native SDK GPIO-bitbang experiment, which used PC2 as candidate MOSI.

Different software transports and board variants explain why PC1 and PC2 appear in different experiments. Do not combine their pin mappings into one universal wiring table.

## Remaining details

The information supplied here does not include the literal assignments for `sck`, `mosi`, `cs`, `dc`, `rst` and `busy` before the SoftSPI construction, the exact Pin initialisation modes/pulls, or the complete successful REPL script. The physical Dabao header map above has been supplied explicitly. Recover and commit the rest of the REPL source verbatim when available; do not invent the missing declarations.
