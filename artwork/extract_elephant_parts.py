"""Crop the original breakdown sheet's isolated artwork cells.

Requires Pillow (artwork tooling only, not firmware). Coordinates refer to
the checked-in 1536 x 1024 breakdown sheet; exclude labels and cell borders.
Run from any directory. Review the resulting crops before packing sprites.
"""
from pathlib import Path
from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "BaoBAB Elephant Asset Breakdown.png"
CROPS = {
    "body": (55, 574, 172, 646),
    "ear": (220, 574, 275, 644),
    "head": (334, 572, 410, 645),
    "trunk": (459, 568, 520, 645),
    "tusk": (580, 590, 646, 624),
    "tail": (708, 574, 752, 632),
    "leg_front": (88, 698, 128, 751),
    "leg_front2": (213, 697, 253, 751),
    "leg_rear": (342, 697, 381, 751),
    "leg_rear2": (466, 697, 507, 751),
    "eye": (607, 711, 629, 732),
}

def main():
    source = Image.open(SOURCE).convert("L")
    if source.size != (1536, 1024):
        raise ValueError("Unexpected artwork dimensions")
    output = ROOT / "elephant-parts"
    output.mkdir(exist_ok=True)
    for name, box in CROPS.items():
        ink = source.crop(box).point(lambda p: 255 if p < 145 else 0)
        bounds = ink.getbbox()
        if bounds is None:
            raise ValueError(f"Empty artwork crop: {name}")
        ink = ink.crop(bounds)
        rgba = Image.new("RGBA", ink.size, (0, 0, 0, 0))
        rgba.putalpha(ink)
        rgba.save(output / f"{name}.png")
        print(name, rgba.size)

if __name__ == "__main__":
    main()
