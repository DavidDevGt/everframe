// SPDX-License-Identifier: MPL-2.0

/// A sequence of spritesheet frame indices played at a fixed rate.
#[derive(Clone, Copy, Debug)]
pub struct Clip {
    /// Spritesheet frame indices, in playback order.
    pub frames: &'static [usize],
    /// Playback rate in frames per second.
    pub fps: u32,
    /// Wrap around at the end (otherwise hold the last frame).
    pub looping: bool,
}

/// Playback position for a [`Clip`].
///
/// Time is accumulated in integer nanoseconds from the fixed simulation step,
/// so the same inputs always select the same frame regardless of render FPS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Animator {
    elapsed_ns: u64,
}

impl Animator {
    /// Starts at the first frame.
    pub fn new() -> Self {
        Self::default()
    }

    /// Rewinds to the first frame.
    pub fn restart(&mut self) {
        self.elapsed_ns = 0;
    }

    /// Advances playback by `dt_ns` nanoseconds.
    pub fn advance(&mut self, dt_ns: u64) {
        self.elapsed_ns = self.elapsed_ns.saturating_add(dt_ns);
    }

    /// Spritesheet frame index to draw now (`0` for an empty clip).
    pub fn frame(&self, clip: &Clip) -> usize {
        let n = clip.frames.len();
        if n == 0 {
            return 0;
        }
        let step = u128::from(self.elapsed_ns) * u128::from(clip.fps) / 1_000_000_000;
        let step = usize::try_from(step).unwrap_or(usize::MAX);
        let i = if clip.looping {
            step % n
        } else {
            step.min(n - 1)
        };
        clip.frames.get(i).copied().unwrap_or(0)
    }

    /// True when a non-looping clip has reached its last frame.
    pub fn finished(&self, clip: &Clip) -> bool {
        if clip.looping || clip.frames.is_empty() {
            return false;
        }
        u128::from(self.elapsed_ns) * u128::from(clip.fps) / 1_000_000_000
            >= clip.frames.len() as u128 - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOP: Clip = Clip {
        frames: &[10, 11, 12],
        fps: 10,
        looping: true,
    };
    const ONCE: Clip = Clip {
        frames: &[3, 4],
        fps: 10,
        looping: false,
    };

    #[test]
    fn loops_at_clip_rate() {
        let mut a = Animator::new();
        assert_eq!(a.frame(&LOOP), 10);
        a.advance(99_999_999);
        assert_eq!(a.frame(&LOOP), 10);
        a.advance(1);
        assert_eq!(a.frame(&LOOP), 11);
        a.advance(200_000_000);
        assert_eq!(a.frame(&LOOP), 10); // wrapped
    }

    #[test]
    fn non_looping_holds_last_frame() {
        let mut a = Animator::new();
        assert!(!a.finished(&ONCE));
        a.advance(5_000_000_000);
        assert_eq!(a.frame(&ONCE), 4);
        assert!(a.finished(&ONCE));
        a.restart();
        assert_eq!(a.frame(&ONCE), 3);
    }

    #[test]
    fn same_total_time_same_frame_regardless_of_step() {
        let (mut a, mut b) = (Animator::new(), Animator::new());
        for _ in 0..60 {
            a.advance(16_666_666);
        }
        for _ in 0..120 {
            b.advance(8_333_333);
        }
        assert_eq!(a.frame(&LOOP), b.frame(&LOOP));
    }

    #[test]
    fn empty_clip_and_extreme_time_are_safe() {
        let empty = Clip {
            frames: &[],
            fps: 60,
            looping: true,
        };
        let mut a = Animator::new();
        a.advance(u64::MAX);
        a.advance(u64::MAX);
        assert_eq!(a.frame(&empty), 0);
        assert!(a.frame(&LOOP) >= 10);
        assert_eq!(Animator::new().frame(&Clip { fps: 0, ..LOOP }), 10);
    }
}
