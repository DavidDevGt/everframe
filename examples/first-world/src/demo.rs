// SPDX-License-Identifier: MPL-2.0
//! The interactive windowed demo: input → fixed-step simulation → render → present.
use crate::bench::{self, PRESETS, SIM_HZ, STEP_NS};
use crate::cli::Args;
use crate::overlay::{Diag, Overlay};
use crate::playground::{self, Playground};
use crate::scene::{self, Assets, Controls, View, World};
use everframe_core::{
    resident_memory_bytes, FixedTimestep, FrameStats, Input, Key, Mouse, MouseButton, WindowEvents,
};
use everframe_platform::Window;
use everframe_render::SoftwareRenderer;
use std::error::Error;
use std::time::{Duration, Instant};

/// Frames discarded before counting allocations (`--features alloc-stats`).
const ALLOC_WARMUP_FRAMES: u64 = 60;

/// Metrics that are costly or noisy to recompute every frame; refreshed once a second.
struct SlowMetrics {
    rss: Option<u64>,
    one_percent_low: Option<f32>,
    refreshed: Instant,
}

impl SlowMetrics {
    fn new() -> Self {
        Self {
            rss: resident_memory_bytes(),
            one_percent_low: None,
            refreshed: Instant::now(),
        }
    }

    fn refresh_if_due(&mut self, stats: &mut FrameStats) {
        if self.refreshed.elapsed() >= Duration::from_secs(1) {
            self.rss = resident_memory_bytes();
            self.one_percent_low = stats.one_percent_low_fps();
            self.refreshed = Instant::now();
        }
    }
}

/// Everything the demo loop owns.
struct Demo {
    world: World,
    assets: Assets,
    view: View,
    renderer: SoftwareRenderer,
    window: Window,
    input: Input,
    mouse: Mouse,
    playground: Playground,
    win_size: (u32, u32),
    focused: bool,
    cursor_hidden: bool,
    log_events: bool,
    timestep: FixedTimestep,
    stats: FrameStats,
    overlay: Overlay,
    slow: SlowMetrics,
    preset: usize,
    show_overlay: bool,
    paused: bool,
    present_ms: f32,
}

impl Demo {
    fn new(args: &Args) -> Result<Self, Box<dyn Error>> {
        let preset = args.preset.unwrap_or(1);
        let (w, h, scale) = *PRESETS
            .get(preset)
            .ok_or("resolution preset out of range")?;
        let playground = Playground::load(&playground::assets_dir(args.assets.as_deref()))
            .map_err(|e| format!("{e}\n(use --assets <DIR> to point at the demo assets)"))?;
        let window = Window::new(
            "Everframe - The First World",
            args.window_size.0,
            args.window_size.1,
        )?;
        Ok(Self {
            win_size: window.size(),
            focused: window.focused(),
            window,
            playground,
            mouse: Mouse::new(),
            cursor_hidden: false,
            log_events: args.log_events,
            world: World::new(args.seed, bench::Scenario::Baseline.workload()),
            assets: Assets::generate()?,
            view: View::new(w, h, scale)?,
            renderer: SoftwareRenderer::new(w, h)?,
            input: Input::new(),
            timestep: FixedTimestep::new(SIM_HZ),
            stats: FrameStats::new(240),
            overlay: Overlay::default(),
            slow: SlowMetrics::new(),
            preset,
            show_overlay: args.overlay,
            paused: false,
            present_ms: 0.0,
        })
    }

    /// Applies the toggle keys. Returns `false` when the user asked to quit.
    fn handle_toggles(&mut self) -> Result<bool, Box<dyn Error>> {
        if self.input.take_pressed(Key::Escape) {
            return Ok(false);
        }
        if self.input.take_pressed(Key::F1) {
            self.show_overlay = !self.show_overlay;
        }
        if self.input.take_pressed(Key::P) {
            self.paused = !self.paused;
            self.timestep.reset(); // do not "catch up" after a pause
        }
        if self.mouse.take_pressed(MouseButton::Left) {
            if let Some((x, y)) = self.mouse.position() {
                self.playground.spawn(x, y);
                if self.log_events {
                    eprintln!("event: click {x},{y}");
                }
            }
        }
        if self.input.take_pressed(Key::F2) {
            self.preset = (self.preset + 1) % PRESETS.len();
            let (w, h, scale) = PRESETS[self.preset];
            self.renderer.resize(w, h)?;
            self.view = View::new(w, h, scale)?;
        }
        Ok(true)
    }

    /// Reacts to window changes. Resize needs nothing (the platform rescales the
    /// picture); a regained focus must not trigger catch-up simulation.
    fn handle_window_events(&mut self, ev: WindowEvents) {
        if let Some(size) = ev.resized {
            self.win_size = size;
            if self.log_events {
                eprintln!("event: resize {}x{}", size.0, size.1);
            }
        }
        if let Some(focused) = ev.focus_changed {
            self.focused = focused;
            self.timestep.reset();
            if self.log_events {
                let held = Key::ALL.iter().filter(|&&k| self.input.down(k)).count();
                let state = if focused { "gained" } else { "lost" };
                eprintln!("event: focus {state} (keys held as seen by the game: {held})");
            }
        }
        if ev.close_requested && self.log_events {
            eprintln!("event: close");
        }
        // Our reticle replaces the system cursor while the pointer is over the picture.
        let over_picture = self.mouse.position().is_some();
        if over_picture != self.cursor_hidden {
            self.window.set_cursor_visible(!over_picture);
            self.cursor_hidden = over_picture;
        }
    }

    /// Runs the fixed steps owed for `frame_dt` of real time; returns the CPU time spent.
    fn simulate(&mut self, frame_dt: Duration) -> f32 {
        let steps = if self.paused {
            0
        } else {
            self.timestep.advance(frame_dt)
        };
        let started = Instant::now();
        for n in 0..steps {
            // A jump press is consumed by the first step only, so catching up
            // several steps cannot jump twice.
            let controls = controls_from(&mut self.input, n == 0);
            self.world.step(controls, STEP_NS);
            self.playground.step(STEP_NS);
        }
        started.elapsed().as_secs_f32() * 1000.0
    }

    /// Draws the world (and overlay); returns the CPU time spent.
    fn render(&mut self) -> Result<f32, Box<dyn Error>> {
        let started = Instant::now();
        scene::render(&self.world, &self.assets, &self.view, &mut self.renderer)?;
        self.playground
            .draw(&mut self.renderer, self.view.scale(), self.mouse.position())?;
        if self.show_overlay {
            self.slow.refresh_if_due(&mut self.stats);
            let fb = self.renderer.framebuffer();
            let diag = Diag {
                scenario: "BASELINE",
                fps: self.stats.avg_fps(),
                one_percent_low: self.slow.one_percent_low,
                frame_ms: self.stats.avg_frame_ms(),
                sim_ms: self.stats.avg_sim_ms(),
                render_ms: self.stats.avg_render_ms(),
                present_ms: self.present_ms,
                width: fb.width(),
                height: fb.height(),
                scale: self.view.scale(),
                sprites: self.renderer.stats().sprites_drawn,
                fb_bytes: fb.byte_len(),
                rss_bytes: self.slow.rss,
                paused: self.paused,
                window: self.win_size,
                focused: self.focused,
                mouse: self.mouse.position(),
                png_images: self.playground.image_count(),
                png_bytes: self.playground.image_bytes(),
                bursts: self.playground.active_bursts(),
            };
            self.overlay
                .draw(&mut self.renderer, &diag, self.view.scale());
        }
        Ok(started.elapsed().as_secs_f32() * 1000.0)
    }

    fn present(&mut self) -> Result<(), Box<dyn Error>> {
        let started = Instant::now();
        self.window.present(self.renderer.framebuffer())?;
        self.present_ms = started.elapsed().as_secs_f32() * 1000.0;
        Ok(())
    }
}

/// Maps held keys to simulation controls. `allow_jump` lets only one step per frame consume the press.
fn controls_from(input: &mut Input, allow_jump: bool) -> Controls {
    Controls {
        left: input.down(Key::A) || input.down(Key::Left),
        right: input.down(Key::D) || input.down(Key::Right),
        jump: allow_jump
            && (input.take_pressed(Key::Space)
                | input.take_pressed(Key::Up)
                | input.take_pressed(Key::W)),
    }
}

/// Runs the demo until the window closes, Esc is pressed, or `--frames` is reached.
pub fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let mut demo = Demo::new(args)?;
    let budget = Duration::from_nanos(STEP_NS);
    let mut last = Instant::now();
    let mut frames_left = args.frames;
    let (mut frame_no, mut alloc_mark) = (0u64, None);

    while demo.window.is_open() {
        let loop_start = Instant::now();
        let frame_dt = loop_start.duration_since(last);
        last = loop_start;

        let events = demo.window.poll(
            &mut demo.input,
            &mut demo.mouse,
            demo.renderer.framebuffer(),
        );
        demo.handle_window_events(events);
        if !demo.handle_toggles()? {
            break;
        }
        let sim_ms = demo.simulate(frame_dt);
        let render_ms = demo.render()?;
        demo.present()?;

        if !args.uncapped {
            if let Some(rest) = budget.checked_sub(loop_start.elapsed()) {
                std::thread::sleep(rest);
            }
        }
        demo.stats.record(
            loop_start.elapsed().as_secs_f32() * 1000.0,
            sim_ms,
            render_ms,
        );

        frame_no += 1;
        if frame_no == ALLOC_WARMUP_FRAMES {
            alloc_mark = bench::heap_blocks();
        }
        if let Some(n) = frames_left.as_mut() {
            *n = n.saturating_sub(1);
            if *n == 0 {
                break;
            }
        }
    }
    if let (Some(mark), Some(now)) = (alloc_mark, bench::heap_blocks()) {
        eprintln!(
            "allocs/frame (demo loop incl. window{}): {:.2}",
            if demo.show_overlay {
                " and overlay"
            } else {
                ""
            },
            (now - mark) as f64 / frame_no.saturating_sub(ALLOC_WARMUP_FRAMES).max(1) as f64
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_press_is_consumed_by_one_step_only() {
        let mut input = Input::new();
        input.set(Key::Space, true);
        input.set(Key::D, true);
        // First step of the frame may jump; the press is then used up.
        assert!(controls_from(&mut input, true).jump);
        assert!(!controls_from(&mut input, true).jump);
        // Held movement keeps applying on every step.
        assert!(controls_from(&mut input, false).right);
    }

    #[test]
    fn later_steps_do_not_steal_the_press() {
        let mut input = Input::new();
        input.set(Key::W, true);
        assert!(!controls_from(&mut input, false).jump); // step 2+ of a catch-up frame
        assert!(controls_from(&mut input, true).jump); // press still latched for the next first step
    }
}
