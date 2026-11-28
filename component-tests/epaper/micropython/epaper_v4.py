# MicroPython-compatible Waveshare 2.13-inch V4 driver.
# Blue V1.5 / MicroPython baseline: see KNOWN_GOOD_SOFTSPI_2026-11-28.md.

import time

WIDTH = 122
HEIGHT = 250
# framebuf stride is specified in pixels. 128 pixels = 16 bytes per row.
STRIDE = 128
STRIDE_BYTES = STRIDE // 8
FRAME_BYTES = STRIDE_BYTES * HEIGHT


class EpaperError(Exception):
    pass


class BusyTimeout(EpaperError):
    pass


class BusyCycleTimeout(BusyTimeout):
    pass


class EpaperV4:
    """Waveshare V4-style controller using the verified MONO_HLSB layout.

    spi: object exposing write(bytes-like)
    cs, dc, rst, busy: Pin-like objects exposing value([new_value])
    The 128-pixel framebuf stride is 16 bytes per row; the 122-pixel visible
    image remains a 4,000-byte panel transfer.
    """

    def __init__(self, spi, cs, dc, rst, busy, width=WIDTH, height=HEIGHT,
                 stride=STRIDE, busy_active=1, sleep_ms=None, poll_ms=10,
                 ticks_ms=None, min_refresh_interval_ms=180000,
                 busy_assert_timeout_ms=2000):
        if width <= 0 or height <= 0:
            raise ValueError("width and height must be positive")
        if stride < width or stride % 8:
            raise ValueError("stride must be >= width and byte-aligned")
        if width == WIDTH and height == HEIGHT and stride != STRIDE:
            raise ValueError("the verified 122x250 layout uses a 128-pixel stride")
        if poll_ms <= 0:
            raise ValueError("poll_ms must be positive")
        if min_refresh_interval_ms < 0:
            raise ValueError("minimum refresh interval cannot be negative")

        self.spi = spi
        self.cs = cs
        self.dc = dc
        self.rst = rst
        self.busy = busy
        self.width = width
        self.height = height
        self.stride = stride  # pixels, as required by framebuf.FrameBuffer
        self.stride_bytes = stride // 8
        self.frame_bytes = self.stride_bytes * height
        self.busy_active = busy_active
        self.poll_ms = poll_ms
        self.min_refresh_interval_ms = min_refresh_interval_ms
        self.busy_assert_timeout_ms = busy_assert_timeout_ms
        self.last_refresh_started_ms = None
        self.last_refresh_completed_ms = None
        self._framebuf = None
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
        if hasattr(time, "ticks_diff") and self._ticks_fn is None:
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
        """Wait for BUSY inactive, with a bounded timeout."""
        start = self._ticks_ms()
        while self.busy.value() == self.busy_active:
            if self._elapsed(start) >= timeout_ms:
                raise BusyTimeout("e-paper BUSY remained active for %d ms" % timeout_ms)
            self._sleep_ms(self.poll_ms)
        self._sleep_ms(10)

    def reset(self):
        self.rst.value(1)
        self._sleep_ms(20)
        self.rst.value(0)
        self._sleep_ms(2)
        self.rst.value(1)
        self._sleep_ms(20)

    def init(self, timeout_ms=30000):
        self.initialized = False
        self.reset()
        self.wait_idle(timeout_ms)
        self._command(0x12)  # software reset
        self.wait_idle(timeout_ms)

        self._command(0x01)
        self._data(bytes((0xF9, 0x00, 0x00)))
        self._command(0x11)
        self._data(bytes((0x03,)))
        self._command(0x44)
        self._data(bytes((0x00, (self.width - 1) >> 3)))
        self._command(0x45)
        self._data(bytes((0x00, 0x00,
                          (self.height - 1) & 0xFF,
                          (self.height - 1) >> 8)))
        self._command(0x4E)
        self._data(bytes((0x00,)))
        self._command(0x4F)
        self._data(bytes((0x00, 0x00)))
        self._command(0x3C)
        self._data(bytes((0x05,)))
        self._command(0x21)
        self._data(bytes((0x00, 0x80)))
        self._command(0x18)
        self._data(bytes((0x80,)))
        self.wait_idle(timeout_ms)
        self.initialized = True

    def _enforce_refresh_interval(self):
        """Default to 180 s between completed normal refreshes.

        The 180 s interval follows the panel-manual recommendation supplied
        by the builder. Do not reduce it for fast/partial modes until the
        exact waveform mode has been qualified against its panel guidance.
        """
        if self.last_refresh_completed_ms is None:
            return
        elapsed = self._elapsed(self.last_refresh_completed_ms)
        remaining = self.min_refresh_interval_ms - elapsed
        if remaining > 0:
            self._sleep_ms(remaining)

    def wait_busy_cycle(self, timeout_ms=30000, assertion_timeout_ms=None):
        """Require BUSY to assert after activation and then return inactive."""
        if assertion_timeout_ms is None:
            assertion_timeout_ms = self.busy_assert_timeout_ms
        start = self._ticks_ms()
        while self.busy.value() != self.busy_active:
            if self._elapsed(start) >= assertion_timeout_ms:
                raise BusyCycleTimeout(
                    "e-paper BUSY did not assert within %d ms" % assertion_timeout_ms
                )
            self._sleep_ms(self.poll_ms)

        while self.busy.value() == self.busy_active:
            if self._elapsed(start) >= timeout_ms:
                raise BusyTimeout(
                    "e-paper BUSY did not release within %d ms" % timeout_ms
                )
            self._sleep_ms(self.poll_ms)
        self._sleep_ms(10)

    def refresh(self, timeout_ms=30000):
        if not self.initialized:
            raise EpaperError("call init() before refresh()")
        self._enforce_refresh_interval()
        self._command(0x22)
        self._data(bytes((0xF7,)))
        self._command(0x20)
        self.last_refresh_started_ms = self._ticks_ms()
        try:
            self.wait_busy_cycle(timeout_ms)
        except Exception:
            self.initialized = False
            raise
        self.last_refresh_completed_ms = self._ticks_ms()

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
        self.fill(white)
        self.display(timeout_ms=timeout_ms)

    def sleep(self):
        if not self.initialized:
            raise EpaperError("cannot sleep an uninitialised display")
        self._command(0x10)
        self._data(bytes((0x01,)))
        # Keep the 2-second settling delay from the working bench sequence.
        self._sleep_ms(2000)
        self.initialized = False
        self._framebuf = None

    def framebuf(self):
        """Return a MONO_HLSB FrameBuffer using the verified 128-pixel stride."""
        if self._framebuf is None:
            try:
                import framebuf
            except ImportError:
                raise EpaperError("MicroPython framebuf module is unavailable")
            fmt = getattr(framebuf, "MONO_HLSB", None)
            if fmt is None:
                raise EpaperError("framebuf.MONO_HLSB is unavailable")
            self._framebuf = framebuf.FrameBuffer(
                self.buffer, self.width, self.height, fmt, self.stride
            )
        return self._framebuf

    def text(self, value, x=0, y=0, colour=0):
        """Render built-in framebuf text; 0=black, 1=white."""
        self.framebuf().text(value, x, y, colour)

    def fill(self, white=True):
        self.buffer[:] = bytes((0xFF if white else 0x00,)) * self.frame_bytes

    def pixel(self, x, y, white):
        """Fallback pixel helper matching MONO_HLSB bit order."""
        if x < 0 or y < 0 or x >= self.width or y >= self.height:
            return
        index = y * self.stride_bytes + (x >> 3)
        mask = 1 << (x & 7)
        if white:
            self.buffer[index] |= mask
        else:
            self.buffer[index] &= (~mask) & 0xFF

    def line(self, x0, y0, x1, y1, white):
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
        """Copy packed MONO_HLSB pixels (least-significant bit first)."""
        source_stride_bytes = (image_width + 7) // 8
        if len(image) != source_stride_bytes * image_height:
            raise ValueError("source image has incorrect byte length")
        for iy in range(image_height):
            for ix in range(image_width):
                bit = image[iy * source_stride_bytes + (ix >> 3)] & (1 << (ix & 7))
                self.pixel(x + ix, y + iy, bool(bit))
