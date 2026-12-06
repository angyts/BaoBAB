use core::fmt::Write;
use String;
use xous::Message;
use xous_names::XousNames;

use crate::{CommonEnv, ShellCmdApi};

const WELCOME_CONTROL_SERVER: &str = "_BaoBaB Welcome Control_";
const CONTROL_STATUS: usize = 1;
const CONTROL_ACTIVATE: usize = 2;
const CONTROL_PAGE: usize = 4;
const CONTROL_BUTTON_TEST: usize = 5;
const CONTROL_ANIMATION_TEST: usize = 6;
const CONTROL_DISPLAY_TESTS: usize = 7;
const CONTROL_RAM_TEST: usize = 8;
const CONTROL_TEST_MENU: usize = 9;
const CONTROL_FAST_TEST: usize = 10;
const CONTROL_FF_TEST: usize = 11;
const CONTROL_SECURE_CLEAN: usize = 12;
const CONTROL_GHOST_TEST: usize = 13;
const CONTROL_BIO_TEST: usize = 14;
const CONTROL_GPIO_TEST: usize = 15;
const CONTROL_DISPLAY_SLEEP: usize = 17;
const CONTROL_INTEGRITY: usize = 18;
const CONTROL_USB_ECHO: usize = 19;

pub struct AppCmd;

impl AppCmd {
    fn request(opcode: usize, arg1: usize) -> Result<(usize, usize), xous::Error> {
        let xns = XousNames::new()?;
        let cid = xns.request_connection_blocking(WELCOME_CONTROL_SERVER)?;
        match xous::send_message(cid, Message::new_blocking_scalar(opcode, arg1, 0, 0, 0))? {
            xous::Result::Scalar2(first, second) => Ok((first, second)),
            _ => Err(xous::Error::InternalError),
        }
    }

    fn state_name(state: usize) -> &'static str {
        match state {
            0 => "uninitialized",
            1 => "ready",
            2 => "refreshing",
            3 => "sleeping",
            4 => "fault",
            _ => "unknown",
        }
    }
}

impl<'a> ShellCmdApi<'a> for AppCmd {
    cmd_api!(app);

    fn process(&mut self, args: String, _env: &mut CommonEnv) -> Result<Option<String>, xous::Error> {
        let mut ret = String::new();
        let mut tokens = args.split(' ');
        let sub = tokens.next().unwrap_or("");
        let name = tokens.next().unwrap_or("");

        match (sub, name) {
            ("list", "") => { write!(ret, "Resident apps: welcome").unwrap(); }
            ("status", "welcome") => {
                let (state, diag) = Self::request(CONTROL_STATUS, 0)?;
                write!(ret, "welcome: {}; PB4_BUSY={}; TX_FIFO={}; RX_FIFO={}; last_error={}",
                    Self::state_name(state), diag & 1, (diag >> 8) & 0xff,
                    (diag >> 16) & 0xff, (diag >> 24) & 0xff).unwrap();
            }
            ("test", "usb") => {
                let challenge = tokens.next().and_then(|s| u32::from_str_radix(s, 16).ok());
                if let Some(challenge) = challenge {
                    let (echo, marker) = Self::request(CONTROL_USB_ECHO, challenge as usize)?;
                    write!(ret, "USB echo {:08x} IPC={} host comparison required", echo, echo == challenge as usize && marker == 0x4242).unwrap();
                } else {
                    write!(ret, "usage: app test usb <hex-u32>").unwrap();
                }
            }
            ("test", "integrity") => {
                let (pass, packed) = Self::request(CONTROL_INTEGRITY, 0)?;
                write!(ret, "integrity: pass={} fail={} unavailable={}", pass, packed & 0xff, (packed >> 8) & 0xff).unwrap();
            }
            ("sleep", "display") => {
                let (state, result) = Self::request(CONTROL_DISPLAY_SLEEP, 0)?;
                write!(ret, "display sleep returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("start", "welcome") => {
                let (state, diag) = Self::request(CONTROL_ACTIVATE, 0)?;
                write!(ret, "welcome activation returned {}; PB4_BUSY={}; TX_FIFO={}; RX_FIFO={}; last_error={}",
                    Self::state_name(state), diag & 1, (diag >> 8) & 0xff,
                    (diag >> 16) & 0xff, (diag >> 24) & 0xff).unwrap();
            }
            ("page", "next") => {
                let (state, _) = Self::request(CONTROL_PAGE, 0)?;
                write!(ret, "welcome page advanced; state={}", Self::state_name(state)).unwrap();
            }
            ("page", "prev") | ("page", "previous") => {
                let (state, _) = Self::request(CONTROL_PAGE, 1)?;
                write!(ret, "welcome page reversed; state={}", Self::state_name(state)).unwrap();
            }
            ("test", "menu") => {
                let (state, result) = Self::request(CONTROL_TEST_MENU, 0)?;
                write!(ret, "physical Select confirmation returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "display") => {
                let (state, result) = Self::request(CONTROL_DISPLAY_TESTS, 0)?;
                write!(ret, "display test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "ghost") => {
                let (state, result) = Self::request(CONTROL_GHOST_TEST, 0)?;
                write!(ret, "ghosting test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("clean", "display") => {
                let (state, result) = Self::request(CONTROL_SECURE_CLEAN, 0)?;
                write!(ret, "secure_clean returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "ff") => {
                let (state, result) = Self::request(CONTROL_FF_TEST, 0)?;
                write!(ret, "FF partial test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "fast") => {
                let (state, result) = Self::request(CONTROL_FAST_TEST, 0)?;
                write!(ret, "B1/91/C7 fast test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "ram") => {
                let (state, result) = Self::request(CONTROL_RAM_TEST, 0)?;
                write!(ret, "RAM test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "buttons") => {
                let (state, result) = Self::request(CONTROL_BUTTON_TEST, 0)?;
                write!(ret, "button test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "bio") => {
                let (state, result) = Self::request(CONTROL_BIO_TEST, 0)?;
                write!(ret, "BIO 500kHz qualification returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "gpio") => {
                let (state, result) = Self::request(CONTROL_GPIO_TEST, 0)?;
                write!(ret, "GPIO fallback selected {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "animation") => {
                let (state, result) = Self::request(CONTROL_ANIMATION_TEST, 0)?;
                write!(ret, "animation benchmark returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            _ => { write!(ret, "app [list] [status welcome] [start welcome] [page next|prev] [sleep display] [clean display] [test integrity|usb <hex-u32>|menu|display|bio|gpio|ff|fast|ghost|ram|buttons|animation]").unwrap(); }
        }
        Ok(Some(ret))
    }
}
