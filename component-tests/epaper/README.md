# Waveshare 2.13-inch e-Paper HAT V4 — Dabao component test

**Hardware identity:** the builder supplied the [Waveshare 2.13-inch e-Paper HAT Manual](https://www.waveshare.com/wiki/2.13inch_e-Paper_HAT_Manual) and identified the panel as V4. Use this standard HAT V4 documentation, not the separate 2.13-inch HAT+ LSK4 schematic/product.

## Current hardware — 2026-12-04

The actual BaoBAB assembly uses the blue Chinese adapter marked 墨水屏驱动板 V1.5, with DIN/SDA on PC2 (physical pin 11), confirmed by the builder. Use the current prototype table at the top of [WIRING_PLAN.md](../../hardware/WIRING_PLAN.md), not the historical HAT table below. Use 3.3 V only, CS1 on PC3, CS2 disconnected. The fixed-PC2 vendor v5 adapter is the intended Xous test path. PC1 tests failed to assert BUSY; PC2 Xous refresh is not yet verified. Isolate control switches sharing PC2/PC3.

## Historical HAT wiring (not current prototype)

The complete, reviewed prototype wiring plan is maintained in [hardware/WIRING_PLAN.md](../../hardware/WIRING_PLAN.md).

The V4 manual's Raspberry Pi 40-pin mapping is:

| HAT physical pin | Signal | Dabao physical pin | Dabao signal |
|---:|---|---:|---|
| 1 | 3V3 | 36 | 3V3 |
| 2 | RPI_5V (40-pin P1 rail) | 40 | VBUS / 5V |
| 6 | GND | 3 | GND |
| 19 | DIN / MOSI | 12 | PC1 / SPIM2 MOSI |
| 23 | CLK / SCK | 14 | PC0 / SPIM2 CLK |
| 24 | CS / CE0 | 10 | PC3 / SPIM2 CS0 |
| 22 | DC | 31 | PB2 |
| 11 | RST | 32 | PB3 |
| 18 | BUSY | 34 | PB4 |

The HAT schematic shows the 40-pin P1 power rails. The manual's separate 8-pin display cable is a different connector and must not be confused with P1.

**Important correction:** the standard V4 HAT manual/interface does not specify a separate PWR wire. HAT physical pin 12 is a Raspberry Pi GPIO position, not an e-paper PWR input. The PB5-to-HAT-pin-12 wiring and PB5 PWR setup have been removed from the project plan/source. The standard HAT schematic supplied with this manual also does not contain a DS3231 RTC; an RTC, if physically present in the user's assembly, must be identified as a separate module.

## Firmware commands

- `epaper info`
- `epaper debug on|off|status`
- `epaper diag`
- `epaper reset`
- `epaper init`
- `epaper white`
- `epaper black`

The debug toggle only emits e-paper-scoped messages; it does not change the process-wide log filter.

## Known hardware status

HAL/UDMA diagnostics passed, including SPIM2 clock/reset IPC and IFRAM allocation/drop. The display still timed out waiting for BUSY after reset in the latest supplied bench log. Do not interpret the infrastructure diagnostic as proof that the display controller is communicating.

The RESET jumper was found open during continuity testing and was repaired. The panel still needs successful reset/BUSY and SPI initialization tests.

## Safety

Before power-on, check the 3V3/5V/GND rails and signal continuity, and inspect for solder bridges. Keep the 3V3 and 5V rails separate. Do not connect MAX98357A OUT+ or OUT- to GND. Verify the HAT is the V4 board matching the linked manual before using this plan.


## MicroPython V1.5 baseline

The successful MicroPython SoftSPI smoke test on the blue V1.5 driver board is documented separately in [KNOWN_GOOD_2026-11-28.md](KNOWN_GOOD_2026-11-28.md). The reusable, board-independent V4 driver and host tests are in [micropython/](micropython/); see its README and [API/qualification notes](MICROPYTHON_BASELINE_AND_API.md). The exact bench REPL pin declarations and SPI frequency are still required before this driver can be wired to the physical board. Do not substitute the experimental native SDK PC2 GPIO mapping for the standard HAT V4 PC1 SPIM2 MOSI mapping.


## Separate blue V1.5 MicroPython wiring (not the HAT V4 SPIM2 table above)

The physically demonstrated MicroPython SoftSPI setup is documented in [micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md](micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md). It uses PC0/SCK (Dabao physical 14), PC2/MOSI (physical 11), PC3/CS1 (physical 10), PB2/DC (31), PB3/RST (32), PB4/BUSY (34), 3V3 (36) and GND (3). PC1 is passed only as an unused MISO input. SoftSPI is 100 kHz, polarity 0, phase 0, 8-bit, MSB-first.

Do not confuse this blue V1.5 MicroPython wiring with the standard HAT V4/Xous SPIM2 mapping above, which uses PC1 as MOSI. The native SDK GPIO-bitbang experiment is also separate.

**Joystick warning:** the older matrix proposal uses PC2 and PC3 as joystick/button columns. Those pads are MOSI and CS1 on the demonstrated V1.5 setup. The old matrix must not be soldered unchanged onto the V1.5 configuration.
