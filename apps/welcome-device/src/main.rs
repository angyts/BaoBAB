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
    log_server::init_wait().unwrap();
    log::set_max_level(log::LevelFilter::Info);
    log::info!("BaoBaB Welcome starting; PID {}", xous::process::id());

    let ticktimer = Ticktimer::new().expect("Ticktimer unavailable");
    let xous_version = ticktimer.get_version();
    log::info!("Xous version: {}", xous_version);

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

    log::info!("Initialising BIO-backed e-paper transport");
    let io = BioSpiIo::new(Ticktimer::new().expect("Ticktimer unavailable"))
        .expect("Could not claim BIO display resources");
    let transport = SoftSpiTransport::new(io);
    let mut display = DisplayService::new(transport);

    let mut framebuffer = Framebuffer::default();
    let font = BlitstrGlyphs;
    let summary = render_system_info(
        &snapshot,
        SystemInfoPage::Device,
        &font,
        &mut framebuffer,
    );
    let mut scratch = [0u8; FRAME_BYTES];

    match display.present(&framebuffer, &mut scratch) {
        Ok(outcome) => log::info!("Welcome System Information rendered: {:?}, page {:?}", outcome, summary.page),
        Err(error) => log::error!("Welcome e-paper initial render failed: {:?}", error),
    }

    // Keep the display owner alive. Navigation and the other Welcome screens
    // will be added after this first physical rendering is qualified.
    loop {
        ticktimer.sleep_ms(10_000).ok();
    }
}
