#!/usr/bin/env python3
"""Apply or verify the owner-selected pre-#1021 USB driver at the pinned HEAD."""
import subprocess
import sys
from pathlib import Path

REV = "ce9a96e16c18aaff69a3a17635c177c3e4026df6"
DRIVER = "libs/bao1x-hal/src/usb/driver.rs"

def main():
    root = Path(sys.argv[1]).resolve()
    def git(*args):
        return subprocess.check_output(["git", "-C", str(root), *args])
    if git("rev-parse", "HEAD").decode().strip() != REV:
        raise SystemExit("Wrong Xous revision")
    original = git("show", REV + ":" + DRIVER)
    expected = git("show", REV + "^1:" + DRIVER)
    target = root / DRIVER
    if git("diff", "--cached", "--", DRIVER):
        raise SystemExit("Refusing staged USB driver changes")
    actual = target.read_bytes()
    if actual not in (original, expected):
        raise SystemExit("Unexpected USB driver edits; preserve and inspect")
    if len(sys.argv) == 3 and sys.argv[2] == "--verify":
        if actual != expected:
            raise SystemExit("Required USB workaround missing")
    elif len(sys.argv) == 2:
        if actual != expected:
            target.write_bytes(expected)
    else:
        raise SystemExit("usage: apply.py XOUS_CHECKOUT [--verify]")
    print("Verified pinned pre-#1021 USB driver")

if __name__ == "__main__":
    main()
