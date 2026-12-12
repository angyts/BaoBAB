//! Transactional orchestration between the framebuffer, snapshot tracker and
//! mockable e-paper controller. This module contains no Xous hardware access.

use crate::display::{Color, FrameTracker, Framebuffer, FRAME_BYTES};
use crate::epaper::{Controller, ControllerError, ControllerState, Transport, MAX_CONSECUTIVE_PARTIAL_UPDATES};
use zeroize::Zeroize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentOutcome {
    FullRefresh,
    PartialRefresh,
    Unchanged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayServiceError {
    Controller(ControllerError),
    ScratchTooSmall,
    SecurityFault,
}

pub struct DisplayService<T> {
    controller: Controller<T>,
    tracker: FrameTracker,
    security_fault: bool,
}

impl<T: Transport> DisplayService<T> {
    pub const fn new(transport: T) -> Self {
        Self {
            controller: Controller::new(transport),
            tracker: FrameTracker::new(),
            security_fault: false,
        }
    }

    pub fn controller(&self) -> &Controller<T> {
        &self.controller
    }

    pub fn controller_mut(&mut self) -> &mut Controller<T> {
        &mut self.controller
    }

    pub const fn tracker_is_valid(&self) -> bool {
        self.tracker.is_valid()
    }

    /// Invalidate the remembered frame after an external reset, power loss or
    /// any event that makes the controller's RAM contents uncertain.
    pub fn invalidate(&mut self) {
        self.tracker.invalidate();
    }

    /// Ordinary UI idle shutdown. Preserve the optical image, but invalidate
    /// the controller RAM base even if shutdown fails. The transport retains
    /// its normal refresh timestamp across sleep.
    pub fn sleep_idle(&mut self) -> Result<(), DisplayServiceError> {
        if self.security_fault { return Err(DisplayServiceError::SecurityFault); }
        if self.controller.state() == ControllerState::Sleeping { return Ok(()); }
        self.tracker.invalidate();
        self.controller.power_off_and_sleep().map_err(DisplayServiceError::Controller)
    }

    /// Predict whether ordinary presentation needs a full refresh without
    /// touching hardware. Scheduling callers can defer cooldown-blocked work.
    /// This is advisory: present() remains the authoritative policy check.
    pub fn requires_full_refresh(&self) -> bool {
        self.tracker.needs_full_refresh()
            || self.controller.partial_updates_since_full() >= MAX_CONSECUTIVE_PARTIAL_UPDATES
            || self.controller.state() == ControllerState::Sleeping
            || self.controller.state() == ControllerState::Uninitialized
    }

    /// Present a candidate frame.
    ///
    /// The caller supplies scratch space of at least FRAME_BYTES. Initial,
    /// sleeping or invalidated states use a full F7 refresh. An unchanged
    /// frame performs no I/O. Otherwise the minimal byte-aligned region is
    /// sent using the qualified FC + post-activation 0x24 rewrite sequence.
    ///
    /// The snapshot is committed only after the controller operation returns
    /// success. Any controller error invalidates the snapshot.
    pub fn present(
        &mut self,
        frame: &Framebuffer,
        scratch: &mut [u8],
    ) -> Result<PresentOutcome, DisplayServiceError> {
        self.present_with_budget(frame, scratch, MAX_CONSECUTIVE_PARTIAL_UPDATES)
    }

    /// Development Welcome UI only: use the bounded, bench-tested FC budget.
    /// Keep the normal and secure presentation policies unchanged.
    pub fn requires_interactive_full_refresh(&self) -> bool {
        self.tracker.needs_full_refresh()
            || self.controller.partial_updates_since_full() >= 100
            || self.controller.state() != ControllerState::Ready
    }

    pub fn present_interactive(
        &mut self, frame: &Framebuffer, scratch: &mut [u8],
    ) -> Result<PresentOutcome, DisplayServiceError> {
        self.present_with_budget(frame, scratch, 100)
    }

    /// Lab-only FC endurance benchmark. Requires a valid base and stops at
    /// 100 partial updates; never silently performs an F7 refresh.
    pub fn present_experimental_fc(
        &mut self, frame: &Framebuffer, scratch: &mut [u8],
    ) -> Result<PresentOutcome, DisplayServiceError> {
        if self.security_fault { return Err(DisplayServiceError::SecurityFault); }
        if self.tracker.needs_full_refresh()
            || self.controller.state() != ControllerState::Ready
            || self.controller.partial_updates_since_full() >= 100 {
            return Err(DisplayServiceError::Controller(ControllerError::InvalidState));
        }
        self.present_with_budget(frame, scratch, 100)
    }

    fn present_with_budget(
        &mut self, frame: &Framebuffer, scratch: &mut [u8], budget: u8,
    ) -> Result<PresentOutcome, DisplayServiceError> {
        if self.security_fault { return Err(DisplayServiceError::SecurityFault); }
        if scratch.len() < FRAME_BYTES {
            return Err(DisplayServiceError::ScratchTooSmall);
        }

        // A valid, ready controller with an identical frame needs no refresh,
        // even at the partial-update budget. Changed frames still obey it.
        if self.controller.state() == ControllerState::Ready
            && !self.tracker.needs_full_refresh()
            && self.tracker.prepare_region(frame, scratch).is_none()
        {
            return Ok(PresentOutcome::Unchanged);
        }

        if self.tracker.needs_full_refresh()
            || self.controller.partial_updates_since_full() >= budget
        {
            let result = match self.controller.state() {
                ControllerState::Uninitialized | ControllerState::Sleeping => {
                    self.controller.initialize_and_refresh(frame.as_bytes())
                }
                ControllerState::Ready => self.controller.refresh_full(frame.as_bytes()),
                ControllerState::Refreshing | ControllerState::Fault => {
                    Err(ControllerError::InvalidState)
                }
            };
            return match result {
                Ok(()) => {
                    self.tracker.commit(frame);
                    Ok(PresentOutcome::FullRefresh)
                }
                Err(error) => {
                    self.tracker.invalidate();
                    Err(DisplayServiceError::Controller(error))
                }
            };
        }

        let Some((region, written)) = self.tracker.prepare_region(frame, scratch) else {
            return Ok(PresentOutcome::Unchanged);
        };

        match self.controller.refresh_region(region, &scratch[..written]) {
            Ok(()) => {
                self.tracker.commit(frame);
                Ok(PresentOutcome::PartialRefresh)
            }
            Err(error) => {
                self.tracker.invalidate();
                Err(DisplayServiceError::Controller(error))
            }
        }
    }

    /// Explicitly reset and re-establish the full F7 base after a latched
    /// controller fault. Callers must expose this only as a user-invoked
    /// diagnostic/recovery action, never as an automatic retry loop.
    pub fn recover(&mut self, frame: &Framebuffer) -> Result<PresentOutcome, DisplayServiceError> {
        if self.security_fault { return Err(DisplayServiceError::SecurityFault); }
        self.controller
            .recover_and_refresh(frame.as_bytes())
            .map_err(|error| {
                self.tracker.invalidate();
                DisplayServiceError::Controller(error)
            })?;
        self.tracker.commit(frame);
        Ok(PresentOutcome::FullRefresh)
    }

    /// Commit a controller frame after an explicitly invoked external partial
    /// waveform (C7/FF). The caller may use this only after the controller
    /// confirms successful activation and the supplied frame is exactly what
    /// was transferred.
    pub fn commit_external_partial(&mut self, frame: &Framebuffer) -> Result<(), DisplayServiceError> {
        if self.security_fault { return Err(DisplayServiceError::SecurityFault); }
        if self.controller.state() != ControllerState::Ready {
            self.tracker.invalidate();
            return Err(DisplayServiceError::Controller(ControllerError::InvalidState));
        }
        self.tracker.commit(frame);
        Ok(())
    }

    /// Explicit diagnostic full-screen D7 refresh. This is never selected by
    /// ordinary UI presentation: the caller must deliberately opt in to the
    /// measured 0x1A=0x64 temperature override. A successful full-screen D7
    /// refresh becomes the new frame-tracker and partial-update-budget base.
    pub fn present_diagnostic_d7(
        &mut self,
        frame: &Framebuffer,
    ) -> Result<PresentOutcome, DisplayServiceError> {
        if self.security_fault { return Err(DisplayServiceError::SecurityFault); }
        self.controller
            .refresh_fast_full_with_temperature_override(frame.as_bytes())
            .map_err(|error| {
                self.tracker.invalidate();
                DisplayServiceError::Controller(error)
            })?;
        self.tracker.commit(frame);
        Ok(PresentOutcome::FullRefresh)
    }

    /// Mandatory trusted cleanup for sensitive e-paper contents.
    ///
    /// The service owns this operation: it performs black F7, white F7,
    /// verifies both controller RAM planes contain 0xFF, then powers off.
    /// Host framebuffer, previous-frame snapshot, scratch and readback are
    /// zeroized on every exit. Any failure latches SecurityFault and blocks
    /// subsequent presents until this cleanup succeeds.
    pub fn secure_clean(
        &mut self,
        framebuffer: &mut Framebuffer,
        scratch: &mut [u8],
        readback: &mut [u8],
    ) -> Result<(), DisplayServiceError> {
        self.security_fault = true;
        let result = (|| {
            if scratch.len() < FRAME_BYTES || readback.len() < FRAME_BYTES + 1 {
                return Err(DisplayServiceError::ScratchTooSmall);
            }
            framebuffer.clear(Color::Black);
            let black_result = match self.controller.state() {
                ControllerState::Uninitialized | ControllerState::Sleeping =>
                    self.controller.initialize_and_refresh(framebuffer.as_bytes()),
                ControllerState::Ready => self.controller.refresh_full(framebuffer.as_bytes()),
                ControllerState::Fault => self.controller.recover_and_refresh(framebuffer.as_bytes()),
                ControllerState::Refreshing => Err(ControllerError::InvalidState),
            };
            black_result.map_err(DisplayServiceError::Controller)?;
            self.tracker.commit(framebuffer);

            framebuffer.clear(Color::White);
            self.controller.refresh_full(framebuffer.as_bytes())
                .map_err(DisplayServiceError::Controller)?;
            self.tracker.commit(framebuffer);

            for plane in 0..2u8 {
                self.controller.verify_ram_plane(
                    plane,
                    framebuffer.as_bytes(),
                    &mut readback[..FRAME_BYTES + 1],
                ).map_err(DisplayServiceError::Controller)?;
            }

            self.controller.power_off_and_sleep()
                .map_err(DisplayServiceError::Controller)?;
            Ok(())
        })();

        // Wipe every host-side buffer regardless of whether the panel operation
        // succeeded. Keep the service faulted if optical/RAM cleanup was not
        // fully confirmed; never turn a failed attempt into a success report.
        framebuffer.zeroize();
        scratch.zeroize();
        readback.zeroize();
        self.tracker.zeroize();
        if result.is_ok() {
            self.security_fault = false;
        }
        result
    }

    pub const fn security_fault_latched(&self) -> bool {
        self.security_fault
    }

    pub fn into_transport(self) -> T {
        self.controller.into_transport()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::Color;
    use crate::epaper::TransportError;
    use std::{vec, vec::Vec};

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Event {
        Reset,
        Idle,
        Command(u8),
        Data(Vec<u8>),
        Busy,
        Sleep,
        ReadRegister(u8),
    }

    #[derive(Default)]
    struct MockTransport {
        events: Vec<Event>,
        fail_next: bool,
    }

    impl MockTransport {
        fn record(&mut self, event: Event) -> Result<(), TransportError> {
            if self.fail_next {
                self.fail_next = false;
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
        fn hardware_reset(&mut self) -> Result<(), TransportError> {
            self.record(Event::Reset)
        }
        fn wait_idle(&mut self) -> Result<(), TransportError> {
            self.record(Event::Idle)
        }
        fn wait_busy_cycle(&mut self) -> Result<(), TransportError> {
            self.record(Event::Busy)
        }
        fn deep_sleep(&mut self) -> Result<(), TransportError> {
            self.record(Event::Sleep)
        }
        fn read_register(&mut self, register:u8, bytes:&mut [u8]) -> Result<(),TransportError> {
            self.record(Event::ReadRegister(register))?;
            if bytes.len()!=FRAME_BYTES+1 {return Err(TransportError::Io);}
            bytes[0]=0;
            bytes[1..].fill(0xff);
            Ok(())
        }
    }

    #[test]
    fn experimental_fc_is_bounded_and_normal_policy_remains() {
        let mut service = DisplayService::new(MockTransport::default());
        let mut frame = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        assert!(service.present_experimental_fc(&frame, &mut scratch).is_err());
        service.present(&frame, &mut scratch).unwrap();
        for i in 0..100 {
            frame.set_pixel(i, 20, Color::Black);
            assert_eq!(service.present_experimental_fc(&frame, &mut scratch), Ok(PresentOutcome::PartialRefresh));
        }
        assert!(service.present_experimental_fc(&frame, &mut scratch).is_err());
        let count = service.controller().transport().events.len();
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::Unchanged));
        assert_eq!(service.controller().transport().events.len(), count);
        assert_eq!(service.controller().partial_updates_since_full(), 100);
        frame.set_pixel(100, 20, Color::Black);
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::FullRefresh));
        assert_eq!(service.controller().partial_updates_since_full(), 0);
    }

    #[test]
    fn diagnostic_d7_commits_frame_and_resets_partial_budget() {
        let mut service=DisplayService::new(MockTransport::default());
        let mut frame=Framebuffer::default();
        let mut scratch=[0u8;FRAME_BYTES];
        service.present(&frame,&mut scratch).unwrap();
        for x in 0..3 {
            frame.set_pixel(20+x,20,Color::Black);
            service.present(&frame,&mut scratch).unwrap();
        }
        assert_eq!(service.controller().partial_updates_since_full(),3);
        assert_eq!(service.present_diagnostic_d7(&frame),Ok(PresentOutcome::FullRefresh));
        assert_eq!(service.controller().partial_updates_since_full(),0);
        assert!(service.tracker_is_valid());
        assert_eq!(service.present(&frame,&mut scratch),Ok(PresentOutcome::Unchanged));
    }

    #[test]
    fn secure_clean_blacks_whites_verifies_planes_zeroizes_and_sleeps() {
        let mut service=DisplayService::new(MockTransport::default());
        let mut frame=Framebuffer::default();
        frame.fill_rect(20,20,40,20,Color::Black);
        let mut scratch=[0x5a;FRAME_BYTES];
        let mut readback=[0xa5;FRAME_BYTES+1];
        assert_eq!(service.secure_clean(&mut frame,&mut scratch,&mut readback),Ok(()));
        assert!(frame.as_bytes().iter().all(|b|*b==0));
        assert!(scratch.iter().all(|b|*b==0));
        assert!(readback.iter().all(|b|*b==0));
        assert!(!service.tracker_is_valid());
        assert!(!service.security_fault_latched());
        assert_eq!(service.controller().state(),ControllerState::Sleeping);
        assert_eq!(service.controller().transport().events.iter().filter(|e|**e==Event::ReadRegister(0x27)).count(),2);
    }

    #[test]
    fn failed_secure_clean_zeroizes_host_buffers_and_latches_fault() {
        let mut transport=MockTransport::default();
        transport.fail_next=true;
        let mut service=DisplayService::new(transport);
        let mut frame=Framebuffer::default();
        let mut scratch=[0x5a;FRAME_BYTES];
        let mut readback=[0xa5;FRAME_BYTES+1];
        assert!(service.secure_clean(&mut frame,&mut scratch,&mut readback).is_err());
        assert!(frame.as_bytes().iter().all(|b|*b==0));
        assert!(scratch.iter().all(|b|*b==0));
        assert!(readback.iter().all(|b|*b==0));
        assert!(service.security_fault_latched());
        assert_eq!(service.present(&Framebuffer::default(),&mut scratch),Err(DisplayServiceError::SecurityFault));
    }

    #[test]
    fn first_present_performs_full_refresh_and_commits_snapshot() {
        let mut service = DisplayService::new(MockTransport::default());
        let frame = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::FullRefresh));
        assert!(service.tracker_is_valid());
        assert_eq!(service.controller().state(), ControllerState::Ready);
        assert!(service.controller().transport().events.contains(&Event::Data(vec![0xf7])));
    }

    #[test]
    fn unchanged_frame_performs_no_transport_io() {
        let mut service = DisplayService::new(MockTransport::default());
        let frame = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        service.present(&frame, &mut scratch).unwrap();
        let count = service.controller().transport().events.len();
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::Unchanged));
        assert_eq!(service.controller().transport().events.len(), count);
    }

    #[test]
    fn changed_frame_uses_partial_refresh_and_commits_only_after_success() {
        let mut service = DisplayService::new(MockTransport::default());
        let base = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        service.present(&base, &mut scratch).unwrap();

        let mut next = base.clone();
        next.fill_rect(40, 20, 17, 19, Color::Black);
        assert_eq!(service.present(&next, &mut scratch), Ok(PresentOutcome::PartialRefresh));
        let events = &service.controller().transport().events;
        assert!(events.windows(2).any(|w| w == [Event::Command(0x22), Event::Data(vec![0xfc])]));
        assert!(service.tracker_is_valid());
        assert_eq!(service.present(&next, &mut scratch), Ok(PresentOutcome::Unchanged));
    }

    #[test]
    fn forces_normal_full_refresh_after_five_partial_updates() {
        let mut service = DisplayService::new(MockTransport::default());
        let mut frame = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::FullRefresh));

        for index in 0..MAX_CONSECUTIVE_PARTIAL_UPDATES {
            frame.set_pixel(20 + index as i32, 20, Color::Black);
            assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::PartialRefresh));
            assert_eq!(service.controller().partial_updates_since_full(), index + 1);
        }

        frame.set_pixel(40, 20, Color::Black);
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::FullRefresh));
        assert_eq!(service.controller().partial_updates_since_full(), 0);

        let events = &service.controller().transport().events;
        assert_eq!(events.iter().filter(|event| **event == Event::Busy).count(), 7);
        assert_eq!(events.windows(2).filter(|w| *w == [Event::Command(0x22), Event::Data(vec![0xf7])]).count(), 2);
        assert_eq!(events.windows(2).filter(|w| *w == [Event::Command(0x22), Event::Data(vec![0xfc])]).count(), 5);
    }

    #[test]
    fn failed_partial_refresh_invalidates_snapshot_and_latches_controller_fault() {
        let mut service = DisplayService::new(MockTransport::default());
        let base = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        service.present(&base, &mut scratch).unwrap();

        let mut next = base.clone();
        next.set_pixel(20, 20, Color::Black);
        service.controller_mut().transport_mut().fail_next = true;
        assert!(matches!(
            service.present(&next, &mut scratch),
            Err(DisplayServiceError::Controller(_))
        ));
        assert!(!service.tracker_is_valid());
        assert_eq!(service.controller().state(), ControllerState::Fault);
    }

    #[test]
    fn invalidated_snapshot_forces_full_refresh_on_ready_controller() {
        let mut service = DisplayService::new(MockTransport::default());
        let frame = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        service.present(&frame, &mut scratch).unwrap();
        service.invalidate();
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::FullRefresh));
        assert!(service.tracker_is_valid());
    }

    #[test]
    fn scratch_capacity_is_checked_before_any_io() {
        let mut service = DisplayService::new(MockTransport::default());
        let frame = Framebuffer::default();
        let mut scratch = [0u8; 8];
        assert_eq!(service.present(&frame, &mut scratch), Err(DisplayServiceError::ScratchTooSmall));
        assert!(service.controller().transport().events.is_empty());
    }

    #[test]
    fn scheduling_prediction_tracks_sleep_and_initial_base() {
        let mut service = DisplayService::new(MockTransport::default());
        let frame = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        assert!(service.requires_full_refresh());
        service.present(&frame, &mut scratch).unwrap();
        assert!(!service.requires_full_refresh());
        service.sleep_idle().unwrap();
        assert!(service.requires_full_refresh());
    }

    #[test]
    fn sleeping_controller_reinitialises_before_presenting() {
        let mut service = DisplayService::new(MockTransport::default());
        let frame = Framebuffer::default();
        let mut scratch = [0u8; FRAME_BYTES];
        service.present(&frame, &mut scratch).unwrap();
        service.sleep_idle().unwrap();
        assert!(!service.tracker_is_valid());
        assert_eq!(service.sleep_idle(), Ok(()));
        assert_eq!(service.present(&frame, &mut scratch), Ok(PresentOutcome::FullRefresh));
        assert_eq!(service.controller().state(), ControllerState::Ready);
    }
}
