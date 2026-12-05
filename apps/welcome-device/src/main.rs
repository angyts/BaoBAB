#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

//! First runnable BaoBaB Welcome device application.
//!
//! This first target is intentionally narrow: one landscape System Information
//! page, rendered through the portable framebuffer/controller and a GPIO-backed
//! PC2 SoftSPI transport. No diagnostic tests are run automatically.

mod gpio_spi;
mod button_matrix;

use baobab_welcome::display::{Color, Framebuffer, FRAME_BYTES};
use baobab_welcome::display_service::{DisplayService, DisplayServiceError};
use baobab_welcome::epaper::{ControllerError, ControllerState, TransportError};
use baobab_welcome::softspi::SoftSpiTransport;
use baobab_welcome::system_info::{InfoField, SystemInfoSnapshot};
use baobab_welcome::system_info_view::{
    render_panel_smoke_pattern, render_system_info, render_button_test, render_walking_bird, render_fps_result, render_test_menu, render_ghost_pattern, GlyphBitmap, GlyphSource, TextStyle,
};
use baobab_welcome::system_info::SystemInfoPage;
use gpio_spi::GpioSpiIo;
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

struct BlitstrGlyphs;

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

type WelcomeDisplay = DisplayService<SoftSpiTransport<GpioSpiIo>>;

/// Construct the display owner on demand. Keeping this retryable is important:
/// if BIO resources are temporarily unavailable, the console must still be
/// able to query Welcome and explicitly retry after the conflict is resolved.
fn create_display() -> Result<WelcomeDisplay, TransportError> {
    let ticktimer = Ticktimer::new().map_err(|_| TransportError::Io)?;
    let io = GpioSpiIo::new(ticktimer)?;
    Ok(DisplayService::new(SoftSpiTransport::new(io)))
}

fn ensure_display(display: &mut Option<WelcomeDisplay>) -> Result<(), TransportError> {
    if display.is_none() {
        log::info!("[WELCOME-CONTROL] creating GPIO-backed display transport on explicit request");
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
    // GPIO/IOX setup fails, the console can still query status and retry.
    let xns = xous_names::XousNames::new().expect("Xous names unavailable");
    let control_sid = xns
        .register_name(WELCOME_CONTROL_SERVER, None)
        .expect("Could not register Welcome control server");
    log::info!("[WELCOME] Control server registered: {}", WELCOME_CONTROL_SERVER);

    let mut framebuffer = Framebuffer::default();
    let font = BlitstrGlyphs;
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 06] rendering landscape Device information framebuffer");
    let mut current_page = SystemInfoPage::Device;
    let summary = render_system_info(
        &snapshot,
        current_page,
        &font,
        &mut framebuffer,
    );
    let mut scratch = [0u8; FRAME_BYTES];
    let mut display: Option<WelcomeDisplay> = None;
    let mut last_error_code = 0usize;

    // Explicit console activation only: leave panel untouched at boot so
    // status and diagnostics are available before the first refresh.
    log::info!("[WELCOME] GPIO baseline ready for explicit epaper retry; no automatic refresh");
    let _ = summary;
    log::info!("[WELCOME] Startup sequence finished; entering control loop");
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 09] application remains resident; console remains available");

    // Welcome remains resident. The console can query status or explicitly
    // activate/retry it; no hardware self-tests run automatically.
    loop {
        let message = xous::receive_message(control_sid).expect("Welcome control receive failed");
        match message.body.id() {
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
                xous::return_scalar2(message.sender, state, packed)
                    .expect("Could not return Welcome status");
            }
            CONTROL_ACTIVATE => {
                log::info!("[WELCOME-CONTROL] explicit activation/retry requested by console");
                // Restore the normal Welcome page when explicitly launched
                // after a diagnostic pattern or a previous display fault.
                render_system_info(&snapshot, current_page, &font, &mut framebuffer);
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    log::error!("[WELCOME-CONTROL] display transport retry failed: {:?}", error);
                    xous::return_scalar2(message.sender, 0, last_error_code << 24)
                        .expect("Could not return Welcome transport retry error");
                    continue;
                }
                let active = display.as_mut().unwrap();
                let result = if active.controller().state() == ControllerState::Fault {
                    active.recover(&framebuffer)
                } else {
                    active.present(&framebuffer, &mut scratch)
                };
                match result {
                    Ok(outcome) => {
                        last_error_code = 0;
                        log::info!("[WELCOME-CONTROL] activation completed: {:?}", outcome);
                        xous::return_scalar2(
                            message.sender,
                            controller_state_code(active.controller().state()),
                            0,
                        )
                        .expect("Could not return Welcome activation result");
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
                        xous::return_scalar2(
                            message.sender,
                            controller_state_code(active.controller().state()),
                            packed,
                        )
                        .expect("Could not return Welcome activation error");
                    }
                }
            }
            CONTROL_PAGE => {
                let scalar = message.body.scalar_message().expect("page command expects scalar arguments");
                current_page = match scalar.arg1 {
                    0 => current_page.next(),
                    1 => current_page.previous(),
                    _ => {
                        xous::return_scalar2(message.sender, usize::MAX, 0)
                            .expect("Could not return invalid page request");
                        continue;
                    }
                };
                render_system_info(&snapshot, current_page, &font, &mut framebuffer);
                log::info!("[WELCOME-CONTROL] page changed to {:?}", current_page);
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    xous::return_scalar2(message.sender, 0, last_error_code << 24)
                        .expect("Could not return page transport error");
                    continue;
                }
                let active = display.as_mut().unwrap();
                match active.present(&framebuffer, &mut scratch) {
                    Ok(outcome) => {
                        last_error_code = 0;
                        log::info!("[WELCOME-CONTROL] page refresh completed: {:?}", outcome);
                        xous::return_scalar2(message.sender, controller_state_code(active.controller().state()), 0)
                            .expect("Could not return page result");
                    }
                    Err(error) => {
                        last_error_code = display_error_code(error);
                        log::error!("[WELCOME-CONTROL] page refresh failed: {:?}", error);
                        xous::return_scalar2(message.sender, controller_state_code(active.controller().state()), last_error_code << 24)
                            .expect("Could not return page error");
                    }
                }
            }
            CONTROL_TEST_MENU => {
                if let Err(error)=ensure_display(&mut display) {
                    last_error_code=transport_error_code(error);
                    xous::return_scalar2(message.sender,0,last_error_code<<24)
                        .expect("Could not return test-menu transport error");
                    continue;
                }
                render_test_menu(&font,&mut framebuffer);
                let active=display.as_mut().unwrap();
                match active.present(&framebuffer,&mut scratch) {
                    Err(error)=>{
                        last_error_code=display_error_code(error);
                        xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                            .expect("Could not return test-menu render error");
                        continue;
                    }
                    Ok(outcome)=>log::info!("[WELCOME-TEST] physical confirmation menu displayed: {:?}",outcome),
                }
                log::warn!("[WELCOME-TEST] waiting up to 30 seconds for debounced Select press and release");
                let matrix=button_matrix::ButtonMatrix::new();
                let mut debouncer=button_matrix::Debouncer::new();
                let started=ticktimer.elapsed_ms();
                let mut select_pressed=false;
                let mut run=false;
                while ticktimer.elapsed_ms().saturating_sub(started)<30_000 {
                    let raw=matrix.scan_raw(&ticktimer);
                    if !button_matrix::ButtonMatrix::ambiguous(raw) {
                        if let Some(stable)=debouncer.update(raw,ticktimer.elapsed_ms()) {
                            if stable&(button_matrix::Button::Select as u16)!=0 {
                                select_pressed=true;
                                log::info!("[WELCOME-TEST] physical Select press accepted; release to confirm");
                            } else if select_pressed && stable==0 {
                                run=true;
                                break;
                            }
                        }
                    }
                    let _=ticktimer.sleep_ms(3);
                }
                matrix.release();
                if run {
                    let cid=xous::connect(control_sid).expect("Could not connect to own Welcome control endpoint");
                    xous::send_message(cid,xous::Message::new_scalar(CONTROL_DISPLAY_TESTS,1,0,0,0))
                        .expect("Could not queue confirmed display test");
                    unsafe { xous::disconnect(cid).expect("Could not disconnect self control CID"); }
                    log::warn!("[WELCOME-TEST] Select press/release confirmed; full suite queued");
                    xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),0)
                        .expect("Could not return test-menu confirmation");
                } else {
                    log::info!("[WELCOME-TEST] no Select confirmation; restoring information page");
                    render_system_info(&snapshot,current_page,&font,&mut framebuffer);
                    let result=active.present(&framebuffer,&mut scratch);
                    xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),if result.is_err(){1}else{0})
                        .expect("Could not return test-menu timeout");
                }
            }
            CONTROL_BUTTON_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    xous::return_scalar2(message.sender, 0, last_error_code << 24)
                        .expect("Could not return button-test transport error");
                    continue;
                }
                log::warn!("[WELCOME-BUTTONS] starting explicit 30-second matrix test");
                let matrix = button_matrix::ButtonMatrix::new();
                let mut debouncer = button_matrix::Debouncer::new();
                // Establish a fresh base before the live screen updates so the
                // test cannot unexpectedly hit the five-partial F7 threshold.
                let active = display.as_mut().unwrap();
                active.invalidate();
                let base_result = active.present(&framebuffer, &mut scratch);
                if let Err(error) = base_result {
                    matrix.release();
                    last_error_code = display_error_code(error);
                    xous::return_scalar2(message.sender, controller_state_code(active.controller().state()), last_error_code)
                        .expect("Could not return button-test base error");
                    continue;
                }
                render_button_test(&font, &mut framebuffer, 0, false);
                if let Err(error) = active.present(&framebuffer, &mut scratch) {
                    matrix.release();
                    last_error_code = display_error_code(error);
                    xous::return_scalar2(message.sender, controller_state_code(active.controller().state()), last_error_code)
                        .expect("Could not return button-test screen error");
                    continue;
                }
                let started = ticktimer.elapsed_ms();
                let mut last_rendered = 0u16;
                let mut rendered_updates = 1u8;
                let mut ambiguous_seen = false;
                while ticktimer.elapsed_ms().saturating_sub(started) < 30_000 {
                    let raw = matrix.scan_raw(&ticktimer);
                    let ambiguous = button_matrix::ButtonMatrix::ambiguous(raw);
                    if ambiguous && !ambiguous_seen {
                        log::warn!("[WELCOME-BUTTONS] ambiguous/ghost matrix combination raw=0x{:03x}", raw);
                        ambiguous_seen = true;
                    }
                    if !ambiguous {
                        ambiguous_seen = false;
                        if let Some(stable) = debouncer.update(raw, ticktimer.elapsed_ms()) {
                            log::info!("[WELCOME-BUTTONS] stable state 0x{:03x}", stable);
                            last_rendered = stable;
                            if rendered_updates < 4 {
                                render_button_test(&font, &mut framebuffer, stable, false);
                                if let Err(error) = display.as_mut().unwrap().present(&framebuffer, &mut scratch) {
                                    log::error!("[WELCOME-BUTTONS] screen update failed: {:?}", error);
                                    break;
                                }
                                rendered_updates += 1;
                            }
                        }
                    } else if last_rendered != u16::MAX {
                        log::warn!("[WELCOME-BUTTONS] ghost/ambiguous matrix sample; ignored");
                        last_rendered = u16::MAX;
                    }
                    let _ = ticktimer.sleep_ms(3);
                }
                matrix.release();
                render_system_info(&snapshot, current_page, &font, &mut framebuffer);
                let result = display.as_mut().unwrap().present(&framebuffer, &mut scratch);
                log::info!("[WELCOME-BUTTONS] test ended; display restore result={:?}", result);
                xous::return_scalar2(message.sender, controller_state_code(display.as_ref().unwrap().controller().state()), 0)
                    .expect("Could not return button test result");
            }
            CONTROL_ANIMATION_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    xous::return_scalar2(message.sender, 0, last_error_code << 24)
                        .expect("Could not return animation transport error");
                    continue;
                }
                log::warn!("[WELCOME-FPS] starting four-frame walking-bird partial-refresh benchmark");
                let mut elapsed_total = 0u64;
                let mut fastest_ms = u64::MAX;
                for frame_no in 0..4u8 {
                    render_walking_bird(&font, &mut framebuffer, 12 + frame_no as i32 * 48, frame_no);
                    let started = ticktimer.elapsed_ms();
                    let result = display.as_mut().unwrap().present(&framebuffer, &mut scratch);
                    let elapsed = ticktimer.elapsed_ms().saturating_sub(started).max(1);
                    if let Err(error) = result {
                        log::error!("[WELCOME-FPS] frame {} failed: {:?}", frame_no, error);
                        break;
                    }
                    elapsed_total += elapsed;
                    fastest_ms = core::cmp::min(fastest_ms, elapsed);
                    log::info!("[WELCOME-FPS] frame={} refresh_ms={} instantaneous_fps_x100={}",
                        frame_no, elapsed, 100_000 / elapsed);
                }
                let average_x100 = if elapsed_total == 0 { 0 } else { 400_000 / elapsed_total };
                let maximum_x100 = if fastest_ms == u64::MAX { 0 } else { 100_000 / fastest_ms.max(1) };
                log::info!("[WELCOME-FPS] frames=4 total_ms={} average_fps_x100={} max_observed_fps_x100={}",
                    elapsed_total, average_x100, maximum_x100);
                render_fps_result(&font, &mut framebuffer, average_x100 as u32, maximum_x100 as u32);
                let active=display.as_mut().unwrap();
                let result_screen=active.present(&framebuffer,&mut scratch);
                log::info!("[WELCOME-FPS] result screen present={:?}",result_screen);
                if result_screen.is_ok() {
                    if let Err(error)=active.controller_mut().power_off_and_sleep() {
                        log::error!("[WELCOME-FPS] power-off after benchmark failed: {:?}",error);
                    } else {
                        active.invalidate();
                    }
                }
                xous::return_scalar2(message.sender, controller_state_code(active.controller().state()), 0)
                    .expect("Could not return animation benchmark result");
            }
            CONTROL_DISPLAY_TESTS => {
                let run_animation_after = message.body.scalar_message().map(|scalar| scalar.arg1 == 1).unwrap_or(false);
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    xous::return_scalar2(message.sender, 0, last_error_code << 24)
                        .expect("Could not return display-test transport error");
                    continue;
                }
                log::warn!("[WELCOME-TEST] starting controlled display suite; F7 refresh interval remains enforced");
                let active = display.as_mut().unwrap();
                let mut failed = false;
                for (name, color) in [("full-white", Color::White), ("full-black", Color::Black)] {
                    framebuffer.clear(color);
                    active.invalidate();
                    let started = ticktimer.elapsed_ms();
                    match active.present(&framebuffer, &mut scratch) {
                        Ok(outcome) => log::info!("[WELCOME-TEST] {} elapsed_ms={} outcome={:?}", name, ticktimer.elapsed_ms().saturating_sub(started), outcome),
                        Err(error) => { log::error!("[WELCOME-TEST] {} FAILED: {:?}", name, error); failed=true; break; }
                    }
                }
                // Five FC updates are the qualified maximum before the next F7.
                if !failed {
                    framebuffer.clear(Color::White);
                    for (x,y) in [(-10,-10),(240,-10),(-10,112),(240,112)] {
                        framebuffer.fill_rect(x,y,20,20,Color::Black);
                    }
                    let started=ticktimer.elapsed_ms();
                    match active.present(&framebuffer,&mut scratch) {
                        Ok(outcome)=>log::info!("[WELCOME-TEST] clipping/corner-pattern elapsed_ms={} outcome={:?}",ticktimer.elapsed_ms().saturating_sub(started),outcome),
                        Err(error)=>{log::error!("[WELCOME-TEST] clipping-pattern FAILED: {:?}",error);failed=true;}
                    }
                }
                if !failed {
                    for (index,x) in [24,128].iter().copied().enumerate() {
                        framebuffer.clear(Color::White);
                        framebuffer.fill_rect(x,48,24,24,Color::Black);
                        let started=ticktimer.elapsed_ms();
                        match active.present(&framebuffer,&mut scratch) {
                            Ok(outcome)=>log::info!("[WELCOME-TEST] regional-square step={} x={} elapsed_ms={} outcome={:?}",index,x,ticktimer.elapsed_ms().saturating_sub(started),outcome),
                            Err(error)=>{log::error!("[WELCOME-TEST] regional-square FAILED: {:?}",error);failed=true;break;}
                        }
                    }
                }
                if !failed {
                    render_walking_bird(&font,&mut framebuffer,100,0);
                    let started=ticktimer.elapsed_ms();
                    match active.present(&framebuffer,&mut scratch) {
                        Ok(outcome)=>log::info!("[WELCOME-TEST] final-FC walking-bird graphics pattern elapsed_ms={} outcome={:?}",ticktimer.elapsed_ms().saturating_sub(started),outcome),
                        Err(error)=>{log::error!("[WELCOME-TEST] final FC pattern FAILED: {:?}",error);failed=true;}
                    }
                }
                if !failed {
                    let started=ticktimer.elapsed_ms();
                    match active.controller_mut().refresh_fast_full_with_temperature_override(framebuffer.as_bytes()) {
                        Ok(())=>log::info!("[WELCOME-TEST] D7 temperature-override full refresh elapsed_ms={}",ticktimer.elapsed_ms().saturating_sub(started)),
                        Err(error)=>{log::error!("[WELCOME-TEST] D7 FAILED: {:?}",error);failed=true;}
                    }
                }
                if !failed {
                    log::warn!("[WELCOME-TEST] starting 8-pattern x 2-plane controller RAM verification");
                    let mut readback=[0u8;FRAME_BYTES+1];
                    for plane in 0..2u8 {
                        for pattern_id in 0..4u8 {
                            for (index,byte) in scratch.iter_mut().enumerate() {
                                *byte=match pattern_id {0=>0x00,1=>0xff,2=>if index&1==0 {0xaa}else{0x55},_=>index as u8};
                            }
                            let started=ticktimer.elapsed_ms();
                            match active.controller_mut().verify_ram_plane(plane,&scratch,&mut readback) {
                                Ok(())=>log::info!("[WELCOME-TEST] RAM plane={} pattern={} PASS elapsed_ms={}",
                                    plane,pattern_id,ticktimer.elapsed_ms().saturating_sub(started)),
                                Err(error)=>{log::error!("[WELCOME-TEST] RAM plane={} pattern={} FAILED: {:?}",plane,pattern_id,error);failed=true;break;}
                            }
                        }
                        if failed {break;}
                    }
                    if !failed {
                        for plane in 0..2u8 {
                            if let Err(error)=active.controller_mut().verify_ram_plane(plane,framebuffer.as_bytes(),&mut readback) {
                                log::error!("[WELCOME-TEST] RAM framebuffer restore plane={} FAILED: {:?}",plane,error);
                                failed=true;
                                break;
                            }
                        }
                    }
                }
                if !failed {
                    let started=ticktimer.elapsed_ms();
                    match active.controller_mut().power_off_and_sleep() {
                        Ok(())=>log::info!("[WELCOME-TEST] controller power-off and deep sleep elapsed_ms={}",ticktimer.elapsed_ms().saturating_sub(started)),
                        Err(error)=>{log::error!("[WELCOME-TEST] power-off/sleep FAILED: {:?}",error);failed=true;}
                    }
                    active.invalidate();
                }
                last_error_code=if failed {8}else{0};
                log::info!("[WELCOME-TEST] display suite finished success={}",!failed);
                if !failed && run_animation_after {
                    let cid=xous::connect(control_sid).expect("Could not connect to Welcome control endpoint for FPS benchmark");
                    xous::send_message(cid,xous::Message::new_scalar(CONTROL_ANIMATION_TEST,0,0,0,0))
                        .expect("Could not queue walking-bird FPS benchmark");
                    unsafe { xous::disconnect(cid).expect("Could not disconnect FPS benchmark CID"); }
                    log::info!("[WELCOME-TEST] display suite passed; walking-bird FPS benchmark queued");
                }
                xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                    .expect("Could not return display-test result");
            }
            CONTROL_GHOST_TEST => {
                if let Err(error)=ensure_display(&mut display) {
                    last_error_code=transport_error_code(error);
                    xous::return_scalar2(message.sender,0,last_error_code<<24)
                        .expect("Could not return ghost-test transport error");
                    continue;
                }
                let active=display.as_mut().unwrap();
                if active.controller().state()==ControllerState::Fault {
                    last_error_code=8;
                    xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                        .expect("Could not return ghost-test fault");
                    continue;
                }
                if active.controller().state()!=ControllerState::Ready || !active.tracker_is_valid() {
                    active.invalidate();
                    if let Err(error)=active.present(&framebuffer,&mut scratch) {
                        last_error_code=display_error_code(error);
                        xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                            .expect("Could not establish ghost-test base");
                        continue;
                    }
                }
                let mut failed=false;
                for pattern in 0..4u8 {
                    render_ghost_pattern(&font,&mut framebuffer,pattern);
                    let started=ticktimer.elapsed_ms();
                    match active.present(&framebuffer,&mut scratch) {
                        Ok(outcome)=>log::info!("[WELCOME-GHOST] pattern={} elapsed_ms={} outcome={:?}",
                            pattern,ticktimer.elapsed_ms().saturating_sub(started),outcome),
                        Err(error)=>{last_error_code=display_error_code(error);log::error!("[WELCOME-GHOST] pattern {} failed: {:?}",pattern,error);failed=true;break;}
                    }
                }
                if !failed {
                    if let Err(error)=active.controller_mut().power_off_and_sleep() {
                        last_error_code=display_error_code(DisplayServiceError::Controller(error));
                        log::error!("[WELCOME-GHOST] power-off failed: {:?}",error);
                    } else {active.invalidate();last_error_code=0;}
                }
                xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                    .expect("Could not return ghost-test result");
            }
            CONTROL_SECURE_CLEAN => {
                if let Err(error)=ensure_display(&mut display) {
                    last_error_code=transport_error_code(error);
                    xous::return_scalar2(message.sender,0,last_error_code<<24)
                        .expect("Could not return secure-clean transport error");
                    continue;
                }
                log::warn!("[WELCOME-CLEAN] explicit secure_clean requested; dummy display content only");
                let mut readback=[0u8;FRAME_BYTES+1];
                let active=display.as_mut().unwrap();
                let result=active.secure_clean(&mut framebuffer,&mut scratch,&mut readback);
                match result {
                    Ok(())=>{
                        last_error_code=0;
                        log::info!("[WELCOME-CLEAN] SECURE CLEAN PASS: black/white F7, both RAM planes verified, host buffers zeroized, power-off complete");
                    }
                    Err(error)=>{
                        last_error_code=display_error_code(error);
                        log::error!("[WELCOME-CLEAN] SECURE CLEAN FAILED; service fault latched: {:?}",error);
                    }
                }
                xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                    .expect("Could not return secure-clean result");
            }
            CONTROL_FF_TEST => {
                if let Err(error)=ensure_display(&mut display) {
                    last_error_code=transport_error_code(error);
                    xous::return_scalar2(message.sender,0,last_error_code<<24)
                        .expect("Could not return FF-test transport error");
                    continue;
                }
                let active=display.as_mut().unwrap();
                if active.controller().state()==ControllerState::Fault {
                    last_error_code=8;
                    xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                        .expect("Could not return FF-test fault state");
                    continue;
                }
                if active.controller().state()!=ControllerState::Ready || !active.tracker_is_valid() {
                    active.invalidate();
                    if let Err(error)=active.present(&framebuffer,&mut scratch) {
                        last_error_code=display_error_code(error);
                        xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                            .expect("Could not establish FF-test base");
                        continue;
                    }
                }
                let started=ticktimer.elapsed_ms();
                match active.controller_mut().refresh_partial_ff(framebuffer.as_bytes()) {
                    Ok(())=>log::info!("[WELCOME-FF] reset-based FF full-frame partial refresh elapsed_ms={}",
                        ticktimer.elapsed_ms().saturating_sub(started)),
                    Err(error)=>{
                        last_error_code=display_error_code(DisplayServiceError::Controller(error));
                        log::error!("[WELCOME-FF] partial refresh FAILED: {:?}",error);
                        xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                            .expect("Could not return FF-test failure");
                        continue;
                    }
                }
                match active.controller_mut().power_off_and_sleep() {
                    Ok(())=>{active.invalidate();last_error_code=0;}
                    Err(error)=>{last_error_code=display_error_code(DisplayServiceError::Controller(error));}
                }
                xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                    .expect("Could not return FF-test result");
            }
            CONTROL_FAST_TEST => {
                if let Err(error)=ensure_display(&mut display) {
                    last_error_code=transport_error_code(error);
                    xous::return_scalar2(message.sender,0,last_error_code<<24)
                        .expect("Could not return fast-test transport error");
                    continue;
                }
                let active=display.as_mut().unwrap();
                if active.controller().state()==ControllerState::Ready {
                    if let Err(error)=active.controller_mut().power_off_and_sleep() {
                        last_error_code=display_error_code(DisplayServiceError::Controller(error));
                        xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                            .expect("Could not return fast-test power-off error");
                        continue;
                    }
                    active.invalidate();
                }
                let init_started=ticktimer.elapsed_ms();
                match active.controller_mut().initialize_fast() {
                    Ok(())=>log::info!("[WELCOME-FAST] B1/91 fast initialization completed elapsed_ms={}",
                        ticktimer.elapsed_ms().saturating_sub(init_started)),
                    Err(error)=>{
                        last_error_code=display_error_code(DisplayServiceError::Controller(error));
                        log::error!("[WELCOME-FAST] initialization FAILED: {:?}",error);
                        xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                            .expect("Could not return fast-init failure");
                        continue;
                    }
                }
                render_walking_bird(&font,&mut framebuffer,90,0);
                let refresh_started=ticktimer.elapsed_ms();
                match active.controller_mut().refresh_fast_partial(framebuffer.as_bytes()) {
                    Ok(())=>log::info!("[WELCOME-FAST] C7 refresh completed elapsed_ms={}",
                        ticktimer.elapsed_ms().saturating_sub(refresh_started)),
                    Err(error)=>{
                        last_error_code=display_error_code(DisplayServiceError::Controller(error));
                        log::error!("[WELCOME-FAST] C7 refresh FAILED: {:?}",error);
                        xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                            .expect("Could not return C7 failure");
                        continue;
                    }
                }
                let shutdown=active.controller_mut().power_off_and_sleep();
                if let Err(error)=shutdown {
                    last_error_code=display_error_code(DisplayServiceError::Controller(error));
                    log::error!("[WELCOME-FAST] power-off failed: {:?}",error);
                } else {
                    active.invalidate();
                    last_error_code=0;
                }
                xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                    .expect("Could not return fast-test result");
            }
            CONTROL_RAM_TEST => {
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    xous::return_scalar2(message.sender, 0, last_error_code << 24)
                        .expect("Could not return RAM-test transport error");
                    continue;
                }
                log::warn!("[WELCOME-RAM] explicit RAM test requested; display will not refresh");
                let active=display.as_mut().unwrap();
                let mut readback=[0u8; FRAME_BYTES+1];
                let mut passed=0usize;
                let mut failed=false;
                for plane in 0..2u8 {
                    for pattern_id in 0..4u8 {
                        for (index,byte) in scratch.iter_mut().enumerate() {
                            *byte=match pattern_id {
                                0=>0x00,
                                1=>0xff,
                                2=>if index&1==0 {0xaa}else{0x55},
                                _=>index as u8,
                            };
                        }
                        let started=ticktimer.elapsed_ms();
                        match active.controller_mut().verify_ram_plane(plane,&scratch,&mut readback) {
                            Ok(())=>{
                                passed+=1;
                                log::info!("[WELCOME-RAM] plane={} pattern={} PASS elapsed_ms={}",
                                    plane,pattern_id,ticktimer.elapsed_ms().saturating_sub(started));
                            }
                            Err(error)=>{
                                failed=true;
                                log::error!("[WELCOME-RAM] plane={} pattern={} FAIL: {:?}",plane,pattern_id,error);
                                break;
                            }
                        }
                    }
                    if failed {break;}
                }
                if !failed {
                    for plane in 0..2u8 {
                        if let Err(error)=active.controller_mut().verify_ram_plane(plane,framebuffer.as_bytes(),&mut readback) {
                            failed=true;
                            log::error!("[WELCOME-RAM] restore plane={} FAILED: {:?}",plane,error);
                            break;
                        }
                    }
                }
                last_error_code=if failed {9}else{0};
                log::info!("[WELCOME-RAM] result {}/8 patterns; framebuffer restored={}",passed,!failed);
                xous::return_scalar2(message.sender,controller_state_code(active.controller().state()),last_error_code)
                    .expect("Could not return RAM-test result");
            }
            CONTROL_SELFTEST => {
                let scalar = message.body.scalar_message().expect("e-paper selftest expects scalar arguments");
                match scalar.arg1 {
                    0 => {
                        log::warn!("[WELCOME-SELFTEST] explicit full-white F7 test requested");
                        framebuffer.clear(Color::White);
                    }
                    1 => {
                        log::warn!("[WELCOME-SELFTEST] explicit full-black F7 test requested");
                        framebuffer.clear(Color::Black);
                    }
                    2 => {
                        log::warn!("[WELCOME-SELFTEST] explicit Hello World/rectangle/diagonal F7 test requested");
                        render_panel_smoke_pattern(&font, &mut framebuffer);
                    }
                    _ => {
                        xous::return_scalar2(message.sender, usize::MAX, 0)
                            .expect("Could not return invalid selftest request");
                        continue;
                    }
                }
                if let Err(error) = ensure_display(&mut display) {
                    last_error_code = transport_error_code(error);
                    log::error!("[WELCOME-SELFTEST] display transport retry failed: {:?}", error);
                    xous::return_scalar2(message.sender, 0, last_error_code << 24)
                        .expect("Could not return e-paper selftest transport error");
                    continue;
                }
                let active = display.as_mut().unwrap();
                active.invalidate();
                let result = if active.controller().state() == ControllerState::Fault {
                    active.recover(&framebuffer)
                } else {
                    active.present(&framebuffer, &mut scratch)
                };
                match result {
                    Ok(outcome) => {
                        last_error_code = 0;
                        log::info!("[WELCOME-SELFTEST] full-frame test refresh completed: {:?}", outcome);
                        xous::return_scalar2(
                            message.sender,
                            controller_state_code(active.controller().state()),
                            0,
                        )
                        .expect("Could not return e-paper selftest result");
                    }
                    Err(error) => {
                        last_error_code = display_error_code(error);
                        log::error!("[WELCOME-SELFTEST] full-frame test refresh failed: {:?}", error);
                        let (busy_high, tx_level, rx_level) =
                            active.controller().transport().io().diagnostics();
                        let packed = (busy_high as usize)
                            | ((tx_level as usize) << 8)
                            | ((rx_level as usize) << 16)
                            | ((last_error_code & 0xff) << 24);
                        xous::return_scalar2(
                            message.sender,
                            controller_state_code(active.controller().state()),
                            packed,
                        )
                        .expect("Could not return e-paper selftest error");
                    }
                }
            }
            _ => {
                log::warn!("[WELCOME-CONTROL] unknown opcode {}", message.body.id());
                xous::return_scalar2(message.sender, usize::MAX, 0)
                    .expect("Could not return unknown Welcome opcode");
            }
        }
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
