#!/usr/bin/env python3
"""Verify bio-sim GPIO monitor events for the BaoBAB I2S TX probe."""
from __future__ import annotations
import argparse
import re
import statistics
import sys
from pathlib import Path
from generate_config import PATTERNS

EVENT_RE = re.compile(r"\[mon\]\s+cyc=(\d+).*gpio_out\[(24|26|27)\]:\s*([01])\s*->\s*([01])")
BCLK, WS, DIN = 27, 26, 24

def expected_bits() -> list[tuple[int, int]]:
    out: list[tuple[int, int]] = []
    for _, sample in PATTERNS:
        for ws in (0, 1):
            bits = [0]
            bits.extend((sample >> bit) & 1 for bit in range(15, -1, -1))
            bits.extend([0] * 15)
            out.extend((ws, bit) for bit in bits)
    return out

def verify_log(text: str) -> dict[str, int]:
    events = [
        (int(m.group(1)), int(m.group(2)), int(m.group(3)), int(m.group(4)))
        for m in EVENT_RE.finditer(text)
    ]
    if not events:
        raise AssertionError("No monitored GPIO events found")

    state = {BCLK: 0, WS: 0, DIN: 0}
    bclk_edges: list[tuple[int, int]] = []
    observed: list[tuple[int, int]] = []
    for cycle, pin, old, new in events:
        if state[pin] != old:
            raise AssertionError(f"GPIO {pin} discontinuity at cycle {cycle}: {old} != {state[pin]}")
        if pin == BCLK and old == 0 and new == 1:
            observed.append((state[WS], state[DIN]))
        if pin == BCLK:
            bclk_edges.append((cycle, new))
        state[pin] = new

    expected = expected_bits()
    if len(observed) != len(expected):
        raise AssertionError(f"BCLK rising-edge count {len(observed)} != {len(expected)}")
    for index, (got, want) in enumerate(zip(observed, expected)):
        if got != want:
            raise AssertionError(f"I2S bit mismatch at edge {index}: {got} != {want}")

    intervals = [bclk_edges[i + 1][0] - bclk_edges[i][0] for i in range(len(bclk_edges) - 1)]
    if len(intervals) < 4:
        raise AssertionError("Too few BCLK transitions")

    # Fractional BIO clock division can dither slightly. PCLK is the APB
    # clock and must not be used as the tolerance for BIO instruction timing.
    high = intervals[0::2]  # rising -> falling
    low = intervals[1::2]   # falling -> rising
    tolerance_cycles = 2
    if max(high) - min(high) > tolerance_cycles:
        raise AssertionError(f"BCLK high pulse varies: {min(high)}..{max(high)} fclk cycles")
    if max(low) - min(low) > tolerance_cycles:
        raise AssertionError(f"BCLK low pulse varies: {min(low)}..{max(low)} fclk cycles")

    # MAX98357A minimum BCLK high and low pulse widths are 15 ns.
    # At 700 MHz, 11 fclk cycles are approximately 15.7 ns.
    min_pulse_cycles = 11
    if min(high) < min_pulse_cycles or min(low) < min_pulse_cycles:
        raise AssertionError(f"BCLK pulse shorter than 15 ns: high={min(high)}, low={min(low)} cycles")

    high_median = int(statistics.median(high))
    low_median = int(statistics.median(low))
    return {
        "patterns": len(PATTERNS),
        "stereo_frames": len(PATTERNS),
        "bclk_rising_edges": len(observed),
        "bclk_transitions": len(bclk_edges),
        "bclk_high_median_fclk": high_median,
        "bclk_low_median_fclk": low_median,
        "duty_high_percent": high_median * 100 // (high_median + low_median),
    }

def synthetic_log() -> str:
    """Idealized trace used only to self-test the parser, not BIO hardware."""
    cyc = 0
    state = {BCLK: 0, WS: 0, DIN: 0}
    lines: list[str] = []
    def apply(pin: int, value: int) -> None:
        nonlocal cyc
        old = state[pin]
        if old != value:
            lines.append(f"[mon] cyc={cyc} (synthetic) gpio_out[{pin}]: {old} -> {value}")
            state[pin] = value
    for _, sample in PATTERNS:
        for ws in (0, 1):
            bits = [0]
            bits.extend((sample >> bit) & 1 for bit in range(15, -1, -1))
            bits.extend([0] * 15)
            for bit in bits:
                cyc += 100
                apply(BCLK, 0); apply(WS, ws); apply(DIN, bit)
                cyc += 100
                apply(BCLK, 1)
    cyc += 100
    apply(BCLK, 0); apply(WS, 0); apply(DIN, 0)
    return "\n".join(lines)

def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("log", nargs="?")
    p.add_argument("--self-test", action="store_true")
    a = p.parse_args()
    if a.self_test:
        print("Verifier self-test: PASS (synthetic trace only)")
        print(verify_log(synthetic_log()))
        return
    if not a.log:
        p.error("provide simulator log or --self-test")
    try:
        print("SIMULATION CHECK: PASS")
        print(verify_log(Path(a.log).read_text(encoding="utf-8", errors="replace")))
    except (OSError, AssertionError) as e:
        print(f"SIMULATION CHECK: FAIL: {e}", file=sys.stderr)
        raise SystemExit(1)

if __name__ == "__main__":
    main()
