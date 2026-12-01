#!/usr/bin/env python3
"""Generate a bio-sim JSON config for the BaoBAB I2S TX pattern sweep."""
from __future__ import annotations
import argparse
import json
import math
from pathlib import Path

PATTERNS: list[tuple[str, int]] = [
    ("all-zero", 0x0000),
    ("all-one", 0xFFFF),
    ("alternating-55", 0x5555),
    ("alternating-aa", 0xAAAA),
]
PATTERNS += [(f"walking-one-{bit}", 1 << (15 - bit)) for bit in range(16)]
PATTERNS += [(f"walking-zero-{bit}", 0xFFFF ^ (1 << (15 - bit))) for bit in range(16)]
PATTERNS += [("prbs-a5c3", 0xA5C3), ("prbs-6d2b", 0x6D2B),
             ("prbs-c96e", 0xC96E), ("prbs-3a95", 0x3A95)]

def make_config(fclk_mhz: float, quantum_hz: int, chunk_frames: int) -> dict:
    fclk_hz = int(round(fclk_mhz * 1_000_000))
    qperiod = math.ceil(fclk_hz / quantum_hz)
    commands: list[dict] = [
        {"cmd": "load", "core": 0, "bin": "sw/i2s_tx/i2s_tx.bin"},
        {"cmd": "clock", "core": 0, "style": "frac", "freq_hz": quantum_hz},
        {"cmd": "monitor", "signal": "gpio_out", "bit": 27},
        {"cmd": "monitor", "signal": "gpio_out", "bit": 26},
        {"cmd": "monitor", "signal": "gpio_out", "bit": 24},
        {"cmd": "fifo_write", "bank": 1, "data": [len(PATTERNS)]},
        {"cmd": "start", "cores": [0]},
    ]
    for offset in range(0, len(PATTERNS), chunk_frames):
        batch = PATTERNS[offset:offset + chunk_frames]
        commands.append({"cmd": "fifo_write", "bank": 1,
                         "data": [(sample & 0xFFFF) << 16 for _, sample in batch]})
        # Run just beyond the measured batch execution budget. A 4x margin
        # leaves hundreds of thousands of simulated idle cycles after FIFO1
        # empties and makes each batch boundary look like a very long clock stall.
        run_cycles = len(batch) * 128 * qperiod + 16 * qperiod
        commands.append({"cmd": "run", "cycles": run_cycles, "stop_on_trap": False})
    commands.append({"cmd": "fifo_read", "bank": 2, "count": 1})
    return {"fclk_mhz": fclk_mhz, "trace": {"file": "baobab-i2s-tx.fst"},
            "commands": commands}

def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--output", required=True)
    p.add_argument("--fclk-mhz", type=float, default=700.0)
    p.add_argument("--quantum-hz", type=int, default=6_144_000)
    p.add_argument("--chunk-frames", type=int, default=7)
    a = p.parse_args()
    if not 1 <= a.chunk_frames <= 7:
        p.error("--chunk-frames must be between 1 and 7 (FIFO depth is eight)")
    if a.quantum_hz <= 0 or a.fclk_mhz <= 0:
        p.error("clock frequencies must be positive")
    out = Path(a.output).expanduser()
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(make_config(a.fclk_mhz, a.quantum_hz, a.chunk_frames), indent=2) + "\n")
    print(f"Wrote {out}; {len(PATTERNS)} patterns; nominal BCLK={a.quantum_hz // 2} Hz; "
          f"nominal LRCLK={a.quantum_hz // 128} Hz")

if __name__ == "__main__":
    main()
