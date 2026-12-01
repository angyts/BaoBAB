#!/usr/bin/env python3
"""Verify bio-sim GPIO monitor events for the BaoBAB I2S TX probe."""
from __future__ import annotations

import argparse
import collections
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


def expected_bits(patterns: list[tuple[str, int]] = PATTERNS) -> list[tuple[int, int]]:
    result: list[tuple[int, int]] = []
    for _, sample in patterns:
        for ws in (0, 1):
            bits = [0]
            bits.extend((sample >> bit) & 1 for bit in range(15, -1, -1))
            bits.extend([0] * 15)
            result.extend((ws, bit) for bit in bits)
    return result


def verify_log(
    text: str,
    patterns: list[tuple[str, int]] = PATTERNS,
    *,
    require_startup_ws: bool = True,
) -> dict[str, int]:
    raw = [
        (int(m.group(1)), int(m.group(2)), int(m.group(3)), int(m.group(4)))
        for m in EVENT_RE.finditer(text)
    ]
    if not raw:
        raise AssertionError("No monitored GPIO events found")

    grouped: dict[int, list[tuple[int, int, int]]] = collections.defaultdict(list)
    for cycle, pin, old, new in raw:
        grouped[cycle].append((pin, old, new))

    state = {BCLK: 0, WS: 0, DIN: 0}
    observed: list[tuple[int, int]] = []
    high_pulses: list[int] = []
    low_pulses: list[int] = []
    frame_boundary_gaps = 0
    fifo_refill_pauses = 0
    last_bclk_cycle: int | None = None
    last_bclk_level: int | None = None
    ws_before_last_fall: int | None = None
    ws_high_seen_before_clock = False
    ws_fell_after_initial_high = False
    falling_edges = 0

    for cycle in sorted(grouped):
        changes = grouped[cycle]
        before = state.copy()
        seen: set[int] = set()

        # A monitor can print distinct GPIO pin changes at the same fclk
        # cycle. Apply the complete cycle atomically rather than letting log
        # line order determine which pin value is sampled at a BCLK edge.
        for pin, old, new in changes:
            if pin in seen:
                raise AssertionError(f"Multiple transitions for GPIO {pin} at cycle {cycle}")
            seen.add(pin)
            if state[pin] != old:
                raise AssertionError(
                    f"GPIO {pin} discontinuity at cycle {cycle}: "
                    f"log old={old}, expected={state[pin]}"
                )
        for pin, old, new in changes:
            if pin == WS:
                if old == 0 and new == 1:
                    ws_high_seen_before_clock = True
                elif old == 1 and new == 0 and ws_high_seen_before_clock:
                    ws_fell_after_initial_high = True
            state[pin] = new

        bclk_changes = [(old, new) for pin, old, new in changes if pin == BCLK]
        if not bclk_changes:
            continue
        old, new = bclk_changes[0]

        if old == 0 and new == 1:
            current_rising_edge_number = len(observed) + 1
            if current_rising_edge_number == 1 and require_startup_ws:
                if not ws_high_seen_before_clock or not ws_fell_after_initial_high:
                    raise AssertionError(
                        "Startup framing: LRCLK must be observed HIGH, then LOW "
                        "before the first BCLK rising edge"
                    )
            observed.append((state[WS], state[DIN]))
            if last_bclk_cycle is not None and last_bclk_level == 0:
                duration = cycle - last_bclk_cycle
                # BCLK is intentionally parked LOW after the right slot of
                # every stereo frame. That frame-boundary low interval is
                # longer than an ordinary in-slot low pulse even when FIFO
                # data is already available. Validate it separately.
                # The boundary interval is between rising edges 64 and 65
                # (128 and 129, ...). The WS transition from right to left is
                # applied at the BCLK falling edge that starts the next
                # delay-bit low phase, so inspect the WS value both before and
                # after that same-cycle GPIO update.
                at_frame_boundary = (
                    current_rising_edge_number > 1
                    and (current_rising_edge_number - 1) % 64 == 0
                )
                if at_frame_boundary:
                    if (
                        ws_before_last_fall != 1
                        or state[WS] != 0
                        or state[DIN] != 0
                    ):
                        raise AssertionError(
                            f"Invalid stereo-frame boundary ({duration} cycles): "
                            f"WS before park fall={ws_before_last_fall}, "
                            f"WS at next BCLK rise={state[WS]}, DIN={state[DIN]}"
                        )
                    if duration > MAX_ALLOWED_BATCH_PAUSE:
                        raise AssertionError(
                            f"Frame-boundary low interval too long: {duration} cycles"
                        )
                    frame_boundary_gaps += 1
                    if duration > MAX_NORMAL_HALF_CYCLE:
                        fifo_refill_pauses += 1
                else:
                    if duration > MAX_NORMAL_HALF_CYCLE:
                        raise AssertionError(
                            f"Unexpected low-clock pause inside I2S frame "
                            f"({duration} cycles at edge {len(observed)})"
                        )
                    low_pulses.append(duration)
        elif old == 1 and new == 0:
            falling_edges += 1
            if last_bclk_cycle is not None and last_bclk_level == 1:
                high_pulses.append(cycle - last_bclk_cycle)
            ws_before_last_fall = before[WS]

        last_bclk_cycle = cycle
        last_bclk_level = new

    expected = expected_bits(patterns)
    if len(observed) != len(expected):
        raise AssertionError(
            f"BCLK rising edges {len(observed)} != {len(expected)} "
            f"({len(patterns)} frames x 64 clocks)"
        )
    if falling_edges != len(observed):
        raise AssertionError(
            f"BCLK falling edges {falling_edges} != rising edges {len(observed)}"
        )
    if state[BCLK] != 0:
        raise AssertionError("BCLK must finish LOW")
    for index, (got, want) in enumerate(zip(observed, expected)):
        if got != want:
            raise AssertionError(
                f"I2S mismatch at edge {index}: got WS/DIN={got}, expected={want}"
            )

    if not high_pulses or not low_pulses:
        raise AssertionError("Insufficient normal BCLK pulse measurements")
    if max(high_pulses) - min(high_pulses) > PULSE_TOLERANCE_CYCLES:
        raise AssertionError(
            f"BCLK high pulse varies: {min(high_pulses)}..{max(high_pulses)} fclk cycles"
        )
    if max(low_pulses) - min(low_pulses) > PULSE_TOLERANCE_CYCLES:
        raise AssertionError(
            f"BCLK low pulse varies: {min(low_pulses)}..{max(low_pulses)} fclk cycles"
        )
    if min(high_pulses) < MIN_PULSE_CYCLES or min(low_pulses) < MIN_PULSE_CYCLES:
        raise AssertionError(
            f"BCLK pulse under 15 ns: high_min={min(high_pulses)}, "
            f"low_min={min(low_pulses)} cycles"
        )

    high_median = int(statistics.median(high_pulses))
    low_median = int(statistics.median(low_pulses))
    return {
        "patterns": len(patterns),
        "stereo_frames": len(patterns),
        "bclk_rising_edges": len(observed),
        "bclk_falling_edges": falling_edges,
        "bclk_high_pulses": len(high_pulses),
        "bclk_low_pulses": len(low_pulses),
        "frame_boundary_low_intervals": frame_boundary_gaps,
        "fifo_refill_pauses": fifo_refill_pauses,
        "bclk_high_median_fclk": high_median,
        "bclk_low_median_fclk": low_median,
        "duty_high_percent": high_median * 100 // (high_median + low_median),
    }


def synthetic_log() -> str:
    """Synthetic verifier test: five safe batch gaps and same-cycle pin changes."""
    cycle = 0
    # The verifier models reset GPIO output as all-low. The real program
    # explicitly moves WS/LRCLK HIGH before the first FIFO word is consumed.
    state = {BCLK: 0, WS: 0, DIN: 0}
    lines: list[str] = [
        f"[mon] cyc={cycle} (synthetic) gpio_out[{WS}]: 0 -> 1"
    ]
    state[WS] = 1

    def record(pin: int, value: int, *, same_cycle: bool = False) -> None:
        nonlocal cycle
        old = state[pin]
        if old == value:
            return
        lines.append(
            f"[mon] cyc={cycle} (synthetic) gpio_out[{pin}]: {old} -> {value}"
        )
        state[pin] = value

    for frame_index, (_, sample) in enumerate(PATTERNS):
        for ws in (0, 1):
            bits = [0]
            bits.extend((sample >> bit) & 1 for bit in range(15, -1, -1))
            bits.extend([0] * 15)
            for bit_index, bit in enumerate(bits):
                # Match emit_bit(): lower BCLK and establish DIN/WS first.
                # At the first bit of a slot, WS may change while BCLK is
                # already LOW; only after another quantum does BCLK rise.
                cycle += 100
                record(BCLK, 0)
                record(DIN, bit)
                record(WS, ws)
                cycle += 100
                record(BCLK, 1)

        # In the real probe BCLK is parked LOW after each completed frame.
        cycle += 100
        record(BCLK, 0)
        if (frame_index + 1) % 7 == 0 and frame_index + 1 < len(PATTERNS):
            cycle += 1_500  # bounded FIFO refill gap while BCLK remains LOW

    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("log", nargs="?")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        report = verify_log(synthetic_log())
        print("Verifier self-test: PASS (40 complete frames, 39 frame boundaries, 5 FIFO refill gaps)")
        print(report)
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
