//! Scheduling model for ordinary public UI only. Never submit secrets or diagnostics.
use crate::display::Framebuffer;

pub struct PublicFrameSchedule {
    pending: Option<Framebuffer>,
    in_flight: bool,
}
impl PublicFrameSchedule {
    pub const fn new() -> Self { Self { pending: None, in_flight: false } }
    /// Replace an unstarted public frame with the newest desired frame.
    pub fn submit(&mut self, frame: Framebuffer) { self.pending = Some(frame); }
    /// The caller computes readiness from the authoritative display controller.
    pub fn take_ready(&mut self, ready: bool) -> Option<Framebuffer> {
        if !ready || self.in_flight { return None; }
        let frame = self.pending.take()?;
        self.in_flight = true;
        Some(frame)
    }
    /// A failed transfer discards pending work; recovery must be explicit.
    pub fn complete(&mut self, success: bool) {
        self.in_flight = false;
        if !success { self.pending = None; }
    }
    pub fn cancel_pending(&mut self) { self.pending = None; }
    pub fn is_busy(&self) -> bool { self.in_flight }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::Color;
    #[test]
    fn cooldown_coalesces_public_frames() {
        let mut q = PublicFrameSchedule::new();
        q.submit(Framebuffer::default());
        assert!(q.take_ready(false).is_none());
        let mut latest = Framebuffer::default();
        latest.set_pixel(5,5,Color::Black);
        q.submit(latest.clone());
        assert_eq!(q.take_ready(true), Some(latest));
        assert!(q.is_busy());
        q.submit(Framebuffer::default());
        assert!(q.take_ready(true).is_none());
        q.complete(true);
        assert!(q.take_ready(true).is_some());
    }
    #[test]
    fn failure_discards_pending() {
        let mut q = PublicFrameSchedule::new();
        q.submit(Framebuffer::default());
        assert!(q.take_ready(true).is_some());
        q.submit(Framebuffer::default());
        q.complete(false);
        assert!(q.take_ready(true).is_none());
    }
}
