# Test Pi Hat Screen — exact working MicroPython REPL

Date: 2026-11-28
Hardware: blue V1.5 e-paper driver board, Dabao, 2.13-inch V4-compatible panel.

This is the verbatim setup supplied in the Test Pi Hat Screen conversation. It preserves the pin declarations and SPI constructor. It records the confirmed known-good configuration; it does not claim any later reusable-driver tests were physically run.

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

## Wiring

| Display signal | Dabao pin | GPIO |
|---|---:|---|
| GND | 3 | GND |
| 3V3 | 36 | 3.3 V |
| SCK | 14 | PC0 |
| SDA label / SPI MOSI (DIN) | 11 | PC2 |
| CS1 | 10 | PC3 |
| DC | 31 | PB2 |
| RST | 32 | PB3 |
| BUSY | 34 | PB4 |
| CS2 | — | Unconnected |
| MISO input argument | — | PC1 (unused input; not wired to display data) |

The board signal called SDA is used as SPI MOSI/DIN here; it is not I2C SDA. PC1 is only passed as the unused MISO argument.

## Verified in the original physical session

- 100 kHz SoftSPI, polarity 0, phase 0, 8-bit, MSB first.
- Full black refresh.
- Full white refresh.
- Hello World.
- Rectangle and diagonal-line geometry test.

These are reported physical results from the original session. The new reusable driver itself has not yet been qualified on the physical display.


## Framebuffer settings verified in the original geometry tests

The working graphics setup supplied by the builder used:

```python
fb = framebuf.FrameBuffer(
    buf, 122, 250, framebuf.MONO_HLSB, 128
)
```

The final argument is a **128-pixel stride**, not a byte count. This corresponds to 16 bytes per row and a 4,000-byte framebuffer (16 x 250). Preserve this exact format when adapting the tested geometry/text code. The reusable driver now follows this format.

The supplied manufacturer manual recommends a 180-second interval for normal refresh operation. The reusable driver's default normal-refresh interval is therefore 180,000 ms. Do not reduce it until a different waveform/refresh mode is independently qualified.
