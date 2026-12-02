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
    fn all_keys_have_distinct_indices() {
        for (n, k) in Key::ALL.iter().enumerate() {
            assert_eq!(k.index(), n);
        }
    }
}
