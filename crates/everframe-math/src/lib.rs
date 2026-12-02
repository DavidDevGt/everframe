// SPDX-License-Identifier: MPL-2.0
//! Minimal 2D math: [`Vec2`] and an integer [`Rect`].
#![forbid(unsafe_code)]

/// A 2D vector of `f32`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    /// Horizontal component.
    pub x: f32,
    /// Vertical component (grows downwards in screen space).
    pub y: f32,
}

impl Vec2 {
    /// Creates a vector.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// True when both components are finite (no NaN / infinity).
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// An axis-aligned integer rectangle. `w`/`h` at or below zero mean empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width in pixels.
    pub w: i32,
    /// Height in pixels.
    pub h: i32,
}

impl Rect {
    /// Creates a rectangle.
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    /// True when the rectangle covers no pixels.
    pub const fn is_empty(&self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    /// Exclusive right edge, widened to avoid overflow.
    pub fn right(&self) -> i64 {
        i64::from(self.x) + i64::from(self.w.max(0))
    }

    /// Exclusive bottom edge, widened to avoid overflow.
    pub fn bottom(&self) -> i64 {
        i64::from(self.y) + i64::from(self.h.max(0))
    }

    /// Intersection of two rectangles, or `None` when they do not overlap.
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x0 = i64::from(self.x).max(i64::from(other.x));
        let y0 = i64::from(self.y).max(i64::from(other.y));
        let x1 = self.right().min(other.right());
        let y1 = self.bottom().min(other.bottom());
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        // The result lies inside both inputs, so it fits in i32.
        Some(Rect::new(
            i32::try_from(x0).ok()?,
            i32::try_from(y0).ok()?,
            i32::try_from(x1 - x0).ok()?,
            i32::try_from(y1 - y0).ok()?,
        ))
    }

    /// True when `inner` is non-empty and lies completely inside `self`.
    pub fn contains_rect(&self, inner: &Rect) -> bool {
        !inner.is_empty()
            && i64::from(inner.x) >= i64::from(self.x)
            && i64::from(inner.y) >= i64::from(self.y)
            && inner.right() <= self.right()
            && inner.bottom() <= self.bottom()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersect_overlap_and_disjoint() {
        let a = Rect::new(0, 0, 10, 10);
        assert_eq!(
            a.intersect(&Rect::new(5, 5, 10, 10)),
            Some(Rect::new(5, 5, 5, 5))
        );
        assert_eq!(a.intersect(&Rect::new(10, 0, 5, 5)), None);
        assert_eq!(a.intersect(&Rect::new(-5, -5, 2, 2)), None);
    }

    #[test]
    fn extreme_values_do_not_overflow() {
        let a = Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX);
        let b = Rect::new(i32::MAX - 1, i32::MAX - 1, i32::MAX, i32::MAX);
        let _ = a.intersect(&b);
        assert!(Rect::new(0, 0, 4, 4).contains_rect(&Rect::new(1, 1, 3, 3)));
        assert!(!Rect::new(0, 0, 4, 4).contains_rect(&Rect::new(1, 1, 4, 3)));
    }
}
