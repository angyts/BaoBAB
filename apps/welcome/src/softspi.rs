//! Mode-0, MSB-first GPIO SoftSPI transport for the blue V1.5 e-paper adapter.
//!
//! This is a portable transport core only. The Xous implementation of SoftSpiIo
//! must live behind a trusted, resource-owning service; do not implement each
//! edge using IoxHal's per-call IPC methods.

use crate::epaper::{Transport, TransportError};

pub const DEFAULT_HALF_PERIOD_US: u32 = 5; // 100 kHz baseline
pub const FAST_HALF_PERIOD_US: u32 = 1; // 500 kHz candidate; hardware must be requalified
pub const DEFAULT_BUSY_TIMEOUT_US: u64 = 30_000_000;
pub const BUSY_POLL_INTERVAL_US: u32 = 5;

pub trait SoftSpiIo {
    fn set_cs(&mut self, high: bool) -> Result<(), TransportError>;
    fn set_dc(&mut self, data_mode: bool) -> Result<(), TransportError>;
    fn set_sck(&mut self, high: bool) -> Result<(), TransportError>;
    fn set_data_output(&mut self, high: bool) -> Result<(), TransportError>;
    fn set_reset(&mut self, high: bool) -> Result<(), TransportError>;
    fn read_busy(&mut self) -> Result<bool, TransportError>;
    fn delay_us(&mut self, us: u32);
    fn now_us(&self) -> u64;
    fn yield_now(&mut self);
}

pub struct SoftSpiTransport<I> {
    io: I,
    half_period_us: u32,
    busy_timeout_us: u64,
}

impl<I: SoftSpiIo> SoftSpiTransport<I> {
    pub const fn new(io: I) -> Self {
        Self {
            io,
            half_period_us: DEFAULT_HALF_PERIOD_US,
            busy_timeout_us: DEFAULT_BUSY_TIMEOUT_US,
        }
    }

    /// Select a nonzero half-period. 5 us is the known-good 100 kHz
    /// MicroPython baseline. 1 us requests 500 kHz but must be requalified
    /// on the Xous GPIO backend before use.
    pub fn set_half_period_us(&mut self, half_period_us: u32) -> Result<(), TransportError> {
        if half_period_us == 0 {
            return Err(TransportError::Io);
        }
        self.half_period_us = half_period_us;
        Ok(())
    }

    pub fn set_busy_timeout_us(&mut self, timeout_us: u64) -> Result<(), TransportError> {
        if timeout_us == 0 {
            return Err(TransportError::Io);
        }
        self.busy_timeout_us = timeout_us;
        Ok(())
    }

    pub fn io(&self) -> &I {
        &self.io
    }

    pub fn io_mut(&mut self) -> &mut I {
        &mut self.io
    }

    pub fn into_inner(self) -> I {
        self.io
    }

    fn transfer_byte(&mut self, byte: u8) -> Result<(), TransportError> {
        for bit in (0..8).rev() {
            self.io.set_data_output(byte & (1 << bit) != 0)?;
            self.io.delay_us(self.half_period_us);
            self.io.set_sck(true)?;
            self.io.delay_us(self.half_period_us);
            self.io.set_sck(false)?;
        }
        Ok(())
    }

    fn transaction(&mut self, data_mode: bool, bytes: &[u8]) -> Result<(), TransportError> {
        self.io.set_sck(false)?;
        self.io.set_cs(false)?;
        let transfer = (|| {
            self.io.set_dc(data_mode)?;
            for &byte in bytes {
                self.transfer_byte(byte)?;
            }
            Ok(())
        })();
        // Always attempt to release CS, including after a failed GPIO operation.
        let release = self.io.set_cs(true);
        match (transfer, release) {
            (Err(error), _) => Err(error),
            (Ok(()), Err(error)) => Err(error),
            (Ok(()), Ok(())) => Ok(()),
        }
    }

    fn wait_for_busy_level(&mut self, expected: bool) -> Result<(), TransportError> {
        let deadline = self.io.now_us().saturating_add(self.busy_timeout_us);
        loop {
            if self.io.read_busy()? == expected {
                return Ok(());
            }
            if self.io.now_us() >= deadline {
                return Err(TransportError::BusyTimeout);
            }
            self.io.delay_us(BUSY_POLL_INTERVAL_US);
            self.io.yield_now();
        }
    }
}

impl<I: SoftSpiIo> Transport for SoftSpiTransport<I> {
    fn command(&mut self, command: u8) -> Result<(), TransportError> {
        self.transaction(false, &[command])
    }

    fn data(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
        self.transaction(true, bytes)
    }

    fn hardware_reset(&mut self) -> Result<(), TransportError> {
        self.io.set_cs(true)?;
        self.io.set_sck(false)?;
        self.io.set_dc(true)?;
        self.io.set_data_output(true)?;
        self.io.set_reset(false)?;
        self.io.delay_us(10_000);
        self.io.set_reset(true)?;
        self.io.delay_us(10_000);
        Ok(())
    }

    /// BUSY is active high. Internal initialization waits only for idle.
    fn wait_idle(&mut self) -> Result<(), TransportError> {
        self.wait_for_busy_level(false)
    }

    /// A physical activation must assert BUSY and then release it. Merely
    /// observing idle before and after is not accepted as a completed refresh.
    fn wait_busy_cycle(&mut self) -> Result<(), TransportError> {
        self.wait_for_busy_level(true)?;
        self.wait_for_busy_level(false)
    }

    fn deep_sleep(&mut self) -> Result<(), TransportError> {
        // The controller's 0x10/0x01 command enters deep sleep. No extra GPIO
        // action is required; keep CS high and the clock idle.
        self.io.set_cs(true)?;
        self.io.set_sck(false)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{vec, vec::Vec};

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Event {
        Cs(bool),
        Dc(bool),
        Sck(bool),
        Data(bool),
        Reset(bool),
        Delay(u32),
        BusyRead(bool),
        Yield,
    }

    struct MockIo {
        events: Vec<Event>,
        now: u64,
        busy: Vec<bool>,
        busy_index: usize,
        fail_data_at: Option<usize>,
        data_count: usize,
    }

    impl Default for MockIo {
        fn default() -> Self {
            Self {
                events: Vec::new(),
                now: 0,
                busy: vec![false, true, true, false],
                busy_index: 0,
                fail_data_at: None,
                data_count: 0,
            }
        }
    }

    impl SoftSpiIo for MockIo {
        fn set_cs(&mut self, high: bool) -> Result<(), TransportError> {
            self.events.push(Event::Cs(high));
            Ok(())
        }
        fn set_dc(&mut self, data_mode: bool) -> Result<(), TransportError> {
            self.events.push(Event::Dc(data_mode));
            Ok(())
        }
        fn set_sck(&mut self, high: bool) -> Result<(), TransportError> {
            self.events.push(Event::Sck(high));
            Ok(())
        }
        fn set_data_output(&mut self, high: bool) -> Result<(), TransportError> {
            if self.fail_data_at == Some(self.data_count) {
                self.data_count += 1;
                return Err(TransportError::Io);
            }
            self.data_count += 1;
            self.events.push(Event::Data(high));
            Ok(())
        }
        fn set_reset(&mut self, high: bool) -> Result<(), TransportError> {
            self.events.push(Event::Reset(high));
            Ok(())
        }
        fn read_busy(&mut self) -> Result<bool, TransportError> {
            let value = self.busy.get(self.busy_index).copied().unwrap_or(false);
            self.busy_index += 1;
            self.events.push(Event::BusyRead(value));
            Ok(value)
        }
        fn delay_us(&mut self, us: u32) {
            self.now = self.now.saturating_add(us as u64);
            self.events.push(Event::Delay(us));
        }
        fn now_us(&self) -> u64 {
            self.now
        }
        fn yield_now(&mut self) {
            self.events.push(Event::Yield);
        }
    }

    #[test]
    fn writes_command_mode0_msb_first_and_releases_cs() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.command(0xa5).unwrap();
        let events = &transport.io().events;
        assert_eq!(events.first(), Some(&Event::Sck(false)));
        assert_eq!(events[1], Event::Cs(false));
        assert_eq!(events[2], Event::Dc(false));
        let bits: Vec<bool> = events.iter().filter_map(|event| {
            if let Event::Data(bit) = event { Some(*bit) } else { None }
        }).collect();
        assert_eq!(bits, vec![true, false, true, false, false, true, false, true]);
        assert_eq!(events.last(), Some(&Event::Cs(true)));
    }

    #[test]
    fn data_transaction_sets_dc_high_and_transfers_all_bytes() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.data(&[0x80, 0x01]).unwrap();
        assert!(transport.io().events.contains(&Event::Dc(true)));
        assert_eq!(transport.io().events.iter().filter(|e| matches!(e, Event::Data(_))).count(), 16);
    }

    #[test]
    fn failed_transfer_still_releases_chip_select() {
        let mut io = MockIo::default();
        io.fail_data_at = Some(0);
        let mut transport = SoftSpiTransport::new(io);
        assert_eq!(transport.command(0x12), Err(TransportError::Io));
        assert_eq!(transport.io().events.last(), Some(&Event::Cs(true)));
    }

    #[test]
    fn reset_sequence_leaves_bus_idle_and_cs_high() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.hardware_reset().unwrap();
        let events = &transport.io().events;
        assert_eq!(events[0], Event::Cs(true));
        assert_eq!(events[1], Event::Sck(false));
        assert!(events.contains(&Event::Reset(false)));
        assert!(events.contains(&Event::Reset(true)));
        assert_eq!(events.last(), Some(&Event::Delay(10_000)));
    }

    #[test]
    fn busy_wait_requires_assertion_then_release() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.wait_busy_cycle().unwrap();
        assert_eq!(
            transport.io().events.iter().filter(|e| matches!(e, Event::BusyRead(_))).count(),
            4
        );
    }

    #[test]
    fn busy_timeout_is_bounded() {
        let mut io = MockIo::default();
        io.busy = vec![false; 100];
        let mut transport = SoftSpiTransport::new(io);
        transport.set_busy_timeout_us(10).unwrap();
        assert_eq!(transport.wait_busy_cycle(), Err(TransportError::BusyTimeout));
    }

    #[test]
    fn invalid_half_period_is_rejected() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        assert_eq!(transport.set_half_period_us(0), Err(TransportError::Io));
        assert_eq!(transport.set_half_period_us(5), Ok(()));
    }
}
