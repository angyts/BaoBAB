# MicroPython-compatible Waveshare 2.13-inch V4 driver.
# Hardware pin creation is deliberately left to the board-specific caller.
# Protocol follows the Waveshare V4 vendor driver; verify the exact panel variant.

import time

WIDTH = 122
HEIGHT = 250
STRIDE = (WIDTH + 7) // 8
FRAME_BYTES = STRIDE * HEIGHT


class EpaperError(Exception):
    pass


class BusyTimeout(EpaperError):
    pass


class EpaperV4:
    """V4 controller driver.

    spi: object exposing write(bytes-like)
    cs, dc, rst, busy: Pin-like objects exposing value([new_value])
    sleep_ms: optional delay callback (defaults to time.sleep_ms or time.sleep)
    """

    def __init__(self, spi, cs, dc, rst, busy, width=WIDTH, height=HEIGHT,
                 busy_active=1, sleep_ms=None, poll_ms=10, ticks_ms=None):
        self.spi = spi
        self.cs = cs
        self.dc = dc
        self.rst = rst
        self.busy = busy
        self.width = width
        self.height = height
        self.stride = (width + 7) // 8
        self.frame_bytes = self.stride * height
        self.busy_active = busy_active
        self.poll_ms = poll_ms
        self._ticks_fn = ticks_ms
        if sleep_ms is not None:
            self._sleep_ms = sleep_ms
        elif hasattr(time, "sleep_ms"):
            self._sleep_ms = time.sleep_ms
        else:
            self._sleep_ms = lambda ms: time.sleep(ms / 1000.0)
        self.buffer = bytearray([0xFF] * self.frame_bytes)
        self.initialized = False

        self.cs.value(1)
        self.dc.value(1)
        self.rst.value(1)

    def _ticks_ms(self):
        if self._ticks_fn is not None:
            return self._ticks_fn()
        if hasattr(time, "ticks_ms"):
            return time.ticks_ms()
        return int(time.monotonic() * 1000)

    def _elapsed(self, start):
        if hasattr(time, "ticks_diff"):
            return time.ticks_diff(self._ticks_ms(), start)
        return self._ticks_ms() - start

    def _command(self, value):
        self.dc.value(0)
        self.cs.value(0)
        try:
            self.spi.write(bytes((value & 0xFF,)))
        finally:
            self.cs.value(1)

    def _data(self, data):
        self.dc.value(1)
        self.cs.value(0)
        try:
            self.spi.write(data)
        finally:
            self.cs.value(1)

    def wait_idle(self, timeout_ms=30000):
        """Wait for BUSY to become inactive; always bounded."""
        start = self._ticks_ms()
        while self.busy.value() == self.busy_active:
            if self._elapsed(start) >= timeout_ms:
                raise BusyTimeout("e-paper BUSY remained active for %d ms" % timeout_ms)
            self._sleep_ms(self.poll_ms)
        # Vendor driver waits a further 10 ms after BUSY release.
        self._sleep_ms(10)

    def reset(self):
        self.rst.value(1)
        self._sleep_ms(20)
        self.rst.value(0)
        self._sleep_ms(2)
        self.rst.value(1)
        self._sleep_ms(20)

    def init(self, timeout_ms=30000):
        self.reset()
        self.wait_idle(timeout_ms)
        self._command(0x12)  # software reset
        self.wait_idle(timeout_ms)

        self._command(0x01)  # driver output control
        self._data(bytes((0xF9, 0x00, 0x00)))
        self._command(0x11)  # data entry mode
        self._data(bytes((0x03,)))
        self._command(0x44)  # X RAM address window
        self._data(bytes((0x00, (self.width - 1) >> 3)))
        self._command(0x45)  # Y RAM address window
        self._data(bytes((0x00, 0x00,
                          (self.height - 1) & 0xFF,
                          (self.height - 1) >> 8)))
        self._command(0x4E)  # X address counter
        self._data(bytes((0x00,)))
        self._command(0x4F)  # Y address counter
        self._data(bytes((0x00, 0x00)))
        self._command(0x3C)  # border waveform
        self._data(bytes((0x05,)))
        self._command(0x21)  # display update control
        self._data(bytes((0x00, 0x80)))
        self._command(0x18)  # internal temperature sensor
        self._data(bytes((0x80,)))
        self.wait_idle(timeout_ms)
        self.initialized = True

    def refresh(self, timeout_ms=30000):
        self._command(0x22)
        self._data(bytes((0xF7,)))
        self._command(0x20)
        self.wait_idle(timeout_ms)

    def display(self, framebuffer=None, timeout_ms=30000):
        if not self.initialized:
            raise EpaperError("call init() before display()")
        frame = self.buffer if framebuffer is None else framebuffer
        if len(frame) != self.frame_bytes:
            raise ValueError("framebuffer must be exactly %d bytes" % self.frame_bytes)
        self._command(0x24)
        self._data(frame)
        self.refresh(timeout_ms)

    def clear(self, white=True, timeout_ms=30000):
        self.buffer[:] = bytes((0xFF if white else 0x00,)) * self.frame_bytes
        self.display(timeout_ms=timeout_ms)

    def sleep(self):
        self._command(0x10)
        self._data(bytes((0x01,)))
        self._sleep_ms(100)
        self.initialized = False

    def fill(self, white=True):
        self.buffer[:] = bytes((0xFF if white else 0x00,)) * self.frame_bytes

    def pixel(self, x, y, white):
        if x < 0 or y < 0 or x >= self.width or y >= self.height:
            return
        index = y * self.stride + (x >> 3)
        mask = 0x80 >> (x & 7)
        if white:
            self.buffer[index] |= mask
        else:
            self.buffer[index] &= (~mask) & 0xFF

    def line(self, x0, y0, x1, y1, white):
        # Integer Bresenham line drawing.
        dx = abs(x1 - x0)
        sx = 1 if x0 < x1 else -1
        dy = -abs(y1 - y0)
        sy = 1 if y0 < y1 else -1
        err = dx + dy
        while True:
            self.pixel(x0, y0, white)
            if x0 == x1 and y0 == y1:
                break
            e2 = 2 * err
            if e2 >= dy:
                err += dy
                x0 += sx
            if e2 <= dx:
                err += dx
                y0 += sy

    def rect(self, x, y, width, height, white, filled=False):
        if width <= 0 or height <= 0:
            return
        if filled:
            x0 = max(0, x)
            x1 = min(self.width, x + width)
            y0 = max(0, y)
            y1 = min(self.height, y + height)
            for py in range(y0, y1):
                for px in range(x0, x1):
                    self.pixel(px, py, white)
        else:
            self.line(x, y, x + width - 1, y, white)
            self.line(x, y + height - 1, x + width - 1, y + height - 1, white)
            self.line(x, y, x, y + height - 1, white)
            self.line(x + width - 1, y, x + width - 1, y + height - 1, white)

    def blit(self, x, y, image, image_width, image_height):
        """Copy a packed MSB-first 1bpp image; 1 bits are white."""
        source_stride = (image_width + 7) // 8
        if len(image) != source_stride * image_height:
            raise ValueError("source image has incorrect byte length")
        for iy in range(image_height):
            for ix in range(image_width):
                bit = image[iy * source_stride + (ix >> 3)] & (0x80 >> (ix & 7))
                self.pixel(x + ix, y + iy, bool(bit))
