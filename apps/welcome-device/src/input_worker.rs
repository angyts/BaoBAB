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
}
pub struct InputWorker {
    state: Arc<Mutex<State>>,
}
impl InputWorker {
    pub fn start() -> Self {
        let state = Arc::new(Mutex::new(State {
            raw: 0x200, sampled_at: None, queue: InputQueue::new(), reset_requested: true,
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
                    if state.reset_requested {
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
        if state.sampled_at.map_or(true, |at| now.saturating_sub(at) > 100) {
            state.queue.reset();
            state.reset_requested = true;
            return state.queue.next_delivery();
        }
        state.queue.next_delivery()
    }
    pub fn reset(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.queue.reset();
            state.reset_requested = true;
        }
    }
}
