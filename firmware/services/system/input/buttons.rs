//! Portable button definitions without hardware dependencies.
//!
//! These values are shared by application logic and the physical matrix
//! scanner. This module deliberately contains no hardware access.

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

/// Buttons in the established matrix bit order.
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

/// Return whether the matrix sample is ambiguous or contains an out-of-range key.
///
/// The row/column ghost-detection algorithm is unchanged from the driver.
pub fn ambiguous(raw: u16) -> bool {
    let r1 = raw & 0x1f;
    let r2 = (raw >> 5) & 0x1f;
    raw & !0x1ff != 0 || (r1 & r2).count_ones() >= 2
}

/// Portable debounce state machine; timing and behavior match the matrix driver.
pub struct Debouncer {stable:u16,candidate:u16,since_ms:u64}
impl Debouncer {
 pub const fn new()->Self {Self{stable:0,candidate:0,since_ms:0}}
 pub fn cancel(&mut self, now:u64) { self.stable=u16::MAX; self.candidate=u16::MAX; self.since_ms=now; }
 pub fn update(&mut self,raw:u16,now:u64)->Option<u16> {
  if raw!=self.candidate {self.candidate=raw;self.since_ms=now;}
  if self.candidate!=self.stable && now.saturating_sub(self.since_ms)>=20 {
   self.stable=self.candidate; Some(self.stable)
  } else {None}
 }
}
