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
    events = [(int(m[1]), int(m[2]), int(m[3]), int(m[4]))
              for m in EVENT_RE.finditer(text)]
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
        raise AssertionError(f"rising-edge count {len(observed)} != {len(expected)}")
    for i, (got, want) in enumerate(zip(observed, expected)):
        if got != want:
            raise AssertionError(f"bit mismatch at edge {i}: got {got}, expected {want}")
    intervals = [bclk_edges[i+1][0] - bclk_edges[i][0] for i in range(len(bclk_edges)-1)]
    if len(intervals) < 4:
        raise AssertionError("too few BCLK transitions")
    imin, imax = min(intervals), max(intervals)
    imed = int(statistics.median(intervals))
    # At 700 MHz, pclk = fclk/16. Fractional divider quantization can
    # dither one PCLK interval; larger spread indicates missed quantum timing.
    if imax - imin > 16:
        raise AssertionError(f"non-uniform BCLK intervals: min={imin}, max={imax}, median={imed}")
    high = intervals[0::2]
    low = intervals[1::2]
    hmed = int(statistics.median(high))
    lmed = int(statistics.median(low))
    if abs(hmed - lmed) > 16:
        raise AssertionError(f"unbalanced BCLK duty: high={hmed}, low={lmed}")
    return {"patterns": len(PATTERNS), "stereo_frames": len(PATTERNS),
            "rising_edges": len(observed), "bclk_transitions": len(bclk_edges),
            "interval_min_fclk": imin, "interval_max_fclk": imax,
            "interval_median_fclk": imed, "high_median_fclk": hmed,
            "low_median_fclk": lmed}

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
