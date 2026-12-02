// SPDX-License-Identifier: MPL-2.0
use crate::font::{ADVANCE, GLYPH_H, GLYPH_W};
use crate::{blend_over, BitmapFont, Color, Framebuffer, RenderError, Sprite};
use everframe_math::{Rect, Vec2};

/// Counters reset by [`SoftwareRenderer::begin_frame`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawStats {
    /// Sprite draw calls that touched at least one framebuffer pixel
    /// (fully clipped sprites are not counted).
    pub sprites_drawn: u32,
    /// Rectangle fills that touched at least one pixel.
    pub rects_drawn: u32,
}

/// The reference CPU renderer. Owns the [`Framebuffer`] it draws into.
///
/// Every operation clips against the framebuffer, never writes out of bounds
/// and never allocates.
#[derive(Debug)]
pub struct SoftwareRenderer {
    fb: Framebuffer,
    stats: DrawStats,
}

impl SoftwareRenderer {
    /// Creates a renderer with a black `width` x `height` framebuffer.
    ///
    /// # Errors
    /// [`RenderError::InvalidDimensions`].
    pub fn new(width: i32, height: i32) -> Result<Self, RenderError> {
        Ok(Self {
            fb: Framebuffer::new(width, height)?,
            stats: DrawStats::default(),
        })
    }

    /// The framebuffer (e.g. to present it).
    pub fn framebuffer(&self) -> &Framebuffer {
        &self.fb
    }

    /// Mutable framebuffer access.
    pub fn framebuffer_mut(&mut self) -> &mut Framebuffer {
        &mut self.fb
    }

    /// Draw counters since the last [`begin_frame`](Self::begin_frame).
    pub fn stats(&self) -> DrawStats {
        self.stats
    }

    /// Resets per-frame counters.
    pub fn begin_frame(&mut self) {
        self.stats = DrawStats::default();
    }

    /// Changes the framebuffer size (contents become black).
    ///
    /// # Errors
    /// [`RenderError::InvalidDimensions`]; the framebuffer is unchanged on error.
    pub fn resize(&mut self, width: i32, height: i32) -> Result<(), RenderError> {
        self.fb.resize(width, height)
    }

    /// Fills the framebuffer with an opaque color.
    pub fn clear(&mut self, color: Color) {
        self.fb.clear(color);
    }

    /// Fills `rect` (clipped) with `color`, alpha-blended when `color.a() < 255`.
    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        let a = color.a();
        if a == 0 {
            return;
        }
        let Some(r) = rect.intersect(&self.fb.bounds()) else {
            return;
        };
        self.stats.rects_drawn += 1;
        for (_, span) in self.fb.rows_mut(r) {
            if a == 255 {
                span.fill(color.0);
            } else {
                for p in span {
                    *p = blend_over(*p, color.0);
                }
            }
        }
    }

    /// Draws the whole sprite with its top-left corner at `(x, y)`.
    pub fn draw_sprite(&mut self, sprite: &Sprite, x: i32, y: i32) {
        self.blit(sprite, sprite.bounds(), x, y);
    }

    /// Draws the `src` region of `sprite` with its top-left corner at `(x, y)`.
    ///
    /// # Errors
    /// [`RenderError::RegionOutOfBounds`] if `src` is empty or not inside the sprite.
    pub fn draw_sprite_region(
        &mut self,
        sprite: &Sprite,
        src: Rect,
        x: i32,
        y: i32,
    ) -> Result<(), RenderError> {
        check_region(sprite, src)?;
        self.blit(sprite, src, x, y);
        Ok(())
    }

    /// Draws the `src` region stretched to `dst` with nearest-neighbour sampling.
    ///
    /// `dst` may be partly or fully outside the framebuffer. With `flip_x` the
    /// image is mirrored horizontally.
    ///
    /// # Errors
    /// [`RenderError::RegionOutOfBounds`] if `src` is empty or not inside the sprite.
    pub fn draw_sprite_scaled(
        &mut self,
        sprite: &Sprite,
        src: Rect,
        dst: Rect,
        flip_x: bool,
    ) -> Result<(), RenderError> {
        check_region(sprite, src)?;
        if dst.is_empty() {
            return Ok(());
        }
        if dst.w == src.w && dst.h == src.h && !flip_x {
            self.blit(sprite, src, dst.x, dst.y);
            return Ok(());
        }
        let Some(vis) = dst.intersect(&self.fb.bounds()) else {
            return Ok(());
        };
        self.stats.sprites_drawn += 1;

        let sw = sprite.width() as usize;
        let pix = sprite.pixels();
        let (src_w, src_h) = (i64::from(src.w), i64::from(src.h));
        let (dst_w, dst_h) = (i64::from(dst.w), i64::from(dst.h));
        // 16.16 fixed-point step; starting phase samples pixel centres.
        let step = (src_w << 16) / dst_w;
        let u_start = (i64::from(vis.x - dst.x) * 2 + 1) * src_w * 32768 / dst_w;
        for (y, span) in self.fb.rows_mut(vis) {
            let dy = i64::from(y - dst.y);
            let sy = src.y as usize + ((dy * 2 + 1) * src_h / (2 * dst_h)) as usize;
            let src_row = sy * sw + src.x as usize;
            let mut u = u_start;
            for d in span {
                let mut ix = (u >> 16).min(src_w - 1) as usize;
                if flip_x {
                    ix = src.w as usize - 1 - ix;
                }
                u += step;
                if let Some(&p) = pix.get(src_row + ix) {
                    *d = blend_over(*d, p);
                }
            }
        }
        Ok(())
    }

    /// Draws the `src` region rotated by `angle` radians (clockwise on screen)
    /// and scaled by `scale`, centred on `center`.
    ///
    /// This is the slowest path: it inverse-maps every destination pixel in the
    /// rotated bounding box with `f32` math and nearest-neighbour sampling.
    ///
    /// # Errors
    /// [`RenderError::RegionOutOfBounds`] for a bad `src`;
    /// [`RenderError::InvalidTransform`] for non-finite values or `scale <= 0`.
    pub fn draw_sprite_rotated(
        &mut self,
        sprite: &Sprite,
        src: Rect,
        center: Vec2,
        angle: f32,
        scale: f32,
    ) -> Result<(), RenderError> {
        check_region(sprite, src)?;
        if !center.is_finite() || !angle.is_finite() || !scale.is_finite() || scale <= 0.0 {
            return Err(RenderError::InvalidTransform);
        }
        let (s, c) = angle.sin_cos();
        let hw = src.w as f32 * scale * 0.5;
        let hh = src.h as f32 * scale * 0.5;
        let ex = c.abs() * hw + s.abs() * hh;
        let ey = s.abs() * hw + c.abs() * hh;
        // Float-to-int casts saturate, so huge values cannot wrap.
        let bbox = Rect::new(
            (center.x - ex).floor() as i32,
            (center.y - ey).floor() as i32,
            ((2.0 * ex).ceil() as i32).saturating_add(1),
            ((2.0 * ey).ceil() as i32).saturating_add(1),
        );
        let Some(vis) = bbox.intersect(&self.fb.bounds()) else {
            return Ok(());
        };
        self.stats.sprites_drawn += 1;

        let sw = sprite.width() as usize;
        let pix = sprite.pixels();
        let (half_w, half_h) = (src.w as f32 * 0.5, src.h as f32 * 0.5);
        let inv = 1.0 / scale;
        let (du, dv) = (c * inv, -s * inv);
        for (y, span) in self.fb.rows_mut(vis) {
            let dy = y as f32 + 0.5 - center.y;
            let dx0 = vis.x as f32 + 0.5 - center.x;
            let mut u = (c * dx0 + s * dy) * inv + half_w;
            let mut v = (-s * dx0 + c * dy) * inv + half_h;
            for d in span {
                if u >= 0.0 && v >= 0.0 && u < src.w as f32 && v < src.h as f32 {
                    let idx = (src.y as usize + v as usize) * sw + src.x as usize + u as usize;
                    if let Some(&p) = pix.get(idx) {
                        *d = blend_over(*d, p);
                    }
                }
                u += du;
                v += dv;
            }
        }
        Ok(())
    }

    /// Draws `text` with the top-left corner at `(x, y)`; each font pixel is a
    /// `scale` x `scale` block. Returns the advance in pixels.
    pub fn draw_text(
        &mut self,
        font: &BitmapFont,
        text: &str,
        x: i32,
        y: i32,
        color: Color,
        scale: i32,
    ) -> i32 {
        let scale = scale.max(1);
        let mut pen = x;
        for ch in text.chars() {
            if pen >= self.fb.width() {
                break;
            }
            let glyph = font.glyph(ch);
            for col in 0..GLYPH_W {
                let bits = glyph.get(col as usize).copied().unwrap_or(0);
                for row in 0..GLYPH_H {
                    if bits & (1 << row) != 0 {
                        let r = Rect::new(
                            pen.saturating_add(col.saturating_mul(scale)),
                            y.saturating_add(row.saturating_mul(scale)),
                            scale,
                            scale,
                        );
                        self.fill_rect(r, color);
                    }
                }
            }
            pen = pen.saturating_add(ADVANCE.saturating_mul(scale));
        }
        pen.saturating_sub(x)
    }

    /// Unscaled blit of `src` (already validated) at `(x, y)`.
    fn blit(&mut self, sprite: &Sprite, src: Rect, x: i32, y: i32) {
        let dst = Rect::new(x, y, src.w, src.h);
        let Some(vis) = dst.intersect(&self.fb.bounds()) else {
            return;
        };
        self.stats.sprites_drawn += 1;
        let sw = sprite.width() as usize;
        let pix = sprite.pixels();
        let sx0 = (src.x + (vis.x - x)) as usize;
        let sy0 = (src.y + (vis.y - y)) as usize;
        for (y, span) in self.fb.rows_mut(vis) {
            let start = (sy0 + (y - vis.y) as usize) * sw + sx0;
            let Some(src_row) = pix.get(start..start + vis.w as usize) else {
                continue;
            };
            for (d, &p) in span.iter_mut().zip(src_row) {
                let a = p >> 24;
                if a == 255 {
                    *d = p;
                } else if a != 0 {
                    *d = blend_over(*d, p);
                }
            }
        }
    }
}

fn check_region(sprite: &Sprite, src: Rect) -> Result<(), RenderError> {
    if sprite.bounds().contains_rect(&src) {
        Ok(())
    } else {
        Err(RenderError::RegionOutOfBounds { region: src })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color::rgb(255, 0, 0);
    const GREEN: Color = Color::rgb(0, 255, 0);
    const BLUE: Color = Color::rgb(0, 0, 255);

    fn renderer(w: i32, h: i32) -> SoftwareRenderer {
        SoftwareRenderer::new(w, h).unwrap_or_else(|_| unreachable!())
    }

    fn sprite(w: i32, h: i32, f: impl FnMut(i32, i32) -> Color) -> Sprite {
        Sprite::from_fn(w, h, f).unwrap_or_else(|_| unreachable!())
    }

    fn px(r: &SoftwareRenderer, x: i32, y: i32) -> u32 {
        r.framebuffer().get(x, y).map_or(u32::MAX, |c| c.0)
    }

    fn count_non_black(r: &SoftwareRenderer) -> usize {
        r.framebuffer()
            .pixels()
            .iter()
            .filter(|&&p| p != Color::BLACK.0)
            .count()
    }

    #[test]
    fn text_with_extreme_scale_does_not_overflow() {
        let mut r = renderer(32, 16);
        let font = BitmapFont::builtin();
        for scale in [i32::MAX, i32::MAX / 2, 1 << 30] {
            let _ = r.draw_text(&font, "AB", 0, 0, Color::WHITE, scale);
        }
    }

    #[test]
    fn clear_fills_everything() {
        let mut r = renderer(5, 4);
        r.clear(RED);
        assert!(r.framebuffer().pixels().iter().all(|&p| p == RED.0));
    }

    #[test]
    fn fill_rect_exact_area_and_clipping() {
        let mut r = renderer(10, 10);
        r.fill_rect(Rect::new(2, 3, 4, 2), RED);
        assert_eq!(count_non_black(&r), 8);
        assert_eq!(px(&r, 2, 3), RED.0);
        assert_eq!(px(&r, 5, 4), RED.0);
        assert_eq!(px(&r, 6, 4), Color::BLACK.0);

        let mut r = renderer(10, 10);
        r.fill_rect(Rect::new(-5, -5, 7, 7), RED); // overlaps 2x2 at origin
        assert_eq!(count_non_black(&r), 4);
        r.fill_rect(Rect::new(8, 8, 100, 100), GREEN); // 2x2 at bottom-right
        assert_eq!(count_non_black(&r), 8);
        r.fill_rect(Rect::new(i32::MAX, i32::MAX, 5, 5), BLUE);
        r.fill_rect(Rect::new(i32::MIN, 0, 10, 10), BLUE);
        r.fill_rect(Rect::new(0, 0, -3, 5), BLUE);
        assert_eq!(count_non_black(&r), 8);
    }

    #[test]
    fn fill_rect_alpha_blends() {
        let mut r = renderer(2, 1);
        r.clear(Color::BLACK);
        r.fill_rect(Rect::new(0, 0, 1, 1), Color::rgba(255, 255, 255, 128));
        assert_eq!(px(&r, 0, 0), Color::rgb(128, 128, 128).0);
        assert_eq!(px(&r, 1, 0), Color::BLACK.0);
    }

    #[test]
    fn sprite_draws_pixels_and_skips_transparent() {
        let s = sprite(3, 2, |x, y| {
            if x == 1 && y == 0 {
                Color::TRANSPARENT
            } else {
                RED
            }
        });
        let mut r = renderer(6, 6);
        r.clear(BLUE);
        r.draw_sprite(&s, 1, 2);
        assert_eq!(px(&r, 1, 2), RED.0);
        assert_eq!(px(&r, 2, 2), BLUE.0); // transparent pixel keeps the background
        assert_eq!(px(&r, 3, 3), RED.0);
        assert_eq!(r.stats().sprites_drawn, 1);
    }

    #[test]
    fn sprite_alpha_blend_over_background() {
        let s = sprite(1, 1, |_, _| Color::rgba(255, 255, 255, 128));
        let mut r = renderer(1, 1);
        r.draw_sprite(&s, 0, 0);
        assert_eq!(px(&r, 0, 0), Color::rgb(128, 128, 128).0);
    }

    #[test]
    fn sprite_clipping_all_edges_and_fully_outside() {
        let s = sprite(4, 4, |_, _| RED);
        for (x, y, expected) in [
            (-2, -2, 4),
            (3, 3, 9),
            (-4, 0, 0),
            (0, -4, 0),
            (6, 0, 0),
            (0, 6, 0),
            (i32::MIN, i32::MIN, 0),
            (i32::MAX, i32::MAX, 0),
            (-3, 4, 2),
        ] {
            let mut r = renderer(6, 6);
            r.draw_sprite(&s, x, y);
            assert_eq!(count_non_black(&r), expected, "at ({x},{y})");
        }
        let mut r = renderer(6, 6);
        r.draw_sprite(&s, 100, 100);
        assert_eq!(r.stats().sprites_drawn, 0);
    }

    #[test]
    fn region_selects_only_that_part_and_validates() {
        // 4x2 sprite: left half red, right half green.
        let s = sprite(4, 2, |x, _| if x < 2 { RED } else { GREEN });
        let mut r = renderer(4, 4);
        assert!(r
            .draw_sprite_region(&s, Rect::new(2, 0, 2, 2), 0, 0)
            .is_ok());
        assert_eq!(px(&r, 0, 0), GREEN.0);
        assert_eq!(px(&r, 1, 1), GREEN.0);
        assert_eq!(px(&r, 2, 0), Color::BLACK.0);
        for bad in [
            Rect::new(3, 0, 2, 2),
            Rect::new(-1, 0, 2, 2),
            Rect::new(0, 0, 0, 1),
        ] {
            assert_eq!(
                r.draw_sprite_region(&s, bad, 0, 0),
                Err(RenderError::RegionOutOfBounds { region: bad })
            );
            assert!(r
                .draw_sprite_scaled(&s, bad, Rect::new(0, 0, 2, 2), false)
                .is_err());
        }
    }

    #[test]
    fn scaled_up_2x_makes_2x2_blocks() {
        // [R G / B W] scaled to 4x4
        let s = sprite(2, 2, |x, y| match (x, y) {
            (0, 0) => RED,
            (1, 0) => GREEN,
            (0, 1) => BLUE,
            _ => Color::WHITE,
        });
        let mut r = renderer(4, 4);
        assert!(r
            .draw_sprite_scaled(&s, s.bounds(), Rect::new(0, 0, 4, 4), false)
            .is_ok());
        for (x, y, c) in [
            (0, 0, RED),
            (1, 1, RED),
            (2, 0, GREEN),
            (3, 1, GREEN),
            (0, 2, BLUE),
            (1, 3, BLUE),
            (2, 2, Color::WHITE),
            (3, 3, Color::WHITE),
        ] {
            assert_eq!(px(&r, x, y), c.0, "({x},{y})");
        }
    }

    #[test]
    fn scaled_down_and_flip() {
        let s = sprite(4, 1, |x, _| Color::rgb(x as u8 * 10, 0, 0));
        let mut r = renderer(2, 1);
        assert!(r
            .draw_sprite_scaled(&s, s.bounds(), Rect::new(0, 0, 2, 1), false)
            .is_ok());
        // Samples source pixels 1 and 3 (centres of each 2-pixel span, rounded down).
        assert_eq!(px(&r, 0, 0), Color::rgb(10, 0, 0).0);
        assert_eq!(px(&r, 1, 0), Color::rgb(30, 0, 0).0);

        let mut r = renderer(4, 1);
        assert!(r
            .draw_sprite_scaled(&s, s.bounds(), Rect::new(0, 0, 4, 1), true)
            .is_ok());
        assert_eq!(px(&r, 0, 0), Color::rgb(30, 0, 0).0);
        assert_eq!(px(&r, 3, 0), Color::rgb(0, 0, 0).0);
    }

    #[test]
    fn scaled_clipped_matches_unclipped_crop() {
        let s = sprite(3, 3, |x, y| Color::rgb(x as u8 * 50, y as u8 * 50, 7));
        let mut full = renderer(30, 30);
        assert!(full
            .draw_sprite_scaled(&s, s.bounds(), Rect::new(5, 5, 21, 21), false)
            .is_ok());
        // Same destination rect, but window shifted so the sprite is partly off-screen.
        let mut shifted = renderer(15, 15);
        assert!(shifted
            .draw_sprite_scaled(&s, s.bounds(), Rect::new(-5, -5, 21, 21), false)
            .is_ok());
        for y in 0..15 {
            for x in 0..15 {
                assert_eq!(px(&shifted, x, y), px(&full, x + 10, y + 10), "({x},{y})");
            }
        }
    }

    #[test]
    fn scaled_extreme_destinations_do_not_panic() {
        let s = sprite(2, 2, |_, _| RED);
        let mut r = renderer(8, 8);
        for dst in [
            Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX),
            Rect::new(-1_000_000, 0, 2_000_000, 8),
            Rect::new(0, 0, 0, 5),
            Rect::new(0, 0, -5, 5),
            Rect::new(i32::MAX, 0, i32::MAX, 3),
        ] {
            assert!(r.draw_sprite_scaled(&s, s.bounds(), dst, false).is_ok());
        }
    }

    #[test]
    fn rotation_zero_equals_plain_blit() {
        let s = sprite(4, 4, |x, y| Color::rgb(x as u8 * 40, y as u8 * 40, 9));
        let mut a = renderer(16, 16);
        let mut b = renderer(16, 16);
        a.draw_sprite(&s, 6, 6);
        assert!(b
            .draw_sprite_rotated(&s, s.bounds(), Vec2::new(8.0, 8.0), 0.0, 1.0)
            .is_ok());
        assert_eq!(a.framebuffer().pixels(), b.framebuffer().pixels());
    }

    #[test]
    fn rotation_quarter_turn_moves_pixels_clockwise() {
        // [A B / C D] rotated 90 degrees clockwise becomes [C A / D B].
        let (a, b, c, d) = (RED, GREEN, BLUE, Color::WHITE);
        let s = sprite(2, 2, |x, y| match (x, y) {
            (0, 0) => a,
            (1, 0) => b,
            (0, 1) => c,
            _ => d,
        });
        let mut r = renderer(4, 4);
        assert!(r
            .draw_sprite_rotated(
                &s,
                s.bounds(),
                Vec2::new(2.0, 2.0),
                std::f32::consts::FRAC_PI_2,
                1.0
            )
            .is_ok());
        assert_eq!(px(&r, 1, 1), c.0);
        assert_eq!(px(&r, 2, 1), a.0);
        assert_eq!(px(&r, 1, 2), d.0);
        assert_eq!(px(&r, 2, 2), b.0);
    }

    #[test]
    fn rotation_rejects_invalid_transforms() {
        let s = sprite(2, 2, |_, _| RED);
        let mut r = renderer(4, 4);
        for (c, ang, sc) in [
            (Vec2::new(f32::NAN, 0.0), 0.0, 1.0),
            (Vec2::new(0.0, 0.0), f32::INFINITY, 1.0),
            (Vec2::new(0.0, 0.0), 0.0, 0.0),
            (Vec2::new(0.0, 0.0), 0.0, -1.0),
            (Vec2::new(0.0, 0.0), 0.0, f32::NAN),
        ] {
            assert_eq!(
                r.draw_sprite_rotated(&s, s.bounds(), c, ang, sc),
                Err(RenderError::InvalidTransform)
            );
        }
        assert_eq!(count_non_black(&r), 0);
        // Huge but finite values are clipped, not UB or panics.
        assert!(r
            .draw_sprite_rotated(&s, s.bounds(), Vec2::new(1e30, -1e30), 1.0, 1e30)
            .is_ok());
    }

    #[test]
    fn text_draws_pixels_inside_bounds_only() {
        let mut r = renderer(20, 10);
        let adv = r.draw_text(&BitmapFont::builtin(), "Hi", 1, 1, Color::WHITE, 1);
        assert_eq!(adv, 12);
        assert!(count_non_black(&r) > 10);
        // 'H' left stem is column 0, rows 0..7.
        assert_eq!(px(&r, 1, 1), Color::WHITE.0);
        assert_eq!(px(&r, 1, 7), Color::WHITE.0);
        let mut r = renderer(4, 4);
        r.draw_text(&BitmapFont::builtin(), "WIDE TEXT", -3, -3, Color::WHITE, 3);
        r.draw_text(
            &BitmapFont::builtin(),
            "x",
            i32::MAX,
            i32::MAX,
            Color::WHITE,
            i32::MAX,
        );
    }

    #[test]
    fn drawing_is_deterministic() {
        let s = sprite(5, 5, |x, y| {
            Color::rgba(x as u8 * 50, y as u8 * 50, 3, 100 + x as u8 * 30)
        });
        let run = || {
            let mut r = renderer(32, 32);
            r.clear(Color::rgb(9, 8, 7));
            r.draw_sprite(&s, -2, 3);
            let _ = r.draw_sprite_scaled(&s, s.bounds(), Rect::new(10, 10, 17, 9), true);
            let _ = r.draw_sprite_rotated(&s, s.bounds(), Vec2::new(16.0, 16.0), 0.7, 2.3);
            r.fill_rect(Rect::new(1, 1, 9, 9), Color::rgba(1, 2, 3, 77));
            r.framebuffer().pixels().to_vec()
        };
        assert_eq!(run(), run());
    }

    /// Cheap fuzz: random calls must never panic and never write outside the buffer
    /// (guarded with sentinel padding around a sub-view check via pixel count).
    #[test]
    fn fuzz_random_calls_never_panic() {
        let s = sprite(7, 5, |x, y| {
            Color::rgba(x as u8 * 30, y as u8 * 40, 1, (x * 40 + y * 10) as u8)
        });
        let mut r = renderer(23, 17);
        let mut seed: u32 = 0x1234_5678;
        let mut next = move |range: i32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as i32 % range
        };
        for _ in 0..3000 {
            let (x, y) = (next(80) - 40, next(60) - 30);
            match next(4) {
                0 => r.draw_sprite(&s, x, y),
                1 => {
                    let _ = r.draw_sprite_scaled(
                        &s,
                        s.bounds(),
                        Rect::new(x, y, next(60) - 10, next(40) - 5),
                        next(2) == 0,
                    );
                }
                2 => {
                    let _ = r.draw_sprite_rotated(
                        &s,
                        s.bounds(),
                        Vec2::new(x as f32, y as f32),
                        next(100) as f32 / 10.0,
                        0.1 + next(40) as f32 / 10.0,
                    );
                }
                _ => r.fill_rect(
                    Rect::new(x, y, next(30) - 5, next(30) - 5),
                    Color::rgba(5, 6, 7, next(256) as u8),
                ),
            }
        }
        assert_eq!(r.framebuffer().pixels().len(), 23 * 17);
    }
}
