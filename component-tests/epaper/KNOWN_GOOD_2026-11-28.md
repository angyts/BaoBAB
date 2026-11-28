# E-paper bench findings — 2026-11-28

## Physically verified baseline

The blue V1.5 driver board, Waveshare 2.13-inch V4-compatible display protocol and MicroPython SoftSPI produced successful black and white refreshes and a legible Hello World. The panel visibly refreshed; this is a successful functional smoke test, not a complete hardware qualification.

The original standard HAT+ investigation and the native SDK adapter are separate tracks. Do not treat the blue V1.5 success as validation of the HAT+ or native SDK wiring.

## Wiring status — important distinction

The working MicroPython REPL source and the exact V1.5 connector-to-Dabao wiring were not recoverable from the conversation text available for this reconstruction. The bench conversation contains a correction that the display data connection was referred to as SDA on PC1. This is a clue to verify against the actual REPL declaration and physical continuity, not a sufficient soldering specification by itself.

PC2 is used by the later experimental native SDK GPIO-bitbang adapter. That experiment is a different code/hardware track and must not be substituted as the MicroPython V1.5 pin map. The standard HAT V4 wiring plan in hardware/WIRING_PLAN.md identifies PC1 as SPIM2 MOSI.

Before permanent soldering, transcribe the successful SoftSPI constructor and every GPIO assignment from the original bench REPL, check labels on the blue driver board, and continuity-test the actual header. Record each signal explicitly as MOSI/DIN, SCK/CLK, CS, DC, RST and BUSY. Do not conflate I2C SDA with SPI DIN/MOSI without checking how the working code named and used the pin.

## Lessons learned

- A BUSY wait returning immediately is not sufficient evidence of a successful refresh. Observe meaningful BUSY behavior and verify visible output.
- A display turning black and later recovering to white is not, by itself, proof of permanent panel damage.
- Preserve the working MicroPython firmware, wiring and SoftSPI configuration before changing hardware or firmware.
- Keep the standard HAT V4, HAT+ and blue V1.5 driver-board experiments separate.
- Keep the native SDK PC2 experiment separate from the successful MicroPython SoftSPI setup.

## Reusable driver and qualification artifacts

A board-independent MicroPython V4 controller driver and host-side mocked tests now live in micropython/. The driver accepts caller-supplied SPI and Pin-like objects; it deliberately does not encode guessed pin numbers or a guessed SPI clock.

The test suite covers framebuffer geometry, drawing primitives, command/data DC and CS behavior, initialization commands, bounded BUSY timeout, full-frame burst transfer and sleep state. These are host-side tests only and do not qualify real GPIO, power integrity, BUSY electrical levels or display refresh quality.

See micropython/README.md and MICROPYTHON_BASELINE_AND_API.md.

## Remaining recovery work

The following original bench artifacts still need to be copied verbatim from the development machine or original conversation:

- Exact successful REPL script, including SoftSPI constructor and pin declarations.
- MicroPython firmware build/version and board target.
- Exact SPI frequency, polarity, phase and bit order.
- Full console output from the successful Hello World and black/white tests.
- Photograph of the working setup and displayed output.
- Exact blue V1.5 board markings and connector labels.

Do not claim these artifacts were recovered or claim full hardware qualification until they are available and independently checked.


## Correction: exact blue V1.5 MicroPython SoftSPI setup supplied by builder

This section supersedes the earlier sentence that treated PC1 as the likely MicroPython MOSI. The builder has now supplied the actual successful SoftSPI configuration:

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

In that working implementation, `mosi` was defined as PC2. PC1 is only the unused MISO input object. The complete supplied Dabao mapping is:

| Blue V1.5 driver signal | Dabao pad | Dabao physical pin |
|---|---|---:|
| GND | GND | 3 |
| 3V3 | 3.3 V | 36 |
| SCK | PC0 | 14 |
| SDA / display DIN / MOSI | PC2 | 11 |
| CS1 | PC3 | 10 |
| DC | PB2 | 31 |
| RST | PB3 | 32 |
| BUSY | PB4 | 34 |
| CS2 | — | Unconnected |
| SoftSPI MISO argument | PC1 | Software input only; not connected to display data |

The name SDA is the label supplied for this connection; it is electrically the SPI MOSI/DIN signal in this driver setup, not I2C SDA. The exact setup is also preserved in [micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md](micropython/KNOWN_GOOD_SOFTSPI_2026-11-28.md).

Builder-reported visible tests on this setup: full black, full white, Hello World, rectangle and diagonal-line geometry. These are physically observed bench results as reported by the builder, not independently rerun by this repository update.

## Soldering warning — joystick matrix conflict

The currently proposed joystick matrix assigns PC2 (RIGHT/CANCEL column) and PC3 (CENTER column). In the demonstrated V1.5 display setup, those exact pads are MOSI and CS1. Therefore the current matrix wiring is NOT compatible as a simultaneous permanent connection. Do not solder the joystick/button matrix according to the old Section 8 table until those two columns are reallocated or a properly designed hardware isolation/multiplexing scheme is validated. PC2 is especially unsafe to share with a directly grounded joystick contact while it is an SPI MOSI output. See the V1.5 conflict warning added to hardware/WIRING_PLAN.md.
