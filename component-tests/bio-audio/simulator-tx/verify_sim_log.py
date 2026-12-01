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
EXPECTED_QUANTUM_CYCLES = 114  # ceil(700 MHz / 6.144 MHz)
FRAME_BOUNDARY_QUANTUMS = 2
MAX_ALLOWED_BATCH_PAUSE = 20_000
PULSE_TOLERANCE_CYCLES = 2
FRAME_BOUNDARY_TOLERANCE_CYCLES = 4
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
    ws_high_cycle: int | None = None
    ws_fall_cycle: int | None = None
    falling_edges = 0
    frame_boundary_normal: list[int] = []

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
        bclk_changes_for_group = [
            (old, new) for pin, old, new in changes if pin == BCLK
        ]
        same_cycle_bclk_rise = any(old == 0 and new == 1 for old, new in bclk_changes_for_group)
        same_cycle_bclk_fall = any(old == 1 and new == 0 for old, new in bclk_changes_for_group)
        for pin, old, new in changes:
            if pin in (WS, DIN):
                if same_cycle_bclk_rise:
                    raise AssertionError(
                        f"GPIO {pin} changed on the BCLK rising edge at cycle {cycle}; "
                        "WS/DIN must be stable before the sampling edge"
                    )
                if before[BCLK] == 1 and not same_cycle_bclk_fall:
                    raise AssertionError(
                        f"GPIO {pin} changed while BCLK was HIGH at cycle {cycle}"
                    )
            if pin == WS:
                if old == 0 and new == 1:
                    ws_high_cycle = cycle
                elif old == 1 and new == 0 and ws_high_cycle is not None:
                    ws_fall_cycle = cycle
            state[pin] = new

        bclk_changes = bclk_changes_for_group
        if not bclk_changes:
            continue
        old, new = bclk_changes[0]

        if old == 0 and new == 1:
            current_rising_edge_number = len(observed) + 1
            if current_rising_edge_number == 1 and require_startup_ws:
                if (
                    ws_high_cycle is None
                    or ws_fall_cycle is None
                    or not (ws_high_cycle < ws_fall_cycle < cycle)
                ):
                    raise AssertionError(
                        "Startup framing: LRCLK must transition LOW->HIGH->LOW "
                        "strictly before the first BCLK rising edge"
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
                    frame_boundary_gaps += 1
                    nominal_boundary = FRAME_BOUNDARY_QUANTUMS * EXPECTED_QUANTUM_CYCLES
                    if duration > nominal_boundary + FRAME_BOUNDARY_TOLERANCE_CYCLES:
                        if duration > MAX_ALLOWED_BATCH_PAUSE:
                            raise AssertionError(
                                f"FIFO frame-boundary pause too long: {duration} cycles"
                            )
                        fifo_refill_pauses += 1
                    else:
                        if abs(duration - nominal_boundary) > FRAME_BOUNDARY_TOLERANCE_CYCLES:
                            raise AssertionError(
                                f"Unexpected frame-boundary low interval: {duration} cycles; "
                                f"expected about {nominal_boundary}"
                            )
                        frame_boundary_normal.append(duration)
                else:
                    if abs(duration - EXPECTED_QUANTUM_CYCLES) > PULSE_TOLERANCE_CYCLES:
                        raise AssertionError(
                            f"Unexpected in-frame BCLK LOW interval {duration} cycles; "
                            f"expected {EXPECTED_QUANTUM_CYCLES} +/- "
                            f"{PULSE_TOLERANCE_CYCLES}"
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
    bad_high = [p for p in high_pulses if abs(p - EXPECTED_QUANTUM_CYCLES) > PULSE_TOLERANCE_CYCLES]
    if bad_high:
        raise AssertionError(
            f"BCLK HIGH pulse outside {EXPECTED_QUANTUM_CYCLES} +/- "
            f"{PULSE_TOLERANCE_CYCLES} cycles: min={min(high_pulses)}, max={max(high_pulses)}"
        )
    bad_low = [p for p in low_pulses if abs(p - EXPECTED_QUANTUM_CYCLES) > PULSE_TOLERANCE_CYCLES]
    if bad_low:
        raise AssertionError(
            f"BCLK LOW pulse outside {EXPECTED_QUANTUM_CYCLES} +/- "
            f"{PULSE_TOLERANCE_CYCLES} cycles: min={min(low_pulses)}, max={max(low_pulses)}"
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
        "normal_frame_boundary_intervals": len(frame_boundary_normal),
        "fifo_refill_pauses": fifo_refill_pauses,
        "frame_boundary_low_min_fclk": min(frame_boundary_normal) if frame_boundary_normal else 0,
        "frame_boundary_low_max_fclk": max(frame_boundary_normal) if frame_boundary_normal else 0,
        "bclk_high_median_fclk": high_median,
        "bclk_low_median_fclk": low_median,
        "duty_high_percent": high_median * 100 // (high_median + low_median),
    }


def synthetic_log() -> str:
    """Synthetic verifier test: five safe batch gaps and same-cycle pin changes."""
    cycle = 0
    quantum = EXPECTED_QUANTUM_CYCLES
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
                cycle += quantum
                record(BCLK, 0)
                record(DIN, bit)
                record(WS, ws)
                cycle += quantum
                record(BCLK, 1)

        # In the real probe BCLK is parked LOW after each completed frame.
        cycle += quantum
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
        print("Verifier self-test: PASS (40 frames, 39 normal frame boundaries, 5 FIFO refill gaps)")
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
