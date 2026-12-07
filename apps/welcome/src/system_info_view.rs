//! Landscape System Information screen renderer.
//!
//! The screen uses the existing 250x122 logical framebuffer. Font rasterization
//! is injected through GlyphSource so the Xous adapter can use the existing
//! blitstr2 font assets (and later Patrick Hand) without adding another font
//! engine to this crate. The host tests use a tiny deterministic test font.
//!
//! This is passive UI code: it performs no Xous IPC, hardware access or tests.

use crate::display::{Color, Framebuffer, HEIGHT, WIDTH};
use crate::system_info::{
    InfoField, InfoValue, MemoryInfo, Provenance, SystemInfoPage, SystemInfoSnapshot,
};

pub const LEFT_MARGIN: i32 = 5;
pub const RIGHT_MARGIN: i32 = 5;
pub const HEADER_Y: i32 = 3;
pub const HEADER_HEIGHT: i32 = 15;
pub const DIVIDER_Y: i32 = 19;
pub const FIRST_ROW_Y: i32 = 23;
pub const ROW_HEIGHT: i32 = 15;
pub const FOOTER_Y: i32 = 106;
pub const VALUE_X: i32 = 91;
pub const MAX_VALUE_WIDTH: usize = (WIDTH as i32 - VALUE_X - RIGHT_MARGIN) as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextStyle {
    Friendly,
    Monospace,
}

#[derive(Clone, Copy, Debug)]
pub struct GlyphBitmap {
    /// Number of visible columns, from 1 to 16.
    pub width: u8,
    /// Number of visible rows, from 1 to 16.
    pub height: u8,
    /// Horizontal cursor advance, including any desired spacing.
    pub advance: u8,
    /// One u16 per row; bit 15 is the leftmost pixel.
    pub rows: [u16; 16],
}

/// Adapter boundary for a real font. The Xous implementation should source
/// glyphs from blitstr2; a Patrick Hand asset can be added without changing
/// screen layout or the framebuffer.
pub trait GlyphSource {
    fn glyph(&self, ch: char, style: TextStyle) -> Option<GlyphBitmap>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextBounds {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderSummary {
    pub page: SystemInfoPage,
    pub rows_drawn: u8,
    pub text_glyphs_drawn: u16,
}

/// Render one page into a white-cleared landscape framebuffer.
/// The existing FrameTracker/display service can then calculate a partial
/// controller update against the last committed frame.
pub fn render_system_info<F: GlyphSource>(
    snapshot: &SystemInfoSnapshot<'_>,
    page: SystemInfoPage,
    font: &F,
    frame: &mut Framebuffer,
) -> RenderSummary {
    frame.clear(Color::White);

    let title = match page {
        SystemInfoPage::Device => "BaoBaB / Device",
        SystemInfoPage::Software => "BaoBaB / Software",
        SystemInfoPage::MemoryAndProvenance => "BaoBaB / Memory",
    };
    let mut glyph_count = draw_text(frame, font, LEFT_MARGIN, HEADER_Y, title, TextStyle::Friendly, 1);
    // Small original monochrome baobab silhouette, separate from final artwork.
    for (x, y, w, h) in [(232, 9, 4, 9), (226, 6, 16, 4), (229, 3, 10, 5), (224, 17, 20, 1)] {
        frame.fill_rect(x, y, w, h, Color::Black);
    }
    draw_hline(frame, DIVIDER_Y, LEFT_MARGIN, WIDTH as i32 - RIGHT_MARGIN, Color::Black);

    let rows: [(&str, RowValue<'_>); 5] = match page {
        SystemInfoPage::Device => [
            ("Device", RowValue::Text(snapshot.device_name)),
            ("Board", RowValue::Text(snapshot.board_name)),
            ("Board rev", RowValue::Text(snapshot.board_revision)),
            ("Silicon", RowValue::Text(snapshot.silicon_revision)),
            ("Processor", RowValue::Text(snapshot.processor)),
        ],
        SystemInfoPage::Software => [
            ("Xous", RowValue::Text(snapshot.xous_version)),
            ("Boot1", RowValue::Text(snapshot.boot1_version)),
            ("Firmware", RowValue::Text(snapshot.firmware_build)),
            ("Welcome", RowValue::Text(snapshot.welcome_version)),
            ("Build hash", RowValue::Text(snapshot.firmware_hash)),
        ],
        SystemInfoPage::MemoryAndProvenance => [
            ("RAM total", RowValue::Memory(snapshot.memory, MemoryField::Total)),
            ("RAM avail", RowValue::Memory(snapshot.memory, MemoryField::Available)),
            ("RAM source", RowValue::Text(snapshot.memory.source)),
            ("Signature", RowValue::Text(snapshot.signature_status)),
            ("Build source", RowValue::Provenance(snapshot.firmware_hash.provenance)),
        ],
    };

    for (index, (label, value)) in rows.iter().enumerate() {
        let y = FIRST_ROW_Y + index as i32 * ROW_HEIGHT;
        glyph_count += draw_text(frame, font, LEFT_MARGIN, y, label, TextStyle::Friendly, 1);
        draw_text(frame, font, VALUE_X, y, ":", TextStyle::Friendly, 1);
        glyph_count += match value {
            RowValue::Text(field) => draw_field(frame, font, VALUE_X + 7, y, field),
            RowValue::Provenance(provenance) => draw_text(frame, font, VALUE_X + 7, y, provenance_label(*provenance), TextStyle::Monospace, 1),
            RowValue::Memory(memory, which) => match which {
                MemoryField::Total => draw_u32_field(frame, font, VALUE_X + 7, y, memory.total_bytes),
                MemoryField::Available => draw_u32_field(frame, font, VALUE_X + 7, y, memory.available_bytes),
            },
        };
    }

    draw_hline(frame, FOOTER_Y - 3, LEFT_MARGIN, WIDTH as i32 - RIGHT_MARGIN, Color::Black);
    let page_label = match page {
        SystemInfoPage::Device => "1/3",
        SystemInfoPage::Software => "2/3",
        SystemInfoPage::MemoryAndProvenance => "3/3",
    };
    glyph_count += draw_text(frame, font, LEFT_MARGIN, FOOTER_Y, "UP:PREV DN/RT:NEXT LT:BACK", TextStyle::Monospace, 1);
    glyph_count += draw_text(
        frame,
        font,
        WIDTH as i32 - 28,
        FOOTER_Y,
        page_label,
        TextStyle::Monospace,
        1,
    );

    RenderSummary {
        page,
        rows_drawn: 5,
        text_glyphs_drawn: glyph_count,
    }
}

/// Render the explicit physical smoke-test pattern used to qualify the
/// MicroPython screen path: readable "Hello World" text, a rectangle and a
/// diagonal line, all in the 250x122 landscape coordinate system.
pub fn render_panel_smoke_pattern<F: GlyphSource>(font: &F, frame: &mut Framebuffer) -> u16 {
    frame.clear(Color::White);
    let mut glyphs = draw_text(frame, font, 5, 5, "BaoBaB V1.5", TextStyle::Friendly, 1);
    glyphs += draw_text(frame, font, 5, 22, "Hello World", TextStyle::Friendly, 1);

    // Rectangle outline, intentionally kept away from the panel edges.
    frame.fill_rect(5, 43, 64, 1, Color::Black);
    frame.fill_rect(5, 43, 1, 34, Color::Black);
    frame.fill_rect(5, 76, 64, 1, Color::Black);
    frame.fill_rect(68, 43, 1, 34, Color::Black);

    // Simple 45-degree diagonal for orientation/geometry confirmation.
    for step in 0..40 {
        frame.set_pixel(85 + step, 43 + step, Color::Black);
    }
    glyphs
}

#[derive(Clone, Copy)]
enum MemoryField {
    Total,
    Available,
}

#[derive(Clone, Copy)]
enum RowValue<'a> {
    Text(InfoField<&'a str>),
    Memory(MemoryInfo<'a>, MemoryField),
    Provenance(Provenance),
}

fn provenance_label(provenance: Provenance) -> &'static str {
    match provenance {
        Provenance::DeviceReported => "Device reported",
        Provenance::BuildMetadata => "Build metadata",
        Provenance::IndependentlyVerified => "Verified",
        Provenance::Unavailable => "Unavailable",
    }
}

fn draw_field<F: GlyphSource>(
    frame: &mut Framebuffer,
    font: &F,
    x: i32,
    y: i32,
    field: &InfoField<&str>,
) -> u16 {
    match field.value {
        InfoValue::Known(value) => draw_text(frame, font, x, y, value, TextStyle::Monospace, 1),
        InfoValue::Unknown => draw_text(frame, font, x, y, "Unknown", TextStyle::Monospace, 1),
        InfoValue::Unavailable => draw_text(frame, font, x, y, "Unavailable", TextStyle::Monospace, 1),
    }
}

fn draw_u32_field<F: GlyphSource>(
    frame: &mut Framebuffer,
    font: &F,
    x: i32,
    y: i32,
    field: InfoField<u32>,
) -> u16 {
    match field.value {
        InfoValue::Known(value) => {
            let mut bytes = [0u8; 10];
            let text = decimal_u32(value, &mut bytes);
            draw_text(frame, font, x, y, text, TextStyle::Monospace, 1)
        }
        InfoValue::Unknown => draw_text(frame, font, x, y, "Unknown", TextStyle::Monospace, 1),
        InfoValue::Unavailable => draw_text(frame, font, x, y, "Unavailable", TextStyle::Monospace, 1),
    }
}

fn decimal_u32(value: u32, output: &mut [u8; 10]) -> &str {
    let mut value = value;
    let mut cursor = output.len();
    if value == 0 {
        output[9] = b'0';
        return core::str::from_utf8(&output[9..]).unwrap_or("0");
    }
    while value != 0 && cursor != 0 {
        cursor -= 1;
        output[cursor] = b'0' + (value % 10) as u8;
        value /= 10;
    }
    core::str::from_utf8(&output[cursor..]).unwrap_or("0")
}

/// Draw text with clipping at the right edge. Returns the number of glyphs
/// actually drawn. No allocation or Unicode normalization is performed.
pub fn draw_text<F: GlyphSource>(
    frame: &mut Framebuffer,
    font: &F,
    x: i32,
    y: i32,
    text: &str,
    style: TextStyle,
    scale: u8,
) -> u16 {
    if scale == 0 {
        return 0;
    }
    let mut cursor_x = x;
    let mut drawn = 0u16;
    for ch in text.chars() {
        let Some(glyph) = font.glyph(ch, style) else {
            cursor_x += 4 * scale as i32;
            continue;
        };
        if glyph.width == 0 || glyph.width > 16 || glyph.height == 0 || glyph.height > 16 {
            cursor_x = cursor_x.saturating_add(glyph.advance as i32 * scale as i32);
            continue;
        }
        if cursor_x >= WIDTH as i32 || cursor_x + glyph.width as i32 * scale as i32 > WIDTH as i32 {
            break;
        }
        for gy in 0..glyph.height as usize {
            let row = glyph.rows[gy];
            for gx in 0..glyph.width as usize {
                if row & (1 << (15 - gx)) != 0 {
                    for sy in 0..scale as i32 {
                        for sx in 0..scale as i32 {
                            frame.set_pixel(
                                cursor_x + gx as i32 * scale as i32 + sx,
                                y + gy as i32 * scale as i32 + sy,
                                Color::Black,
                            );
                        }
                    }
                }
            }
        }
        cursor_x = cursor_x.saturating_add(glyph.advance as i32 * scale as i32);
        drawn = drawn.saturating_add(1);
    }
    drawn
}

fn draw_hline(frame: &mut Framebuffer, y: i32, x0: i32, x1: i32, color: Color) {
    if y >= 0 && y < HEIGHT as i32 && x0 < x1 {
        frame.fill_rect(x0, y, (x1 - x0) as u32, 1, color);
    }
}


/// Four alternating filled/outline patterns used to inspect partial-refresh
/// ghosting. These are diagnostic images, not a claim of endurance qualification.
pub fn render_ghost_pattern<F: GlyphSource>(font:&F,frame:&mut Framebuffer,index:u8) {
    frame.clear(Color::White);
    draw_text(frame,font,8,5,"GHOST TEST",TextStyle::Friendly,2);
    let mut digits=[0u8;10];
    draw_text(frame,font,214,5,decimal_u32(index as u32,&mut digits),TextStyle::Monospace,1);
    for i in 0..6 {
        let x=8+i*40;
        if (i+index as i32)&1==0 {
            frame.fill_rect(x,35,34,75,Color::Black);
        } else {
            frame.fill_rect(x,35,34,1,Color::Black);
            frame.fill_rect(x,109,34,1,Color::Black);
            frame.fill_rect(x,35,1,75,Color::Black);
            frame.fill_rect(x+33,35,1,75,Color::Black);
        }
    }
}

/// Render the explicit nine-button matrix diagnostic. Bit order matches the
/// qualified row-major scanner: Right, Down, Up, Select, Left, UL, UR, LL, LR.
pub fn render_bird_play<F: GlyphSource>(font: &F, frame: &mut Framebuffer, pose: u16) {
    frame.clear(Color::White);
    draw_text(frame, font, 5, 3, "BaoBaB", TextStyle::Friendly, 1);
    draw_text(frame, font, 5, 108, "LEFT: BACK", TextStyle::Friendly, 1);
    let y = if pose == 4 { 25 } else if pose == 2 { 64 } else { 48 };
    // Original placeholder pixel bird; final artwork can replace this renderer.
    frame.fill_rect(104, y, 32, 24, Color::Black);
    frame.fill_rect(128, y-9, 19, 19, Color::Black);
    frame.fill_rect(139, y-5, 3, 3, Color::White);
    frame.fill_rect(147, y+2, if pose == 8 { 14 } else { 8 }, 4, Color::Black);
    frame.fill_rect(96, if pose == 32 || pose == 4 { y-12 } else { y+8 }, 16, 6, Color::Black);
    frame.fill_rect(132, if pose == 64 || pose == 4 { y-12 } else { y+12 }, 13, 6, Color::Black);
    frame.fill_rect(if pose == 128 { 106 } else { 113 }, y+24, 4, 8, Color::Black);
    frame.fill_rect(if pose == 256 { 135 } else { 125 }, y+24, 4, 8, Color::Black);
    if pose != 8 { frame.fill_rect(163, 79, 4, 4, Color::Black); }
    draw_hline(frame, 96, 20, 230, Color::Black);
}

pub fn render_button_offer<F: GlyphSource>(font: &F, frame: &mut Framebuffer) {
    render_bird_play(font, frame, 0);
}

pub fn render_button_test<F: GlyphSource>(font:&F, frame:&mut Framebuffer, pressed:u16, ambiguous:bool) {
    frame.clear(Color::White);
    draw_text(frame,font,5,3,"BUTTON MATRIX TEST",TextStyle::Friendly,1);
    draw_hline(frame,19,5,245,Color::Black);
    let labels=["RIGHT","DOWN","UP","SELECT","LEFT","UP-L","UP-R","LOW-L","LOW-R"];
    for i in 0..9 {
        let col=(i%3) as i32;
        let row=(i/3) as i32;
        let x=5+col*82;
        let y=24+row*25;
        let active=pressed&(1<<i)!=0;
        frame.fill_rect(x,y,76,20,Color::White);
        frame.fill_rect(x,y,76,1,Color::Black);
        frame.fill_rect(x,y+19,76,1,Color::Black);
        frame.fill_rect(x,y,1,20,Color::Black);
        frame.fill_rect(x+75,y,1,20,Color::Black);
        draw_text(frame,font,x+3,y+6,labels[i],TextStyle::Monospace,1);
        if active {
            // Invert text by clearing its glyph area to white then drawing black
            // would require a reverse glyph API; the solid border and status
            // marker make the pressed state unambiguous.
            frame.fill_rect(x+68,y+6,4,8,Color::Black);
        }
    }
    draw_hline(frame,101,5,245,Color::Black);
    draw_text(frame,font,5,108,if ambiguous {"GHOST / INVALID COMBINATION"} else {"PRESS EACH BUTTON"},TextStyle::Monospace,1);
}

/// Explicit physical confirmation screen. The test suite starts only after a
/// debounced Select press followed by release.
pub fn render_diagnostic_stage<F: GlyphSource>(font: &F, frame: &mut Framebuffer, stage: u8) {
    frame.clear(Color::White);
    let (title, detail) = match stage {
        4 => ("Shake the tree", "Test vibration"),
        6 => ("Balance the bird", "Select then tilt bird"),
        7 => ("Birdsong", "Audio not qualified"),
        8 => ("Know your roots", "Run integrity checks"),
        _ => ("Results", "Run tests for evidence"),
    };
    draw_text(frame,font,5,5,title,TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,40,detail,TextStyle::Friendly,1);
    draw_text(frame,font,5,81,"SELECT: TEST",TextStyle::Monospace,1);
    draw_text(frame,font,5,108,"LEFT: BACK",TextStyle::Monospace,1);
}

pub fn render_output_confirmation<F: GlyphSource>(font: &F, frame: &mut Framebuffer, question: &str) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"BaoBaB / Confirm",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,40,question,TextStyle::Friendly,1);
    draw_text(frame,font,5,65,"UP: YES",TextStyle::Monospace,1);
    draw_text(frame,font,5,85,"DOWN: NO",TextStyle::Monospace,1);
}
pub fn render_diagnostic_results<F: GlyphSource>(font: &F, frame: &mut Framebuffer, counts: crate::diagnostics::StatusCounts) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"BaoBaB / Results",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    let mut digits=[0u8;10];
    for (i,(label,value)) in [("PASS",counts.pass),("FAIL",counts.fail),("UNAVAILABLE",counts.unavailable),("INCONCLUSIVE",counts.inconclusive),("NOT RUN",counts.not_run),("PENDING",counts.pending),("SKIPPED",counts.skipped)].iter().enumerate() {
        let col = if i < 4 { 5 } else { 132 };
        let y = 28 + (i % 4) as i32 * 17;
        draw_text(frame,font,col,y,label,TextStyle::Friendly,1);
        draw_text(frame,font,col+91,y,decimal_u32(*value as u32,&mut digits),TextStyle::Monospace,1);
    }
    draw_hline(frame,103,5,245,Color::Black);
    draw_text(frame,font,5,106,"OK:DETAILS LEFT:HOME",TextStyle::Monospace,1);
}

pub fn render_test_menu<F: GlyphSource>(font:&F,frame:&mut Framebuffer) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"DISPLAY HARDWARE LAB",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,37,"RUN ALL SCREEN TESTS",TextStyle::Monospace,1);
    draw_text(frame,font,5,59,"F7 / FC / D7 / RAM",TextStyle::Monospace,1);
    draw_text(frame,font,5,77,"HOLD SELECT, THEN RELEASE",TextStyle::Monospace,1);
    draw_text(frame,font,5,91,"TO START TEST",TextStyle::Monospace,1);
    draw_text(frame,font,5,108,"LEFT: BACK",TextStyle::Monospace,1);
}

/// Render measured benchmark results. FPS values are scaled by 100 to avoid
/// floating point and keep the no_std renderer deterministic.
pub fn render_fps_result<F: GlyphSource>(font:&F,frame:&mut Framebuffer,average_x100:u32,maximum_x100:u32) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"BIRD REFRESH RESULTS",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    let mut digits=[0u8;10];
    draw_text(frame,font,5,38,"AVG FPS X100",TextStyle::Monospace,1);
    draw_text(frame,font,145,38,decimal_u32(average_x100,&mut digits),TextStyle::Monospace,1);
    draw_text(frame,font,5,66,"MAX FPS X100",TextStyle::Monospace,1);
    draw_text(frame,font,145,66,decimal_u32(maximum_x100,&mut digits),TextStyle::Monospace,1);
    draw_hline(frame,96,5,245,Color::Black);
    draw_text(frame,font,5,105,"100 = 1.00 FPS",TextStyle::Monospace,1);
}

/// Tiny original monochrome walking bird. Frame changes alternate the legs and
/// wing; no copyrighted sprite or external asset is required.
pub fn render_walking_bird<F: GlyphSource>(font:&F, frame:&mut Framebuffer, x:i32, phase:u8) {
    frame.clear(Color::White);
    draw_text(frame,font,5,3,"EPAPER FPS TEST",TextStyle::Friendly,1);
    draw_hline(frame,19,5,245,Color::Black);
    draw_hline(frame,105,5,245,Color::Black);
    // Body and head.
    frame.fill_rect(x,65,25,13,Color::Black);
    frame.fill_rect(x+20,57,11,11,Color::Black);
    // Eye and beak.
    frame.set_pixel(x+27,60,Color::White);
    frame.fill_rect(x+31,61,6,3,Color::Black);
    // Wing alternates between two positions.
    if phase&1==0 { frame.fill_rect(x+7,67,12,5,Color::White); }
    else { frame.fill_rect(x+9,64,10,5,Color::White); }
    // Two walking legs alternate.
    let a=if phase&1==0 {0}else{4};
    frame.fill_rect(x+6,78,2,9,Color::Black);
    frame.fill_rect(x+18,78,2,9,Color::Black);
    frame.fill_rect(x+3+a,86,7,2,Color::Black);
    frame.fill_rect(x+16-a,86,7,2,Color::Black);
    draw_text(frame,font,5,111,"MEASURED REFRESH FPS",TextStyle::Monospace,1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::{FrameTracker, FRAME_BYTES};
    use std::vec::Vec;

    struct TestFont;

    fn test_glyph(width: u8, height: u8, advance: u8, rows5: [u16; 5]) -> GlyphBitmap {
        let mut rows = [0u16; 16];
        rows[..5].copy_from_slice(&rows5);
        GlyphBitmap { width, height, advance, rows }
    }

    impl GlyphSource for TestFont {
        fn glyph(&self, ch: char, _style: TextStyle) -> Option<GlyphBitmap> {
            let rows = [
                0b1110_0000_0000_0000,
                0b1010_0000_0000_0000,
                0b1110_0000_0000_0000,
                0b1010_0000_0000_0000,
                0b1010_0000_0000_0000,
            ];
            if ch == '!' {
                Some(test_glyph(17, 5, 18, rows))
            } else if ch == ' ' {
                Some(test_glyph(1, 5, 3, [0; 5]))
            } else {
                Some(test_glyph(3, 5, 4, rows))
            }
        }
    }

    #[test]
    fn all_pages_render_in_landscape_bounds() {
        let info = SystemInfoSnapshot::empty();
        let mut frame = Framebuffer::default();
        for page in [SystemInfoPage::Device, SystemInfoPage::Software, SystemInfoPage::MemoryAndProvenance] {
            let summary = render_system_info(&info, page, &TestFont, &mut frame);
            assert_eq!(summary.page, page);
            assert_eq!(summary.rows_drawn, 5);
            assert!(summary.text_glyphs_drawn > 0);
            assert_eq!(frame.as_bytes().len(), FRAME_BYTES);
            assert_eq!(frame.pixel(249, 121), Some(Color::White));
        }
    }

    #[test]
    fn panel_smoke_pattern_contains_text_rectangle_and_diagonal_in_landscape() {
        let mut frame = Framebuffer::default();
        let glyphs = render_panel_smoke_pattern(&TestFont, &mut frame);
        assert!(glyphs > 0);
        assert_eq!(frame.pixel(5, 43), Some(Color::Black));
        assert_eq!(frame.pixel(68, 76), Some(Color::Black));
        assert_eq!(frame.pixel(85, 43), Some(Color::Black));
        assert_eq!(frame.pixel(124, 82), Some(Color::Black));
        assert_eq!(frame.pixel(249, 121), Some(Color::White));
    }

    #[test]
    fn known_values_are_drawn_and_change_the_frame() {
        let mut info = SystemInfoSnapshot::empty();
        info.device_name = InfoField::reported("BaoBaB");
        let mut blank = Framebuffer::default();
        let mut known = Framebuffer::default();
        render_system_info(&SystemInfoSnapshot::empty(), SystemInfoPage::Device, &TestFont, &mut blank);
        render_system_info(&info, SystemInfoPage::Device, &TestFont, &mut known);
        assert_ne!(blank.as_bytes(), known.as_bytes());
    }

    #[test]
    fn unknown_and_unavailable_are_rendered_differently() {
        let mut info = SystemInfoSnapshot::empty();
        info.device_name = InfoField::unknown();
        info.board_name = InfoField::unavailable();
        let mut frame = Framebuffer::default();
        render_system_info(&info, SystemInfoPage::Device, &TestFont, &mut frame);
        let mut unknown_frame = Framebuffer::default();
        let mut unavailable_frame = Framebuffer::default();
        let mut only_unknown = SystemInfoSnapshot::empty();
        only_unknown.device_name = InfoField::unknown();
        let mut only_unavailable = SystemInfoSnapshot::empty();
        only_unavailable.device_name = InfoField::unavailable();
        render_system_info(&only_unknown, SystemInfoPage::Device, &TestFont, &mut unknown_frame);
        render_system_info(&only_unavailable, SystemInfoPage::Device, &TestFont, &mut unavailable_frame);
        assert_ne!(unknown_frame.as_bytes(), unavailable_frame.as_bytes());
    }

    #[test]
    fn redraw_produces_a_bounded_dirty_region() {
        let empty = SystemInfoSnapshot::empty();
        let mut changed = empty;
        changed.xous_version = InfoField::build_metadata("v0.9.0");
        let mut previous = Framebuffer::default();
        let mut current = Framebuffer::default();
        render_system_info(&empty, SystemInfoPage::Software, &TestFont, &mut previous);
        render_system_info(&changed, SystemInfoPage::Software, &TestFont, &mut current);
        let dirty = current.dirty_region(&previous).unwrap();
        assert!(dirty.payload_len() <= FRAME_BYTES);
        let mut tracker = FrameTracker::new();
        tracker.commit(&previous);
        assert!(tracker.dirty_region(&current).is_some());
    }

    #[test]
    fn page_labels_and_footer_fit_within_width() {
        let info = SystemInfoSnapshot::empty();
        let mut frame = Framebuffer::default();
        let summary = render_system_info(&info, SystemInfoPage::MemoryAndProvenance, &TestFont, &mut frame);
        assert!(summary.text_glyphs_drawn > 0);
        assert!(MAX_VALUE_WIDTH < WIDTH);
    }

    #[test]
    fn malformed_oversized_glyph_is_rejected_without_panicking() {
        let mut frame = Framebuffer::default();
        assert_eq!(draw_text(&mut frame, &TestFont, 0, 0, "!", TextStyle::Friendly, 1), 0);
        assert_eq!(frame.as_bytes(), Framebuffer::default().as_bytes());
    }

    #[test]
    fn button_test_screen_marks_pressed_key_and_ghost_state() {
        let mut frame=Framebuffer::default();
        render_button_test(&TestFont,&mut frame,1<<3,false);
        assert_eq!(frame.pixel(5+68,24+25+6),Some(Color::Black));
        let mut ghost=Framebuffer::default();
        render_button_test(&TestFont,&mut ghost,0,true);
        assert_ne!(frame.as_bytes(),ghost.as_bytes());
    }

    #[test]
    fn ghost_patterns_are_distinct_and_fit_landscape() {
        let mut frames:Vec<Framebuffer>=Vec::new();
        for index in 0..4 {
            let mut frame=Framebuffer::default();
            render_ghost_pattern(&TestFont,&mut frame,index);
            assert_eq!(frame.as_bytes().len(),FRAME_BYTES);
            frames.push(frame);
        }
        for pair in frames.windows(2) { assert_ne!(pair[0].as_bytes(),pair[1].as_bytes()); }
    }

    #[test]
    fn fps_result_screen_renders_average_and_maximum_values() {
        let mut frame=Framebuffer::default();
        render_fps_result(&TestFont,&mut frame,275,301);
        assert_eq!(frame.as_bytes().len(),FRAME_BYTES);
        let mut other=Framebuffer::default();
        render_fps_result(&TestFont,&mut other,275,1234);
        assert_ne!(frame.as_bytes(),other.as_bytes());
    }

    #[test]
    fn walking_bird_frames_change_pixels_without_leaving_landscape() {
        let mut a=Framebuffer::default();
        let mut b=Framebuffer::default();
        render_walking_bird(&TestFont,&mut a,20,0);
        render_walking_bird(&TestFont,&mut b,24,1);
        assert_ne!(a.as_bytes(),b.as_bytes());
        assert_eq!(a.pixel(249,121),Some(Color::White));
        assert_eq!(b.pixel(249,121),Some(Color::White));
    }

    #[test]
    fn one_hundred_lab_bird_frames_are_visually_distinct_and_in_bounds() {
        let mut previous = Framebuffer::default();
        let mut current = Framebuffer::default();
        render_walking_bird(&TestFont, &mut previous, 5, 0);
        for frame_no in 1..100u8 {
            render_walking_bird(
                &TestFont,
                &mut current,
                5 + frame_no as i32 * 2,
                frame_no,
            );
            assert_ne!(previous.as_bytes(), current.as_bytes(), "frame {frame_no} repeated");
            assert_eq!(current.pixel(249, 121), Some(Color::White));
            core::mem::swap(&mut previous, &mut current);
        }
    }

    #[test]
    fn decimal_formatter_handles_zero_and_maximum() {
        let mut output = [0u8; 10];
        assert_eq!(decimal_u32(0, &mut output), "0");
        assert_eq!(decimal_u32(u32::MAX, &mut output), "4294967295");
    }
}


/// Compact development menu. Five rows fit the physical 250x122 panel.
/// The selection marker avoids inverting large regions on every key press.
pub fn render_navigation_menu<F: GlyphSource>(
    font: &F, frame: &mut Framebuffer, title: &str,
    entries: &[&str], selected: usize,
) {
    frame.clear(Color::White);
    draw_text(frame, font, 5, 3, title, TextStyle::Friendly, 1);
    draw_hline(frame, 19, 5, 245, Color::Black);
    let first = selected.saturating_sub(4);
    for (row, (index, entry)) in entries.iter().enumerate().skip(first).take(5).enumerate() {
        let y = 23 + row as i32 * 16;
        if index == selected {
            draw_text(frame, font, 5, y, ">", TextStyle::Monospace, 1);
        }
        draw_text(frame, font, 20, y, entry, TextStyle::Friendly, 1);
    }
    draw_hline(frame, 103, 5, 245, Color::Black);
    draw_text(frame, font, 5, 106, "UP/DN  OK  LEFT:BACK", TextStyle::Monospace, 1);
}

pub fn render_motion_sampling<F: GlyphSource>(font: &F, frame: &mut Framebuffer) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"Balance the bird",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,34,"Tilt and rotate the device",TextStyle::Friendly,1);
    draw_text(frame,font,5,50,"around all three axes.",TextStyle::Friendly,1);
    draw_text(frame,font,5,75,"SAMPLING FOR 8 SECONDS",TextStyle::Monospace,1);
    draw_text(frame,font,5,106,"PLEASE WAIT",TextStyle::Monospace,1);
}

pub fn render_motion_progress<F: GlyphSource>(font: &F, frame: &mut Framebuffer, step: u8, gravity: bool, accel: u8, gyro: u8) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"Balance the bird",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,27,"Rotate and tilt all axes",TextStyle::Friendly,1);
    for (row, (label, mask)) in [("ACCEL", accel), ("GYRO", gyro)].iter().enumerate() {
        let y = 46 + row as i32 * 17;
        draw_text(frame,font,5,y,label,TextStyle::Monospace,1);
        for (i, axis) in ["X","Y","Z"].iter().enumerate() {
            let x = 85 + i as i32 * 48;
            draw_text(frame,font,x,y,axis,TextStyle::Monospace,1);
            draw_text(frame,font,x+14,y,if *mask & (1 << i) != 0 { "+" } else { "-" },TextStyle::Monospace,1);
        }
    }
    draw_text(frame,font,5,81,if gravity {"Gravity: seen"} else {"Gravity: waiting"},TextStyle::Friendly,1);
    frame.fill_rect(5,101,240,3,Color::White);
    frame.fill_rect(5,101,240u32 * u32::from(step.min(40)) / 40,3,Color::Black);
    draw_text(frame,font,5,108,"SAMPLING: PLEASE WAIT",TextStyle::Monospace,1);
}

pub fn render_audio_menu<F: GlyphSource>(font: &F, frame: &mut Framebuffer) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"Birdsong",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,35,"Connect the browser companion.",TextStyle::Friendly,1);
    draw_text(frame,font,5,53,"Press SELECT to play computer audio.",TextStyle::Friendly,1);
    draw_text(frame,font,5,75,"This does not test a native speaker.",TextStyle::Friendly,1);
    draw_text(frame,font,5,108,"LEFT: BACK",TextStyle::Monospace,1);
}

pub fn render_audio_waiting<F: GlyphSource>(font: &F, frame: &mut Framebuffer, message: &str) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"Birdsong",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,40,"Browser playback requested.",TextStyle::Friendly,1);
    draw_text(frame,font,5,60,message,TextStyle::Friendly,1);
    draw_text(frame,font,5,108,"WAITING FOR CONFIRMATION",TextStyle::Monospace,1);
}

pub fn render_audio_result<F: GlyphSource>(font: &F, frame: &mut Framebuffer, message: &str) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"Birdsong result",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,48,message,TextStyle::Friendly,1);
    draw_text(frame,font,5,108,"LEFT: BACK",TextStyle::Monospace,1);
}

/// Final confirmation for the explicit nine-button qualification.
pub fn render_button_test_complete<F: GlyphSource>(font: &F, frame: &mut Framebuffer, complete: bool) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"Button test complete",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,43,if complete {"9 / 9 buttons PASS"} else {"Button test incomplete"},TextStyle::Friendly,1);
    draw_text(frame,font,5,65,if complete {"All press/release pairs seen"} else {"Some buttons were not confirmed"},TextStyle::Friendly,1);
    draw_text(frame,font,5,108,"SELECT: RETURN TO MENU",TextStyle::Monospace,1);
}

/// A focused result page prevents unrelated NOT RUN inventory entries from
/// being mistaken for failures of the motion sensor.
pub fn render_motion_result<F: GlyphSource>(font: &F, frame: &mut Framebuffer, gravity: bool, accel: u8, gyro: u8) {
    frame.clear(Color::White);
    draw_text(frame,font,5,5,"Motion test result",TextStyle::Friendly,1);
    draw_hline(frame,22,5,245,Color::Black);
    draw_text(frame,font,5,38,if gravity {"Gravity: PASS"} else {"Gravity: NOT SEEN"},TextStyle::Friendly,1);
    for (row, (label, mask)) in [("ACCEL", accel), ("GYRO", gyro)].iter().enumerate() {
        let y = 59 + row as i32 * 17;
        draw_text(frame,font,5,y,label,TextStyle::Monospace,1);
        for (i, axis) in ["X","Y","Z"].iter().enumerate() {
            let x = 85 + i as i32 * 48;
            draw_text(frame,font,x,y,axis,TextStyle::Monospace,1);
            draw_text(frame,font,x+14,y,if *mask & (1 << i) != 0 {"PASS"} else {"--"},TextStyle::Monospace,1);
        }
    }
    draw_text(frame,font,5,108,"SELECT/LEFT: RETURN",TextStyle::Monospace,1);
}
