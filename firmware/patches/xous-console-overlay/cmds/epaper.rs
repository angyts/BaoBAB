use core::fmt::Write;
use String;
use xous::Message;
use xous_names::XousNames;

use crate::{CommonEnv, ShellCmdApi};

const WELCOME_CONTROL_SERVER: &str = "_BaoBaB Welcome Control_";
const CONTROL_STATUS: usize = 1;
const CONTROL_ACTIVATE: usize = 2;
const CONTROL_SELFTEST: usize = 3;

pub struct EpaperCmd;

impl EpaperCmd {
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

impl<'a> ShellCmdApi<'a> for EpaperCmd {
    cmd_api!(epaper);

    fn process(&mut self, args: String, _env: &mut CommonEnv) -> Result<Option<String>, xous::Error> {
        let mut ret = String::new();
        let mut tokens = args.split(' ');
        match tokens.next().unwrap_or("") {
            "status" | "diag" => {
                let (state, diag) = Self::request(CONTROL_STATUS, 0)?;
                write!(ret, "e-paper state={} PB4_BUSY={} TX_FIFO={} RX_FIFO={} last_error={}",
                    Self::state_name(state),
                    diag & 1,
                    (diag >> 8) & 0xff,
                    (diag >> 16) & 0xff,
                    (diag >> 24) & 0xff
                ).unwrap();
            }
            "retry" => {
                let (state, diag) = Self::request(CONTROL_ACTIVATE, 0)?;
                write!(ret, "explicit e-paper retry returned state={} PB4_BUSY={} TX_FIFO={} RX_FIFO={} last_error={}",
                    Self::state_name(state),
                    diag & 1,
                    (diag >> 8) & 0xff,
                    (diag >> 16) & 0xff,
                    (diag >> 24) & 0xff
                ).unwrap();
            }
            "selftest" => {
                let pattern = tokens.next().unwrap_or("");
                let (code, label) = match pattern {
                    "white" => (0, "white"),
                    "black" => (1, "black"),
                    "graphics" => (2, "graphics"),
                    _ => {
                        write!(ret, "epaper selftest [white|black|graphics]").unwrap();
                        return Ok(Some(ret));
                    }
                };
                log::warn!("[EPAPER] explicit {} full F7 test requested; normal-refresh cooldown is enforced", label);
                let (state, diag) = Self::request(CONTROL_SELFTEST, code)?;
                write!(ret, "{} selftest returned state={} PB4_BUSY={} TX_FIFO={} RX_FIFO={} last_error={}",
                    label,
                    Self::state_name(state),
                    diag & 1,
                    (diag >> 8) & 0xff,
                    (diag >> 16) & 0xff,
                    (diag >> 24) & 0xff
                ).unwrap();
            }
            _ => {
                write!(ret, "epaper [status|diag|retry|selftest white|black|graphics]").unwrap();
            }
        }
        Ok(Some(ret))
    }
}
