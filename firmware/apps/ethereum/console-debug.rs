use core::fmt::Write;
use std::{
    collections::HashMap,
    sync::{Arc, atomic::AtomicBool},
};

use String;
use bao1x_hal_service::trng;
use xous::MessageEnvelope;

/////////////////////////// Common items to all commands
pub trait ShellCmdApi<'a> {
    // user implemented:
    // called to process the command with the remainder of the string attached
    fn process(&mut self, args: String, env: &mut CommonEnv) -> Result<Option<String>, xous::Error>;
    // called to process incoming messages that may have been origniated by the most recently issued command
    fn callback(
        &mut self,
        msg: &MessageEnvelope,
        _env: &mut CommonEnv,
    ) -> Result<Option<String>, xous::Error> {
        log::info!("received unhandled message {:?}", msg);
        Ok(None)
    }

    // created with cmd_api! macro
    // checks if the command matches the current verb in question
    fn matches(&self, verb: &str) -> bool;
    // returns my verb
    fn verb(&self) -> &'static str;
}
// the argument to this macro is the command verb
macro_rules! cmd_api {
    ($verb:expr) => {
        fn verb(&self) -> &'static str { stringify!($verb) }
        fn matches(&self, verb: &str) -> bool { if verb == stringify!($verb) { true } else { false } }
    };
}

/////////////////////////// Command shell integration
pub struct CommonEnv {
    ticktimer: ticktimer::Ticktimer,
    cb_registrations: HashMap<u32, String>,
    trng: trng::Trng,
    #[allow(dead_code)]
    xns: xous_names::XousNames,
    echo: Arc<AtomicBool>,
}
impl CommonEnv {
    #[allow(dead_code)]
    pub fn register_handler(&mut self, verb: String) -> u32 {
        let mut key: u32;
        loop {
            key = self.trng.get_u32().unwrap();
            // reserve the bottom 1000 IDs for the main loop enums.
            if !self.cb_registrations.contains_key(&key) && (key > 1000) {
                break;
            }
        }
        self.cb_registrations.insert(key, verb);
        key
    }
}

/*
    To add a new command:
        0. ensure that the command implements the ShellCmdApi (above)
        1. mod/use the new command
        2. create an entry for the command's storage in the CmdEnv structure
        3. initialize the persistant storage here
        4. add it to the "commands" array in the dispatch() routine below

    Side note: if your command doesn't require persistent storage, you could,
    technically, generate the command dynamically every time it's called. Echo
    demonstrates this.
*/

///// 1. add your module here, and pull its namespace into the local crate
mod echo;
use echo::*;
mod ver;
use ver::*;
mod test;
use test::*;
#[cfg(feature = "extra-cmds")]
mod trng_cmd;
#[cfg(feature = "extra-cmds")]
use trng_cmd::*;
#[cfg(feature = "extra-cmds")]
mod usb;
#[cfg(feature = "extra-cmds")]
use usb::*;
#[cfg(feature = "aestests")]
mod aes_cmd;
#[cfg(feature = "aestests")]
use aes_cmd::*;
mod i2cdetect;
use i2cdetect::*;
mod ws2812;
use ws2812::*;
mod touch;
use touch::*;
mod bio;
use bio::*;

pub struct CmdEnv {
    common_env: CommonEnv,
    lastverb: String,
    ///// 2. declare storage for your command here.
    #[cfg(feature = "extra-cmds")]
    trng_cmd: TrngCmd,
    #[cfg(feature = "extra-cmds")]
    usb: Usb,
    #[cfg(feature = "aestests")]
    aes_cmd: Aes,
    ws2812_cmd: Ws2812,
    touch_cmd: Touch,
    bio: BioLoader,
}
impl CmdEnv {
    pub fn new(xns: &xous_names::XousNames, echo: Arc<AtomicBool>) -> CmdEnv {
        let ticktimer = ticktimer::Ticktimer::new().expect("Couldn't connect to Ticktimer");
        // _ prefix allows us to leave the `mut` here without creating a warning.
        // the `mut` option is needed for some features.
        let mut _common = CommonEnv {
            ticktimer,
            cb_registrations: HashMap::new(),
            trng: trng::Trng::new(&xns).unwrap(),
            xns: xous_names::XousNames::new().unwrap(),
            echo,
        };
        #[cfg(feature = "aestests")]
        let aes_cmd = Aes::new(&xns, &mut _common);
        CmdEnv {
            common_env: _common,
            lastverb: String::new(),
            ///// 3. initialize your storage, by calling new()
            #[cfg(feature = "extra-cmds")]
            trng_cmd: {
                log::debug!("trng");
                TrngCmd::new()
            },
            #[cfg(feature = "extra-cmds")]
            usb: Usb::new(),
            #[cfg(feature = "aestests")]
            aes_cmd,
            ws2812_cmd: Ws2812::new(),
            touch_cmd: Touch::new(),
            bio: BioLoader::new(),
        }
    }

    pub fn dispatch(
        &mut self,
        maybe_cmdline: Option<&mut String>,
        maybe_callback: Option<&MessageEnvelope>,
    ) -> Result<Option<String>, xous::Error> {
        if let Some(line) = maybe_cmdline.as_ref() {
            if let Some(hex) = line.trim().strip_prefix("eth sign ") {
                let Some((hex, checksum)) = hex.split_once(":") else { return Ok(Some("BAOBAB/1 TX_FAILED".into())); };
                if checksum.len()!=8 || !checksum.as_bytes().iter().all(|b| b.is_ascii_hexdigit()) { return Ok(Some("BAOBAB/1 TX_FAILED".into())); }
                let checksum = match u32::from_str_radix(checksum,16) { Ok(v) => v, Err(_) => return Ok(Some("BAOBAB/1 TX_FAILED".into())) };
                if !matches!(hex.len(),184|256|288|376) || !hex.as_bytes().iter().all(|b| b.is_ascii_hexdigit()) {
                    return Ok(Some("ERR invalid transaction request".into()));
                }
                let len=hex.len()/2; let mut wire = [0u8; 192];
                for i in 0..len {
                    wire[i] = match u8::from_str_radix(&hex[i*2..i*2+2],16) {
                        Ok(b) => b, Err(_) => return Ok(Some("ERR invalid hex".into())),
                    };
                }
                let cid = match self.common_env.xns.request_connection("_BaoBAB Ethereum_") {
                    Ok(cid) => cid, Err(_) => return Ok(Some("ERR Ethereum unavailable".into())),
                };
                let send = |op, a, b, c, d| xous::send_message(cid,xous::Message::new_blocking_scalar(op,a,b,c,d));
                if !matches!(send(18,if len==92 {0}else{len},0,0,0),Ok(xous::Result::Scalar1(72))) {
                    return Ok(Some("ERR transaction begin".into()));
                }
                for (i,chunk) in wire[..((len+11)/12)*12].chunks_exact(12).enumerate() {
                    let word = |j:usize| u32::from_be_bytes([chunk[j],chunk[j+1],chunk[j+2],chunk[j+3]]) as usize;
                    if !matches!(send(19,i*12,word(0),word(4),word(8)),Ok(xous::Result::Scalar1(72))) {
                        return Ok(Some("ERR transaction upload".into()));
                    }
                }
                return Ok(Some(match send(20,checksum as usize,1,0,0) {
                    Ok(xous::Result::Scalar1(74)) => "BAOBAB/1 TX_OK".into(),
                    _ => "BAOBAB/1 TX_FAILED".into(),
                }));
            }
        }
        // BaoBAB transport probe: no signing or hardware access.
        if let Some(line) = maybe_cmdline.as_ref() {
            if matches!(line.trim(), "eth ping" | "eth buttons" | "eth screen" | "eth menu" | "eth buttons monitor" | "eth trng" | "eth trng test" | "eth crypto test" | "eth storage test" | "eth storage verify" | "eth wrap test" | "eth wallet status" | "eth wallet create" | "eth wallet address" | "eth wallet verify" | "eth wallet reset" | "eth wallet restore" | "eth keyboard test" | "eth wallet receive" | "eth receive" | "eth app status") {
                let buttons = line.trim() == "eth buttons";
                let screen = line.trim() == "eth screen";
                let menu = line.trim() == "eth menu";
                let monitor = line.trim() == "eth buttons monitor";
                let trng = line.trim() == "eth trng";
                let trng_test = line.trim() == "eth trng test";
                let crypto = line.trim() == "eth crypto test";
                let storage = match line.trim() { "eth storage test" => 8, "eth storage verify" => 9, "eth wrap test" => 10, "eth wallet status" => 11, "eth wallet create" => 12, "eth wallet address" | "eth wallet verify" => 13, "eth wallet reset" => 14, "eth wallet restore" => 15, "eth keyboard test" => 16, "eth wallet receive" | "eth receive" => 17, "eth app status" => 21, _ => 0 };
                let cid = match self.common_env.xns.request_connection("_BaoBAB Ethereum_") {
                    Ok(cid) => cid,
                    Err(_) => return Ok(Some("ERR Ethereum unavailable".into())),
                };
                let response = xous::send_message(
                    cid, xous::Message::new_blocking_scalar(if storage != 0 { storage } else if crypto { 7 } else if trng_test { 6 } else if trng { 5 } else if monitor { 4 } else if menu { 3 } else if screen { 2 } else if buttons { 1 } else { 0 }, 0, 0, 0, 0),
                );
                return Ok(Some(match response {
                    Ok(xous::Result::Scalar1(50)) if storage == 11 => "Blank candidate".into(),
                    Ok(xous::Result::Scalar1(51)) if storage == 11 => "Uninitialized".into(),
                    Ok(xous::Result::Scalar1(53)) if storage == 11 => "Interrupted provisioning".into(),
                    Ok(xous::Result::Scalar1(54)) if storage == 11 => "Corrupted or unknown record".into(),
                    Ok(xous::Result::Scalar1(55)) if storage == 11 => "Storage unavailable".into(),
                    Ok(xous::Result::Scalar1(56)) if storage == 11 => "Unsupported version".into(),
                    Ok(xous::Result::Scalar1(52)) if storage == 11 => "Record present".into(),
                    Ok(xous::Result::Scalar1(60)) if storage >= 12 => "Wallet storage qualification required".into(),
                    Ok(xous::Result::Scalar1(61)) if storage == 12 || storage == 15 => "Wallet storage not blank".into(),
                    Ok(xous::Result::Scalar1(80)) if storage == 21 => "BAOBAB/1 APP INACTIVE".into(),
                    Ok(xous::Result::Scalar1(81)) if storage == 21 => "BAOBAB/1 APP ETHEREUM".into(),
                    Ok(xous::Result::Scalar1(70)) if storage == 17 => "Sepolia receive QR displayed".into(),
                    Ok(xous::Result::Scalar1(71)) if storage == 17 => "Receive unavailable".into(),
                    Ok(xous::Result::Scalar1(68)) if storage == 16 => "Keyboard test complete".into(),
                    Ok(xous::Result::Scalar1(69)) if storage == 16 => "Keyboard test failed".into(),
                    Ok(xous::Result::Scalar1(64)) if storage == 12 => "Existing wallet verified; creation blocked".into(),
                    Ok(xous::Result::Scalar1(65)) if storage == 14 => "Reset cancelled; wallet preserved".into(),
                    Ok(xous::Result::Scalar1(66)) if storage == 14 => "Reset complete; storage verified blank".into(),
                    Ok(xous::Result::Scalar1(67)) if storage == 14 => "Reset failed; check wallet status".into(),
                    Ok(xous::Result::Scalar1(62)) if storage >= 12 => "Wallet address verified".into(),
                    Ok(xous::Result::Scalar1(63)) if storage >= 12 => "Wallet operation failed or cancelled".into(),
                    Ok(xous::Result::Scalar1(40)) if storage == 8 => "Storage pattern present".into(),
                    Ok(xous::Result::Scalar1(41)) if storage == 8 => "Storage write blocked or read failed; inspect log".into(),
                    Ok(xous::Result::Scalar1(42)) if storage == 9 => "Storage persistence OK".into(),
                    Ok(xous::Result::Scalar1(43)) if storage == 9 => "Storage pattern absent or read failed".into(),
                    Ok(xous::Result::Scalar1(44)) if storage == 10 => "AES-KWP roundtrip and rejection OK".into(),
                    Ok(xous::Result::Scalar1(45)) if storage == 10 => "AES-KWP test FAILED".into(),
                    Ok(xous::Result::Scalar1(46)) if storage != 0 => "Keystore unavailable".into(),
                    Ok(xous::Result::Scalar1(24)) if crypto => "Crypto self-test OK".into(),
                    Ok(xous::Result::Scalar1(25)) if crypto => "Crypto self-test FAILED".into(),
                    Ok(xous::Result::Scalar1(22)) if trng_test => "TRNG smoke test OK".into(),
                    Ok(xous::Result::Scalar1(23)) if trng_test => "TRNG smoke test flagged or failed".into(),
                    Ok(xous::Result::Scalar1(21)) if trng => "TRNG OK".into(),
                    Ok(xous::Result::Scalar1(20)) if monitor => "Monitor complete".into(),
                    Ok(xous::Result::Scalar1(10)) if menu => "Selected A".into(),
                    Ok(xous::Result::Scalar1(11)) if menu => "Selected B".into(),
                    Ok(xous::Result::Scalar1(12)) if menu => "Cancelled".into(),
                    Ok(xous::Result::Scalar1(13)) if menu => "Timed out".into(),
                    Ok(xous::Result::Scalar1(2)) if screen => "display OK".into(),
                    Ok(xous::Result::Scalar1(1)) if !buttons && !screen => "pong".into(),
                    Ok(xous::Result::Scalar1(raw)) if buttons && raw & !0x3ff == 0x1000 => format!("raw={:03x}", raw & 0x3ff),
                    _ => "ERR Ethereum IPC".into(),
                }));
            }
        }
        let mut ret = String::new();

        let mut echo_cmd = Echo {}; // this command has no persistent storage, so we can "create" it every time we call dispatch (but it's a zero-cost absraction so this doesn't actually create any instructions)
        let mut ver_cmd = Ver {};
        let mut console_cmd = Test {};
        let mut i2cdetect_cmd = I2cDetect {};

        let commands: &mut [&mut dyn ShellCmdApi] = &mut [
            ///// 4. add your command to this array, so that it can be looked up and dispatched
            &mut echo_cmd,
            &mut ver_cmd,
            #[cfg(feature = "extra-cmds")]
            &mut self.trng_cmd,
            &mut i2cdetect_cmd,
            &mut console_cmd,
            #[cfg(feature = "extra-cmds")]
            &mut self.usb,
            #[cfg(feature = "aestests")]
            &mut self.aes_cmd,
            &mut self.ws2812_cmd,
            &mut self.touch_cmd,
            &mut self.bio,
        ];

        if let Some(cmdline) = maybe_cmdline {
            let maybe_verb = tokenize(cmdline);

            let mut cmd_ret: Result<Option<String>, xous::Error> = Ok(None);
            if let Some(verb_string) = maybe_verb {
                let verb = &verb_string;

                // search through the list of commands linearly until one matches,
                // then run it.
                let mut match_found = false;
                for cmd in commands.iter_mut() {
                    if cmd.matches(verb) {
                        match_found = true;
                        cmd_ret = cmd.process(cmdline.to_string(), &mut self.common_env);
                        self.lastverb.clear();
                        write!(self.lastverb, "{}", verb).expect("SHCH: couldn't record last verb");
                    };
                }

                // if none match, create a list of available commands
                if !match_found {
                    let mut first = true;
                    write!(ret, "Commands: ").unwrap();
                    for cmd in commands.iter() {
                        if !first {
                            ret.push_str(", ");
                        }
                        ret.push_str(cmd.verb());
                        first = false;
                    }
                    Ok(Some(ret))
                } else {
                    cmd_ret
                }
            } else {
                Ok(None)
            }
        } else if let Some(callback) = maybe_callback {
            let mut cmd_ret: Result<Option<String>, xous::Error> = Ok(None);
            // first check and see if we have a callback registration; if not, just map to the last verb
            let verb = match self.common_env.cb_registrations.get(&(callback.body.id() as u32)) {
                Some(verb) => &verb,
                None => &self.lastverb,
            };
            // now dispatch
            let mut verbfound = false;
            for cmd in commands.iter_mut() {
                if cmd.matches(verb) {
                    cmd_ret = cmd.callback(callback, &mut self.common_env);
                    verbfound = true;
                    break;
                };
            }
            if verbfound { cmd_ret } else { Ok(None) }
        } else {
            Ok(None)
        }
    }
}

/// extract the first token, as delimited by spaces
/// modifies the incoming line by removing the token and returning the remainder
/// returns the found token
/// note: we don't have split() because of nostd
pub fn tokenize(line: &mut String) -> Option<String> {
    let mut token = String::new();
    let mut retline = String::new();

    let lineiter = line.as_str().chars();
    let mut foundspace = false;
    let mut foundrest = false;
    for ch in lineiter {
        if ch != ' ' && !foundspace {
            token.push(ch);
        } else if foundspace && foundrest {
            retline.push(ch);
        } else if foundspace && ch != ' ' {
            // handle case of multiple spaces in a row
            foundrest = true;
            retline.push(ch);
        } else {
            foundspace = true;
            // consume the space
        }
    }
    line.clear();
    write!(line, "{}", retline.as_str()).unwrap();
    if token.len() > 0 { Some(token) } else { None }
}
