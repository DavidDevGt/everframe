// SPDX-License-Identifier: MPL-2.0
//! Scenario definitions, the deterministic autopilot and the benchmark runner.
use crate::scene::{self, Assets, Controls, View, Workload, World};
use everframe_core::{resident_memory_bytes, step_nanos_for, FrameStats, SystemInfo, VERSION};
use everframe_platform::Window;
use everframe_render::SoftwareRenderer;
use std::error::Error;
use std::fmt::Write as _;
use std::time::Instant;

/// Fixed simulation rate used by the demo and every benchmark.
pub const SIM_HZ: u32 = 60;
/// Fixed step in nanoseconds, from the same definition `FixedTimestep` uses.
pub const STEP_NS: u64 = step_nanos_for(SIM_HZ);

/// Internal resolution presets: (width, height, integer scale).
pub const PRESETS: [(i32, i32, i32); 3] = [(320, 180, 1), (640, 360, 2), (960, 540, 3)];

/// Window size (physical pixels) used by the demo and the windowed benchmark.
pub const WINDOW_SIZE: (usize, usize) = (960, 540);

/// Maximum values accepted by `--sprites` / `--particles`.
pub const MAX_SPRITES: u32 = 10_000;
/// See [`MAX_SPRITES`].
pub const MAX_PARTICLES: u32 = 500;

/// Named benchmark scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    /// Backdrop, ground, hero and ambient fireflies only.
    Baseline,
    /// Hundreds of animated/rotated sprites and 200 translucent orbs.
    Workload,
    /// Up to 10,000 sprites and 500 orbs (configurable).
    Stress,
}

impl Scenario {
    /// Parses a scenario name.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "baseline" => Some(Self::Baseline),
            "workload" => Some(Self::Workload),
            "stress" => Some(Self::Stress),
            _ => None,
        }
    }

    /// Lower-case name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Workload => "workload",
            Self::Stress => "stress",
        }
    }

    /// Default workload for the scenario.
    pub fn workload(self) -> Workload {
        match self {
            Self::Baseline => Workload {
                critters: 0,
                orbs: 0,
            },
            Self::Workload => Workload {
                critters: 400,
                orbs: 200,
            },
            Self::Stress => Workload {
                critters: MAX_SPRITES,
                orbs: MAX_PARTICLES,
            },
        }
    }
}

/// Deterministic scripted input: walk right, then left, jumping periodically.
pub fn autopilot(tick: u64) -> Controls {
    let right = (tick / 240).is_multiple_of(2);
    Controls {
        right,
        left: !right,
        jump: tick.is_multiple_of(45),
    }
}

/// Benchmark settings.
pub struct BenchConfig {
    pub scenario: Scenario,
    pub workload: Workload,
    pub preset: usize,
    pub frames: usize,
    pub warmup: usize,
    pub seed: u32,
    pub windowed: bool,
    pub screenshot: Option<String>,
}

/// Runs a benchmark and returns the text report.
///
/// Each iteration is one fixed simulation step plus one render (plus present
/// when `windowed`), run back-to-back without a frame cap.
pub fn run(cfg: &BenchConfig) -> Result<String, Box<dyn Error>> {
    let (w, h, scale) = *PRESETS
        .get(cfg.preset)
        .ok_or("resolution preset out of range")?;
    let assets = Assets::generate()?;
    let mut world = World::new(cfg.seed, cfg.workload);
    let mut renderer = SoftwareRenderer::new(w, h)?;
    let view = View::new(w, h, scale)?;
    let mut window = if cfg.windowed {
        Some(Window::new(
            "Everframe benchmark",
            WINDOW_SIZE.0,
            WINDOW_SIZE.1,
        )?)
    } else {
        None
    };

    let mut tick = 0u64;
    let mut one_iteration = |world: &mut World,
                             renderer: &mut SoftwareRenderer,
                             window: &mut Option<Window>|
     -> Result<(f32, f32, f32, f32), Box<dyn Error>> {
        let t0 = Instant::now();
        world.step(autopilot(tick), STEP_NS);
        tick += 1;
        let t1 = Instant::now();
        scene::render(world, &assets, &view, renderer)?;
        let t2 = Instant::now();
        if let Some(win) = window.as_mut() {
            win.present(renderer.framebuffer())?;
        }
        let t3 = Instant::now();
        let ms = |a: Instant, b: Instant| b.duration_since(a).as_secs_f32() * 1000.0;
        Ok((ms(t0, t3), ms(t0, t1), ms(t1, t2), ms(t2, t3)))
    };

    for _ in 0..cfg.warmup {
        one_iteration(&mut world, &mut renderer, &mut window)?;
    }
    let mut stats = FrameStats::new(cfg.frames.max(1));
    let mut present_total = 0.0f64;
    let allocs_before = heap_blocks();
    let started = Instant::now();
    for _ in 0..cfg.frames {
        let (frame, sim, render, present) = one_iteration(&mut world, &mut renderer, &mut window)?;
        stats.record(frame, sim, render);
        present_total += f64::from(present);
    }
    let wall = started.elapsed();
    let allocs_after = heap_blocks();
    let rss = resident_memory_bytes();

    if let Some(path) = &cfg.screenshot {
        write_ppm(path, &renderer)?;
    }

    let sys = SystemInfo::collect();
    let mut out = String::new();
    let low = stats.one_percent_low_fps();
    let line = |out: &mut String, k: &str, v: String| {
        let _ = writeln!(out, "{k:<18}: {v}");
    };
    let _ = writeln!(out, "Everframe {VERSION} benchmark report");
    line(&mut out, "scenario", cfg.scenario.name().to_string());
    line(
        &mut out,
        "mode",
        if cfg.windowed {
            "windowed (present included, uncapped)"
        } else {
            "headless (no present)"
        }
        .to_string(),
    );
    line(
        &mut out,
        "build",
        if cfg!(debug_assertions) {
            "DEBUG (numbers not representative)"
        } else {
            "release"
        }
        .to_string(),
    );
    line(&mut out, "cpu", sys.cpu_model.clone());
    line(
        &mut out,
        "arch / os",
        format!("{} / {}", sys.arch, sys.os_detail),
    );
    line(
        &mut out,
        "logical cpus",
        format!("{} (benchmark is single-threaded)", sys.logical_cpus),
    );
    line(
        &mut out,
        "total memory",
        sys.total_memory_mib
            .map_or("unknown".into(), |m| format!("{m} MiB")),
    );
    line(&mut out, "resolution", format!("{w}x{h} (x{scale})"));
    line(
        &mut out,
        "workload",
        format!(
            "{} sprites, {} orbs (+ ambient fireflies), seed {}",
            cfg.workload.critters, cfg.workload.orbs, cfg.seed
        ),
    );
    line(
        &mut out,
        "frames",
        format!(
            "{} measured, {} warm-up, wall {:.2} s",
            cfg.frames,
            cfg.warmup,
            wall.as_secs_f64()
        ),
    );
    line(&mut out, "avg fps", format!("{:.1}", stats.avg_fps()));
    line(
        &mut out,
        "1% low fps",
        low.map_or("n/a (<100 frames)".into(), |v| format!("{v:.1}")),
    );
    line(
        &mut out,
        "frame ms avg/max",
        format!("{:.3} / {:.3}", stats.avg_frame_ms(), stats.max_frame_ms()),
    );
    line(&mut out, "sim ms avg", format!("{:.4}", stats.avg_sim_ms()));
    line(
        &mut out,
        "render ms avg",
        format!("{:.3}", stats.avg_render_ms()),
    );
    line(
        &mut out,
        "present ms avg",
        if cfg.windowed {
            format!("{:.3}", present_total / cfg.frames.max(1) as f64)
        } else {
            "n/a".into()
        },
    );
    line(
        &mut out,
        "sprites/frame",
        format!(
            "{} (last frame, visible draw calls)",
            renderer.stats().sprites_drawn
        ),
    );
    line(
        &mut out,
        "framebuffer",
        format!("{} KiB", renderer.framebuffer().byte_len() / 1024),
    );
    line(
        &mut out,
        "allocs/frame",
        match (allocs_before, allocs_after) {
            (Some(b), Some(a)) => format!(
                "{:.3} (heap blocks allocated during measured frames)",
                (a - b) as f64 / cfg.frames.max(1) as f64
            ),
            _ => "not measured (build with --features alloc-stats)".into(),
        },
    );
    line(
        &mut out,
        "rss at end",
        rss.map_or("unavailable".into(), |b| {
            format!("{:.1} MiB", b as f64 / 1_048_576.0)
        }),
    );
    Ok(out)
}

/// Total heap blocks allocated so far, when built with `--features alloc-stats`.
#[cfg(feature = "alloc-stats")]
pub fn heap_blocks() -> Option<u64> {
    Some(dhat::HeapStats::get().total_blocks)
}

/// Without the feature there is no allocation counter.
#[cfg(not(feature = "alloc-stats"))]
pub fn heap_blocks() -> Option<u64> {
    None
}

/// Writes the framebuffer as a binary PPM (P6) file.
pub fn write_ppm(path: &str, r: &SoftwareRenderer) -> Result<(), Box<dyn Error>> {
    let fb = r.framebuffer();
    let mut data = format!("P6\n{} {}\n255\n", fb.width(), fb.height()).into_bytes();
    data.reserve(fb.pixels().len() * 3);
    for &p in fb.pixels() {
        data.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    std::fs::write(path, data)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenarios_parse_and_scale_up() {
        assert_eq!(Scenario::parse("stress"), Some(Scenario::Stress));
        assert_eq!(Scenario::parse("nope"), None);
        assert!(Scenario::Baseline.workload().critters < Scenario::Workload.workload().critters);
        assert_eq!(Scenario::Stress.workload().critters, 10_000);
        assert_eq!(Scenario::Stress.workload().orbs, 500);
    }

    #[test]
    fn headless_run_produces_report() -> Result<(), Box<dyn Error>> {
        let cfg = BenchConfig {
            scenario: Scenario::Workload,
            workload: Workload {
                critters: 30,
                orbs: 10,
            },
            preset: 0,
            frames: 120,
            warmup: 5,
            seed: 1,
            windowed: false,
            screenshot: None,
        };
        let report = run(&cfg)?;
        assert!(report.contains("avg fps"));
        assert!(report.contains("320x180"));
        assert!(!report.contains("n/a (<100 frames)"));
        Ok(())
    }
}
