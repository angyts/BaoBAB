//! Trusted local backup of a TRNG-generated wallet root. No secret IPC or logging.
use crate::{button_matrix::{Button, ButtonMatrix, Debouncer}, entropy, screen, wallet_crypto};
use zeroize::Zeroizing;
use crate::reset_feedback::{wallet_feedback, WalletStage};

fn gesture(matrix: &ButtonMatrix, timer: &ticktimer::Ticktimer) -> Option<Button> {
    let start = timer.elapsed_ms();
    let mut debounce = Debouncer::new();
    debounce.cancel(start);
    let mut armed = false;
    let mut pressed = 0;
    while timer.elapsed_ms().saturating_sub(start) < 120_000 {
        let raw = matrix.scan_raw(timer);
        let now = timer.elapsed_ms();
        if ButtonMatrix::ambiguous(raw) || raw.count_ones() > 1
            || (pressed != 0 && raw != 0 && raw != pressed) {
            return None;
        }
        if let Some(stable) = debounce.update(raw, now) {
            if stable == 0 {
                if armed && pressed != 0 {
                    return match pressed {
                        x if x == Button::UpperLeft as u16 => Some(Button::UpperLeft),
                        x if x == Button::UpperRight as u16 => Some(Button::UpperRight),
                        x if x == Button::Up as u16 => Some(Button::Up),
                        x if x == Button::Down as u16 => Some(Button::Down),
                        _ => None,
                    };
                }
                armed = true;
            } else if armed {
                pressed = stable;
            }
        }
        timer.sleep_ms(10).ok()?;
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
    matrix: &ButtonMatrix,
    timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>,
) -> Option<Wallet> {
    wallet_feedback(WalletStage::Start);
    if !screen::wallet_page(display, &["Create wallet?", "SEPOLIA TEST ONLY", "Backup required", "Write backup privately", "UL: yes  UR: cancel"])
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
            let footer = match page { 0 => "Down: next UR: cancel", 1 => "Up/Down  UR: cancel", _ => "Up  UL: done UR: cancel" };
            if !screen::wallet_page(display, &[header, &lines[0], &lines[1], &lines[2], &lines[3], footer]) { return None; }
            wallet_feedback(WalletStage::RecoveryPage);
            visits |= 1 << page;
            loop { match gesture(matrix, timer)? {
                Button::Down if page < 2 => { page += 1; break; },
                Button::Up if page > 0 => { page -= 1; break; },
                Button::UpperLeft if visits == 7 && page == 2 => {
                    wallet_feedback(WalletStage::ConfirmBackup);
                    if !screen::wallet_page(display, &["Backup complete?", "All 24 words written?", "Keep them private", "UL: yes  UR: cancel"]) { return None; }
                    return (gesture(matrix, timer) == Some(Button::UpperLeft)).then_some(());
                }
                Button::UpperRight => return None,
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
pub fn confirm_reset(matrix: &ButtonMatrix, timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>) -> bool {
    use crate::reset_feedback::{ResetStage, speak_warning, vibrate_warning};
    let stages = [
        (ResetStage::Request, ["Reset wallet? 1/3", "Delete existing wallet?", "UL: yes  UR: cancel"]),
        (ResetStage::BackupWarning, ["Check backup 2/3", "Have all 24 words?", "UL: yes  UR: cancel"]),
        (ResetStage::FinalErase, ["FINAL WARNING 3/3", "Loss without backup", "UL: erase UR: cancel"]),
    ];
    for (stage, lines) in stages {
        if !screen::wallet_page(display, &lines) { return false; }
        // Experimental visual-only confirmation; feedback is still a placeholder.
        let _ = speak_warning(stage);
        let _ = vibrate_warning(stage);
        if gesture(matrix, timer) != Some(Button::UpperLeft) { return false; }
    }
    true
}

/// Local dictionary selection. No mnemonic material crosses USB.
/// Up/down select a valid next letter; UL accepts it; UR cancels.
/// The selected prefix is wiped on every word and on exit.
pub fn restore(matrix: &ButtonMatrix, timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>) -> Option<Zeroizing<[u8;32]>> {
    let result = (|| {
        let dictionary = bip39::Language::English.word_list();
        let mut phrase = Zeroizing::new(String::with_capacity(216));
        for index in 0..24 {
            log::info!("[RESTORE] entering word {}/24", index+1);
            let mut prefix = Zeroizing::new(String::with_capacity(8));
            let mut selected = 0usize;
            loop {
                let mut candidates = [0u8;27];
                let mut count = 0usize;
                let mut matches = 0usize;
                let mut unique = "";
                for &word in dictionary.iter().filter(|w| w.starts_with(prefix.as_str())) {
                    matches += 1; unique = word;
                    let next = word.as_bytes().get(prefix.len()).copied().unwrap_or(0);
                    if !candidates[..count].contains(&next) {
                        candidates[count] = next; count += 1;
                    }
                }
                if count == 0 { return None; }
                let heading = format!("Restore word {:02}/24", index+1);
                if matches == 1 {
                    if !screen::recovery_page(display, &[&heading, unique, "UL: accept UR: cancel"]) { return None; }
                    if gesture(matrix,timer).or_else(|| { log::warn!("[RESTORE] gesture timeout or ambiguous input"); None })? != Button::UpperLeft { return None; }
                    if index != 0 { phrase.push(' '); }
                    phrase.push_str(unique);
                    break;
                }
                selected %= count;
                let next = candidates[selected];
                let mut shown = Zeroizing::new(String::with_capacity(16));
                shown.push_str(&prefix);
                if next == 0 { shown.push_str(" [END]"); } else { shown.push(next as char); }
                if !screen::recovery_page(display, &[&heading, &shown, "Up/Down: letter", "UL: select UR: cancel"]) { return None; }
                match gesture(matrix,timer).or_else(|| { log::warn!("[RESTORE] gesture timeout or ambiguous input"); None })? {
                    Button::Up => selected = (selected+count-1)%count,
                    Button::Down => selected = (selected+1)%count,
                    Button::UpperLeft if next == 0 => {
                        if index != 0 { phrase.push(' '); }
                        phrase.push_str(&prefix);
                        break;
                    }
                    Button::UpperLeft => { prefix.push(next as char); selected=0; }
                    Button::UpperRight => return None,
                    _ => {}
                }
            }
        }
        let root = wallet_crypto::restore_entropy(&phrase).map_err(|_| log::warn!("[RESTORE] mnemonic checksum validation failed")).ok()?;
        if !screen::recovery_page(display, &["Recovery checksum OK", "Restore this wallet?", "UL: yes UR: cancel"]) { return None; }
        if gesture(matrix,timer).or_else(|| { log::warn!("[RESTORE] gesture timeout or ambiguous input"); None })? != Button::UpperLeft { return None; }
        Some(root)
    })();
    let cleaned = screen::wallet_clean(display);
    log::info!("[RESTORE] entry completed={} cleanup success={}", result.is_some(), cleaned);
    if cleaned { result } else { None }
}
