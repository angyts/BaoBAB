mod driver;

use core::fmt::Write;
use String;

use crate::{CommonEnv, ShellCmdApi};
use driver::{ButtonMatrix, Debouncer, BUTTONS};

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
        match args.split(' ').next().unwrap_or("") {
            "read" => {
                let matrix = ButtonMatrix::new();
                let raw = matrix.scan_raw(&env.ticktimer);
                write!(ret, "raw={:03x} ambiguous={} pressed=", raw, ButtonMatrix::ambiguous(raw)).unwrap();
                describe_mask(raw, &mut ret);
            }
            "raw" => {
                let matrix = ButtonMatrix::new();
                let start = env.ticktimer.elapsed_ms();
                let mut previous = u16::MAX;
                while env.ticktimer.elapsed_ms().saturating_sub(start) < 30_000 {
                    let raw = matrix.scan_raw(&env.ticktimer);
                    if raw != previous {
                        log::info!("[BUTTONS RAW] mask={:03x} ambiguous={}", raw, ButtonMatrix::ambiguous(raw));
                        previous = raw;
                    }
                    env.ticktimer.sleep_ms(3).ok();
                }
                write!(ret, "raw scan finished (30s)").unwrap();
            }
            "watch" => {
                let matrix = ButtonMatrix::new();
                let mut debounce = Debouncer::new();
                let start = env.ticktimer.elapsed_ms();
                while env.ticktimer.elapsed_ms().saturating_sub(start) < 30_000 {
                    let raw = matrix.scan_raw(&env.ticktimer);
                    if ButtonMatrix::ambiguous(raw) {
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
