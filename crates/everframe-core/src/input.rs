// SPDX-License-Identifier: MPL-2.0

/// Keys the runtime understands (backend-independent).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// `A`.
    A,
    /// `D`.
    D,
    /// `W`.
    W,
    /// `S`.
    S,
    /// Space bar.
    Space,
    /// Escape.
    Escape,
    /// F1.
    F1,
    /// F2.
    F2,
    /// `P`.
    P,
}

impl Key {
    /// Every key, in discriminant order.
    pub const ALL: [Key; 13] = [
        Key::Left,
        Key::Right,
        Key::Up,
        Key::Down,
        Key::A,
        Key::D,
        Key::W,
        Key::S,
        Key::Space,
        Key::Escape,
        Key::F1,
        Key::F2,
        Key::P,
    ];

    const fn index(self) -> usize {
        self as usize
    }
}

const N: usize = Key::ALL.len();

/// Keyboard state: held keys plus latched press edges.
///
/// Edges are *latched*: a press stays visible until consumed with
/// [`take_pressed`](Self::take_pressed), so it cannot be lost on a frame in
/// which no simulation step runs.
#[derive(Clone, Debug, Default)]
pub struct Input {
    down: [bool; N],
    pressed: [bool; N],
}

impl Input {
    /// Creates an empty state (nothing held).
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the current state of a key. Repeated "down" reports for a held
    /// key (OS key repeat) do not create new press edges.
    pub fn set(&mut self, key: Key, is_down: bool) {
        let i = key.index();
        if is_down && !self.down[i] {
            self.pressed[i] = true;
        }
        self.down[i] = is_down;
    }

    /// True while the key is held.
    pub fn down(&self, key: Key) -> bool {
        self.down[key.index()]
    }

    /// Returns whether the key was pressed since the last call, clearing the latch.
    pub fn take_pressed(&mut self, key: Key) -> bool {
        std::mem::take(&mut self.pressed[key.index()])
    }

    /// Marks every key as up and drops pending press edges. Used when the
    /// window loses focus: the key-up events will never arrive, so held keys
    /// must not stay "stuck".
    pub fn release_all(&mut self) {
        self.down = [false; N];
        self.pressed = [false; N];
    }

    /// Drops pending press edges but keeps the held state. Used when focus is
    /// regained, so keys already held do not register as fresh presses.
    pub fn clear_edges(&mut self) {
        self.pressed = [false; N];
    }
}

/// Mouse buttons the runtime understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    /// Primary button.
    Left,
    /// Wheel button.
    Middle,
    /// Secondary button.
    Right,
}

impl MouseButton {
    /// Every button, in discriminant order.
    pub const ALL: [MouseButton; 3] = [MouseButton::Left, MouseButton::Middle, MouseButton::Right];

    const fn index(self) -> usize {
        self as usize
    }
}

/// Mouse state in **framebuffer** coordinates (the window's scaling and
/// letterboxing are already undone by the platform layer), with the same
/// latched-edge model as [`Input`].
#[derive(Clone, Debug, Default)]
pub struct Mouse {
    position: Option<(i32, i32)>,
    down: [bool; 3],
    pressed: [bool; 3],
}

impl Mouse {
    /// Creates a state with the cursor outside and nothing held.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the cursor position; `None` when it is outside the picture
    /// (outside the window or over the letterbox bars).
    pub fn set_position(&mut self, position: Option<(i32, i32)>) {
        self.position = position;
    }

    /// Records the current state of a button (edges derived as in [`Input::set`]).
    pub fn set_button(&mut self, button: MouseButton, is_down: bool) {
        let i = button.index();
        if is_down && !self.down[i] {
            self.pressed[i] = true;
        }
        self.down[i] = is_down;
    }

    /// Cursor position in framebuffer pixels, or `None` when outside the picture.
    pub fn position(&self) -> Option<(i32, i32)> {
        self.position
    }

    /// True while the button is held.
    pub fn down(&self, button: MouseButton) -> bool {
        self.down[button.index()]
    }

    /// Returns whether the button was pressed since the last call, clearing the latch.
    pub fn take_pressed(&mut self, button: MouseButton) -> bool {
        std::mem::take(&mut self.pressed[button.index()])
    }

    /// Releases every button, drops edges and hides the cursor (focus lost).
    pub fn release_all(&mut self) {
        *self = Self::default();
    }

    /// Drops pending press edges but keeps held state (focus regained).
    pub fn clear_edges(&mut self) {
        self.pressed = [false; 3];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_is_latched_until_taken() {
        let mut i = Input::new();
        i.set(Key::Space, true);
        i.set(Key::Space, true); // OS key repeat
        assert!(i.down(Key::Space));
        assert!(i.take_pressed(Key::Space));
        assert!(!i.take_pressed(Key::Space));
        assert!(i.down(Key::Space));
    }

    #[test]
    fn release_all_clears_held_keys_and_edges() {
        let mut i = Input::new();
        i.set(Key::A, true);
        i.release_all();
        assert!(!i.down(Key::A));
        assert!(!i.take_pressed(Key::A));
    }

    #[test]
    fn clear_edges_keeps_held_state() {
        let mut i = Input::new();
        i.set(Key::D, true);
        i.clear_edges();
        assert!(i.down(Key::D));
        assert!(!i.take_pressed(Key::D));
        i.set(Key::D, false);
        i.set(Key::D, true);
        assert!(i.take_pressed(Key::D), "a real new press still registers");
    }

    #[test]
    fn mouse_buttons_latch_and_focus_loss_resets() {
        let mut m = Mouse::new();
        assert_eq!(m.position(), None);
        m.set_position(Some((5, 6)));
        m.set_button(MouseButton::Left, true);
        m.set_button(MouseButton::Left, true);
        assert!(m.down(MouseButton::Left) && !m.down(MouseButton::Right));
        assert!(m.take_pressed(MouseButton::Left));
        assert!(!m.take_pressed(MouseButton::Left));
        assert_eq!(m.position(), Some((5, 6)));
        m.release_all();
        assert!(!m.down(MouseButton::Left));
        assert_eq!(m.position(), None);
    }

    #[test]
    fn all_keys_have_distinct_indices() {
        for (n, k) in Key::ALL.iter().enumerate() {
            assert_eq!(k.index(), n);
        }
    }
}
