#!/usr/bin/env python3
"""Run the full BIO I2S TX simulator matrix in isolated simulator instances.

The runner keeps the 40 single-frame protocol vectors separate (no FIFO
starvation), then tests a 110-sample, one-period 440 Hz PCM sequence, deliberate FIFO
starvation/resume, the 40-vector chunked stream, and invalid frame counts.
It does not flash or modify Xous firmware.
"""
from __future__ import annotations

import argparse
import json
import math
import re
import subprocess
from pathlib import Path
from typing import Callable

from generate_config import PATTERNS, make_config
from verify_sim_log import verify_log

FCLK_MHZ = 700.0
QUANTUM_HZ = 6_144_000
QPERIOD = math.ceil(FCLK_MHZ * 1_000_000 / QUANTUM_HZ)
BAD_FRAME_COUNT = "0xbad00001"


def sample_word(sample: int) -> int:
    return (sample & 0xFFFF) << 16


def base_commands(binary: str) -> list[dict]:
    return [
        {"cmd": "load", "core": 0, "bin": binary},
        {"cmd": "clock", "core": 0, "style": "frac", "freq_hz": QUANTUM_HZ},
        {"cmd": "monitor", "signal": "gpio_out", "bit": 27},
        {"cmd": "monitor", "signal": "gpio_out", "bit": 26},
        {"cmd": "monitor", "signal": "gpio_out", "bit": 24},
    ]


def single_batch_config(patterns: list[tuple[str, int]], binary: str) -> dict:
    if not 1 <= len(patterns) <= 7:
        raise ValueError("A single unstarved FIFO batch must contain 1..7 frames")
    commands = base_commands(binary)
    commands.append({
        "cmd": "fifo_write",
        "bank": 1,
        "data": [len(patterns)] + [sample_word(value) for _, value in patterns],
    })
    commands.append({"cmd": "start", "cores": [0]})
    commands.append({
        "cmd": "run",
        "cycles": (len(patterns) * 128 + 32) * QPERIOD,
        "stop_on_trap": True,
    })
    commands.append({"cmd": "fifo_read", "bank": 2, "count": 1})
    return {"fclk_mhz": FCLK_MHZ, "commands": commands}


def starvation_config(first: int, second: int, binary: str) -> dict:
    commands = base_commands(binary)
    commands.extend([
        {"cmd": "fifo_write", "bank": 1, "data": [2]},
        {"cmd": "fifo_write", "bank": 1, "data": [sample_word(first)]},
        {"cmd": "start", "cores": [0]},
        # One full frame plus an idle allowance. The BIO core should complete
        # frame 1, park BCLK LOW, then block waiting for frame 2.
        {"cmd": "run", "cycles": (128 + 48) * QPERIOD, "stop_on_trap": True},
        {"cmd": "fifo_write", "bank": 1, "data": [sample_word(second)]},
        {"cmd": "run", "cycles": (128 + 32) * QPERIOD, "stop_on_trap": True},
        {"cmd": "fifo_read", "bank": 2, "count": 1},
    ])
    return {"fclk_mhz": FCLK_MHZ, "commands": commands}


def invalid_count_config(frame_count: int, binary: str) -> dict:
    commands = base_commands(binary)
    commands.extend([
        {"cmd": "fifo_write", "bank": 1, "data": [frame_count]},
        {"cmd": "start", "cores": [0]},
        {"cmd": "run", "cycles": 16 * QPERIOD, "stop_on_trap": True},
        {"cmd": "fifo_read", "bank": 2, "count": 1},
    ])
    return {"fclk_mhz": FCLK_MHZ, "commands": commands}


def result_token(log_text: str) -> str | None:
    matches = re.findall(r"\[fifo_read\]\s+\[0\]\s+=\s+(0x[0-9a-fA-F]+)", log_text)
    return matches[-1].lower() if matches else None


def run_case(
    name: str,
    config: dict,
    patterns: list[tuple[str, int]] | None,
    *,
    sim: Path,
    root: Path,
    output_dir: Path,
    predicate: Callable[[str], None] | None = None,
    expected_fifo_refill_pauses: int = 0,
) -> tuple[bool, str]:
    config_path = output_dir / f"{name}.json"
    log_path = output_dir / f"{name}.log"
    progress_path = output_dir / f"{name}.progress.log"
    config_path.write_text(json.dumps(config, indent=2) + "\n")
    with log_path.open("w") as stdout, progress_path.open("w") as stderr:
        completed = subprocess.run(
            [str(sim), str(config_path)],
            cwd=root,
            stdout=stdout,
            stderr=stderr,
            check=False,
        )
    if completed.returncode != 0:
        return False, f"simulator exited {completed.returncode}; log: {log_path}"
    text = log_path.read_text(encoding="utf-8", errors="replace")
    if predicate is not None:
        try:
            predicate(text)
        except AssertionError as error:
            return False, f"{error}; log: {log_path}"
        return True, f"log: {log_path}"
    if patterns is None:
        return False, "internal runner error: no waveform patterns or result predicate"
    try:
        result = verify_log(text, patterns)
        if result["fifo_refill_pauses"] != expected_fifo_refill_pauses:
            raise AssertionError(
                f"FIFO refill pauses {result['fifo_refill_pauses']} != "
                f"expected {expected_fifo_refill_pauses}"
            )
        token = result_token(text)
        if token is None:
            raise AssertionError("BIO completion FIFO returned no token")
        if token == BAD_FRAME_COUNT:
            raise AssertionError("BIO returned BAD_FRAME_COUNT")
        return True, f"{result}; completion={token}; log: {log_path}"
    except AssertionError as error:
        return False, f"{error}; log: {log_path}"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bio-sim", type=Path, default=Path.cwd())
    parser.add_argument("--simulator", default="./simulate")
    parser.add_argument("--binary", default="sw/i2s_tx/i2s_tx.bin")
    parser.add_argument("--output-dir", type=Path, default=Path("/tmp/baobab-i2s-suite"))
    args = parser.parse_args()

    root = args.bio_sim.expanduser().resolve()
    sim = Path(args.simulator).expanduser()
    if not sim.is_absolute():
        sim = (root / sim).resolve()
    binary = root / args.binary
    if not sim.is_file():
        parser.error(f"simulator not found: {sim}")
    if not binary.is_file():
        parser.error(f"BIO binary not found: {binary}")
    output_dir = args.output_dir.expanduser().resolve()
    output_dir.mkdir(parents=True, exist_ok=True)

    results: list[tuple[str, bool, str]] = []

    # 1. Each bit-pattern vector is run alone. This isolates wire framing and
    # data ordering from host FIFO refill behaviour.
    for index, pattern in enumerate(PATTERNS, 1):
        name, sample = pattern
        ok, detail = run_case(
            f"pattern-{index:02d}-{name}",
            single_batch_config([pattern], args.binary),
            [pattern],
            sim=sim,
            root=root,
            output_dir=output_dir,
        )
        results.append((f"single-frame {name}", ok, detail))
        print(f"[{'PASS' if ok else 'FAIL'}] single-frame {name}: {detail}")

    # 2. One 110-sample, peak-512 one-period sequence of a 440 Hz sine at 48 kHz.
    # The current kernel's max frame count is 128; feed seven-word FIFO chunks.
    # This is a digital PCM serialization test, not a claim of audible sound.
    tone = [
        (f"tone440-{n}", round(512 * math.sin(2 * math.pi * 440 * n / 48_000)))
        for n in range(110)
    ]
    ok, detail = run_case(
        "tone440-one-period-110-sample-stream",
        make_config(FCLK_MHZ, QUANTUM_HZ, 7, patterns=tone),
        tone,
        sim=sim,
        root=root,
        output_dir=output_dir,
        expected_fifo_refill_pauses=15,
    )
    results.append(("110-sample 440 Hz PCM cycle", ok, detail))
    print(f"[{'PASS' if ok else 'FAIL'}] 110-sample 440 Hz PCM cycle: {detail}")

    # 3. Deliberately starve FIFO1 between two frames. The same waveform
    # verifier checks the sample order and legal LOW-clock resume boundary.
    starvation = [("starve-first", 0xA55A), ("starve-second", 0x5AA5)]
    ok, detail = run_case(
        "fifo-starvation-resume",
        starvation_config(starvation[0][1], starvation[1][1], args.binary),
        starvation,
        sim=sim,
        root=root,
        output_dir=output_dir,
        expected_fifo_refill_pauses=1,
    )
    results.append(("FIFO starvation/resume", ok, detail))
    print(f"[{'PASS' if ok else 'FAIL'}] FIFO starvation/resume: {detail}")

    # 4. Full pattern matrix with seven-word host refill batches.
    full_cfg = make_config(FCLK_MHZ, QUANTUM_HZ, 7)
    full_cfg["commands"][0]["bin"] = args.binary
    ok, detail = run_case(
        "forty-pattern-chunked-stream",
        full_cfg,
        PATTERNS,
        sim=sim,
        root=root,
        output_dir=output_dir,
        expected_fifo_refill_pauses=5,
    )
    results.append(("40-pattern chunked stream", ok, detail))
    print(f"[{'PASS' if ok else 'FAIL'}] 40-pattern chunked stream: {detail}")

    # 5. Reject invalid frame-count control words without starting clocks.
    for count in (0, 129):
        def check_bad_token(text: str, expected: int = count) -> None:
            token = result_token(text)
            if token != BAD_FRAME_COUNT:
                raise AssertionError(
                    f"frame count {expected}: expected BAD_FRAME_COUNT, got {token}"
                )
            if re.search(r"gpio_out\[27\]:", text):
                raise AssertionError("invalid frame count unexpectedly toggled BCLK")
        ok, detail = run_case(
            f"invalid-frame-count-{count}",
            invalid_count_config(count, args.binary),
            None,
            sim=sim,
            root=root,
            output_dir=output_dir,
            predicate=check_bad_token,
        )
        results.append((f"invalid frame count {count}", ok, detail))
        print(f"[{'PASS' if ok else 'FAIL'}] invalid frame count {count}: {detail}")

    passed = sum(ok for _, ok, _ in results)
    summary = {
        "suite": "BaoBAB BIO I2S TX simulator matrix",
        "passed": passed,
        "failed": len(results) - passed,
        "total": len(results),
        "cases": [
            {"name": name, "status": "PASS" if ok else "FAIL", "detail": detail}
            for name, ok, detail in results
        ],
    }
    summary_path = output_dir / "summary.json"
    summary_path.write_text(json.dumps(summary, indent=2) + "\\n")
    print(f"\\nSUITE RESULT: {passed}/{len(results)} cases passed")
    print(f"Machine-readable summary: {summary_path}")
    print(f"Detailed logs: {output_dir}")
    return 0 if passed == len(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
