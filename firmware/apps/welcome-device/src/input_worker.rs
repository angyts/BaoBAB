//! Prototype same-process input worker. Not an authorization boundary.
use crate::button_matrix::{ButtonMatrix, Debouncer};
use baobab_welcome::input_events::{InputDelivery, InputQueue};
use std::sync::{Arc, Mutex};
use ticktimer::Ticktimer;

struct State {
    raw: u16,
    sampled_at: Option<u64>,
    queue: InputQueue<32>,
    reset_requested: bool,
    raw_only: bool,
    diagnostic_completed: u16,
    diagnostic_pressed: u16,
    diagnostic_armed: bool,
}
pub struct InputWorker {
    state: Arc<Mutex<State>>,
}
impl InputWorker {
    pub fn start() -> Self {
        let state = Arc::new(Mutex::new(State {
            raw: 0x200, sampled_at: None, queue: InputQueue::new(), reset_requested: true, raw_only: false, diagnostic_completed: 0, diagnostic_pressed: 0, diagnostic_armed: false,
        }));
        let shared = Arc::clone(&state);
        std::thread::spawn(move || {
            let timer = Ticktimer::new().expect("input worker ticktimer unavailable");
            let matrix = ButtonMatrix::new();
            let mut debounce = Debouncer::new();
            loop {
                let raw = matrix.scan_raw(&timer);
                let now = timer.elapsed_ms();
                if let Ok(mut state) = shared.lock() {
                    state.raw = raw;
                    state.sampled_at = Some(now);
                    if state.raw_only {
                        if state.reset_requested || ButtonMatrix::ambiguous(raw) || raw.count_ones() > 1 {
                            state.reset_requested = false;
                            state.diagnostic_armed = false;
                            state.diagnostic_pressed = 0;
                            debounce.cancel(now);
                        } else if let Some(stable) = debounce.update(raw, now) {
                            if stable == 0 {
                                if state.diagnostic_armed {
                                    state.diagnostic_completed |= state.diagnostic_pressed;
                                }
                                state.diagnostic_pressed = 0;
                                state.diagnostic_armed = true;
                            } else if state.diagnostic_armed {
                                state.diagnostic_pressed = stable & 0x1ff;
                            }
                        }
                    } else if state.reset_requested {
                        state.reset_requested = false;
                        debounce.cancel(now);
                        state.queue.reset();
                    } else if ButtonMatrix::ambiguous(raw) || raw.count_ones() > 1 {
                        debounce.cancel(now);
                        state.queue.sample(raw, true);
                    } else if let Some(stable) = debounce.update(raw, now) {
                        state.queue.sample(stable, false);
                    }
                }
                let _ = timer.sleep_ms(10);
            }
        });
        Self { state }
    }
    pub fn scan_raw(&self, timer: &Ticktimer) -> u16 {
        self.state.lock().ok().and_then(|s| {
            s.sampled_at.filter(|at| timer.elapsed_ms().saturating_sub(*at) <= 100).map(|_| s.raw)
        }).unwrap_or(0x200)
    }
    pub fn next(&self, timer: &Ticktimer) -> Option<InputDelivery> {
        let now = timer.elapsed_ms();
        let mut state = match self.state.lock() {
            Ok(state) => state,
            Err(_) => return Some(InputDelivery::Cancelled { overflow: false }),
        };
        // The worker may not have produced its first sample yet during boot.
        // Do not manufacture repeated cancellation events while waiting for it.
        let sampled_at = match state.sampled_at {
            Some(at) => at,
            None => return None,
        };
        if now.saturating_sub(sampled_at) > 100 {
            // Request one reset per stale interval. Repeated main-loop polls
            // must not continually enqueue Cancelled and starve fresh gestures.
            if !state.reset_requested {
                state.queue.reset();
                state.reset_requested = true;
            }
            return state.queue.next_delivery();
        }
        state.queue.next_delivery()
    }
    /// Raw diagnostics retain sampling but suppress ordinary queued gestures.
    pub fn raw_only(&self) -> RawInputGuard<'_> {
        if let Ok(mut state) = self.state.lock() {
            state.raw_only = true;
            state.diagnostic_completed = 0;
            state.diagnostic_pressed = 0;
            state.diagnostic_armed = false;
            state.queue.reset();
            state.reset_requested = true;
        }
        RawInputGuard { worker: self }
    }
    /// Fallible diagnostic acquisition for callers migrating to IPC.
    pub fn try_raw_only(&self) -> Option<RawInputGuard<'_>> {
        let mut state = self.state.lock().ok()?;
        state.raw_only = true;
        state.diagnostic_completed = 0;
        state.diagnostic_pressed = 0;
        state.diagnostic_armed = false;
        state.queue.reset();
        state.reset_requested = true;
        Some(RawInputGuard { worker: self })
    }
    pub fn diagnostic_completed(&self) -> u16 {
        self.state.lock().map(|s| s.diagnostic_completed).unwrap_or(0)
    }
    pub fn reset(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.queue.reset();
            state.reset_requested = true;
        }
    }
}

pub struct RawInputGuard<'a> { worker: &'a InputWorker }
impl Drop for RawInputGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut state) = self.worker.state.lock() {
            state.raw_only = false;
            state.queue.reset();
            state.reset_requested = true;
        }
    }
}
