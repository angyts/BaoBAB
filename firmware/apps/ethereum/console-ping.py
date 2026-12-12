"""Install a reviewed console source into the pinned signer worktree."""
import hashlib
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
mode = sys.argv[2] if len(sys.argv) > 2 else "0"
if mode not in ("0", "1"):
    raise SystemExit("Invalid debug profile")
path = "apps-dabao/dabao-console/src/cmds.rs"
original = subprocess.check_output(["git", "-C", str(root), "show", "HEAD:" + path])
blob = hashlib.sha1(b"blob " + str(len(original)).encode() + b"\0" + original).hexdigest()
if blob != "24de39b6b3f3676f60723a3e2e58539f7e490eec":
    raise SystemExit("Unexpected upstream console baseline")
normal = Path(__file__).with_name("console-normal.rs").read_bytes()
debug = Path(__file__).with_name("console-debug.rs").read_bytes()
target = root / path
if target.read_bytes() not in (original, normal, debug):
    raise SystemExit("Unexpected console modifications; use a fresh pinned signer worktree or review the existing diff")
dirty = subprocess.check_output(
    ["git", "-C", str(root), "status", "--porcelain", "--untracked-files=no"], text=True
).splitlines()
if any(line not in (" M " + path, " M libs/bao1x-hal/src/usb/driver.rs") for line in dirty):
    raise SystemExit("Unexpected tracked changes in signer worktree")
target.write_bytes(debug if mode == "1" else normal)
