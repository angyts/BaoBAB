//! Interactive wallet backup UI. Persistent provisioning is gated on qualified protected storage.
use crate::{button_matrix::{Button, ButtonMatrix, Debouncer}, entropy, screen, wallet_crypto};
use zeroize::Zeroizing;
use alloc::string::String;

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
    // Persistent provisioning is intentionally not enabled by this UI until the
    // Keystore AES-KWP confidentiality and slot-access gates in the storage spec pass.
    if !screen::wallet_page(display, &["Wallet backup test", "SEPOLIA ONLY", "No wallet is saved", "UL: start  UR: cancel"])
        || gesture(matrix, timer) != Some(Button::UpperLeft) { return None; }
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
            if !screen::wallet_page(display, &[header, &lines[0], &lines[1], &lines[2], &lines[3], "Up/Down  UL: done"]) { return None; }
            visits |= 1 << page;
            match gesture(matrix, timer)? {
                Button::Down if page < 2 => page += 1,
                Button::Up if page > 0 => page -= 1,
                Button::UpperLeft if visits == 7 && page == 2 => {
                    if !screen::wallet_page(display, &["Backup complete?", "All 24 words written?", "Keep them private", "UL: yes  UR: cancel"]) { return None; }
                    return (gesture(matrix, timer) == Some(Button::UpperLeft)).then_some(());
                }
                _ => return None,
            }
        }
        None
    })().is_some();
    drop(words);
    let cleaned = screen::wallet_clean(display);
    if !backed_up || !cleaned { return None; }
    Some(Wallet { entropy: root, address })
}
