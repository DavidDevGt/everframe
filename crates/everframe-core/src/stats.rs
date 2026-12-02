// SPDX-License-Identifier: MPL-2.0

/// Fixed-capacity ring of per-frame timings (milliseconds).
///
/// Recording never allocates. Aggregates cover the most recent `capacity`
/// frames. `frame` is the full wall-clock frame time (including any present or
/// sleep); `sim` and `render` are the measured CPU time of those phases.
#[derive(Clone, Debug)]
pub struct FrameStats {
    frame: Vec<f32>,
    sim: Vec<f32>,
    render: Vec<f32>,
    scratch: Vec<f32>,
    next: usize,
    len: usize,
    total_frames: u64,
}

impl FrameStats {
    /// Minimum samples for a meaningful 1% low.
    pub const MIN_SAMPLES_FOR_LOW: usize = 100;

    /// Creates a ring holding the last `capacity` frames (at least 1).
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            frame: vec![0.0; capacity],
            sim: vec![0.0; capacity],
            render: vec![0.0; capacity],
            scratch: Vec::with_capacity(capacity),
            next: 0,
            len: 0,
            total_frames: 0,
        }
    }

    /// Records one frame.
    pub fn record(&mut self, frame_ms: f32, sim_ms: f32, render_ms: f32) {
        let cap = self.frame.len();
        self.frame[self.next] = frame_ms;
        self.sim[self.next] = sim_ms;
        self.render[self.next] = render_ms;
        self.next = (self.next + 1) % cap;
        self.len = (self.len + 1).min(cap);
        self.total_frames += 1;
    }

    /// Frames recorded since creation (not capped by the ring size).
    pub fn total_frames(&self) -> u64 {
        self.total_frames
    }

    /// Samples currently held.
    pub fn samples(&self) -> usize {
        self.len
    }

    fn mean(v: &[f32], len: usize) -> f32 {
        if len == 0 {
            return 0.0;
        }
        // Order is irrelevant for a mean, so slots beyond `len` (unused) are skipped.
        v.iter().take(len).map(|&x| f64::from(x)).sum::<f64>() as f32 / len as f32
    }

    /// Mean frame time in ms.
    pub fn avg_frame_ms(&self) -> f32 {
        Self::mean(&self.frame, self.len)
    }

    /// Mean simulation time per frame in ms.
    pub fn avg_sim_ms(&self) -> f32 {
        Self::mean(&self.sim, self.len)
    }

    /// Mean render time per frame in ms.
    pub fn avg_render_ms(&self) -> f32 {
        Self::mean(&self.render, self.len)
    }

    /// Frames per second from the mean frame time (0 when empty).
    pub fn avg_fps(&self) -> f32 {
        let m = self.avg_frame_ms();
        if m > 0.0 {
            1000.0 / m
        } else {
            0.0
        }
    }

    /// Worst frame time held, in ms.
    pub fn max_frame_ms(&self) -> f32 {
        self.frame
            .iter()
            .take(self.len)
            .copied()
            .fold(0.0, f32::max)
    }

    /// "1% low" FPS: the FPS corresponding to the mean of the slowest 1% of
    /// held frames. `None` until [`MIN_SAMPLES_FOR_LOW`](Self::MIN_SAMPLES_FOR_LOW)
    /// samples exist. Uses an internal scratch buffer (allocation-free after warm-up).
    pub fn one_percent_low_fps(&mut self) -> Option<f32> {
        if self.len < Self::MIN_SAMPLES_FOR_LOW {
            return None;
        }
        self.scratch.clear();
        self.scratch
            .extend(self.frame.iter().take(self.len).copied());
        self.scratch.sort_unstable_by(|a, b| b.total_cmp(a));
        let n = (self.len / 100).max(1);
        let worst = Self::mean(&self.scratch, n);
        (worst > 0.0).then(|| 1000.0 / worst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_and_fps() {
        let mut s = FrameStats::new(10);
        assert_eq!(s.avg_fps(), 0.0);
        for _ in 0..4 {
            s.record(10.0, 1.0, 4.0);
        }
        assert!((s.avg_frame_ms() - 10.0).abs() < 1e-5);
        assert!((s.avg_fps() - 100.0).abs() < 1e-3);
        assert!((s.avg_sim_ms() - 1.0).abs() < 1e-5);
        assert!((s.avg_render_ms() - 4.0).abs() < 1e-5);
    }

    #[test]
    fn ring_keeps_only_recent_samples() {
        let mut s = FrameStats::new(3);
        for v in [100.0, 1.0, 2.0, 3.0] {
            s.record(v, 0.0, 0.0);
        }
        assert_eq!(s.samples(), 3);
        assert_eq!(s.total_frames(), 4);
        assert!((s.avg_frame_ms() - 2.0).abs() < 1e-5);
        assert!((s.max_frame_ms() - 3.0).abs() < 1e-5);
    }

    #[test]
    fn one_percent_low_needs_enough_samples() {
        let mut s = FrameStats::new(1000);
        for _ in 0..99 {
            s.record(10.0, 0.0, 0.0);
        }
        assert_eq!(s.one_percent_low_fps(), None);
        s.record(10.0, 0.0, 0.0);
        assert!((s.one_percent_low_fps().unwrap_or(0.0) - 100.0).abs() < 1e-3);
    }

    #[test]
    fn one_percent_low_sees_the_spike() {
        let mut s = FrameStats::new(1000);
        for i in 0..1000 {
            s.record(if i < 10 { 50.0 } else { 10.0 }, 0.0, 0.0);
        }
        // Slowest 1% of 1000 frames = 10 frames, all 50 ms => 20 FPS.
        assert!((s.one_percent_low_fps().unwrap_or(0.0) - 20.0).abs() < 1e-3);
    }
}
