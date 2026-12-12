//! Single physical input worker and event acquisition.
use crate::button_matrix::{Button, ButtonMatrix};

// Dedicated BIO input worker, independent of blocking display refresh.
// Only directional gestures may be buffered across a display update.
pub struct PhysicalInput {
    raw: std::sync::Arc<std::sync::atomic::AtomicU32>,
    signing_sample: std::sync::Arc<std::sync::Mutex<(u64,u16,u64)>>,
    queue: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<(Button,u64,bool)>>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    last_event_ms: std::cell::Cell<u64>,
}
impl PhysicalInput {
    pub fn new() -> Self {
        use std::sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}};
        let queue = Arc::new(Mutex::new(std::collections::VecDeque::with_capacity(32)));
        let stop = Arc::new(AtomicBool::new(false));
        let raw = Arc::new(std::sync::atomic::AtomicU32::new(u32::MAX));
        let sample = raw.clone();
        let signing_sample = Arc::new(Mutex::new((0u64, u16::MAX, 0u64)));
        let signing_worker = signing_sample.clone();
        let q = queue.clone(); let s = stop.clone();
        let worker = std::thread::spawn(move || {
            let Ok(timer) = ticktimer::Ticktimer::new() else { s.store(true,Ordering::Release); return; };
            let Some(mut matrix) = crate::bio_matrix::BioMatrix::new() else {
                log::error!("[BIO-BUTTONS] initialization failed");
                s.store(true,Ordering::Release);
                return;
            };
            log::info!("[BIO-BUTTONS] scanner active");
            // Independent timestamp-based debounce, following QMK deferred per-key
            // and Zephyr asymmetric press/release timing. No external dependency.
            let mut repeat_at = [0u64; 9];
            let mut select_fired = false;
            let mut candidate = 0u16;
            let mut stable_mask = 0u16;
            let mut changed_at = [timer.elapsed_ms(); 10];
            let mut release_since = timer.elapsed_ms();
            let mut armed = false;
            let mut pressed = 0;
            let mut began = 0;
            let mut scans = 0u32;
            let mut rejected = 0u32;
            let mut emitted = 0u32;
            let mut report = timer.elapsed_ms();
            while !s.load(Ordering::Acquire) {
                let Some(raw) = matrix.scan(&timer) else {
                    log::error!("[BIO-BUTTONS] scan failed");
                    break;
                };
                sample.store(raw as u32,Ordering::Release);
                { let mut state=signing_worker.lock().unwrap(); let now=timer.elapsed_ms(); if state.1!=raw || now.saturating_sub(state.0)>100 { state.2=now; } state.0=now; state.1=raw; }
                scans = scans.saturating_add(1);
                if timer.elapsed_ms().saturating_sub(report) >= 5000 {
                    log::debug!("[BIO-BUTTONS] worker alive scans={} interval_ms={}", scans, timer.elapsed_ms().saturating_sub(report));
                    log::debug!("[BIO-BUTTONS] interval rejected_samples={} emitted={}", rejected, emitted);
                    rejected=0; emitted=0;
                    scans = 0; report = timer.elapsed_ms();
                }
                let now = timer.elapsed_ms();
                let mut changed = false;
                let old_stable = stable_mask;
                for bit in 0..10 {
                    let mask = 1u16 << bit;
                    if (candidate ^ raw) & mask != 0 {
                        candidate ^= mask;
                        changed_at[bit] = now;
                    }
                    let delay = if candidate & mask != 0 { 10 } else { 20 };
                    if (stable_mask ^ candidate) & mask != 0 && now.saturating_sub(changed_at[bit]) >= delay {
                        stable_mask ^= mask;
                        changed = true;
                    }
                }
                // One cancel request per debounced centre-button hold.
                let select = Button::Select as u16;
                if stable_mask & select == 0 { select_fired = false; }
                if !select_fired && stable_mask & select != 0 && raw & select != 0
                    && !ButtonMatrix::ambiguous(raw)
                    && now.saturating_sub(changed_at[3]) >= 2000 {
                    let mut queue = q.lock().unwrap();
                    if queue.len() < 32 {
                        queue.push_back((Button::Select, changed_at[3], false));
                        select_fired = true;
                    }
                }
                // Conventional key-down events with directional auto-repeat.
                // Security prompts consume only the separate strict gesture stream.
                if ButtonMatrix::ambiguous(raw) {
                    repeat_at = [0; 9];
                } else {
                    let rising = stable_mask & !old_stable & raw;
                    for button in crate::button_matrix::BUTTONS {
                        if button == Button::Select { continue; }
                        let mask = button as u16;
                        let bit = mask.trailing_zeros() as usize;
                        let directional = mask & 0x17 != 0;
                        if raw & mask == 0 || stable_mask & mask == 0 {
                            repeat_at[bit] = 0;
                            continue;
                        }
                        let down = rising & mask != 0;
                        let repeat = directional && repeat_at[bit] != 0 && now >= repeat_at[bit];
                        if down || repeat {
                            let mut q = q.lock().unwrap();
                            if q.len() < 32 { q.push_back((button,now,false)); }
                            else { q.clear(); log::warn!("[KEYBOARD] input queue overflow"); }
                            repeat_at[bit] = now.saturating_add(if down {350} else {120});
                        }
                    }
                }
                // Never turn a multi-contact gesture into an approval.
                // Require a clean release before rearming after ambiguity.
                if raw != 0 { release_since = now; }
                if ButtonMatrix::ambiguous(raw) || raw.count_ones()>1 || (pressed!=0 && raw!=0 && raw!=pressed) {
                    rejected+=1;
                    armed=false; pressed=0;
                } else if raw == 0 && stable_mask == 0 && now.saturating_sub(release_since) >= 20 {
                    if armed && pressed!=0 {
                        if let Some(button)=crate::button_matrix::BUTTONS.into_iter().find(|b| *b as u16==pressed) {
                            let mut q=q.lock().unwrap();
                            if q.len()<32 { q.push_back((button,began,true)); emitted+=1; }
                            else { q.clear(); log::warn!("[KEYBOARD] input queue overflow; pending events discarded"); }
                        }
                    }
                    armed=true; pressed=0;
                } else if armed && changed && stable_mask != 0 && stable_mask == raw && raw.count_ones()==1 && pressed==0 {
                    pressed=stable_mask; began=changed_at[raw.trailing_zeros() as usize];
                }
                if timer.sleep_ms(1).is_err() { break; }
            }
            s.store(true,Ordering::Release);
        });
        Self { raw, signing_sample, queue, stop, worker:Some(worker), last_event_ms: std::cell::Cell::new(0) }
    }
    pub fn scan_raw(&self) -> Option<u16> {
        use std::sync::atomic::Ordering;
        if self.stop.load(Ordering::Acquire) { return None; }
        let raw=self.raw.load(Ordering::Acquire);
        if raw>1023 { None } else { Some(raw as u16) }
    }
    // Nonblocking foreground consumer. Only fresh, completed single-key
    // gestures are accepted; never consume signing authorization here.
    pub fn foreground_button(&self, visible_since: u64) -> Option<Button> {
        use std::sync::atomic::Ordering;
        if self.stop.load(Ordering::Acquire) { return None; }
        let mut queue = self.queue.lock().ok()?;
        while let Some((button, began, strict)) = queue.pop_front() {
            if strict && began > visible_since { return Some(button); }
        }
        None
    }

    pub fn clear_foreground_input(&self) { self.clear(); }

    pub(crate) fn next(&self,timer:&ticktimer::Ticktimer, visible_since:u64, navigation:bool)->Option<Button> {
        use std::sync::atomic::Ordering;
        loop {
            if self.stop.load(Ordering::Acquire) { return None; }
            let event=self.queue.lock().unwrap().pop_front();
            if let Some((button,began,strict))=event {
                let directional=matches!(button,Button::Up|Button::Down|Button::Left|Button::Right);
                if (strict && (began>visible_since || (navigation && directional))) || (!strict && button == Button::Select && began>visible_since) { self.last_event_ms.set(began); return Some(button); }
                log::debug!("[INPUT] stale action discarded");
            } else { timer.sleep_ms(5).ok()?; }
        }
    }
    // Consume only consecutive navigation events. Never cross an action boundary.
    fn coalesce(&self, mut selected:usize, count:usize, keyboard_move: impl Fn(usize, usize, Button) -> usize) -> usize {
        let mut queue=self.queue.lock().unwrap();
        while let Some(&(button,began,strict))=queue.front() {
            if !matches!(button,Button::Up|Button::Down|Button::Left|Button::Right) { break; }
            queue.pop_front();
            if strict { continue; }
            selected=keyboard_move(selected,count,button);
            self.last_event_ms.set(began);
        }
        selected
    }
    // Shared keyboard event loop: consume navigation exactly as the benchmark does.
    // Text-entry actions are FIFO ordered; final approvals use next() separately.
    pub(crate) fn keyboard_event(&self, timer: &ticktimer::Ticktimer, selected: &mut usize, count: usize, keyboard_move: impl Fn(usize, usize, Button) -> usize) -> Option<Button> {
        use std::sync::atomic::Ordering;
        loop {
            if self.stop.load(Ordering::Acquire) { return None; }
            let event = self.queue.lock().unwrap().pop_front();
            if let Some((button, began, strict)) = event {
                let directional = matches!(button, Button::Up | Button::Down | Button::Left | Button::Right);
                if strict { continue; }
                self.last_event_ms.set(began);
                if directional {
                    *selected = self.coalesce(keyboard_move(*selected,count,button),count,keyboard_move);
                }
                return Some(button);
            }
            timer.sleep_ms(5).ok()?;
        }
    }
    pub(crate) fn stopped(&self) -> bool {
        self.stop.load(std::sync::atomic::Ordering::Acquire)
    }

    pub(crate) fn pop_event(&self) -> Result<Option<(Button, u64, bool)>, ()> {
        self.queue.lock().map(|mut queue| queue.pop_front()).map_err(|_| ())
    }

    pub(crate) fn raw_sample(&self) -> Option<(u64, u16, u64)> {
        self.signing_sample.lock().ok().map(|sample| *sample)
    }

    pub(crate) fn last_event_ms(&self) -> u64 {
        self.last_event_ms.get()
    }

    pub(crate) fn clear(&self) { self.queue.lock().unwrap().clear(); }
    
}
impl Drop for PhysicalInput {
    fn drop(&mut self) {
        self.stop.store(true,std::sync::atomic::Ordering::Release);
        if let Some(worker)=self.worker.take() { let _=worker.join(); }
    }
}

