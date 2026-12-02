// SPDX-License-Identifier: MPL-2.0
use crate::framebuffer::{pixel_count, pixel_index};
use crate::{Color, RenderError};
use everframe_math::Rect;

/// A straight-alpha `0xAARRGGBB` image, row-major.
#[derive(Clone, Debug)]
pub struct Sprite {
    width: i32,
    height: i32,
    pixels: Vec<u32>,
}

impl Sprite {
    /// Wraps an existing pixel vector.
    ///
    /// # Errors
    /// [`RenderError::InvalidDimensions`] or [`RenderError::PixelCountMismatch`].
    pub fn new(width: i32, height: i32, pixels: Vec<u32>) -> Result<Self, RenderError> {
        let expected = pixel_count(width, height)?;
        if pixels.len() != expected {
            return Err(RenderError::PixelCountMismatch {
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Creates a sprite filled with one color.
    ///
    /// # Errors
    /// [`RenderError::InvalidDimensions`].
    pub fn filled(width: i32, height: i32, color: Color) -> Result<Self, RenderError> {
        let n = pixel_count(width, height)?;
        Ok(Self {
            width,
            height,
            pixels: vec![color.0; n],
        })
    }

    /// Creates a sprite by evaluating `f(x, y)` for every pixel.
    ///
    /// # Errors
    /// [`RenderError::InvalidDimensions`].
    pub fn from_fn(
        width: i32,
        height: i32,
        mut f: impl FnMut(i32, i32) -> Color,
    ) -> Result<Self, RenderError> {
        let n = pixel_count(width, height)?;
        let mut pixels = Vec::with_capacity(n);
        for y in 0..height {
            for x in 0..width {
                pixels.push(f(x, y).0);
            }
        }
        Ok(Self {
            width,
            height,
            pixels,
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

    /// The sprite rectangle, `(0, 0, width, height)`.
    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    /// Pixels, row-major.
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Reads a pixel; `None` when out of bounds.
    pub fn get(&self, x: i32, y: i32) -> Option<Color> {
        let i = pixel_index(self.width, self.height, x, y)?;
        self.pixels.get(i).copied().map(Color)
    }

    /// Writes a pixel (alpha preserved as given); returns `false` when out of bounds.
    pub fn set(&mut self, x: i32, y: i32, color: Color) -> bool {
        let Some(i) = pixel_index(self.width, self.height, x, y) else {
            return false;
        };
        match self.pixels.get_mut(i) {
            Some(p) => {
                *p = color.0;
                true
            }
            None => false,
        }
    }
}

/// A [`Sprite`] divided into a regular grid of equally sized frames.
///
/// Frame `i` is at column `i % cols`, row `i / cols`.
#[derive(Clone, Debug)]
pub struct Spritesheet {
    sprite: Sprite,
    frame_w: i32,
    frame_h: i32,
    cols: i32,
    rows: i32,
}

impl Spritesheet {
    /// Divides `sprite` into `frame_w` x `frame_h` frames.
    ///
    /// # Errors
    /// [`RenderError::InvalidFrameSize`] if the frame size is not positive or
    /// does not evenly divide the sprite.
    pub fn new(sprite: Sprite, frame_w: i32, frame_h: i32) -> Result<Self, RenderError> {
        if frame_w < 1
            || frame_h < 1
            || sprite.width() % frame_w != 0
            || sprite.height() % frame_h != 0
        {
            return Err(RenderError::InvalidFrameSize { frame_w, frame_h });
        }
        let (cols, rows) = (sprite.width() / frame_w, sprite.height() / frame_h);
        Ok(Self {
            sprite,
            frame_w,
            frame_h,
            cols,
            rows,
        })
    }

    /// The underlying image.
    pub fn sprite(&self) -> &Sprite {
        &self.sprite
    }

    /// Frame width.
    pub fn frame_w(&self) -> i32 {
        self.frame_w
    }

    /// Frame height.
    pub fn frame_h(&self) -> i32 {
        self.frame_h
    }

    /// Total number of frames.
    pub fn frame_count(&self) -> usize {
        self.cols as usize * self.rows as usize
    }

    /// Source rectangle of frame `index`, or `None` when the index is out of range.
    pub fn frame_rect(&self, index: usize) -> Option<Rect> {
        if index >= self.frame_count() {
            return None;
        }
        let i = index as i32;
        Some(Rect::new(
            (i % self.cols) * self.frame_w,
            (i / self.cols) * self.frame_h,
            self.frame_w,
            self.frame_h,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_validates_pixel_count_and_size() {
        assert_eq!(
            Sprite::new(2, 2, vec![0; 3]).map(|_| ()),
            Err(RenderError::PixelCountMismatch {
                expected: 4,
                actual: 3
            })
        );
        assert!(Sprite::new(0, 2, vec![]).is_err());
        assert!(Sprite::new(2, 2, vec![0; 4]).is_ok());
    }

    #[test]
    fn spritesheet_regions() {
        let s = Sprite::filled(6, 4, Color::WHITE).unwrap_or_else(|_| unreachable!());
        let sheet = Spritesheet::new(s.clone(), 3, 2).unwrap_or_else(|_| unreachable!());
        assert_eq!(sheet.frame_count(), 4);
        assert_eq!(sheet.frame_rect(0), Some(Rect::new(0, 0, 3, 2)));
        assert_eq!(sheet.frame_rect(1), Some(Rect::new(3, 0, 3, 2)));
        assert_eq!(sheet.frame_rect(3), Some(Rect::new(3, 2, 3, 2)));
        assert_eq!(sheet.frame_rect(4), None);
        assert!(Spritesheet::new(s.clone(), 4, 2).is_err());
        assert!(Spritesheet::new(s, 0, 2).is_err());
    }
}
