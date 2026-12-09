//! Shared, allocation-free bitmap glyph rendering for BaoBAB displays.
use crate::display::{Color, Framebuffer, WIDTH};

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
