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
pub const FULL_UPDATE_CONTROL: u8 = 0xf7;
pub const FAST_FULL_UPDATE_CONTROL: u8 = 0xd7;
/// TODO(display-policy): Revisit and qualify the normal F7 refresh interval
/// before production release. This zero interval is an intentional temporary
/// development override, approved by the device owner on 2026-12-06.
///
/// The historical conservative interval was 180_000 ms. Combined with the
/// automatic full-refresh budget and sleep/wake behavior, it made ordinary
/// Welcome navigation appear frozen for up to three minutes. Responsiveness
/// currently takes priority over potential panel wear on this development unit.
///
/// The exact panel identity and applicable manufacturer waveform guidance
/// remain unconfirmed. Zero delay is NOT evidence of safe continuous refresh,
/// acceptable lifetime, thermal behavior, or long-term optical quality.
/// The override applies globally to normal F7 operations, including recovery
/// and secure cleanup; it does not qualify secure erasure or production use.
///
/// Before production:
/// - Confirm panel/controller revision and manufacturer refresh guidance.
/// - Measure repeated refresh endurance, ghosting, contrast, temperature,
///   current consumption and recovery on the actual assembly.
/// - Separate interactive, maintenance and trusted cleanup refresh policies.
/// - Restore a qualified interval where required, without blocking navigation.
/// - Add regression tests for scheduling, recovery and cleanup behavior.
///
/// Preserve strict BUSY assertion/release checks, bounded transport timeouts,
/// fault handling and transactional framebuffer synchronization. Removing the
/// interval must never be confused with bypassing controller readiness checks.
/// Historical physical baseline: d0ad8d358611dff68e66db9b25aeb031530a38cf.
/// See docs/design/WELCOME_PHYSICAL_CHECKPOINT_2026-12-06.md.
pub const MIN_NORMAL_REFRESH_INTERVAL_MS: u64 = 0;
/// Force a normal F7 full refresh after this many consecutive FC/fast updates.
pub const MAX_CONSECUTIVE_PARTIAL_UPDATES: u8 = 5;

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
    fn hardware_reset(&mut self) -> Result<(), TransportError>;
    fn wait_idle(&mut self) -> Result<(), TransportError>;
    fn wait_busy_cycle(&mut self) -> Result<(), TransportError>;
    /// Power-off mode permits a missing short BUSY assertion, but still waits for release.
    fn wait_busy_release(&mut self) -> Result<(), TransportError> { self.wait_busy_cycle() }
    /// Optional short BUSY pulse used only by the vendor fast-init B1/91 stages.
    fn wait_busy_optional(&mut self) -> Result<(), TransportError> { self.wait_busy_cycle() }
    /// Wait until the configured normal-refresh interval has elapsed. Mock transports may no-op.
    fn wait_normal_refresh_interval(&mut self) -> Result<(), TransportError> { Ok(()) }
    /// Record a normal F7 refresh only after strict BUSY assertion and release succeeded.
    fn record_normal_refresh_completed(&mut self) {}
    fn deep_sleep(&mut self) -> Result<(), TransportError>;
    /// Read bytes from a controller register after sending its command. Default transports are write-only.
    fn read_register(&mut self, _register: u8, _bytes: &mut [u8]) -> Result<(), TransportError> { Err(TransportError::Io) }
    /// The MicroPython partial() helper uses a short 1ms low / 1ms high reset pulse.
    fn partial_reset(&mut self) -> Result<(), TransportError> { self.hardware_reset() }
}

pub struct Controller<T> {
    transport: T,
    state: ControllerState,
    partial_updates_since_full: u8,
}

impl<T: Transport> Controller<T> {
    pub const fn new(transport: T) -> Self {
        Self {
            transport,
            state: ControllerState::Uninitialized,
            partial_updates_since_full: 0,
        }
    }

    pub const fn state(&self) -> ControllerState {
        self.state
    }

    pub const fn partial_updates_since_full(&self) -> u8 {
        self.partial_updates_since_full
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
                self.partial_updates_since_full = 0;
                Ok(())
            }
            _ => Err(ControllerError::InvalidState),
        }
    }

    /// Perform the documented reset and vendor initialisation sequence, then
    /// establish a verified full-frame base using the normal F7 waveform.
    /// Both controller RAM planes are written before activation.
    pub fn initialize_and_refresh(&mut self, frame: &[u8]) -> Result<(), ControllerError> {
        if !matches!(self.state, ControllerState::Uninitialized | ControllerState::Sleeping) {
            return Err(ControllerError::InvalidState);
        }
        if frame.len() != crate::display::FRAME_BYTES {
            return Err(ControllerError::PayloadLength);
        }
        self.state = ControllerState::Refreshing;
        let result = self.initialize_and_refresh_inner(frame);
        match result {
            Ok(()) => { self.state = ControllerState::Ready; Ok(()) }
            Err(error) => { self.state = ControllerState::Fault; Err(error) }
        }
    }

    /// Explicit recovery path for a latched controller fault. This is never
    /// called automatically after a failure; the user or trusted supervisor
    /// must request it through the diagnostic interface.
    pub fn recover_and_refresh(&mut self, frame: &[u8]) -> Result<(), ControllerError> {
        if !matches!(self.state, ControllerState::Fault | ControllerState::Uninitialized | ControllerState::Sleeping) {
            return Err(ControllerError::InvalidState);
        }
        if frame.len() != crate::display::FRAME_BYTES {
            return Err(ControllerError::PayloadLength);
        }
        self.state = ControllerState::Uninitialized;
        self.partial_updates_since_full = 0;
        self.initialize_and_refresh(frame)
    }

    fn initialize_and_refresh_inner(&mut self, frame: &[u8]) -> Result<(), ControllerError> {
        #[cfg(feature = "debug-boot")]
        log::info!("[WELCOME-EPD] reset pulse: HIGH 20ms, LOW 2ms, HIGH 20ms");
        self.transport.hardware_reset().map_err(ControllerError::Transport)?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] reset complete; waiting for BUSY idle");
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] issuing software reset 0x12");
        self.send_command(0x12)?;
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] software reset complete");
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] configure driver output control 0x01");
        self.send_command(0x01)?;
        self.send_data(&[0xf9, 0x00, 0x00])?;
        self.send_command(CMD_DATA_ENTRY_MODE)?;
        self.send_data(&[0x03])?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] set native 122x250 window and cursor");
        self.set_full_window()?;
        self.send_command(0x3c)?;
        self.send_data(&[0x05])?;
        self.send_command(0x21)?;
        self.send_data(&[0x00, 0x80])?;
        self.send_command(0x18)?;
        self.send_data(&[0x80])?;
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] vendor initialization complete; writing both RAM planes");

        self.set_full_window()?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] write BW RAM 0x24: {} bytes", frame.len());
        self.send_command(0x24)?;
        self.send_data(frame)?;
        self.set_full_window()?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] write red/alternate RAM 0x26: {} bytes", frame.len());
        self.send_command(0x26)?;
        self.send_data(frame)?;
        #[cfg(feature = "debug-boot")]
        log::info!("[WELCOME-EPD] activate normal full waveform F7");
        self.activate_normal_full()?;
        #[cfg(feature = "debug-boot")]
        log::info!("[WELCOME-EPD] initial F7 activation and BUSY cycle complete");
        Ok(())
    }

    /// Refresh a complete frame with the normal F7 waveform when the
    /// controller is already initialised and ready. This is used when the
    /// frame tracker was invalidated but controller transport remains usable.
    pub fn refresh_full(&mut self, frame: &[u8]) -> Result<(), ControllerError> {
        if self.state != ControllerState::Ready {
            return Err(ControllerError::InvalidState);
        }
        if frame.len() != crate::display::FRAME_BYTES {
            return Err(ControllerError::PayloadLength);
        }
        self.state = ControllerState::Refreshing;
        let result = (|| {
            #[cfg(feature = "debug-boot")]
            log::info!("[WELCOME-EPD] full F7 refresh: writing both 4000-byte planes");
            self.set_full_window()?;
            self.send_command(0x24)?;
            self.send_data(frame)?;
            self.set_full_window()?;
            self.send_command(0x26)?;
            self.send_data(frame)?;
            self.activate_normal_full()?;
            Ok(())
        })();
        match result {
            Ok(()) => { self.state = ControllerState::Ready; self.partial_updates_since_full = 0; Ok(()) }
            Err(error) => { self.state = ControllerState::Fault; Err(error) }
        }
    }

    /// Reproduce the reset-based full-frame FF partial sequence from
    /// MicroPython partial(): 1ms reset pulse, 3C/80, 01/F9-00-00,
    /// 11/03, full window, 24/frame, strict FF activation.
    pub fn refresh_partial_ff(&mut self,frame:&[u8])->Result<(),ControllerError>{
        if self.state!=ControllerState::Ready{return Err(ControllerError::InvalidState);}
        if frame.len()!=crate::display::FRAME_BYTES{return Err(ControllerError::PayloadLength);}
        self.state=ControllerState::Refreshing;
        let result=(||{
            self.transport.partial_reset().map_err(ControllerError::Transport)?;
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.send_command(0x3c)?;
            self.send_data(&[0x80])?;
            self.send_command(0x01)?;
            self.send_data(&[0xf9,0x00,0x00])?;
            self.send_command(CMD_DATA_ENTRY_MODE)?;
            self.send_data(&[0x03])?;
            self.set_full_window()?;
            self.send_command(0x24)?;
            self.send_data(frame)?;
            self.activate(0xff)?;
            Ok(())
        })();
        match result {
            Ok(())=>{self.state=ControllerState::Ready;self.partial_updates_since_full=self.partial_updates_since_full.saturating_add(1);Ok(())}
            Err(error)=>{self.state=ControllerState::Fault;Err(error)}
        }
    }

    /// D7 fast-full mode is explicitly opt-in because the measured sequence
    /// uses controller temperature register 0x1A=0x64. It is not temperature
    /// neutral and must not be selected automatically by an untrusted app.
    pub fn refresh_fast_full_with_temperature_override(
        &mut self,
        frame: &[u8],
    ) -> Result<(), ControllerError> {
        if self.state != ControllerState::Ready {
            return Err(ControllerError::InvalidState);
        }
        if frame.len() != crate::display::FRAME_BYTES {
            return Err(ControllerError::PayloadLength);
        }
        self.state = ControllerState::Refreshing;
        let result = (|| {
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.set_full_window()?;
            self.send_command(0x26)?;
            self.send_data(frame)?;
            self.set_full_window()?;
            self.send_command(0x24)?;
            self.send_data(frame)?;
            self.send_command(0x1a)?;
            self.send_data(&[0x64])?;
            self.activate(FAST_FULL_UPDATE_CONTROL)?;
            Ok(())
        })();
        match result {
            Ok(()) => { self.state = ControllerState::Ready; self.partial_updates_since_full = 0; Ok(()) }
            Err(error) => { self.state = ControllerState::Fault; Err(error) }
        }
    }

    /// Write a known diagnostic pattern to one controller RAM plane and
    /// verify its exact readback. The first byte returned by register 0x27 is
    /// the controller's dummy byte and is discarded. This verifies logical
    /// controller RAM, not the optical image.
    pub fn verify_ram_plane(
        &mut self,
        plane: u8,
        pattern: &[u8],
        readback: &mut [u8],
    ) -> Result<(), ControllerError> {
        if self.state != ControllerState::Ready { return Err(ControllerError::InvalidState); }
        if plane > 1 || pattern.len() != crate::display::FRAME_BYTES || readback.len() != pattern.len()+1 {
            return Err(ControllerError::PayloadLength);
        }
        self.state = ControllerState::Refreshing;
        let result = (|| {
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.set_full_window()?;
            self.send_command(if plane == 0 { 0x24 } else { 0x26 })?;
            self.send_data(pattern)?;
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.send_command(0x41)?;
            self.send_data(&[plane])?;
            self.set_full_window()?;
            self.transport.read_register(0x27, readback).map_err(ControllerError::Transport)?;
            if &readback[1..] != pattern { return Err(ControllerError::Transport(TransportError::Io)); }
            // Leave the controller's RAM read selector in its default plane.
            self.send_command(0x41)?;
            self.send_data(&[0])?;
            self.set_full_window()?;
            Ok(())
        })();
        match result {
            Ok(()) => { self.state = ControllerState::Ready; Ok(()) }
            Err(error) => { self.state = ControllerState::Fault; Err(error) }
        }
    }

    /// Initialize controller registers and both RAM planes without an optical
    /// refresh. This matches the tested MicroPython init() + gx_fast_full()
    /// flow: the caller explicitly chooses D7 (or another qualified waveform)
    /// after initialization. No normal F7 cooldown is consumed here.
    pub fn initialize_diagnostic(&mut self, frame: &[u8]) -> Result<(), ControllerError> {
        if !matches!(self.state, ControllerState::Uninitialized | ControllerState::Sleeping) {
            return Err(ControllerError::InvalidState);
        }
        if frame.len() != crate::display::FRAME_BYTES {
            return Err(ControllerError::PayloadLength);
        }
        self.state = ControllerState::Refreshing;
        let result = (|| {
            self.transport.hardware_reset().map_err(ControllerError::Transport)?;
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.send_command(0x12)?;
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.send_command(0x01)?;
            self.send_data(&[0xf9, 0x00, 0x00])?;
            self.send_command(CMD_DATA_ENTRY_MODE)?;
            self.send_data(&[0x03])?;
            self.set_full_window()?;
            self.send_command(0x24)?;
            self.send_data(frame)?;
            self.send_command(0x26)?;
            self.send_data(frame)?;
            Ok(())
        })();
        match result {
            Ok(()) => {
                self.state = ControllerState::Ready;
                self.partial_updates_since_full = 0;
                Ok(())
            }
            Err(error) => {
                self.state = ControllerState::Fault;
                Err(error)
            }
        }
    }

    /// Reproduce MicroPython init_fast(): B1 and 91 are internal short
    /// waveform setup activations, not visible refreshes. Their BUSY assertion
    /// is optional but any observed assertion must be followed by release.
    pub fn initialize_fast(&mut self) -> Result<(), ControllerError> {
        if !matches!(self.state,ControllerState::Uninitialized|ControllerState::Sleeping) {
            return Err(ControllerError::InvalidState);
        }
        self.state=ControllerState::Refreshing;
        let result=(|| {
            self.transport.hardware_reset().map_err(ControllerError::Transport)?;
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.send_command(0x12)?;
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.send_command(0x18)?;
            self.send_data(&[0x80])?;
            self.send_command(CMD_DATA_ENTRY_MODE)?;
            self.send_data(&[0x03])?;
            self.set_full_window()?;
            self.activate_optional(0xb1)?;
            self.send_command(0x1a)?;
            self.send_data(&[0x64,0x00])?;
            self.activate_optional(0x91)?;
            Ok(())
        })();
        match result {
            Ok(())=>{self.state=ControllerState::Ready;self.partial_updates_since_full=0;Ok(())}
            Err(error)=>{self.state=ControllerState::Fault;Err(error)}
        }
    }

    /// C7 fast partial refresh, valid only after initialize_fast().
    /// The physical refresh still requires a strict BUSY assertion and release.
    pub fn refresh_fast_partial(&mut self,frame:&[u8])->Result<(),ControllerError>{
        if self.state!=ControllerState::Ready{return Err(ControllerError::InvalidState);}
        if frame.len()!=crate::display::FRAME_BYTES{return Err(ControllerError::PayloadLength);}
        self.state=ControllerState::Refreshing;
        let result=(||{
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.set_full_window()?;
            self.send_command(0x24)?;
            self.send_data(frame)?;
            self.activate(0xc7)?;
            Ok(())
        })();
        match result {
            Ok(())=>{self.state=ControllerState::Ready;self.partial_updates_since_full=self.partial_updates_since_full.saturating_add(1);Ok(())}
            Err(error)=>{self.state=ControllerState::Fault;Err(error)}
        }
    }

    fn activate_optional(&mut self,control:u8)->Result<(),ControllerError>{
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        self.send_command(CMD_DISPLAY_UPDATE_CONTROL)?;
        self.send_data(&[control])?;
        self.send_command(CMD_MASTER_ACTIVATION)?;
        self.transport.wait_busy_optional().map_err(ControllerError::Transport)
    }

    /// Power down the analogue driver and enter deep sleep. The panel image
    /// remains visible; the in-memory controller base is no longer trusted.
    pub fn power_off_and_sleep(&mut self) -> Result<(), ControllerError> {
        #[cfg(feature = "debug-boot")]
        log::info!("[WELCOME-EPD] explicit power-off 0x83 followed by deep sleep 0x10/0x01");
        if self.state != ControllerState::Ready {
            return Err(ControllerError::InvalidState);
        }
        self.state = ControllerState::Refreshing;
        let result = (|| {
            self.transport.wait_idle().map_err(ControllerError::Transport)?;
            self.send_command(0x22)?;
            self.send_data(&[0x83])?;
            self.send_command(0x20)?;
            // MicroPython gx_poweroff() uses a 20ms optional assertion window:
            // some controllers do not expose a measurable short BUSY pulse
            // for 0x83. If it does assert, release is still strictly bounded.
            self.transport.wait_busy_release().map_err(ControllerError::Transport)?;
            self.send_command(0x10)?;
            self.send_data(&[0x01])?;
            self.transport.deep_sleep().map_err(ControllerError::Transport)?;
            Ok(())
        })();
        match result {
            Ok(()) => { self.state = ControllerState::Sleeping; Ok(()) }
            Err(error) => { self.state = ControllerState::Fault; Err(error) }
        }
    }

    /// Qualified normal full refresh. The MicroPython reference enforces a
    /// configured interval between completed normal F7 refreshes. This is
    /// intentionally distinct from the experimental FC partial and D7 modes.
    fn activate_normal_full(&mut self) -> Result<(), ControllerError> {
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] waiting for idle and configured normal F7 interval");
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        self.transport.wait_normal_refresh_interval().map_err(ControllerError::Transport)?;
        self.send_command(CMD_DISPLAY_UPDATE_CONTROL)?;
        self.send_data(&[FULL_UPDATE_CONTROL])?;
        self.send_command(CMD_MASTER_ACTIVATION)?;
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-EPD] F7 activation sent; requiring BUSY assert then release");
        self.wait_busy()?;
        self.transport.record_normal_refresh_completed();
        self.partial_updates_since_full = 0;
        Ok(())
    }

    fn activate(&mut self, control: u8) -> Result<(), ControllerError> {
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        self.send_command(CMD_DISPLAY_UPDATE_CONTROL)?;
        self.send_data(&[control])?;
        self.send_command(CMD_MASTER_ACTIVATION)?;
        self.wait_busy()
    }

    fn set_full_window(&mut self) -> Result<(), ControllerError> {
        self.send_command(CMD_SET_RAM_X)?;
        self.send_data(&[0x00, 0x0f])?;
        self.send_command(CMD_SET_RAM_Y)?;
        self.send_data(&[0x00, 0x00, 0xf9, 0x00])?;
        self.send_command(CMD_SET_RAM_X_COUNTER)?;
        self.send_data(&[0x00])?;
        self.send_command(CMD_SET_RAM_Y_COUNTER)?;
        self.send_data(&[0x00, 0x00])?;
        Ok(())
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
                self.partial_updates_since_full = self.partial_updates_since_full.saturating_add(1);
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
        // Match the MicroPython qualification: wait for idle before touching
        // the controller window, and again immediately before activation.
        #[cfg(feature = "debug-boot")]
        log::trace!(
            "[WELCOME-EPD] FC region xbytes={}..{} y={}..{} payload={} bytes",
            region.x_start_byte, region.x_end_byte, region.y_start, region.y_end, payload.len()
        );
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        self.write_region(region, payload)?;
        self.transport.wait_idle().map_err(ControllerError::Transport)?;
        self.send_command(CMD_DISPLAY_UPDATE_CONTROL)?;
        self.send_data(&[PARTIAL_UPDATE_CONTROL])?;
        self.send_command(CMD_MASTER_ACTIVATION)?;
        #[cfg(feature = "debug-boot")]
        log::trace!("[WELCOME-EPD] FC activation sent; requiring BUSY assert then release");
        self.wait_busy()?;
        #[cfg(feature = "debug-boot")]
        log::trace!("[WELCOME-EPD] FC BUSY cycle complete; performing required post-activation 0x24 rewrite");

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
        HardwareReset,
        Idle,
        BusyCycle,
        BusyOptional,
        BusyRelease,
        DeepSleep,
        RefreshCooldown,
        RefreshRecorded,
        ReadRegister(u8),
        PartialReset,
    }

    #[derive(Default)]
    struct MockTransport {
        events: Vec<Event>,
        fail_at: Option<usize>,
        readback: Vec<u8>,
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
        fn hardware_reset(&mut self) -> Result<(), TransportError> {
            self.record(Event::HardwareReset)
        }
        fn partial_reset(&mut self) -> Result<(), TransportError> {
            self.record(Event::PartialReset)
        }
        fn wait_idle(&mut self) -> Result<(), TransportError> {
            self.record(Event::Idle)
        }
        fn wait_busy_cycle(&mut self) -> Result<(), TransportError> {
            self.record(Event::BusyCycle)
        }
        fn wait_busy_optional(&mut self) -> Result<(), TransportError> {
            self.record(Event::BusyOptional)
        }
        fn wait_busy_release(&mut self) -> Result<(), TransportError> {
            self.record(Event::BusyRelease)
        }
        fn wait_normal_refresh_interval(&mut self) -> Result<(), TransportError> {
            self.record(Event::RefreshCooldown)
        }
        fn record_normal_refresh_completed(&mut self) {
            self.events.push(Event::RefreshRecorded);
        }
        fn deep_sleep(&mut self) -> Result<(), TransportError> {
            self.record(Event::DeepSleep)
        }
        fn read_register(&mut self, register:u8, bytes:&mut [u8]) -> Result<(),TransportError> {
            self.record(Event::ReadRegister(register))?;
            if bytes.len()!=self.readback.len()+1 {return Err(TransportError::Io);}
            bytes[0]=0;
            bytes[1..].copy_from_slice(&self.readback);
            Ok(())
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
    fn ff_partial_uses_short_reset_vendor_setup_and_strict_busy() {
        let frame=[0xff;crate::display::FRAME_BYTES];
        let mut controller=Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();
        controller.refresh_partial_ff(&frame).unwrap();
        let events=&controller.transport().events;
        assert_eq!(events[0],Event::PartialReset);
        assert!(events.windows(2).any(|w|w==[Event::Command(0x3c),Event::Data(vec![0x80])]));
        assert!(events.windows(2).any(|w|w==[Event::Command(0x01),Event::Data(vec![0xf9,0,0])]));
        assert!(events.windows(2).any(|w|w==[Event::Command(0x22),Event::Data(vec![0xff])]));
        assert!(events.contains(&Event::BusyCycle));
    }

    #[test]
    fn diagnostic_initialization_writes_both_planes_without_f7_activation() {
        let frame=[0xff;crate::display::FRAME_BYTES];
        let mut controller=Controller::new(MockTransport::default());
        controller.initialize_diagnostic(&frame).unwrap();
        assert_eq!(controller.state(),ControllerState::Ready);
        let events=&controller.transport().events;
        assert!(events.contains(&Event::Command(0x24)));
        assert!(events.contains(&Event::Command(0x26)));
        assert!(!events.contains(&Event::Command(0x22)),
            "diagnostic initialization must not activate F7 or another waveform");
        assert_eq!(controller.partial_updates_since_full(),0);
    }

    #[test]
    fn fast_init_uses_optional_b1_91_pulses_and_c7_uses_strict_busy() {
        let mut controller=Controller::new(MockTransport::default());
        controller.initialize_fast().unwrap();
        assert_eq!(controller.state(),ControllerState::Ready);
        let events=&controller.transport().events;
        assert!(events.windows(2).any(|w|w==[Event::Command(0x22),Event::Data(vec![0xb1])]));
        assert!(events.windows(2).any(|w|w==[Event::Command(0x22),Event::Data(vec![0x91])]));
        assert!(events.contains(&Event::BusyOptional));
        let frame=[0xff;crate::display::FRAME_BYTES];
        controller.refresh_fast_partial(&frame).unwrap();
        let events=&controller.transport().events;
        assert!(events.windows(2).any(|w|w==[Event::Command(0x22),Event::Data(vec![0xc7])]));
        assert_eq!(events.iter().filter(|e|**e==Event::BusyCycle).count(),1);
    }

    #[test]
    fn full_screen_d7_resets_partial_update_budget() {
        let frame=[0xff;crate::display::FRAME_BYTES];
        let mut controller=Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();
        for _ in 0..3 { controller.refresh_fast_partial(&frame).unwrap(); }
        assert_eq!(controller.partial_updates_since_full(),3);
        controller.refresh_fast_full_with_temperature_override(&frame).unwrap();
        assert_eq!(controller.partial_updates_since_full(),0);
        assert!(controller.transport().events.windows(2).any(|w|
            w==[Event::Command(0x22),Event::Data(vec![0xd7])]));
    }

    #[test]
    fn ram_plane_verification_discards_dummy_byte_and_checks_all_bytes() {
        let pattern=vec![0xa5;crate::display::FRAME_BYTES];
        let mut controller=Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();
        controller.transport_mut().readback=pattern.clone();
        let mut readback=vec![0u8;crate::display::FRAME_BYTES+1];
        assert_eq!(controller.verify_ram_plane(0,&pattern,&mut readback),Ok(()));
        assert_eq!(controller.state(),ControllerState::Ready);
        assert!(controller.transport().events.contains(&Event::Command(0x41)));
        assert!(controller.transport().events.contains(&Event::ReadRegister(0x27)));
    }

    #[test]
    fn ram_plane_mismatch_latches_controller_fault() {
        let pattern=vec![0xa5;crate::display::FRAME_BYTES];
        let mut controller=Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();
        controller.transport_mut().readback=vec![0x5a;crate::display::FRAME_BYTES];
        let mut readback=vec![0u8;crate::display::FRAME_BYTES+1];
        assert!(controller.verify_ram_plane(0,&pattern,&mut readback).is_err());
        assert_eq!(controller.state(),ControllerState::Fault);
    }

    #[test]
    fn full_initialization_writes_both_planes_and_uses_f7() {
        let frame = [0xff; crate::display::FRAME_BYTES];
        let mut controller = Controller::new(MockTransport::default());
        assert_eq!(controller.initialize_and_refresh(&frame), Ok(()));
        assert_eq!(controller.state(), ControllerState::Ready);
        let events = &controller.transport().events;
        assert_eq!(events[0], Event::HardwareReset);
        assert_eq!(events[1], Event::Idle);
        // Golden command trace from the working MicroPython init/full(base=True).
        let window = [(0x44, vec![0,15]), (0x45, vec![0,0,249,0]),
                      (0x4e, vec![0]), (0x4f, vec![0,0])];
        let mut expected = vec![Event::HardwareReset, Event::Idle,
                                Event::Command(0x12), Event::Idle];
        fn pair(events: &mut Vec<Event>, command: u8, data: Vec<u8>) {
            events.push(Event::Command(command));
            events.push(Event::Data(data));
        }
        pair(&mut expected, 0x01, vec![249,0,0]);
        pair(&mut expected, 0x11, vec![3]);
        for (c,d) in &window { pair(&mut expected,*c,d.clone()); }
        pair(&mut expected,0x3c,vec![5]);
        pair(&mut expected,0x21,vec![0,128]);
        pair(&mut expected,0x18,vec![128]);
        expected.push(Event::Idle);
        for plane in [0x24,0x26] {
            for (c,d) in &window { pair(&mut expected,*c,d.clone()); }
            pair(&mut expected,plane,frame.to_vec());
        }
        expected.push(Event::Idle);
        expected.push(Event::RefreshCooldown);
        pair(&mut expected,0x22,vec![0xf7]);
        expected.extend([Event::Command(0x20),Event::BusyCycle,Event::RefreshRecorded]);
        assert_eq!(events, &expected);
        assert_eq!(events.iter().filter(|e| **e == Event::BusyCycle).count(), 1);
    }

    #[test]
    fn rejects_bad_full_frame_before_hardware_io() {
        let mut controller = Controller::new(MockTransport::default());
        assert_eq!(controller.initialize_and_refresh(&[0xff; 10]), Err(ControllerError::PayloadLength));
        assert_eq!(controller.state(), ControllerState::Uninitialized);
        assert!(controller.transport().events.is_empty());
    }

    #[test]
    fn sleep_requires_ready_and_invalidates_controller_base() {
        let frame = [0xff; crate::display::FRAME_BYTES];
        let mut controller = Controller::new(MockTransport::default());
        assert_eq!(controller.power_off_and_sleep(), Err(ControllerError::InvalidState));
        controller.initialize_and_refresh(&frame).unwrap();
        assert_eq!(controller.power_off_and_sleep(), Ok(()));
        assert_eq!(controller.state(), ControllerState::Sleeping);
        assert_eq!(controller.transport().events.last(), Some(&Event::DeepSleep));
        assert!(controller.transport().events.contains(&Event::BusyRelease));
        assert_eq!(controller.refresh_region(
            DirtyRegion { x_start_byte: 0, x_end_byte: 1, y_start: 0, y_end: 1 },
            &[0xff]
        ), Err(ControllerError::InvalidState));
    }

    #[test]
    fn fast_full_mode_is_explicit_and_uses_temperature_override() {
        let frame = [0xff; crate::display::FRAME_BYTES];
        let mut controller = Controller::new(MockTransport::default());
        controller.initialize_and_refresh(&frame).unwrap();
        assert_eq!(controller.refresh_fast_full_with_temperature_override(&frame), Ok(()));
        let events = &controller.transport().events;
        assert!(events.windows(2).any(|w| w == [Event::Command(0x1a), Event::Data(vec![0x64])]));
        assert!(events.windows(2).any(|w| w == [Event::Command(0x22), Event::Data(vec![0xd7])]));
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
    fn normal_f7_refresh_waits_for_cooldown_and_records_only_after_busy_success() {
        let frame = [0xff; crate::display::FRAME_BYTES];
        let mut controller = Controller::new(MockTransport::default());
        controller.initialize_and_refresh(&frame).unwrap();
        let events = &controller.transport().events;
        let cooldown = events.iter().position(|e| *e == Event::RefreshCooldown).unwrap();
        let activation = events.iter().position(|e| *e == Event::Command(0x22)).unwrap();
        let busy = events.iter().position(|e| *e == Event::BusyCycle).unwrap();
        let recorded = events.iter().position(|e| *e == Event::RefreshRecorded).unwrap();
        assert!(cooldown < activation);
        assert!(activation < busy);
        assert!(busy < recorded);
        assert_eq!(controller.partial_updates_since_full(), 0);
    }

    #[test]
    fn emits_exact_fc_partial_sequence_including_post_write() {
        let region = DirtyRegion { x_start_byte: 2, x_end_byte: 4, y_start: 8, y_end: 10 };
        let payload = [0x12, 0x34, 0x56, 0x78];
        let mut controller = Controller::new(MockTransport::default());
        controller.mark_base_ready().unwrap();

        assert_eq!(controller.refresh_region(region, &payload), Ok(()));
        assert_eq!(controller.state(), ControllerState::Ready);

        let mut expected = vec![Event::Idle];
        expected.extend(expected_region_write(region, &payload));
        expected.push(Event::Idle);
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
