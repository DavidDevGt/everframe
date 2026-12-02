// SPDX-License-Identifier: MPL-2.0
//! Window, keyboard polling and framebuffer presentation, built on `minifb`.
//!
//! The framebuffer's `0xAARRGGBB` layout is exactly what `minifb` expects
//! (it ignores the top byte), so presenting needs **no per-frame pixel
//! conversion**. Scaling to the window size is done by `minifb` on the CPU.
//! Nothing here needs a GPU.
#![forbid(unsafe_code)]

use everframe_core::{Input, Key};
use everframe_render::Framebuffer;
use std::fmt;

/// Error creating or presenting to the window.
#[derive(Debug)]
pub struct PlatformError(String);

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "platform error: {}", self.0)
    }
}

impl std::error::Error for PlatformError {}

/// A resizable window that shows a [`Framebuffer`] scaled (aspect preserved) to fit.
pub struct Window {
    inner: minifb::Window,
}

/// Maps our key to `minifb`'s. A `match` (not a table) so adding a [`Key`] variant
/// fails to compile here until it is mapped.
const fn native(key: Key) -> minifb::Key {
    match key {
        Key::Left => minifb::Key::Left,
        Key::Right => minifb::Key::Right,
        Key::Up => minifb::Key::Up,
        Key::Down => minifb::Key::Down,
        Key::A => minifb::Key::A,
        Key::D => minifb::Key::D,
        Key::W => minifb::Key::W,
        Key::S => minifb::Key::S,
        Key::Space => minifb::Key::Space,
        Key::Escape => minifb::Key::Escape,
        Key::F1 => minifb::Key::F1,
        Key::F2 => minifb::Key::F2,
        Key::P => minifb::Key::P,
    }
}

impl Window {
    /// Opens a window of `width` x `height` physical pixels.
    ///
    /// # Errors
    /// [`PlatformError`] when no display is available or creation fails.
    pub fn new(title: &str, width: usize, height: usize) -> Result<Self, PlatformError> {
        let options = minifb::WindowOptions {
            resize: true,
            scale_mode: minifb::ScaleMode::AspectRatioStretch,
            ..minifb::WindowOptions::default()
        };
        let inner = minifb::Window::new(title, width, height, options)
            .map_err(|e| PlatformError(e.to_string()))?;
        Ok(Self { inner })
    }

    /// True until the user closes the window.
    pub fn is_open(&self) -> bool {
        self.inner.is_open()
    }

    /// Updates the window title.
    pub fn set_title(&mut self, title: &str) {
        self.inner.set_title(title);
    }

    /// Copies the current keyboard state into `input` (edges are derived there).
    /// Call after `present` (which pumps window events).
    pub fn poll_input(&self, input: &mut Input) {
        for key in Key::ALL {
            input.set(key, self.inner.is_key_down(native(key)));
        }
    }

    /// Shows the framebuffer, scaling it to the window, and pumps window events.
    ///
    /// # Errors
    /// [`PlatformError`] if the window system rejects the update.
    pub fn present(&mut self, fb: &Framebuffer) -> Result<(), PlatformError> {
        self.inner
            .update_with_buffer(fb.pixels(), fb.width() as usize, fb.height() as usize)
            .map_err(|e| PlatformError(e.to_string()))
    }
}
