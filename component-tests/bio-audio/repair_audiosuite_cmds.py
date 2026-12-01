#!/usr/bin/env python3
"""Repair the audiosuite integration in the current Xous Dabao console.

Reconstructs only CmdEnv::new() as one complete function. The earlier repair
left a duplicate closing brace; this version replaces the whole constructor
using explicit function boundaries. It preserves module imports, CmdEnv fields,
dispatch registrations, and all unrelated files. A timestamped backup is made.
"""
from datetime import datetime
from pathlib import Path
import shutil
import sys

if len(sys.argv) != 2:
    raise SystemExit("Usage: python3 repair_audiosuite_cmds.py /path/to/xous-recovery")

root = Path(sys.argv[1]).expanduser().resolve()
path = root / "apps-dabao/dabao-console/src/cmds.rs"
if not path.is_file():
    raise SystemExit(f"Cannot find {path}")

text = path.read_text()

required = (
    "mod i2s_clock;",
    "use i2s_clock::*;",
    "mod audiosuite;",
    "use audiosuite::*;",
    "i2s_clock_cmd: I2sClockCmd,",
    "audiosuite_cmd: AudioSuiteCmd,",
    "&mut self.i2s_clock_cmd,",
    "&mut self.audiosuite_cmd,",
)
for token in required:
    if token not in text:
        raise SystemExit(f"Required integration token missing: {token!r}. No files changed.")

new_marker = "    pub fn new(xns: &xous_names::XousNames) -> CmdEnv {"
dispatch_marker = "    pub fn dispatch("
if text.count(new_marker) != 1 or text.count(dispatch_marker) != 1:
    raise SystemExit("Expected exactly one CmdEnv::new and one CmdEnv::dispatch. No files changed.")

start = text.index(new_marker)
end = text.index(dispatch_marker, start)

constructor = """    pub fn new(xns: &xous_names::XousNames) -> CmdEnv {
        let ticktimer = ticktimer::Ticktimer::new().expect("Couldn't connect to Ticktimer");
        // _ prefix allows us to leave the mut here without creating a warning.
        // The mut option is needed for some features.
        let mut _common = CommonEnv {
            ticktimer,
            cb_registrations: HashMap::new(),
            trng: trng::Trng::new(&xns).unwrap(),
            xns: xous_names::XousNames::new().unwrap(),
        };
        #[cfg(feature = "aestests")]
        let aes_cmd = Aes::new(&xns, &mut _common);
        CmdEnv {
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
        }
    }

"""

new_text = text[:start] + constructor + text[end:]

if new_text.count(new_marker) != 1 or new_text.count(dispatch_marker) != 1:
    raise SystemExit("Post-edit function-boundary validation failed. No files changed.")
if new_text.count("audiosuite_cmd: AudioSuiteCmd,") != 2:
    raise SystemExit("Expected exactly one AudioSuiteCmd field and one initializer. No files changed.")
if "&mut self.audiosuite_cmd," not in new_text:
    raise SystemExit("AudioSuiteCmd dispatch entry missing. No files changed.")
if "            touch_cmd: Touch::new(),\n            i2s_clock_cmd: I2sClockCmd::new(),\n            audiosuite_cmd: AudioSuiteCmd,\n        }\n    }\n\n    pub fn dispatch(" not in new_text:
    raise SystemExit("Constructor braces did not validate. No files changed.")

backup = path.with_name(
    path.name + ".before-audiosuite-constructor-repair-" +
    datetime.now().strftime("%Y%m%d-%H%M%S")
)
shutil.copy2(path, backup)
path.write_text(new_text)

print("Repaired the complete CmdEnv::new() function.")
print(f"Backup saved to: {backup}")
print("No build or flash was performed.")
print("Next: git diff --check, inspect cmds.rs, then rebuild.")
