#!/usr/bin/env python3
"""Install the unified BaoBAB audio-suite console command into Xous.

Requires the existing BIO I2S audio backend (bio-lib/src/i2s_audio.rs) and
i2s_clock console integration. This script only copies/registers the command;
it does not build or flash firmware.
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
    raise SystemExit(
        "BIO I2S audio module is not registered in bio-lib; "
        "install the existing audio backend first."
    )

if "audiosuite" in cmds_text:
    raise SystemExit(
        "audiosuite already appears in cmds.rs; inspect the existing integration manually."
    )

# Match the current Xous checkout's real i2s_clock command structure.
module_anchor = "mod i2s_clock;\nuse i2s_clock::*;"
field_anchor = "i2s_clock_cmd: I2sClockCmd,"
init_anchor = "i2s_clock_cmd: I2sClockCmd::new(),"
dispatch_anchor = "&mut self.i2s_clock_cmd,"

anchors = (
    ("module imports", module_anchor),
    ("CmdEnv field", field_anchor),
    ("CmdEnv initializer", init_anchor),
    ("dispatch entry", dispatch_anchor),
)
for label, anchor in anchors:
    count = cmds_text.count(anchor)
    if count != 1:
        raise SystemExit(
            f"Expected exactly one current Xous {label} anchor, found {count}: {anchor!r}"
        )

# Build every replacement in memory first. No file is changed unless all
# integration points match exactly once.
new_cmds = cmds_text.replace(
    module_anchor,
    module_anchor + "\nmod audiosuite;\nuse audiosuite::*;",
)
new_cmds = new_cmds.replace(
    field_anchor,
    field_anchor + "\n    audiosuite_cmd: AudioSuiteCmd,",
)
new_cmds = new_cmds.replace(
    init_anchor,
    init_anchor + "\n            audiosuite_cmd: AudioSuiteCmd,",
)
new_cmds = new_cmds.replace(
    dispatch_anchor,
    dispatch_anchor + "\n            &mut self.audiosuite_cmd,",
)

cmd_dir.mkdir(exist_ok=True)
shutil.copyfile(cmd_source, cmd_dest)
cmds_rs.write_text(new_cmds)

print("Installed the unified audiosuite console command.")
print("Commands: audiosuite help | status | all | bio-i2s | udma-i2s | pwm | bio-pwm | gpio-tone")
print("No build or flash was performed.")
print("Review: git diff --check && git status --short && git diff")
print("Then build with: cargo xtask dabao dabao-console")
