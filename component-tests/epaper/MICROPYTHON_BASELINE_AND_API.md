# MicroPython e-paper baseline and proposed reusable API

Date: 2026-11-28

## What is directly confirmed

From the Test Pi Hat Screen bench session:

- The blue V1.5 driver board and Waveshare 2.13-inch V4-compatible protocol were driven from MicroPython using SoftSPI.
- The display successfully performed black and white refreshes.
- A legible "Hello World" message was displayed.
- The exact successful V1.5 SoftSPI setup is now supplied: 100,000 baud, polarity 0, phase 0, 8 bits, MSB first; MOSI is PC2, while PC1 is only passed as the unused MISO pin object.
- A prior attempt resulted in a black display; a subsequent successful refresh returned the panel to white and normal operation.
- The user specifically observed repeated flashing during refresh and ultimately confirmed visible output.

This is a successful functional smoke test, not a full electrical qualification or endurance test. The complete GPIO declaration block and SoftSPI constructor supplied by the builder are archived verbatim in `micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md`. The firmware build, display board photograph and serial logs remain to be archived.

## Keep hardware variants separate

There are three different tracks in this repository:

1. Standard Waveshare 2.13-inch e-Paper HAT V4 on the Dabao/Xous SPIM2 route. Its separate canonical wiring plan uses PC1 as MOSI.
2. Native Dabao SDK test. The committed experimental adapter uses PC2 as a GPIO bit-banged MOSI candidate and tests GPIO holds/BUSY and the unchanged vendor C protocol. Its history is not proof that PC2 is the correct MOSI for the standard HAT's SPIM2 mapping.
3. Blue V1.5 driver board driven by MicroPython SoftSPI. This is the path that produced the visible black/white/Hello World, rectangle and diagonal-line tests. The supplied mapping is PC0/SCK pin 14, PC2/MOSI pin 11, PC3/CS1 pin 10, PB2/DC pin 31, PB3/RST pin 32, PB4/BUSY pin 34, 3V3 pin 36 and GND pin 3. PC1 is only the unused SoftSPI MISO argument. CS2 is unconnected. See KNOWN_GOOD_SOFTSPI_2026-11-28.md.

Never transplant pin numbers between these variants without checking the exact board markings, source code and continuity measurements.

## Protocol baseline

The V4 vendor protocol notes are in WAVESHARE_V4_DRIVER_NOTES.md and the upstream driver is preserved under vendor/. The established V4 protocol uses four-wire SPI, mode 0, MSB-first, DC low for command/high for data, active-low CS, and BUSY high while active/low when idle. The conventional V4 reset pulse is high 20 ms, low 2 ms, high 20 ms.

The repository's Waveshare driver notes document a 122 x 250 panel framebuffer: 16 bytes per row and 4,000 bytes per frame. White image RAM data is 0xFF and black is 0x00. A full update uses command 0x22 with data 0xF7, followed by command 0x20.

Treat those protocol details as the vendor V4 software baseline. Confirm the actual controller/driver board matches it before using the code on another physical module.

## Driver API contract

A portable driver should separate transport, controller protocol, framebuffer/graphics and test layers.

### Transport contract

- `write_command(value: int) -> None`
- `write_data(data: bytes | bytearray | memoryview) -> None`
- `read_busy() -> bool`
- `reset() -> None`
- `sleep_ms(milliseconds: int) -> None`

The transport owns pin setup and SPI transaction boundaries. Commands must be sent with DC low; data with DC high. CS must be asserted/deasserted exactly as the selected board's SPI API requires. Use burst transfers for data when supported.

### Controller API

- `init(timeout_ms=...)`
- `clear(colour: bool)`
- `display(framebuffer, timeout_ms=...)`
- `refresh(timeout_ms=...)`
- `sleep()`

All BUSY waits must be bounded and raise a useful timeout exception. A timeout must stop subsequent refresh stages; never continue as though a refresh succeeded. A call returning without error is a protocol completion indication, not proof of visible pixels.

### Graphics API

- `pixel(x, y, colour)`
- `fill(colour)`
- `line(x0, y0, x1, y1, colour)`
- `rect(x, y, width, height, colour, filled=False)`
- `text(x, y, value, font, colour)`
- `blit(x, y, image)`
- `framebuffer()`

Keep the physical framebuffer and MicroPython framebuf contract explicit: visible size 122x250; MicroPython constructor uses `framebuf.MONO_HLSB` with an explicit stride of 128 pixels. Since the stride is a pixel count, it corresponds to 16 bytes per row, not 128 bytes. The backing buffer and panel write remain 16 x 250 = 4,000 bytes. The 6 padding pixels in each row are not visible.

## Qualification plan — not yet claimed as run

Run only after confirming the correct module, wiring and power rail. Capture the exact REPL command, firmware version, SPI settings, BUSY transitions, elapsed times and a photo for every test.

1. Electrical preflight: continuity, no shorts between power rails, correct voltage at module, reset idle level, CS/DC idle levels.
2. GPIO checks: each output low/high with a meter or scope; BUSY samples with and without reset; verify input is not accidentally configured as output.
3. Reset: bounded timing and repeatability; capture BUSY before, during and after.
4. Controller: software reset and each initialization stage, with command/data byte counters.
5. Pixel tests: full white, full black, checkerboard, vertical/horizontal stripes, border, single pixel, inverse and checkerboard orientation.
6. Graphics: corner markers, coordinate labels, line slopes, rectangles, clipped geometry and text at all edges.
7. Framebuffer correctness: exactly 4,000 bytes, row stride 16, bit order and padding-bit behavior.
8. BUSY robustness: stuck-high, stuck-low, missing assertion on activation, delayed release and disconnected BUSY; verify finite timeout and safe failure.
9. Repeatability: at least 100 alternating black/white refreshes, tracking refresh time and visible artifacts. Do not run unattended without a safe power-off method.
10. Recovery: reset after timeout, reinitialization, sleep/wake sequence and behavior after power cycling.
11. Stress: repeated full-screen patterns, alternating data, random frames with fixed seed, long idle, repeated init/sleep, and simultaneous operation with other modules only after separate rail measurements.
12. Physical image verification: photograph each pattern and compare expected orientation, contrast, ghosts and dead regions. A software success message alone is insufficient.

Do not perform rapid repeated full refreshes beyond the panel vendor's operating guidance. E-paper refresh and waveform timing are panel-specific. Do not use speculative partial-refresh commands as qualification until supported by the exact driver revision.

## Wiring documentation gate

The builder has supplied the successful SoftSPI constructor and Dabao physical pin assignments for the blue V1.5 setup. The source pin objects still need to be checked against actual connector labels before soldering. In the supplied nomenclature, the signal called SDA is used as SPI DIN/MOSI on PC2; it is not I2C SDA. PC1 is only the unused MISO input. Keep this distinct from the standard HAT V4/Xous SPIM2 route on PC1 and the native GPIO-bitbang experiment.

The older joystick matrix proposal uses PC2 and PC3 as columns. That conflicts with this V1.5 setup's MOSI and CS1 signals. Do not solder the old matrix on this hardware combination. Reallocate the controls or design/test an isolation scheme first.

## Missing artifacts to preserve from the bench machine

- Successful complete REPL script (not manually reconstructed).
- MicroPython firmware version/build and board target.
- Exact SPI SoftSPI frequency, polarity, phase, bit order and pin objects.
- All GPIO pin declarations including MOSI/DIN, SCK, CS, DC, RST and BUSY.
- Full serial output from successful Hello World and black/white tests.
- Photograph of the working setup and displayed output.
- Actual V1.5 board markings and connector labels.
- Scope/meter readings if collected.

Once these are supplied, split the code into tested transport/driver/graphics modules, add host-side framebuffer tests, and mark only the directly repeated hardware tests as passed.


## Supplied original SoftSPI and physical pin map

The builder supplied the successful SoftSPI constructor:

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

In that REPL, `mosi` was defined as PC2. PC1 was assigned only to the unused MISO argument. The associated pin map is Dabao physical 14=PC0/SCK; physical 11=PC2/MOSI (the blue board signal was labelled SDA); physical 10=PC3/CS1; physical 31=PB2/DC; physical 32=PB3/RST; physical 34=PB4/BUSY; physical 36=3V3; physical 3=GND; CS2 unconnected.

The blue V1.5 bench track is therefore distinct from the standard Waveshare HAT V4/Xous SPIM2 mapping (PC1 MOSI) and distinct from the native SDK PC2 GPIO-bitbang test. The original pin object initializations preceding the SoftSPI constructor remain unavailable.

## Framebuffer implementation choice

Use the MicroPython built-in `framebuf` module for normal text and geometric drawing where available. The driver now exposes `epd.framebuf()`, returning a FrameBuffer sharing the driver's memory with `framebuf.MONO_HLSB` and explicit stride 128. Panel pixel convention is 1=white and 0=black. For example:

```python
fb = epd.framebuf()
fb.fill(1)
fb.text("Hello World", 2, 2, 0)
fb.rect(4, 20, 110, 40, 0)
fb.line(0, 60, 121, 100, 0)
epd.display()
```

Custom pixel/line/rectangle/blit helpers remain available as a fallback, but built-in framebuf is the preferred MicroPython graphics API. Text is not implemented by a project-specific font renderer.

## Refresh safety behavior in current driver

The driver now requires BUSY to assert after update activation and subsequently release, with bounded assertion and total timeouts. It defaults to a 180,000 ms (180-second) quiet interval between completed normal refreshes, following the manufacturer-manual guidance supplied by the builder. An override exists for automated tests and separately qualified modes. Deep sleep now retains the 2,000 ms post-command delay used in the supplied bench sequence rather than the earlier 100 ms delay. Fast and partial refresh remain unsupported/outstanding pending exact-panel validation.
