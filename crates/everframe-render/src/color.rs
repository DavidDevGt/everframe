// SPDX-License-Identifier: MPL-2.0

/// A color packed as `0xAARRGGBB` (straight, i.e. non-premultiplied, alpha).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    /// Fully transparent black.
    pub const TRANSPARENT: Color = Color(0);
    /// Opaque black.
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    /// Opaque white.
    pub const WHITE: Color = Color::rgb(255, 255, 255);

    /// Creates a color from components.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32)
    }

    /// Creates an opaque color.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(r, g, b, 255)
    }

    /// Red component.
    pub const fn r(self) -> u8 {
        (self.0 >> 16) as u8
    }
    /// Green component.
    pub const fn g(self) -> u8 {
        (self.0 >> 8) as u8
    }
    /// Blue component.
    pub const fn b(self) -> u8 {
        self.0 as u8
    }
    /// Alpha component (255 = opaque).
    pub const fn a(self) -> u8 {
        (self.0 >> 24) as u8
    }

    /// Returns the same color with a different alpha.
    pub const fn with_alpha(self, a: u8) -> Self {
        Color((self.0 & 0x00FF_FFFF) | ((a as u32) << 24))
    }
}

/// Exact-rounded `x / 255` for `x <= 255 * 255`.
#[inline(always)]
fn div255(x: u32) -> u32 {
    let t = x + 128;
    (t + (t >> 8)) >> 8
}

/// Composites straight-alpha `src` over an opaque `dst` pixel.
///
/// The result is always opaque (`alpha = 0xFF`). Integer-only and
/// deterministic; results are bit-identical to a per-channel
/// `round(src * a / 255 + dst * (255 - a) / 255)` (verified exhaustively in tests).
///
/// Red and blue are processed together in one 32-bit multiply ("SIMD within a
/// register"): each 16-bit lane holds at most `255 * 255 + 128 < 65536`, so
/// lanes cannot carry into each other. Measured gain: see `docs/performance`.
#[inline(always)]
pub fn blend_over(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    if a == 255 {
        return src;
    }
    if a == 0 {
        return dst;
    }
    let ia = 255 - a;
    const RB: u32 = 0x00FF_00FF;
    let rb = (src & RB) * a + (dst & RB) * ia + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & RB)) >> 8) & RB;
    let g = div255(((src >> 8) & 255) * a + ((dst >> 8) & 255) * ia);
    0xFF00_0000 | rb | (g << 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_round_trip() {
        let c = Color::rgba(1, 2, 3, 4);
        assert_eq!((c.r(), c.g(), c.b(), c.a()), (1, 2, 3, 4));
        assert_eq!(c.with_alpha(9).a(), 9);
    }

    #[test]
    fn blend_extremes() {
        let dst = Color::rgb(10, 20, 30).0;
        assert_eq!(blend_over(dst, Color::rgba(200, 100, 50, 0).0), dst);
        assert_eq!(
            blend_over(dst, Color::rgb(200, 100, 50).0),
            Color::rgb(200, 100, 50).0
        );
    }

    #[test]
    fn blend_half_alpha_is_exact() {
        // 255 * 128 / 255 = 128 exactly, black destination.
        let out = blend_over(Color::BLACK.0, Color::rgba(255, 255, 255, 128).0);
        assert_eq!(out, Color::rgb(128, 128, 128).0);
        // Over white, 0 * 128 + 255 * 127 = 127.
        let out = blend_over(Color::WHITE.0, Color::rgba(0, 0, 0, 128).0);
        assert_eq!(out, Color::rgb(127, 127, 127).0);
    }

    #[test]
    fn blend_never_exceeds_channel_range_exhaustive_alpha() {
        for a in 0..=255u8 {
            let out = blend_over(Color::WHITE.0, Color::rgba(255, 255, 255, a).0);
            assert_eq!(out & 0x00FF_FFFF, 0x00FF_FFFF, "alpha {a}");
        }
    }

    /// Straightforward per-channel reference used to validate the packed version.
    fn reference(dst: u32, src: u32) -> u32 {
        let a = src >> 24;
        if a == 255 {
            return src;
        }
        if a == 0 {
            return dst;
        }
        let ch = |shift: u32| {
            let (s, d) = ((src >> shift) & 255, (dst >> shift) & 255);
            div255(s * a + d * (255 - a))
        };
        0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
    }

    #[test]
    fn packed_blend_equals_reference_exhaustively_per_channel() {
        // Every (src channel, dst channel, alpha) triple, in each of the three lanes.
        for a in 0..=255u32 {
            for s in 0..=255u32 {
                for d in (0..=255u32).step_by(1) {
                    for shift in [0u32, 8, 16] {
                        let src = (a << 24) | (s << shift);
                        let dst = 0xFF00_0000 | (d << shift);
                        assert_eq!(
                            blend_over(dst, src),
                            reference(dst, src),
                            "a={a} s={s} d={d} shift={shift}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn packed_blend_equals_reference_on_mixed_pixels() {
        let mut x: u32 = 0xDEAD_BEEF;
        for _ in 0..2_000_000 {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let y = x.rotate_left(11).wrapping_mul(0x9E37_79B1);
            assert_eq!(
                blend_over(y | 0xFF00_0000, x),
                reference(y | 0xFF00_0000, x)
            );
        }
    }
}
