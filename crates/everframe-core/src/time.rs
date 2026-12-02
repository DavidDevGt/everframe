// SPDX-License-Identifier: MPL-2.0
use std::time::Duration;

const NS_PER_SEC: u64 = 1_000_000_000;

/// Length in nanoseconds of one step at `hz` steps per second (`hz` clamped to 1..=1000).
///
/// `const` so applications can derive their per-step `dt` from the same
/// definition [`FixedTimestep::new`] uses, instead of repeating the division.
pub const fn step_nanos_for(hz: u32) -> u64 {
    let hz = if hz < 1 {
        1
    } else if hz > 1000 {
        1000
    } else {
        hz
    };
    NS_PER_SEC / hz as u64
}

/// Fixed-timestep accumulator ("fix your timestep").
///
/// The renderer runs as often as it likes; the simulation advances in exact
/// `1 / hz` steps. Integer nanoseconds make the step count deterministic.
///
/// Two protections avoid the "spiral of death":
/// * a single frame longer than `max_frame` is clamped (window drag, suspend,
///   debugger pause);
/// * at most `max_steps` simulation steps run per frame; the excess time is
///   discarded and counted in [`dropped`](Self::dropped).
#[derive(Clone, Debug)]
pub struct FixedTimestep {
    step_ns: u64,
    max_frame_ns: u64,
    max_steps: u32,
    acc_ns: u64,
    dropped_ns: u64,
}

impl FixedTimestep {
    /// Creates a timestep of `hz` steps per second (clamped to 1..=1000),
    /// with a 250 ms frame clamp and at most 8 steps per frame.
    pub fn new(hz: u32) -> Self {
        Self {
            step_ns: step_nanos_for(hz),
            max_frame_ns: 250_000_000,
            max_steps: 8,
            acc_ns: 0,
            dropped_ns: 0,
        }
    }

    /// Overrides the frame clamp and the per-frame step cap (`max_steps >= 1`).
    pub fn with_limits(mut self, max_frame: Duration, max_steps: u32) -> Self {
        self.max_frame_ns = u64::try_from(max_frame.as_nanos()).unwrap_or(u64::MAX);
        self.max_steps = max_steps.max(1);
        self
    }

    /// Adds `frame` (real elapsed time) and returns how many fixed steps to simulate.
    pub fn advance(&mut self, frame: Duration) -> u32 {
        let frame_ns = u64::try_from(frame.as_nanos()).unwrap_or(u64::MAX);
        self.acc_ns = self.acc_ns.saturating_add(frame_ns.min(self.max_frame_ns));
        let total = self.acc_ns / self.step_ns;
        self.acc_ns %= self.step_ns;
        let steps = total.min(u64::from(self.max_steps));
        self.dropped_ns += (total - steps) * self.step_ns;
        steps as u32
    }

    /// Discards accumulated time (use after a pause so the game does not "catch up").
    pub fn reset(&mut self) {
        self.acc_ns = 0;
    }

    /// Fixed step length in nanoseconds.
    pub fn step_nanos(&self) -> u64 {
        self.step_ns
    }

    /// Total simulated time discarded by the step cap, in nanoseconds.
    pub fn dropped(&self) -> u64 {
        self.dropped_ns
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn exact_step_count_and_remainder() {
        let mut t = FixedTimestep::new(100); // 10 ms
        assert_eq!(t.advance(ms(5)), 0);
        assert_eq!(t.advance(ms(5)), 1);
        assert_eq!(t.advance(ms(35)), 3);
        // The 5 ms left over carries into the next frame.
        assert_eq!(t.advance(ms(5)), 1);
    }

    #[test]
    fn steps_independent_of_frame_rate() {
        // One second of real time produces exactly 60 steps however it is sliced.
        for slice_us in [1_000u64, 3_333, 16_666, 16_667, 50_000, 100_000] {
            let mut t = FixedTimestep::new(60);
            let (mut total, mut elapsed_us) = (0u32, 0u64);
            while elapsed_us < 1_000_000 {
                let d = slice_us.min(1_000_000 - elapsed_us);
                total += t.advance(Duration::from_micros(d));
                elapsed_us += d;
            }
            assert_eq!(total, 60, "slice {slice_us}us");
        }
    }

    #[test]
    fn large_jump_is_clamped_and_capped() {
        let mut t = FixedTimestep::new(60).with_limits(ms(250), 5);
        let steps = t.advance(Duration::from_secs(3600));
        assert_eq!(steps, 5);
        assert!(t.dropped() > 0);
        assert_eq!(t.advance(Duration::ZERO), 0);
    }

    #[test]
    fn reset_drops_backlog() {
        let mut t = FixedTimestep::new(10);
        assert_eq!(t.advance(ms(95)), 0);
        t.reset();
        assert_eq!(t.advance(ms(5)), 0);
        assert_eq!(t.advance(Duration::MAX), 2); // clamped to 250 ms => 2 steps (+ remainder)
    }

    #[test]
    fn hz_is_clamped() {
        assert_eq!(FixedTimestep::new(0).step_nanos(), NS_PER_SEC);
        assert_eq!(FixedTimestep::new(u32::MAX).step_nanos(), NS_PER_SEC / 1000);
        assert_eq!(FixedTimestep::new(60).step_nanos(), step_nanos_for(60));
    }
}
