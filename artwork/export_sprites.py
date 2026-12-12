"""Export original artwork as tightly packed MSB-first monochrome sprites.

Run from any directory: python3 artwork/export_sprites.py
Uses checked-in packed bitmap masters; no third-party dependencies.
"""
from pathlib import Path


ROOT = Path(__file__).resolve().parent
OUT = ROOT.parent / "firmware/apps/ethereum/src/sprites.rs"
def main():
    import json
    assets = json.loads((ROOT / "welcome-sprites.json").read_text(encoding="utf-8"))
    result = "// Packed monochrome crops from owner-approved welcome illustration.\n"
    for name, asset in assets.items():
        width, height = asset["width"], asset["height"]
        data = bytes.fromhex(asset["hex"])
        if width % 8 or len(data) != width // 8 * height:
            raise ValueError(f"Invalid bitmap: {name}")
        result += f"pub const {name}: (usize, usize, &[u8]) = ({width}, {height}, &[\n"
        for i in range(0, len(data), 16):
            result += "    " + ", ".join(f"0x{b:02x}" for b in data[i:i+16]) + ",\n"
        result += "]);\n"
    OUT.write_text(result, encoding="utf-8")
    print(f"Generated {OUT}")


if __name__ == "__main__":
    main()
