//! Portable button definitions without hardware dependencies.

//! Existing button values are defined in firmware/drivers/buttons/matrix.rs and firmware/services/system/input/buttons.rs. The firmware/drivers/buttons/matrix.rs file contains the hardware-specific implementation for the button matrix scanner, while the firmware/services/system/input/buttons.rs file provides a portable interface for button definitions that can be used across different hardware platforms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Button {
    Right = 1,
    Down = 2,
    Up = 4,
    Select = 8,
    Left = 16,
    UpperLeft = 32,
    UpperRight = 64,
    LowerLeft = 128,
    LowerRight = 256,
}

//! The BUTTONS array provides a convenient way to iterate over all defined buttons in a consistent order. This can be useful for applications that need to process button inputs in a specific sequence or for testing purposes.
pub const BUTTONS: [Button; 9] = [
    Button::Right,
    Button::Down,
    Button::Up,
    Button::Select,
    Button::Left,
    Button::UpperLeft,
    Button::UpperRight,
    Button::LowerLeft,
    Button::LowerRight,
];

//! The ambiguous function checks if a given raw button state is ambiguous, meaning that it cannot be reliably interpreted as a single button press. This can occur when multiple buttons are pressed simultaneously or when the button matrix is in an unstable state. The function returns true if the state is ambiguous and false otherwise.
pub fn ambiguous(raw: u16) -> bool {
    let r1 = raw & 0x1f;
    let r2 = (raw >> 5) & 0x1f;

    r2 & 0x10 != 0 || (r1 & r2).count_ones() >= 2
}