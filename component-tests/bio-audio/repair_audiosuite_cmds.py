#!/usr/bin/env python3
"""Repair the cmds.rs sections damaged by the first audiosuite installer.

Reconstructs CmdEnv fields, CmdEnv::new initializer, and dispatch array using
the current Dabao console layout shown by the user. Makes a timestamped backup.
Does not build, flash, reset git, or modify other files.
"""
from pathlib import Path
from datetime import datetime
import re
import shutil
import sys

if len(sys.argv) != 2:
    raise SystemExit("Usage: python3 repair_audiosuite_cmds.py /path/to/xous-recovery")

root = Path(sys.argv[1]).expanduser().resolve()
path = root / "apps-dabao/dabao-console/src/cmds.rs"
if not path.is_file():
    raise SystemExit(f"Cannot find {path}")

text = path.read_text()
required = [
    "mod i2s_clock;",
    "use i2s_clock::*;",
    "mod audiosuite;",
    "use audiosuite::*;",
]
for token in required:
    if token not in text:
        raise SystemExit(f"Expected existing integration token {token!r} not found. No files changed.")

# Rebuild the persistent CmdEnv field list. Preserve the feature-gated fields
# from the user's pre-installer cmds.rs and add AudioSuiteCmd.
struct_start = text.find("pub struct CmdEnv {")
struct_end = text.find("\nimpl CmdEnv {", struct_start)
if struct_start < 0 or struct_end < 0:
    raise SystemExit("Cannot locate CmdEnv struct boundaries. No files changed.")

struct_block = """pub struct CmdEnv {
    common_env: CommonEnv,
    lastverb: String,
    trng_cmd: TrngCmd,
    #[cfg(feature = "usb")]
    usb: Usb,
    #[cfg(feature = "aestests")]
    aes_cmd: Aes,
    ws2812_cmd: Ws2812,
    touch_cmd: Touch,
    i2s_clock_cmd: I2sClockCmd,
    audiosuite_cmd: AudioSuiteCmd,
}"""

# Rebuild only the initializer literal inside CmdEnv::new.
new_start = text.find("pub fn new(xns:", struct_end)
dispatch_fn = text.find("    pub fn dispatch(", new_start)
if new_start < 0 or dispatch_fn < 0:
    raise SystemExit("Cannot locate CmdEnv::new / dispatch boundaries. No files changed.")

literal_start = text.find("        CmdEnv {", new_start, dispatch_fn)
literal_end_marker = "\n        }\n    }\n\n"
literal_end = text.find(literal_end_marker, literal_start, dispatch_fn)
if literal_start < 0 or literal_end < 0:
    raise SystemExit("Cannot locate CmdEnv initializer boundaries. No files changed.")

initializer = """        CmdEnv {
            common_env: _common,
            lastverb: String::new(),
            trng_cmd: {
                log::debug!("trng");
                TrngCmd::new()
            },
            #[cfg(feature = "usb")]
            usb: Usb::new(),
            #[cfg(feature = "aestests")]
            aes_cmd,
            ws2812_cmd: Ws2812::new(),
            touch_cmd: Touch::new(),
            i2s_clock_cmd: I2sClockCmd::new(),
            audiosuite_cmd: AudioSuiteCmd,
        }"""

# Rebuild the dispatch array while retaining the exact command set and cfgs.
dispatch_start = text.find("        let commands: &mut [&mut dyn ShellCmdApi] = &mut [", dispatch_fn)
dispatch_end_marker = "\n        ];"
dispatch_end = text.find(dispatch_end_marker, dispatch_start)
if dispatch_start < 0 or dispatch_end < 0:
    raise SystemExit("Cannot locate dispatch array boundaries. No files changed.")

dispatch = """        let commands: &mut [&mut dyn ShellCmdApi] = &mut [
            &mut echo_cmd,
            &mut ver_cmd,
            &mut self.trng_cmd,
            &mut i2cdetect_cmd,
            &mut self.i2s_clock_cmd,
            &mut self.audiosuite_cmd,
            &mut console_cmd,
            #[cfg(feature = "usb")]
            &mut self.usb,
            #[cfg(feature = "aestests")]
            &mut self.aes_cmd,
            &mut self.ws2812_cmd,
            &mut self.touch_cmd,"""

# Compose non-overlapping replacements from right to left.
replacements = [
    (struct_start, struct_end, struct_block),
    (literal_start, literal_end, initializer),
    (dispatch_start, dispatch_end, dispatch),
]
for start, end, replacement in sorted(replacements, reverse=True):
    text = text[:start] + replacement + text[end:]

# Validate unique and complete structure before writing.
for token in (
    "ws2812_cmd: Ws2812,",
    "touch_cmd: Touch,",
    "i2s_clock_cmd: I2sClockCmd,",
    "audiosuite_cmd: AudioSuiteCmd,",
    "touch_cmd: Touch::new(),",
    "i2s_clock_cmd: I2sClockCmd::new(),",
    "&mut self.i2s_clock_cmd,",
    "&mut self.audiosuite_cmd,",
):
    if token not in text:
        raise SystemExit(f"Post-repair validation failed for {token!r}. No files changed.")

backup = path.with_name(
    path.name + ".before-audiosuite-repair-" + datetime.now().strftime("%Y%m%d-%H%M%S")
)
shutil.copy2(path, backup)
path.write_text(text)
print("Repaired cmds.rs field list, initializer and dispatch array.")
print(f"Backup saved to: {backup}")
print("Next: git diff --check, inspect git diff, then build only after review.")
