"""Apply a minimal, idempotent patch to the pinned upstream console."""
import hashlib
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
path = "apps-dabao/dabao-console/src/cmds.rs"
original = subprocess.check_output(["git", "-C", str(root), "show", "HEAD:" + path])
assert hashlib.sha1(b"blob " + str(len(original)).encode() + b"\0" + original).hexdigest() == "df42007b80f13cff05dbe48c1b4ca85baf6cd2db"
source = original.decode()
anchor = "        let mut ret = String::new();"
assert source.count(anchor) == 1
patch = """        // BaoBAB transport probe: no signing or hardware access.
        if let Some(line) = maybe_cmdline.as_ref() {
            if line.trim() == "eth ping" {
                let cid = match self.common_env.xns.request_connection("_BaoBAB Ethereum_") {
                    Ok(cid) => cid,
                    Err(_) => return Ok(Some("ERR Ethereum unavailable".into())),
                };
                let response = xous::send_message(
                    cid, xous::Message::new_blocking_scalar(0, 0, 0, 0, 0),
                );
                return Ok(Some(match response {
                    Ok(xous::Result::Scalar1(1)) => "pong".into(),
                    _ => "ERR Ethereum IPC".into(),
                }));
            }
        }
"""
expected = source.replace(anchor, patch + anchor).encode()
target = root / path
if target.read_bytes() not in (original, expected):
    raise SystemExit("Unexpected console modifications; refusing to overwrite")
dirty = subprocess.check_output(["git", "-C", str(root), "status", "--porcelain", "--untracked-files=no"], text=True).splitlines()
if any(line != " M " + path for line in dirty):
    raise SystemExit("Unexpected tracked changes in signer worktree")
mode = sys.argv[2] if len(sys.argv) > 2 else "1"
if mode not in ("0", "1"):
    raise SystemExit("Invalid debug profile")
target.write_bytes(expected if mode == "1" else original)
