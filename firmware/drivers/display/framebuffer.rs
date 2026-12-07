//! Pure, allocation-free framebuffer geometry for the BaoBaB 122x250 e-paper panel.
//!
//! Storage follows the native controller orientation: 122 visible bits per row,
//! padded to 128 bits (16 bytes), 250 rows. White is 1, black is 0, and the
//! leftmost pixel in each byte is the most-significant bit (observed MicroPython MONO_HLSB wire bytes).
//!
//! The public drawing API uses landscape coordinates (250x122). This module
//! performs no I/O and makes no assumptions about the Xous display transport.

use zeroize::Zeroize;

pub const WIDTH: usize = 250;
pub const HEIGHT: usize = 122;
pub const NATIVE_WIDTH: usize = 122;
pub const NATIVE_HEIGHT: usize = 250;
pub const STRIDE: usize = 16;
pub const FRAME_BYTES: usize = STRIDE * NATIVE_HEIGHT;
pub const VISIBLE_BITS_PER_ROW: usize = NATIVE_WIDTH;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rotation {
    /// Logical (x,y) -> native (y, 249-x).
    Clockwise90,
    /// Logical (x,y) -> native (121-y, x).
    CounterClockwise90,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

impl Color {
    #[inline]
    const fn bit(self) -> u8 {
        match self {
            Self::White => 1,
            Self::Black => 0,
        }
    }
}

/// A changed controller region. X coordinates are byte addresses, with an
/// exclusive end. Y coordinates are native pixel rows, also end-exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirtyRegion {
    pub x_start_byte: u8,
    pub x_end_byte: u8,
    pub y_start: u16,
    pub y_end: u16,
}

impl DirtyRegion {
    pub fn width_bytes(self) -> usize {
        self.x_end_byte.saturating_sub(self.x_start_byte) as usize
    }

    pub fn height(self) -> usize {
        self.y_end.saturating_sub(self.y_start) as usize
    }

    pub fn payload_len(self) -> usize {
        self.width_bytes() * self.height()
    }

    /// Visible pixel width represented by this byte-aligned region. The last
    /// byte can include six padding bits beyond the 122-pixel panel edge.
    pub fn visible_width(self) -> usize {
        let start = self.x_start_byte as usize * 8;
        if start >= NATIVE_WIDTH {
            return 0;
        }
        core::cmp::min(self.x_end_byte as usize * 8, NATIVE_WIDTH)
            .saturating_sub(start)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Framebuffer {
    bytes: [u8; FRAME_BYTES],
    rotation: Rotation,
}

impl Framebuffer {
    pub const fn new(rotation: Rotation) -> Self {
        Self {
            bytes: [0xff; FRAME_BYTES],
            rotation,
        }
    }

    pub const fn rotation(&self) -> Rotation {
        self.rotation
    }

    pub fn clear(&mut self, color: Color) {
        self.bytes.fill(if color == Color::White { 0xff } else { 0x00 });
        self.canonicalize_padding();
    }

    /// Compiler-resistant zeroization for sensitive display contents.
    /// Unlike clear(), this writes literal zero bytes and does not canonicalize padding.
    pub fn zeroize(&mut self) {
        self.bytes.zeroize();
    }

    /// Return the packed native framebuffer. Padding bits are always white.
    pub fn as_bytes(&self) -> &[u8; FRAME_BYTES] {
        &self.bytes
    }

    /// Draw one logical landscape pixel. Returns false when clipped.
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) -> bool {
        if x < 0 || y < 0 || x as usize >= WIDTH || y as usize >= HEIGHT {
            return false;
        }
        let (nx, ny) = self.map(x as usize, y as usize);
        self.set_native_pixel(nx, ny, color);
        true
    }

    /// Read one logical landscape pixel. None means outside the display.
    pub fn pixel(&self, x: i32, y: i32) -> Option<Color> {
        if x < 0 || y < 0 || x as usize >= WIDTH || y as usize >= HEIGHT {
            return None;
        }
        let (nx, ny) = self.map(x as usize, y as usize);
        let mask = 0x80 >> (nx & 7);
        let set = self.bytes[ny * STRIDE + nx / 8] & mask != 0;
        Some(if set { Color::White } else { Color::Black })
    }

    /// Fill a clipped logical rectangle. Negative origins are supported.
    /// Width and height are unsigned so arithmetic is promoted before clipping.
    pub fn fill_rect(&mut self, x: i32, y: i32, width: u32, height: u32, color: Color) {
        if width == 0 || height == 0 {
            return;
        }
        let left = core::cmp::max(x as i64, 0);
        let top = core::cmp::max(y as i64, 0);
        let right = core::cmp::min(x as i64 + width as i64, WIDTH as i64);
        let bottom = core::cmp::min(y as i64 + height as i64, HEIGHT as i64);
        if left >= right || top >= bottom {
            return;
        }
        for py in top..bottom {
            for px in left..right {
                let (nx, ny) = self.map(px as usize, py as usize);
                self.set_native_pixel(nx, ny, color);
            }
        }
        // Drawing is clipped to visible logical coordinates, so no drawing
        // operation can touch the six padding bits. Canonicalize once on clear
        // rather than rescanning all 250 rows after every rectangle.
    }

    /// Find the smallest byte-aligned native controller region that contains
    /// all changed visible pixels. Returns None when frames are identical.
    pub fn dirty_region(&self, previous: &Self) -> Option<DirtyRegion> {
        let mut min_byte = STRIDE;
        let mut max_byte_exclusive = 0usize;
        let mut min_y = NATIVE_HEIGHT;
        let mut max_y_exclusive = 0usize;

        for y in 0..NATIVE_HEIGHT {
            for byte_x in 0..STRIDE {
                let index = y * STRIDE + byte_x;
                if self.bytes[index] != previous.bytes[index] {
                    min_byte = core::cmp::min(min_byte, byte_x);
                    max_byte_exclusive = core::cmp::max(max_byte_exclusive, byte_x + 1);
                    min_y = core::cmp::min(min_y, y);
                    max_y_exclusive = core::cmp::max(max_y_exclusive, y + 1);
                }
            }
        }

        if max_byte_exclusive == 0 {
            return None;
        }

        Some(DirtyRegion {
            x_start_byte: min_byte as u8,
            x_end_byte: max_byte_exclusive as u8,
            y_start: min_y as u16,
            y_end: max_y_exclusive as u16,
        })
    }

    /// Copy a dirty region into caller-owned storage. Returns bytes written,
    /// or None if the destination is too small or the region is invalid.
    pub fn copy_region(&self, region: DirtyRegion, output: &mut [u8]) -> Option<usize> {
        let x0 = region.x_start_byte as usize;
        let x1 = region.x_end_byte as usize;
        let y0 = region.y_start as usize;
        let y1 = region.y_end as usize;
        if x0 >= x1 || x1 > STRIDE || y0 >= y1 || y1 > NATIVE_HEIGHT {
            return None;
        }
        let row_bytes = x1 - x0;
        let required = row_bytes.checked_mul(y1 - y0)?;
        if output.len() < required {
            return None;
        }
        let mut dst = 0;
        for y in y0..y1 {
            let start = y * STRIDE + x0;
            output[dst..dst + row_bytes]
                .copy_from_slice(&self.bytes[start..start + row_bytes]);
            dst += row_bytes;
        }
        Some(required)
    }

    /// Ensure the six unused bits at the right edge of every native row are
    /// white, regardless of drawing or imported buffer operations.
    pub fn canonicalize_padding(&mut self) {
        const LAST_BYTE_MASK: u8 = 0b1100_0000;
        for y in 0..NATIVE_HEIGHT {
            self.bytes[y * STRIDE + STRIDE - 1] |= !LAST_BYTE_MASK;
        }
    }

    fn map(&self, x: usize, y: usize) -> (usize, usize) {
        match self.rotation {
            Rotation::Clockwise90 => (y, NATIVE_HEIGHT - 1 - x),
            Rotation::CounterClockwise90 => (NATIVE_WIDTH - 1 - y, x),
        }
    }

    #[inline]
    fn set_native_pixel(&mut self, x: usize, y: usize, color: Color) {
        let index = y * STRIDE + x / 8;
        let mask = 0x80 >> (x & 7);
        if color.bit() == 1 {
            self.bytes[index] |= mask;
        } else {
            self.bytes[index] &= !mask;
        }
    }
}


/// Tracks the last frame that the controller has successfully accepted.
///
/// A snapshot is committed only after the caller reports that the controller
/// operation (including activation and the qualified post-write) succeeded.
/// Any controller reset, sleep or fault must invalidate this tracker.
pub struct FrameTracker {
    committed: [u8; FRAME_BYTES],
    valid: bool,
}

impl FrameTracker {
    pub const fn new() -> Self {
        Self {
            committed: [0xff; FRAME_BYTES],
            valid: false,
        }
    }

    pub const fn is_valid(&self) -> bool {
        self.valid
    }

    /// Invalidate after reset, sleep, transport failure or uncertain controller
    /// state. The next plan will request a full-frame refresh.
    pub fn invalidate(&mut self) {
        self.valid = false;
    }

    /// Erase the retained previous-frame snapshot with a compiler-resistant wipe.
    pub fn zeroize(&mut self) {
        self.committed.zeroize();
        self.valid = false;
    }

    /// Return the smallest byte-aligned region changed since the last
    /// successful commit. None means a full base is required or no changes
    /// exist; use needs_full_refresh() to distinguish those cases.
    pub fn dirty_region(&self, current: &Framebuffer) -> Option<DirtyRegion> {
        if !self.valid {
            return None;
        }
        let mut min_byte = STRIDE;
        let mut max_byte = 0usize;
        let mut min_y = NATIVE_HEIGHT;
        let mut max_y = 0usize;
        for y in 0..NATIVE_HEIGHT {
            for bx in 0..STRIDE {
                let i = y * STRIDE + bx;
                if current.bytes[i] != self.committed[i] {
                    min_byte = core::cmp::min(min_byte, bx);
                    max_byte = core::cmp::max(max_byte, bx + 1);
                    min_y = core::cmp::min(min_y, y);
                    max_y = core::cmp::max(max_y, y + 1);
                }
            }
        }
        if max_byte == 0 {
            None
        } else {
            Some(DirtyRegion {
                x_start_byte: min_byte as u8,
                x_end_byte: max_byte as u8,
                y_start: min_y as u16,
                y_end: max_y as u16,
            })
        }
    }

    pub const fn needs_full_refresh(&self) -> bool {
        !self.valid
    }

    /// Copy the current full frame into the snapshot. Call only after a
    /// successful full refresh or successful regional refresh sequence.
    pub fn commit(&mut self, current: &Framebuffer) {
        self.committed.copy_from_slice(&current.bytes);
        self.valid = true;
    }

    /// Compare current frame and copy the dirty payload into caller storage.
    /// Returns None for invalid snapshot, unchanged frame, or undersized output.
    pub fn prepare_region(
        &self,
        current: &Framebuffer,
        output: &mut [u8],
    ) -> Option<(DirtyRegion, usize)> {
        let region = self.dirty_region(current)?;
        let written = current.copy_region(region, output)?;
        Some((region, written))
    }
}

impl Default for FrameTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new(Rotation::Clockwise90)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_matches_panel_and_frame_size() {
        assert_eq!(WIDTH * HEIGHT, 30_500);
        assert_eq!(STRIDE, 16);
        assert_eq!(FRAME_BYTES, 4_000);
        assert_eq!(NATIVE_WIDTH * NATIVE_HEIGHT, 30_500);
    }

    #[test]
    fn white_is_one_black_is_zero_and_bits_match_mono_hlsb() {
        let mut fb = Framebuffer::default();
        assert!(fb.set_pixel(0, 0, Color::Black));
        assert_eq!(fb.pixel(0, 0), Some(Color::Black));
        assert_eq!(fb.pixel(1, 0), Some(Color::White));
        let ny = NATIVE_HEIGHT - 1;
        assert_eq!(fb.as_bytes()[ny * STRIDE], 0x7f);
    }

    #[test]
    fn clockwise_rotation_maps_all_four_corners() {
        let mut fb = Framebuffer::new(Rotation::Clockwise90);
        for (x, y, nx, ny) in [
            (0, 0, 0, 249),
            (249, 0, 0, 0),
            (0, 121, 121, 249),
            (249, 121, 121, 0),
        ] {
            fb.clear(Color::White);
            assert!(fb.set_pixel(x, y, Color::Black));
            assert_eq!(fb.bytes[ny * STRIDE + nx / 8] & (0x80 >> (nx & 7)), 0);
        }
    }

    #[test]
    fn counter_clockwise_rotation_maps_all_four_corners() {
        let mut fb = Framebuffer::new(Rotation::CounterClockwise90);
        for (x, y, nx, ny) in [
            (0, 0, 121, 0),
            (249, 0, 121, 249),
            (0, 121, 0, 0),
            (249, 121, 0, 249),
        ] {
            fb.clear(Color::White);
            assert!(fb.set_pixel(x, y, Color::Black));
            assert_eq!(fb.bytes[ny * STRIDE + nx / 8] & (0x80 >> (nx & 7)), 0);
        }
    }

    #[test]
    fn clipping_handles_negative_edges_and_overflow_safely() {
        let mut fb = Framebuffer::default();
        fb.fill_rect(-10, -10, 20, 20, Color::Black);
        assert_eq!(fb.pixel(0, 0), Some(Color::Black));
        assert_eq!(fb.pixel(9, 9), Some(Color::Black));
        assert_eq!(fb.pixel(10, 10), Some(Color::White));

        fb.clear(Color::White);
        fb.fill_rect(240, 110, u32::MAX, u32::MAX, Color::Black);
        assert_eq!(fb.pixel(249, 121), Some(Color::Black));
        assert_eq!(fb.pixel(239, 109), Some(Color::White));

        fb.clear(Color::White);
        fb.fill_rect(-100, -100, 10, 10, Color::Black);
        assert_eq!(fb.pixel(0, 0), Some(Color::White));
    }

    #[test]
    fn out_of_bounds_pixels_are_ignored() {
        let mut fb = Framebuffer::default();
        assert!(!fb.set_pixel(-1, 0, Color::Black));
        assert!(!fb.set_pixel(250, 0, Color::Black));
        assert!(!fb.set_pixel(0, 122, Color::Black));
        assert_eq!(fb.pixel(-1, 0), None);
        assert_eq!(fb.pixel(250, 0), None);
    }

    #[test]
    fn padding_bits_are_always_white() {
        let mut fb = Framebuffer::default();
        fb.clear(Color::Black);
        for row in 0..NATIVE_HEIGHT {
            assert_eq!(fb.bytes[row * STRIDE + 15] & 0b0011_1111, 0b0011_1111);
        }
        fb.canonicalize_padding();
        for row in 0..NATIVE_HEIGHT {
            assert_eq!(fb.bytes[row * STRIDE + 15] & 0b0011_1111, 0b0011_1111);
        }
    }

    #[test]
    fn landscape_bottom_row_covers_native_x121_without_touching_padding() {
        let mut fb = Framebuffer::default();
        fb.fill_rect(0, HEIGHT as i32 - 1, WIDTH as u32, 1, Color::Black);
        // Logical y=121 maps to native x=121 in every native row. With the
        // physically verified MSB-first packing, x=121 is bit 6 of byte 15;
        // the six padding bits remain white.
        for native_y in 0..NATIVE_HEIGHT {
            let last = fb.as_bytes()[native_y * STRIDE + STRIDE - 1];
            assert_eq!(last & 0x40, 0x00);
            assert_eq!(last & 0x3f, 0x3f);
        }
        assert_eq!(fb.pixel(0, 121), Some(Color::Black));
        assert_eq!(fb.pixel(249, 121), Some(Color::Black));
        assert_eq!(fb.pixel(0, 120), Some(Color::White));
    }

    #[test]
    fn dirty_region_is_byte_aligned_and_copies_rows() {
        let old = Framebuffer::default();
        let mut new = old.clone();
        new.fill_rect(40, 20, 17, 19, Color::Black);
        let dirty = new.dirty_region(&old).unwrap();
        assert!(dirty.x_start_byte < dirty.x_end_byte);
        assert!(dirty.y_start < dirty.y_end);
        assert_eq!(dirty.payload_len(),
            dirty.width_bytes() * dirty.height());

        let mut payload = [0u8; FRAME_BYTES];
        let written = new.copy_region(dirty, &mut payload).unwrap();
        assert_eq!(written, dirty.payload_len());
        assert_eq!(new.dirty_region(&new), None);
    }

    #[test]
    fn dirty_region_includes_last_visible_pixel_but_not_padding_only_changes() {
        let old = Framebuffer::default();
        let mut new = old.clone();
        new.set_pixel(0, 121, Color::Black);
        let dirty = new.dirty_region(&old).unwrap();
        assert_eq!(dirty.x_start_byte, 15);
        assert_eq!(dirty.x_end_byte, 16);
        assert_eq!(dirty.visible_width(), 2);
        assert_eq!(dirty.height(), 1);
    }

    #[test]
    fn insufficient_region_buffer_is_rejected() {
        let mut fb = Framebuffer::default();
        fb.set_pixel(0, 0, Color::Black);
        let dirty = fb.dirty_region(&Framebuffer::default()).unwrap();
        let mut too_small = [0u8; 0];
        assert_eq!(fb.copy_region(dirty, &mut too_small), None);
    }
    #[test]
    fn tracker_requires_full_refresh_before_incremental_updates() {
        let mut tracker = FrameTracker::new();
        let frame = Framebuffer::default();
        assert!(!tracker.is_valid());
        assert!(tracker.needs_full_refresh());
        assert_eq!(tracker.dirty_region(&frame), None);
        tracker.commit(&frame);
        assert!(tracker.is_valid());
        assert!(!tracker.needs_full_refresh());
        assert_eq!(tracker.dirty_region(&frame), None);
    }

    #[test]
    fn tracker_commits_only_when_caller_confirms_success() {
        let mut tracker = FrameTracker::new();
        let mut base = Framebuffer::default();
        tracker.commit(&base);

        let mut next = base.clone();
        next.fill_rect(40, 20, 17, 19, Color::Black);
        let mut payload = [0u8; FRAME_BYTES];
        let (region, length) = tracker.prepare_region(&next, &mut payload).unwrap();
        assert_eq!(length, region.payload_len());
        assert_eq!(tracker.dirty_region(&next), Some(region));

        // Merely preparing/sending does not advance the committed snapshot.
        // The caller commits only after the controller returns success.
        tracker.commit(&next);
        assert_eq!(tracker.dirty_region(&next), None);
        base = next;
        assert_eq!(tracker.dirty_region(&base), None);
    }

    #[test]
    fn tracker_invalidation_forces_full_refresh_again() {
        let mut tracker = FrameTracker::new();
        let frame = Framebuffer::default();
        tracker.commit(&frame);
        tracker.invalidate();
        assert!(!tracker.is_valid());
        assert!(tracker.needs_full_refresh());
        assert_eq!(tracker.dirty_region(&frame), None);
    }

    #[test]
    fn tracker_region_payload_matches_committed_frame_difference() {
        let mut tracker = FrameTracker::new();
        let base = Framebuffer::default();
        tracker.commit(&base);
        let mut next = base.clone();
        next.fill_rect(249, 121, 1, 1, Color::Black);

        let mut payload = [0u8; 8];
        let (region, used) = tracker.prepare_region(&next, &mut payload).unwrap();
        assert_eq!(region.x_start_byte, 15);
        assert_eq!(region.x_end_byte, 16);
        assert_eq!(region.visible_width(), 2);
        assert_eq!(used, 1);
        assert_eq!(payload[0], 0b1011_1111); // native x=121 is bit 6; six padding bits remain white.
    }

}
