// SPDX-License-Identifier: MPL-2.0

/// Window changes observed between two polls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowEvents {
    /// New size in physical pixels, when it changed.
    pub resized: Option<(u32, u32)>,
    /// New focus state, when it changed (`Some(false)` = focus lost).
    pub focus_changed: Option<bool>,
    /// The window was closed since the last poll.
    pub close_requested: bool,
}

/// Turns polled window state into change events.
///
/// The backend (`minifb`) offers state queries, not an event queue, so changes
/// are detected by comparing consecutive polls. Pure logic, no window needed.
#[derive(Clone, Copy, Debug)]
pub struct WindowTracker {
    size: (u32, u32),
    focused: bool,
    open: bool,
}

impl WindowTracker {
    /// Starts from the window's initial state.
    pub fn new(size: (u32, u32), focused: bool) -> Self {
        Self {
            size,
            focused,
            open: true,
        }
    }

    /// Last observed focus state.
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Compares the current state with the previous poll and reports changes.
    pub fn observe(&mut self, size: (u32, u32), focused: bool, open: bool) -> WindowEvents {
        let events = WindowEvents {
            resized: (size != self.size).then_some(size),
            focus_changed: (focused != self.focused).then_some(focused),
            close_requested: self.open && !open,
        };
        self.size = size;
        self.focused = focused;
        self.open = open;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_each_change_once() {
        let mut t = WindowTracker::new((960, 540), true);
        assert_eq!(t.observe((960, 540), true, true), WindowEvents::default());
        let e = t.observe((1280, 720), true, true);
        assert_eq!(e.resized, Some((1280, 720)));
        assert_eq!(t.observe((1280, 720), true, true), WindowEvents::default());
        assert_eq!(
            t.observe((1280, 720), false, true).focus_changed,
            Some(false)
        );
        assert!(!t.focused());
        assert_eq!(t.observe((1280, 720), true, true).focus_changed, Some(true));
    }

    #[test]
    fn close_is_reported_once() {
        let mut t = WindowTracker::new((10, 10), true);
        assert!(t.observe((10, 10), true, false).close_requested);
        assert!(!t.observe((10, 10), true, false).close_requested);
    }
}
