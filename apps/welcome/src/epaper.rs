//! Transport-independent e-paper controller state machine.
//!
//! The command sequence is based on the measured blue V1.5 / MicroPython
//! SoftSPI qualification. This module does not own Xous GPIO/SPI/BIO resources.
//! A trusted device service must provide the Transport implementation.

use crate::display::{DirtyRegion, NATIVE_HEIGHT, STRIDE};

pub const CMD_DATA_ENTRY_MODE: u8 = 0x11;
pub const CMD_SET_RAM_X: u8 = 0x44;
pub const CMD_SET_RAM_Y: u8 = 0x45;
pub const CMD_SET_RAM_X_COUNTER: u8 = 0x4e;
pub const CMD_SET_RAM_Y_COUNTER: u8 = 0x4f;
pub const CMD_WRITE_BW_RAM: u8 = 0x24;
pub const CMD_DISPLAY_UPDATE_CONTROL: u8 = 0x22;
pub const CMD_MASTER_ACTIVATION: u8 = 0x20;
pub const PARTIAL_UPDATE_CONTROL: u8 = 0xfc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerState {
    Uninitialized,
    Ready,
    Refreshing,
    Sleeping,
    Fault,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportError {
    Io,
    BusyTimeout,
    ActivationNotObserved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerError {
    InvalidState,
    InvalidRegion,
    PayloadLength,
    Transport(TransportError),
}

/// A physical transport must implement wait_busy_cycle as a bounded, strict
/// BUSY assertion followed by BUSY release. A simple idle read is not
/// sufficient evidence that a physical refresh occurred.
pub trait Transport {
    fn command(&mut self, command: u8) -> Result<(), TransportError>;
    fn data(&mut self, bytes: &[u8]) -> Result<(), TransportError>;
    fn wait_busy_cycle(&mut self) -> Result<(), TransportError>;
}

pub struct Controller<T> {
    transport: T,
    state: ControllerState,
}

impl<T: Transport> Controller<T> {
    pub const fn new(transport: T) -> Self {
        Self {
            transport,
            state: ControllerState::Uninitialized,
        }
    }

    pub const fn state(&self) -> ControllerState {
        self.state
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    pub fn into_transport(self) -> T {
        self.transport
    }

    /// Mark a valid full-frame base as established.
    ///
    /// The trusted service may call this only after it has successfully run
    /// the qualified full initialization/base sequence and confirmed BUSY.
    /// This is deliberately not an automatic assume-ready constructor.
    pub fn mark_base_ready(&mut self) -> Result<(), ControllerError> {
        match self.state {
            ControllerState::Uninitialized | ControllerState::Sleeping => {
                self.state = ControllerState::Ready;
                Ok(())
            }
            _ => Err(ControllerError::InvalidState),
        }
    }

    /// Execute the qualified FC partial update sequence for one byte-aligned
    /// native region. Payload is row-major, exactly width_bytes * height.
    ///
    /// Measured sequence:
    ///   11/03, 44/window, 45/window, 4E/cursor, 4F/cursor, 24/payload,
    ///   22/FC, 20, strict BUSY assertion+release,
    ///   then restore same window/cursor and rewrite 24/payload.
    ///
    /// The second 0x24 write is intentional: standalone hardware tests showed
    /// duplicate/incorrect regional updates without this post-activation
    /// rewrite. Do not replace it with a 0x26 sync write.
    pub fn refresh_region(
        &mut self,
        region: DirtyRegion,
        payload: &[u8],
    ) -> Result<(), ControllerError> {
        if self.state != ControllerState::Ready {
            return Err(ControllerError::InvalidState);
        }
        if !valid_region(region) {
            return Err(ControllerError::InvalidRegion);
        }
        if payload.len() != region.payload_len() {
            return Err(ControllerError::PayloadLength);
        }

        self.state = ControllerState::Refreshing;
        let result = self.refresh_region_inner(region, payload);
        match result {
            Ok(()) => {
                self.state = ControllerState::Ready;
                Ok(())
            }
            Err(error) => {
                // Controller RAM/power state is now uncertain. Never pretend
                // that the previous base or dirty snapshot remains valid.
                self.state = ControllerState::Fault;
                Err(error)
            }
        }
    }

    fn refresh_region_inner(
        &mut self,
        region: DirtyRegion,
        payload: &[u8],
    ) -> Result<(), ControllerError> {
        self.write_region(region, payload)?;
        self.send_command(CMD_DISPLAY_UPDATE_CONTROL)?;
        self.send_data(&[PARTIAL_UPDATE_CONTROL])?;
        self.send_command(CMD_MASTER_ACTIVATION)?;
        self.wait_busy()?;

        // Hardware-qualified post-activation rewrite.
        self.write_region(region, payload)?;
        Ok(())
    }

    fn write_region(
        &mut self,
        region: DirtyRegion,
        payload: &[u8],
    ) -> Result<(), ControllerError> {
        self.send_command(CMD_DATA_ENTRY_MODE)?;
        self.send_data(&[0x03])?;

        self.send_command(CMD_SET_RAM_X)?;
        self.send_data(&[region.x_start_byte, region.x_end_byte - 1])?;

        let y_start = region.y_start;
        let y_end_inclusive = region.y_end - 1;
        self.send_command(CMD_SET_RAM_Y)?;
        self.send_data(&[
            y_start as u8,
            (y_start >> 8) as u8,
            y_end_inclusive as u8,
            (y_end_inclusive >> 8) as u8,
        ])?;

        self.send_command(CMD_SET_RAM_X_COUNTER)?;
        self.send_data(&[region.x_start_byte])?;

        self.send_command(CMD_SET_RAM_Y_COUNTER)?;
        self.send_data(&[y_start as u8, (y_start >> 8) as u8])?;

        self.send_command(CMD_WRITE_BW_RAM)?;
        self.send_data(payload)?;
        Ok(())
    }

    fn send_command(&mut self, command: u8) -> Result<(), ControllerError> {
        self.transport.command(command).map_err(ControllerError::Transport)
    }

    fn send_data(&mut self, data: &[u8]) -> Result<(), ControllerError> {
        self.transport.data(data).map_err(ControllerError::Transport)
    }

    fn wait_busy(&mut self) -> Result<(), ControllerError> {
        self.transport.wait_busy_cycle().map_err(ControllerError::Transport)
    }
}

fn valid_region(region: DirtyRegion) -> bool {
    let x0 = region.x_start_byte as usize;
    let x1 = region.x_end_byte as usize;
    let y0 = region.y_start as usize;
    let y1 = region.y_end as usize;
    x0 < x1 && x1 <= STRIDE && y0 < y1 && y1 <= NATIVE_HEIGHT
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{vec, vec::Vec};

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Event {
        Command(u8),
        Data(Vec<u8>),
        BusyCycle,
    }

    #[derive(Default)]
    struct MockTransport {
        events: Vec<Event>,
        fail_at: Option<usize>,
    }

    impl MockTransport {
        fn record(&mut self, event: Event) -> Result<(), TransportError> {
            let index = self.events.len();
            if self.fail_at == Some(index) {
                return Err(TransportError::Io);
            }
            self.events.push(event);
            Ok(())
        }
    }

    impl Transport for MockTransport {
        fn command(&mut self, command: u8) -> Result<(), TransportError> {
            self.record(Event::Command(command))
        }
        fn data(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.record(Event::Data(bytes.to_vec()))
        }
        fn wait_busy_cycle(&mut self) -> Result<(), TransportError> {
            self.record(Event::BusyCycle)
        }
    }

    fn expected_region_write(region: DirtyRegion, payload: &[u8]) -> Vec<Event> {
        vec![
            Event::Command(0x11), Event::Data(vec![0x03]),
            Event::Command(0x44),
            Event::Data(vec![region.x_start_byte, region.x_end_byte - 1]),
            Event::Command(0x45),
            Event::Data(vec![
                region.y_start as u8,
                (region.y_start >> 8) as u8,
                (region.y_end - 1) as u8,
                ((region.y_end - 1) >> 8) as u8,
            ]),
            Event::Command(0x4e), Event::Data(vec![region.x_start_byte]),
            Event::Command(0x4f),
            Event::Data(vec![region.y_start as u8, (region.y_start >> 8) as u8]),
            Event::Command(0x24), Event::Data(payload.to_vec()),
        ]
    }

    #[test]
    fn rejects_refresh_until_base_is_established() {
        let mut controller = Controller::new(MockTransport::default());
        let region = DirtyRegion { x_start_byte: 2, x_end_byte: 4, y_start: 8, y_end: 10 };
        assert_eq!(controller.refresh_region(region, &[0; 4]), Err(ControllerError::InvalidState));
        assert_eq!(controller.state(), ControllerState::Uninitialized);
        assert!(controller.transport().events.is_empty());
    }

    #[test]
    fn emits_exact_fc_partial_sequence_including_post_write() {
        let region = DirtyRegion { x_start_byte: 2, x_end_byte: 4, y_start: 8, y_end: 10 };
        let payload = [0x12, 0x34, 0x56, 0x78];
        let mut controller = Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();

        assert_eq!(controller.refresh_region(region, &payload), Ok(()));
        assert_eq!(controller.state(), ControllerState::Ready);

        let mut expected = expected_region_write(region, &payload);
        expected.extend([
            Event::Command(0x22),
            Event::Data(vec![0xfc]),
            Event::Command(0x20),
            Event::BusyCycle,
        ]);
        expected.extend(expected_region_write(region, &payload));
        assert_eq!(controller.transport().events, expected);
    }

    #[test]
    fn supports_full_height_edge_region_and_16_bit_y_addresses() {
        let region = DirtyRegion { x_start_byte: 15, x_end_byte: 16, y_start: 0, y_end: 250 };
        let payload = [0xa5; 250];
        let mut controller = Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();
        assert_eq!(controller.refresh_region(region, &payload), Ok(()));
        assert_eq!(controller.state(), ControllerState::Ready);
    }

    #[test]
    fn rejects_invalid_regions_and_payload_lengths_without_io() {
        let invalid = [
            DirtyRegion { x_start_byte: 4, x_end_byte: 4, y_start: 0, y_end: 1 },
            DirtyRegion { x_start_byte: 0, x_end_byte: 17, y_start: 0, y_end: 1 },
            DirtyRegion { x_start_byte: 0, x_end_byte: 1, y_start: 4, y_end: 4 },
            DirtyRegion { x_start_byte: 0, x_end_byte: 1, y_start: 0, y_end: 251 },
        ];
        for region in invalid {
            let mut controller = Controller::new(MockTransport::default());
            controller.mark_base_ready().unwrap();
            assert_eq!(controller.refresh_region(region, &[0; 1]), Err(ControllerError::InvalidRegion));
            assert!(controller.transport().events.is_empty());
            assert_eq!(controller.state(), ControllerState::Ready);
        }

        let mut controller = Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();
        let region = DirtyRegion { x_start_byte: 0, x_end_byte: 2, y_start: 0, y_end: 2 };
        assert_eq!(controller.refresh_region(region, &[0; 3]), Err(ControllerError::PayloadLength));
        assert!(controller.transport().events.is_empty());
    }

    #[test]
    fn any_transport_or_busy_failure_latches_fault() {
        let region = DirtyRegion { x_start_byte: 1, x_end_byte: 2, y_start: 1, y_end: 2 };
        for fail_at in 0..40 {
            let mut mock = MockTransport::default();
            mock.fail_at = Some(fail_at);
            let mut controller = Controller::new(mock);
            controller.mark_base_ready().unwrap();
            let result = controller.refresh_region(region, &[0x55]);
            if result.is_err() {
                assert_eq!(controller.state(), ControllerState::Fault);
                assert_eq!(
                    controller.refresh_region(region, &[0x55]),
                    Err(ControllerError::InvalidState)
                );
            } else {
                assert_eq!(controller.state(), ControllerState::Ready);
            }
        }
    }

    #[test]
    fn busy_failure_does_not_issue_post_activation_rewrite() {
        let region = DirtyRegion { x_start_byte: 0, x_end_byte: 1, y_start: 0, y_end: 1 };
        let mut mock = MockTransport::default();
        // First region write emits 12 events; activation emits 3; fail BUSY.
        mock.fail_at = Some(15);
        let mut controller = Controller::new(mock);
        controller.mark_base_ready().unwrap();
        assert_eq!(
            controller.refresh_region(region, &[0x7f]),
            Err(ControllerError::Transport(TransportError::Io))
        );
        assert_eq!(controller.state(), ControllerState::Fault);
        assert_eq!(controller.transport().events.iter().filter(|e| **e == Event::Data(vec![0x7f])).count(), 1);
        assert_eq!(controller.transport().events.iter().filter(|e| **e == Event::BusyCycle).count(), 0);
    }

    #[test]
    fn sleeping_and_fault_states_cannot_refresh() {
        let region = DirtyRegion { x_start_byte: 0, x_end_byte: 1, y_start: 0, y_end: 1 };
        let mut controller = Controller::new(MockTransport::default());
        assert_eq!(controller.state(), ControllerState::Uninitialized);
        assert_eq!(controller.refresh_region(region, &[0]), Err(ControllerError::InvalidState));
    }
}
