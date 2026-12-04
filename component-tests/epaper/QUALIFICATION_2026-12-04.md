# Display qualification — 2026-12-04

## Hardware
Chinese V1.5 adapter, 3.3 V, DIN PC2, SCK PC0, CS1 PC3, DC PB2, reset PB3, BUSY PB4. Ribbon marking FPC-A002 20.04.08; GDEY0213B74/SSD1680 is a hypothesis, not confirmed identification. Native 122x250, stride 16 bytes, 4000 bytes; logical landscape 250x122. Hardware SPI aliases confirm MOSI PC1 and MISO PC2; retain SoftSPI on current wiring. CPU 350 MHz.

## Results
Xous vendor v5 PC1 failed BUSY assertion; PC2 white and black visually passed, 1960/1961 ms, 4033 bytes each. Partial checkerboard activation 510 ms, base 1960 ms, 12059 total bytes. Fast init failed at second activation (0x91), 27 bytes, sleep not reached. MicroPython fast init B1 and 91 both observed BUSY (15 and 11 ms including settling); fast C7 1720 ms, 357 ms transfer at 100 kHz. Likely Xous missed short pulse; not proven. Keep strict BUSY for physical refresh and bounded idle checks for internal initialization.

MicroPython full base at 100 kHz 710–712 ms transfer, 1963–1965 ms activation. Partial 354 ms transfer, 512 ms activation; moving square visually correct. At requested 500 kHz full base 207–208 ms, partial 103–104 ms, both visually correct.

| Requested Hz | Transfer us | Effective bit/s |
|---:|---:|---:|
|100000|354177|90350|
|250000|171373|186727|
|500000|102936|310872|
|1000000|102937|310869|
|2000000|102973|310761|
|4000000|102917|310930|

Sweep with CS high; only 100 and 500 kHz qualified with actual images. Float division unsupported in this firmware; use integer arithmetic.

## Regional experiments
32x32 single update passed, 128 bytes, 5034 us, 512 ms activation. Moving 24x24 square across x=16,40,64,88 at y=80: 144 bytes ~5.47 ms; wrap 288 bytes ~9.19 ms. V1 reset/no sync: first three duplicate squares; V2 reset + 0x26 post-sync same; V3 no reset + sync second/third duplicate; V4 restore full window before activation and after sync second/third duplicate. Framebuffer inspection during failures confirmed one square, 576 black pixels, payload ffffff000000 per row. Root cause unresolved. Full-frame vendor partial control passed all four moves visually. Disable regional updates in production.

## Graphics
Small text, large seven-segment numbers (8888,1111,5678,0000), scaled bitmap text, menu selection and landscape all visually passed. Original landscape rotation 301,301,300,301 ms; direct transformed rectangles 29,29,28,28 ms. All four menu states byte-identical. Direct renderer needs only 4000 bytes rather than 7904. Bitcoin sample URI QR generated on host with qrcode, M correction, four-module quiet zone, 3 pixels/module; phone scan passed. No funds should be sent to sample address. On-device encoding untested.

## Minimal partial
No-reset full-frame sequence completed four activations 512–513 ms. Precise full activation assertion 60 us, BUSY 1953152 us; partial assertion 62/61 us, BUSY 501753/501655 us. Minimal prepare once, then cursor reset + 0x24 full frame + 0xff activation: transfer us 103422,103396,103368,103326; BUSY us 501738,501729,501752,501723; assertion us 59,62,61,61. All completed; visual confirmation for final minimal sequence not explicitly recorded. Average transfer 103378 us, BUSY 501735.5 us. Approx 634 ms rendering+transfer+activation, excluding settling/setup. No custom LUT or voltage changes tested.

## Production guidance
Use full-frame partial at requested 500 kHz, direct landscape rendering, bounded BUSY waits, reinitialize and establish base after sleep, stop on timeout and power off if sleep cannot be confirmed. Preserve vendor reset-based baseline; minimal/no-reset candidate needs visual and endurance qualification. Do not use arbitrary waveform/temperature/voltage changes. Exact panel documentation, safe refresh cadence, clipping, long-term ghosting, sleep/wake endurance, Xous fast fix and accelerated SPI remain pending. Xous HAL verbose logging still observed; disable for throughput benchmarking. Do not treat BUSY completion as proof of correct pixels. Security-sensitive screens must not accept stale or ambiguous rendering. No firmware changes in this documentation commit.
