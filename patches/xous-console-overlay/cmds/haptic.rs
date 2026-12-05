mod haptic_api;

use core::fmt::Write;
use String;

use crate::{CommonEnv, ShellCmdApi};
use haptic_api::Haptic;

pub struct HapticCmd;

impl<'a> ShellCmdApi<'a> for HapticCmd {
    cmd_api!(haptic);

    fn process(&mut self, args: String, _env: &mut CommonEnv) -> Result<Option<String>, xous::Error> {
        let mut ret = String::new();
        let mut tokens = args.split(' ');
        match tokens.next().unwrap_or("") {
            "probe" => {
                let mut haptic = Haptic::new();
                match haptic.probe() {
                    Ok(status) => write!(ret, "DRV2605L detected; STATUS={:02X}", status).unwrap(),
                    Err(error) => write!(ret, "DRV2605L probe failed: {:?}", error).unwrap(),
                }
            }
            "audit" => {
                let mut haptic = Haptic::new();
                match haptic.audit(&mut ret) {
                    Ok(()) => log::info!("[HAPTIC] register audit passed: {}", ret),
                    Err(error) => write!(ret, "audit failed: {:?}", error).unwrap(),
                }
            }
            "stop" => {
                let mut haptic = Haptic::new();
                match haptic.stop() {
                    Ok(()) => write!(ret, "DRV2605L stop/standby requested").unwrap(),
                    Err(error) => write!(ret, "stop failed: {:?}", error).unwrap(),
                }
            }
            "pulse" => {
                let amplitude = tokens.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
                let duration = tokens.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
                let mut haptic = Haptic::new();
                match haptic.pulse(amplitude, duration, &mut ret) {
                    Ok(()) => log::info!("[HAPTIC] bounded RTP pulse passed: {}", ret),
                    Err(error) => write!(ret, "pulse failed: {:?}", error).unwrap(),
                }
            }
            _ => {
                write!(ret, "haptic [probe|audit|stop|pulse <amplitude 0..127> <duration_ms 1..200>]").unwrap();
            }
        }
        Ok(Some(ret))
    }
}
