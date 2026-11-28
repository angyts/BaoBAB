# E-paper bench findings — 2026-11-28

## Physically verified baseline

The blue V1.5 driver board, Waveshare 2.13-inch V4 display protocol and MicroPython SoftSPI produced successful black and white refreshes and a legible Hello World. The original HAT+ remains unresolved; do not treat the V1.5 success as validation of HAT+ or the native SDK adapter.

## Intended permanent wiring

The earlier committed mapping is MOSI PC2 (Dabao 11), SCK PC0 (14), CS PC3 (10), DC PB2 (31), RST PB3 (32), BUSY PB4 (34). PC2 MOSI is confirmed in the recovered working-baseline notes. The remaining connections are the previously documented mapping, not independently reverified for the blue board in this record. Verify against the actual V1.5 connector labels before soldering.

## Lessons

- A BUSY wait returning immediately is not sufficient evidence of a successful refresh. Observe assertion and release and verify visible output.
- Preserve the working MicroPython firmware, wiring and SoftSPI configuration before changing hardware or firmware.
- Keep the native SDK and HAT+ investigation separate from the working V1.5 baseline.

## Outstanding preservation work

The exact successful REPL code, SPI parameters, firmware build/version and photograph were not recoverable from the conversation summary used to create this record. Archive them verbatim before claiming a fully reproducible baseline. A reusable driver, API and extended stress tests remain outstanding unless separately verified.
