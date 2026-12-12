"""Host-only regression tests: python3 -m unittest discover -s artwork."""
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import export_sprites


class WelcomeSpritesTest(unittest.TestCase):
    def test_dimensions_and_ink(self):
        assets = json.loads((export_sprites.ROOT / "welcome-sprites.json").read_text())
        for name in ("ELEPHANT", "TREE", "TITLE", "FRUIT", "SEATED_ELEPHANT"):
            with self.subTest(name=name):
                asset = assets[name]
                width, height = asset["width"], asset["height"]
                data = bytes.fromhex(asset["hex"])
                self.assertGreater(width, 0)
                self.assertGreater(height, 0)
                self.assertEqual(width % 8, 0)
                self.assertLessEqual(width, 250)
                self.assertLessEqual(height, 122)
                self.assertEqual(len(data), width * height // 8)
                self.assertTrue(any(data))

    def test_generated_source_matches(self):
        expected = export_sprites.OUT.read_bytes()
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "sprites.rs"
            with patch.object(export_sprites, "OUT", output):
                export_sprites.main()
            self.assertEqual(output.read_bytes(), expected)


if __name__ == "__main__":
    unittest.main()
