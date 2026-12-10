//! Mode-0, MSB-first GPIO SoftSPI transport for the blue V1.5 e-paper adapter.
//!
//! This is a portable transport core only. The Xous implementation of SoftSpiIo
//! must live behind a trusted, resource-owning service; do not implement each
//! edge using IoxHal's per-call IPC methods.

use crate::epaper::{Transport, TransportError};

pub const DEFAULT_HALF_PERIOD_US: u32 = 5; // 100 kHz baseline
pub const FAST_HALF_PERIOD_US: u32 = 1; // 500 kHz candidate; hardware must be requalified
pub const DEFAULT_BUSY_ASSERT_TIMEOUT_US: u64 = 2_000_000;
pub const DEFAULT_BUSY_TIMEOUT_US: u64 = 30_000_000;

pub trait SoftSpiIo {
    fn wait_normal_refresh_interval(&mut self) -> Result<(), TransportError> { Ok(()) }
    /// Record completion only after BUSY assertion and release have both succeeded.
    fn record_normal_refresh_completed(&mut self) {}
    /// Preserve normal refresh cooldown across explicit backend switches.
    fn normal_refresh_timestamp(&self) -> Option<u64> { None }
    fn set_normal_refresh_timestamp(&mut self, _timestamp: Option<u64>) {}
    fn set_cs(&mut self, high: bool) -> Result<(), TransportError>;
    fn set_dc(&mut self, data_mode: bool) -> Result<(), TransportError>;
    fn set_sck(&mut self, high: bool) -> Result<(), TransportError>;
    fn set_data_output(&mut self, high: bool) -> Result<(), TransportError>;
    fn set_reset(&mut self, high: bool) -> Result<(), TransportError>;
    /// Wait for the requested active-high BUSY level with a finite deadline.
    /// Implementations should use a GPIO interrupt or scheduler-friendly wait;
    /// do not spin for the entire e-paper refresh duration.
    fn wait_busy_level(&mut self, high: bool, timeout_us: u64) -> Result<(), TransportError>;
    /// Match the MicroPython power-off helper: tolerate no short assertion
    /// within 20ms, but if BUSY does assert, require its bounded release.
    fn wait_busy_optional(&mut self, assertion_timeout_us: u64, release_timeout_us: u64) -> Result<(), TransportError> {
        match self.wait_busy_level(true, assertion_timeout_us) {
            Ok(()) | Err(TransportError::BusyTimeout) => self.wait_busy_level(false, release_timeout_us),
            Err(error) => Err(error),
        }
    }
    fn wait_busy_release(&mut self, assertion_timeout_us: u64, release_timeout_us: u64) -> Result<(), TransportError> {
        match self.wait_busy_level(true, assertion_timeout_us) {
            Ok(()) | Err(TransportError::BusyTimeout) => self.wait_busy_level(false, release_timeout_us),
            Err(error) => Err(error),
        }
    }
    fn delay_us(&mut self, us: u32);
    /// Switch the bidirectional SDA line between output and input modes.
    fn set_data_input(&mut self, _input: bool) -> Result<(), TransportError> { Err(TransportError::Io) }
    /// Sample SDA while SCK is high, before the falling edge.
    fn read_data_input(&mut self) -> Result<bool, TransportError> { Err(TransportError::Io) }
    /// Wait until an asynchronous hardware shifter has completed the bytes just queued.
    /// GPIO implementations are synchronous and need no extra drain operation.
    fn wait_transfer_complete(&mut self) -> Result<(), TransportError> { Ok(()) }

    /// Transfer a complete byte slice. GPIO implementations may use the
    /// default edge loop; a BIO-backed implementation should override this
    /// with one FIFO-fed bulk transfer so there is no IPC per SPI edge.
    /// Bulk receive hook for a hardware shifter. Default preserves GPIO timing.
    fn read_bytes(&mut self, bytes: &mut [u8], half_period_us: u32) -> Result<(), TransportError> {
        for byte in bytes {
            let mut value = 0u8;
            for _ in 0..8 {
                self.set_sck(true)?;
                self.delay_us(half_period_us);
                value = (value << 1) | (self.read_data_input()? as u8);
                self.set_sck(false)?;
                self.delay_us(half_period_us);
            }
            *byte = value;
        }
        Ok(())
    }

    fn transfer_bytes(&mut self, bytes: &[u8], half_period_us: u32) -> Result<(), TransportError> {
        for &byte in bytes {
            for bit in (0..8).rev() {
                self.set_data_output(byte & (1 << bit) != 0)?;
                self.delay_us(half_period_us);
                self.set_sck(true)?;
                self.delay_us(half_period_us);
                self.set_sck(false)?;
            }
        }
        Ok(())
    }
}

pub struct SoftSpiTransport<I> {
    io: I,
    half_period_us: u32,
    busy_timeout_us: u64,
    busy_assert_timeout_us: u64,
}

impl<I: SoftSpiIo> SoftSpiTransport<I> {
    pub const fn new(io: I) -> Self {
        Self {
            io,
            half_period_us: DEFAULT_HALF_PERIOD_US,
            busy_timeout_us: DEFAULT_BUSY_TIMEOUT_US,
            busy_assert_timeout_us: DEFAULT_BUSY_ASSERT_TIMEOUT_US,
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

    pub fn set_busy_assert_timeout_us(&mut self, timeout_us: u64) -> Result<(), TransportError> {
        if timeout_us == 0 { return Err(TransportError::Io); }
        self.busy_assert_timeout_us = timeout_us;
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


    fn transaction(&mut self, data_mode: bool, bytes: &[u8]) -> Result<(), TransportError> {
        // Match the MicroPython adapter exactly: DC must be stable before
        // CS falls so the controller samples command/data mode correctly.
        self.io.set_sck(false)?;
        self.io.set_dc(data_mode)?;
        self.io.set_cs(false)?;
        let transfer = (|| {
            self.io.transfer_bytes(bytes, self.half_period_us)?;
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


}

impl<I: SoftSpiIo> Transport for SoftSpiTransport<I> {
    fn command(&mut self, command: u8) -> Result<(), TransportError> {
        self.transaction(false, &[command])
    }

    fn data(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
        self.transaction(true, bytes)
    }

    /// Read a controller register using the qualified PC2 bidirectional
    /// sequence. CS remains asserted from command through the final sample.
    fn read_register(&mut self, register: u8, bytes: &mut [u8]) -> Result<(), TransportError> {
        self.io.set_sck(false)?;
        self.io.set_data_output(false)?;
        self.io.set_data_input(false)?;
        self.io.set_dc(false)?;
        self.io.set_cs(false)?;
        let result = (|| {
            self.io.transfer_bytes(&[register], self.half_period_us)?;
            self.io.wait_transfer_complete()?;
            self.io.set_data_input(true)?;
            self.io.set_dc(true)?;
            self.io.delay_us(10);
            self.io.read_bytes(bytes, self.half_period_us)?;
            Ok(())
        })();
        let release_cs = self.io.set_cs(true);
        let release_clock = self.io.set_sck(false);
        let release_data = self.io.set_data_output(false).and_then(|_| self.io.set_data_input(false));
        let release_dc = self.io.set_dc(false);
        result?;
        release_cs?;
        release_clock?;
        release_data?;
        release_dc?;
        Ok(())
    }

    fn partial_reset(&mut self) -> Result<(), TransportError> {
        self.io.set_cs(true)?;
        self.io.set_sck(false)?;
        self.io.set_reset(false)?;
        self.io.delay_us(1_000);
        self.io.set_reset(true)?;
        self.io.delay_us(1_000);
        Ok(())
    }

    fn hardware_reset(&mut self) -> Result<(), TransportError> {
        self.io.set_cs(true)?;
        self.io.set_sck(false)?;
        // Match the known-good MicroPython V1.5 pin initialisation:
        // DC=0 and DIN=0 while CS is high and SCK is idle low.
        self.io.set_dc(false)?;
        self.io.set_data_output(false)?;
        self.io.set_reset(true)?;
        self.io.delay_us(20_000);
        self.io.set_reset(false)?;
        self.io.delay_us(2_000);
        self.io.set_reset(true)?;
        self.io.delay_us(20_000);
        Ok(())
    }

    /// BUSY is active high. Internal initialization waits only for idle.
    fn wait_idle(&mut self) -> Result<(), TransportError> {
        self.io.wait_busy_level(false, self.busy_timeout_us)?;
        self.io.delay_us(10_000);
        Ok(())
    }

    /// A physical activation must assert BUSY and then release it. Merely
    /// observing idle before and after is not accepted as a completed refresh.
    fn wait_busy_cycle(&mut self) -> Result<(), TransportError> {
        self.io.wait_busy_level(true, self.busy_assert_timeout_us)
            .map_err(|error| if error == TransportError::BusyTimeout { TransportError::ActivationNotObserved } else { error })?;
        self.io.wait_busy_level(false, self.busy_timeout_us)?;
        self.io.delay_us(10_000);
        Ok(())
    }

    fn wait_busy_optional(&mut self) -> Result<(), TransportError> {
        self.io.wait_busy_optional(20_000,self.busy_timeout_us)?;
        self.io.delay_us(10_000);
        Ok(())
    }

    fn wait_busy_release(&mut self) -> Result<(), TransportError> {
        self.io.wait_busy_release(20_000, self.busy_timeout_us)?;
        self.io.delay_us(10_000);
        Ok(())
    }

    fn wait_normal_refresh_interval(&mut self) -> Result<(), TransportError> {
        self.io.wait_normal_refresh_interval()
    }

    fn record_normal_refresh_completed(&mut self) {
        self.io.record_normal_refresh_completed();
    }


    fn deep_sleep(&mut self) -> Result<(), TransportError> {
        // The controller's 0x10/0x01 command enters deep sleep. No extra GPIO
        // action is required; keep CS high and the clock idle.
        self.io.set_cs(true)?;
        self.io.set_sck(false)?;
        self.io.delay_us(2_000_000);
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
        BusyWait { high: bool, timeout_us: u64 },
        InputMode(bool),
        ReadBit(bool),
        TransferDrained,
    }

    struct MockIo {
        events: Vec<Event>,
            busy_results: Vec<Result<(), TransportError>>,
        busy_index: usize,
        fail_data_at: Option<usize>,
        data_count: usize,
        read_bits: Vec<bool>,
        read_index: usize,
    }

    impl Default for MockIo {
        fn default() -> Self {
            Self {
                events: Vec::new(),
                busy_results: vec![Ok(()), Ok(())],
                busy_index: 0,
                fail_data_at: None,
                data_count: 0,
                read_bits: vec![true, false, true, false, false, true, false, true],
                read_index: 0,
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
        fn wait_busy_level(&mut self, high: bool, timeout_us: u64) -> Result<(), TransportError> {
            self.events.push(Event::BusyWait { high, timeout_us });
            let result = self.busy_results.get(self.busy_index).cloned().unwrap_or(Ok(()));
            self.busy_index += 1;
            result
        }
        fn delay_us(&mut self, us: u32) {
            self.events.push(Event::Delay(us));
        }
        fn set_data_input(&mut self, input: bool) -> Result<(), TransportError> {
            self.events.push(Event::InputMode(input)); Ok(())
        }
        fn read_data_input(&mut self) -> Result<bool, TransportError> {
            let bit=self.read_bits.get(self.read_index).copied().unwrap_or(false);
            self.read_index+=1; self.events.push(Event::ReadBit(bit)); Ok(bit)
        }
        fn wait_transfer_complete(&mut self) -> Result<(), TransportError> {
            self.events.push(Event::TransferDrained);
            Ok(())
        }
    }

    #[test]
    fn writes_command_mode0_msb_first_and_releases_cs() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.command(0xa5).unwrap();
        let events = &transport.io().events;
        assert_eq!(events.first(), Some(&Event::Sck(false)));
        assert_eq!(events[1], Event::Dc(false));
        assert_eq!(events[2], Event::Cs(false));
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
        let dc = transport.io().events.iter().position(|event| *event == Event::Dc(true)).unwrap();
        let cs = transport.io().events.iter().position(|event| *event == Event::Cs(false)).unwrap();
        assert!(dc < cs, "DC must be stable before CS falls");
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
    fn register_read_samples_sda_while_clock_high_and_restores_output() {
        let mut transport=SoftSpiTransport::new(MockIo::default());
        let mut bytes=[0u8;1];
        transport.read_register(0x2f,&mut bytes).unwrap();
        assert_eq!(bytes,[0xa5]);
        let events=&transport.io().events;
        let drained=events.iter().position(|e| *e==Event::TransferDrained).unwrap();
        let input=events.iter().position(|e| *e==Event::InputMode(true)).unwrap();
        assert!(drained<input,"BIO FIFO must be drained before SDA changes direction");
        let read=events.iter().position(|e| matches!(e,Event::ReadBit(_))).unwrap();
        assert_eq!(events[read-2],Event::Sck(true));
        assert_eq!(events[read+1],Event::Sck(false));
        assert!(events.contains(&Event::InputMode(true)));
        assert_eq!(events.last(),Some(&Event::Dc(false)));
    }

    #[test]
    fn partial_reset_matches_one_ms_low_high_pulse() {
        let mut transport=SoftSpiTransport::new(MockIo::default());
        transport.partial_reset().unwrap();
        let events=&transport.io().events;
        assert_eq!(events[0],Event::Cs(true));
        assert_eq!(events[1],Event::Sck(false));
        assert_eq!(events[2],Event::Reset(false));
        assert_eq!(events[3],Event::Delay(1_000));
        assert_eq!(events[4],Event::Reset(true));
        assert_eq!(events[5],Event::Delay(1_000));
    }

    #[test]
    fn reset_sequence_leaves_bus_idle_and_cs_high() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.hardware_reset().unwrap();
        let events = &transport.io().events;
        assert_eq!(events[0], Event::Cs(true));
        assert_eq!(events[1], Event::Sck(false));
        assert_eq!(events[2], Event::Dc(false));
        assert_eq!(events[3], Event::Data(false));
        assert!(events.contains(&Event::Reset(false)));
        assert!(events.contains(&Event::Reset(true)));
        assert_eq!(events.iter().filter(|e| matches!(e, Event::Delay(_))).cloned().collect::<Vec<_>>(),
            vec![Event::Delay(20_000), Event::Delay(2_000), Event::Delay(20_000)]);
    }

    #[test]
    fn busy_wait_requires_assertion_then_release() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.wait_busy_cycle().unwrap();
        assert_eq!(
            transport.io().events.iter().filter(|e| matches!(e, Event::BusyWait { .. })).count(),
            2
        );
        assert!(transport.io().events.contains(&Event::BusyWait { high: true, timeout_us: DEFAULT_BUSY_ASSERT_TIMEOUT_US }));
        assert!(transport.io().events.contains(&Event::BusyWait { high: false, timeout_us: DEFAULT_BUSY_TIMEOUT_US }));
    }

    #[test]
    fn busy_timeout_is_bounded() {
        let mut io = MockIo::default();
        io.busy_results = vec![Err(TransportError::BusyTimeout)];
        let mut transport = SoftSpiTransport::new(io);
        transport.set_busy_timeout_us(10).unwrap();
        assert_eq!(transport.wait_busy_cycle(), Err(TransportError::ActivationNotObserved));
    }

    #[test]
    fn optional_fast_init_busy_pulse_may_be_absent_but_release_is_checked() {
        let mut io=MockIo::default();
        io.busy_results=vec![Err(TransportError::BusyTimeout),Ok(())];
        let mut transport=SoftSpiTransport::new(io);
        assert_eq!(transport.wait_busy_optional(),Ok(()));
        assert!(transport.io().events.contains(&Event::BusyWait{high:true,timeout_us:20_000}));
        assert!(transport.io().events.contains(&Event::BusyWait{high:false,timeout_us:DEFAULT_BUSY_TIMEOUT_US}));
    }

    #[test]
    fn power_off_busy_wait_tolerates_missing_short_assertion() {
        let mut io = MockIo::default();
        io.busy_results = vec![Err(TransportError::BusyTimeout), Ok(())];
        let mut transport = SoftSpiTransport::new(io);
        assert_eq!(transport.wait_busy_release(), Ok(()));
        assert!(transport.io().events.contains(&Event::BusyWait { high: true, timeout_us: 20_000 }));
        assert!(transport.io().events.contains(&Event::BusyWait { high: false, timeout_us: DEFAULT_BUSY_TIMEOUT_US }));
        assert_eq!(transport.io().events.last(), Some(&Event::Delay(10_000)));
    }

    #[test]
    fn deep_sleep_includes_two_second_panel_settle() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.deep_sleep().unwrap();
        assert_eq!(transport.io().events.last(), Some(&Event::Delay(2_000_000)));
    }

    #[test]
    fn invalid_half_period_is_rejected() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        assert_eq!(transport.set_half_period_us(0), Err(TransportError::Io));
        assert_eq!(transport.set_half_period_us(5), Ok(()));
    }
    #[test]
    fn busy_release_includes_controller_settling_delay() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.wait_busy_cycle().unwrap();
        assert_eq!(transport.io().events.iter().filter(|e| **e == Event::Delay(10_000)).count(), 1);
    }

    #[test]
    fn wait_idle_includes_controller_settling_delay() {
        let mut transport = SoftSpiTransport::new(MockIo::default());
        transport.wait_idle().unwrap();
        assert_eq!(transport.io().events.last(), Some(&Event::Delay(10_000)));
    }

    #[test]
    fn missing_busy_release_returns_timeout() {
        let mut io = MockIo::default();
        io.busy_results = vec![Ok(()), Err(TransportError::BusyTimeout)];
        let mut transport = SoftSpiTransport::new(io);
        assert_eq!(transport.wait_busy_cycle(), Err(TransportError::BusyTimeout));
    }

}
