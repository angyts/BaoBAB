//! Behavioural Xous-side port of the MAX98357A Linux ASoC codec driver's
//! control contract.
//!
//! This module does not generate I2S. BCLK/LRCLK/DIN belong to the separate
//! audio transport. The supplied Linux driver is GPL-2.0-only; this is a
//! clean-room behavioural implementation of its documented public behaviour,
//! not a copied Linux source file. Review repository licensing before
//! distributing a derivative or combining this with GPL-only code.
//!
//! Run the standalone tests with:
//!   rustc --edition=2021 --test max98357a.rs -o /tmp/max98357a-tests
//!   /tmp/max98357a-tests

/// Playback PCM formats advertised by the supplied Linux codec driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcmFormat {
    S16,
    S24,
    S32,
}

/// Discrete playback rates advertised by the supplied Linux codec driver.
/// Do not treat the numeric min/max range as support for every intermediate rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum SampleRate {
    Hz8000 = 8_000,
    Hz16000 = 16_000,
    Hz32000 = 32_000,
    Hz44100 = 44_100,
    Hz48000 = 48_000,
    Hz88200 = 88_200,
    Hz96000 = 96_000,
}

impl SampleRate {
    pub const fn hz(self) -> u32 { self as u32 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channels {
    Mono,
    Stereo,
}

impl Channels {
    pub const fn count(self) -> u8 {
        match self { Self::Mono => 1, Self::Stereo => 2 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackConfig {
    pub format: PcmFormat,
    pub rate: SampleRate,
    pub channels: Channels,
}

/// Raw values received from a caller before converting to the driver's
/// explicitly advertised capability set. This makes unsupported values
/// representable and rejectable rather than relying on an enum that cannot
/// express invalid input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawPlaybackConfig {
    pub format_bits: u8,
    pub sample_rate_hz: u32,
    pub channels: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Start,
    Resume,
    PauseRelease,
    Stop,
    Suspend,
    PausePush,
    Other,
}

/// Platform adapter for the optional SD_MODE GPIO and millisecond delay.
///
/// Implementations should configure the GPIO as an output initially LOW
/// before passing it to `Max98357a::probe`. The driver calls `set_sd_mode(false)`
/// during probe as an explicit second guarantee.
pub trait CodecIo {
    type Error;

    fn set_sd_mode(&mut self, high: bool) -> Result<(), Self::Error>;
    fn delay_ms(&mut self, milliseconds: u32);
}

/// Errors from the codec-control layer.
#[derive(Debug, PartialEq, Eq)]
pub enum CodecError<E> {
    SdMode(E),
    UnsupportedConfiguration,
}

/// Source-faithful behavioural port of the supplied Linux MAX98357A codec
/// driver's optional-SD_MODE and DAPM-gated trigger behaviour.
///
/// `None` for `io` models the Linux driver's optional GPIO being absent:
/// trigger handling is then a complete no-op, including no startup delay.
/// This is relevant to boards where SD_MODE is hard-strapped externally.
pub struct Max98357a<I: CodecIo> {
    io: Option<I>,
    sdmode_delay_ms: u32,
    sdmode_switch: bool,
}

impl<I: CodecIo> Max98357a<I> {
    /// Probe equivalent. If an SD_MODE GPIO is present, initialise it LOW.
    pub fn probe(mut io: Option<I>, sdmode_delay_ms: u32) -> Result<Self, CodecError<I::Error>> {
        if let Some(gpio) = io.as_mut() {
            gpio.set_sd_mode(false).map_err(CodecError::SdMode)?;
        }
        Ok(Self { io, sdmode_delay_ms, sdmode_switch: false })
    }

    /// Validate the typed configuration. Its enums already restrict values
    /// to the exact capabilities advertised by the supplied Linux DAI driver.
    pub const fn supports(_config: PlaybackConfig) -> bool { true }

    /// Validate untrusted/raw caller values against the exact advertised sets.
    /// Linux advertises S16/S24/S32, seven discrete rates, and 1–2 channels.
    pub fn validate_raw(config: RawPlaybackConfig) -> Result<PlaybackConfig, CodecError<I::Error>> {
        let format = match config.format_bits {
            16 => PcmFormat::S16,
            24 => PcmFormat::S24,
            32 => PcmFormat::S32,
            _ => return Err(CodecError::UnsupportedConfiguration),
        };
        let rate = match config.sample_rate_hz {
            8_000 => SampleRate::Hz8000,
            16_000 => SampleRate::Hz16000,
            32_000 => SampleRate::Hz32000,
            44_100 => SampleRate::Hz44100,
            48_000 => SampleRate::Hz48000,
            88_200 => SampleRate::Hz88200,
            96_000 => SampleRate::Hz96000,
            _ => return Err(CodecError::UnsupportedConfiguration),
        };
        let channels = match config.channels {
            1 => Channels::Mono,
            2 => Channels::Stereo,
            _ => return Err(CodecError::UnsupportedConfiguration),
        };
        Ok(PlaybackConfig { format, rate, channels })
    }

    pub fn validate(config: PlaybackConfig) -> Result<(), CodecError<I::Error>> {
        if Self::supports(config) { Ok(()) }
        else { Err(CodecError::UnsupportedConfiguration) }
    }

    /// Equivalent to the Linux DAPM POST_PMU event.
    pub fn dapm_post_pmu(&mut self) { self.sdmode_switch = true; }

    /// Equivalent to the Linux DAPM POST_PMD event.
    pub fn dapm_post_pmd(&mut self) { self.sdmode_switch = false; }

    pub const fn speaker_powered(&self) -> bool { self.sdmode_switch }

    /// Equivalent to max98357a_daiops_trigger().
    ///
    /// Start/resume/pause-release: if the optional GPIO is absent, return
    /// immediately. Otherwise delay first, then drive HIGH only when DAPM
    /// has enabled the speaker.
    ///
    /// Stop/suspend/pause-push: drive LOW immediately when GPIO is present.
    /// Other trigger commands do nothing.
    pub fn trigger(&mut self, trigger: Trigger) -> Result<(), CodecError<I::Error>> {
        let Some(io) = self.io.as_mut() else { return Ok(()); };

        match trigger {
            Trigger::Start | Trigger::Resume | Trigger::PauseRelease => {
                io.delay_ms(self.sdmode_delay_ms);
                if self.sdmode_switch {
                    io.set_sd_mode(true).map_err(CodecError::SdMode)?;
                }
            }
            Trigger::Stop | Trigger::Suspend | Trigger::PausePush => {
                io.set_sd_mode(false).map_err(CodecError::SdMode)?;
            }
            Trigger::Other => {}
        }
        Ok(())
    }

    /// Returns whether this instance has a controllable SD_MODE GPIO.
    /// An externally strapped pin is represented by `None`.
    pub const fn has_sd_mode_gpio(&self) -> bool { self.io.is_some() }

    /// Consume the adapter and return its platform IO object, if present.
    pub fn into_io(self) -> Option<I> { self.io }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Event { Level(bool), Delay(u32) }

    #[derive(Default)]
    struct MockIo { events: Vec<Event>, fail_level: bool }

    impl CodecIo for MockIo {
        type Error = &'static str;

        fn set_sd_mode(&mut self, high: bool) -> Result<(), Self::Error> {
            self.events.push(Event::Level(high));
            if self.fail_level { Err("gpio failure") } else { Ok(()) }
        }

        fn delay_ms(&mut self, ms: u32) { self.events.push(Event::Delay(ms)); }
    }

    fn config(format: PcmFormat, rate: SampleRate, channels: Channels) -> PlaybackConfig {
        PlaybackConfig { format, rate, channels }
    }

    #[test]
    fn probe_initialises_present_gpio_low() {
        let codec = Max98357a::probe(Some(MockIo::default()), 7).unwrap();
        assert_eq!(codec.into_io().unwrap().events, vec![Event::Level(false)]);
    }

    #[test]
    fn absent_gpio_makes_all_triggers_noop_including_delay() {
        let mut codec = Max98357a::<MockIo>::probe(None, 99).unwrap();
        codec.dapm_post_pmu();
        for trigger in [Trigger::Start, Trigger::Resume, Trigger::PauseRelease,
                        Trigger::Stop, Trigger::Suspend, Trigger::PausePush, Trigger::Other] {
            codec.trigger(trigger).unwrap();
        }
        assert!(!codec.has_sd_mode_gpio());
    }

    #[test]
    fn start_delays_then_enables_only_when_dapm_powered() {
        let mut codec = Max98357a::probe(Some(MockIo::default()), 12).unwrap();
        codec.trigger(Trigger::Start).unwrap();
        codec.dapm_post_pmu();
        codec.trigger(Trigger::Start).unwrap();
        let events = codec.into_io().unwrap().events;
        assert_eq!(events, vec![Event::Level(false), Event::Delay(12),
                                Event::Delay(12), Event::Level(true)]);
    }

    #[test]
    fn all_start_family_triggers_share_linux_ordering() {
        let mut codec = Max98357a::probe(Some(MockIo::default()), 3).unwrap();
        codec.dapm_post_pmu();
        for trigger in [Trigger::Start, Trigger::Resume, Trigger::PauseRelease] {
            codec.trigger(trigger).unwrap();
        }
        let events = codec.into_io().unwrap().events;
        assert_eq!(events, vec![Event::Level(false), Event::Delay(3), Event::Level(true),
                                Event::Delay(3), Event::Level(true),
                                Event::Delay(3), Event::Level(true)]);
    }

    #[test]
    fn stop_family_drives_low_without_delay() {
        let mut codec = Max98357a::probe(Some(MockIo::default()), 50).unwrap();
        for trigger in [Trigger::Stop, Trigger::Suspend, Trigger::PausePush] {
            codec.trigger(trigger).unwrap();
        }
        let events = codec.into_io().unwrap().events;
        assert_eq!(events, vec![Event::Level(false), Event::Level(false),
                                Event::Level(false), Event::Level(false)]);
    }

    #[test]
    fn dapm_power_down_prevents_next_start_from_enabling_gpio() {
        let mut codec = Max98357a::probe(Some(MockIo::default()), 0).unwrap();
        codec.dapm_post_pmu();
        codec.dapm_post_pmd();
        assert!(!codec.speaker_powered());
        codec.trigger(Trigger::Start).unwrap();
        let events = codec.into_io().unwrap().events;
        assert_eq!(events, vec![Event::Level(false), Event::Delay(0)]);
    }

    #[test]
    fn gpio_errors_propagate() {
        let mut io = MockIo::default();
        io.fail_level = true;
        assert_eq!(Max98357a::probe(Some(io), 0).err(),
                   Some(CodecError::SdMode("gpio failure")));
    }

    #[test]
    fn accepts_all_advertised_formats_rates_and_channel_counts() {
        for format_bits in [16, 24, 32] {
            for sample_rate_hz in [8_000, 16_000, 32_000, 44_100, 48_000, 88_200, 96_000] {
                for channels in [1, 2] {
                    assert!(Max98357a::<MockIo>::validate_raw(RawPlaybackConfig {
                        format_bits, sample_rate_hz, channels
                    }).is_ok());
                }
            }
        }
    }

    #[test]
    fn rejects_unadvertised_rates_formats_and_channel_counts() {
        for sample_rate_hz in [11_025, 12_000, 22_050, 24_000, 64_000] {
            assert_eq!(Max98357a::<MockIo>::validate_raw(RawPlaybackConfig {
                format_bits: 16, sample_rate_hz, channels: 2
            }), Err(CodecError::UnsupportedConfiguration));
        }
        for format_bits in [8, 20, 24 + 1, 64] {
            assert_eq!(Max98357a::<MockIo>::validate_raw(RawPlaybackConfig {
                format_bits, sample_rate_hz: 48_000, channels: 2
            }), Err(CodecError::UnsupportedConfiguration));
        }
        for channels in [0, 3, 8] {
            assert_eq!(Max98357a::<MockIo>::validate_raw(RawPlaybackConfig {
                format_bits: 16, sample_rate_hz: 48_000, channels
            }), Err(CodecError::UnsupportedConfiguration));
        }
    }
}
