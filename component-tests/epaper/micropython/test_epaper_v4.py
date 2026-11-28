import unittest

from epaper_v4 import EpaperV4, BusyTimeout, EpaperError, FRAME_BYTES, STRIDE


class Pin:
    def __init__(self, value=0):
        self.state = value

    def value(self, new=None):
        if new is not None:
            self.state = int(new)
        return self.state


class SPI:
    def __init__(self):
        self.writes = []

    def write(self, data):
        self.writes.append(bytes(data))


class FakeClock:
    def __init__(self):
        self.now = 0

    def sleep(self, ms):
        self.now += ms


class DriverTests(unittest.TestCase):
    def make_driver(self, busy=0):
        self.spi = SPI()
        self.clock = FakeClock()
        self.pins = [Pin(1), Pin(1), Pin(1), Pin(busy)]
        self.driver = EpaperV4(
            self.spi, self.pins[0], self.pins[1], self.pins[2], self.pins[3],
            sleep_ms=self.clock.sleep, poll_ms=5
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
        self.assertEqual(d.buffer[1 * 16], 0x00)
        self.assertEqual(d.buffer[16], 0x40)  # x=1 and x=2 and x=3 are set below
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
        for command in (b"\x12", b"\x01", b"\x11", b"\x44", b"\x45",
                        b"\x4e", b"\x4f", b"\x3c", b"\x21", b"\x18"):
            self.assertIn(command, flattened)

    def test_display_requires_init_and_exact_frame_size(self):
        d = self.make_driver()
        with self.assertRaises(EpaperError):
            d.display()
        d.init()
        with self.assertRaises(ValueError):
            d.display(bytearray(10))

    def test_busy_timeout_is_bounded(self):
        d = self.make_driver(busy=1)
        with self.assertRaises(BusyTimeout):
            d.wait_idle(timeout_ms=20)
        self.assertGreaterEqual(self.clock.now, 20)
        self.assertLess(self.clock.now, 100)

    def test_full_display_transfer(self):
        d = self.make_driver()
        d.init()
        before = len(self.spi.writes)
        d.display()
        self.assertIn(bytes((0xFF,)) * 4000, self.spi.writes[before:])

    def test_sleep_marks_driver_uninitialized(self):
        d = self.make_driver()
        d.init()
        d.sleep()
        self.assertFalse(d.initialized)


if __name__ == "__main__":
    unittest.main()
