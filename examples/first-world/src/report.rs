// SPDX-License-Identifier: MPL-2.0
//! Benchmark result record plus its two renderings: human text and JSON.
//!
//! The JSON is the machine-readable contract (`schema` = 1). Hand-written on
//! purpose: the shape is flat, so a serialization crate would be a dependency
//! without a payoff (see `docs/architecture/dependencies.md`).
use std::fmt::Write as _;

/// Version of the JSON layout; bump when a field is renamed or removed.
pub const SCHEMA: u32 = 1;

/// Everything measured and configured for one benchmark run.
#[derive(Clone, Debug)]
pub struct BenchResult {
    pub engine_version: &'static str,
    pub git_commit: &'static str,
    pub git_dirty: &'static str,
    pub release_build: bool,
    pub cpu_model: String,
    pub arch: &'static str,
    pub os: String,
    pub logical_cpus: usize,
    pub total_memory_mib: Option<u64>,
    pub backend: &'static str,
    pub windowed: bool,
    pub scenario: &'static str,
    pub width: i32,
    pub height: i32,
    pub scale: i32,
    pub sprites: u32,
    pub orbs: u32,
    pub seed: u32,
    pub frames: usize,
    pub warmup: usize,
    pub wall_s: f64,
    pub avg_fps: f32,
    pub one_percent_low_fps: Option<f32>,
    pub frame_ms_avg: f32,
    pub frame_ms_max: f32,
    pub sim_ms_avg: f32,
    pub render_ms_avg: f32,
    pub present_ms_avg: Option<f64>,
    pub sprites_drawn_last_frame: u32,
    pub framebuffer_bytes: usize,
    pub allocs_per_frame: Option<f64>,
    pub alloc_bytes_per_frame: Option<f64>,
    pub rss_end_bytes: Option<u64>,
    pub peak_rss_bytes: Option<u64>,
    pub timer_overhead_ns: f64,
}

impl BenchResult {
    /// Human-readable report.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        let mut line = |k: &str, v: String| {
            let _ = writeln!(out, "{k:<18}: {v}");
        };
        let mib = |b: u64| format!("{:.1} MiB", b as f64 / 1_048_576.0);
        let optional = |v: Option<String>| v.unwrap_or_else(|| "unavailable".into());
        line("scenario", self.scenario.to_string());
        line(
            "mode",
            if self.windowed {
                "windowed (present included, uncapped)"
            } else {
                "headless (no present)"
            }
            .into(),
        );
        line("backend", self.backend.into());
        line(
            "build",
            if self.release_build {
                "release".into()
            } else {
                "DEBUG (numbers not representative)".into()
            },
        );
        line(
            "commit",
            format!("{} (dirty: {})", self.git_commit, self.git_dirty),
        );
        line("cpu", self.cpu_model.clone());
        line("arch / os", format!("{} / {}", self.arch, self.os));
        line(
            "logical cpus",
            format!("{} (benchmark is single-threaded)", self.logical_cpus),
        );
        line(
            "total memory",
            optional(self.total_memory_mib.map(|m| format!("{m} MiB"))),
        );
        line(
            "resolution",
            format!("{}x{} (x{})", self.width, self.height, self.scale),
        );
        line(
            "workload",
            format!(
                "{} sprites, {} orbs (+ ambient fireflies), seed {}",
                self.sprites, self.orbs, self.seed
            ),
        );
        line(
            "frames",
            format!(
                "{} measured, {} warm-up, wall {:.2} s",
                self.frames, self.warmup, self.wall_s
            ),
        );
        line("avg fps", format!("{:.1}", self.avg_fps));
        line(
            "1% low fps",
            self.one_percent_low_fps
                .map_or("n/a (<100 frames)".into(), |v| format!("{v:.1}")),
        );
        line(
            "frame ms avg/max",
            format!("{:.3} / {:.3}", self.frame_ms_avg, self.frame_ms_max),
        );
        line("sim ms avg", format!("{:.4}", self.sim_ms_avg));
        line("render ms avg", format!("{:.3}", self.render_ms_avg));
        line(
            "present ms avg",
            self.present_ms_avg
                .map_or("n/a".into(), |v| format!("{v:.3}")),
        );
        line(
            "sprites/frame",
            format!(
                "{} (last frame, visible draw calls)",
                self.sprites_drawn_last_frame
            ),
        );
        line(
            "framebuffer",
            format!("{} KiB", self.framebuffer_bytes / 1024),
        );
        line(
            "allocs/frame",
            self.allocs_per_frame.map_or(
                "not measured (build with --features alloc-stats)".into(),
                |v| format!("{v:.3} (heap blocks allocated during measured frames)"),
            ),
        );
        line(
            "alloc bytes/frame",
            self.alloc_bytes_per_frame.map_or(
                "not measured (build with --features alloc-stats)".into(),
                |v| format!("{v:.1}"),
            ),
        );
        line("rss at end", optional(self.rss_end_bytes.map(mib)));
        line(
            "peak rss (VmHWM)",
            optional(self.peak_rss_bytes.map(mib))
                + " (whole process, since start; not runtime-allocated memory)",
        );
        line(
            "timer overhead",
            format!(
                "{:.0} ns per Instant::now(); ~4 calls per frame are inside the measured frame time",
                self.timer_overhead_ns
            ),
        );
        out
    }

    /// One JSON object (no trailing newline).
    pub fn to_json(&self) -> String {
        let mut j = Obj::default();
        j.str("engine_version", self.engine_version);
        j.str("git_commit", self.git_commit);
        j.raw(
            "git_dirty",
            match self.git_dirty {
                "true" | "false" => self.git_dirty.to_string(),
                _ => "null".into(),
            },
        );
        j.raw("release_build", self.release_build.to_string());
        j.str("cpu_model", &self.cpu_model);
        j.str("arch", self.arch);
        j.str("os", &self.os);
        j.raw("logical_cpus", self.logical_cpus.to_string());
        j.raw("total_memory_mib", opt(self.total_memory_mib));
        j.str("backend", self.backend);
        j.str(
            "mode",
            if self.windowed {
                "windowed"
            } else {
                "headless"
            },
        );
        j.str("scenario", self.scenario);
        j.raw("width", self.width.to_string());
        j.raw("height", self.height.to_string());
        j.raw("scale", self.scale.to_string());
        j.raw("sprites", self.sprites.to_string());
        j.raw("orbs", self.orbs.to_string());
        j.raw("seed", self.seed.to_string());
        j.raw("frames", self.frames.to_string());
        j.raw("warmup_frames", self.warmup.to_string());
        j.raw("wall_s", num(self.wall_s));
        j.raw("avg_fps", num(f64::from(self.avg_fps)));
        j.raw(
            "one_percent_low_fps",
            opt_f(self.one_percent_low_fps.map(f64::from)),
        );
        j.raw("frame_ms_avg", num(f64::from(self.frame_ms_avg)));
        j.raw("frame_ms_max", num(f64::from(self.frame_ms_max)));
        j.raw("sim_ms_avg", num(f64::from(self.sim_ms_avg)));
        j.raw("render_ms_avg", num(f64::from(self.render_ms_avg)));
        j.raw("present_ms_avg", opt_f(self.present_ms_avg));
        j.raw(
            "sprites_drawn_last_frame",
            self.sprites_drawn_last_frame.to_string(),
        );
        j.raw("framebuffer_bytes", self.framebuffer_bytes.to_string());
        j.raw("allocs_per_frame", opt_f(self.allocs_per_frame));
        j.raw("alloc_bytes_per_frame", opt_f(self.alloc_bytes_per_frame));
        j.raw("rss_end_bytes", opt(self.rss_end_bytes));
        j.raw("peak_rss_bytes", opt(self.peak_rss_bytes));
        j.raw("timer_overhead_ns", num(self.timer_overhead_ns));
        j.finish()
    }
}

/// Median of `values` (lower middle for even counts); `None` when empty.
pub fn median(values: &[f32]) -> Option<f32> {
    let mut v: Vec<f32> = values.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(f32::total_cmp);
    v.get(v.len().checked_sub(1)? / 2).copied()
}

/// JSON document for one or more runs, with a summary of average FPS.
pub fn runs_to_json(runs: &[BenchResult]) -> String {
    let fps: Vec<f32> = runs.iter().map(|r| r.avg_fps).collect();
    let min = fps.iter().copied().fold(f32::INFINITY, f32::min);
    let max = fps.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut out = format!("{{\"schema\":{SCHEMA},\"runs\":[");
    for (i, r) in runs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&r.to_json());
    }
    let _ = write!(
        out,
        "],\"summary\":{{\"runs\":{},\"avg_fps_median\":{},\"avg_fps_min\":{},\"avg_fps_max\":{}}}}}",
        runs.len(),
        opt_f(median(&fps).map(f64::from)),
        num(f64::from(min)),
        num(f64::from(max)),
    );
    out.push('\n');
    out
}

fn num(v: f64) -> String {
    if v.is_finite() {
        // Four decimals is far below measurement noise; trim zeros for readability.
        let s = format!("{v:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        "null".into()
    }
}
fn opt<T: ToString>(v: Option<T>) -> String {
    v.map_or("null".into(), |x| x.to_string())
}
fn opt_f(v: Option<f64>) -> String {
    v.map_or("null".into(), num)
}

/// Quotes and escapes a JSON string.
fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Default)]
struct Obj {
    body: String,
}

impl Obj {
    fn raw(&mut self, key: &str, value: String) {
        if !self.body.is_empty() {
            self.body.push(',');
        }
        let _ = write!(self.body, "{}:{value}", quote(key));
    }
    fn str(&mut self, key: &str, value: &str) {
        self.raw(key, quote(value));
    }
    fn finish(self) -> String {
        format!("{{{}}}", self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn sample() -> BenchResult {
        BenchResult {
            engine_version: "0.2.0",
            git_commit: "abc123",
            git_dirty: "false",
            release_build: true,
            cpu_model: "Test \"CPU\"\n@ 1GHz".into(),
            arch: "aarch64",
            os: "Linux 6.1".into(),
            logical_cpus: 4,
            total_memory_mib: Some(416),
            backend: "software",
            windowed: false,
            scenario: "workload",
            width: 320,
            height: 180,
            scale: 1,
            sprites: 400,
            orbs: 200,
            seed: 1,
            frames: 600,
            warmup: 60,
            wall_s: 1.5,
            avg_fps: 400.0,
            one_percent_low_fps: None,
            frame_ms_avg: 2.5,
            frame_ms_max: 4.0,
            sim_ms_avg: 0.01,
            render_ms_avg: 2.4,
            present_ms_avg: None,
            sprites_drawn_last_frame: 721,
            framebuffer_bytes: 230_400,
            allocs_per_frame: Some(0.0),
            alloc_bytes_per_frame: None,
            rss_end_bytes: Some(4_000_000),
            peak_rss_bytes: None,
            timer_overhead_ns: 25.0,
        }
    }

    #[test]
    fn json_escapes_and_uses_null_for_missing() {
        let j = sample().to_json();
        assert!(j.contains(r#""cpu_model":"Test \"CPU\"\n@ 1GHz""#));
        assert!(j.contains(r#""one_percent_low_fps":null"#));
        assert!(j.contains(r#""peak_rss_bytes":null"#));
        assert!(j.contains(r#""allocs_per_frame":0"#));
        assert!(j.contains(r#""git_dirty":false"#));
        assert!(j.starts_with('{') && j.ends_with('}'));
    }

    #[test]
    fn json_is_balanced_and_has_no_raw_control_characters() {
        let doc = runs_to_json(&[sample(), sample()]);
        let (mut depth, mut in_str, mut esc) = (0i32, false, false);
        for c in doc.trim_end().chars() {
            assert!(c as u32 >= 0x20, "raw control char in JSON");
            match (in_str, esc, c) {
                (true, true, _) => esc = false,
                (true, false, '\\') => esc = true,
                (true, false, '"') => in_str = false,
                (false, _, '"') => in_str = true,
                (false, _, '{' | '[') => depth += 1,
                (false, _, '}' | ']') => depth -= 1,
                _ => {}
            }
            assert!(depth >= 0);
        }
        assert_eq!((depth, in_str), (0, false));
        assert!(doc.contains("\"schema\":1"));
        assert!(doc.contains("\"avg_fps_median\":400"));
    }

    #[test]
    fn median_handles_odd_even_and_empty() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.0));
        assert_eq!(median(&[f32::NAN, 5.0]), Some(5.0));
    }

    #[test]
    fn text_report_mentions_key_fields() {
        let t = sample().to_text();
        for needle in [
            "commit",
            "abc123",
            "avg fps",
            "peak rss",
            "timer overhead",
            "320x180",
        ] {
            assert!(t.contains(needle), "missing {needle}");
        }
    }
}
