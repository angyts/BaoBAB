#!/usr/bin/env python3
"""Fast host-side regression tests for the simulator-first BIO I2S TX suite."""
from __future__ import annotations

import math
import unittest

from generate_config import PATTERNS, make_config
from verify_sim_log import expected_bits, synthetic_log, verify_log


class PatternMatrixTests(unittest.TestCase):
    def test_matrix_has_forty_unique_patterns(self) -> None:
        self.assertEqual(len(PATTERNS), 40)
        self.assertEqual(len({sample for _, sample in PATTERNS}), 40)
        values = {name: sample for name, sample in PATTERNS}
        self.assertEqual(values["all-zero"], 0x0000)
        self.assertEqual(values["all-one"], 0xFFFF)
        self.assertEqual(values["alternating-55"], 0x5555)
        self.assertEqual(values["alternating-aa"], 0xAAAA)

    def test_walking_one_and_zero_cover_all_bit_positions(self) -> None:
        ones = [sample for name, sample in PATTERNS if name.startswith("walking-one-")]
        zeros = [sample for name, sample in PATTERNS if name.startswith("walking-zero-")]
        self.assertEqual(len(ones), 16)
        self.assertEqual(len(zeros), 16)
        self.assertEqual(set(ones), {1 << bit for bit in range(16)})
        self.assertEqual(set(zeros), {0xFFFF ^ (1 << bit) for bit in range(16)})

    def test_frame_encoding_is_two_32_bit_slots(self) -> None:
        sample = 0xA55A
        bits = expected_bits([("check", sample)])
        self.assertEqual(len(bits), 64)
        left, right = bits[:32], bits[32:]
        self.assertTrue(all(ws == 0 for ws, _ in left))
        self.assertTrue(all(ws == 1 for ws, _ in right))
        expected_slot = [0] + [(sample >> bit) & 1 for bit in range(15, -1, -1)] + [0] * 15
        self.assertEqual([bit for _, bit in left], expected_slot)
        self.assertEqual([bit for _, bit in right], expected_slot)

    def test_zero_and_one_samples_have_expected_delay_and_padding(self) -> None:
        zero = [bit for _, bit in expected_bits([("zero", 0)])[:32]]
        ones = [bit for _, bit in expected_bits([("ones", 0xFFFF)])[:32]]
        self.assertEqual(zero, [0] * 32)
        self.assertEqual(ones, [0] + [1] * 16 + [0] * 15)

    def test_440_hz_pcm_cycle_is_bounded(self) -> None:
        samples = [
            round(512 * math.sin(2 * math.pi * 440 * n / 48_000))
            for n in range(110)
        ]
        self.assertEqual(len(samples), 110)
        self.assertTrue(all(-512 <= sample <= 512 for sample in samples))
        self.assertGreater(len(set(samples)), 1)


class ConfigAndVerifierTests(unittest.TestCase):
    def test_seven_frame_chunk_config_respects_fifo_depth(self) -> None:
        cfg = make_config(700.0, 6_144_000, 7)
        writes = [
            command for command in cfg["commands"]
            if command["cmd"] == "fifo_write"
        ]
        sample_batches = [command["data"] for command in writes if len(command.get("data", [])) > 1]
        self.assertEqual(len(sample_batches), 6)
        self.assertEqual([len(batch) for batch in sample_batches], [7, 7, 7, 7, 7, 5])
        self.assertTrue(all(len(batch) <= 7 for batch in sample_batches))

    def test_streaming_config_prefills_first_samples_before_start(self) -> None:
        cfg = make_config(700.0, 6_144_000, 7)
        commands = cfg["commands"]
        start_index = next(i for i, command in enumerate(commands)
                           if command["cmd"] == "start")
        sample_write_indices = [
            i for i, command in enumerate(commands)
            if command["cmd"] == "fifo_write" and len(command["data"]) > 1
        ]
        self.assertLess(sample_write_indices[0], start_index)
        self.assertGreater(sample_write_indices[1], start_index)
        run_commands = [command for command in commands if command["cmd"] == "run"]
        self.assertEqual(run_commands[0]["cycles"], (7 * 128 + 34) * 114)

    def test_custom_110_frame_tone_config_uses_correct_count(self) -> None:
        tone = [(f"tone-{n}", n - 55) for n in range(110)]
        cfg = make_config(700.0, 6_144_000, 7, patterns=tone)
        first_data_write = next(
            command for command in cfg["commands"]
            if command["cmd"] == "fifo_write"
        )
        self.assertEqual(first_data_write["data"], [110])
        fifo_writes = [
            command["data"] for command in cfg["commands"]
            if command["cmd"] == "fifo_write"
        ]
        sample_batches = fifo_writes[1:]  # skip the frame-count control word
        self.assertEqual([len(batch) for batch in sample_batches],
                         [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 5])

    def test_synthetic_trace_passes_protocol_verifier(self) -> None:
        result = verify_log(synthetic_log())
        self.assertEqual(result["stereo_frames"], 40)
        self.assertEqual(result["bclk_rising_edges"], 2560)
        self.assertEqual(result["bclk_falling_edges"], 2560)
        self.assertEqual(result["frame_boundary_low_intervals"], 39)
        self.assertEqual(result["fifo_refill_pauses"], 5)

    def test_missing_bclk_edge_is_rejected(self) -> None:
        lines = synthetic_log().splitlines()
        removed = False
        kept = []
        for line in lines:
            if not removed and "gpio_out[27]: 0 -> 1" in line:
                removed = True
                continue
            kept.append(line)
        self.assertTrue(removed)
        with self.assertRaises(AssertionError):
            verify_log("\n".join(kept))

    def test_broken_startup_lrclk_is_rejected(self) -> None:
        lines = synthetic_log().splitlines()
        # Remove the initial LOW -> HIGH LRCLK event. The next BCLK edge must
        # not be accepted as a correctly initialized left-channel frame.
        broken = [
            line for line in lines
            if not ("cyc=0" in line and "gpio_out[26]: 0 -> 1" in line)
        ]
        with self.assertRaises(AssertionError):
            verify_log("\n".join(broken))


if __name__ == "__main__":
    unittest.main(verbosity=2)
