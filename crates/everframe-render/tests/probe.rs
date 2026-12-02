// SPDX-License-Identifier: MPL-2.0
//! Micro-benchmark of each draw path in ns per destination pixel.
//!
//! Not a pass/fail test: run manually with
//! `cargo test -p everframe-render --release --test probe -- --ignored --nocapture`.
//! Numbers are only meaningful for the machine and build that printed them.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use everframe_math::{Rect, Vec2};
use everframe_render::{Color, SoftwareRenderer, Sprite};
use std::hint::black_box;
use std::time::Instant;

fn sprite(alpha: impl Fn(i32, i32) -> u8) -> Sprite {
    Sprite::from_fn(12, 12, |x, y| {
        Color::rgba(200, (x * 20) as u8, (y * 20) as u8, alpha(x, y))
    })
    .unwrap()
}

fn measure(label: &str, pixels_per_call: f64, mut f: impl FnMut()) {
    for _ in 0..2000 {
        f();
    }
    let calls = 200_000;
    let t = Instant::now();
    for _ in 0..calls {
        f();
    }
    let ns = t.elapsed().as_nanos() as f64;
    println!(
        "{label:<34} {:>7.2} ns/px  {:>8.1} ns/call",
        ns / (f64::from(calls) * pixels_per_call),
        ns / f64::from(calls)
    );
}

#[test]
#[ignore = "manual micro-benchmark"]
fn draw_path_costs() {
    let mut r = SoftwareRenderer::new(960, 540).unwrap();
    let opaque = sprite(|_, _| 255);
    let edge = sprite(|x, y| if (x + y) % 3 == 0 { 0 } else { 255 });
    let soft = sprite(|_, _| 128);
    let src = opaque.bounds();
    println!(
        "--- {} ---",
        if cfg!(debug_assertions) {
            "DEBUG"
        } else {
            "release"
        }
    );
    measure("blit 12x12 opaque", 144.0, || {
        r.draw_sprite(black_box(&opaque), 100, 100)
    });
    measure("blit 12x12 1/3 transparent", 144.0, || {
        r.draw_sprite(black_box(&edge), 100, 100)
    });
    measure("blit 12x12 alpha=128", 144.0, || {
        r.draw_sprite(black_box(&soft), 100, 100)
    });
    for (label, spr) in [("opaque", &opaque), ("alpha=128", &soft)] {
        measure(&format!("scaled 3x (36x36) {label}"), 1296.0, || {
            let _ = r.draw_sprite_scaled(black_box(spr), src, Rect::new(100, 100, 36, 36), false);
        });
    }
    measure("scaled 3x flipped (36x36)", 1296.0, || {
        let _ = r.draw_sprite_scaled(black_box(&opaque), src, Rect::new(100, 100, 36, 36), true);
    });
    measure("rotated 3x 0.7rad (~36x36 box)", 1296.0 * 1.35, || {
        let _ = r.draw_sprite_rotated(black_box(&opaque), src, Vec2::new(120.0, 120.0), 0.7, 3.0);
    });
    measure("fill_rect 36x36 opaque", 1296.0, || {
        r.fill_rect(black_box(Rect::new(100, 100, 36, 36)), Color::WHITE)
    });
    measure("clear 960x540", 960.0 * 540.0, || {
        r.clear(black_box(Color::BLACK))
    });
}
