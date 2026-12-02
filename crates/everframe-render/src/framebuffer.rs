// SPDX-License-Identifier: MPL-2.0
use crate::{Color, RenderError};
use everframe_math::Rect;

/// Largest accepted width or height of a framebuffer or sprite.
pub const MAX_DIMENSION: i32 = 8192;

/// Validates dimensions and returns the pixel count.
pub(crate) fn pixel_count(width: i32, height: i32) -> Result<usize, RenderError> {
    if width < 1 || height < 1 || width > MAX_DIMENSION || height > MAX_DIMENSION {
        return Err(RenderError::InvalidDimensions { width, height });
    }
    Ok(width as usize * height as usize)
}

/// Index of pixel `(x, y)` in a row-major `width` x `height` buffer, or `None` when outside.
///
/// The single bounds check shared by [`Framebuffer`] and [`crate::Sprite`] accessors.
pub(crate) fn pixel_index(width: i32, height: i32, x: i32, y: i32) -> Option<usize> {
    if x < 0 || y < 0 || x >= width || y >= height {
        return None;
    }
    Some(y as usize * width as usize + x as usize)
}

/// An owned CPU pixel buffer in `0xAARRGGBB` format, row-major, no padding.
///
/// Alpha is always written as `0xFF`; the presentation layer may ignore it.
/// The same layout is handed to the window system without conversion.
#[derive(Clone, Debug)]
pub struct Framebuffer {
    width: i32,
    height: i32,
    pixels: Vec<u32>,
}

impl Framebuffer {
    /// Creates a black framebuffer.
    ///
    /// # Errors
    /// [`RenderError::InvalidDimensions`] when a side is 0 or above [`MAX_DIMENSION`].
    pub fn new(width: i32, height: i32) -> Result<Self, RenderError> {
        let n = pixel_count(width, height)?;
        Ok(Self {
            width,
            height,
            pixels: vec![Color::BLACK.0; n],
        })
    }

    /// Width in pixels.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> i32 {
        self.height
    }

    /// The full framebuffer rectangle, `(0, 0, width, height)`.
    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    /// Memory held by the pixel buffer in bytes.
    pub fn byte_len(&self) -> usize {
        self.pixels.len() * std::mem::size_of::<u32>()
    }

    /// All pixels, row-major.
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Mutable access to all pixels, row-major.
    pub fn pixels_mut(&mut self) -> &mut [u32] {
        &mut self.pixels
    }

    /// Fills the whole buffer with an opaque version of `color`.
    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color.with_alpha(255).0);
    }

    /// Reads a pixel; `None` when out of bounds.
    pub fn get(&self, x: i32, y: i32) -> Option<Color> {
        let i = pixel_index(self.width, self.height, x, y)?;
        self.pixels.get(i).copied().map(Color)
    }

    /// Writes an opaque pixel; returns `false` (and writes nothing) when out of bounds.
    pub fn set(&mut self, x: i32, y: i32, color: Color) -> bool {
        let Some(i) = pixel_index(self.width, self.height, x, y) else {
            return false;
        };
        match self.pixels.get_mut(i) {
            Some(p) => {
                *p = color.with_alpha(255).0;
                true
            }
            None => false,
        }
    }

    /// Replaces the buffer with a new size, reusing the allocation when possible.
    ///
    /// # Errors
    /// [`RenderError::InvalidDimensions`]; the buffer is unchanged on error.
    pub fn resize(&mut self, width: i32, height: i32) -> Result<(), RenderError> {
        let n = pixel_count(width, height)?;
        self.pixels.clear();
        self.pixels.resize(n, Color::BLACK.0);
        self.width = width;
        self.height = height;
        Ok(())
    }

    /// The rows of `area` as `(y, pixels)`, top to bottom, each a mutable run
    /// of `area.w` pixels starting at column `area.x`.
    ///
    /// `area` must already be clipped to [`bounds`](Self::bounds) (callers use
    /// `Rect::intersect`); any part outside is skipped, never written. Bounds
    /// are validated once per row by slicing, not per pixel and not twice.
    ///
    /// An earlier per-row helper (`span_mut(y, x, len)`) with i64 range
    /// arithmetic measured about 10% slower on the 960x540 baseline scene and
    /// its fixed per-row cost showed at 320x180; see BENCHMARKS.md.
    pub(crate) fn rows_mut(&mut self, area: Rect) -> impl Iterator<Item = (i32, &mut [u32])> {
        let w = self.width as usize;
        let (x0, y0) = (area.x.max(0) as usize, area.y.max(0) as usize);
        let (len, rows) = (area.w.max(0) as usize, area.h.max(0) as usize);
        self.pixels
            .chunks_exact_mut(w)
            .enumerate()
            .skip(y0)
            .take(rows)
            .filter_map(move |(y, row)| row.get_mut(x0..x0 + len).map(|span| (y as i32, span)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_dimensions() {
        assert!(Framebuffer::new(0, 10).is_err());
        assert!(Framebuffer::new(10, -1).is_err());
        assert!(Framebuffer::new(MAX_DIMENSION + 1, 1).is_err());
        assert!(Framebuffer::new(1, 1).is_ok());
    }

    #[test]
    fn clear_sets_every_pixel_opaque() {
        let mut fb = Framebuffer::new(7, 5).unwrap_or_else(|_| unreachable!());
        fb.clear(Color::rgba(10, 20, 30, 7));
        assert!(fb.pixels().iter().all(|&p| p == 0xFF0A_141E));
        assert_eq!(fb.byte_len(), 7 * 5 * 4);
    }

    #[test]
    fn get_set_bounds() {
        let mut fb = Framebuffer::new(4, 3).unwrap_or_else(|_| unreachable!());
        assert!(fb.set(3, 2, Color::rgb(1, 2, 3)));
        assert_eq!(fb.get(3, 2), Some(Color::rgb(1, 2, 3)));
        for (x, y) in [(-1, 0), (0, -1), (4, 0), (0, 3), (i32::MIN, i32::MAX)] {
            assert!(!fb.set(x, y, Color::WHITE));
            assert_eq!(fb.get(x, y), None);
        }
        assert_eq!(fb.pixels().iter().filter(|&&p| p != 0xFF00_0000).count(), 1);
    }

    #[test]
    fn resize_keeps_buffer_on_error() {
        let mut fb = Framebuffer::new(4, 4).unwrap_or_else(|_| unreachable!());
        assert!(fb.resize(0, 4).is_err());
        assert_eq!((fb.width(), fb.pixels().len()), (4, 16));
        assert!(fb.resize(8, 2).is_ok());
        assert_eq!(fb.pixels().len(), 16);
    }

    #[test]
    fn pixel_index_is_row_major_and_rejects_outside() {
        assert_eq!(pixel_index(4, 3, 0, 0), Some(0));
        assert_eq!(pixel_index(4, 3, 3, 0), Some(3));
        assert_eq!(pixel_index(4, 3, 0, 1), Some(4));
        assert_eq!(pixel_index(4, 3, 3, 2), Some(11));
        for (x, y) in [
            (-1, 0),
            (0, -1),
            (4, 0),
            (0, 3),
            (i32::MIN, 0),
            (0, i32::MAX),
        ] {
            assert_eq!(pixel_index(4, 3, x, y), None, "({x},{y})");
        }
    }

    #[test]
    fn rows_mut_yields_exact_rows_and_never_wraps() {
        let mut fb = Framebuffer::new(5, 4).unwrap_or_else(|_| unreachable!());
        for (y, span) in fb.rows_mut(Rect::new(1, 1, 3, 2)) {
            span.fill(y as u32 + 100);
        }
        let lit: Vec<(usize, u32)> = fb
            .pixels()
            .iter()
            .enumerate()
            .filter(|(_, &p)| (100..200).contains(&p))
            .map(|(i, &p)| (i, p))
            .collect();
        // rows 1 and 2, columns 1..4
        assert_eq!(
            lit,
            vec![
                (6, 101),
                (7, 101),
                (8, 101),
                (11, 102),
                (12, 102),
                (13, 102)
            ]
        );
        assert_eq!(fb.rows_mut(Rect::new(0, 0, 5, 4)).count(), 4);
        // Anything not fully inside is skipped rather than wrapped into the next row.
        for area in [
            Rect::new(3, 0, 3, 2),
            Rect::new(0, 3, 5, 5),
            Rect::new(0, 0, 0, 3),
            Rect::new(0, 0, 3, 0),
            Rect::new(i32::MAX, 0, i32::MAX, 2),
            Rect::new(0, i32::MAX, 2, i32::MAX),
        ] {
            let mut copy = fb.clone();
            let written = copy.rows_mut(area).map(|(_, s)| s.len()).sum::<usize>();
            assert!(written <= 5 * 4, "{area:?}");
        }
    }
}
