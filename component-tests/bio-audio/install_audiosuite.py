#!/usr/bin/env python3
"""Install the unified BaoBAB audio-suite command into the current Xous tree.

Requires bio-lib's existing i2s_audio module and the current i2s_clock command.
The installer validates all anchors before writing, refuses overwrites, and
never builds or flashes firmware.
"""
from pathlib import Path
import re
import shutil
import sys

if len(sys.argv) != 2:
    raise SystemExit("Usage: python3 install_audiosuite.py /path/to/xous-core")

root = Path(sys.argv[1]).expanduser().resolve()
source = Path(__file__).resolve().parent
bio_src = root / "libs/bio-lib/src"
lib_rs = bio_src / "lib.rs"
cmds_rs = root / "apps-dabao/dabao-console/src/cmds.rs"
cmd_dir = root / "apps-dabao/dabao-console/src/cmds"
cmd_dest = cmd_dir / "audiosuite.rs"
cmd_source = source / "audiosuite_cmd.rs"

for path in (lib_rs, cmds_rs, bio_src / "i2s_audio.rs", cmd_source):
    if not path.is_file():
        raise SystemExit(f"Missing prerequisite: {path}")

if cmd_dest.exists():
    raise SystemExit(f"Refusing to overwrite existing file: {cmd_dest}")

lib_text = lib_rs.read_text()
cmd_text = cmds_rs.read_text()

if "pub mod i2s_audio;" not in lib_text:
    raise SystemExit(
        "bio-lib/src/lib.rs does not register pub mod i2s_audio. "
        "Install the BIO audio module first."
    )
if "audiosuite" in cmd_text:
    raise SystemExit("audiosuite already appears in cmds.rs; inspect the partial integration manually.")

# Match the actual i2s_clock command in the user's Xous checkout. Accept
# CRLF/LF, blank-line and indentation differences.
patterns = {
    "module": re.compile(
        r"(?m)^mod[ \t]+i2s_clock;[ \t]*\r?\n[ \t]*use[ \t]+i2s_clock::\*;[ \t]*$"
    ),
    "field": re.compile(r"(?m)^(?P<indent>[ \t]*)i2s_clock_cmd:[ \t]*I2sClockCmd,[ \t]*$"),
    "initializer": re.compile(
        r"(?m)^(?P<indent>[ \t]*)i2s_clock_cmd:[ \t]*I2sClockCmd::new\(\),[ \t]*$"
    ),
    "dispatch": re.compile(
        r"(?m)^(?P<indent>[ \t]*)&mut[ \t]+self\.i2s_clock_cmd,[ \t]*$"
    ),
}

matches = {name: list(pattern.finditer(cmd_text)) for name, pattern in patterns.items()}
for name, found in matches.items():
    if len(found) != 1:
        raise SystemExit(
            f"Expected exactly one i2s_clock {name} anchor in {cmds_rs}, "
            f"found {len(found)}. No files were changed."
        )

# Prepare every edit in memory before changing the checkout.
module_match = matches["module"][0]
cmd_text = (
    cmd_text[:module_match.end()]
    + "\nmod audiosuite;\nuse audiosuite::*;"
    + cmd_text[module_match.end():]
)

edits = []
for name, replacement in (
    ("field", lambda m: m.group("indent") + "audiosuite_cmd: AudioSuiteCmd,"),
    ("initializer", lambda m: m.group("indent") + "audiosuite_cmd: AudioSuiteCmd,"),
    ("dispatch", lambda m: m.group("indent") + "&mut self.audiosuite_cmd,"),
):
    m = matches[name][0]
    edits.append((m.start(), m.end(), replacement(m)))

for start, end, replacement in sorted(edits, reverse=True):
    cmd_text = cmd_text[:start] + replacement + cmd_text[end:]

for check in (
    "mod audiosuite;",
    "use audiosuite::*;",
    "audiosuite_cmd: AudioSuiteCmd,",
    "&mut self.audiosuite_cmd,",
):
    if check not in cmd_text:
        raise SystemExit(f"Internal validation failed for {check!r}; no files were changed.")

cmd_dir.mkdir(exist_ok=True)
shutil.copyfile(cmd_source, cmd_dest)
cmds_rs.write_text(cmd_text)

print("Installed the unified audiosuite console command.")
print("Commands: audiosuite help | status | all | bio-i2s | udma-i2s | pwm | bio-pwm | gpio-tone")
print("No build or flash was performed.")
print("Review: git diff --check && git status --short && git diff")
print("Then build with: cargo xtask dabao dabao-console")
