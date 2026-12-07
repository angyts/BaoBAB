#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

//! First runnable BaoBaB Welcome device application.
//!
//! The device starts in a landscape bird playground, then exposes System
//! Information and explicitly confirmed diagnostics through the GPIO-backed
//! PC2 SoftSPI transport. No diagnostic tests are run automatically.

#[path = "../../../drivers/display/gpio_spi.rs"]
mod gpio_spi;
#[path = "../../../drivers/display/bio_spi.rs"]
mod bio_spi;
#[path = "../../../drivers/display/display_io.rs"]
mod display_io;
#[path = "../../../drivers/buttons/matrix.rs"]
mod button_matrix;
mod test_runner;
mod input_worker;
mod integrity;
#[path = "../../../drivers/bio/diagnostics.rs"]
mod bio_diagnostic;
#[path = "../../../drivers/motion/mpu6050.rs"]
mod motion;
#[path = "../../../patches/xous-console-overlay/cmds/haptic_api.rs"]
mod haptic_api;

use baobab_welcome::display::{Framebuffer, FRAME_BYTES};
use baobab_welcome::display_service::{DisplayService, DisplayServiceError};
use baobab_welcome::epaper::{ControllerError, ControllerState, TransportError};
use baobab_welcome::softspi::{SoftSpiIo, SoftSpiTransport};
use baobab_welcome::system_info::{InfoField, SystemInfoSnapshot};
use baobab_welcome::system_info_view::{
    render_system_info, GlyphBitmap, GlyphSource, TextStyle,
};
use baobab_welcome::system_info::SystemInfoPage;
use display_io::DisplayIo;
use blitstr2::fonts;
use ticktimer::Ticktimer;

const WELCOME_CONTROL_SERVER: &str = "_BaoBaB Welcome Control_";
const CONTROL_STATUS: usize = 1;
const CONTROL_ACTIVATE: usize = 2;
const CONTROL_SELFTEST: usize = 3;
const CONTROL_PAGE: usize = 4;
const CONTROL_BUTTON_TEST: usize = 5;
const CONTROL_ANIMATION_TEST: usize = 6;
const CONTROL_DISPLAY_TESTS: usize = 7;
const CONTROL_RAM_TEST: usize = 8;
const CONTROL_TEST_MENU: usize = 9;
const CONTROL_FAST_TEST: usize = 10;
const CONTROL_FF_TEST: usize = 11;
const CONTROL_SECURE_CLEAN: usize = 12;
const CONTROL_GHOST_TEST: usize = 13;
const CONTROL_BIO_TEST: usize = 14;
const CONTROL_GPIO_TEST: usize = 15;
const CONTROL_BUTTON_RAW: usize = 16;
const CONTROL_DISPLAY_SLEEP: usize = 17;
const CONTROL_INTEGRITY: usize = 18;
const CONTROL_USB_ECHO: usize = 19;
const CONTROL_MMU: usize = 20;
const CONTROL_MMU_FINISH: usize = 21;
const CONTROL_AUDIO_START: usize = 22;
const CONTROL_AUDIO_RESULT: usize = 23;
const CLIENT_AUDIO_TIMEOUT_MS: u64 = 30_000;

pub(crate) struct BlitstrGlyphs;

impl GlyphSource for BlitstrGlyphs {
    fn glyph(&self, ch: char, style: TextStyle) -> Option<GlyphBitmap> {
        let sprite = match style {
            TextStyle::Friendly => fonts::small_glyph(ch).or_else(|_| fonts::regular_glyph(ch)),
            TextStyle::Monospace => fonts::mono_glyph(ch),
        }
        .ok()?;

        let width = sprite.wide.min(16);
        let height = sprite.high.min(16);
        let mut rows = [0u16; 16];

        // blitstr2 stores each 16x16 glyph as eight u32 words, row-major,
        // with the least-significant bit of the first word at the top-left.
        for y in 0..height as usize {
            for x in 0..width as usize {
                let pixel_index = y * 16 + x;
                let word_index = pixel_index / 32;
                let bit_index = pixel_index % 32;
                if sprite.glyph.get(word_index).map(|word| *word & (1u32 << bit_index) != 0).unwrap_or(false) {
                    rows[y] |= 1u16 << (15 - x);
                }
            }
        }

        Some(GlyphBitmap {
            width,
            height,
            advance: sprite.wide.saturating_add(sprite.kern),
            rows,
        })
    }
}

pub(crate) type WelcomeDisplay = DisplayService<SoftSpiTransport<DisplayIo>>;

/// Construct the display owner on demand. Keeping this retryable is important:
/// if BIO resources are temporarily unavailable, the console must still be
/// able to query Welcome and explicitly retry after the conflict is resolved.
fn create_display() -> Result<WelcomeDisplay, TransportError> {
    let ticktimer = Ticktimer::new().map_err(|_| TransportError::Io)?;
    let io = DisplayIo::gpio(ticktimer)?;
    log::info!("[WELCOME] selected GPIO fallback transport");
    Ok(DisplayService::new(SoftSpiTransport::new(io)))
}

fn create_bio_display() -> Result<WelcomeDisplay, TransportError> {
    let ticktimer = Ticktimer::new().map_err(|_| TransportError::Io)?;
    let io = DisplayIo::bio(ticktimer)?;
    log::info!("[WELCOME] selected BIO FIFO-backed SPI transport");
    Ok(DisplayService::new(SoftSpiTransport::new(io)))
}





fn replace_with_bio(display: &mut Option<WelcomeDisplay>) -> Result<(), TransportError> {
    let cooldown = display.as_ref()
        .and_then(|old| old.controller().transport().io().normal_refresh_timestamp());
    if let Some(mut old) = display.take() {
        if old.controller().state() == ControllerState::Fault {
            log::error!("[WELCOME] transport switch refused in Fault state; reboot required");
            *display = Some(old);
            return Err(TransportError::Io);
        }
        if old.controller().state() == ControllerState::Ready {
            if let Err(error) = old.controller_mut().power_off_and_sleep() {
                log::warn!("[WELCOME-BIO] previous GPIO display power-off failed before transport switch: {:?}", error);
                *display = Some(old);
                return Err(TransportError::Io);
            }
        }
        drop(old);
    }
    match create_bio_display() {
        Ok(mut next) => {
            next.controller_mut().transport_mut().io_mut().set_normal_refresh_timestamp(cooldown);
            *display = Some(next);
            Ok(())
        }
        Err(error) => {
            log::error!("[WELCOME-BIO] BIO transport creation failed; restoring GPIO fallback: {:?}", error);
            match create_display() {
                Ok(mut fallback) => {
                    fallback.controller_mut()
                        .transport_mut()
                        .io_mut()
                        .set_normal_refresh_timestamp(cooldown);
                    *display = Some(fallback);
                }
                Err(fallback_error) => log::error!("[WELCOME-BIO] GPIO fallback creation also failed: {:?}", fallback_error),
            }
            Err(error)
        }
    }
}

fn replace_with_gpio(display: &mut Option<WelcomeDisplay>) -> Result<(), TransportError> {
    let cooldown = display.as_ref()
        .and_then(|old| old.controller().transport().io().normal_refresh_timestamp());
    if let Some(mut old) = display.take() {
        if old.controller().state() == ControllerState::Fault {
            log::error!("[WELCOME] transport switch refused in Fault state; reboot required");
            *display = Some(old);
            return Err(TransportError::Io);
        }
        if old.controller().state() == ControllerState::Ready {
            if let Err(error) = old.controller_mut().power_off_and_sleep() {
                log::warn!("[WELCOME-GPIO] previous BIO display power-off failed before fallback: {:?}", error);
                *display = Some(old);
                return Err(TransportError::Io);
            }
        }
        drop(old);
    }
    let mut next = create_display()?;
    next.controller_mut().transport_mut().io_mut().set_normal_refresh_timestamp(cooldown);
    *display = Some(next);
    Ok(())
}

fn ensure_display(display: &mut Option<WelcomeDisplay>) -> Result<(), TransportError> {
    if display.is_none() {
        log::info!("[WELCOME-CONTROL] creating GPIO display transport on explicit request");
        *display = Some(create_display()?);
    }
    Ok(())
}

fn main() -> ! {
    // The console is a separate detached app in the same image. Welcome logs
    // go through the shared Xous log service and must never own the USB console.
    log_server::init_wait().unwrap();
    #[cfg(feature = "debug-boot")]
    log::set_max_level(log::LevelFilter::Debug);
    #[cfg(not(feature = "debug-boot"))]
    log::set_max_level(log::LevelFilter::Info);

    log::info!("[WELCOME] Starting BaoBaB Welcome; PID {}", xous::process::id());
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 00] log service connected");

    let ticktimer = match Ticktimer::new() {
        Ok(timer) => timer,
        Err(error) => {
            log::error!("[WELCOME-BOOT FAIL] Ticktimer connection failed: {:?}", error);
            loop { xous::yield_slice(); }
        }
    };
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 01] Ticktimer connected");

    let xous_version = ticktimer.get_version();
    log::info!("[WELCOME] Xous version: {}", xous_version);
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 02] system information snapshot preparation");

    let mut snapshot = SystemInfoSnapshot::empty();
    snapshot.device_name = InfoField::build_metadata("BaoBaB");
    snapshot.board_name = InfoField::build_metadata("Dabao");
    snapshot.processor = InfoField::build_metadata("Baochip-1x");
    snapshot.set_xous_version(&xous_version);
    snapshot.set_welcome_version(env!("CARGO_PKG_VERSION"));
    snapshot.firmware_build = InfoField::unknown();
    snapshot.boot1_version = InfoField::unknown();
    snapshot.board_revision = InfoField::unknown();
    snapshot.silicon_revision = InfoField::unknown();
    snapshot.signature_status = InfoField::unavailable();

    // Register the control endpoint before acquiring display hardware. If
    // BIO or GPIO transport setup fails, the console can still query status and retry.
    let xns = xous_names::XousNames::new().expect("Xous names unavailable");
    let control_sid = xns
        .register_name(WELCOME_CONTROL_SERVER, None)
        .expect("Could not register Welcome control server");
    log::info!("[WELCOME] Control server registered: {}", WELCOME_CONTROL_SERVER);

    let mut framebuffer = Framebuffer::default();
    let font = BlitstrGlyphs;
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 06] rendering landscape BaoBaB bird playground");
    let mut current_page = SystemInfoPage::Device;
    // First screen is the passive bird playground; gestures drive poses.
    let mut screen_index = 10u8;
    let mut menu_selection = 0usize;
    baobab_welcome::system_info_view::render_navigation_menu(&font, &mut framebuffer, "BaoBaB / Welcome", &["Bird playground", "System information", "Hardware tests", "System integrity", "Test results"], 0);
    let mut scratch = [0u8; FRAME_BYTES];

    // Passive System Information is the one intentional boot-time display
    // operation. It performs no diagnostics or security tests. Use the
    // physically qualified GPIO/IOX backend; BIO remains an explicit lab
    // selection until its complete readback/lifecycle gates are qualified.
    let mut last_error_code = 0usize;
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 07] acquiring qualified GPIO display transport");
    let mut display: Option<WelcomeDisplay> = match create_display() {
        Ok(mut owner) => {
            #[cfg(feature = "debug-boot")]
            log::debug!("[WELCOME-BOOT 08] presenting passive Welcome bird playground");
            match owner.present(&framebuffer, &mut scratch) {
                Ok(outcome) => {
                    log::info!("[WELCOME-BOOT] Welcome screen presented: {:?}", outcome);
                    Some(owner)
                }
                Err(error) => {
                    last_error_code = display_error_code(error);
                    log::error!("[WELCOME-BOOT FAIL] initial System Information presentation failed: {:?}", error);
                    Some(owner)
                }
            }
        }
        Err(error) => {
            last_error_code = transport_error_code(error);
            log::error!("[WELCOME-BOOT FAIL] GPIO display transport unavailable: {:?}", error);
            None
        }
    };
    log::info!("[WELCOME] Startup sequence finished; entering control loop");
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 09] application remains resident; console remains available");

    // Welcome remains resident. The console can query status or explicitly
    // activate/retry it; no hardware self-tests run automatically.
    // Development UI stays awake; explicit console sleep remains available.
    let mut observed_buttons = 0u16;
    let mut released_buttons = 0u16;
    let mut pending_button_press = 0u16;
    let button_matrix = input_worker::InputWorker::start();
    // Public navigation may be deferred while the normal F7 cooldown runs.
    // Diagnostics remain explicit and synchronous.
    let mut pending_public_frame = false;
    let mut visible_screen_index = screen_index;
    let mut visible_page = current_page;
    use baobab_welcome::diagnostics::{DiagnosticReport, TestId, TestStatus, EvidenceKind};
    let mut report = DiagnosticReport::with_inventory(ticktimer.elapsed_ms());
    let mut report_counts = report.counts();
    let mut next_audio_request_id = 0u32;
    let mut pending_audio: Option<(u32, u64)> = None;
    let mut mmu_page: Option<(xous::MemoryRange, u64)> = None;
    let mut visible_known = display.as_ref().map_or(false, |d| d.controller().state() == ControllerState::Ready);
    loop {
        if let Some((request_id, started)) = pending_audio {
            if ticktimer.elapsed_ms().saturating_sub(started) >= CLIENT_AUDIO_TIMEOUT_MS {
                let elapsed = ticktimer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32;
                if report.finish(TestId::ClientAudio, TestStatus::Inconclusive, EvidenceKind::None, elapsed, 1).is_ok() {
                    log::warn!("[WELCOME-AUDIO] client audio request {} timed out; recorded INCONCLUSIVE", request_id);
                    log::info!("BAOBAB/1 EVENT AUDIO_EXPIRED {}", request_id);
                    report_counts = report.counts();
                }
                pending_audio = None;
                if screen_index == 7 {
                    baobab_welcome::system_info_view::render_audio_result(&font, &mut framebuffer, "No companion response");
                    pending_public_frame = true;
                }
            }
        }
        if mmu_page.as_ref().map_or(false, |(_, start)| ticktimer.elapsed_ms().saturating_sub(*start) >= 5000) {
            if let Some((page, _)) = mmu_page.take() { if xous::unmap_memory(page).is_err() { log::error!("[WELCOME-MMU] timeout cleanup failed"); } }
        }
        let message = match xous::try_receive_message(control_sid) {
            Ok(Some(message)) => message,
            Ok(None) => {
                let action = match button_matrix.next(&ticktimer) {
                    Some(baobab_welcome::input_events::InputDelivery::Button(event)) => {
                        if event.down {
                            pending_button_press = event.mask;
                            Some(event.mask)
                        } else {
                            if pending_button_press == event.mask {
                                released_buttons |= event.mask;
                                if released_buttons == 0x1ff && report.get(TestId::Buttons).map(|r| r.status) != Some(TestStatus::Pass) {
                                    if report.start_attempt(TestId::Buttons).is_ok() {
                                        let _ = report.finish(TestId::Buttons, TestStatus::Pass, EvidenceKind::HardwareReadback, 0, 0);
                                        report_counts = report.counts();
                                        log::info!("[WELCOME-BUTTONS] all nine physical press/release pairs observed");
                                    }
                                }
                            }
                            pending_button_press = 0;
                            None
                        }
                    },
                    Some(baobab_welcome::input_events::InputDelivery::Cancelled { overflow }) => {
                        pending_button_press = 0;
                        log::warn!("[WELCOME-INPUT] cancelled; overflow={}", overflow);
                        None
                    }
                    _ => None,
                };
                if let Some(mask) = action {
                    let action_started_ms = ticktimer.elapsed_ms();
                    observed_buttons |= mask;
                    log::info!("[WELCOME-INPUT] debounced press mask={:03x} observed={:03x} all_nine={}", mask, observed_buttons, released_buttons == 0x1ff);
                    use button_matrix::Button;
                    if screen_index == 10 || screen_index == 11 || screen_index == 12 {
                        let entries: &[&str] = match screen_index {
                            10 => &["Bird playground", "System information", "Hardware tests", "System integrity", "Test results"],
                            11 => &["Device", "Software", "Memory"],
                            _ => &["Buttons", "Haptic", "Display", "Motion", "Audio"],
                        };
                        if mask == Button::Up as u16 { menu_selection = (menu_selection + entries.len() - 1) % entries.len(); }
                        else if mask == Button::Down as u16 { menu_selection = (menu_selection + 1) % entries.len(); }
                        else if mask == Button::Left as u16 { screen_index = 10; menu_selection = 0; }
                        else if mask == Button::Select as u16 {
                            screen_index = match screen_index {
                                10 => [0, 11, 12, 8, 9][menu_selection],
                                11 => [1, 2, 3][menu_selection],
                                _ => [13, 4, 5, 6, 7][menu_selection],
                            };
                            menu_selection = 0;
                        }
                        render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                        pending_public_frame = true;
                    } else if (1..=3).contains(&screen_index) && (mask == Button::Down as u16 || mask == Button::Up as u16) {
                        screen_index = if mask == Button::Up as u16 { if screen_index == 1 { 3 } else { screen_index - 1 } } else { if screen_index == 3 { 1 } else { screen_index + 1 } };
                        current_page = match screen_index { 1 => SystemInfoPage::Device, 2 => SystemInfoPage::Software, _ => SystemInfoPage::MemoryAndProvenance };
                        render_navigation_screen(screen_index, 0, &snapshot, &font, &mut framebuffer, report_counts);
                        pending_public_frame = true;
                    } else if screen_index == 9 && (mask == Button::Select as u16 || mask == Button::Right as u16) {
                        screen_index = 15;
                        menu_selection = 0;
                        render_result_groups(&font, &mut framebuffer, menu_selection);
                        pending_public_frame = true;
                    } else if screen_index == 15 {
                        if mask == Button::Left as u16 {
                            screen_index = 9;
                            render_navigation_screen(9, 0, &snapshot, &font, &mut framebuffer, report_counts);
                        } else if mask == Button::Select as u16 {
                            screen_index = 14;
                            menu_selection *= 64;
                            render_result_detail(&report, menu_selection, &font, &mut framebuffer);
                        } else {
                            if mask == Button::Up as u16 { menu_selection = (menu_selection + 6) % 7; }
                            if mask == Button::Down as u16 { menu_selection = (menu_selection + 1) % 7; }
                            render_result_groups(&font, &mut framebuffer, menu_selection);
                        }
                        pending_public_frame = true;
                    } else if screen_index == 14 {
                        let group = menu_selection / 64;
                        let index = menu_selection % 64;
                        if mask == Button::Left as u16 {
                            screen_index = 15;
                            menu_selection = group;
                            render_result_groups(&font, &mut framebuffer, group);
                        } else {
                            let n = report.records().filter(|r| result_group(r.id) == group).count();
                            if n != 0 {
                                let next = if mask == Button::Up as u16 { (index + n - 1) % n } else if mask == Button::Down as u16 || mask == Button::Right as u16 { (index + 1) % n } else { index };
                                menu_selection = group * 64 + next;
                            }
                            render_result_detail(&report, menu_selection, &font, &mut framebuffer);
                        }
                        pending_public_frame = true;
                    } else if mask == Button::Left as u16 {
                        screen_index = match screen_index { 1..=3 => 11, 4..=7 | 13 => 12, _ => 10 };
                        menu_selection = 0;
                        render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                        pending_public_frame = true;
                    } else if screen_index == 0 {
                        baobab_welcome::system_info_view::render_bird_play(&font, &mut framebuffer, mask);
                        pending_public_frame = true;
                    } else if mask == Button::Select as u16 && screen_index == 13 && visible_screen_index == 13 && visible_known && !pending_public_frame {
                        button_matrix.reset();
                        if let Some(active) = display.as_mut() {
                            let started = ticktimer.elapsed_ms();
                            let result = test_runner::run_button_test(active, &mut framebuffer, &mut scratch, &font, &snapshot, current_page, &button_matrix, &ticktimer);
                            record_button_result(&mut report, &result, ticktimer.elapsed_ms().saturating_sub(started));
                            report_counts = report.counts();
                            if let Err(error) = result { last_error_code = display_error_code(error); }
                        }
                        button_matrix.reset();
                        screen_index = 12;
                        menu_selection = 0;
                        render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                        pending_public_frame = true;
                    } else if mask == Button::Select as u16 && screen_index == 4 && visible_screen_index == 4 && visible_known && !pending_public_frame {
                        button_matrix.reset();
                        let mut trace = String::new();
                        let started = ticktimer.elapsed_ms();
                        let result = haptic_api::Haptic::new().pulse(127, 200, &mut trace);
                        let mut status = if result.is_ok() { TestStatus::Inconclusive } else { TestStatus::Fail };
                        let mut evidence = EvidenceKind::SoftwareReported;
                        if result.is_ok() {
                            if let Some(active) = display.as_mut() {
                                baobab_welcome::system_info_view::render_output_confirmation(&font, &mut framebuffer, "Did you feel vibration?");
                                if active.present_interactive(&framebuffer, &mut scratch).is_ok() {
                                    match test_runner::confirm_output(&button_matrix, &ticktimer) {
                                        Some(yes) => {
                                            status = if yes { TestStatus::Pass } else { TestStatus::Fail };
                                            evidence = EvidenceKind::HumanConfirmed;
                                        }
                                        None => {}
                                    }
                                }
                            }
                        }
                        if report.start_attempt(TestId::Haptic).is_ok() {
                            let _ = report.finish(TestId::Haptic, status, evidence, ticktimer.elapsed_ms().saturating_sub(started) as u32, if status == TestStatus::Fail { 1 } else { 0 });
                        }
                        report_counts = report.counts();
                        log::info!("[WELCOME-HAPTIC] result={:?} evidence={:?}", status, evidence);
                        screen_index = 12;
                        menu_selection = 1;
                        render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                        pending_public_frame = true;
                        visible_known = false;
                        button_matrix.reset();
                    } else if mask == Button::Select as u16 && screen_index == 7 && visible_screen_index == 7 && visible_known && !pending_public_frame {
                        if pending_audio.is_some() {
                            log::warn!("[WELCOME-AUDIO] client audio test already pending");
                        } else {
                            next_audio_request_id = next_audio_request_id.wrapping_add(1).max(1);
                            if report.start_attempt(TestId::ClientAudio).is_ok() {
                                pending_audio = Some((next_audio_request_id, ticktimer.elapsed_ms()));
                                log::info!("BAOBAB/1 EVENT AUDIO_PLAY {} birdsong", next_audio_request_id);
                                baobab_welcome::system_info_view::render_audio_waiting(&font, &mut framebuffer, "Waiting for browser companion");
                                pending_public_frame = true;
                            }
                        }
                    } else if mask == Button::Select as u16 && screen_index == 6 && visible_screen_index == 6 && visible_known && !pending_public_frame {
                        button_matrix.reset();
                        let started = ticktimer.elapsed_ms();
                        if let Some(active) = display.as_mut() {
                            baobab_welcome::system_info_view::render_motion_sampling(&font, &mut framebuffer);
                            if let Err(error) = active.present_interactive(&framebuffer, &mut scratch) {
                                last_error_code = display_error_code(error);
                            }
                        }
                        let mut motion_gravity = false;
                        let mut motion_accel = 0u8;
                        let mut motion_gyro = 0u8;
                        let sample = motion::movement_with_progress(&ticktimer, |step, gravity, accel, gyro| {
                            motion_gravity = gravity;
                            motion_accel = accel;
                            motion_gyro = gyro;
                            if let Some(active) = display.as_mut() {
                                baobab_welcome::system_info_view::render_motion_progress(&font, &mut framebuffer, step, gravity, accel, gyro);
                                if let Err(error) = active.present_interactive(&framebuffer, &mut scratch) {
                                    last_error_code = display_error_code(error);
                                    log::error!("[WELCOME-MOTION] progress refresh failed: {:?}", error);
                                }
                            }
                        });
                        if report.start_attempt(TestId::MotionSensor).is_ok() {
                            let _ = report.finish(TestId::MotionSensor, match sample { Ok(true) => TestStatus::Pass, Ok(false) => TestStatus::Inconclusive, Err(_) => TestStatus::Fail }, EvidenceKind::HardwareReadback, ticktimer.elapsed_ms().saturating_sub(started) as u32, if sample.is_ok() { 0 } else { 1 });
                        }
                        report_counts = report.counts();
                        match sample {
                            Ok(observed) => log::info!("[WELCOME-MOTION] gravity and six-axis movement observed={}; calibration not tested", observed),
                            Err(_) => log::warn!("[WELCOME-MOTION] sample failed"),
                        }
                        screen_index = 16;
                        baobab_welcome::system_info_view::render_motion_result(&font, &mut framebuffer, motion_gravity, motion_accel, motion_gyro);
                        pending_public_frame = true;
                        button_matrix.reset();
                    } else if screen_index == 16 && (mask == Button::Select as u16 || mask == Button::Left as u16) {
                        screen_index = 12;
                        menu_selection = 3;
                        render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                        pending_public_frame = true;
                    } else if mask == Button::Select as u16 && screen_index == 8 && visible_screen_index == 8 && visible_known && !pending_public_frame {
                        button_matrix.reset();
                        integrity::run(&ticktimer, &mut report);
                        report_counts = report.counts();
                        screen_index = 9;
                        baobab_welcome::system_info_view::render_diagnostic_results(&font, &mut framebuffer, report_counts);
                        pending_public_frame = true;
                        button_matrix.reset();
                    } else if mask == Button::Select as u16 && screen_index == 5 && visible_screen_index == 5 && visible_known && !pending_public_frame {
                        if let Some(active) = display.as_mut() {
                            button_matrix.reset();
                            let started = ticktimer.elapsed_ms();
                            let mut evidence = EvidenceKind::SoftwareReported;
                            let status = match test_runner::run_confirmed_test_menu(active, &mut framebuffer, &mut scratch, &font, &snapshot, current_page, &button_matrix, &ticktimer) {
                                Ok(test_runner::TestMenuOutcome::TimedOut) => TestStatus::Skipped,
                                Ok(test_runner::TestMenuOutcome::Completed { .. }) => {
                                    last_error_code = 0;
                                    baobab_welcome::system_info_view::render_output_confirmation(&font, &mut framebuffer, "Were patterns visible?");
                                    match active.present_interactive(&framebuffer, &mut scratch) {
                                        Ok(_) => match test_runner::confirm_output(&button_matrix, &ticktimer) {
                                            Some(yes) => {
                                                evidence = EvidenceKind::HumanConfirmed;
                                                if yes { TestStatus::Pass } else { TestStatus::Fail }
                                            }
                                            None => TestStatus::Inconclusive,
                                        },
                                        Err(error) => {
                                            last_error_code = display_error_code(error);
                                            TestStatus::Inconclusive
                                        }
                                    }
                                }
                                Err(error) => { last_error_code = display_error_code(error); TestStatus::Fail }
                            };
                            if report.start_attempt(TestId::Epaper).is_ok() {
                                let _ = report.finish(TestId::Epaper, status, evidence, ticktimer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32, if status == TestStatus::Fail { 1 } else { 0 });
                            }
                            report_counts = report.counts();
                            log::info!("[WELCOME-EPAPER] result={:?} evidence={:?}", status, evidence);
                            button_matrix.reset();
                            visible_known = false;
                            screen_index = 12;
                            menu_selection = 2;
                            render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                            pending_public_frame = true;
                        }
                    }
                    log::info!("[WELCOME-INPUT] action complete elapsed_ms={}", ticktimer.elapsed_ms().saturating_sub(action_started_ms));

                }
                if pending_public_frame {
                    if let Some(active) = display.as_mut() {
                        let cooldown_ready = active.controller().transport().io().normal_refresh_timestamp()
                            .map_or(true, |last| ticktimer.elapsed_ms().saturating_sub(last) >= baobab_welcome::epaper::MIN_NORMAL_REFRESH_INTERVAL_MS);
                        if !active.requires_interactive_full_refresh() || cooldown_ready {
                            pending_public_frame = false;
                            match active.present_interactive(&framebuffer, &mut scratch) {
                                Ok(outcome) => {
                                    visible_screen_index = screen_index;
                                    visible_page = current_page;
                                    visible_known = true;
                                    // Entering a confirmation screen establishes a new
                                    // input epoch. Discard presses queued before presentation.
                                    // Reset only at diagnostic boundaries, not on every menu selection.
                                    last_error_code = 0;
                                    log::info!("[WELCOME-PRESENT] {:?}", outcome);
                                }
                                Err(error) => { screen_index = visible_screen_index; current_page = visible_page; visible_known = false; last_error_code = display_error_code(error); log::error!("[WELCOME-PRESENT] {:?}", error); }
                            }
                        }
                    }
                }
                // 10ms poll + 20ms debounce keeps input latency bounded;
                // the e-paper's measured BUSY cycle remains the dominant
                // visible update time and is not bypassed.
                let _ = ticktimer.sleep_ms(10);
                continue;
            }
            Err(error) => {
                log::warn!("[WELCOME-CONTROL] receive failed: {:?}", error);
                let _ = ticktimer.sleep_ms(100);
                continue;
            }
        };
        if message.body.id() != CONTROL_STATUS {

            if message.body.id() != CONTROL_BUTTON_RAW {
                button_matrix.reset();
                if pending_public_frame { screen_index = visible_screen_index; current_page = visible_page; }
                pending_public_frame = false;
                // Explicit control operations may replace the optical image.
                visible_known = false;
            }
        }
        match message.body.id() {
            CONTROL_MMU => {
                let requested = message.body.scalar_message().map(|s| s.arg1).unwrap_or(0);
                if mmu_page.is_some() {
                    reply_best_effort(message.sender, 0, requested);
                    continue;
                }
                let mut pages = Vec::new();
                let mut outcome = 0;
                for _ in 0..16 {
                    let Ok(page) = xous::map_memory(None, None, 4096, xous::MemoryFlags::R | xous::MemoryFlags::W) else { break; };
                    if page.as_ptr() as usize == requested {
                        let ptr = page.as_mut_ptr() as *mut u32;
                        unsafe { ptr.write_volatile(0xabcdef01); outcome = if ptr.read_volatile() == 0xabcdef01 { 1 } else { 2 }; }
                        mmu_page = Some((page, ticktimer.elapsed_ms()));
                        break;
                    }
                    pages.push(page);
                }
                for page in pages { if xous::unmap_memory(page).is_err() { outcome = 2; } }
                reply_best_effort(message.sender, outcome, requested);
            }
            CONTROL_MMU_FINISH => {
                let requested = message.body.scalar_message().map(|s| s.arg1).unwrap_or(0);
                let mut outcome = 0;
                if mmu_page.as_ref().map_or(false, |(p, _)| p.as_ptr() as usize == requested) {
                    if let Some((page, _)) = mmu_page.take() {
                        let intact = unsafe { (page.as_ptr() as *const u32).read_volatile() == 0xabcdef01 };
                        outcome = if xous::unmap_memory(page).is_ok() && intact { 1 } else { 2 };
                    }
                }
                reply_best_effort(message.sender, outcome, requested);
            }
            CONTROL_USB_ECHO => {
                if let Some(scalar) = message.body.scalar_message() {
                    reply_best_effort(message.sender, scalar.arg1, 0x4242);
                } else {
                    reply_best_effort(message.sender, 0, 0);
                }
            }
            CONTROL_INTEGRITY => {
                integrity::run(&ticktimer, &mut report);
                let counts = report.counts();
                report_counts = counts;
                log::info!("[WELCOME-REPORT] pass={} fail={} unavailable={}", counts.pass, counts.fail, counts.unavailable);
                reply_best_effort(message.sender, counts.pass as usize, (counts.fail as usize) | ((counts.unavailable as usize) << 8));
            }
            CONTROL_DISPLAY_SLEEP => {
                let result = match display.as_mut() {
                    Some(active) => active.sleep_idle().map_err(display_error_code),
                    None => Err(last_error_code.max(2)),
                };
                match result {
                    Ok(()) => {
                        last_error_code = 0;
                        log::info!("[WELCOME-POWER] explicit display power-off and deep sleep completed");
                    }
                    Err(code) => {
                        last_error_code = code;
                        log::error!("[WELCOME-POWER] explicit display sleep failed; error={}", code);
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                reply_best_effort(message.sender, state, last_error_code);
            }
            CONTROL_BUTTON_RAW => {
                // Console diagnostics sample the same serialized matrix owner.
                let raw = button_matrix.scan_raw(&ticktimer);
                reply_best_effort(message.sender, raw as usize, button_matrix::ButtonMatrix::ambiguous(raw) as usize);
            }
            CONTROL_AUDIO_START => {
                if pending_audio.is_some() {
                    reply_best_effort(message.sender, 0, CLIENT_AUDIO_TIMEOUT_MS as usize);
                } else {
                    next_audio_request_id = next_audio_request_id.wrapping_add(1).max(1);
                    if report.start_attempt(TestId::ClientAudio).is_ok() {
                        pending_audio = Some((next_audio_request_id, ticktimer.elapsed_ms()));
                        log::info!("BAOBAB/1 EVENT AUDIO_PLAY {} birdsong", next_audio_request_id);
                        if screen_index == 7 {
                            baobab_welcome::system_info_view::render_audio_waiting(&font, &mut framebuffer, "Waiting for browser companion");
                            pending_public_frame = true;
                        }
                        reply_best_effort(message.sender, next_audio_request_id as usize, CLIENT_AUDIO_TIMEOUT_MS as usize);
                    } else {
                        reply_best_effort(message.sender, 0, 0);
                    }
                }
            }
            CONTROL_AUDIO_RESULT => {
                let scalar = message.body.scalar_message();
                let id = scalar.map(|m| m.arg1 as u32).unwrap_or(0);
                let status = scalar.map(|m| m.arg2).unwrap_or(0);
                let accepted = if let Some((expected, started)) = pending_audio {
                    if id == expected {
                        let (outcome, evidence, error_code) = match status {
                            1 => (TestStatus::Pass, EvidenceKind::HumanConfirmed, 0),
                            2 => (TestStatus::Fail, EvidenceKind::HumanConfirmed, 2),
                            3 => (TestStatus::Inconclusive, EvidenceKind::None, 3),
                            _ => (TestStatus::Inconclusive, EvidenceKind::None, 4),
                        };
                        let elapsed = ticktimer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32;
                        let ok = report.finish(TestId::ClientAudio, outcome, evidence, elapsed, error_code).is_ok();
                        if ok {
                            pending_audio = None;
                            report_counts = report.counts();
                            log::info!("[WELCOME-AUDIO] client audio request {} result={:?} evidence={:?}", id, outcome, evidence);
                            if screen_index == 7 {
                                baobab_welcome::system_info_view::render_audio_result(&font, &mut framebuffer, match outcome { TestStatus::Pass => "Sound heard", TestStatus::Fail => "No sound heard", _ => "Audio inconclusive" });
                                pending_public_frame = true;
                            }
                        }
                        ok
                    } else { false }
                } else { false };
                reply_best_effort(message.sender, accepted as usize, 0);
            }
            CONTROL_STATUS => {
                let (state, busy_high, tx_level, rx_level) = match display.as_ref() {
                    Some(display) => {
                        let (busy, tx, rx) = display.controller().transport().io().diagnostics();
                        (controller_state_code(display.controller().state()), busy, tx, rx)
                    }
                    None => (0, false, 0, 0),
                };
                let packed = (busy_high as usize)
                    | ((tx_level as usize) << 8)
                    | ((rx_level as usize) << 16)
                    | ((last_error_code & 0xff) << 24);
                log::info!(
                    "[WELCOME-CONTROL] status state={} display_present={} busy={} tx_fifo={} rx_fifo={} last_error={}",
                    state, display.is_some(), busy_high, tx_level, rx_level, last_error_code
                );
                reply_best_effort(message.sender, state, packed );
            }
            CONTROL_ACTIVATE => {
                log::info!("[WELCOME-CONTROL] explicit activation/retry requested by console");
                screen_index = 10;
                menu_selection = 0;
                // Restore the normal Welcome page when explicitly launched
                // after a diagnostic pattern or a previous display fault.
                render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    log::error!("[WELCOME-CONTROL] display transport retry failed: {:?}", error);
                    reply_best_effort(message.sender, 0, last_error_code << 24 );
                    continue;
                }
                let active = display.as_mut().unwrap();
                let result = if active.controller().state() == ControllerState::Fault {
                    active.recover(&framebuffer)
                } else {
                    active.present_interactive(&framebuffer, &mut scratch)
                };
                match result {
                    Ok(outcome) => {
                        last_error_code = 0;
                        visible_screen_index = screen_index;
                        visible_known = true;
                        log::info!("[WELCOME-CONTROL] activation completed: {:?}", outcome);
                        reply_best_effort(
                            message.sender,
                            controller_state_code(active.controller().state()),
                            0,
                         );
                    }
                    Err(error) => {
                        last_error_code = display_error_code(error);
                        log::error!("[WELCOME-CONTROL] activation failed: {:?}", error);
                        let (busy_high, tx_level, rx_level) =
                            active.controller().transport().io().diagnostics();
                        let packed = (busy_high as usize)
                            | ((tx_level as usize) << 8)
                            | ((rx_level as usize) << 16)
                            | ((last_error_code & 0xff) << 24);
                        reply_best_effort(
                            message.sender,
                            controller_state_code(active.controller().state()),
                            packed,
                         );
                    }
                }
            }
            CONTROL_PAGE => {
                let Some(scalar) = message.body.scalar_message() else {
                    reply_best_effort(message.sender, usize::MAX, 0);
                    continue;
                };
                let next_index = match scalar.arg1 {
                    0 => (screen_index + 1) % 14,
                    1 => (screen_index + 13) % 14,
                    _ => {
                        reply_best_effort(message.sender, usize::MAX, 0);
                        continue;
                    }
                };
                let next_page = match next_index {
                    1 => SystemInfoPage::Device,
                    2 => SystemInfoPage::Software,
                    3 => SystemInfoPage::MemoryAndProvenance,
                    _ => current_page,
                };
                match next_index {
                    10..=13 => render_navigation_screen(next_index, 0, &snapshot, &font, &mut framebuffer, report_counts),
                    0 => { baobab_welcome::system_info_view::render_bird_play(&font, &mut framebuffer, 0); }
                    5 => { baobab_welcome::system_info_view::render_test_menu(&font, &mut framebuffer); }
                    9 => { baobab_welcome::system_info_view::render_diagnostic_results(&font, &mut framebuffer, report_counts); }
                    4 | 6 | 7 | 8 => { baobab_welcome::system_info_view::render_diagnostic_stage(&font, &mut framebuffer, next_index); }
                    _ => { render_system_info(&snapshot, next_page, &font, &mut framebuffer); }
                }
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    reply_best_effort(message.sender, 0, last_error_code << 24);
                    continue;
                }
                let active = display.as_mut().unwrap();
                if active.controller().state() == ControllerState::Sleeping {
                    log::info!("[WELCOME-WAKE] console page request waking display from deep sleep; full-refresh base required");
                }
                match active.present_interactive(&framebuffer, &mut scratch) {
                    Ok(outcome) => {
                        screen_index = next_index;
                        menu_selection = 0;
                        visible_screen_index = next_index;
                        visible_page = next_page;
                        visible_known = true;
                        current_page = next_page;
                        last_error_code = 0;
                        log::info!("[WELCOME-CONTROL] screen {} page {:?} refresh completed: {:?}", screen_index, current_page, outcome);
                        reply_best_effort(message.sender, controller_state_code(active.controller().state()), 0);
                    }
                    Err(error) => {
                        last_error_code = display_error_code(error);
                        log::error!("[WELCOME-CONTROL] page refresh failed: {:?}", error);
                        reply_best_effort(message.sender, controller_state_code(active.controller().state()), last_error_code << 24);
                    }
                }
            }
            CONTROL_BUTTON_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    let started = ticktimer.elapsed_ms();
                    let result = test_runner::run_button_test(
                        display.as_mut().unwrap(), &mut framebuffer, &mut scratch,
                        &font, &snapshot, current_page, &button_matrix, &ticktimer,
                    );
                    record_button_result(&mut report, &result, ticktimer.elapsed_ms().saturating_sub(started));
                    report_counts = report.counts();
                    match result {
                        Ok(_) => last_error_code = 0,
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-BUTTONS] test failed: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] button-test reply failed: {:?}", reply_error);
                }
            }
            CONTROL_ANIMATION_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    match test_runner::run_animation_benchmark(
                        display.as_mut().unwrap(), &mut framebuffer, &mut scratch, &font, &ticktimer,
                    ) {
                        Ok((average, maximum)) => {
                            last_error_code = 0;
                            log::info!("[WELCOME-FPS] benchmark complete: average={} max={} (x100 FPS)", average, maximum);
                        }
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-FPS] benchmark failed: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] animation-test reply failed: {:?}", reply_error);
                }
            }
            CONTROL_DISPLAY_TESTS => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    match test_runner::run_display_suite(
                        display.as_mut().unwrap(), &mut framebuffer, &mut scratch,
                        &font, &ticktimer, false,
                    ) {
                        Ok(_) => last_error_code = 0,
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-TEST] display suite failed: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] display-test reply failed: {:?}", reply_error);
                }
            }
            CONTROL_GHOST_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    match test_runner::run_ghost_test(
                        display.as_mut().unwrap(), &mut framebuffer, &mut scratch, &font, &ticktimer,
                    ) {
                        Ok(()) => last_error_code = 0,
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-GHOST] test failed: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] ghost-test reply failed: {:?}", reply_error);
                }
            }
            CONTROL_SECURE_CLEAN => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    log::warn!("[WELCOME-CLEAN] explicit secure_clean requested; dummy display content only");
                    match test_runner::run_secure_clean(display.as_mut().unwrap(), &mut framebuffer, &mut scratch) {
                        Ok(()) => {
                            last_error_code = 0;
                            log::info!("[WELCOME-CLEAN] SECURE CLEAN PASS: black/white F7, both RAM planes verified, host buffers zeroized, power-off complete");
                        }
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-CLEAN] SECURE CLEAN FAILED; service fault latched: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] secure-clean reply failed: {:?}", reply_error);
                }
            }
            CONTROL_FF_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    match test_runner::run_ff_test(
                        display.as_mut().unwrap(), &framebuffer, &mut scratch, &ticktimer,
                    ) {
                        Ok(()) => last_error_code = 0,
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-FF] test failed: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] FF-test reply failed: {:?}", reply_error);
                }
            }
            CONTROL_FAST_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    match test_runner::run_fast_test(
                        display.as_mut().unwrap(), &mut framebuffer, &mut scratch, &font, &ticktimer,
                    ) {
                        Ok(()) => last_error_code = 0,
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-FAST] test failed: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] fast-test reply failed: {:?}", reply_error);
                }
            }
            CONTROL_RAM_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    match test_runner::run_ram_test(
                        display.as_mut().unwrap(), &framebuffer, &mut scratch, &ticktimer,
                    ) {
                        Ok(passed) => {
                            last_error_code = 0;
                            log::info!("[WELCOME-RAM] {}/8 patterns passed", passed);
                        }
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-RAM] test failed: {:?}", error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] RAM-test reply failed: {:?}", reply_error);
                }
            }
            CONTROL_BIO_TEST => {
                match replace_with_bio(&mut display) {
                    Ok(()) => {
                        log::warn!("[WELCOME-BIO-TEST] switched to experimental BIO 500kHz backend");
                        if let Some(active) = display.as_mut() {
                            match test_runner::run_bio_performance_test(
                                active, &mut framebuffer, &mut scratch, &font, &ticktimer,
                            ) {
                                Ok((average, maximum)) => {
                                    last_error_code = 0;
                                    log::info!("[WELCOME-BIO-TEST] PASS average={} max={} (x100 FPS); BIO backend retained",
                                        average, maximum);
                                }
                                Err(error) => {
                                    last_error_code = display_error_code(error);
                                    log::error!("[WELCOME-BIO-TEST] BIO qualification failed: {:?}", error);
                                    log::error!("[WELCOME-BIO-TEST] Retaining transport ownership after fault; reboot before GPIO recovery");
                                }
                            }
                        } else {
                            last_error_code = 1;
                            log::error!("[WELCOME-BIO-TEST] BIO transport creation returned success without a display");
                        }
                    }
                    Err(error) => {
                        last_error_code = transport_error_code(error);
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                reply_best_effort(message.sender, state, last_error_code);
            }
            CONTROL_GPIO_TEST => {
                match replace_with_gpio(&mut display) {
                    Ok(()) => { last_error_code = 0; log::info!("[WELCOME-GPIO] GPIO fallback selected"); }
                    Err(error) => { last_error_code = transport_error_code(error); }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                reply_best_effort(message.sender, state, last_error_code);
            }
            CONTROL_SELFTEST => {
                let test_id = match message.body.scalar_message() {
                    Some(scalar) if scalar.arg1 <= 2 => scalar.arg1,
                    _ => {
                        if let Err(reply_error) = xous::return_scalar2(message.sender, usize::MAX, 0) {
                            log::warn!("[WELCOME-CONTROL] invalid selftest reply failed: {:?}", reply_error);
                        }
                        continue;
                    }
                };
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                } else {
                    match test_runner::run_visual_selftest(
                        display.as_mut().unwrap(), &mut framebuffer, &mut scratch, &font, test_id,
                    ) {
                        Ok(()) => {
                            last_error_code = 0;
                            log::info!("[WELCOME-SELFTEST] visual pattern {} completed", test_id);
                        }
                        Err(error) => {
                            last_error_code = display_error_code(error);
                            log::error!("[WELCOME-SELFTEST] visual pattern {} failed: {:?}", test_id, error);
                        }
                    }
                }
                let state = display.as_ref().map(|d| controller_state_code(d.controller().state())).unwrap_or(0);
                if let Err(reply_error) = xous::return_scalar2(message.sender, state, last_error_code) {
                    log::warn!("[WELCOME-CONTROL] selftest reply failed: {:?}", reply_error);
                }
            }
            _ => {
                log::warn!("[WELCOME-CONTROL] unknown opcode {}", message.body.id());
                reply_best_effort(message.sender, usize::MAX, 0 );
            }
        }
        // Restore ordinary UI after console diagnostics, but never undo explicit
        // sleep or secure cleanup, or overwrite a latched controller fault.
        if matches!(message.body.id(), CONTROL_BUTTON_TEST | CONTROL_DISPLAY_TESTS |
            CONTROL_GHOST_TEST | CONTROL_FAST_TEST | CONTROL_FF_TEST | CONTROL_RAM_TEST |
            CONTROL_BIO_TEST | CONTROL_GPIO_TEST | CONTROL_ANIMATION_TEST | CONTROL_SELFTEST) {
            if last_error_code == 0 {
                if let Some(active) = display.as_mut() {
                    screen_index = 12;
                    menu_selection = 0;
                    render_navigation_screen(screen_index, menu_selection, &snapshot, &font, &mut framebuffer, report_counts);
                    match active.present_interactive(&framebuffer, &mut scratch) {
                        Ok(_) => { visible_screen_index = screen_index; visible_known = true; }
                        Err(error) => { last_error_code = display_error_code(error); visible_known = false; log::error!("[WELCOME-RESTORE] {:?}", error); }
                    }
                }
            }
        }
        if message.body.id() != CONTROL_STATUS && message.body.id() != CONTROL_BUTTON_RAW {
            button_matrix.reset();
            pending_button_press = 0;
        }
    }
}

fn reply_best_effort(sender: xous::MessageSender, first: usize, second: usize) {
    if let Err(error) = xous::return_scalar2(sender, first, second) {
        log::warn!("[WELCOME-CONTROL] console reply unavailable; request may have disconnected: {:?}", error);
    }
}

fn controller_state_code(state: ControllerState) -> usize {
    match state {
        ControllerState::Uninitialized => 0,
        ControllerState::Ready => 1,
        ControllerState::Refreshing => 2,
        ControllerState::Sleeping => 3,
        ControllerState::Fault => 4,
    }
}

fn transport_error_code(error: TransportError) -> usize {
    match error {
        TransportError::Io => 2,
        TransportError::BusyTimeout => 3,
        TransportError::ActivationNotObserved => 4,
    }
}

fn display_error_code(error: DisplayServiceError) -> usize {
    match error {
        DisplayServiceError::ScratchTooSmall => 1,
        DisplayServiceError::SecurityFault => 10,
        DisplayServiceError::Controller(ControllerError::Transport(TransportError::Io)) => 2,
        DisplayServiceError::Controller(ControllerError::Transport(TransportError::BusyTimeout)) => 3,
        DisplayServiceError::Controller(ControllerError::Transport(TransportError::ActivationNotObserved)) => 4,
        DisplayServiceError::Controller(ControllerError::InvalidState) => 5,
        DisplayServiceError::Controller(ControllerError::InvalidRegion) => 6,
        DisplayServiceError::Controller(ControllerError::PayloadLength) => 7,
    }
}

fn render_navigation_screen(
    screen: u8, selection: usize, snapshot: &SystemInfoSnapshot<'_>,
    font: &BlitstrGlyphs, frame: &mut Framebuffer,
    counts: baobab_welcome::diagnostics::StatusCounts,
) {
    use baobab_welcome::system_info_view::*;
    match screen {
        10 => render_navigation_menu(font, frame, "BaoBaB / Welcome", &["Bird playground", "System information", "Hardware tests", "System integrity", "Test results"], selection),
        11 => render_navigation_menu(font, frame, "System information", &["Device", "Software", "Memory"], selection),
        12 => render_navigation_menu(font, frame, "Hardware tests", &["Buttons", "Haptic", "Display", "Motion", "Audio"], selection),
        7 => baobab_welcome::system_info_view::render_audio_menu(font, frame),
        13 => render_navigation_menu(font, frame, "Button test", &["Select: start", "Left: back"], 0),
        0 => render_button_offer(font, frame),
        1..=3 => { render_system_info(snapshot, match screen { 1 => SystemInfoPage::Device, 2 => SystemInfoPage::Software, _ => SystemInfoPage::MemoryAndProvenance }, font, frame); }
        5 => render_test_menu(font, frame),
        9 => render_diagnostic_results(font, frame, counts),
        _ => render_diagnostic_stage(font, frame, screen),
    }
}

fn render_result_detail(
    report: &baobab_welcome::diagnostics::DiagnosticReport,
    index: usize, font: &BlitstrGlyphs, frame: &mut Framebuffer,
) {
    use baobab_welcome::system_info_view::{draw_text, TextStyle};
    use baobab_welcome::display::Color;
    frame.clear(Color::White);
    draw_text(frame, font, 5, 3, "Diagnostic detail", TextStyle::Friendly, 1);
    frame.fill_rect(5, 19, 240, 1, Color::Black);
    let group = index / 64;
    let index = index % 64;
    let records = || report.records().filter(|r| result_group(r.id) == group);
    if let Some(record) = records().nth(index) {
        let name = format!("{:?}", record.id);
        // Split long identifiers at character boundaries (Debug enum names are ASCII).
        let split = name.len().min(24);
        draw_text(frame, font, 5, 23, &name[..split], TextStyle::Friendly, 1);
        draw_text(frame, font, 5, 37, &name[split..], TextStyle::Friendly, 1);
        draw_text(frame, font, 5, 51, &format!("{:?}", record.status), TextStyle::Monospace, 1);
        draw_text(frame, font, 5, 65, &format!("{:?}", record.evidence), TextStyle::Friendly, 1);
        draw_text(frame, font, 5, 79, &format!("{} ms / err {}", record.duration_ms, record.error_code), TextStyle::Monospace, 1);
        draw_text(frame, font, 5, 93, &format!("{}/{}  tries {}", index+1, records().count(), record.attempts), TextStyle::Monospace, 1);
    }
    draw_text(frame, font, 5, 108, "UP/DN  LEFT:BACK", TextStyle::Monospace, 1);
}

fn record_button_result<E>(report: &mut baobab_welcome::diagnostics::DiagnosticReport, result: &Result<bool,E>, elapsed: u64) {
    use baobab_welcome::diagnostics::{TestId, TestStatus, EvidenceKind};
    let (status, code) = match result { Ok(true) => (TestStatus::Pass, 0), Ok(false) => (TestStatus::Inconclusive, 0), Err(_) => (TestStatus::Fail, 1) };
    if report.start_attempt(TestId::Buttons).is_ok() {
        let _ = report.finish(TestId::Buttons, status, EvidenceKind::HardwareReadback, elapsed.min(u32::MAX as u64) as u32, code);
    }
}

const RESULT_GROUPS: [&str; 7] = ["Physical peripherals", "CPU / memory / TRNG", "Software crypto", "Hardware crypto", "BIO / DMA", "Security / firmware", "Client companion"];
fn render_result_groups(font: &BlitstrGlyphs, frame: &mut Framebuffer, selection: usize) {
    baobab_welcome::system_info_view::render_navigation_menu(font, frame, "Result categories", &RESULT_GROUPS, selection);
}
fn result_group(id: baobab_welcome::diagnostics::TestId) -> usize {
    use baobab_welcome::diagnostics::TestId::*;
    match id {
        ClientAudio => 6,
        CpuArithmetic | SchedulerIpc | SramScratch | CpuControlFlow | SramWalkingBits | RramReadOnly | TrngAvailability | TrngHealthStatus | TrngBoundedOutput => 1,
        SoftwareSha256 | SoftwareHmac | SoftwareAes | SoftwareKeccak | SoftwareSecp256k1 => 2,
        CryptoHashKat | CryptoHmacKat | CryptoAesKat | CryptoPublicKeyKat | CryptoSha256Kat | CryptoHmacSha256Kat | CryptoEd25519Kat | CryptoModularArithmeticKat => 3,
        BioCore0 | BioCore1 | BioCore2 | BioCore3 | BioFifo0 | BioFifo1 | BioFifo2 | BioFifo3 | BioResourceRelease | PeripheralUdma | BioBdma | SceDma => 4,
        SecurityStatusReadOnly | FirmwareIdentity | IoxLeaseEnforcement | UsbPermissionRevocation => 5,
        _ => 0,
    }
}
