"""Apply a minimal, idempotent patch to the pinned upstream console."""
import hashlib
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
path = "apps-dabao/dabao-console/src/cmds.rs"
original = subprocess.check_output(["git", "-C", str(root), "show", "HEAD:" + path])
assert hashlib.sha1(b"blob " + str(len(original)).encode() + b"\0" + original).hexdigest() == "24de39b6b3f3676f60723a3e2e58539f7e490eec"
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
previous = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('if line.trim() == "eth ping" {', 'if matches!(line.trim(), "eth ping" | "eth buttons") {\n                let buttons = line.trim() == "eth buttons";').replace("new_blocking_scalar(0, 0, 0, 0, 0)", "new_blocking_scalar(if buttons { 1 } else { 0 }, 0, 0, 0, 0)").replace('Ok(xous::Result::Scalar1(1)) => "pong".into(),', 'Ok(xous::Result::Scalar1(1)) if !buttons => "pong".into(),\n                    Ok(xous::Result::Scalar1(raw)) if buttons && raw & !0x3ff == 0x1000 => format!("raw={:03x}", raw & 0x3ff),')
previous_buttons = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth ping" | "eth buttons"', '"eth ping" | "eth buttons" | "eth screen"').replace('let buttons = line.trim() == "eth buttons";', 'let buttons = line.trim() == "eth buttons";\n                let screen = line.trim() == "eth screen";').replace("if buttons { 1 } else { 0 }", "if screen { 2 } else if buttons { 1 } else { 0 }").replace('Ok(xous::Result::Scalar1(1)) if !buttons', 'Ok(xous::Result::Scalar1(2)) if screen => "display OK".into(),\n                    Ok(xous::Result::Scalar1(1)) if !buttons && !screen')
previous_screen = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth ping" | "eth buttons" | "eth screen"', '"eth ping" | "eth buttons" | "eth screen" | "eth menu"').replace('let screen = line.trim() == "eth screen";', 'let screen = line.trim() == "eth screen";\n                let menu = line.trim() == "eth menu";').replace("if screen { 2 } else if buttons { 1 } else { 0 }", "if menu { 3 } else if screen { 2 } else if buttons { 1 } else { 0 }").replace('Ok(xous::Result::Scalar1(2)) if screen', 'Ok(xous::Result::Scalar1(10)) if menu => "Selected A".into(),\n                    Ok(xous::Result::Scalar1(11)) if menu => "Selected B".into(),\n                    Ok(xous::Result::Scalar1(12)) if menu => "Cancelled".into(),\n                    Ok(xous::Result::Scalar1(13)) if menu => "Timed out".into(),\n                    Ok(xous::Result::Scalar1(2)) if screen')
previous_menu = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth screen" | "eth menu"', '"eth screen" | "eth menu" | "eth buttons monitor"').replace('let menu = line.trim() == "eth menu";', 'let menu = line.trim() == "eth menu";\n                let monitor = line.trim() == "eth buttons monitor";').replace("if menu { 3 } else if screen", "if monitor { 4 } else if menu { 3 } else if screen").replace('Ok(xous::Result::Scalar1(10)) if menu', 'Ok(xous::Result::Scalar1(20)) if monitor => "Monitor complete".into(),\n                    Ok(xous::Result::Scalar1(10)) if menu')
previous_monitor = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth menu" | "eth buttons monitor"', '"eth menu" | "eth buttons monitor" | "eth trng"').replace('let monitor = line.trim() == "eth buttons monitor";', 'let monitor = line.trim() == "eth buttons monitor";\n                let trng = line.trim() == "eth trng";').replace("if monitor { 4 } else if menu", "if trng { 5 } else if monitor { 4 } else if menu").replace('Ok(xous::Result::Scalar1(20)) if monitor', 'Ok(xous::Result::Scalar1(21)) if trng => "TRNG OK".into(),\n                    Ok(xous::Result::Scalar1(20)) if monitor')
previous_trng = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth buttons monitor" | "eth trng"', '"eth buttons monitor" | "eth trng" | "eth trng test"').replace('let trng = line.trim() == "eth trng";', 'let trng = line.trim() == "eth trng";\n                let trng_test = line.trim() == "eth trng test";').replace("if trng { 5 } else if monitor", "if trng_test { 6 } else if trng { 5 } else if monitor").replace('Ok(xous::Result::Scalar1(21)) if trng', 'Ok(xous::Result::Scalar1(22)) if trng_test => "TRNG smoke test OK".into(),\n                    Ok(xous::Result::Scalar1(23)) if trng_test => "TRNG smoke test flagged or failed".into(),\n                    Ok(xous::Result::Scalar1(21)) if trng')
previous_benchmark = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth trng" | "eth trng test"', '"eth trng" | "eth trng test" | "eth crypto test"').replace('let trng_test = line.trim() == "eth trng test";', 'let trng_test = line.trim() == "eth trng test";\n                let crypto = line.trim() == "eth crypto test";').replace("if trng_test { 6 } else if trng", "if crypto { 7 } else if trng_test { 6 } else if trng").replace('Ok(xous::Result::Scalar1(22)) if trng_test', 'Ok(xous::Result::Scalar1(24)) if crypto => "Crypto self-test OK".into(),\n                    Ok(xous::Result::Scalar1(25)) if crypto => "Crypto self-test FAILED".into(),\n                    Ok(xous::Result::Scalar1(22)) if trng_test')
previous_crypto = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth crypto test") {', '"eth crypto test" | "eth storage test" | "eth storage verify" | "eth wrap test") {')
patch = patch.replace('let crypto = line.trim() == "eth crypto test";', 'let crypto = line.trim() == "eth crypto test";\n                let storage = match line.trim() { "eth storage test" => 8, "eth storage verify" => 9, "eth wrap test" => 10, _ => 0 };')
patch = patch.replace('if crypto { 7 }', 'if storage != 0 { storage } else if crypto { 7 }')
patch = patch.replace('Ok(xous::Result::Scalar1(24)) if crypto', 'Ok(xous::Result::Scalar1(40)) if storage == 8 => "Storage pattern present".into(),\n                    Ok(xous::Result::Scalar1(41)) if storage == 8 => "Storage write blocked or read failed; inspect log".into(),\n                    Ok(xous::Result::Scalar1(42)) if storage == 9 => "Storage persistence OK".into(),\n                    Ok(xous::Result::Scalar1(43)) if storage == 9 => "Storage pattern absent or read failed".into(),\n                    Ok(xous::Result::Scalar1(44)) if storage == 10 => "AES-KWP roundtrip and rejection OK".into(),\n                    Ok(xous::Result::Scalar1(45)) if storage == 10 => "AES-KWP test FAILED".into(),\n                    Ok(xous::Result::Scalar1(46)) if storage != 0 => "Keystore unavailable".into(),\n                    Ok(xous::Result::Scalar1(24)) if crypto')
previous_storage = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth wrap test") {', '"eth wrap test" | "eth wallet status" | "eth wallet create" | "eth wallet address" | "eth wallet verify") {')
patch = patch.replace('"eth wrap test" => 10, _ => 0', '"eth wrap test" => 10, "eth wallet status" => 11, "eth wallet create" => 12, "eth wallet address" | "eth wallet verify" => 13, _ => 0')
patch = patch.replace('Ok(xous::Result::Scalar1(40)) if storage == 8', 'Ok(xous::Result::Scalar1(50)) if storage == 11 => "Blank candidate".into(),\n                    Ok(xous::Result::Scalar1(52)) if storage == 11 => "Record present".into(),\n                    Ok(xous::Result::Scalar1(60)) if storage >= 12 => "Wallet storage qualification required".into(),\n                    Ok(xous::Result::Scalar1(61)) if storage == 12 => "Wallet storage not blank".into(),\n                    Ok(xous::Result::Scalar1(62)) if storage >= 12 => "Wallet address verified".into(),\n                    Ok(xous::Result::Scalar1(63)) if storage >= 12 => "Wallet operation failed or cancelled".into(),\n                    Ok(xous::Result::Scalar1(40)) if storage == 8')
previous_wallet = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('Ok(xous::Result::Scalar1(52)) if storage == 11', 'Ok(xous::Result::Scalar1(51)) if storage == 11 => "Uninitialized".into(),\n                    Ok(xous::Result::Scalar1(53)) if storage == 11 => "Interrupted provisioning".into(),\n                    Ok(xous::Result::Scalar1(54)) if storage == 11 => "Corrupted or unknown record".into(),\n                    Ok(xous::Result::Scalar1(55)) if storage == 11 => "Storage unavailable".into(),\n                    Ok(xous::Result::Scalar1(56)) if storage == 11 => "Unsupported version".into(),\n                    Ok(xous::Result::Scalar1(52)) if storage == 11')
previous_status = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth wallet verify") {', '"eth wallet verify" | "eth wallet reset" | "eth wallet restore") {')
patch = patch.replace('"eth wallet verify" => 13, _ => 0', '"eth wallet verify" => 13, "eth wallet reset" => 14, "eth wallet restore" => 15, _ => 0')
patch = patch.replace('if storage == 12 => "Wallet storage not blank"', 'if storage == 12 || storage == 15 => "Wallet storage not blank"')
patch = patch.replace('Ok(xous::Result::Scalar1(62)) if storage >= 12', 'Ok(xous::Result::Scalar1(64)) if storage == 12 => "Existing wallet verified; creation blocked".into(),\n                    Ok(xous::Result::Scalar1(65)) if storage == 14 => "Reset cancelled; wallet preserved".into(),\n                    Ok(xous::Result::Scalar1(66)) if storage == 14 => "Reset complete; storage verified blank".into(),\n                    Ok(xous::Result::Scalar1(67)) if storage == 14 => "Reset failed; check wallet status".into(),\n                    Ok(xous::Result::Scalar1(62)) if storage >= 12')
previous_reset_restore = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth wallet restore") {', '"eth wallet restore" | "eth keyboard test") {')
patch = patch.replace('"eth wallet restore" => 15, _ => 0', '"eth wallet restore" => 15, "eth keyboard test" => 16, _ => 0')
patch = patch.replace('Ok(xous::Result::Scalar1(64)) if storage == 12', 'Ok(xous::Result::Scalar1(68)) if storage == 16 => "Keyboard test complete".into(),\n                    Ok(xous::Result::Scalar1(69)) if storage == 16 => "Keyboard test failed".into(),\n                    Ok(xous::Result::Scalar1(64)) if storage == 12')
previous_keyboard = source.replace(anchor, patch + anchor).encode()
patch = patch.replace('"eth keyboard test") {', '"eth keyboard test" | "eth wallet receive" | "eth receive") {')
patch = patch.replace('"eth keyboard test" => 16, _ => 0', '"eth keyboard test" => 16, "eth wallet receive" | "eth receive" => 17, _ => 0')
patch = patch.replace('Ok(xous::Result::Scalar1(68)) if storage == 16', 'Ok(xous::Result::Scalar1(70)) if storage == 17 => "Sepolia receive QR displayed".into(),\n                    Ok(xous::Result::Scalar1(71)) if storage == 17 => "Receive unavailable".into(),\n                    Ok(xous::Result::Scalar1(68)) if storage == 16')
previous_receive = source.replace(anchor, patch + anchor).encode()
sign_patch = """        if let Some(line) = maybe_cmdline.as_ref() {
            if let Some(hex) = line.trim().strip_prefix("eth sign ") {
                if hex.len() != 184 || !hex.as_bytes().iter().all(|b| b.is_ascii_hexdigit()) {
                    return Ok(Some("ERR invalid transaction request".into()));
                }
                let mut wire = [0u8; 96];
                for i in 0..92 {
                    wire[i] = match u8::from_str_radix(&hex[i*2..i*2+2],16) {
                        Ok(b) => b, Err(_) => return Ok(Some("ERR invalid hex".into())),
                    };
                }
                let cid = match self.common_env.xns.request_connection("_BaoBAB Ethereum_") {
                    Ok(cid) => cid, Err(_) => return Ok(Some("ERR Ethereum unavailable".into())),
                };
                let send = |op, a, b, c, d| xous::send_message(cid,xous::Message::new_blocking_scalar(op,a,b,c,d));
                if !matches!(send(18,0,0,0,0),Ok(xous::Result::Scalar1(72))) {
                    return Ok(Some("ERR transaction begin".into()));
                }
                for (i,chunk) in wire.chunks_exact(12).enumerate() {
                    let word = |j:usize| u32::from_be_bytes([chunk[j],chunk[j+1],chunk[j+2],chunk[j+3]]) as usize;
                    if !matches!(send(19,i*12,word(0),word(4),word(8)),Ok(xous::Result::Scalar1(72))) {
                        return Ok(Some("ERR transaction upload".into()));
                    }
                }
                return Ok(Some(match send(20,0,0,0,0) {
                    Ok(xous::Result::Scalar1(74)) => "BAOBAB/1 TX_OK".into(),
                    _ => "BAOBAB/1 TX_FAILED".into(),
                }));
            }
        }
"""
previous_sign = source.replace(anchor, sign_patch + patch + anchor).encode()
sign_patch = sign_patch.replace("hex.len() != 184", "!matches!(hex.len(),184|256)").replace("let mut wire = [0u8; 96];", "let len=hex.len()/2; let mut wire = [0u8; 132];").replace("for i in 0..92", "for i in 0..len").replace("send(18,0,0,0,0)", "send(18,if len==92 {0}else{len},0,0,0)").replace("wire.chunks_exact(12)", "wire[..((len+11)/12)*12].chunks_exact(12)")
previous_token = source.replace(anchor, sign_patch + patch + anchor).encode()
sign_patch = sign_patch.replace("184|256","184|256|288").replace("[0u8; 132]","[0u8; 144]")
previous_approval = source.replace(anchor, sign_patch + patch + anchor).encode()
sign_patch = sign_patch.replace("184|256|288","184|256|288|376").replace("[0u8; 144]","[0u8; 192]")
legacy_sign_patch = sign_patch
sign_patch = sign_patch.replace('if !matches!(hex.len(),184|256|288|376)', 'let Some((hex, checksum)) = hex.split_once(":") else { return Ok(Some("BAOBAB/1 TX_FAILED".into())); };\n                if checksum.len()!=8 || !checksum.as_bytes().iter().all(|b| b.is_ascii_hexdigit()) { return Ok(Some("BAOBAB/1 TX_FAILED".into())); }\n                let checksum = match u32::from_str_radix(checksum,16) { Ok(v) => v, Err(_) => return Ok(Some("BAOBAB/1 TX_FAILED".into())) };\n                if !matches!(hex.len(),184|256|288|376)')
sign_patch = sign_patch.replace('send(20,0,0,0,0)', 'send(20,checksum as usize,1,0,0)')
assert 'split_once(":")' in sign_patch
patch = sign_patch + patch
expected = source.replace(anchor, patch + anchor).encode()
previous_foreground = expected
patch = patch.replace('"eth wallet receive" | "eth receive") {', '"eth wallet receive" | "eth receive" | "eth app status") {')
patch = patch.replace('"eth wallet receive" | "eth receive" => 17, _ => 0', '"eth wallet receive" | "eth receive" => 17, "eth app status" => 21, _ => 0')
patch = patch.replace('Ok(xous::Result::Scalar1(70)) if storage == 17', 'Ok(xous::Result::Scalar1(80)) if storage == 21 => "BAOBAB/1 APP INACTIVE".into(),\n                    Ok(xous::Result::Scalar1(81)) if storage == 21 => "BAOBAB/1 APP ETHEREUM".into(),\n                    Ok(xous::Result::Scalar1(70)) if storage == 17')
assert '"eth app status" => 21' in patch
expected = source.replace(anchor, patch + anchor).encode()
previous_crc = source.replace(anchor, patch.replace(sign_patch, legacy_sign_patch, 1) + anchor).encode()
target = root / path
normal = Path(__file__).with_name('console-normal.rs').read_bytes()
if target.read_bytes() not in (original, previous, previous_buttons, previous_screen, previous_menu, previous_monitor, previous_trng, previous_benchmark, previous_crypto, previous_storage, previous_wallet, previous_status, previous_reset_restore, previous_keyboard, previous_receive, previous_sign, previous_token, previous_approval, previous_foreground, previous_crc, expected, normal):
    raise SystemExit("Unexpected console modifications; refusing to overwrite")
dirty = subprocess.check_output(["git", "-C", str(root), "status", "--porcelain", "--untracked-files=no"], text=True).splitlines()
if any(line not in (" M " + path, " M libs/bao1x-hal/src/usb/driver.rs") for line in dirty):
    raise SystemExit("Unexpected tracked changes in signer worktree")
mode = sys.argv[2] if len(sys.argv) > 2 else "1"
if mode not in ("0", "1"):
    raise SystemExit("Invalid debug profile")
target.write_bytes(expected if mode == "1" else normal)
