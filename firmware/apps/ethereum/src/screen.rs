//! Explicit static display probe using the existing GPIO transport and policy.
use baobab_system_core::{display::{Color, Framebuffer, FRAME_BYTES}, display_service::DisplayService, softspi::SoftSpiTransport};
use crate::gpio_spi::GpioSpiIo;

pub type Screen = DisplayService<SoftSpiTransport<GpioSpiIo>>;

pub fn show(owner: &mut Option<Screen>) -> bool {
    if owner.is_none() {
        let timer = match ticktimer::Ticktimer::new() {
            Ok(timer) => timer,
            Err(_) => return false,
        };
        let io = match GpioSpiIo::new(timer) {
            Ok(io) => io,
            Err(error) => { log::warn!("Display init: {:?}", error); return false; }
        };
        *owner = Some(DisplayService::new(SoftSpiTransport::new(io)));
    }
    // Keep the owner alive across requests to preserve refresh history.
    let mut frame = Framebuffer::default();
    frame.fill_rect(0, 0, 250, 8, Color::Black);
    frame.fill_rect(0, 114, 250, 8, Color::Black);
    frame.fill_rect(20, 30, 40, 40, Color::Black);
    frame.fill_rect(190, 30, 40, 40, Color::Black);
    frame.fill_rect(90, 45, 70, 10, Color::Black);
    let mut scratch = [0u8; FRAME_BYTES];
    match owner.as_mut().unwrap().present(&frame, &mut scratch) {
        Ok(outcome) => { log::info!("Display: {:?}", outcome); true }
        Err(error) => { log::warn!("Display: {:?}", error); false }
    }
}
