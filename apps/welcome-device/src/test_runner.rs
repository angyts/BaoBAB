//! Explicit, bounded e-paper and button qualification routines.
//!
//! Keep hardware tests out of the Xous control-loop dispatcher. Each routine
//! owns one test sequence, returns a structured error, and never sends IPC to
//! the Welcome server itself. The caller owns the single reply to the original
//! console request.
use crate::button_matrix::{Button, ButtonMatrix, Debouncer};
use crate::{BlitstrGlyphs, WelcomeDisplay};
use baobab_welcome::display::{Color, Framebuffer, FRAME_BYTES, HEIGHT, WIDTH};
use baobab_welcome::display_service::DisplayServiceError;
use baobab_welcome::epaper::ControllerState;
use baobab_welcome::system_info::{SystemInfoPage, SystemInfoSnapshot};
use baobab_welcome::system_info_view::{
    render_button_test, render_fps_result, render_ghost_pattern, render_panel_smoke_pattern,
    render_system_info, render_test_menu, render_walking_bird,
};
use ticktimer::Ticktimer;

fn ensure_ready(
    display: &mut WelcomeDisplay,
    framebuffer: &Framebuffer,
    scratch: &mut [u8],
) -> Result<(), DisplayServiceError> {
    if display.controller().state() != ControllerState::Ready || !display.tracker_is_valid() {
        let outcome = display.present(framebuffer, scratch)?;
        log::info!("[WELCOME-TEST] established display base: {:?}", outcome);
    }
    Ok(())
}

/// Explicit BIO transport qualification. This uses the already tested
/// MicroPython fast-init sequence (B1/91), a full-frame C7 activation, RAM
/// readback through the temporary GPIO receive path, then a bounded bird FPS
/// benchmark. It never changes the normal F7 cooldown policy.
pub fn run_bio_performance_test(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
    font: &BlitstrGlyphs,
    timer: &Ticktimer,
) -> Result<(u32, u32), DisplayServiceError> {
    log::warn!("[WELCOME-BIO-TEST] BIO 500kHz transport qualification starting");
    let started = timer.elapsed_ms();
    display.controller_mut()
        .initialize_diagnostic(framebuffer.as_bytes())
        .map_err(DisplayServiceError::Controller)?;
    log::info!("[WELCOME-BIO-TEST] controller-only init (no optical refresh) elapsed_ms={}",
        timer.elapsed_ms().saturating_sub(started));

    let started = timer.elapsed_ms();
    display.present_diagnostic_d7(framebuffer)?;
    log::info!("[WELCOME-BIO-TEST] D7 full-frame base refresh elapsed_ms={}",
        timer.elapsed_ms().saturating_sub(started));

    // First hardware gate isolates BIO writes. Hybrid readback requires a
    // separate qualification of CS continuity and SDA direction changes.
    log::warn!("[WELCOME-BIO-TEST] RAM readback not qualified; write-only benchmark");

    // Explicit app test bio is the expendable-panel laboratory benchmark.
    let total_start = timer.elapsed_ms();
    let mut total_ms = 0u64;
    let mut fastest_ms = u64::MAX;
    for frame_no in 0..100u8 {
        render_walking_bird(font, framebuffer, 5 + (frame_no as i32 * 2), frame_no);
        let started = timer.elapsed_ms();
        let outcome = display.present_experimental_fc(framebuffer, scratch)?;
        let elapsed = timer.elapsed_ms().saturating_sub(started).max(1);
        if outcome != baobab_welcome::display_service::PresentOutcome::PartialRefresh {
            return Err(DisplayServiceError::Controller(baobab_welcome::epaper::ControllerError::InvalidState));
        }
        total_ms += elapsed;
        fastest_ms = fastest_ms.min(elapsed);
        if frame_no % 10 == 9 {
            log::info!("[WELCOME-BIO-LAB] frames={} present_ms={} wall_ms={}",
                frame_no + 1, total_ms, timer.elapsed_ms().saturating_sub(total_start));
        }
    }
    let wall_ms = timer.elapsed_ms().saturating_sub(total_start).max(1);
    let average = (10_000_000 / wall_ms) as u32;
    let maximum = (100_000 / fastest_ms) as u32;
    log::info!("[WELCOME-BIO-LAB] 100 frames present_ms={} wall_ms={} sustained_fps_x100={} max_present_fps_x100={}",
        total_ms, wall_ms, average, maximum);
    render_fps_result(font, framebuffer, average, maximum);
    display.present_diagnostic_d7(framebuffer)?;
    Ok((average, maximum))
}

pub fn run_animation_benchmark(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
    font: &BlitstrGlyphs,
    timer: &Ticktimer,
) -> Result<(u32, u32), DisplayServiceError> {
    ensure_ready(display, framebuffer, scratch)?;
    log::warn!("[WELCOME-FPS] starting bounded four-frame walking-bird benchmark");
    let mut elapsed_total = 0u64;
    let mut fastest_ms = u64::MAX;
    let mut completed = 0u32;
    for frame_no in 0..4u8 {
        render_walking_bird(font, framebuffer, 12 + frame_no as i32 * 48, frame_no);
        let started = timer.elapsed_ms();
        let result = display.present(framebuffer, scratch);
        let elapsed = timer.elapsed_ms().saturating_sub(started).max(1);
        match result {
            Ok(outcome) => {
                completed += 1;
                elapsed_total += elapsed;
                fastest_ms = core::cmp::min(fastest_ms, elapsed);
                log::info!("[WELCOME-FPS] frame={} refresh_ms={} outcome={:?} instantaneous_fps_x100={}",
                    frame_no, elapsed, outcome, 100_000 / elapsed);
            }
            Err(error) => {
                log::error!("[WELCOME-FPS] frame {} failed: {:?}", frame_no, error);
                return Err(error);
            }
        }
    }
    if completed == 0 { return Err(DisplayServiceError::ScratchTooSmall); }
    let average_x100 = (completed as u64 * 100_000 / elapsed_total.max(1)) as u32;
    let maximum_x100 = (100_000 / fastest_ms.max(1)) as u32;
    log::info!("[WELCOME-FPS] frames={} total_ms={} average_fps_x100={} max_observed_fps_x100={}",
        completed, elapsed_total, average_x100, maximum_x100);
    render_fps_result(font, framebuffer, average_x100, maximum_x100);
    let result = display.present_diagnostic_d7(framebuffer)?;
    log::info!("[WELCOME-FPS] result screen D7 present={:?}; partial budget reset and panel left awake", result);
    Ok((average_x100, maximum_x100))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestMenuOutcome {
    TimedOut,
    Completed { average_fps_x100: u32, maximum_fps_x100: u32 },
}

/// Render the confirmation menu, wait for a debounced Select press/release,
/// then run the complete suite in this same call stack. No self-IPC or
/// fire-and-forget CID is created, so the original console sender stays valid.
pub fn run_confirmed_test_menu(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
    font: &BlitstrGlyphs,
    snapshot: &SystemInfoSnapshot<'_>,
    page: SystemInfoPage,
    matrix: &crate::input_worker::InputWorker,
    timer: &Ticktimer,
) -> Result<TestMenuOutcome, DisplayServiceError> {
    ensure_ready(display, framebuffer, scratch)?;
    render_test_menu(font, framebuffer);
    display.present_diagnostic_d7(framebuffer)?;
    log::info!("[WELCOME-TEST] confirmation menu displayed with explicit D7 diagnostic refresh");
    log::warn!("[WELCOME-TEST] waiting up to 30 seconds for debounced Select press and release");
    let mut debouncer = Debouncer::new();
    let started = timer.elapsed_ms();
    debouncer.cancel(timer.elapsed_ms());
    let mut select_pressed = false;
    let mut confirmed = false;
    while timer.elapsed_ms().saturating_sub(started) < 30_000 {
        let raw = matrix.scan_raw(timer);
        if ButtonMatrix::ambiguous(raw) || raw.count_ones() > 1 {
            select_pressed = false;
            debouncer.cancel(timer.elapsed_ms());
        } else if let Some(stable) = debouncer.update(raw, timer.elapsed_ms()) {
            if stable == Button::Select as u16 {
                select_pressed = true;
                log::info!("[WELCOME-TEST] physical Select press accepted; release to confirm");
            } else if stable == 0 && select_pressed {
                confirmed = true;
                break;
            } else if stable != 0 {
                select_pressed = false;
            }
        }
        let _ = timer.sleep_ms(3);
    }
    if !confirmed {
        log::info!("[WELCOME-TEST] no Select confirmation; restoring information page");
        render_system_info(snapshot, page, font, framebuffer);
        display.present(framebuffer, scratch)?;
        return Ok(TestMenuOutcome::TimedOut);
    }
    log::warn!("[WELCOME-TEST] Select press/release confirmed; running suite synchronously");
    let Some((average_fps_x100, maximum_fps_x100)) =
        run_display_suite(display, framebuffer, scratch, font, timer, true)? else {
            return Err(DisplayServiceError::ScratchTooSmall);
        };
    Ok(TestMenuOutcome::Completed { average_fps_x100, maximum_fps_x100 })
}

/// The main explicit qualification run. Normal F7 cooldown is not weakened:
/// the suite uses opt-in D7 full-screen diagnostic refreshes and the qualified
/// FC regional path instead of forcing repeated F7 refreshes.
pub fn run_display_suite(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
    font: &BlitstrGlyphs,
    timer: &Ticktimer,
    run_animation: bool,
) -> Result<Option<(u32, u32)>, DisplayServiceError> {
    ensure_ready(display, framebuffer, scratch)?;
    log::warn!("[WELCOME-TEST] display suite: D7 full-screen diagnostics + FC regions; normal F7 cooldown unchanged");

    framebuffer.clear(Color::White);
    let started = timer.elapsed_ms();
    display.present_diagnostic_d7(framebuffer)?;
    log::info!("[WELCOME-TEST] full-white D7 elapsed_ms={}", timer.elapsed_ms().saturating_sub(started));

    framebuffer.clear(Color::Black);
    let started = timer.elapsed_ms();
    display.present_diagnostic_d7(framebuffer)?;
    log::info!("[WELCOME-TEST] full-black D7 elapsed_ms={}", timer.elapsed_ms().saturating_sub(started));

    // The next four updates exercise clipping and regional movement. The
    // D7 full-screen base reset the partial budget, so no hidden F7 is needed.
    framebuffer.clear(Color::White);
    for (x, y) in [(-10, -10), (240, -10), (-10, 112), (240, 112)] {
        framebuffer.fill_rect(x, y, 20, 20, Color::Black);
    }
    // Explicitly touch the final logical row; this catches the one-row
    // landscape clipping regression reported during the first hardware test.
    framebuffer.fill_rect(0, HEIGHT as i32 - 1, WIDTH as u32, 1, Color::Black);
    let started = timer.elapsed_ms();
    let outcome = display.present(framebuffer, scratch)?;
    log::info!("[WELCOME-TEST] clipping/four-corner edge pattern elapsed_ms={} outcome={:?}",
        timer.elapsed_ms().saturating_sub(started), outcome);

    for (index, x) in [24, 128].iter().copied().enumerate() {
        framebuffer.clear(Color::White);
        framebuffer.fill_rect(x, 48, 24, 24, Color::Black);
        let started = timer.elapsed_ms();
        let outcome = display.present(framebuffer, scratch)?;
        log::info!("[WELCOME-TEST] regional-square step={} x={} elapsed_ms={} outcome={:?}",
            index, x, timer.elapsed_ms().saturating_sub(started), outcome);
    }

    log::warn!("[WELCOME-RAM] running 8 patterns across both 4000-byte RAM planes");
    let mut readback = [0u8; FRAME_BYTES + 1];
    for plane in 0..2u8 {
        for pattern_id in 0..4u8 {
            for (index, byte) in scratch[..FRAME_BYTES].iter_mut().enumerate() {
                *byte = match pattern_id {
                    0 => 0x00,
                    1 => 0xff,
                    2 => if index & 1 == 0 { 0xaa } else { 0x55 },
                    _ => index as u8,
                };
            }
            let started = timer.elapsed_ms();
            display.controller_mut()
                .verify_ram_plane(plane, &scratch[..FRAME_BYTES], &mut readback)
                .map_err(DisplayServiceError::Controller)?;
            log::info!("[WELCOME-RAM] plane={} pattern={} PASS elapsed_ms={}",
                plane, pattern_id, timer.elapsed_ms().saturating_sub(started));
        }
    }

    // Restore the exact framebuffer bytes to both controller planes after
    // diagnostic writes. RAM readback does not refresh the optical panel.
    for plane in 0..2u8 {
        display.controller_mut()
            .verify_ram_plane(plane, framebuffer.as_bytes(), &mut readback)
            .map_err(DisplayServiceError::Controller)?;
    }
    log::info!("[WELCOME-RAM] both planes restored to current framebuffer");

    // Establish a fresh full-screen diagnostic base before the animation.
    // This keeps the following four frames plus result screen within the
    // controller's five-partial-update budget.
    display.present_diagnostic_d7(framebuffer)?;
    let animation = if run_animation {
        Some(run_animation_benchmark(display, framebuffer, scratch, font, timer)?)
    } else {
        None
    };
    log::info!("[WELCOME-TEST] display suite completed successfully");
    Ok(animation)
}

pub fn run_ram_test(
    display: &mut WelcomeDisplay,
    framebuffer: &Framebuffer,
    scratch: &mut [u8],
    timer: &Ticktimer,
) -> Result<usize, DisplayServiceError> {
    ensure_ready(display, framebuffer, scratch)?;
    let mut readback = [0u8; FRAME_BYTES + 1];
    let mut passed = 0usize;
    for plane in 0..2u8 {
        for pattern_id in 0..4u8 {
            for (index, byte) in scratch[..FRAME_BYTES].iter_mut().enumerate() {
                *byte = match pattern_id {
                    0 => 0x00,
                    1 => 0xff,
                    2 => if index & 1 == 0 { 0xaa } else { 0x55 },
                    _ => index as u8,
                };
            }
            let started = timer.elapsed_ms();
            display.controller_mut()
                .verify_ram_plane(plane, &scratch[..FRAME_BYTES], &mut readback)
                .map_err(DisplayServiceError::Controller)?;
            passed += 1;
            log::info!("[WELCOME-RAM] plane={} pattern={} PASS elapsed_ms={}",
                plane, pattern_id, timer.elapsed_ms().saturating_sub(started));
        }
    }
    for plane in 0..2u8 {
        display.controller_mut()
            .verify_ram_plane(plane, framebuffer.as_bytes(), &mut readback)
            .map_err(DisplayServiceError::Controller)?;
    }
    log::info!("[WELCOME-RAM] {}/8 patterns passed; both planes restored", passed);
    Ok(passed)
}

pub fn run_button_test(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
    font: &BlitstrGlyphs,
    snapshot: &SystemInfoSnapshot<'_>,
    page: SystemInfoPage,
    matrix: &crate::input_worker::InputWorker,
    timer: &Ticktimer,
) -> Result<bool, DisplayServiceError> {
    let _raw_input = matrix.raw_only();
    ensure_ready(display, framebuffer, scratch)?;
    log::warn!("[WELCOME-BUTTONS] bounded 60-second matrix test; persistent completed-key indicators");
    let mut debouncer = Debouncer::new();
    render_button_test(font, framebuffer, 0, false);
    display.present_diagnostic_d7(framebuffer)?;
    let started = timer.elapsed_ms();
    let mut completed_mask = 0u16;
    let mut last_rendered = 0u16;
    let mut ambiguous_seen = false;
    let mut observed = baobab_welcome::Welcome::new();
    let mut previous = 0u16;
    let mut armed = false;
    debouncer.cancel(timer.elapsed_ms());
    while timer.elapsed_ms().saturating_sub(started) < 60_000 {
        let raw = matrix.scan_raw(timer);
        let ambiguous = ButtonMatrix::ambiguous(raw);
        if ambiguous && !ambiguous_seen {
            log::warn!("[WELCOME-BUTTONS] ambiguous/ghost matrix combination raw=0x{:03x}", raw);
            ambiguous_seen = true;
            armed = false;
            previous = 0;
            observed = baobab_welcome::Welcome::new();
            completed_mask = 0;
            debouncer.cancel(timer.elapsed_ms());
        }
        if !ambiguous {
            ambiguous_seen = false;
            if let Some(stable) = debouncer.update(raw, timer.elapsed_ms()) {
                log::info!("[WELCOME-BUTTONS] stable state 0x{:03x}", stable);
                if !armed {
                    armed = stable == 0;
                } else {
                    for id in 0..9u8 {
                        let bit = 1u16 << id;
                        if (previous ^ stable) & bit != 0 {
                            observed.button(id, stable & bit != 0);
                            if previous & bit != 0 && stable & bit == 0 { completed_mask |= bit; }
                        }
                    }
                }
                previous = stable;
                if completed_mask != last_rendered {
                    render_button_test(font, framebuffer, completed_mask, false);
                    display.present_interactive(framebuffer, scratch)?;
                    last_rendered = completed_mask;
                }
                if observed.buttons_complete() { break; }
            }
        } else if last_rendered != u16::MAX {
            log::warn!("[WELCOME-BUTTONS] ghost/ambiguous sample ignored");
            last_rendered = u16::MAX;
        }
        let _ = timer.sleep_ms(3);
    }
    let complete = observed.buttons_complete();
    log::info!("[WELCOME-BUTTONS] all nine press/release pairs: {}", if complete { "PASS" } else { "INCONCLUSIVE" });
    render_system_info(snapshot, page, font, framebuffer);
    let outcome = display.present_diagnostic_d7(framebuffer)?;
    log::info!("[WELCOME-BUTTONS] test ended; information page restored with D7: {:?}", outcome);
    Ok(complete)
}

pub fn run_ghost_test(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
    font: &BlitstrGlyphs,
    timer: &Ticktimer,
) -> Result<(), DisplayServiceError> {
    ensure_ready(display, framebuffer, scratch)?;
    for pattern in 0..4u8 {
        render_ghost_pattern(font, framebuffer, pattern);
        let started = timer.elapsed_ms();
        let outcome = if pattern == 0 {
            display.present_diagnostic_d7(framebuffer)?
        } else {
            display.present(framebuffer, scratch)?
        };
        log::info!("[WELCOME-GHOST] pattern={} elapsed_ms={} outcome={:?}",
            pattern, timer.elapsed_ms().saturating_sub(started), outcome);
    }
    Ok(())
}

pub fn run_visual_selftest(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
    font: &BlitstrGlyphs,
    test_id: usize,
) -> Result<(), DisplayServiceError> {
    match test_id {
        0 => framebuffer.clear(Color::White),
        1 => framebuffer.clear(Color::Black),
        2 => { render_panel_smoke_pattern(font, framebuffer); }
        _ => return Err(DisplayServiceError::Controller(
            baobab_welcome::epaper::ControllerError::InvalidState
        )),
    }
    display.invalidate();
    let outcome = if display.controller().state() == ControllerState::Fault {
        display.recover(framebuffer)?
    } else {
        display.present(framebuffer, scratch)?
    };
    log::info!("[WELCOME-SELFTEST] visual pattern {} completed: {:?}", test_id, outcome);
    Ok(())
}

pub fn run_secure_clean(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    scratch: &mut [u8],
) -> Result<(), DisplayServiceError> {
    let mut readback = [0u8; FRAME_BYTES + 1];
    display.secure_clean(framebuffer, scratch, &mut readback)
}

pub fn run_fast_test(
    display: &mut WelcomeDisplay,
    framebuffer: &mut Framebuffer,
    _scratch: &mut [u8],
    font: &BlitstrGlyphs,
    timer: &Ticktimer,
) -> Result<(), DisplayServiceError> {
    if display.controller().state() == ControllerState::Ready {
        display.controller_mut().power_off_and_sleep().map_err(DisplayServiceError::Controller)?;
        display.invalidate();
    }
    let started = timer.elapsed_ms();
    display.controller_mut().initialize_fast().map_err(DisplayServiceError::Controller)?;
    log::info!("[WELCOME-FAST] B1/91 initialization elapsed_ms={}", timer.elapsed_ms().saturating_sub(started));
    render_walking_bird(font, framebuffer, 90, 0);
    let started = timer.elapsed_ms();
    display.controller_mut().refresh_fast_partial(framebuffer.as_bytes()).map_err(DisplayServiceError::Controller)?;
    display.commit_external_partial(framebuffer)?;
    log::info!("[WELCOME-FAST] C7 full-frame partial elapsed_ms={}", timer.elapsed_ms().saturating_sub(started));
    Ok(())
}

pub fn run_ff_test(
    display: &mut WelcomeDisplay,
    framebuffer: &Framebuffer,
    scratch: &mut [u8],
    timer: &Ticktimer,
) -> Result<(), DisplayServiceError> {
    ensure_ready(display, framebuffer, scratch)?;
    let started = timer.elapsed_ms();
    display.controller_mut().refresh_partial_ff(framebuffer.as_bytes()).map_err(DisplayServiceError::Controller)?;
    log::info!("[WELCOME-FF] reset-based FF full-frame partial elapsed_ms={}", timer.elapsed_ms().saturating_sub(started));
    Ok(())
}

/** Fresh physical confirmation after the prompt has been presented.
 * Up = yes, Down = no; timeout or cancellation is inconclusive.
 */
pub fn confirm_output(matrix: &crate::input_worker::InputWorker, timer: &Ticktimer) -> Option<bool> {
    use baobab_welcome::input_events::InputDelivery;
    matrix.reset();
    let started = timer.elapsed_ms();
    let mut pressed = 0;
    while timer.elapsed_ms().saturating_sub(started) < 30_000 {
        match matrix.next(timer) {
            Some(InputDelivery::Cancelled { .. }) => pressed = 0,
            Some(InputDelivery::Button(event)) if event.down => pressed = event.mask,
            Some(InputDelivery::Button(event)) => {
                if pressed == event.mask {
                    if pressed == Button::Up as u16 { matrix.reset(); return Some(true); }
                    if pressed == Button::Down as u16 { matrix.reset(); return Some(false); }
                }
                pressed = 0;
            }
            None => {}
        }
        let _ = timer.sleep_ms(10);
    }
    matrix.reset();
    None
}
