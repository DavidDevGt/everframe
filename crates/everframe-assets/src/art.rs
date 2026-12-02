// SPDX-License-Identifier: MPL-2.0
//! Procedurally generated sprites for "The First World" demo.
//!
//! Every function is deterministic (no clock, no entropy) and returns an
//! error instead of panicking if a size were ever invalid.
use crate::paint::{ellipse, mix, outline, rect};
use crate::Clip;
use everframe_math::Rect;
use everframe_render::{Color, RenderError, Sprite, Spritesheet};

/// Integer hash used for deterministic "noise".
fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x85EB_CA6B)
        ^ (y as u32).wrapping_mul(0xC2B2_AE35)
        ^ seed.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Character sheet layout: 6 columns x 3 rows of 24x32 frames.
pub mod character {
    use super::Clip;
    /// Frame width.
    pub const FRAME_W: i32 = 24;
    /// Frame height.
    pub const FRAME_H: i32 = 32;
    /// Idle loop (row 0).
    pub const IDLE: Clip = Clip {
        frames: &[0, 1, 2, 3],
        fps: 4,
        looping: true,
    };
    /// Walk loop (row 1).
    pub const WALK: Clip = Clip {
        frames: &[6, 7, 8, 9, 10, 11],
        fps: 12,
        looping: true,
    };
    /// Jump, rising frame.
    pub const JUMP_UP: usize = 12;
    /// Jump, falling frame.
    pub const JUMP_DOWN: usize = 13;
}

const SKIN: Color = Color::rgb(238, 196, 154);
const HAIR: Color = Color::rgb(92, 56, 40);
const TUNIC: Color = Color::rgb(64, 124, 206);
const TUNIC_DARK: Color = Color::rgb(46, 92, 164);
const BELT: Color = Color::rgb(120, 78, 40);
const PANTS: Color = Color::rgb(58, 58, 104);
const BOOT: Color = Color::rgb(86, 54, 36);
const SCARF: Color = Color::rgb(224, 72, 72);
const OUTLINE: Color = Color::rgb(28, 22, 40);

#[derive(Clone, Copy, Default)]
struct Pose {
    bob: i32,
    leg_l: i32,
    leg_r: i32,
    lift_l: i32,
    lift_r: i32,
    arm_l: i32,
    arm_r: i32,
    tail: i32,
}

fn draw_character(s: &mut Sprite, ox: i32, oy: i32, p: Pose) {
    let b = p.bob;
    for (x, dx, lift) in [(8, p.leg_l, p.lift_l), (13, p.leg_r, p.lift_r)] {
        rect(s, ox + x + dx, oy + 22 + b, 4, 8 - b - lift, PANTS);
        rect(s, ox + x + dx, oy + 30 - lift, 5, 2, BOOT);
    }
    rect(s, ox + 7, oy + 12 + b, 10, 11, TUNIC);
    rect(s, ox + 7, oy + 19 + b, 10, 1, BELT);
    rect(s, ox + 4, oy + 13 + b + p.arm_l, 3, 8, TUNIC_DARK);
    rect(s, ox + 4, oy + 21 + b + p.arm_l, 3, 2, SKIN);
    rect(s, ox + 17, oy + 13 + b + p.arm_r, 3, 8, TUNIC);
    rect(s, ox + 17, oy + 21 + b + p.arm_r, 3, 2, SKIN);
    ellipse(s, ox as f32 + 12.0, (oy + 7 + b) as f32, 6.0, 6.0, HAIR);
    ellipse(s, ox as f32 + 12.5, (oy + 9 + b) as f32, 5.2, 4.2, SKIN);
    rect(s, ox + 11, oy + 8 + b, 1, 2, OUTLINE);
    rect(s, ox + 15, oy + 8 + b, 1, 2, OUTLINE);
    rect(s, ox + 6, oy + 12 + b, 12, 2, SCARF);
    rect(s, ox + 2, oy + 13 + b + p.tail, 5, 2, SCARF);
    outline(s, Rect::new(ox, oy, 24, 32), OUTLINE);
}

fn pose_for(index: i32) -> Pose {
    match index {
        0..=3 => Pose {
            bob: [0, 0, 1, 1][index as usize],
            tail: [0, 1, 1, 0][index as usize],
            ..Pose::default()
        },
        6..=11 => {
            let phase = (index - 6) as f32 * std::f32::consts::TAU / 6.0;
            let (s, c) = phase.sin_cos();
            let leg = (3.0 * s).round() as i32;
            Pose {
                bob: i32::from(s * s > 0.5),
                leg_l: leg,
                leg_r: -leg,
                lift_l: (2.0 * c).round().max(0.0) as i32,
                lift_r: (-2.0 * c).round().max(0.0) as i32,
                arm_l: (2.0 * s).round() as i32,
                arm_r: (-2.0 * s).round() as i32,
                tail: (2.0 * c).round() as i32,
            }
        }
        12 => Pose {
            leg_l: -1,
            leg_r: 1,
            lift_l: 3,
            lift_r: 3,
            arm_l: -5,
            arm_r: -5,
            tail: 2,
            bob: 0,
        },
        _ => Pose {
            leg_l: 2,
            leg_r: -2,
            lift_l: 1,
            lift_r: 1,
            arm_l: -2,
            arm_r: -2,
            tail: -2,
            bob: 0,
        },
    }
}

/// The hero: 6x3 frames of 24x32 (idle 0-3, walk 6-11, jump 12-13).
///
/// # Errors
/// Never in practice; propagates [`RenderError`] from sprite construction.
pub fn character_sheet() -> Result<Spritesheet, RenderError> {
    let mut s = Sprite::filled(6 * 24, 3 * 32, Color::TRANSPARENT)?;
    for index in [0, 1, 2, 3, 6, 7, 8, 9, 10, 11, 12, 13] {
        let (col, row) = (index % 6, index / 6);
        draw_character(&mut s, col * 24, row * 32, pose_for(index));
    }
    Spritesheet::new(s, 24, 32)
}

/// 16x16 grass-topped ground tile.
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn tile_grass() -> Result<Sprite, RenderError> {
    Sprite::from_fn(16, 16, |x, y| {
        let n = hash(x, y, 1) % 100;
        if y < 3 {
            let g = if y == 0 {
                Color::rgb(120, 200, 80)
            } else {
                Color::rgb(82, 168, 68)
            };
            if n < 15 {
                mix(g, Color::WHITE, 0.15)
            } else {
                g
            }
        } else {
            dirt_pixel(x, y, n)
        }
    })
}

/// 16x16 dirt tile.
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn tile_dirt() -> Result<Sprite, RenderError> {
    Sprite::from_fn(16, 16, |x, y| dirt_pixel(x, y, hash(x, y, 2) % 100))
}

fn dirt_pixel(_x: i32, _y: i32, n: u32) -> Color {
    let base = Color::rgb(118, 80, 52);
    match n {
        0..=8 => mix(base, Color::BLACK, 0.25),
        9..=14 => mix(base, Color::WHITE, 0.18),
        _ => base,
    }
}

/// 40x56 tree with an outlined leafy canopy.
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn tree() -> Result<Sprite, RenderError> {
    let mut s = Sprite::filled(40, 56, Color::TRANSPARENT)?;
    rect(&mut s, 17, 30, 6, 26, Color::rgb(104, 68, 40));
    rect(&mut s, 21, 30, 2, 26, Color::rgb(82, 52, 32));
    let dark = Color::rgb(38, 120, 62);
    let mid = Color::rgb(60, 156, 78);
    let light = Color::rgb(112, 196, 98);
    for (cx, cy, rx, ry) in [
        (20.0, 18.0, 16.0, 14.0),
        (10.0, 28.0, 10.0, 9.0),
        (30.0, 28.0, 10.0, 9.0),
    ] {
        ellipse(&mut s, cx, cy, rx, ry, dark);
    }
    for (cx, cy, rx, ry) in [
        (18.0, 15.0, 13.0, 11.0),
        (9.0, 26.0, 7.0, 6.0),
        (28.0, 26.0, 7.0, 6.0),
    ] {
        ellipse(&mut s, cx, cy, rx, ry, mid);
    }
    for (cx, cy, rx, ry) in [(14.0, 11.0, 6.0, 4.0), (7.0, 23.0, 3.0, 2.5)] {
        ellipse(&mut s, cx, cy, rx, ry, light);
    }
    outline(&mut s, Rect::new(0, 0, 40, 56), Color::rgb(24, 54, 40));
    Ok(s)
}

/// 20x12 bush.
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn bush() -> Result<Sprite, RenderError> {
    let mut s = Sprite::filled(20, 12, Color::TRANSPARENT)?;
    ellipse(&mut s, 10.0, 8.0, 9.5, 4.5, Color::rgb(44, 130, 66));
    ellipse(&mut s, 6.0, 7.0, 5.0, 4.0, Color::rgb(66, 164, 84));
    ellipse(&mut s, 14.0, 7.0, 5.0, 4.0, Color::rgb(56, 148, 76));
    outline(&mut s, Rect::new(0, 0, 20, 12), Color::rgb(24, 54, 40));
    Ok(s)
}

/// 6x9 flower; `variant` picks the petal colour.
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn flower(variant: usize) -> Result<Sprite, RenderError> {
    let petals = [
        Color::rgb(240, 90, 120),
        Color::rgb(250, 220, 80),
        Color::rgb(200, 140, 240),
        Color::rgb(250, 250, 250),
    ];
    let mut s = Sprite::filled(6, 9, Color::TRANSPARENT)?;
    rect(&mut s, 2, 4, 1, 5, Color::rgb(60, 150, 70));
    ellipse(&mut s, 2.5, 2.5, 2.5, 2.5, petals[variant % petals.len()]);
    s.set(2, 2, Color::rgb(250, 190, 40));
    Ok(s)
}

/// 8x6 grass tuft.
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn grass_tuft() -> Result<Sprite, RenderError> {
    let mut s = Sprite::filled(8, 6, Color::TRANSPARENT)?;
    for (x, h) in [(1, 3), (2, 5), (3, 4), (4, 6), (5, 4), (6, 3)] {
        rect(
            &mut s,
            x,
            6 - h,
            1,
            h,
            Color::rgb(70 + x as u8 * 8, 170, 70),
        );
    }
    Ok(s)
}

/// 64x24 translucent cloud (soft alpha edges).
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn cloud() -> Result<Sprite, RenderError> {
    let blobs = [
        (32.0, 14.0, 28.0, 8.0),
        (20.0, 12.0, 14.0, 8.0),
        (42.0, 11.0, 15.0, 9.0),
        (31.0, 9.0, 12.0, 7.0),
    ];
    Sprite::from_fn(64, 24, |x, y| {
        let mut a = 0.0f32;
        for (cx, cy, rx, ry) in blobs {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            a = a.max(1.0 - (dx * dx + dy * dy));
        }
        let alpha = (a * 3.0).clamp(0.0, 1.0) * 190.0;
        Color::rgba(255, 246, 240, alpha as u8)
    })
}

/// Seamlessly tiling hill silhouette, `width` x `height`, with a lighter rim.
///
/// # Errors
/// [`RenderError::InvalidDimensions`] for a bad size.
pub fn hills(
    width: i32,
    height: i32,
    body: Color,
    rim: Color,
    seed: u32,
) -> Result<Sprite, RenderError> {
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    let ph = |k: u32| (hash(k as i32, 0, seed) % 628) as f32 / 100.0;
    let (p1, p2, p3) = (ph(1), ph(2), ph(3));
    Sprite::from_fn(width, height, |x, y| {
        let t = x as f32 / w * std::f32::consts::TAU;
        let top = h * 0.45
            + h * 0.28
                * ((t + p1).sin() * 0.6 + (3.0 * t + p2).sin() * 0.3 + (7.0 * t + p3).sin() * 0.1);
        let d = y as f32 - top;
        if d < 0.0 {
            Color::TRANSPARENT
        } else if d < 2.0 {
            rim
        } else {
            mix(body, Color::BLACK, (d / h) * 0.25)
        }
    })
}

/// Opaque dusk sky with a sun, glow and a few stars, sized `width` x `height`.
///
/// # Errors
/// [`RenderError::InvalidDimensions`] for a bad size.
pub fn sky(width: i32, height: i32) -> Result<Sprite, RenderError> {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let (top, mid, low) = (
        Color::rgb(22, 36, 92),
        Color::rgb(132, 86, 150),
        Color::rgb(255, 172, 120),
    );
    let (sx, sy, sr) = (w * 0.72, h * 0.52, h * 0.07);
    Sprite::from_fn(width, height, |x, y| {
        let t = y as f32 / h;
        let mut c = if t < 0.6 {
            mix(top, mid, t / 0.6)
        } else {
            mix(mid, low, (t - 0.6) / 0.4)
        };
        let d = ((x as f32 - sx).powi(2) + (y as f32 - sy).powi(2)).sqrt();
        if d < sr {
            c = Color::rgb(255, 240, 200);
        } else {
            let glow = (1.0 - (d - sr) / (h * 0.3)).clamp(0.0, 1.0);
            c = mix(c, Color::rgb(255, 205, 150), glow * glow * 0.6);
        }
        if t < 0.4 && hash(x, y, 7).is_multiple_of(900) {
            c = mix(c, Color::WHITE, 0.8);
        }
        c
    })
}

/// Soft round glow with a radial alpha falloff (`size` x `size`).
///
/// # Errors
/// [`RenderError::InvalidDimensions`] for a bad size.
pub fn glow(size: i32, color: Color) -> Result<Sprite, RenderError> {
    let r = size.max(1) as f32 * 0.5;
    Sprite::from_fn(size, size, |x, y| {
        let d = (((x as f32 + 0.5 - r).powi(2) + (y as f32 + 0.5 - r).powi(2)).sqrt() / r).min(1.0);
        let a = (1.0 - d) * (1.0 - d);
        color.with_alpha((a * f32::from(color.a())) as u8)
    })
}

/// Spinning coin: 4 frames of 12x12 (a cheap animated sprite for workloads).
///
/// # Errors
/// Propagates [`RenderError`] from sprite construction.
pub fn coin_sheet() -> Result<Spritesheet, RenderError> {
    let mut s = Sprite::filled(48, 12, Color::TRANSPARENT)?;
    for (i, rx) in [5.0f32, 3.5, 1.5, 3.5].into_iter().enumerate() {
        let ox = i as i32 * 12;
        let region = Rect::new(ox, 0, 12, 12);
        let mut tmp = Sprite::filled(12, 12, Color::TRANSPARENT)?;
        ellipse(&mut tmp, 6.0, 6.0, rx, 5.0, Color::rgb(246, 200, 60));
        ellipse(
            &mut tmp,
            5.5,
            5.0,
            (rx - 1.5).max(0.5),
            3.5,
            Color::rgb(255, 232, 120),
        );
        for y in 0..12 {
            for x in 0..12 {
                if let Some(p) = tmp.get(x, y) {
                    s.set(ox + x, y, p);
                }
            }
        }
        outline(&mut s, region, Color::rgb(120, 70, 20));
    }
    Spritesheet::new(s, 12, 12)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opaque_count(s: &Sprite) -> usize {
        s.pixels().iter().filter(|&&p| p >> 24 != 0).count()
    }

    #[test]
    fn all_generators_succeed_with_expected_sizes() -> Result<(), RenderError> {
        let sheet = character_sheet()?;
        assert_eq!(sheet.frame_count(), 18);
        assert_eq!(sheet.sprite().width(), 144);
        assert_eq!((tile_grass()?.width(), tile_dirt()?.height()), (16, 16));
        assert_eq!(tree()?.height(), 56);
        assert_eq!(bush()?.width(), 20);
        assert_eq!(flower(9)?.width(), 6);
        assert_eq!(grass_tuft()?.height(), 6);
        assert_eq!(cloud()?.width(), 64);
        assert_eq!(
            hills(320, 90, Color::rgb(1, 2, 3), Color::WHITE, 3)?.width(),
            320
        );
        assert_eq!(sky(320, 180)?.height(), 180);
        assert_eq!(glow(8, Color::WHITE)?.width(), 8);
        assert_eq!(coin_sheet()?.frame_count(), 4);
        Ok(())
    }

    #[test]
    fn character_frames_are_drawn_and_distinct() -> Result<(), RenderError> {
        let sheet = character_sheet()?;
        let mut hashes = Vec::new();
        for i in [0, 1, 2, 3, 6, 7, 8, 9, 10, 11, 12, 13] {
            let r = sheet.frame_rect(i).ok_or(RenderError::InvalidFrameSize {
                frame_w: 24,
                frame_h: 32,
            })?;
            let mut h = 0u64;
            let mut count = 0;
            for y in r.y..r.y + r.h {
                for x in r.x..r.x + r.w {
                    let p = sheet.sprite().get(x, y).map_or(0, |c| c.0);
                    if p >> 24 != 0 {
                        count += 1;
                    }
                    h = h.wrapping_mul(1_099_511_628_211).wrapping_add(u64::from(p));
                }
            }
            assert!(count > 150, "frame {i} nearly empty ({count})");
            hashes.push(h);
        }
        // Walk frames must differ from each other (an animation, not a still).
        let walk = &hashes[4..10];
        for i in 0..walk.len() {
            for j in i + 1..walk.len() {
                assert_ne!(walk[i], walk[j], "walk frames {i} and {j} identical");
            }
        }
        Ok(())
    }

    #[test]
    fn generators_are_deterministic() -> Result<(), RenderError> {
        assert_eq!(tile_grass()?.pixels(), tile_grass()?.pixels());
        assert_eq!(sky(64, 32)?.pixels(), sky(64, 32)?.pixels());
        assert_eq!(
            character_sheet()?.sprite().pixels(),
            character_sheet()?.sprite().pixels()
        );
        Ok(())
    }

    #[test]
    fn sky_is_opaque_and_cloud_is_translucent() -> Result<(), RenderError> {
        assert!(sky(64, 32)?.pixels().iter().all(|&p| p >> 24 == 255));
        let c = cloud()?;
        assert!(c.pixels().iter().any(|&p| (1..255).contains(&(p >> 24))));
        assert!(opaque_count(&c) > 100);
        Ok(())
    }

    #[test]
    fn hills_tile_seamlessly() -> Result<(), RenderError> {
        let h = hills(128, 60, Color::rgb(30, 60, 40), Color::rgb(60, 90, 70), 5)?;
        let col = |x: i32| {
            (0..60)
                .find(|&y| h.get(x, y).is_some_and(|c| c.a() != 0))
                .unwrap_or(60)
        };
        assert!((col(0) - col(127)).abs() <= 3, "{} vs {}", col(0), col(127));
        Ok(())
    }
}
