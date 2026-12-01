use crate::{CommonEnv, ShellCmdApi};
use bio_lib::i2s_audio::{I2sTone, DEFAULT_PEAK};
use core::fmt::Write;
use String;

/// One-command inventory and bring-up for Baochip audio output backends.
///
/// BIO-I2S is the only backend that currently matches the connected
/// MAX98357A and has a Xous playback implementation. Other backends remain
/// selectable but report SKIP until their driver and compatible hardware
/// route are available.
pub struct AudioSuiteCmd;

impl AudioSuiteCmd {
    fn run_bio_i2s(out: &mut String) {
        out.push_str("[BIO-I2S / MAX98357A] RUNNING bounded 440 Hz tone...\n");
        match I2sTone::play_440(DEFAULT_PEAK) {
            Ok(report) => {
                writeln!(
                    out,
                    "[BIO-I2S / MAX98357A] TRANSFER COMPLETE: quantum={} Hz (configured), BCLK={} Hz (derived), LRCLK={} Hz (derived), frames={}, peak={}.",
                    report.quantum_hz,
                    report.bclk_hz,
                    report.lrclk_hz,
                    report.frames,
                    report.peak_sample
                ).unwrap();
                out.push_str("[BIO-I2S / MAX98357A] AUDIO NOT VERIFIED: the earlier hardware tone completed but was inaudible; this result only confirms FIFO/kernel completion.\n");
            }
            Err(error) => {
                writeln!(out, "[BIO-I2S / MAX98357A] FAIL: {:?}", error).unwrap();
            }
        }
    }

    fn skip_udma_i2s(out: &mut String) {
        out.push_str("[UDMA-I2S / MAX98357A] SKIP: silicon TX RTL exists, but this Xous build has no I2S TX driver and the dedicated master pads are not verified on the Dabao header.\n");
    }

    fn skip_hardware_pwm(out: &mut String) {
        out.push_str("[HARDWARE-PWM] SKIP: requires PB1/PWM1, an RC low-pass filter and an analogue-input amplifier. The connected MAX98357A accepts digital I2S, not analogue PWM.\n");
    }

    fn skip_bio_pwm(out: &mut String) {
        out.push_str("[BIO-PWM] SKIP: requires a validated BIO PWM/pulse-density driver, a free output route, RC filter and analogue-input amplifier.\n");
    }

    fn skip_gpio_tone(out: &mut String) {
        out.push_str("[GPIO-TONE] SKIP: requires a separately assigned test pin and a suitable piezo/amplifier. Never drive a speaker directly from a Baochip GPIO.\n");
    }

    fn print_status(out: &mut String) {
        out.push_str("Audio backend inventory (Dabao / Baochip-1x):\n");
        out.push_str("BIO-I2S: DRIVER PRESENT; current PC8/PC10/PC11 to MAX98357A route. Previous transfer completed but produced no audible sound.\n");
        out.push_str("UDMA-I2S: DRIVER ABSENT; physical master-pad route unverified.\n");
        out.push_str("Hardware PWM: driver exists in the public SDK; analogue amplifier/filter not connected.\n");
        out.push_str("BIO-PWM: no validated playback driver; analogue amplifier/filter not connected.\n");
        out.push_str("GPIO tone: diagnostic backend not implemented; suitable load not assigned.\n");
    }

    fn help(out: &mut String) {
        out.push_str("BaoBAB audio experiment suite\n");
        out.push_str("  audiosuite all       Run BIO-I2S and report every other backend\n");
        out.push_str("  audiosuite status    Show backend availability\n");
        out.push_str("  audiosuite bio-i2s   Try bounded 440 Hz over BIO I2S / MAX98357A\n");
        out.push_str("  audiosuite udma-i2s  Report dedicated I2S TX availability\n");
        out.push_str("  audiosuite pwm       Report hardware PWM analogue-output availability\n");
        out.push_str("  audiosuite bio-pwm   Report BIO PWM analogue-output availability\n");
        out.push_str("  audiosuite gpio-tone Report GPIO tone diagnostic availability\n");
        out.push_str("Unavailable routes report SKIP with their hardware/driver prerequisite.\n");
    }
}

impl<'a> ShellCmdApi<'a> for AudioSuiteCmd {
    cmd_api!(audiosuite);

    fn process(
        &mut self,
        args: String,
        _env: &mut CommonEnv,
    ) -> Result<Option<String>, xous::Error> {
        let mut out = String::new();
        let mut args = args.split_whitespace();
        match args.next().unwrap_or("") {
            "help" | "" => Self::help(&mut out),
            "status" => Self::print_status(&mut out),
            "bio-i2s" => {
                if args.next().is_some() {
                    out.push_str("Usage: audiosuite bio-i2s");
                } else {
                    Self::run_bio_i2s(&mut out);
                }
            }
            "udma-i2s" => Self::skip_udma_i2s(&mut out),
            "pwm" => Self::skip_hardware_pwm(&mut out),
            "bio-pwm" => Self::skip_bio_pwm(&mut out),
            "gpio-tone" => Self::skip_gpio_tone(&mut out),
            "all" => {
                if args.next().is_some() {
                    out.push_str("Usage: audiosuite all");
                } else {
                    out.push_str("BaoBAB audio suite: running the available current-hardware route.\n");
                    Self::run_bio_i2s(&mut out);
                    out.push_str("\nOther backend results:\n");
                    Self::skip_udma_i2s(&mut out);
                    Self::skip_hardware_pwm(&mut out);
                    Self::skip_bio_pwm(&mut out);
                    Self::skip_gpio_tone(&mut out);
                    out.push_str("\nSuite finished. A transfer-complete result is not an audible PASS.\n");
                }
            }
            _ => Self::help(&mut out),
        }
        Ok(Some(out))
    }
}
