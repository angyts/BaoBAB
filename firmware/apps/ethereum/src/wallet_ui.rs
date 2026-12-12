//! Trusted local backup of a TRNG-generated wallet root. No secret IPC or logging.
use crate::{button_matrix::{Button, ButtonMatrix}, entropy, screen, wallet_crypto};
use zeroize::Zeroizing;
use crate::physical_input::PhysicalInput;
use crate::reset_feedback::{wallet_feedback, WalletStage};

fn gesture(matrix: &PhysicalInput, timer: &ticktimer::Ticktimer) -> Option<Button> {
    // All approvals use the same debounced press/release event source.
    // Discard events from before the currently displayed prompt.
    let visible = timer.elapsed_ms();
    matrix.clear();
    let deadline = visible.saturating_add(120_000);
    while timer.elapsed_ms() < deadline {
        if matrix.stopped() { return None; }
        let event = matrix.pop_event().ok()?;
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
    matrix: &PhysicalInput,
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
            // Two numbered English BIP39 words per row, 12 bytes each.
            let mut lines: [Zeroizing<String>; 4] = core::array::from_fn(|_| Zeroizing::new(String::with_capacity(24)));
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
pub fn confirm_reset(matrix: &PhysicalInput, timer: &ticktimer::Ticktimer,
    display: &mut Option<screen::Screen>) -> bool {
    let stages = [
        ["Reset wallet? 1/3", "Delete existing wallet?", "SELECT: yes", "UL: cancel"],
        ["Check backup 2/3", "Have all 24 words?", "SELECT: yes", "UL: cancel"],
        ["FINAL WARNING 3/3", "Loss without backup", "Hold UL + UR: erase", "Hold SELECT: cancel"],
    ];
    for (i, lines) in stages.into_iter().enumerate() {
        if !screen::recovery_page(display, &lines) { return false; }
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
                if matrix.stopped() { break; }
                let event = match matrix.pop_event() { Ok(event) => event, Err(_) => break };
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
fn reset_hold(input: &PhysicalInput, timer: &ticktimer::Ticktimer, expected: u16, cancel: u16, duration: u64) -> bool {
    let visible = timer.elapsed_ms();
    input.clear();
    let mut armed = false;
    let mut result = false;
    while timer.elapsed_ms().saturating_sub(visible) < 120_000 {
        if input.stopped() { break; }
        let Some((sample, raw, since)) = input.raw_sample() else { break; };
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

fn confirm_quit(input: &PhysicalInput, timer: &ticktimer::Ticktimer,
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
pub fn restore(matrix: &PhysicalInput, timer: &ticktimer::Ticktimer,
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
            match keyboard_event(input,timer,&mut selected,count)? {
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

// Keyboard interpretation belongs to the wallet, not the scanner.
fn keyboard_event(input: &PhysicalInput, timer: &ticktimer::Ticktimer, selected: &mut usize, count: usize) -> Option<Button> {
    let directional = |button| matches!(button, Button::Up | Button::Down | Button::Left | Button::Right);
    loop {
        if input.stopped() { return None; }
        if let Some((button, began, strict)) = input.pop_event().ok()? {
            if strict { continue; }
            input.record_event_ms(began);
            if directional(button) {
                *selected = keyboard_move(*selected, count, button);
                input.drain_matching(directional, |button, began, strict| {
                    if !strict {
                        *selected = keyboard_move(*selected, count, button);
                        input.record_event_ms(began);
                    }
                })?;
            }
            return Some(button);
        }
        timer.sleep_ms(5).ok()?;
    }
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

pub fn keyboard_test(matrix: &PhysicalInput, timer: &ticktimer::Ticktimer, display: &mut Option<screen::Screen>) -> bool {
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
        log::info!("[KEYBOARD] event_batches={} present_ms={} press_to_visible_ms={}", events, finished.saturating_sub(start), if events == 0 { 0 } else { finished.saturating_sub(input.last_event_ms()) });
        match keyboard_event(input,timer,&mut selected,27) {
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
 pub fn authorize_signing(input: &PhysicalInput, timer: &ticktimer::Ticktimer,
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
             if input.stopped() { return None; }
             let (sample,raw,since)=input.raw_sample()?;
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
     else { risk_feedback(1); input.clear(); }
     result
 }

 // Review the exact immutable transaction that will be signed.
 pub fn review_transfer(tx: &crate::transaction::Transfer, input: &PhysicalInput,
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
             if timer.elapsed_ms()>=deadline || input.stopped() {return false;}
             let event=match input.pop_event() { Ok(event) => event, Err(_) => return false };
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
pub fn authorize_repeated(input:&PhysicalInput,timer:&ticktimer::Ticktimer,display:&mut Option<screen::Screen>,unlimited:bool)->bool {
    let total=if unlimited {2}else{1};
    for stage in 1..=total {
        if !authorize_signing(input,timer,display,stage,total){return false;}
    }
    true
}


// Only called during synchronous trusted review, never inside hold timing.
// Main loop excludes outstanding peripheral jobs before entering review.
fn risk_feedback(count: usize) {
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
