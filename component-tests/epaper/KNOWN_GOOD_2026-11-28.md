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
