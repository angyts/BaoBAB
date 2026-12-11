//! Ethereum IPC and hardware diagnostics. No signing yet.
// Conditional compilation: only include this entry point on Xous, like C #ifdef.
// The other main below is for host builds. The ! return type means never returns.
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/buttons/matrix.rs"]
mod button_matrix;

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/display/gpio_spi.rs"]
mod gpio_spi;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/display/bio_spi.rs"]
mod bio_spi;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/buttons/bio_matrix.rs"]
mod bio_matrix;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
mod screen;
#[cfg(target_os = "xous")]
mod entropy;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/motion/mpu6050.rs"]
mod motion_driver;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/haptic/drv2605l.rs"]
mod haptic_driver;
#[cfg(feature = "debug-tools")]
mod crypto_test;
mod wallet_crypto;
mod transaction;
mod wallet_storage;
mod reset_feedback;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
mod wallet_ui;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
mod storage_test;

#[cfg(target_os = "xous")]
fn main() -> ! {
    log_server::init_wait().expect("Ethereum log service unavailable");
    // Runtime filtering suppresses output but may retain code and strings.
    // A Cargo feature plus #[cfg(feature = "debug-logs")] can exclude optional
    // logging at compile time. Owner requested debug-only ping and logging;
    // see ROAD_TO_HACKATHON.md for coordinated client/server build changes.
    // Never gate security checks on debug settings.
    #[cfg(feature = "debug-tools")]
    log::set_max_level(log::LevelFilter::Info);
    #[cfg(not(feature = "debug-tools"))]
    log::set_max_level(log::LevelFilter::Warn);
    #[cfg(feature = "debug-tools")]
    log::info!("[BAOBAB-ETHEREUM] started PID {}", xous::process::id());
    // Register a named IPC endpoint; the console discovers it through Xous Names.
    let names = xous_names::XousNames::new().expect("Names unavailable");
    let sid = names.register_name("_BaoBAB Ethereum_", None).expect("Register Ethereum");
    #[cfg(feature = "debug-tools")]
    log::info!("[BAOBAB-ETHEREUM] IPC ready");
    #[cfg(feature = "debug-tools")]
    let mut matrix = None;
    #[cfg(feature = "debug-tools")]
    let timer = ticktimer::Ticktimer::new().expect("Ticktimer unavailable");
    #[cfg(feature = "debug-tools")]
    let mut display = None;
    #[cfg(feature = "debug-tools")]
    let mut display_attempted = false;
    #[cfg(feature = "debug-tools")]
    let mut trng_cid = None;
    #[cfg(feature = "debug-tools")]
    let mut tx_wire = [0u8; transaction::SWAP_WIRE_LEN];
    let mut tx_len=0usize;
    #[cfg(feature = "debug-tools")]
    let mut tx_offset = 0usize;
    #[cfg(feature = "debug-tools")]
    let mut foreground = Foreground::Welcome;
    #[cfg(feature = "debug-tools")]
    let mut visible_since = {
        matrix = Some(wallet_ui::RecoveryInput::new());
        display_attempted = true;
        display = screen::init();
        let _ = screen::launcher_page(&mut display, false);
        timer.elapsed_ms()
    };
    #[cfg(feature = "debug-tools")]
    let mut neutral = false;
    #[cfg(feature = "debug-tools")]
    let mut chord_since = None::<u64>;
    #[cfg(feature = "debug-tools")]
    let mut selected = 0usize;
    #[cfg(feature = "debug-tools")]
    let mut receiving = false;
    #[cfg(feature = "debug-tools")]
    let mut wallet_submenu = None::<(bool, usize)>;
    #[cfg(feature = "debug-tools")]
    let mut elephant_x = 16i32;
    #[cfg(feature = "debug-tools")]
    let mut fruit = true;
    #[cfg(feature = "debug-tools")]
    let mut animation = WelcomeAnimation::new(elephant_x);

    #[cfg(feature = "debug-tools")]
    let mut last_activity = timer.elapsed_ms();
    #[cfg(feature = "debug-tools")]
    let mut sleeping = false;
    #[cfg(feature = "debug-tools")]
    let mut motion_job = None::<std::thread::JoinHandle<Option<[i16; 3]>>>;
    #[cfg(feature = "debug-tools")]
    let mut pickup = PickupDetector::new();
    #[cfg(feature = "debug-tools")]
    let mut next_motion = 0u64;
    #[cfg(feature = "debug-tools")]
    let mut motion_failed = false;
    #[cfg(feature = "debug-tools")]
    let mut idle_seconds = 180u64;
    #[cfg(feature = "debug-tools")]
    let mut settings_open = false;
    #[cfg(feature = "debug-tools")]
    let mut motion_reported = false;
    #[cfg(feature = "debug-tools")]
    let mut idle_report = 0u64;
    #[cfg(feature = "debug-tools")]
    let mut previous_raw = None;
    #[cfg(feature = "debug-tools")]
    let mut haptic_probed = false;
    #[cfg(feature = "debug-tools")]
    let mut haptic_job = None::<std::thread::JoinHandle<bool>>;
    #[cfg(feature = "debug-tools")]
    let mut haptic_enabled = true;

    loop {
        // Poll IPC in the interactive build so the same owner can service
        // physical navigation between requests. Wallet review remains synchronous.
        #[cfg(feature = "debug-tools")]
        let msg = match xous::try_receive_message(sid).expect("Ethereum IPC receive") {
            Some(msg) => msg,
            None => {
                if let Some(input) = matrix.as_ref() {
                    let now = timer.elapsed_ms();
                    let raw = input.scan_raw();
                    // One read-only qualification snapshot before motion sampling.
                    // No motor drive, no register writes, no authorization dependency.
                    if !haptic_probed && motion_job.is_none() && foreground == Foreground::Welcome && raw == Some(0) {
                        haptic_probed = true;
                        match haptic_driver::Haptic::new().configuration() {
                            Ok([status,mode,go,library,rated,clamp,feedback,control]) =>
                                log::info!("[HAPTIC] status={:02x} mode={:02x} go={:02x} library={:02x} rated={:02x} clamp={:02x} feedback={:02x} control3={:02x}",status,mode,go,library,rated,clamp,feedback,control),
                            Err(e) => log::warn!("[HAPTIC] configuration unavailable: {:?}",e),
                        }
                    }
                    if haptic_job.as_ref().map_or(false, |job| job.is_finished()) {
                        if haptic_job.take().unwrap().join().unwrap_or(false) == false {
                            haptic_enabled = false;
                            log::warn!("[HAPTIC] playback failed; disabled until reboot");
                        }
                    }
                    let pending = reset_feedback::take_pending();
                    if pending != 0 && haptic_enabled && !sleeping && motion_job.is_none()
                        && haptic_job.is_none() && raw == Some(0) {
                        haptic_job = Some(std::thread::spawn(move || {
                            let mut trace = String::new();
                            // Use the physically accepted pulse; errors get two separated pulses.
                            let mut result = haptic_driver::Haptic::new().pulse(127, 200, &mut trace);
                            if result.is_ok() && pending == 2 {
                                std::thread::sleep(std::time::Duration::from_millis(250));
                                result = haptic_driver::Haptic::new().pulse(127, 200, &mut trace);
                            }
                            log::info!("[HAPTIC] feedback={} result={:?}", pending, result);
                            if result.is_err() { log::warn!("[HAPTIC] {}", trace); }
                            result.is_ok()
                        }));
                    }

                    if visible_since > last_activity { last_activity = visible_since; }
                    if now.saturating_sub(idle_report) >= 1000 {
                        idle_report = now;
                        log::debug!("[IDLE] welcome={} elapsed_ms={} timeout_s={} raw={:?} sleeping={} job={} failed={}", foreground == Foreground::Welcome, now.saturating_sub(last_activity), idle_seconds, raw, sleeping, motion_job.is_some(), motion_failed);
                    }
                    {
                        if raw != previous_raw {
                            log::debug!("[IDLE] raw transition {:?} -> {:?}", previous_raw, raw);
                            previous_raw = raw;
                        }
                        // At most one outstanding sample. No persistent I2C worker.
                        let mut motion = false;
                        if motion_job.as_ref().map_or(false, |job| job.is_finished()) {
                            match motion_job.take().unwrap().join() {
                                Ok(Some(v)) => { motion = pickup.sample(v); log::debug!("[MOTION] sample={:?} pickup={}", v, motion); }
                                _ => { motion_failed = true; log::warn!("[MOTION] unavailable; button fallback"); }
                            }
                            if motion { log::info!("[MOTION] pickup candidate"); }
                        }
                        if now.saturating_sub(last_activity) >= idle_seconds * 1000 / 3 && now >= next_motion
                            && !motion_failed && motion_job.is_none() && haptic_job.is_none() && raw == Some(0) {
                            if !motion_reported { log::info!("[MOTION] monitoring started idle_ms={}", now.saturating_sub(last_activity)); motion_reported = true; }
                            next_motion = now.saturating_add(if sleeping { 1000 } else { 500 });
                            log::debug!("[MOTION] sample requested");
                            motion_job = Some(std::thread::spawn(|| {
                                let timer = ticktimer::Ticktimer::new().ok()?;
                                let v = motion_driver::sample(&timer).ok()?;
                                Some([v[0], v[1], v[2]])
                            }));
                        }
                        let activity = motion || raw.map_or(false, |mask| mask != 0 && mask & !0x1ff == 0);
                        if activity { last_activity = now; pickup = PickupDetector::new(); motion_reported = false; }
                        if sleeping {
                            if activity {
                                sleeping = false;
                                log::info!("[WELCOME] wake reason={}", if motion { "motion" } else { "button" });
                                neutral = false;
                                chord_since = None;
                                let rendered = screen::launcher_scene(&mut display, false, elephant_x, 30, fruit, "hello again!");
                                log::info!("[IDLE] wake scene rendered={}", rendered);
                                visible_since = timer.elapsed_ms();
                                input.clear_foreground_input();
                            }
                            let _ = timer.sleep_ms(10);
                            continue;
                        }
                        if now.saturating_sub(last_activity) >= idle_seconds * 1000 && haptic_job.is_none() {
                            log::info!("[IDLE] sleep threshold reached");
                            let rendered = screen::launcher_scene(&mut display, false, elephant_x, 32, fruit, "zzz...");
                            log::info!("[IDLE] sleep scene rendered={}", rendered);
                            if !rendered { last_activity = now; continue; }
                            if let Some(service) = display.as_mut() {
                                match service.sleep_idle() { Ok(_) => log::info!("[IDLE] display sleep OK"), Err(error) => { log::warn!("[IDLE] display sleep failed: {:?}", error); last_activity = now; continue; } }
                            }
                            foreground = Foreground::Welcome;
                            wallet_submenu = None;
                            settings_open = false;
                            receiving = false;
                            tx_wire.fill(0); tx_len = 0; tx_offset = 0;
                            sleeping = true;
                            log::info!("[WELCOME] idle sleep requested");
                            neutral = false;
                            chord_since = None;
                            input.clear_foreground_input();
                            continue;
                        }
                    }
                    if raw == Some(0) { neutral = true; }
                    if foreground == Foreground::Welcome && raw == Some(0) && now.saturating_sub(last_activity) > 1500 && now.saturating_sub(last_activity) < idle_seconds * 1000 / 3 {
                        if animation.tick(now) {
                            elephant_x = animation.x;
                            let _ = screen::welcome_frame(&mut display, &animation, fruit, "just wandering...");
                        }
                    }
                    if foreground == Foreground::Welcome && neutral && raw == Some(0x60) {
                        let start = *chord_since.get_or_insert(now);
                        if now.saturating_sub(start) >= 1000 && motion_job.is_none() && haptic_job.is_none() {
                            neutral = false;
                            chord_since = None;
                            input.clear_foreground_input();
                            if screen::launcher_page(&mut display, true) {

                                foreground.open_apps();
                                if haptic_enabled && haptic_job.is_none() {
                                    haptic_job = Some(std::thread::spawn(|| {
                                        let mut trace = String::new();
                                        let result = haptic_driver::Haptic::new().pulse(127, 200, &mut trace);
                                        log::info!("[HAPTIC] launcher entry result={:?}", result);
                                        if result.is_err() { log::warn!("[HAPTIC] {}", trace); }
                                        result.is_ok()
                                    }));
                                }
                            }
                            visible_since = timer.elapsed_ms();
                        }
                    } else { chord_since = None; }
                    if let Some(button) = input.foreground_button(visible_since) {
                        last_activity = now;
                        pickup = PickupDetector::new();
                        motion_reported = false;
                        use button_matrix::Button;
                        if (motion_job.is_some() || haptic_job.is_some()) && foreground == Foreground::Wallet && button == Button::Select {
                            input.clear_foreground_input();
                            continue;
                        }
                        // Short tactile tick for accepted ordinary navigation, never raw scans.
                        // Avoid SELECT in apps/wallet (may enter a synchronous trusted workflow)
                        // and upper buttons on welcome (may form the authorization chord).
                        if neutral && haptic_enabled && haptic_job.is_none() && motion_job.is_none()
                            && raw == Some(0)
                            && matches!(button, Button::Left | Button::Right | Button::Up | Button::Down) {
                            haptic_job = Some(std::thread::spawn(|| {
                                let mut trace = String::new();
                                let result = haptic_driver::Haptic::new().pulse(127, 60, &mut trace);
                                if let Err(ref error) = result { log::warn!("[HAPTIC] navigation failed: {:?}", error); }
                                result.is_ok()
                            }));
                        }
                        if neutral && foreground == Foreground::Welcome {
                            animation.user_activity(now);
                            let mut next_fruit = fruit;
                            let caption = match button {
                                Button::Left => { animation.walk(-1); "stomp stomp!" }
                                Button::Right => { animation.walk(1); "stomp stomp!" }
                                Button::Up => { animation.jump(); "wheee!" }
                                Button::Down => { animation.sit(); "little sit" }
                                Button::Select => { next_fruit = !fruit; if fruit { "nom nom!" } else { "it grew back!" } }
                                Button::UpperLeft => { animation.wave(); "hello!" }
                                Button::UpperRight => { animation.wave(); "toot!" }
                                _ => { animation.wave(); "hey there!" }
                            };
                            if screen::welcome_frame(&mut display, &animation, next_fruit, caption) {
                                elephant_x = animation.x;
                                fruit = next_fruit;
                            }
                            last_activity = now;
                            visible_since = timer.elapsed_ms();
                            input.clear_foreground_input();
                        } else if neutral && foreground == Foreground::Apps && button == Button::UpperRight && haptic_job.is_none() && motion_job.is_none() {
                            let _ = screen::recovery_page(&mut display, &["Sound test PB13", "Repeating frequency sweep", "SELECT to stop"]);
                            input.clear_foreground_input();
                            audio_probe(&timer, input);
                            let _ = screen::launcher_page(&mut display, true);
                            neutral = false;
                            visible_since = timer.elapsed_ms();
                            input.clear_foreground_input();
                        } else if neutral && foreground == Foreground::Apps && button == Button::UpperLeft {
                            if screen::launcher_page(&mut display, false) {
                                foreground = Foreground::Welcome;
                                last_activity = timer.elapsed_ms();
                                motion_reported = false;
                                pickup = PickupDetector::new();
                            }
                            neutral = false;
                            visible_since = timer.elapsed_ms();
                            input.clear_foreground_input();
                        } else if neutral && foreground == Foreground::Apps && button == Button::Select && haptic_job.is_none() && motion_job.is_none() {
                            selected = 0;
                            if screen::ethereum_menu(&mut display, selected) {
                                foreground.open_wallet();
                                reset_feedback::enqueue(1);
                            }
                            neutral = false;
                            visible_since = timer.elapsed_ms();
                            input.clear_foreground_input();
                        } else if neutral && foreground == Foreground::Wallet {
                            if settings_open {
                                let options = [10u64, 20, 60, 180, 300];
                                let index = options.iter().position(|&v| v == idle_seconds).unwrap_or(3);
                                match button {
                                    Button::Left | Button::UpperLeft => idle_seconds = options[(index+4)%5],
                                    Button::Right | Button::UpperRight => idle_seconds = options[(index+1)%5],
                                    Button::Select => {
                                        settings_open = false;
                                        let _ = screen::ethereum_menu(&mut display, selected);
                                        log::info!("[WELCOME] inactivity setting={}s", idle_seconds);
                                    }
                                    _ => {}
                                }
                                if settings_open { let _ = idle_settings_page(&mut display, idle_seconds); }
                                neutral = false;
                                visible_since = timer.elapsed_ms();
                                input.clear_foreground_input();
                                continue;
                            }
                            if receiving {
                                if screen::ethereum_menu(&mut display, selected) { receiving = false; }
                                visible_since = timer.elapsed_ms();
                                input.clear_foreground_input();
                                continue;
                            }
                            if let Some((exists, choice)) = wallet_submenu {
                                match button {
                                    Button::Left | Button::Right | Button::Up | Button::Down | Button::UpperRight => {
                                        let next = choice ^ 1;
                                        if wallet_submenu_page(&mut display, exists, next) {
                                            wallet_submenu = Some((exists, next));
                                        }
                                    }
                                    Button::UpperLeft => {
                                        if screen::ethereum_menu(&mut display, selected) { wallet_submenu = None; }
                                    }
                                    Button::Select => {
                                        tx_wire.fill(0); tx_len = 0; tx_offset = 0;
                                        match (exists, choice) {
                                            (false, 0) => { wallet_create_or_info(12, &names, &mut trng_cid, input, &timer, &mut display); }
                                            (false, _) => { restore_wallet(&names, input, &timer, &mut display); }
                                            (true, 0) => { wallet_create_or_info(13, &names, &mut trng_cid, input, &timer, &mut display); }
                                            (true, _) => { wipe_wallet(&names, input, &timer, &mut display); }
                                        }
                                        wallet_submenu = None;
                                        receiving = true;
                                    }
                                    _ => {}
                                }
                                neutral = false;
                                visible_since = timer.elapsed_ms();
                                input.clear_foreground_input();
                                continue;
                            }
                            let next = match button {
                                Button::Left | Button::Right => selected ^ 1,
                                Button::Up | Button::Down => selected ^ 2,
                                Button::UpperLeft => (selected + 3) % 4,
                                Button::UpperRight => (selected + 1) % 4,
                                _ => selected,
                            };
                            if next != selected {
                                if screen::ethereum_menu(&mut display, next) {
                                    selected = next;
                                }
                            } else if button == Button::Select && selected == 0 {
                                use wallet_storage::WalletState;
                                let state = wallet_storage::XousKeystore::connect(&names).ok()
                                    .map(|mut store| wallet_storage::inspect(&mut store));
                                match state {
                                    Some(WalletState::BlankCandidate) | Some(WalletState::RecordPresent) => {
                                        let exists = state == Some(WalletState::RecordPresent);
                                        if wallet_submenu_page(&mut display, exists, 0) { wallet_submenu = Some((exists, 0)); }
                                    }
                                    _ => {
                                        let _ = screen::recovery_page(&mut display, &["Wallet unavailable", "Check storage status"]);
                                        receiving = true;
                                    }
                                }
                            } else if button == Button::Select && selected == 2 {
                                settings_open = idle_settings_page(&mut display, idle_seconds);
                            } else if button == Button::Select && selected == 1 {
                                let _ = receive_wallet(&names, &mut display);
                                receiving = true;
                            } else if button == Button::Select && selected == 3 {
                                foreground.exit_wallet();
                                tx_wire.fill(0); tx_len = 0; tx_offset = 0;
                                let _ = screen::launcher_page(&mut display, true);
                            }
                            // Other tile actions are wired in the shared-operation batch.
                            neutral = false;
                            visible_since = timer.elapsed_ms();
                            input.clear_foreground_input();
                        }
                    }
                }
                let _ = timer.sleep_ms(10);
                continue;
            }
        };
        #[cfg(not(feature = "debug-tools"))]
        let msg = xous::receive_message(sid).expect("Ethereum IPC receive");
        // IPC is inter-process communication: the kernel delivers an envelope
        // with a sender token and message body. Scalar messages carry an opcode
        // and four machine-word arguments (32 bits each on this target).
        // Memory messages carry mapped buffers with different ownership rules.
        // A blocking caller waits for a reply; nonblocking scalar callers do not.
        // Only blocking scalar requests are allowed; never reply to a nonblocking message.
        if let xous::Message::BlockingScalar(scalar) = &msg.body {
            #[cfg(feature = "debug-tools")]
            if scalar.id != 21 && scalar.id != 0 {
                if sleeping || motion_job.is_some() || haptic_job.is_some() {
                    let _ = xous::return_scalar(msg.sender, 63);
                    continue;
                }
                last_activity = timer.elapsed_ms();
                pickup = PickupDetector::new();
                motion_reported = false;
            }
            #[cfg(feature = "debug-tools")]
            if matches!(scalar.id, 12..=15 | 17) && !foreground.signing_allowed() {
                let _ = xous::return_scalar(msg.sender, 63);
                continue;
            }

            #[cfg(feature = "debug-tools")]
            if [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0;4] {
                if matches!(scalar.id, 1 | 3 | 4 | 12 | 14 | 15 | 16) && matrix.is_none() {
                    log::info!("[BIO-BUTTONS] explicit first initialization");
                    matrix = Some(wallet_ui::RecoveryInput::new());
                }
                if matches!(scalar.id, 2 | 3 | 12 | 13 | 14 | 15 | 16 | 17) && !display_attempted {
                    display_attempted = true;
                    log::info!("[BIO-DISPLAY] explicit first initialization");
                    display = screen::init();
                }
            }
            // console-ping.py patches the separate upstream console: it parses
            // "eth ping", sends opcode 0 with four zero arguments, and prints
            // "pong" when the numeric reply is 1. This process never sees text.
            // A scalar is a single numeric value, not a string or buffer.
            #[cfg(feature = "debug-tools")]
            if (12..=13).contains(&scalar.id) && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0;4] {
                let result = wallet_create_or_info(scalar.id, &names, &mut trng_cid, matrix.as_ref().expect("input initialized"), &timer, &mut display);
                let _ = xous::return_scalar(msg.sender, result);
                continue;
            }
            #[cfg(feature = "debug-tools")]
            if scalar.id == 14 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0;4] {
                let result = wipe_wallet(&names, matrix.as_ref().expect("input initialized"), &timer, &mut display);
                let _ = xous::return_scalar(msg.sender, result);
                continue;
            }
            #[cfg(feature = "debug-tools")]
            if scalar.id == 15 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0;4] {
                let result = restore_wallet(&names, matrix.as_ref().expect("input initialized"), &timer, &mut display);
                let _ = xous::return_scalar(msg.sender, result);
                continue;
            }
            #[cfg(feature = "debug-tools")]
            if scalar.id == 16 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0;4] {
                let matrix = matrix.as_ref().expect("input initialized");
                let ok = wallet_ui::keyboard_test(matrix, &timer, &mut display);
                let _ = xous::return_scalar(msg.sender, if ok { 68 } else { 69 });
                continue;
            }
            #[cfg(feature = "debug-tools")]
            if scalar.id == 17 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0;4] {
                let result = receive_wallet(&names, &mut display);
                let _ = xous::return_scalar(msg.sender,result);
                continue;
            }
            // Sequential 12-byte chunks; begin resets any incomplete request.
            #[cfg(feature = "debug-tools")]
            if (18..=20).contains(&scalar.id) {
                if !foreground.signing_allowed() || wallet_submenu.is_some() || settings_open {
                    tx_wire.fill(0); tx_len = 0; tx_offset = 0;
                    let _ = xous::return_scalar(msg.sender, 73);
                    continue;
                }
                let reply = match scalar.id {
                    18 if matches!(scalar.arg1,0|transaction::TOKEN_WIRE_LEN|transaction::APPROVAL_WIRE_LEN|transaction::SWAP_WIRE_LEN) && [scalar.arg2,scalar.arg3,scalar.arg4]==[0;3] => {
                        tx_wire.fill(0); tx_offset=0; tx_len=if scalar.arg1==0 {transaction::WIRE_LEN}else{scalar.arg1}; 72
                    },
                    19 if scalar.arg1==tx_offset && tx_offset<tx_len => {
                        let mut chunk=[0u8;12];
                        for (i,n) in [scalar.arg2,scalar.arg3,scalar.arg4].iter().enumerate() {
                            chunk[i*4..i*4+4].copy_from_slice(&(*n as u32).to_be_bytes());
                        }
                        let len=(tx_len-tx_offset).min(12);
                        if chunk[len..].iter().any(|&b| b!=0) { tx_offset=0; tx_len=0; 73 }
                        else { tx_wire[tx_offset..tx_offset+len].copy_from_slice(&chunk[..len]); tx_offset+=len; 72 }
                    },
                    20 if tx_len!=0 && tx_offset==tx_len && [scalar.arg2,scalar.arg3,scalar.arg4]==[1,0,0] => {
                        tx_offset=0;
                        let tx=if wire_crc32(&tx_wire[..tx_len]) == scalar.arg1 as u32 {
                            transaction::Transfer::decode_wire(&tx_wire[..tx_len])
                        } else {
                            log::warn!("[TRANSPORT] CRC mismatch; rejected before review");
                            None
                        };
                        tx_len=0;
                        tx_wire.fill(0);
                        let result=(|| -> Option<Vec<u8>> {
                            let tx=tx?;
                            if matrix.is_none() { matrix=Some(wallet_ui::RecoveryInput::new()); }
                            if !display_attempted { display_attempted=true; display=screen::init(); }
                            let mut store=wallet_storage::XousKeystore::connect(&names).ok()?;
                            let root=store.load().ok()?;
                            if !wallet_ui::review_transfer(&tx,matrix.as_ref()?,&timer,&mut display) { return None; }
                            tx.sign(&root)
                        })();
                        if let Some(signed)=result {
                            use core::fmt::Write;
                            let mut hex=String::with_capacity(signed.len()*2+2);
                            hex.push_str("0x");
                            for b in signed { let _=write!(hex,"{:02x}",b); }
                            log::info!("BAOBAB/1 TX_SIGNED {}",hex);
                            reset_feedback::signing_haptic(reset_feedback::SigningStage::Success);
                            let _=screen::recovery_page(&mut display,&["Transaction signed","Not yet broadcast"]);
                            74
                        } else {
                            reset_feedback::signing_haptic(reset_feedback::SigningStage::Failure);
                            let _=screen::recovery_page(&mut display,&["Signing cancelled","Or request failed"]);
                            73
                        }
                    },
                    _ => { tx_offset=0; tx_len=0; tx_wire.fill(0); 73 }
                };
                if scalar.id == 20 {
                    // Keep the result visible until the next fresh physical gesture.
                    // The selected tile is retained; receiving is the existing
                    // return-to-menu flag for public detail/result pages.
                    receiving = true;
                    if let Some(input) = matrix.as_ref() { input.clear_foreground_input(); }
                    neutral = false;
                    visible_since = timer.elapsed_ms();
                }
                let _=xous::return_scalar(msg.sender,reply);
                continue;
            }
            // Public foreground status: USB connectivity does not imply wallet activation.
            #[cfg(feature = "debug-tools")]
            if scalar.id == 21 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                let _ = xous::return_scalar(msg.sender, if foreground.signing_allowed() { 81 } else { 80 });
                continue;
            }
            // Read-only wallet status is available independently of debug tools.
            if scalar.id == 11 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                use wallet_storage::WalletState;
                let state = match wallet_storage::XousKeystore::connect(&names) {
                    Ok(mut store) => wallet_storage::inspect(&mut store),
                    Err(_) => WalletState::StorageUnavailable,
                };
                let code = match state {
                    WalletState::BlankCandidate => 50,
                    WalletState::Uninitialized => 51,
                    WalletState::RecordPresent => 52,
                    WalletState::InterruptedProvisioning => 53,
                    WalletState::Corrupted => 54,
                    WalletState::StorageUnavailable => 55,
                    WalletState::UnsupportedVersion => 56,
                };
                let _ = xous::return_scalar(msg.sender, code);
                continue;
            }
            #[cfg(feature = "debug-tools")]
            let reply = if scalar.id == 0 && scalar.arg1 == 0 && scalar.arg2 == 0
                && scalar.arg3 == 0 && scalar.arg4 == 0 { 1 }
            else if scalar.id == 1 && scalar.arg1 == 0 && scalar.arg2 == 0
                && scalar.arg3 == 0 && scalar.arg4 == 0 {
                // Explicit diagnostic only: initialize once, no boot-time scan.
                let raw = matrix.as_ref().and_then(|m| m.scan_raw()).unwrap_or(0x400);
                0x1000 | raw as usize
            } else if scalar.id == 2 && scalar.arg1 == 0 && scalar.arg2 == 0
                && scalar.arg3 == 0 && scalar.arg4 == 0 {
                if screen::show(&mut display) { 2 } else { 0 }
            } else if scalar.id == 3 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                let matrix = matrix.as_ref().expect("input initialized");
                menu_test(matrix, &timer, &mut display)
            } else if scalar.id == 4 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                monitor_buttons(matrix.as_ref().expect("input initialized"), &timer)
            } else if scalar.id == 5 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                if entropy::probe(&names, &mut trng_cid) { 21 } else { 0 }
            } else if scalar.id == 6 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                if entropy::benchmark(&names, &mut trng_cid, &timer) { 22 } else { 23 }
            } else if scalar.id == 7 && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                let start = timer.elapsed_ms();
                let hash = crypto_test::keccak_test();
                log::info!("Crypto Keccak vector pass={} elapsed_ms={}", hash, timer.elapsed_ms().saturating_sub(start));
                let start = timer.elapsed_ms();
                let curve = crypto_test::curve_test();
                log::info!("Crypto curve address and signature roundtrip pass={} elapsed_ms={}", curve, timer.elapsed_ms().saturating_sub(start));
                if hash && curve { 24 } else { 25 }
            } else if (8..=10).contains(&scalar.id) && [scalar.arg1, scalar.arg2, scalar.arg3, scalar.arg4] == [0; 4] {
                match names.request_connection(keystore_api::SERVER_NAME_KEYS) {
                    Ok(cid) => match scalar.id {
                        8 => if storage_test::storage(cid, true) { 40 } else { 41 },
                        9 => if storage_test::storage(cid, false) { 42 } else { 43 },
                        10 => if storage_test::wrap(cid) { 44 } else { 45 },
                        _ => 0,
                    },
                    Err(_) => 46,
                }
            } else { 0 };
            #[cfg(not(feature = "debug-tools"))]
            let reply = 0;
            // sender identifies the pending call; return_scalar wakes its caller.
            // let _ deliberately discards the Result; improve error handling later.
            let _ = xous::return_scalar(msg.sender, reply);
        }
    }
}

#[cfg(not(target_os = "xous"))]
fn main() {
    println!("BaoBAB Ethereum: host build only");
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn menu_test(matrix: &wallet_ui::RecoveryInput, timer: &ticktimer::Ticktimer, display: &mut Option<screen::Screen>) -> usize {
    use button_matrix::{Button, Debouncer};
    let mut selected = 0;
    log::info!("Menu start: rendering initial frame");
    if !screen::render(display, Some(selected)) { log::warn!("Menu initial render failed or refresh budget exhausted"); return 0; }
    log::info!("Menu frame ready; waiting for neutral then fresh press/release");
    let start = timer.elapsed_ms();
    let mut debounce = Debouncer::new();
    debounce.cancel(start);
    let mut armed = false;
    let mut pressed = 0;
    let mut last_raw = None;
    let mut last_report = start;
    while timer.elapsed_ms().saturating_sub(start) < 30_000 {
        let Some(raw) = matrix.scan_raw() else { return 0; };
        let now = timer.elapsed_ms();
        if last_raw != Some(raw) {
            log::info!("Menu raw={:03x} elapsed={}ms armed={} pressed={:03x}", raw, now.saturating_sub(start), armed, pressed);
            last_raw = Some(raw);
        }
        if now.saturating_sub(last_report) >= 2000 {
            log::info!("Menu waiting raw={:03x} armed={} pressed={:03x}", raw, armed, pressed);
            last_report = now;
        }
        if raw & !0x1ff != 0 || raw.count_ones() > 1 || button_matrix::ButtonMatrix::ambiguous(raw) {
            log::warn!("Menu invalid raw={:03x}; discard gesture", raw);
            debounce.cancel(now);
            armed = false;
            pressed = 0;
            if timer.sleep_ms(10).is_err() { return 0; }
            continue;
        }
        if let Some(stable) = debounce.update(raw, now) {
            log::info!("Menu debounced={:03x} armed={} pressed={:03x}", stable, armed, pressed);
            if stable == 0 {
                if armed && pressed != 0 {
                    match pressed {
                        x if x == Button::UpperLeft as u16 => { log::info!("Menu selected {}", selected); return 10 + selected; },
                        x if x == Button::UpperRight as u16 => { log::info!("Menu cancelled by upper-right"); return 12; },
                        x if x == Button::Up as u16 || x == Button::Down as u16 => {
                            selected ^= 1;
                            log::info!("Menu navigation: rendering selection {}", selected);
                            if !screen::render(display, Some(selected)) { log::warn!("Menu navigation render failed or refresh budget exhausted"); return 0; }
                            log::info!("Menu navigation frame ready; rearming");
                            debounce.cancel(timer.elapsed_ms());
                            armed = false;
                            pressed = 0;
                            continue;
                        }
                        _ => { log::warn!("Menu unsupported key={:03x}", pressed); armed = false; pressed = 0; debounce.cancel(now); continue; },
                    }
                }
                log::info!("Menu armed after neutral");
                armed = true;
                pressed = 0;
            } else if !armed {
                // A key held during display refresh is not a fresh gesture.
                // Wait for debounced neutral before accepting any press.
                log::info!("Menu ignoring held key until neutral");
            } else if pressed == 0 {
                pressed = stable;
            } else {
                log::warn!("Menu changed key before release: {:03x}", stable);
                armed = false; pressed = 0; debounce.cancel(now);
            }
        }
        if let Err(error) = timer.sleep_ms(10) { log::warn!("Menu timer error: {:?}", error); return 0; }
    }
    log::info!("Menu timed out after 30 seconds");
    13
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn monitor_buttons(matrix: &wallet_ui::RecoveryInput, timer: &ticktimer::Ticktimer) -> usize {
    let start = timer.elapsed_ms();
    let mut last = None;
    let mut changed = start;
    let mut samples = 0usize;
    let mut nonzero = 0usize;
    let mut invalid = 0usize;
    let mut transitions = 0usize;
    let mut longest = 0u64;
    let mut debounce = button_matrix::Debouncer::new();
    debounce.cancel(start);
    log::info!("Monitor start: leave all buttons untouched for 30 seconds");
    while timer.elapsed_ms().saturating_sub(start) < 30_000 {
        let Some(raw) = matrix.scan_raw() else { return 0; };
        let now = timer.elapsed_ms();
        samples += 1;
        if raw != 0 { nonzero += 1; }
        let bad = raw & !0x1ff != 0 || raw.count_ones() > 1 || button_matrix::ButtonMatrix::ambiguous(raw);
        if bad { invalid += 1; }
        if last != Some(raw) {
            let duration = now.saturating_sub(changed);
            if let Some(previous) = last {
                if previous != 0 { longest = longest.max(duration); }
                log::info!("Monitor previous={:03x} duration={}ms", previous, duration);
            }
            log::info!("Monitor raw={:03x} elapsed={}ms invalid={}", raw, now.saturating_sub(start), bad);
            last = Some(raw);
            changed = now;
            transitions += 1;
        }
        // Observe even invalid masks for diagnosis only; never authorize input.
        if let Some(stable) = debounce.update(raw, now) {
            log::info!("Monitor debounced={:03x} elapsed={}ms", stable, now.saturating_sub(start));
        }
        if let Err(error) = timer.sleep_ms(10) {
            log::warn!("Monitor timer error: {:?}", error);
            return 0;
        }
    }
    if last.unwrap_or(0) != 0 { longest = longest.max(timer.elapsed_ms().saturating_sub(changed)); }
    log::info!("Monitor summary samples={} nonzero={} invalid={} transitions={} longest_nonzero_ms={}", samples, nonzero, invalid, transitions, longest);
    20
}


// Portable foreground policy. Not connected to IPC or hardware until the
// coordinated launcher cutover; preserve the working signer in this step.
#[cfg(test)]
mod foreground_tests {
    use super::Foreground;
    #[test]
    fn only_explicit_wallet_entry_enables_signing() {
        let mut state = Foreground::Welcome;
        assert!(!state.signing_allowed());
        assert!(!state.open_wallet());
        assert!(state.open_apps());
        assert!(!state.signing_allowed());
        assert!(state.open_wallet());
        assert!(state.signing_allowed());
        state.exit_wallet();
        assert!(!state.signing_allowed());
        assert_eq!(state, Foreground::Apps);
    }
    #[test]
    fn launcher_chord_cannot_switch_active_wallet() {
        let mut state = Foreground::Welcome;
        assert!(state.open_apps());
        assert!(state.open_wallet());
        assert!(!state.open_apps());
        assert_eq!(state, Foreground::Wallet);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
enum Foreground { Welcome, Apps, Wallet }

#[allow(dead_code)]
impl Foreground {
    fn open_apps(&mut self) -> bool {
        if *self != Self::Welcome { return false; }
        *self = Self::Apps;
        true
    }
    fn open_wallet(&mut self) -> bool {
        if *self != Self::Apps { return false; }
        *self = Self::Wallet;
        true
    }
    fn exit_wallet(&mut self) {
        if *self == Self::Wallet { *self = Self::Apps; }
    }
    fn signing_allowed(self) -> bool { self == Self::Wallet }
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn receive_wallet(names: &xous_names::XousNames, display: &mut Option<screen::Screen>) -> usize {
                let result = (|| -> Option<usize> {
                    let mut store = wallet_storage::XousKeystore::connect(names).ok()?;
                    let root = store.load().ok()?;
                    let words = wallet_crypto::mnemonic(&root).ok()?;
                    let address = wallet_crypto::checksum_address(&wallet_crypto::address(&words).ok()?);
                    drop(words); drop(root);
                    let address = core::str::from_utf8(&address).ok()?;
                    if !screen::receive(display,address) { return None; }
                    log::info!("[RECEIVE] Sepolia address: {}",address);
                    Some(70)
                })().unwrap_or(71);
                if result != 70 { let _ = screen::recovery_page(display,&["Receive unavailable","Check wallet status"]); }

    result
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn wallet_create_or_info(op: usize, names: &xous_names::XousNames, trng_cid: &mut Option<xous::CID>, matrix: &wallet_ui::RecoveryInput, timer: &ticktimer::Ticktimer, display: &mut Option<screen::Screen>) -> usize {
                let started = timer.elapsed_ms();
                log::info!("[WALLET] operation={} begin", op);
                let result = (|| -> Option<usize> {
                    if !wallet_storage::EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED { return Some(60); }
                    let mut store = wallet_storage::XousKeystore::connect(names).ok()?;
                    if op == 12 {
                        let state = wallet_storage::inspect(&mut store);
                        log::info!("[WALLET] pre-create state={:?}", state);
                        if state != wallet_storage::WalletState::BlankCandidate {
                            if state == wallet_storage::WalletState::RecordPresent {
                                let verified = store.load().ok().and_then(|root| {
                                    let words = wallet_crypto::mnemonic(&root).ok()?;
                                    wallet_crypto::address(&words).ok()
                                });
                                if let Some(addr) = verified {
                                    let address = wallet_crypto::checksum_address(&addr);
                                    log::info!("[WALLET] existing wallet verified: {}", core::str::from_utf8(&address).ok()?);
                                    return Some(64);
                                }
                            }
                            log::warn!("[WALLET] nonblank or unavailable storage; creation refused");
                            return Some(61);
                        }
                        let matrix = matrix;
                        let wallet = wallet_ui::create(names, trng_cid, matrix, timer, display)?;
                        reset_feedback::wallet_feedback(reset_feedback::WalletStage::Saving);
                        log::info!("[WALLET] local backup confirmed; saving");
                        if let Err(e) = store.save(&wallet.entropy) { log::warn!("[WALLET] save failed: {:?}", e); return None; }
                    }
                    let root = match store.load() { Ok(root) => root, Err(e) => { log::warn!("[WALLET] load failed: {:?}", e); return None; } };
                    let words = wallet_crypto::mnemonic(&root).ok()?;
                    let address = wallet_crypto::checksum_address(&wallet_crypto::address(&words).ok()?);
                    drop(words); drop(root);
                    let address = core::str::from_utf8(&address).ok()?;
                    log::info!("Wallet verified: {}", address);
                    if !screen::wallet_page(display, &["SEPOLIA wallet", "Verified address:", &address[..14], &address[14..28], &address[28..]]) { return Some(63); }
                    Some(62)
                })().unwrap_or(63);
                if op == 12 {
                    if result == 62 {
                        reset_feedback::wallet_feedback(reset_feedback::WalletStage::Success);
                    } else {
                        reset_feedback::wallet_feedback(reset_feedback::WalletStage::Failure);
                        if result == 64 {
                            let _ = screen::wallet_page(display, &["Wallet already exists", "Existing seed verified", "Creation blocked", "Reset requires approval"]);
                        } else if result == 61 {
                            let _ = screen::wallet_page(display, &["WARNING: storage", "Not blank or invalid", "Existing data preserved", "Check wallet status"]);
                        } else {
                            let _ = screen::wallet_page(display, &["Setup unsuccessful", "Cancelled or failed", "Check wallet status", "Retry if blank"]);
                        }
                    }
                }
                log::info!("[WALLET] operation={} result={} elapsed_ms={}", op, result, timer.elapsed_ms().saturating_sub(started));

    result
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn wipe_wallet(names: &xous_names::XousNames, matrix: &wallet_ui::RecoveryInput, timer: &ticktimer::Ticktimer, display: &mut Option<screen::Screen>) -> usize {
                let result = (|| -> Option<usize> {
                    let mut store = wallet_storage::XousKeystore::connect(names).ok()?;
                    let expected = wallet_storage::load_wrapped(&mut store).ok()?;
                    // Verify the existing root before offering destructive reset.
                    drop(store.load().ok()?);
                    
                    if !wallet_ui::confirm_reset(matrix, timer, display) { return Some(65); }
                    if let Err(e) = wallet_storage::logical_reset(&mut store, &expected) {
                        log::warn!("[WALLET] reset failed: {:?}", e);
                        return None;
                    }
                    Some(66)
                })().unwrap_or(67);
                let lines: &[&str] = match result {
                    65 => &["Reset cancelled", "Wallet preserved"],
                    66 => &["Wallet reset complete", "Storage verified blank", "Create or restore"],
                    _ => &["Reset unsuccessful", "Check wallet status", "Do not retry blindly"],
                };
                let _ = screen::wallet_page(display, lines);

    result
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn restore_wallet(names: &xous_names::XousNames, matrix: &wallet_ui::RecoveryInput, timer: &ticktimer::Ticktimer, display: &mut Option<screen::Screen>) -> usize {
                let result = (|| -> Option<usize> {
                    let mut store = wallet_storage::XousKeystore::connect(names).ok()?;
                    if wallet_storage::inspect(&mut store) != wallet_storage::WalletState::BlankCandidate { return Some(61); }
                    
                    let root = wallet_ui::restore(matrix, timer, display)?;
                    let _ = screen::recovery_page(display, &["Restoring wallet", "[######----] 3/4", "Saving securely"]);
                    let words = wallet_crypto::mnemonic(&root).ok()?;
                    let expected = wallet_crypto::address(&words).ok()?;
                    drop(words);
                    reset_feedback::wallet_feedback(reset_feedback::WalletStage::Saving);
                    store.save(&root).map_err(|e| log::warn!("[WALLET] restore save failed: {:?}", e)).ok()?;
                    drop(root);
                    let _ = screen::recovery_page(display, &["Restoring wallet", "[########--] 4/4", "Verifying address"]);
                    let loaded = store.load().ok()?;
                    let words = wallet_crypto::mnemonic(&loaded).ok()?;
                    let actual = wallet_crypto::address(&words).ok()?;
                    drop(words); drop(loaded);
                    if actual != expected { return None; }
                    let address = wallet_crypto::checksum_address(&actual);
                    let address = core::str::from_utf8(&address).ok()?;
                    log::info!("Restored wallet verified: {}", address);
                    if !screen::wallet_page(display, &["Wallet restored", "Verified address:", &address[..14], &address[14..28], &address[28..]]) { return None; }
                    Some(62)
                })().unwrap_or(63);
                if result != 62 {
                    reset_feedback::wallet_feedback(reset_feedback::WalletStage::Failure);
                    let _ = screen::wallet_page(display, &["Restore unsuccessful", "Check wallet status", "Retry only if blank"]);
                } else {
                    reset_feedback::wallet_feedback(reset_feedback::WalletStage::Success);
                }

    result
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn wallet_submenu_page(display: &mut Option<screen::Screen>, exists: bool, choice: usize) -> bool {
    let labels = match (exists, choice) {
        (false, 0) => ["> Create wallet", "  Restore wallet"],
        (false, _) => ["  Create wallet", "> Restore wallet"],
        (true, 0) => ["> My wallet", "  Wipe wallet"],
        (true, _) => ["  My wallet", "> Wipe wallet"],
    };
    screen::recovery_page(display, &["Wallet / Sepolia", labels[0], labels[1], "UL back / SELECT open"])
}

// Portable pickup detector; raw accelerometer deltas avoid floating point.
// Threshold is provisional for the MPU6050 default +/-2g configuration.
// First sample establishes a baseline; two consecutive excursions are needed.
#[allow(dead_code)]
struct PickupDetector {
    baseline: Option<[i16; 3]>,
    excursions: u8,
}
#[allow(dead_code)]
impl PickupDetector {
    const fn new() -> Self { Self { baseline: None, excursions: 0 } }
    fn sample(&mut self, value: [i16; 3]) -> bool {
        let Some(base) = self.baseline else {
            self.baseline = Some(value);
            return false;
        };
        let delta = (0..3).map(|i| (i32::from(value[i])-i32::from(base[i])).abs()).max().unwrap_or(0);
        if delta >= 2048 {
            self.excursions = self.excursions.saturating_add(1);
            if self.excursions >= 2 {
                self.baseline = Some(value);
                self.excursions = 0;
                return true;
            }
        } else {
            self.excursions = 0;
            if delta < 512 { self.baseline = Some(value); }
        }
        false
    }
}
#[cfg(test)]
#[test]
fn pickup_detector_rejects_single_excursion_and_detects_sustained_change() {
    let mut d = PickupDetector::new();
    assert!(!d.sample([0,0,16384]));
    assert!(!d.sample([3000,0,16384]));
    assert!(!d.sample([0,0,16384]));
    assert!(!d.sample([3000,0,16000]));
    assert!(d.sample([3100,0,16000]));
    assert!(!d.sample([3100,0,16000]));
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn idle_settings_page(display: &mut Option<screen::Screen>, seconds: u64) -> bool {
    let value = format!("Sleep after {} seconds", seconds);
    screen::recovery_page(display, &["Settings / inactivity", &value, "UL/UR change", "SELECT done"])
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ElephantPose { Idle, WalkA, WalkB, Jump, Sit, Wave, Sleep }
struct WelcomeAnimation { x:i32, direction:i32, pose:ElephantPose, frame:u8, next_frame:u64, pose_until:u64, next_roam:u64 }
impl WelcomeAnimation {
    const fn new(x:i32)->Self { Self{x,direction:1,pose:ElephantPose::Idle,frame:0,next_frame:0,pose_until:0,next_roam:0} }
    fn user_activity(&mut self, now:u64) { self.pose=ElephantPose::Idle; self.pose_until=0; self.next_roam=now+7000; }
    fn walk(&mut self, direction:i32) { self.direction=direction; self.x=(self.x+direction*8).clamp(0,152); self.pose=if self.frame&1==0 {ElephantPose::WalkA} else {ElephantPose::WalkB}; self.frame=self.frame.wrapping_add(1); }
    fn jump(&mut self) { self.pose=ElephantPose::Jump; self.pose_until=0; }
    fn sit(&mut self) { self.pose=ElephantPose::Sit; }
    fn wave(&mut self) { self.pose=ElephantPose::Wave; }
    fn tick(&mut self, now:u64)->bool {
        if now<self.next_frame { return false; }
        self.next_frame=now+240;
        if self.pose_until>0 && now>=self.pose_until { self.pose=ElephantPose::Idle; self.pose_until=0; }
        if self.pose==ElephantPose::Idle && now>=self.next_roam {
            self.direction=if self.x>132 {-1} else if self.x<8 {1} else if self.frame&1==0 {1} else {-1};
            self.x=(self.x+self.direction*4).clamp(0,152);
            self.pose=if self.frame&3==0 {ElephantPose::Wave} else {ElephantPose::WalkA};
            self.frame=self.frame.wrapping_add(1);
            self.pose_until=now+480;
            self.next_roam=now+1800;
            return true;
        }
        if matches!(self.pose,ElephantPose::WalkA|ElephantPose::WalkB) {
            self.pose=if self.pose==ElephantPose::WalkA {ElephantPose::WalkB} else {ElephantPose::WalkA};
            return true;
        }
        false
    }
}

fn wire_crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 { crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1)); }
    }
    !crc
}
#[cfg(test)]
#[test]
fn wire_crc32_standard_vector() {
    assert_eq!(wire_crc32(b"123456789"), 0xcbf43926);
    assert_ne!(wire_crc32(b"123456788"), 0xcbf43926);
}

#[cfg(all(target_os = "xous", feature = "debug-tools"))]
fn audio_probe(timer: &ticktimer::Ticktimer, input: &wallet_ui::RecoveryInput) {
    use bao1x_api::{IoSetup, IoGpio, IoxHal, IoxPort, IoxDir, IoxFunction, IoxEnable, IoxDriveStrength, IoxValue};
    let io = IoxHal::new();
    log::info!("[AUDIO] explicit launcher test PB13 GPIO; UART2 RX repurposed");
    io.set_gpio_pin_dir(IoxPort::PB,13,IoxDir::Input);
    io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::Low);
    io.setup_pin(IoxPort::PB,13,Some(IoxDir::Output),Some(IoxFunction::Gpio),Some(IoxEnable::Disable),Some(IoxEnable::Disable),Some(IoxEnable::Disable),Some(IoxDriveStrength::Drive2mA));
    // Meter-friendly stages: deliberately long DC plateaus and slow edges.
    let mut armed=false;
    let mut cancelled=false;
    let mut wait = |ms:u64| -> bool {
        let start=timer.elapsed_ms();
        while timer.elapsed_ms().saturating_sub(start)<ms {
            match input.scan_raw() {
                Some(0)=>armed=true,
                Some(mask) if armed && mask==button_matrix::Button::Select as u16=>return false,
                _=>{}
            }
            if timer.sleep_ms(20).is_err(){return false;}
        }
        true
    };
    for level in [IoxValue::Low,IoxValue::High,IoxValue::Low] {
        io.set_gpio_pin_value(IoxPort::PB,13,level);
        log::info!("[AUDIO-METER] DC {:?} for 10s; measure PB13 and A+ to GND",level);
        if !wait(10_000){cancelled=true;break;}
        log::info!("[AUDIO-METER] DC readback={:?}",io.get_gpio_pin_value(IoxPort::PB,13));
    }
    if !cancelled {
        log::info!("[AUDIO-METER] 1Hz toggle for 10s");
        for _ in 0..10 {
            io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::High);
            if !wait(500){cancelled=true;break;}
            io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::Low);
            if !wait(500){cancelled=true;break;}
        }
    }
    if !cancelled {
        log::info!("[AUDIO-METER] nominal 50Hz square wave for 10s; measure AC at A+");
        let start=timer.elapsed_ms();
        let mut edges=0u32;
        while timer.elapsed_ms().saturating_sub(start)<10_000 {
            io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::High);
            if timer.sleep_ms(10).is_err(){cancelled=true;break;}
            io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::Low);
            if timer.sleep_ms(10).is_err(){cancelled=true;break;}
            edges+=2;
            if input.scan_raw()==Some(button_matrix::Button::Select as u16){cancelled=true;break;}
        }
        log::info!("[AUDIO-METER] edges={} elapsed_ms={}",edges,timer.elapsed_ms().saturating_sub(start));
    }
    if cancelled {
        io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::Low);
        io.set_gpio_pin_dir(IoxPort::PB,13,IoxDir::Input);
        log::info!("[AUDIO-METER] cancelled; cleanup=input");
        return;
    }
    for level in [IoxValue::Low,IoxValue::High,IoxValue::Low] {
        io.set_gpio_pin_value(IoxPort::PB,13,level);
        let _=timer.sleep_ms(20);
        let read=io.get_gpio_pin_value(IoxPort::PB,13);
        log::info!("[AUDIO] static requested={:?} read={:?} match={}",level,read,level==read);
    }
    for delay in [1usize,2,4] {
        let start=timer.elapsed_ms();
        let mut edges=0u32;
        let mut mismatches=0u32;
        log::info!("[AUDIO] tone start half_period_requested_ms={}",delay);
        for _ in 0..250 {
            if timer.elapsed_ms().saturating_sub(start)>=700 {break;}
            for level in [IoxValue::High,IoxValue::Low] {
                io.set_gpio_pin_value(IoxPort::PB,13,level);
                if edges<8 && io.get_gpio_pin_value(IoxPort::PB,13)!=level {mismatches+=1;}
                edges+=1;
                if timer.sleep_ms(delay as _).is_err(){break;}
            }
        }
        io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::Low);
        let elapsed=timer.elapsed_ms().saturating_sub(start);
        log::info!("[AUDIO] tone end writes={} elapsed_ms={} estimated_hz={} first_edges_mismatches={}",edges,elapsed,u64::from(edges)*500/elapsed.max(1),mismatches);
        let _=timer.sleep_ms(250);
    }
    io.set_gpio_pin_value(IoxPort::PB,13,IoxValue::Low);
    io.set_gpio_pin_dir(IoxPort::PB,13,IoxDir::Input);
    log::info!("[AUDIO] cleanup=input; audible result requires owner");
    bio_audio_probe(timer, input);
}

#[cfg(all(target_os="xous", feature="debug-tools"))]
bao1x_api::bio_code!(audio_square_kernel, AUDIO_SQUARE_START, AUDIO_SQUARE_END,
    "li x4, 8192",
    "mv x26, x4",
    "mv x23, x4",
    "mv x24, x4",
    "li x6, 250",
    "1:",
    "mv x22, x4",
    "mv x7, x6",
    "2:",
    "mv x20, x0",
    "addi x7, x7, -1",
    "bne x7, x0, 2b",
    "mv x23, x4",
    "mv x7, x6",
    "3:",
    "mv x20, x0",
    "addi x7, x7, -1",
    "bne x7, x0, 3b",
    "j 1b"
);

#[cfg(all(target_os="xous", feature="debug-tools"))]
fn bio_audio_probe(timer:&ticktimer::Ticktimer, input:&wallet_ui::RecoveryInput) {
    use bao1x_api::bio::{BioApi, BioCore, ClockMode, CoreConfig, IoConfig, IoConfigMode};
    use bao1x_api::bio_resources::{BioResources, ResourceSpec};
    use bao1x_api::{IoSetup,IoxHal,IoxPort,IoxDir,IoxFunction,IoxEnable,IoxDriveStrength};
    use bao1x_hal::bio::Bio;
    // Pinned HAL maps PB[n] to BIO bit n. Claim before changing mux.
    let mask=1u32<<13;
    let io=IoxHal::new();
    let mut bio=Bio::new();
    let mut grant=None;
    for core in [BioCore::Core3,BioCore::Core2,BioCore::Core1,BioCore::Core0] {
        let spec=ResourceSpec::new("BaoBAB audio").specific_core(core).pins_from_mask(mask);
        if bio.check_resources(&spec).is_ok() {
            if let Ok(g)=bio.claim_resources(&spec) {grant=Some(g);break;}
        }
    }
    let Some(grant)=grant else {log::warn!("[AUDIO-BIO] no free resource");return;};
    let core=grant.cores[0];
    log::info!("[AUDIO-BIO] claimed {:?} mask={:#x}",core,mask);
    let started=timer.elapsed_ms();
    let mut armed=false;
    let mut stop=false;
    'sweep: loop {
    for hz in [500_000,1_000_000,1_500_000,2_000_000,3_000_000,4_000_000,6_000_000,8_000_000,12_000_000] {
        match bio.init_core(core,audio_square_kernel(),CoreConfig{clock_mode:ClockMode::TargetFreqInt(hz)}) {
            Ok(actual)=>log::info!("[AUDIO-BIO] quantum requested={} actual={:?}",hz,actual),
            Err(e)=>{log::warn!("[AUDIO-BIO] init failed {:?}",e);return;}
        }
        if let Err(e)=bio.setup_io_config(IoConfig{mode:IoConfigMode::SetOnly,mapped:mask,..IoConfig::default()}) {
            log::warn!("[AUDIO-BIO] map failed {:?}; quarantined",e);
            let _=bio.de_init_core(core);return;
        }
        bio.set_core_run_state(&grant,true);
        let tone_start=timer.elapsed_ms();
        while timer.elapsed_ms().saturating_sub(tone_start)<4000 {
            match input.scan_raw() {
                Some(0)=>armed=true,
                Some(mask) if armed && mask == button_matrix::Button::Select as u16 => {stop=true;break;}
                _=>{}
            }
            if timer.elapsed_ms().saturating_sub(started)>=180_000 {stop=true;break;}
            if timer.sleep_ms(20).is_err(){stop=true;break;}
        }
        bio.set_core_run_state(&grant,false);
        if bio.de_init_core(core).is_err(){log::warn!("[AUDIO-BIO] stop failed; quarantined");return;}
        if bio.setup_io_config(IoConfig{mode:IoConfigMode::ClearOnly,mapped:!mask,..IoConfig::default()}).is_err(){log::warn!("[AUDIO-BIO] unmap failed; quarantined");return;}
        io.setup_pin(IoxPort::PB,13,Some(IoxDir::Input),Some(IoxFunction::Gpio),Some(IoxEnable::Disable),Some(IoxEnable::Disable),Some(IoxEnable::Disable),Some(IoxDriveStrength::Drive2mA));
        log::info!("[AUDIO-BIO] tone complete quantum={} cleanup OK",hz);
        if stop {break 'sweep;}
        let _=timer.sleep_ms(250);
    }
    }
    let _=bio.release_resources(grant.grant_id);
    log::info!("[AUDIO-BIO] sweep stopped elapsed_ms={}",timer.elapsed_ms().saturating_sub(started));
}
