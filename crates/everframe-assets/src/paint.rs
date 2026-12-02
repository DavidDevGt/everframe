// SPDX-License-Identifier: MPL-2.0
//! Tiny pixel-painting helpers used to generate sprites. Out-of-range writes
//! are ignored by `Sprite::set`.
use everframe_math::Rect;
use everframe_render::{Color, Sprite};

/// Fills an axis-aligned rectangle (overwriting, no blending).
pub(crate) fn rect(s: &mut Sprite, x: i32, y: i32, w: i32, h: i32, c: Color) {
    for yy in y..y + h {
        for xx in x..x + w {
            s.set(xx, yy, c);
        }
    }
}

/// Fills an ellipse centred on pixel `(cx, cy)` with radii `rx`, `ry`.
pub(crate) fn ellipse(s: &mut Sprite, cx: f32, cy: f32, rx: f32, ry: f32, c: Color) {
    let (x0, x1) = ((cx - rx).floor() as i32, (cx + rx).ceil() as i32);
    let (y0, y1) = ((cy - ry).floor() as i32, (cy + ry).ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            if dx * dx + dy * dy <= 1.0 {
                s.set(x, y, c);
            }
        }
    }
}

/// Adds a 1-pixel outline of colour `c` around the opaque pixels inside `region`.
pub(crate) fn outline(s: &mut Sprite, region: Rect, c: Color) {
    let mut to_set = Vec::new();
    for y in region.y..region.y + region.h {
        for x in region.x..region.x + region.w {
            if s.get(x, y).is_some_and(|p| p.a() != 0) {
                continue;
            }
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                let inside = nx >= region.x
                    && ny >= region.y
                    && nx < region.x + region.w
                    && ny < region.y + region.h;
                inside && s.get(nx, ny).is_some_and(|p| p.a() == 255)
            });
            if near {
                to_set.push((x, y));
            }
        }
    }
    for (x, y) in to_set {
        s.set(x, y, c);
    }
}

pub(crate) fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (f32::from(a) + (f32::from(b) - f32::from(a)) * t.clamp(0.0, 1.0)).round() as u8
}

pub(crate) fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::rgb(
        lerp(a.r(), b.r(), t),
        lerp(a.g(), b.g(), t),
        lerp(a.b(), b.b(), t),
    )
}
