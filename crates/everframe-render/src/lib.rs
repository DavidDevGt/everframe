// SPDX-License-Identifier: MPL-2.0
//! Everframe CPU renderer.
//!
//! * [`Framebuffer`] — an owned `0xAARRGGBB` pixel buffer (see ADR-0008 for why).
//! * [`Sprite`] / [`Spritesheet`] — straight-alpha `0xAARRGGBB` images.
//! * [`SoftwareRenderer`] — clear, rectangles, sprite blitting, alpha blending,
//!   clipping, nearest-neighbour scaling, spritesheet regions, rotation and
//!   bitmap text. Entirely safe Rust, no GPU, no allocation while drawing.
#![forbid(unsafe_code)]

mod color;
mod draw;
mod error;
mod font;
mod framebuffer;
mod sprite;

pub use color::{blend_over, Color};
pub use draw::{DrawStats, SoftwareRenderer};
pub use error::RenderError;
pub use font::BitmapFont;
pub use framebuffer::{Framebuffer, MAX_DIMENSION};
pub use sprite::{Sprite, Spritesheet};
