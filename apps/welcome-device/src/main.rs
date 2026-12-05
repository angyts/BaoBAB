#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

//! First runnable BaoBaB Welcome device application.
//!
//! This first target is intentionally narrow: one landscape System Information
//! page, rendered through the portable framebuffer/controller and a BIO-backed
//! PC2 SoftSPI transport. No diagnostic tests are run automatically.

mod bio_spi;

use baobab_welcome::display::{Framebuffer, FRAME_BYTES};
use baobab_welcome::display_service::DisplayService;
use baobab_welcome::softspi::SoftSpiTransport;
use baobab_welcome::system_info::{InfoField, SystemInfoSnapshot};
use baobab_welcome::system_info_view::{
    render_system_info, GlyphBitmap, GlyphSource, TextStyle,
};
use baobab_welcome::system_info::SystemInfoPage;
use bio_spi::BioSpiIo;
use blitstr2::fonts;
use ticktimer::Ticktimer;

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

    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 03] requesting BIO/IOX display resources");
    log::info!("[WELCOME] Initialising BIO-backed e-paper transport");
    let io = match BioSpiIo::new(Ticktimer::new().expect("Ticktimer unavailable")) {
        Ok(io) => io,
        Err(error) => {
            log::error!("[WELCOME-BOOT FAIL] e-paper transport initialisation failed: {:?}", error);
            // Keep Welcome alive so the console can inspect logs and the user
            // can recover without a crash/restart loop.
            loop { ticktimer.sleep_ms(1_000).ok(); }
        }
    };
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 04] BIO/IOX transport ready");
    let transport = SoftSpiTransport::new(io);
    let mut display = DisplayService::new(transport);
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 05] display controller state machine created");

    let mut framebuffer = Framebuffer::default();
    let font = BlitstrGlyphs;
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 06] rendering landscape Device information framebuffer");
    let summary = render_system_info(
        &snapshot,
        SystemInfoPage::Device,
        &font,
        &mut framebuffer,
    );
    let mut scratch = [0u8; FRAME_BYTES];

    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 07] framebuffer ready; beginning initial full refresh");
    match display.present(&framebuffer, &mut scratch) {
        Ok(outcome) => {
            log::info!("[WELCOME] System Information render completed: {:?}, page {:?}", outcome, summary.page);
            #[cfg(feature = "debug-boot")]
            log::debug!("[WELCOME-BOOT 08] initial display present returned success");
        }
        Err(error) => {
            log::error!("[WELCOME-BOOT FAIL] initial e-paper present failed: {:?}", error);
        }
    }
    log::info!("[WELCOME] Startup sequence finished; entering idle/event loop");
    #[cfg(feature = "debug-boot")]
    log::debug!("[WELCOME-BOOT 09] application remains resident; console remains available");

    // Keep the display owner alive. Navigation and the other Welcome screens
    // will be added after this first physical rendering is qualified.
    loop {
        ticktimer.sleep_ms(10_000).ok();
    }
}
