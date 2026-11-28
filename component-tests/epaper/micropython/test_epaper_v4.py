import sys
import types
import unittest
from unittest.mock import patch

from epaper_v4 import (
    EpaperV4, BusyTimeout, BusyCycleTimeout, EpaperError,
    FRAME_BYTES, STRIDE,
)


class Pin:
    def __init__(self, value=0):
        self.state = value
        self.release_after_reads = None

    def value(self, new=None):
        if new is not None:
            self.state = int(new)
        elif self.state and self.release_after_reads is not None:
            if self.release_after_reads <= 0:
                self.state = 0
                self.release_after_reads = None
            else:
                self.release_after_reads -= 1
        return self.state


class SPI:
    def __init__(self):
        self.writes = []
        self.busy_pin = None

    def write(self, data):
        payload = bytes(data)
        self.writes.append(payload)
        # The mock panel asserts BUSY when display update activation is sent.
        if payload == b"\x20" and self.busy_pin is not None:
            self.busy_pin.state = 1
            self.busy_pin.release_after_reads = 1


class FakeClock:
    def __init__(self):
        self.now = 0

    def sleep(self, milliseconds):
        self.now += milliseconds


class DriverTests(unittest.TestCase):
    def make_driver(self, busy=0, min_refresh_interval_ms=1000):
        self.spi = SPI()
        self.clock = FakeClock()
        self.pins = [Pin(1), Pin(1), Pin(1), Pin(busy)]
        self.spi.busy_pin = self.pins[3]
        self.driver = EpaperV4(
            self.spi, self.pins[0], self.pins[1], self.pins[2], self.pins[3],
            sleep_ms=self.clock.sleep,
            poll_ms=5,
            ticks_ms=lambda: self.clock.now,
            min_refresh_interval_ms=min_refresh_interval_ms,
        )
        return self.driver

    def test_frame_geometry(self):
        self.assertEqual(STRIDE, 16)
        self.assertEqual(FRAME_BYTES, 4000)
        self.assertEqual(len(self.make_driver().buffer), 4000)

    def test_pixel_msb_first_and_clipping(self):
        d = self.make_driver()
        d.fill(True)
        d.pixel(0, 0, False)
        d.pixel(7, 0, False)
        d.pixel(8, 0, False)
        d.pixel(-1, 0, False)
        self.assertEqual(d.buffer[0], 0x7E)
        self.assertEqual(d.buffer[1], 0x7F)
        self.assertEqual(d.buffer[2], 0xFF)

    def test_fill_and_rectangle(self):
        d = self.make_driver()
        d.fill(False)
        d.rect(1, 1, 3, 2, True, filled=True)
        self.assertEqual(d.buffer[16], 0x70)

    def test_command_data_dc_and_cs(self):
        d = self.make_driver()
        d._command(0x12)
        self.assertEqual(self.spi.writes[-1], b"\x12")
        self.assertEqual(self.pins[1].value(), 0)
        self.assertEqual(self.pins[0].value(), 1)
        d._data(b"abc")
        self.assertEqual(self.spi.writes[-1], b"abc")
        self.assertEqual(self.pins[1].value(), 1)
        self.assertEqual(self.pins[0].value(), 1)

    def test_init_sequence(self):
        d = self.make_driver()
        d.init()
        self.assertTrue(d.initialized)
        flattened = b"".join(self.spi.writes)
        for command in (
            b"\x12", b"\x01", b"\x11", b"\x44", b"\x45",
            b"\x4e", b"\x4f", b"\x3c", b"\x21", b"\x18",
        ):
            self.assertIn(command, flattened)

    def test_display_requires_init_and_exact_frame_size(self):
        d = self.make_driver()
        with self.assertRaises(EpaperError):
            d.display()
        d.init()
        with self.assertRaises(ValueError):
            d.display(bytearray(10))

    def test_busy_idle_timeout_is_bounded(self):
        d = self.make_driver(busy=1)
        with self.assertRaises(BusyTimeout):
            d.wait_idle(timeout_ms=20)
        self.assertGreaterEqual(self.clock.now, 20)
        self.assertLess(self.clock.now, 100)

    def test_busy_cycle_requires_assertion(self):
        d = self.make_driver()
        with self.assertRaises(BusyCycleTimeout):
            d.wait_busy_cycle(timeout_ms=20, assertion_timeout_ms=10)

    def test_full_display_transfer_observes_busy_cycle(self):
        d = self.make_driver()
        d.init()
        before = len(self.spi.writes)
        d.display()
        self.assertIn(bytes((0xFF,)) * 4000, self.spi.writes[before:])
        self.assertIsNotNone(d.last_refresh_completed_ms)

    def test_refresh_interval_guard(self):
        d = self.make_driver()
        d.init()
        d.display()
        first_completed = self.clock.now
        d.display()
        self.assertGreaterEqual(self.clock.now - first_completed, 1000)


    def test_framebuf_view_and_text_use_builtin_module(self):
        d = self.make_driver()
        calls = []

        class FakeFrameBuffer:
            def __init__(self, buffer, width, height, fmt):
                self.buffer = buffer
                self.width = width
                self.height = height
                self.fmt = fmt

            def text(self, value, x, y, colour):
                calls.append((value, x, y, colour))

        fake_module = types.SimpleNamespace(
            MONO_HMSB=7,
            FrameBuffer=FakeFrameBuffer,
        )
        with patch.dict(sys.modules, {"framebuf": fake_module}):
            fb = d.framebuf()
            d.text("Hello World", 2, 3, white=True)
            self.assertIs(fb.buffer, d.buffer)
            self.assertEqual((fb.width, fb.height, fb.fmt), (122, 250, 7))
            self.assertEqual(calls, [("Hello World", 2, 3, 1)])

    def test_sleep_marks_driver_uninitialized_and_waits(self):
        d = self.make_driver()
        d.init()
        before = self.clock.now
        d.sleep()
        self.assertFalse(d.initialized)
        self.assertGreaterEqual(self.clock.now - before, 2000)


if __name__ == "__main__":
    unittest.main()
