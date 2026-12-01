#!/usr/bin/env python3
"""Verify bio-sim GPIO monitor events for the BaoBAB I2S TX probe."""
from __future__ import annotations

import argparse
import re
import statistics
import sys
from pathlib import Path

from generate_config import PATTERNS

EVENT_RE = re.compile(
    r"\[mon\]\s+cyc=(\d+).*gpio_out\[(24|26|27)\]:\s*([01])\s*->\s*([01])"
)
BCLK, WS, DIN = 27, 26, 24
MAX_NORMAL_HALF_CYCLE = 250
MAX_ALLOWED_BATCH_PAUSE = 20_000
PULSE_TOLERANCE_CYCLES = 2
MIN_PULSE_CYCLES = 11  # 15 ns at 700 MHz.


def expected_bits() -> list[tuple[int, int]]:
    expected: list[tuple[int, int]] = []
    for _, sample in PATTERNS:
        for ws in (0, 1):
            bits = [0]
            bits.extend((sample >> bit) & 1 for bit in range(15, -1, -1))
            bits.extend([0] * 15)
            expected.extend((ws, bit) for bit in bits)
    return expected


def verify_log(text: str) -> dict[str, int]:
    events = [
        (int(m.group(1)), int(m.group(2)), int(m.group(3)), int(m.group(4)))
        for m in EVENT_RE.finditer(text)
    ]
    if not events:
        raise AssertionError("No monitored GPIO events found")

    state = {BCLK: 0, WS: 0, DIN: 0}
    observed: list[tuple[int, int]] = []
    high_pulses: list[int] = []
    low_pulses: list[int] = []
    batch_pauses = 0
    last_bclk_cycle: int | None = None
    last_bclk_state: int | None = None
    ws_at_fall: int | None = None

    for cycle, pin, old, new in events:
        if state[pin] != old:
            raise AssertionError(
                f"GPIO {pin} discontinuity at cycle {cycle}: {old} != {state[pin]}. "
                "Keep simulator stdout and stderr in separate files; merging them "
                "can corrupt monitor lines."
            )

        if pin == BCLK:
            if old == 0 and new == 1:
                observed.append((state[WS], state[DIN]))
                if last_bclk_state == 0 and last_bclk_cycle is not None:
                    duration = cycle - last_bclk_cycle
                    if duration > MAX_NORMAL_HALF_CYCLE:
                        # A FIFO refill gap is legal only while BCLK is LOW,
                        # WS is moved from right to left, and DIN stays low.
                        if ws_at_fall != 1 or state[WS] != 0 or state[DIN] != 0:
                            raise AssertionError(
                                f"Unexpected BCLK-low pause of {duration} cycles "
                                f"(WS at fall={ws_at_fall}, WS at rise={state[WS]}, "
                                f"DIN={state[DIN]})"
                            )
                        if duration > MAX_ALLOWED_BATCH_PAUSE:
                            raise AssertionError(
                                f"FIFO batch pause too long: {duration} cycles"
                            )
                        batch_pauses += 1
                    else:
                        low_pulses.append(duration)
            elif old == 1 and new == 0:
                if last_bclk_state == 1 and last_bclk_cycle is not None:
                    high_pulses.append(cycle - last_bclk_cycle)
                ws_at_fall = state[WS]

            last_bclk_cycle = cycle
            last_bclk_state = new

        state[pin] = new

    expected = expected_bits()
    if len(observed) != len(expected):
        raise AssertionError(
            f"BCLK rising-edge count {len(observed)} != {len(expected)}"
        )
    for index, (got, want) in enumerate(zip(observed, expected)):
        if got != want:
            raise AssertionError(
                f"I2S bit mismatch at edge {index}: got {got}, expected {want}"
            )

    if not high_pulses or not low_pulses:
        raise AssertionError("Insufficient BCLK high/low pulse measurements")

    if max(high_pulses) - min(high_pulses) > PULSE_TOLERANCE_CYCLES:
        raise AssertionError(
            f"BCLK high pulse varies: {min(high_pulses)}.."
            f"{max(high_pulses)} fclk cycles"
        )
    if max(low_pulses) - min(low_pulses) > PULSE_TOLERANCE_CYCLES:
        raise AssertionError(
            f"BCLK low pulse varies: {min(low_pulses)}.."
            f"{max(low_pulses)} fclk cycles"
        )
    if min(high_pulses) < MIN_PULSE_CYCLES or min(low_pulses) < MIN_PULSE_CYCLES:
        raise AssertionError(
            f"BCLK pulse shorter than 15 ns: high_min={min(high_pulses)}, "
            f"low_min={min(low_pulses)} cycles"
        )

    high_median = int(statistics.median(high_pulses))
    low_median = int(statistics.median(low_pulses))
    return {
        "patterns": len(PATTERNS),
        "stereo_frames": len(PATTERNS),
        "bclk_rising_edges": len(observed),
        "bclk_high_pulses": len(high_pulses),
        "bclk_low_pulses": len(low_pulses),
        "fifo_batch_pauses": batch_pauses,
        "bclk_high_median_fclk": high_median,
        "bclk_low_median_fclk": low_median,
        "duty_high_percent": high_median * 100 // (high_median + low_median),
    }


def synthetic_log() -> str:
    """Idealized continuous trace used only to self-test the parser."""
    cycle = 0
    state = {BCLK: 0, WS: 0, DIN: 0}
    lines: list[str] = []

    def apply(pin: int, value: int) -> None:
        nonlocal cycle
        old = state[pin]
        if old != value:
            lines.append(
                f"[mon] cyc={cycle} (synthetic) gpio_out[{pin}]: {old} -> {value}"
            )
            state[pin] = value

    for _, sample in PATTERNS:
        for ws in (0, 1):
            bits = [0]
            bits.extend((sample >> bit) & 1 for bit in range(15, -1, -1))
            bits.extend([0] * 15)
            for bit in bits:
                cycle += 100
                apply(BCLK, 0)
                apply(WS, ws)
                apply(DIN, bit)
                cycle += 100
                apply(BCLK, 1)
    cycle += 100
    apply(BCLK, 0)
    apply(WS, 0)
    apply(DIN, 0)
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("log", nargs="?")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        print("Verifier self-test: PASS (synthetic trace only)")
        print(verify_log(synthetic_log()))
        return
    if not args.log:
        parser.error("provide simulator log or --self-test")
    try:
        report = verify_log(
            Path(args.log).read_text(encoding="utf-8", errors="replace")
        )
        print("SIMULATION CHECK: PASS")
        print(report)
    except (OSError, AssertionError) as error:
        print(f"SIMULATION CHECK: FAIL: {error}", file=sys.stderr)
        raise SystemExit(1)


if __name__ == "__main__":
    main()
