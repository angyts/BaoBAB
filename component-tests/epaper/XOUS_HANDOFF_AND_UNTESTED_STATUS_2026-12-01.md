# BaoBAB e-paper — Xous handoff and untested status

Date: 2026-12-01
Purpose: preserve the current findings and repository state after the device was reflashed from MicroPython to Xous. This is a handoff/status record, not a claim that the new Xous path has been physically tested.

## Executive summary

The device is currently running Xous again. The MicroPython REPL is no longer available on the board. Therefore:

- Do not ask the user to run `hardware_smoke_test.py`, `epaper_v4.py` or Python `unittest` commands on the current Xous console.
- The MicroPython source, reference REPL and tests remain in the repository for future use if MicroPython is flashed again.
- The MicroPython hardware smoke test is not a Xous executable and is not a flash image.
- Future on-device testing must use a Xous console command compiled into a Xous image, or a separately built native SDK image. Do not mix those execution environments.

The reusable MicroPython driver and its Python tests are committed. The 14 host tests and Python syntax check passed in GitHub Actions. These results validate host-side logic only, not the physical panel, Xous code, or the MicroPython hardware smoke test on real hardware.

## Physical baseline recovered from the bench session

The builder supplied the exact working blue V1.5 setup, now archived verbatim in [micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md](micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md):

```python
from machine import Pin, SoftSPI
import time

mosi = Pin(Pin.cpu.PC2, Pin.OUT, value=0)
sck = Pin(Pin.cpu.PC0, Pin.OUT, value=0)
cs = Pin(Pin.cpu.PC3, Pin.OUT, value=1)
dc = Pin(Pin.cpu.PB2, Pin.OUT, value=0)
rst = Pin(Pin.cpu.PB3, Pin.OUT, value=1)
busy = Pin(Pin.cpu.PB4, Pin.IN)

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

Associated blue V1.5 wiring reported by the builder:

| Display connection | Dabao pad | Dabao header |
|---|---|---:|
| GND | GND | 3 |
| 3V3 | 3.3 V | 36 |
| SCK | PC0 | 14 |
| SDA-labelled SPI DIN/MOSI | PC2 | 11 |
| CS1 | PC3 | 10 |
| DC | PB2 | 31 |
| RST | PB3 | 32 |
| BUSY | PB4 | 34 |
| CS2 | unconnected | — |
| SoftSPI MISO argument | PC1 only, unused | — |

The board-side label "SDA" in this connection is used as SPI MOSI/DIN by the working SoftSPI setup; it is not I2C SDA. PC1 is only passed as the unused MISO input argument.

Builder-reported physical results on that exact MicroPython setup:
- Full black refresh.
- Full white refresh.
- "Hello World".
- Rectangle and diagonal-line geometry.
- SoftSPI at 100 kHz, polarity 0, phase 0, 8-bit, MSB-first.

These are reports from the original bench session, not a new independent replay.

The verified framebuffer constructor was:

```python
fb = framebuf.FrameBuffer(
    buf, 122, 250, framebuf.MONO_HLSB, 128
)
```

The stride is 128 pixels = 16 bytes per row. The panel transfer remains 16 x 250 = 4,000 bytes. The normal full-refresh interval is configured to 180 seconds based on the manufacturer's manual recommendation supplied by the builder.

## Current repository implementation tracks — keep them separate

### A. MicroPython track (not runnable on the currently flashed Xous image)

Files:
- [micropython/epaper_v4.py](micropython/epaper_v4.py) — reusable V4-style MicroPython driver.
- [micropython/test_epaper_v4.py](micropython/test_epaper_v4.py) — 14 CPython unit tests with mocked SPI, pins and clock.
- [micropython/hardware_smoke_test.py](micropython/hardware_smoke_test.py) — interactive physical test for a device running MicroPython.
- [micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md](micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md) — original pin declarations, SPI constructor and known-good physical baseline.
- [micropython/README.md](micropython/README.md) — run instructions and limitations.

Driver behavior currently implemented:
- `framebuf.MONO_HLSB`, explicit 128-pixel stride, 4,000-byte panel buffer.
- Bounded BUSY assertion and release checks.
- 180,000 ms default minimum interval between completed normal refreshes.
- 2,000 ms post-sleep settling delay.
- Framebuf text, rectangles and line drawing through the built-in framebuf API, plus fallback drawing helpers.

Untested on the physical device:
- The reusable driver has not been shown to run against the V1.5 panel.
- `hardware_smoke_test.py` has not been run on hardware.
- No higher SPI speeds, fast/partial refresh, QR drawing or Xous integration has been qualified.

### B. Existing Xous SPIM2 console command

Source: [epaper.rs](epaper.rs). Installer: [install.py](install.py).

The command is written for the Baochip HAL / Xous console and uses hardware SPIM2:
- PC0 = SCK.
- PC1 = MOSI.
- PC3 = SPIM2 CS0.
- PB2 = DC.
- PB3 = RESET.
- PB4 = BUSY.
- SPI mode 0, configured at 1 MHz in this source.
- BUSY and UDMA TX waits are bounded.

Console actions defined in this source:
- `epaper info`
- `epaper debug on|off|status`
- `epaper diag`
- `epaper reset`
- `epaper init`
- `epaper white`
- `epaper black`

Important mismatch: this is the standard HAT V4/Xous SPIM2 pin route with PC1 MOSI. It does not match the blue V1.5 MicroPython physical baseline, where PC2 is MOSI and PC1 is unused MISO. Do not run this PC1/SPIM2 command against a board wired for the PC2 SoftSPI baseline until the wiring/adapter match is resolved.

Historical Xous/HAT V4 bring-up notes reported HAL/UDMA IPC and resource-allocation diagnostics passing, but display BUSY/visible refresh had not been established in the earlier HAT V4 test. These older observations concern that separate Xous/HAT V4 path and do not negate the later MicroPython V1.5 success.

### C. Experimental Xous vendor C adapter using PC2 GPIO bit-banging

Source: [vendor/epapervendor.rs](vendor/epapervendor.rs). Vendor C protocol and build helper are under [vendor/](vendor/).

The current adapter source selects PC2 as MOSI and uses GPIO callbacks to service the unchanged Waveshare V4-style C driver. Its command source offers experimental operations including:
- `epapervendor info`
- `epapervendor gpio`
- `epapervendor busy`
- `epapervendor white`
- `epapervendor black`
- `epapervendor hold mosi high|low`
- `epapervendor test`
- `epapervendor full`
- `epapervendor fast`
- `epapervendor partial`

This is a separate experimental Xous command path from the hardware SPIM2 `epaper.rs` path. The installer [vendor/install.py](vendor/install.py) modifies a Xous checkout and copies/builds the vendor source; it does not itself flash firmware.

Important caveat: availability of a source file and installer in this repository does not prove that this command is installed in the currently running Xous image. The command must be built into the console firmware before it can be invoked.

## What has actually been tested

| Item | Evidence | Status |
|---|---|---|
| Original blue V1.5 MicroPython SoftSPI setup | Builder-reported visible black/white/Hello World/geometry results | Physically demonstrated in original session |
| Original pin declarations and SPI parameters | Archived verbatim in repository | Preserved |
| MicroPython driver host behavior | 14 mocked CPython tests | Passed in GitHub Actions |
| MicroPython source syntax | CPython `py_compile` in CI | Passed |
| MicroPython hardware smoke script | Syntax-checked only | Not run on physical hardware |
| Reusable MicroPython driver on panel | No physical run | Untested |
| Xous SPIM2 command compile against current Xous checkout | No build log in this repository handoff | Untested here |
| Xous SPIM2 with PC1 MOSI on current wiring | No current hardware result | Untested |
| Xous GPIO bitbang / PC2 vendor adapter | Source and installer exist; no verified current image/run evidence in this handoff | Untested here |
| Fast refresh / partial refresh | Experimental calls exist in vendor adapter; no verified panel result | Untested |
| Higher SPI speeds | No physical sweep | Untested |
| QR rendering | Not integrated | Untested |
| Xous framebuffer/graphics API | Not integrated in these console commands | Untested |
| Joystick/button matrix | PC2/PC3 conflict with V1.5 MOSI/CS1 | Do not solder unchanged |

Latest recorded MicroPython CI run before this handoff: successful GitHub Actions run [46583164804](https://github.com/angyts/BaoBAB/actions/runs/46583164804), which syntax-checked the MicroPython driver, smoke script and tests and ran all 14 mocked tests. This was not a Xous build or a hardware test.

## Current cautions and next engineering steps (for a later session)

1. Identify the exact physical board connected while Xous is running: standard HAT V4 on the SPIM2 PC1 route, or blue V1.5 driver board wired using PC2 MOSI. Do not infer one from the other.
2. Inspect the currently flashed Xous source tree and confirm which command is registered in `apps-dabao/dabao-console/src/cmds.rs`. A source in this repository does not imply it is present in the current firmware.
3. If the blue V1.5 PC2 wiring is still the target, review and build the PC2 GPIO-bitbang vendor adapter as a Xous command. Audit GPIO mode transitions, BUSY polarity/timing, CS/DC sequencing, reset behavior, cleanup after errors and command availability before flashing.
4. If the standard HAT V4 SPIM2 route is the target, use its PC1 MOSI wiring only after confirming the physical harness matches the Xous SPIM2 pin map.
5. Build the Xous console image and capture the exact revision, build command, compiler output and firmware artifact hashes before flashing. No Xous build/flash is claimed by this handoff.
6. Keep the original MicroPython REPL file as a historical reference; do not overwrite it with Xous code.
7. Redesign the joystick matrix before soldering. PC2 is MOSI and PC3 is CS1 in the V1.5 setup; a grounded switch must not be directly wired to either active SPI output.
8. Keep fast/partial refresh, higher SPI speeds, QR rendering and Xous graphics integration labelled experimental/unimplemented until separately qualified.

## Final state

This commit is a documentation handoff and records current source status. It does not change the Xous driver code, flash the board, or claim physical validation.
