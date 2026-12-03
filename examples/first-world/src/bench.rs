// SPDX-License-Identifier: MPL-2.0
//! Scenario definitions, the deterministic autopilot and the benchmark runner.
use crate::report::BenchResult;
use crate::scene::{self, Assets, Controls, View, Workload, World};
use everframe_core::{
    peak_resident_memory_bytes, resident_memory_bytes, step_nanos_for, FrameStats, SystemInfo,
    VERSION,
};
use everframe_platform::Window;
use everframe_render::SoftwareRenderer;
use std::error::Error;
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
    pub window_size: (usize, usize),
    pub screenshot: Option<String>,
}

/// Runs the benchmark `args.runs` times and prints text or JSON to stdout.
pub fn run_many(args: &crate::cli::Args) -> Result<(), Box<dyn Error>> {
    let cfg = args.bench_config();
    let mut results = Vec::with_capacity(args.runs);
    for _ in 0..args.runs {
        results.push(run(&cfg)?);
    }
    if args.json {
        print!("{}", crate::report::runs_to_json(&results));
        return Ok(());
    }
    for (i, r) in results.iter().enumerate() {
        println!(
            "Everframe {VERSION} benchmark report (run {}/{})",
            i + 1,
            results.len()
        );
        print!("{}", r.to_text());
    }
    if results.len() > 1 {
        let fps: Vec<f32> = results.iter().map(|r| r.avg_fps).collect();
        println!(
            "summary           : {} runs, median avg fps {:.1}",
            results.len(),
            crate::report::median(&fps).unwrap_or(f32::NAN)
        );
    }
    Ok(())
}

/// Runs one benchmark and returns the measurements.
///
/// Each iteration is one fixed simulation step plus one render (plus present
/// when `windowed`), run back-to-back without a frame cap.
pub fn run(cfg: &BenchConfig) -> Result<BenchResult, Box<dyn Error>> {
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
            cfg.window_size.0,
            cfg.window_size.1,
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
    let allocs_before = heap_counters();
    let started = Instant::now();
    for _ in 0..cfg.frames {
        let (frame, sim, render, present) = one_iteration(&mut world, &mut renderer, &mut window)?;
        stats.record(frame, sim, render);
        present_total += f64::from(present);
    }
    let wall = started.elapsed();
    let allocs_after = heap_counters();
    let rss = resident_memory_bytes();

    if let Some(path) = &cfg.screenshot {
        write_ppm(path, &renderer)?;
    }

    let sys = SystemInfo::collect();
    Ok(BenchResult {
        engine_version: VERSION,
        git_commit: env!("EVERFRAME_GIT_COMMIT"),
        git_dirty: env!("EVERFRAME_GIT_DIRTY"),
        release_build: !cfg!(debug_assertions),
        cpu_model: sys.cpu_model,
        arch: sys.arch,
        os: sys.os_detail,
        logical_cpus: sys.logical_cpus,
        total_memory_mib: sys.total_memory_mib,
        backend: "software",
        windowed: cfg.windowed,
        scenario: cfg.scenario.name(),
        width: w,
        height: h,
        scale,
        sprites: cfg.workload.critters,
        orbs: cfg.workload.orbs,
        seed: cfg.seed,
        frames: cfg.frames,
        warmup: cfg.warmup,
        wall_s: wall.as_secs_f64(),
        avg_fps: stats.avg_fps(),
        one_percent_low_fps: stats.one_percent_low_fps(),
        frame_ms_avg: stats.avg_frame_ms(),
        frame_ms_max: stats.max_frame_ms(),
        sim_ms_avg: stats.avg_sim_ms(),
        render_ms_avg: stats.avg_render_ms(),
        present_ms_avg: cfg
            .windowed
            .then(|| present_total / cfg.frames.max(1) as f64),
        sprites_drawn_last_frame: renderer.stats().sprites_drawn,
        framebuffer_bytes: renderer.framebuffer().byte_len(),
        allocs_per_frame: per_frame(
            cfg.frames,
            allocs_before.map(|b| b.blocks),
            allocs_after.map(|a| a.blocks),
        ),
        alloc_bytes_per_frame: per_frame(
            cfg.frames,
            allocs_before.map(|b| b.bytes),
            allocs_after.map(|a| a.bytes),
        ),
        rss_end_bytes: rss,
        peak_rss_bytes: peak_resident_memory_bytes(),
        timer_overhead_ns: timer_overhead_ns(),
    })
}

/// `(after - before) / frames`, when both counters exist.
fn per_frame(frames: usize, before: Option<u64>, after: Option<u64>) -> Option<f64> {
    let (b, a) = (before?, after?);
    Some(a.saturating_sub(b) as f64 / frames.max(1) as f64)
}

/// Cost of one `Instant::now()`, measured over many calls. The frame timing
/// takes about four per frame, so this bounds the measurement overhead.
fn timer_overhead_ns() -> f64 {
    const N: u32 = 200_000;
    let start = Instant::now();
    let mut sink = start;
    for _ in 0..N {
        sink = Instant::now();
    }
    std::hint::black_box(sink);
    start.elapsed().as_nanos() as f64 / f64::from(N)
}

/// Cumulative heap counters (blocks and bytes allocated so far).
#[derive(Clone, Copy)]
pub struct HeapCounters {
    pub blocks: u64,
    pub bytes: u64,
}

/// Heap counters, when built with `--features alloc-stats`.
#[cfg(feature = "alloc-stats")]
pub fn heap_counters() -> Option<HeapCounters> {
    let s = dhat::HeapStats::get();
    Some(HeapCounters {
        blocks: s.total_blocks,
        bytes: s.total_bytes,
    })
}

/// Without the feature there is no allocation counter.
#[cfg(not(feature = "alloc-stats"))]
pub fn heap_counters() -> Option<HeapCounters> {
    None
}

/// Total heap blocks allocated so far (for the demo's allocation line).
pub fn heap_blocks() -> Option<u64> {
    heap_counters().map(|c| c.blocks)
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
            window_size: WINDOW_SIZE,
            screenshot: None,
        };
        let r = run(&cfg)?;
        assert_eq!((r.width, r.height, r.frames), (320, 180, 120));
        assert!(r.avg_fps > 0.0 && r.render_ms_avg > 0.0);
        assert!(r.one_percent_low_fps.is_some());
        assert_eq!(r.backend, "software");
        assert!(r.timer_overhead_ns > 0.0);
        let json = crate::report::runs_to_json(&[r]);
        assert!(json.contains("\"scenario\":\"workload\""));
        Ok(())
    }
}
