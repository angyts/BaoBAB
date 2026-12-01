# MicroPython e-paper driver and qualification tests

## Driver

- `epaper_v4.py` — board-independent Waveshare V4 controller transport and framebuffer driver.
- `KNOWN_GOOD_SOFTSPI_2026-11-28.md` — supplied working blue V1.5 SoftSPI setup and Dabao pin map.
- `test_epaper_v4.py` — host tests using mocked SPI, pins and clock.
- `hardware_smoke_test.py` — interactive physical test for the blue V1.5 board; runs on MicroPython, not CPython.

The driver accepts caller-supplied SPI and Pin-like objects. It does not silently choose GPIO numbers or SPI bus configuration. For the blue V1.5 test configuration, create the pins and SoftSPI exactly as recorded in the known-good file, then pass the `spi`, `cs`, `dc`, `rst` and `busy` objects to `EpaperV4`.

## MicroPython built-in framebuf

The driver exposes `framebuf()`, returning a `framebuf.FrameBuffer` backed by the same 4,000-byte buffer, using `framebuf.MONO_HLSB` and the explicit 128-pixel row stride from the physical baseline. The stride is in pixels: 128 pixels = 16 bytes per row. The 122x250 backing buffer remains 4,000 bytes.

Example:

```python
epd.init()
fb = epd.framebuf()
fb.fill(1)                    # white
fb.text("Hello World", 2, 2, 0)  # black text
fb.rect(4, 20, 110, 40, 0)   # black outline
fb.line(0, 60, 121, 100, 0) # black diagonal
epd.display()
```

The panel convention is 1=white and 0=black. FrameBuffer methods edit the driver's backing bytearray; call `display()` to transfer and refresh it.

The driver also retains simple `pixel`, `line`, `rect`, `fill` and `blit` helpers for environments where the framebuf module is unavailable. Text rendering is provided by MicroPython's built-in `framebuf`, not by a bundled font engine.

## Refresh and BUSY behavior

- Full update requires BUSY to assert after activation and then release.
- The assertion wait is bounded (default 2,000 ms); the overall BUSY timeout is bounded (default 30,000 ms).
- A missing BUSY assertion or BUSY release raises an exception and marks the driver uninitialized.
- The driver waits 2,000 ms after sending deep sleep, matching the longer bench sequence; do not reduce this delay without validating the specific panel.
- The default minimum interval between completed normal refreshes is 180,000 ms (180 seconds), following the normal-operation recommendation supplied from the manufacturer manual. A lower interval is an explicit override for testing or a separately qualified mode; do not reduce the normal default without panel-specific evidence.

## Host execution

From this directory:

```sh
python -m unittest -v
```

The host tests are mocked and do not exercise physical GPIO, SPI waveforms, BUSY electrical behavior, power integrity or image quality. A host test pass is not a hardware qualification pass.

## Outstanding hardware qualification

Fast and partial refresh are deliberately not implemented in this reusable driver yet. The vendor code includes separate paths, but these require exact panel validation, waveform timing checks and evidence of acceptable image quality before exposing them as supported API operations. The complete physical qualification checklist is in [../MICROPYTHON_BASELINE_AND_API.md](../MICROPYTHON_BASELINE_AND_API.md).


## Continuous integration

The repository workflow `.github/workflows/epaper-micropython-tests.yml` runs this mocked host suite on relevant pushes and pull requests. It does not test physical pins, the panel, BUSY voltage levels, power integrity or display image quality.


## Run the physical hardware smoke test

Copy **both** `epaper_v4.py` and `hardware_smoke_test.py` to the MicroPython board's filesystem (for example, the root directory). Leave the original working REPL setup unchanged; this script independently recreates those same pin objects and SoftSPI settings.

At the MicroPython REPL:

```python
import hardware_smoke_test
hardware_smoke_test.run()
```

The script runs:
1. Framebuffer size and stride check (128 pixels, 4,000 bytes).
2. Controller reset/initialization and BUSY idle check.
3. Full white refresh, then waits for visual confirmation.
4. Full black refresh, respecting the 180-second normal refresh interval.
5. A `MONO_HLSB` graphics screen with BaoBAB V1.5, Hello World, rectangles and diagonal lines, then visual confirmation.

**Timing:** it performs three normal full refreshes. It deliberately waits at least 180 seconds between them; allow roughly six minutes of cooldown time, plus panel refresh and your confirmation time. Keep the board powered and do not move wires during a cooldown.

A check is reported PASS only when the controller reports a BUSY assertion/release cycle and you confirm the visible result by typing `y`. Any failed check stops the sequence; it does not attempt further refreshes. It leaves the display initialized and does not issue deep sleep.

This is a cautious smoke test, not a stress test. It does not test higher SPI speeds, fast/partial refresh, QR rendering, Xous integration, or electrical behavior with other peripherals attached. Do not connect the conflicting joystick matrix during this test.
