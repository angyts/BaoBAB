# E-paper hardware qualification tests

These are host-side unit tests for the framebuffer and mocked transport. They do not exercise physical GPIO, SPI waveforms, BUSY electrical behavior, refresh waveforms, power integrity or image quality.

## Host execution

From this directory:

```sh
python -m unittest -v
```

Expected coverage:
- 122x250 geometry and 4,000-byte framebuffer
- MSB-first pixel addressing and clipping
- primitive drawing
- DC/CS transport semantics
- V4 initialization command sequence
- bounded BUSY timeout behavior
- full-frame burst write
- sleep state transition

## Hardware test record

Physical tests must be recorded separately with the exact hardware variant, pin mapping, firmware build, SPI settings, measured BUSY behavior, refresh duration and a photograph. A mock test passing is never a hardware qualification pass.
