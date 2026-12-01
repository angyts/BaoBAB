use crate::{CommonEnv, ShellCmdApi};
use bio_lib::i2s_audio::{I2sTone, DEFAULT_PEAK};
use core::fmt::Write;
use String;

/// One-command inventory and bring-up for Baochip audio output backends.
///
/// This first integration deliberately attempts only the existing BIO-I2S
/// path, which matches the user's connected MAX98357A. Other backends are
/// visible and report why they are skipped until their hardware routes and
/// drivers are validated.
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
                out.push_str("[BIO-I2S / MAX98357A] AUDIO NOT VERIFIED: successful FIFO completion does not prove audible output.\n");
            }
            Err(error) => {
                writeln!(out, "[BIO-I2S / MAX98357A] FAIL: {:?}", error).unwrap();
            }
        }
    }

    fn print_skips(out: &mut String) {
        out.push_str("[UDMA-I2S / MAX98357A] SKIP: the silicon I2S TX block exists, but this Xous build has no I2S TX driver and the dedicated master pads are not verified on the Dabao header.\n");
        out.push_str("[HARDWARE-PWM] SKIP: needs PB1/PWM1 plus an RC filter and an analogue-input amplifier. The connected MAX98357A accepts digital I2S, not analogue PWM.\n");
        out.push_str("[BIO-PWM] SKIP: needs a validated BIO PWM/pulse-density generator, a free output route, an RC filter and an analogue-input amplifier.\n");
        out.push_str("[GPIO-TONE] SKIP: needs a separate suitable piezo/amplifier output. Do not connect a speaker directly to a Baochip GPIO.\n");
    }

    fn help(out: &mut String) {
        out.push_str("BaoBAB audio experiment suite\n");
        out.push_str("  audiosuite all       Run available audio bring-up and report all backends\n");
        out.push_str("  audiosuite bio-i2s   Try 440 Hz over BIO I2S to the connected MAX98357A\n");
        out.push_str("  audiosuite status    Show backend availability and hardware requirements\n");
        out.push_str("  audiosuite help      Show this help\n");
        out.push_str("Unavailable routes are reported as SKIP, not silently treated as tests.\n");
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
            "status" => {
                out.push_str("Audio backend inventory (Dabao / Baochip-1x):\n");
                out.push_str("BIO-I2S: AVAILABLE for current PC8/PC10/PC11 wiring; playback waveform/audibility not yet verified.\n");
                out.push_str("UDMA-I2S: NOT READY; driver and accessible pad route unverified.\n");
                out.push_str("Hardware PWM: NOT READY; analogue amplifier/filter not connected.\n");
                out.push_str("BIO-PWM: NOT READY; analogue amplifier/filter not connected.\n");
                out.push_str("GPIO tone: NOT READY; separate output/amplifier not assigned.\n");
                Self::print_skips(&mut out);
            }
            "bio-i2s" => {
                if args.next().is_some() {
                    out.push_str("Usage: audiosuite bio-i2s");
                } else {
                    Self::run_bio_i2s(&mut out);
                }
            }
            "all" => {
                if args.next().is_some() {
                    out.push_str("Usage: audiosuite all");
                } else {
                    out.push_str("BaoBAB audio suite: running each backend that is safe and available on the current wiring.\n");
                    Self::run_bio_i2s(&mut out);
                    out.push_str("\nRemaining backend results:\n");
                    Self::print_skips(&mut out);
                    out.push_str("\nSuite finished. BIO-I2S transfer completion is not an audible PASS; listen for the bounded tone and verify live I2S pins before declaring success.\n");
                }
            }
            _ => {
                out.push_str("Usage: audiosuite help | status | all | bio-i2s");
            }
        }
        Ok(Some(out))
    }
}
