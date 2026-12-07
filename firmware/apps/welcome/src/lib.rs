#![no_std]

//! Hardware-independent diagnostic flow. The device adapter owns all I/O.
//! No host command can mark a test as passed.

#[cfg(test)]
extern crate std;

#[path = "../../../drivers/display/framebuffer.rs"]
pub mod display;
#[path = "../../../drivers/display/controller.rs"]
pub mod epaper;
#[path = "../../../services/system/display/service.rs"]
pub mod display_service;
#[path = "../../../services/system/display/schedule.rs"]
pub mod display_schedule;
#[path = "../../../drivers/display/softspi.rs"]
pub mod softspi;
#[path = "../../../services/system/permissions/pin_lease.rs"]
pub mod pin_lease;
#[path = "../../../services/system/input/events.rs"]
pub mod input_events;
pub mod diagnostics;
pub mod silicon_smoke;
pub mod system_info;
pub mod system_info_view;
pub mod menu;

/// Single-contact press/release recognizer for ordinary navigation.
/// Ambiguous or multi-contact samples cancel the gesture until neutral.
#[derive(Default)]
pub struct NavigationGesture {
    armed: bool,
}
impl NavigationGesture {
    /// Emit once on a debounced single-button press. A neutral matrix sample
    /// rearms the gesture; held keys cannot repeat and chords are rejected.
    pub fn stable(&mut self, mask: u16) -> Option<u16> {
        if mask == 0 {
            self.armed = true;
            return None;
        }
        if !self.armed || mask.count_ones() != 1 || mask & !0x1ff != 0 {
            self.armed = false;
            return None;
        }
        self.armed = false;
        Some(mask)
    }
    pub fn cancel(&mut self) {
        self.armed = false;
    }
}
#[cfg(test)]
mod navigation_tests {
    use super::NavigationGesture;
    #[test]
    fn emits_on_press_and_never_repeats_while_held() {
        let mut g = NavigationGesture::default();
        assert_eq!(g.stable(0), None);
        assert_eq!(g.stable(8), Some(8));
        assert_eq!(g.stable(8), None);
        assert_eq!(g.stable(8), None);
        assert_eq!(g.stable(0), None);
        assert_eq!(g.stable(8), Some(8));
    }
    #[test]
    fn ambiguous_or_changing_chords_cancel_until_neutral() {
        let mut g = NavigationGesture::default();
        assert_eq!(g.stable(0), None);
        assert_eq!(g.stable(1), Some(1));
        assert_eq!(g.stable(3), None);
        assert_eq!(g.stable(1), None);
        assert_eq!(g.stable(0), None);
        assert_eq!(g.stable(16), Some(16));
        g.cancel();
        assert_eq!(g.stable(8), None, "cancelled gesture requires neutral first");
        assert_eq!(g.stable(0), None);
        assert_eq!(g.stable(8), Some(8));
    }
}



#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Step { Buttons, Haptic, Display, Motion, Audio, Integrity }

pub const STEPS: [Step; 6] = [Step::Buttons, Step::Haptic, Step::Display,
    Step::Motion, Step::Audio, Step::Integrity];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { NotRun, Pending, Pass, Fail, Skipped, Unavailable, Inconclusive }

pub struct Welcome {
    index: usize,
    results: [Outcome; 6],
    pressed: u16,
    released: u16,
}

impl Welcome {
    pub const fn new() -> Self {
        Self { index: 0, results: [Outcome::Pending, Outcome::NotRun, Outcome::NotRun, Outcome::NotRun, Outcome::NotRun, Outcome::NotRun], pressed: 0, released: 0 }
    }
    pub fn current(&self) -> Option<Step> { STEPS.get(self.index).copied() }
    pub fn results(&self) -> &[Outcome; 6] { &self.results }
    // Nine physical matrix inputs: four cardinal directions, Select/centre,
    // and four diagonals. Adapter must debounce and reject ambiguous matrix states.
    pub fn button(&mut self, id: u8, down: bool) {
        if self.current() != Some(Step::Buttons) || id >= 9 { return; }
        let bit = 1u16 << id;
        if down { self.pressed |= bit; }
        else if self.pressed & bit != 0 { self.released |= bit; }
    }
    pub fn buttons_complete(&self) -> bool {
        self.pressed == 0x01ff && self.released == 0x01ff
    }
    // Called only by trusted local diagnostic adapter, never directly by USB.
    pub fn finish(&mut self, result: Outcome) -> bool {
        if self.current().is_none() || matches!(result, Outcome::Pending | Outcome::NotRun) { return false; }
        if self.results[self.index] != Outcome::Pending { return false; }
        if self.current() == Some(Step::Buttons) && result == Outcome::Pass
            && !self.buttons_complete() { return false; }
        self.results[self.index] = result;
        self.index += 1;
        if self.index < self.results.len() { self.results[self.index] = Outcome::Pending; }
        true
    }
}

impl Default for Welcome { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_all_press_release_pairs() {
        let mut w = Welcome::new();
        assert!(!w.finish(Outcome::Pass));
        for i in 0..9 { w.button(i, true); }
        assert!(!w.finish(Outcome::Pass));
        for i in 0..9 { w.button(i, false); }
        assert!(w.finish(Outcome::Pass));
        assert_eq!(w.current(), Some(Step::Haptic));
    }
    #[test]
    fn only_current_step_is_pending_and_future_steps_are_not_run() {
        let mut w = Welcome::new();
        assert_eq!(w.results()[0], Outcome::Pending);
        assert!(w.results()[1..].iter().all(|r| *r == Outcome::NotRun));
        assert!(w.finish(Outcome::Skipped));
        assert_eq!(w.results()[0], Outcome::Skipped);
        assert_eq!(w.results()[1], Outcome::Pending);
        assert!(w.results()[2..].iter().all(|r| *r == Outcome::NotRun));
    }

    #[test]
    fn failures_do_not_block_remaining_tests() {
        let mut w = Welcome::new();
        for _ in STEPS { assert!(w.finish(Outcome::Fail)); }
        assert_eq!(w.current(), None);
        assert!(!w.finish(Outcome::Pass));
    }
    #[test]
    fn stray_release_does_not_count() {
        let mut w = Welcome::new();
        for i in 0..9 { w.button(i, false); w.button(i, true); }
        assert!(!w.buttons_complete());
    }
}
