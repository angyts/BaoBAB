mod driver;

use core::fmt::Write;
use String;

use crate::{CommonEnv, ShellCmdApi};
use driver::{Debouncer, BUTTONS};
use xous_names::XousNames;

// Mirror the versioned system scalar ABI until the overlay imports the shared API.
const SYSTEM_NAME: &str = "_BaoBaB System Services_";
const SYSTEM_VERSION: usize = 1;
const OP_INPUT_SCAN_RAW: usize = 0x100;
const STATUS_OK: usize = 0;

fn sample(cid: xous::CID) -> Result<(u16, bool), xous::Error> {
    match xous::send_message(cid, xous::Message::new_blocking_scalar(OP_INPUT_SCAN_RAW, SYSTEM_VERSION, 0, 0, 0))? {
        xous::Result::Scalar2(STATUS_OK, raw) if raw <= 0x3ff => {
            let raw = raw as u16;
            let r1 = raw & 0x1f;
            let r2 = (raw >> 5) & 0x1f;
            Ok((raw, r2 & 0x10 != 0 || (r1 & r2).count_ones() >= 2))
        },
        _ => Err(xous::Error::InternalError),
    }
}

pub struct ButtonsCmd;

fn button_name(button: driver::Button) -> &'static str {
    match button {
        driver::Button::Right => "Right",
        driver::Button::Down => "Down",
        driver::Button::Up => "Up",
        driver::Button::Select => "Select",
        driver::Button::Left => "Left",
        driver::Button::UpperLeft => "UpperLeft",
        driver::Button::UpperRight => "UpperRight",
        driver::Button::LowerLeft => "LowerLeft",
        driver::Button::LowerRight => "LowerRight",
    }
}

fn describe_mask(mask: u16, ret: &mut String) {
    let mut first = true;
    for button in BUTTONS {
        if mask & (button as u16) != 0 {
            if !first { ret.push_str(","); }
            ret.push_str(button_name(button));
            first = false;
        }
    }
    if first { ret.push_str("none"); }
}

impl<'a> ShellCmdApi<'a> for ButtonsCmd {
    cmd_api!(buttons);

    fn process(&mut self, args: String, env: &mut CommonEnv) -> Result<Option<String>, xous::Error> {
        let mut ret = String::new();
        let command = args.split(' ').next().unwrap_or("");
        if !matches!(command, "read" | "raw" | "watch") {
            return Ok(Some(String::from("buttons [read|watch|raw] (watch/raw bounded to 30 seconds)")));
        }
        let xns = XousNames::new()?;
        let cid = xns.request_connection_blocking(SYSTEM_NAME)?;
        match command {
            "read" => {
                let (raw, ambiguous) = sample(cid)?;
                write!(ret, "raw={:03x} ambiguous={} pressed=", raw, ambiguous).unwrap();
                describe_mask(raw, &mut ret);
            }
            "raw" => {
                let start = env.ticktimer.elapsed_ms();
                let mut previous = u16::MAX;
                while env.ticktimer.elapsed_ms().saturating_sub(start) < 30_000 {
                    let (raw, ambiguous) = sample(cid)?;
                    if raw != previous {
                        log::info!("[BUTTONS RAW] mask={:03x} ambiguous={}", raw, ambiguous);
                        previous = raw;
                    }
                    env.ticktimer.sleep_ms(3).ok();
                }
                write!(ret, "raw scan finished (30s)").unwrap();
            }
            "watch" => {
                let mut debounce = Debouncer::new();
                let start = env.ticktimer.elapsed_ms();
                while env.ticktimer.elapsed_ms().saturating_sub(start) < 30_000 {
                    let (raw, ambiguous) = sample(cid)?;
                    if ambiguous {
                        log::warn!("[BUTTONS] ambiguous matrix mask={:03x}; ignored", raw);
                    } else if let Some(stable) = debounce.update(raw, env.ticktimer.elapsed_ms()) {
                        let mut names = String::new();
                        describe_mask(stable, &mut names);
                        log::info!("[BUTTONS] stable mask={:03x}: {}", stable, names);
                    }
                    env.ticktimer.sleep_ms(3).ok();
                }
                write!(ret, "button watch finished (30s)").unwrap();
            }
            _ => {
                write!(ret, "buttons [read|watch|raw] (watch/raw are bounded to 30 seconds)").unwrap();
            }
        }
        Ok(Some(ret))
    }
}
