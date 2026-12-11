//! Trusted local backup of a TRNG-generated wallet root. No secret IPC or logging.
use crate::{button_matrix::{Button, ButtonMatrix}, entropy, screen, wallet_crypto};
use zeroize::Zeroizing;
use crate::reset_feedback::{wallet_feedback, WalletStage};

fn gesture(matrix: &RecoveryInput, timer: &ticktimer::Ticktimer) -> Option<Button> {
    // All approvals use the same debounced press/release event source.
    // Discard events from before the currently displayed prompt.
    let visible = timer.elapsed_ms();
    matrix.clear();
    let deadline = visible.saturating_add(120_000);
    while timer.elapsed_ms() < deadline {
        if matrix.stop.load(std::sync::atomic::Ordering::Acquire) { return None; }
        let event = matrix.queue.lock().ok()?.pop_front();
        if let Some((button, began, strict)) = event {
            if began <= visible { continue; }
            if !strict && button == Button::Select { return None; }
            if !strict { continue; }
            return match button {
                Button::UpperLeft | Button::Up | Button::Down => Some(button),
                _ => { continue; },
            };
        }
        timer.sleep_ms(5).ok()?;
    }
    None
}

pub struct Wallet {
    pub entropy: Zeroizing<[u8; 32]>,
    pub address: [u8; 20],
}

pub fn create(
    names: &xous_names::XousNames,
    cid: &mut Option<xous::CID>,
    matrix: &RecoveryInput,
    timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>,
) -> Option<Wallet> {
    wallet_feedback(WalletStage::Start);
    if !screen::wallet_page(display, &["Create wallet?", "SEPOLIA TEST ONLY", "Backup required", "Write backup privately", "UL: yes Hold SEL cancel"])
        || gesture(matrix, timer) != Some(Button::UpperLeft) { return None; }
    wallet_feedback(WalletStage::Generating);
    let mut root = Zeroizing::new([0u8; 32]);
    entropy::fill_wallet_entropy(names, cid, &mut root).ok()?;
    let words = wallet_crypto::mnemonic(&root).ok()?;
    let address = wallet_crypto::address(&words).ok()?;
    // Always clean after attempting to display any secret, even on cancellation.
    let backed_up = (|| {
        let mut page = 0usize;
        let mut visits = 0usize;
        // Bound navigation so a held or repeated key cannot exhaust resources.
        for _ in 0..12 {
            let mut lines = [Zeroizing::new(String::new()), Zeroizing::new(String::new()),
                Zeroizing::new(String::new()), Zeroizing::new(String::new())];
            for (i, word) in words.words().skip(page * 8).take(8).enumerate() {
                use core::fmt::Write;
                write!(&mut *lines[i % 4], "{:02} {:<8} ", page * 8 + i + 1, word).ok()?;
            }
            let header = ["Recovery words 1/3", "Recovery words 2/3", "Recovery words 3/3"][page];
            let footer = match page { 0 => "Down next Hold SEL cancel", 1 => "Up/Down Hold SEL cancel", _ => "UL done Hold SEL cancel" };
            if !screen::wallet_page(display, &[header, &lines[0], &lines[1], &lines[2], &lines[3], footer]) { return None; }
            wallet_feedback(WalletStage::RecoveryPage);
            visits |= 1 << page;
            loop { match gesture(matrix, timer)? {
                Button::Down if page < 2 => { page += 1; break; },
                Button::Up if page > 0 => { page -= 1; break; },
                Button::UpperLeft if visits == 7 && page == 2 => {
                    wallet_feedback(WalletStage::ConfirmBackup);
                    if !screen::wallet_page(display, &["Backup complete?", "All 24 words written?", "Keep them private", "UL: yes Hold SEL cancel"]) { return None; }
                    return (gesture(matrix, timer) == Some(Button::UpperLeft)).then_some(());
                }
                _ => { log::info!("[WALLET-UI] ignored navigation at page={}", page+1); }
            } }
        }
        None
    })().is_some();
    drop(words);
    if backed_up {
        wallet_feedback(WalletStage::BackupAccepted);
        let _ = screen::wallet_page(display, &["Backup successful", "Please wait", "Cleaning for security", "This may take minutes"]);
    }
    wallet_feedback(WalletStage::Cleaning);
    let started = timer.elapsed_ms();
    let cleaned = screen::wallet_clean(display);
    log::info!("[WALLET-UI] cleanup success={} elapsed_ms={}", cleaned, timer.elapsed_ms().saturating_sub(started));
    if !backed_up || !cleaned { return None; }
    Some(Wallet { entropy: root, address })
}

/// Collect three independent local approvals. This does not erase storage.
pub fn confirm_reset(matrix: &RecoveryInput, timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>) -> bool {
    use crate::reset_feedback::{ResetStage, speak_warning, vibrate_warning};
    let stages = [
        (ResetStage::Request, ["Reset wallet? 1/3", "Delete existing wallet?", "SELECT: yes", "UL: cancel"]),
        (ResetStage::BackupWarning, ["Check backup 2/3", "Have all 24 words?", "SELECT: yes", "UL: cancel"]),
        (ResetStage::FinalErase, ["FINAL WARNING 3/3", "Loss without backup", "Hold UL + UR: erase", "Hold SELECT: cancel"]),
    ];
    for (i, (stage, lines)) in stages.into_iter().enumerate() {
        if !screen::recovery_page(display, &lines) { return false; }
        let _ = speak_warning(stage);
        let _ = vibrate_warning(stage);
        if i == 2 { risk_feedback(3); matrix.clear(); }
        let final_stage = i == 2;
        let expected = if final_stage { Button::UpperLeft as u16 | Button::UpperRight as u16 } else { Button::Select as u16 };
        let cancel = if final_stage { Button::Select as u16 } else { Button::UpperLeft as u16 };
        if final_stage {
            if !reset_hold(matrix, timer, expected, cancel, 1000) { return false; }
        } else {
            let visible = timer.elapsed_ms();
            matrix.clear();
            let deadline = visible.saturating_add(120_000);
            let mut accepted = false;
            while timer.elapsed_ms() < deadline {
                if matrix.stop.load(std::sync::atomic::Ordering::Acquire) { break; }
                let event = match matrix.queue.lock() { Ok(mut q) => q.pop_front(), Err(_) => break };
                if let Some((button, began, strict)) = event {
                    if began > visible {
                        if button == Button::UpperLeft || (!strict && button == Button::Select) { break; }
                        if strict && button == Button::Select { accepted = true; break; }
                    }
                }
                if timer.sleep_ms(5).is_err() { break; }
            }
            matrix.clear();
            if !accepted { return false; }
        }
    }
    true
}

// Fresh, exact raw hold after a neutral interval on each displayed stage.
fn reset_hold(input: &RecoveryInput, timer: &ticktimer::Ticktimer, expected: u16, cancel: u16, duration: u64) -> bool {
    let visible = timer.elapsed_ms();
    input.clear();
    let mut armed = false;
    let mut result = false;
    while timer.elapsed_ms().saturating_sub(visible) < 120_000 {
        if input.stop.load(std::sync::atomic::Ordering::Acquire) { break; }
        let Ok(state) = input.signing_sample.lock() else { break; };
        let (sample, raw, since) = *state;
        drop(state);
        let now = timer.elapsed_ms();
        if sample <= visible || now.saturating_sub(sample) > 100 {
            armed = false;
        } else if raw == 0 {
            if sample.saturating_sub(since.max(visible)) >= 40 { armed = true; }
        } else if armed && raw == cancel && since > visible {
            if sample.saturating_sub(since) >= if cancel == Button::Select as u16 { 2000 } else { 40 } { break; }
        } else if armed && raw == expected && since > visible {
            if sample.saturating_sub(since) >= duration { result = true; break; }
        } else if raw & !expected != 0 {
            armed = false;
        }
        if timer.sleep_ms(10).is_err() { break; }
    }
    input.clear();
    result
}

// Dedicated CPU input worker, independent of blocking display refresh.
// Only directional gestures may be buffered across a display update.
pub struct RecoveryInput {
    raw: std::sync::Arc<std::sync::atomic::AtomicU32>,
    signing_sample: std::sync::Arc<std::sync::Mutex<(u64,u16,u64)>>,
    queue: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<(Button,u64,bool)>>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    last_event_ms: std::cell::Cell<u64>,
}
impl RecoveryInput {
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

    fn next(&self,timer:&ticktimer::Ticktimer, visible_since:u64, navigation:bool)->Option<Button> {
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
    fn coalesce(&self, mut selected:usize, count:usize) -> usize {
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
    fn keyboard_event(&self, timer: &ticktimer::Ticktimer, selected: &mut usize, count: usize) -> Option<Button> {
        use std::sync::atomic::Ordering;
        loop {
            if self.stop.load(Ordering::Acquire) { return None; }
            let event = self.queue.lock().unwrap().pop_front();
            if let Some((button, began, strict)) = event {
                let directional = matches!(button, Button::Up | Button::Down | Button::Left | Button::Right);
                if strict { continue; }
                self.last_event_ms.set(began);
                if directional {
                    *selected = self.coalesce(keyboard_move(*selected,count,button),count);
                }
                return Some(button);
            }
            timer.sleep_ms(5).ok()?;
        }
    }
    fn clear(&self) { self.queue.lock().unwrap().clear(); }
    
}
impl Drop for RecoveryInput {
    fn drop(&mut self) {
        self.stop.store(true,std::sync::atomic::Ordering::Release);
        if let Some(worker)=self.worker.take() { let _=worker.join(); }
    }
}

fn confirm_quit(input: &RecoveryInput, timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>) -> Option<bool> {
    input.clear();
    if !screen::recovery_page(display, &["Quit restoration?", "Entered words will be lost", "UL: quit  UR: resume"]) { return None; }
    let visible = timer.elapsed_ms();
    input.clear();
    loop {
        match input.next(timer,visible,false)? {
            Button::UpperLeft => return Some(true),
            Button::LowerLeft | Button::UpperRight => return Some(false),
            _ => {}
        }
    }
}

/// Local dictionary selection. No mnemonic material crosses USB.
pub fn restore(matrix: &RecoveryInput, timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>) -> Option<Zeroizing<[u8;32]>> {
    let input = matrix;
    log::info!("[WALLET-UI] input session begin");
    input.clear();
    let result = (|| {
        let dictionary = bip39::Language::English.word_list();
        let mut indices = Zeroizing::new([0u16;24]);
        let mut index = 0usize;
        let mut prefix = Zeroizing::new(String::with_capacity(8));
        let mut selected = 0usize;
        let mut shown = Zeroizing::new(String::with_capacity(16));
        let mut rows = keyboard_rows(b"",0);
        let mut report = timer.elapsed_ms();
        let mut heading = String::with_capacity(24);
        use zeroize::Zeroize;
        loop {
            if index == 24 {
                let mut phrase = Zeroizing::new(String::with_capacity(216));
                for (i, &word) in indices.iter().enumerate() {
                    if i != 0 { phrase.push(' '); }
                    phrase.push_str(dictionary[word as usize]);
                }
                if !screen::recovery_page(display, &["Restoring wallet", "[#---------] 1/4", "Checking recovery words"]) { return None; }
                let root = wallet_crypto::restore_entropy(&phrase);
                drop(phrase);
                let lines = if root.is_ok() { ["Recovery checksum OK", "UL: restore  UR: edit", "Hold SELECT: cancel"] }
                    else { ["Checksum incorrect", "UR: edit last word", "Hold SELECT: cancel"] };
                input.clear();
                if !screen::recovery_page(display, &lines) { return None; }
                match input.next(timer,timer.elapsed_ms(),false)? {
                    Button::UpperLeft if root.is_ok() => return root.ok(),
                    Button::UpperRight => { index -= 1; prefix.zeroize(); selected = 0; },
                    Button::Select => if confirm_quit(input,timer,display)? { return None; },
                    _ => {}
                }
                input.clear();
                continue;
            }
            use core::fmt::Write;
            heading.clear();
            let _ = write!(heading, "Restore word {:02}/24", index+1);
            if timer.elapsed_ms().saturating_sub(report) >= 30000 {
                log::info!("[RESTORE] session active");
                report = timer.elapsed_ms();
            }
            let first = dictionary.partition_point(|word| *word < prefix.as_str());
            let mut keys = Zeroizing::new([0u8;27]);
            let mut count = 0;
            let mut matches = 0;
            for word in dictionary[first..].iter().take_while(|w| w.starts_with(prefix.as_str())) {
                matches += 1;
                let key = word.as_bytes().get(prefix.len()).copied().unwrap_or(b'*');
                if !keys[..count].contains(&key) { keys[count]=key; count+=1; }
            }
            if count == 0 { return None; }
            if matches == 1 { keys[0]=b'*'; count=1; }
            selected %= count;
            shown.zeroize();
            if matches == 1 { shown.push_str(dictionary[first]); }
            else { shown.push_str(&prefix); shown.push('_'); }
            fill_keyboard_rows(&mut rows,&keys[..count],selected);
            let unique_page = matches == 1;

            if unique_page {
                if !screen::recovery_page(display, &[&heading, &shown, "UL: accept word", "UR back Hold SEL cancel"]) { return None; }
            } else if !screen::recovery_page(display, &[&heading, &shown, &rows[0], &rows[1], &rows[2], "UL OK UR back Hold SEL"]) { return None; }
            match input.keyboard_event(timer,&mut selected,count)? {
                Button::Up | Button::Down | Button::Left | Button::Right => {},
                Button::UpperLeft if unique_page || keys[selected] == b'*' => {
                    let chosen = if matches == 1 { first } else { dictionary.binary_search(&prefix.as_str()).ok()? };
                    indices[index]=chosen as u16;
                    index+=1; prefix.zeroize(); selected=0;
                },
                Button::UpperLeft => {
                    prefix.push(keys[selected] as char);
                    selected=0;
                    },
                Button::UpperRight => {
                    if !prefix.is_empty() {
                        let last = prefix.len()-1;
                        // Clear the removed ASCII byte before shortening the string.
                        prefix.replace_range(last.., " ");
                        prefix.truncate(last);
                    } else if index > 0 { index -= 1; indices[index] = 0; }
                    }
                Button::Select => {
                    if confirm_quit(input,timer,display)? { return None; }
                    input.clear();
                    },
                _ => {}
            }
        }
    })();
    input.clear();
    let _ = if result.is_some() {
        screen::recovery_page(display, &["Restoring wallet", "[###-------] 2/4", "Cleaning for security", "Please wait"])
    } else {
        screen::recovery_page(display, &["Please wait", "Cleaning for security"])
    };
    let cleaned = screen::wallet_clean(display);
    log::info!("[RESTORE] entry completed={} cleanup success={}", result.is_some(), cleaned);
    if cleaned { result } else { None }
}

fn keyboard_move(selected: usize, count: usize, direction: Button) -> usize {
                    if count <= 1 { return 0; }
                    if count <= 9 {
                        return match direction {
                            Button::Left | Button::Up => (selected + count - 1) % count,
                            Button::Right | Button::Down => (selected + 1) % count,
                            _ => selected,
                        };
                    }
                    let row = selected / 9;
                    let col = selected % 9;
                    let row_start = row * 9;
                    let row_len = (count - row_start).min(9);
                    match direction {
                        Button::Left => row_start + (col + row_len - 1) % row_len,
                        Button::Right => row_start + (col + 1) % row_len,
                        Button::Up | Button::Down => {
                            let height = (count + 8) / 9;
                            let mut target = row;
                            loop {
                                target = if direction == Button::Up { (target + height - 1) % height } else { (target + 1) % height };
                                if target * 9 + col < count { break target * 9 + col; }
                            }
                        }
                        _ => selected,
                    }
}

// Shared keyboard renderer; recovery supplies only valid next letters.
fn keyboard_rows(keys: &[u8], selected: usize) -> [Zeroizing<String>;3] {
    let mut rows = [Zeroizing::new(String::with_capacity(27)), Zeroizing::new(String::with_capacity(27)), Zeroizing::new(String::with_capacity(27))];
    fill_keyboard_rows(&mut rows,keys,selected);
    rows
}
fn fill_keyboard_rows(rows: &mut [Zeroizing<String>;3], keys: &[u8], selected: usize) {
    use zeroize::Zeroize;
    for row in rows.iter_mut() { row.zeroize(); }
    for (i,&key) in keys.iter().enumerate() {
        rows[i/9].push(if i == selected {'['} else {' '});
        rows[i/9].push(key as char);
        rows[i/9].push(if i == selected {']'} else {' '});
    }
}

pub fn keyboard_test(matrix: &RecoveryInput, timer: &ticktimer::Ticktimer, display: &mut Option<screen::Screen>) -> bool {
    let input = matrix;
    input.clear();
    let result = (|| {
    let mut selected = 0;
    let mut events = 0;
    loop {
        let rows = keyboard_rows(b"abcdefghijklmnopqrstuvwxyz*",selected);
        let start = timer.elapsed_ms();
        if !screen::recovery_page(display, &["Keyboard test", &rows[0], &rows[1], &rows[2], "Hold SELECT: exit"]) { return false; }
        let finished = timer.elapsed_ms();
        log::info!("[KEYBOARD] event_batches={} present_ms={} press_to_visible_ms={}", events, finished.saturating_sub(start), if events == 0 { 0 } else { finished.saturating_sub(input.last_event_ms.get()) });
        match input.keyboard_event(timer,&mut selected,27) {
            Some(Button::Select) => return true,
            Some(_) => { events += 1; },
            None => return false,
        }
    }
    })();
    input.clear();
    let started = timer.elapsed_ms();
    let cleaned = screen::wallet_clean(display);
    log::info!("[KEYBOARD] secure cleanup success={} elapsed_ms={}", cleaned, timer.elapsed_ms().saturating_sub(started));
    result && cleaned
}

#[cfg(test)]
mod keyboard_tests {
    use super::*;
    #[test]
    fn short_predictive_rows_wrap_in_all_directions() {
        for count in 2..=9 {
            assert_eq!(keyboard_move(0,count,Button::Left),count-1);
            assert_eq!(keyboard_move(0,count,Button::Up),count-1);
            assert_eq!(keyboard_move(count-1,count,Button::Right),0);
            assert_eq!(keyboard_move(count-1,count,Button::Down),0);
        }
    }
    #[test]
    fn every_direction_wraps_and_stays_in_bounds() {
        for count in 1..=27 {
            for pos in 0..count {
                for (a,b) in [(Button::Left,Button::Right),(Button::Right,Button::Left),(Button::Up,Button::Down),(Button::Down,Button::Up)] {
                    let next=keyboard_move(pos,count,a);
                    assert!(next<count);
                    assert_eq!(keyboard_move(next,count,b),pos);
                }
            }
        }
    }
}

 /// Separate signing policy; never consume queued navigation events for authorization.
 pub fn authorize_signing(input: &RecoveryInput, timer: &ticktimer::Ticktimer,
     display: &mut Option<screen::Screen>, stage:u8,total:u8) -> bool {
     use crate::reset_feedback::{signing_haptic, SigningStage};
     let result=(|| -> Option<bool> {
         if !screen::signing_hold(display,0,stage,total) { return None; }
         let visible=timer.elapsed_ms();
         input.clear();
         let mut armed=false;
         let mut holding=false;
         let mut shown=0u64;
         let mut last_raw=u16::MAX;
         let chord=Button::UpperLeft as u16 | Button::UpperRight as u16;
         if ButtonMatrix::ambiguous(chord) { return None; }
         while timer.elapsed_ms().saturating_sub(visible)<120_000 {
             if input.stop.load(std::sync::atomic::Ordering::Acquire) { return None; }
             let (sample,raw,since)=*input.signing_sample.lock().ok()?;
             let now=timer.elapsed_ms();
             input.clear();
             if raw!=last_raw { log::debug!("[SIGN-HOLD] raw={:#05x} expected={:#05x}",raw,chord); last_raw=raw; }
             if sample<=visible || now.saturating_sub(sample)>100 {
                 armed=false; holding=false;
             } else if raw==Button::Select as u16 && since>visible && sample.saturating_sub(since)>=2000 {
                 return Some(false);
             } else if raw==0 {
                 holding=false;
                 if sample.saturating_sub(since.max(visible))>=40 { armed=true; }
             } else if armed && raw==chord && since>visible {
                 if !holding { signing_haptic(SigningStage::HoldStarted); holding=true; }
                 if sample.saturating_sub(since)>=1000 {
                     signing_haptic(SigningStage::Authorized);
                     return Some(true);
                 }
             } else if holding || raw & !chord != 0 {
                 armed=false; holding=false;
             }
             let progress=if holding && raw==chord {sample.saturating_sub(since).min(1000)/250} else {0};
             if progress!=shown { if !screen::signing_hold(display,progress as u32,stage,total) {return None;} shown=progress; }
             timer.sleep_ms(10).ok()?;
         }
         None
     })().unwrap_or(false);
     input.clear();
     if !result { signing_haptic(SigningStage::Cancelled); }
     result
 }

 // Review the exact immutable transaction that will be signed.
 pub fn review_transfer(tx: &crate::transaction::Transfer, input: &RecoveryInput,
     timer: &ticktimer::Ticktimer, display: &mut Option<screen::Screen>) -> bool {
     fn eth(n:u128)->String {
         let mut s=format!("{}.{:018}",n/1_000_000_000_000_000_000,n%1_000_000_000_000_000_000);
         while s.ends_with('0') { s.pop(); }
         if s.ends_with('.') { s.pop(); }
         s
     }
     let Some(fee)=tx.maximum_fee() else { return false; };
     let chain=format!("Chain ID: {}",tx.chain_id);
     let network=match tx.chain_id {1=>"Ethereum Mainnet",11155111=>"Ethereum Sepolia",_=>"Custom EVM network"};
     let unit=if matches!(tx.chain_id,1|11155111) {"ETH"} else {"native units"};
     let known=tx.chain_id==11155111 && tx.to==crate::transaction::SEPOLIA_USDC;
     let approval=tx.approval.as_ref();
     let unlimited=approval.map(|a|a.unlimited()).unwrap_or(false);
     let amount=if let Some(a)=approval { if unlimited {"UNLIMITED".into()} else if known && a.amount[..16]==[0;16] {let n=u128::from_be_bytes(a.amount[16..].try_into().unwrap());format!("{}.{:06} USDC",n/1_000_000,n%1_000_000)} else { let mut s=String::from("0x"); use core::fmt::Write; for b in a.amount {let _=write!(s,"{:02x}",b);} s } } else {match &tx.token {Some(t) if known=>format!("{}.{:06} USDC",t.amount/1_000_000,t.amount%1_000_000),Some(t)=>format!("{} raw units",t.amount),None=>eth(tx.value)}};
     let last_page=if tx.swap.is_some(){6}else if approval.is_some(){4}else if tx.token.is_some(){3}else{2};
     let fee=eth(fee);
     let address=wallet_crypto::checksum_address(&approval.map(|a|a.spender).or_else(||tx.token.as_ref().map(|t|t.recipient)).unwrap_or(tx.to));
     let Ok(address)=core::str::from_utf8(&address) else { return false; };
     let nonce=format!("Nonce: {}",tx.nonce);
     let mut page=0usize;
     input.clear();
     loop {
         let visible=timer.elapsed_ms();
         if let Some(s)=&tx.swap {
             let weth:[u8;20]=[0xff,0xf9,0x97,0x67,0x82,0xd4,0x6c,0xc0,0x56,0x30,0xd1,0xf6,0xeb,0xab,0x18,0xb2,0x32,0x4d,0x6b,0x14];
             let token_amount=|token:[u8;20],n:u128|->String {
                 if token==crate::transaction::SEPOLIA_USDC {format!("{}.{:06} USDC",n/1_000_000,n%1_000_000)}
                 else if token==weth {format!("{} WETH",eth(n))}
                 else {format!("{} raw units",n)}
             };
             let mut owned=Vec::<String>::new();
             match page {
                 0=>{owned.push("Swap input".into());owned.push(network.into());owned.push(chain.clone());owned.push(token_amount(s.token_in,s.amount_in));},
                 1=>{owned.push("Minimum received".into());owned.push(token_amount(s.token_out,s.minimum_out));owned.push(format!("Pool fee: {} ppm",s.fee));},
                 2|3|4|5=>{
                     let (label,target)=match page {2=>("Input token",s.token_in),3=>("Output token",s.token_out),4=>("Recipient",s.recipient),_=>("Uniswap V3 router",tx.to)};
                     owned.push(label.into());
                     if page==2||page==3 {owned.push(if target==crate::transaction::SEPOLIA_USDC {"Issuer-listed USDC"}else if target==weth {"Known WETH"}else{"UNVERIFIED TOKEN"}.into());}
                     let addr=wallet_crypto::checksum_address(&target);
                     let Ok(addr)=core::str::from_utf8(&addr)else{return false;};
                     owned.push(addr.into());
                 },
                 6=>{owned.push("Maximum network fee".into());owned.push(format!("{} ETH",fee));owned.push(nonce.clone());},
                 _=>return false,
             }
             let mut lines=Vec::new();
             for line in &owned {for chunk in line.as_bytes().chunks(21){let Ok(s)=core::str::from_utf8(chunk)else{return false;};lines.push(s);}}
             if !screen::signing_page(display,&lines,"UL prev UR next / SEL hold"){return false;}
         } else if page==2 {
             if approval.is_some(){let mut lines=vec!["Spender address"];for chunk in address.as_bytes().chunks(21){let Ok(s)=core::str::from_utf8(chunk)else{return false;};lines.push(s);}if !screen::signing_page(display,&lines,"UL prev UR next / SEL hold"){return false;}}else if !screen::signing_address(display,address) {return false;}
         } else if page==4 {
             let lines=if unlimited {vec!["UNLIMITED APPROVAL","Current and future tokens","May be spent by spender","Two holds required"]}else{vec!["Spending permission","Not a token transfer","Verify spender and amount"]};
             if !screen::signing_page(display,&lines,"UL prev UR next / SEL hold"){return false;}
         } else if page==3 {
             let contract=wallet_crypto::checksum_address(&tx.to);
             let Ok(contract)=core::str::from_utf8(&contract) else{return false;};
             let mut lines=vec!["Token contract",if known {"Issuer-listed USDC"}else{"UNVERIFIED TOKEN"}];
             for chunk in contract.as_bytes().chunks(21){let Ok(s)=core::str::from_utf8(chunk)else{return false;};lines.push(s);}
             if !screen::signing_page(display,&lines,"UL prev UR next / SEL hold"){return false;}
         } else {
             let (title,value)=if page==0 {(if approval.is_some() {"Approve allowance"}else{"Send"},amount.as_str())} else {("Maximum network fee",fee.as_str())};
             let mut lines=vec![title,network,chain.as_str()];
             for chunk in value.as_bytes().chunks(22) {
                 let Ok(line)=core::str::from_utf8(chunk) else {return false;};
                 lines.push(line);
             }
             if page==1 || (tx.token.is_none() && approval.is_none()){lines.push(unit);}
             if page==1 { lines.push(nonce.as_str()); }
             if !screen::signing_page(display,&lines,"UL prev UR next / SEL hold") {return false;}
         }
         // Risk feedback completes before accepting a fresh navigation gesture.
         let risk = if approval.is_some() && page == 4 { if unlimited {3} else {2} }
             else if tx.swap.is_none() && page == 3 && !known {2}
             else if let Some(s) = &tx.swap {
                 let token = match page {2 => Some(s.token_in), 3 => Some(s.token_out), _ => None};
                 if token.map_or(false, |t| t != crate::transaction::SEPOLIA_USDC && t != [0xff,0xf9,0x97,0x67,0x82,0xd4,0x6c,0xc0,0x56,0x30,0xd1,0xf6,0xeb,0xab,0x18,0xb2,0x32,0x4d,0x6b,0x14]) {2} else {0}
             } else {0};
         if risk != 0 { risk_feedback(risk); input.clear(); }
         let visible = timer.elapsed_ms();
         let deadline=visible.saturating_add(120000);
         loop {
             if timer.elapsed_ms()>=deadline || input.stop.load(std::sync::atomic::Ordering::Acquire) {return false;}
             let event=input.queue.lock().unwrap().pop_front();
             match event {
                 Some((Button::Select,began,false)) if began>visible => return false,
                 Some((button,began,false)) if began>=visible => match button {
                     Button::Right|Button::UpperRight => {
                         if page==last_page {return authorize_repeated(input,timer,display,unlimited);}
                         page+=1;break;
                     },
                     Button::Left|Button::UpperLeft => {
                         if page>0 {page-=1;break;}
                     },
                     _=>{}
                 },
                 _=>{}
             }
             if timer.sleep_ms(5).is_err(){return false;}
         }
     }
 }

// Each stage requires a fresh neutral sample after its screen is visible.
// A continuous hold cannot authorize the second stage.
pub fn authorize_repeated(input:&RecoveryInput,timer:&ticktimer::Ticktimer,display:&mut Option<screen::Screen>,unlimited:bool)->bool {
    let total=if unlimited {2}else{1};
    for stage in 1..=total {
        if !authorize_signing(input,timer,display,stage,total){return false;}
    }
    true
}


// Only called during synchronous trusted review, never inside hold timing.
// Main loop excludes outstanding peripheral jobs before entering review.
fn risk_feedback(count: usize) {
    if !matches!(option_env!("BAOBAB_EXPERIMENTAL_HAPTIC"), Some("1")) { return; }
    let mut trace = String::new();
    let mut driver = crate::haptic_driver::Haptic::new();
    for i in 0..count.min(3) {
        if i != 0 { std::thread::sleep(std::time::Duration::from_millis(250)); }
        if let Err(error) = driver.pulse(127, 200, &mut trace) {
            log::warn!("[HAPTIC] risk feedback failed: {:?}", error);
            break;
        }
    }
    log::info!("[HAPTIC] risk feedback requested pulses={}", count);
}
