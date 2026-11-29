# Physical smoke test for the blue V1.5 e-paper board.
# Run from the MicroPython REPL with epaper_v4.py and this file on the device.
# The original known-good REPL block is preserved separately and unchanged.

import time
from epaper_v4 import EpaperV4, FRAME_BYTES


NORMAL_REFRESH_INTERVAL_MS = 180000
BUSY_TIMEOUT_MS = 30000


def _sleep_ms(milliseconds):
    if hasattr(time, "sleep_ms"):
        time.sleep_ms(milliseconds)
    else:
        time.sleep(milliseconds / 1000.0)


def _ticks_ms():
    if hasattr(time, "ticks_ms"):
        return time.ticks_ms()
    return int(time.monotonic() * 1000)


def _ticks_diff(new, old):
    if hasattr(time, "ticks_diff"):
        return time.ticks_diff(new, old)
    return new - old


def _wait_with_countdown(milliseconds):
    """Wait without refreshing faster than the normal-operation interval."""
    remaining = milliseconds
    while remaining > 0:
        chunk = 1000 if remaining > 1000 else remaining
        _sleep_ms(chunk)
        remaining -= chunk
        if remaining > 0:
            print("  refresh cooldown: %d s remaining" %
                  ((remaining + 999) // 1000))


def _confirm_visible(description):
    answer = input("Can you see %s? Type y to PASS, anything else to FAIL: " %
                   description)
    if answer.strip().lower() != "y":
        raise RuntimeError("Visual confirmation failed: %s" % description)
    print("PASS: visual check — %s" % description)


def _run_refresh(epd, label, visual_description):
    start = _ticks_ms()
    busy_before = epd.busy.value()
    if busy_before == epd.busy_active:
        raise RuntimeError("BUSY is already active before %s refresh" % label)

    epd.display(timeout_ms=BUSY_TIMEOUT_MS)
    elapsed = _ticks_diff(_ticks_ms(), start)

    if epd.busy.value() == epd.busy_active:
        raise RuntimeError("BUSY is still active after %s refresh" % label)
    if epd.last_refresh_completed_ms is None:
        raise RuntimeError("Driver did not record refresh completion")

    print("PASS: %s refresh completed in %d ms; BUSY asserted and released" %
          (label, elapsed))
    _confirm_visible(visual_description)


def run():
    # Import here so the source can also be syntax-checked on a host computer.
    from machine import Pin, SoftSPI

    print("")
    print("BaoBAB — blue V1.5 e-paper hardware smoke test")
    print("Normal full-refresh interval: %d seconds" %
          (NORMAL_REFRESH_INTERVAL_MS // 1000))
    print("This test changes the physical display three times.")
    print("Keep the working wiring unchanged. Do not connect the joystick matrix.")
    print("")

    # Exact pin declarations from the physically demonstrated REPL setup.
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

    epd = EpaperV4(
        spi=spi,
        cs=cs,
        dc=dc,
        rst=rst,
        busy=busy,
        min_refresh_interval_ms=NORMAL_REFRESH_INTERVAL_MS,
        busy_active=1,
        busy_assert_timeout_ms=2000
    )

    passed = 0
    failed = 0
    try:
        print("[1/5] Checking framebuffer dimensions...")
        if len(epd.buffer) != FRAME_BYTES or FRAME_BYTES != 4000:
            raise RuntimeError("Expected a 4,000-byte framebuffer")
        print("PASS: 122x250 display, 128-pixel framebuf stride, 4,000 bytes")
        passed += 1

        print("[2/5] Resetting and initializing controller...")
        busy_level = busy.value()
        print("  BUSY before init: %d (1=busy, 0=idle)" % busy_level)
        epd.init(timeout_ms=BUSY_TIMEOUT_MS)
        if not epd.initialized:
            raise RuntimeError("Driver did not enter initialized state")
        if busy.value() != 0:
            raise RuntimeError("BUSY did not return to idle after init")
        print("PASS: reset, initialization and idle BUSY")
        passed += 1

        print("[3/5] Full white refresh...")
        epd.fill(True)
        _run_refresh(epd, "white", "a uniformly white display")
        passed += 1

        print("")
        print("The driver will enforce a 180-second interval before the next")
        print("normal full refresh. Leave the board powered and do not touch wires.")
        _wait_with_countdown(NORMAL_REFRESH_INTERVAL_MS)

        print("[4/5] Full black refresh...")
        epd.fill(False)
        _run_refresh(epd, "black", "a uniformly black display")
        passed += 1

        print("")
        print("The driver will again enforce a 180-second interval.")
        _wait_with_countdown(NORMAL_REFRESH_INTERVAL_MS)

        print("[5/5] Framebuf graphics and text...")
        fb = epd.framebuf()
        fb.fill(1)  # white background
        fb.text("BaoBAB V1.5", 2, 2, 0)
        fb.text("Hello World", 2, 18, 0)
        fb.rect(2, 36, 118, 70, 0)
        fb.line(2, 36, 119, 105, 0)
        fb.line(2, 105, 119, 36, 0)
        fb.rect(8, 114, 30, 24, 0)
        fb.rect(84, 114, 30, 24, 0)
        epd.display(timeout_ms=BUSY_TIMEOUT_MS)
        if epd.busy.value() != 0:
            raise RuntimeError("BUSY did not return to idle after graphics refresh")
        print("PASS: framebuf transfer and BUSY cycle")
        _confirm_visible("BaoBAB V1.5, Hello World, rectangle and diagonal lines")
        passed += 1

        print("")
        print("All physical display checks completed.")
        print("The display remains initialized. No deep-sleep command was sent.")
        print("PASS count: %d" % passed)
        return True

    except Exception as exc:
        failed += 1
        print("")
        print("FAIL: %s" % exc)
        print("The test stopped to avoid issuing further refresh commands.")
        print("Check BUSY, wiring, power and the visible panel before retrying.")
        print("PASS count before failure: %d" % passed)
        print("FAIL count: %d" % failed)
        raise
    finally:
        # Leave the active-low chip select deasserted even after an error.
        try:
            cs.value(1)
            dc.value(1)
        except Exception:
            pass


if __name__ == "__main__":
    run()
