#!/usr/bin/env python3
"""Install the unified BaoBAB audio-suite console command into Xous.

Requires the existing BIO audio backend (i2s_audio.rs) to be installed.
This script only copies/registers the command. It does not build or flash.
"""
from pathlib import Path
import shutil
import sys

if len(sys.argv) != 2:
    raise SystemExit("Usage: python3 install_audiosuite.py /path/to/xous-core")

root = Path(sys.argv[1]).resolve()
source = Path(__file__).resolve().parent
bio_src = root / "libs/bio-lib/src"
lib_rs = bio_src / "lib.rs"
console_src = root / "apps-dabao/dabao-console/src"
cmds_rs = console_src / "cmds.rs"
cmd_dir = console_src / "cmds"
cmd_dest = cmd_dir / "audiosuite.rs"
cmd_source = source / "audiosuite_cmd.rs"

for path in (lib_rs, cmds_rs, bio_src / "i2s_audio.rs", cmd_source):
    if not path.is_file():
        raise SystemExit(f"Missing prerequisite: {path}")

if cmd_dest.exists():
    raise SystemExit(f"Refusing to overwrite existing file: {cmd_dest}")

lib_text = lib_rs.read_text()
cmds_text = cmds_rs.read_text()

if "pub mod i2s_audio;" not in lib_text:
    raise SystemExit("BIO I2S audio module is not registered in bio-lib; install the existing audio backend first.")

if "audiosuite" in cmds_text:
    raise SystemExit("audiosuite already appears in cmds.rs; inspect the existing integration manually.")

module_anchor = "mod bio;\nuse bio::*;"
dispatch_anchor = "let mut i2cdetect_cmd = I2cDetect {};"
command_anchor = "&mut self.bio,"

for anchor in (module_anchor, dispatch_anchor, command_anchor):
    if cmds_text.count(anchor) != 1:
        raise SystemExit(
            f"Expected exactly one Xous console integration anchor, "
            f"found {cmds_text.count(anchor)}: {anchor!r}"
        )

# Complete all validation and build the replacement text before touching files.
new_cmds = cmds_text.replace(
    module_anchor,
    module_anchor + "\nmod audiosuite;\nuse audiosuite::*;",
)
new_cmds = new_cmds.replace(
    dispatch_anchor,
    dispatch_anchor + "\n        let mut audiosuite_cmd = AudioSuiteCmd;",
)
new_cmds = new_cmds.replace(
    command_anchor,
    command_anchor + "\n            &mut audiosuite_cmd,",
)

cmd_dir.mkdir(exist_ok=True)
shutil.copyfile(cmd_source, cmd_dest)
cmds_rs.write_text(new_cmds)

print("Installed the unified audiosuite console command.")
print("Commands: audiosuite help | status | all | bio-i2s | udma-i2s | pwm | bio-pwm | gpio-tone")
print("No build or flash was performed.")
print("Review: git diff --check && git status --short && git diff")
print("Then build with: cargo xtask dabao dabao-console")
