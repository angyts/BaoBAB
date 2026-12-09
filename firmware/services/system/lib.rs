#![no_std]

#[cfg(test)]
extern crate std;

#[path = "../../drivers/display/framebuffer.rs"]
pub mod display;
#[path = "../../drivers/display/controller.rs"]
pub mod epaper;
#[path = "display/service.rs"]
pub mod display_service;
#[path = "display/text.rs"]
pub mod text;
#[path = "display/schedule.rs"]
pub mod display_schedule;
#[path = "../../drivers/display/softspi.rs"]
pub mod softspi;
#[path = "permissions/pin_lease.rs"]
pub mod pin_lease;
#[path = "input/events.rs"]
pub mod input_events;
#[path = "input/buttons.rs"]
pub mod buttons;

