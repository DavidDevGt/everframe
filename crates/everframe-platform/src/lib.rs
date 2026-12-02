// SPDX-License-Identifier: MPL-2.0
//! Window, keyboard polling and framebuffer presentation, built on `minifb`.
//!
//! The framebuffer's `0xAARRGGBB` layout is exactly what `minifb` expects
//! (it ignores the top byte), so presenting needs **no per-frame pixel
//! conversion**. Scaling to the window size is done by `minifb` on the CPU.
//! Nothing here needs a GPU.
//!
//! **Capabilities (minifb 0.28, X11):** keyboard, mouse position and three
//! buttons, window size, focus and close are available (by polling). Not
//! available: gamepad, touch, mouse wheel in this API, key-up/down event
//! ordering between polls, Wayland-native focus semantics (unverified).
#![forbid(unsafe_code)]

use everframe_core::{Input, Key, Mouse, MouseButton, WindowEvents, WindowTracker};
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
    tracker: WindowTracker,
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

const fn native_button(button: MouseButton) -> minifb::MouseButton {
    match button {
        MouseButton::Left => minifb::MouseButton::Left,
        MouseButton::Middle => minifb::MouseButton::Middle,
        MouseButton::Right => minifb::MouseButton::Right,
    }
}

/// Maps a cursor position in window pixels to framebuffer pixels, undoing the
/// aspect-preserving, centred scaling `minifb` applies
/// (`ScaleMode::AspectRatioStretch`). `None` over the letterbox bars, outside
/// the window, or for degenerate sizes.
pub fn window_to_framebuffer(
    pos: (f32, f32),
    window: (f32, f32),
    fb: (i32, i32),
) -> Option<(i32, i32)> {
    let (fw, fh) = (fb.0 as f32, fb.1 as f32);
    if window.0 < 1.0 || window.1 < 1.0 || fw < 1.0 || fh < 1.0 {
        return None;
    }
    let scale = (window.0 / fw).min(window.1 / fh);
    let (off_x, off_y) = ((window.0 - fw * scale) / 2.0, (window.1 - fh * scale) / 2.0);
    let (x, y) = ((pos.0 - off_x) / scale, (pos.1 - off_y) / scale);
    if x < 0.0 || y < 0.0 || x >= fw || y >= fh || !x.is_finite() || !y.is_finite() {
        return None;
    }
    Some((x as i32, y as i32))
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
        let mut inner = inner;
        let (w, h) = inner.get_size();
        let tracker = WindowTracker::new((w as u32, h as u32), inner.is_active());
        Ok(Self { inner, tracker })
    }

    /// True until the user closes the window.
    pub fn is_open(&self) -> bool {
        self.inner.is_open()
    }

    /// Current window size in physical pixels.
    pub fn size(&self) -> (u32, u32) {
        let (w, h) = self.inner.get_size();
        (w as u32, h as u32)
    }

    /// Focus state as of the last [`poll`](Self::poll).
    pub fn focused(&self) -> bool {
        self.tracker.focused()
    }

    /// Shows or hides the system cursor over the window (a syscall to the
    /// window system: call on change, not every frame).
    pub fn set_cursor_visible(&mut self, visible: bool) {
        self.inner.set_cursor_visibility(visible);
    }

    /// Updates the window title.
    pub fn set_title(&mut self, title: &str) {
        self.inner.set_title(title);
    }

    /// Polls keyboard, mouse, size, focus and close state into `input` and
    /// `mouse` and returns what changed since the previous poll. Call after
    /// `present` (which pumps window events).
    ///
    /// Focus policy: while the window is unfocused all keys and buttons read as
    /// up and the cursor as outside, so nothing stays "stuck"; when focus
    /// returns, keys still held count as held but **not** as new presses.
    ///
    /// `fb` is only used for its size, to map the cursor into framebuffer pixels.
    pub fn poll(&mut self, input: &mut Input, mouse: &mut Mouse, fb: &Framebuffer) -> WindowEvents {
        let (w, h) = self.inner.get_size();
        let focused = self.inner.is_active();
        let events = self
            .tracker
            .observe((w as u32, h as u32), focused, self.inner.is_open());
        if !focused {
            input.release_all();
            mouse.release_all();
            return events;
        }
        for key in Key::ALL {
            input.set(key, self.inner.is_key_down(native(key)));
        }
        let cursor = self
            .inner
            .get_unscaled_mouse_pos(minifb::MouseMode::Discard)
            .and_then(|(x, y)| {
                window_to_framebuffer((x, y), (w as f32, h as f32), (fb.width(), fb.height()))
            });
        mouse.set_position(cursor);
        for button in MouseButton::ALL {
            mouse.set_button(button, self.inner.get_mouse_down(native_button(button)));
        }
        if events.focus_changed == Some(true) {
            input.clear_edges();
            mouse.clear_edges();
        }
        events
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_exact_scale_and_edges() {
        // 640x360 picture in a 1280x720 window: scale 2, no bars.
        assert_eq!(
            window_to_framebuffer((0.0, 0.0), (1280.0, 720.0), (640, 360)),
            Some((0, 0))
        );
        assert_eq!(
            window_to_framebuffer((100.0, 50.0), (1280.0, 720.0), (640, 360)),
            Some((50, 25))
        );
        assert_eq!(
            window_to_framebuffer((1279.9, 719.9), (1280.0, 720.0), (640, 360)),
            Some((639, 359))
        );
        assert_eq!(
            window_to_framebuffer((1280.0, 10.0), (1280.0, 720.0), (640, 360)),
            None
        );
    }

    #[test]
    fn letterbox_bars_are_outside() {
        // 320x180 picture in a 960x720 window: scale 3, 90 px bars top and bottom.
        let w = (960.0, 720.0);
        assert_eq!(window_to_framebuffer((10.0, 50.0), w, (320, 180)), None);
        assert_eq!(
            window_to_framebuffer((30.0, 90.0), w, (320, 180)),
            Some((10, 0))
        );
        assert_eq!(window_to_framebuffer((30.0, 630.0), w, (320, 180)), None);
        // 320x180 in a 1000x180 window: scale 1, 340 px bars left and right.
        assert_eq!(
            window_to_framebuffer((339.0, 5.0), (1000.0, 180.0), (320, 180)),
            None
        );
        assert_eq!(
            window_to_framebuffer((340.0, 5.0), (1000.0, 180.0), (320, 180)),
            Some((0, 5))
        );
    }

    #[test]
    fn degenerate_inputs_are_none() {
        assert_eq!(
            window_to_framebuffer((1.0, 1.0), (0.0, 0.0), (320, 180)),
            None
        );
        assert_eq!(
            window_to_framebuffer((1.0, 1.0), (10.0, 10.0), (0, 0)),
            None
        );
        assert_eq!(
            window_to_framebuffer((f32::NAN, 1.0), (10.0, 10.0), (10, 10)),
            None
        );
    }
}
