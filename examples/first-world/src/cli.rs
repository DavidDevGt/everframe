// SPDX-License-Identifier: MPL-2.0
//! Command-line parsing for the demo and benchmark modes.
use crate::bench::{BenchConfig, Scenario, MAX_PARTICLES, MAX_SPRITES, PRESETS};

pub const USAGE: &str = "\
Everframe - The First World (0.2-dev)

USAGE:
  first-world [OPTIONS]

MODES:
  (default)               interactive demo in a window
  --bench <SCENARIO>      run a benchmark: baseline | workload | stress
  --screenshot <FILE.ppm> render --frames frames headless, write the last one

OPTIONS:
  --res <1|2|3|WxH>       internal resolution: 1=320x180 2=640x360 3=960x540 (default 2 demo, 1 bench)
  --frames <N>            measured frames (bench default 600, screenshot 240)
  --warmup <N>            warm-up frames excluded from stats (default 60)
  --sprites <N>           override sprite count (max 10000)
  --particles <N>         override orb-particle count (max 500)
  --seed <N>              RNG seed (default 1)
  --runs <N>              bench: repeat the measurement N times in this process (default 1)
  --json                  bench: print machine-readable JSON instead of text
  --window-size <WxH>     window size in pixels (default 960x540); 320x180 = 1:1, no scaling
  --window                bench: also present each frame in a window (includes present cost)
  --uncapped              demo: do not cap at 60 FPS (uses a full core)
  --overlay               demo: start with the diagnostics overlay visible
  --log-events            demo: print window/mouse events to stderr (for platform testing)
  --assets <DIR>          demo: directory with cursor.png and burst.png
                          (default: ./assets next to the binary, else the source tree)
  -h, --help              this text

DEMO CONTROLS:
  A/D or arrows move, Space jump, mouse click = burst, F1 diagnostics,
  F2 cycle resolution, P pause, Esc quit
";

pub struct Args {
    pub bench: Option<Scenario>,
    pub screenshot: Option<String>,
    pub preset: Option<usize>,
    pub frames: Option<usize>,
    pub warmup: usize,
    pub sprites: Option<u32>,
    pub particles: Option<u32>,
    pub seed: u32,
    pub window: bool,
    pub uncapped: bool,
    pub overlay: bool,
    pub assets: Option<String>,
    pub log_events: bool,
    pub runs: usize,
    pub json: bool,
    pub window_size: (usize, usize),
}

pub fn parse_args() -> Result<Option<Args>, String> {
    let mut a = Args {
        bench: None,
        screenshot: None,
        preset: None,
        frames: None,
        warmup: 60,
        sprites: None,
        particles: None,
        seed: 1,
        window: false,
        uncapped: false,
        overlay: false,
        assets: None,
        log_events: false,
        runs: 1,
        json: false,
        window_size: crate::bench::WINDOW_SIZE,
    };
    let mut it = std::env::args().skip(1);
    let num = |name: &str, v: Option<String>| -> Result<u64, String> {
        v.ok_or_else(|| format!("{name} needs a value"))?
            .parse::<u64>()
            .map_err(|_| format!("{name} needs a non-negative integer"))
    };
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--bench" => {
                let v = it.next().ok_or("--bench needs a scenario")?;
                a.bench = Some(
                    Scenario::parse(&v)
                        .ok_or(format!("unknown scenario '{v}' (baseline|workload|stress)"))?,
                );
            }
            "--screenshot" => {
                a.screenshot = Some(it.next().ok_or("--screenshot needs a file name")?)
            }
            "--res" => {
                let v = it.next().ok_or("--res needs a value")?;
                a.preset = Some(
                    PRESETS
                        .iter()
                        .position(|&(w, h, s)| v == format!("{w}x{h}") || v == s.to_string())
                        .ok_or(format!(
                            "unknown resolution '{v}'; use 1, 2, 3, 320x180, 640x360 or 960x540"
                        ))?,
                );
            }
            "--frames" => {
                a.frames = Some(num("--frames", it.next())?.clamp(1, 10_000_000) as usize)
            }
            "--warmup" => a.warmup = num("--warmup", it.next())?.min(1_000_000) as usize,
            "--sprites" => {
                a.sprites = Some(num("--sprites", it.next())?.min(u64::from(MAX_SPRITES)) as u32)
            }
            "--particles" => {
                a.particles =
                    Some(num("--particles", it.next())?.min(u64::from(MAX_PARTICLES)) as u32)
            }
            "--seed" => a.seed = num("--seed", it.next())? as u32,
            "--window" => a.window = true,
            "--uncapped" => a.uncapped = true,
            "--overlay" => a.overlay = true,
            "--runs" => a.runs = num("--runs", it.next())?.clamp(1, 100) as usize,
            "--json" => a.json = true,
            "--window-size" => {
                a.window_size = parse_size(&it.next().ok_or("--window-size needs WxH")?)?
            }
            "--log-events" => a.log_events = true,
            "--assets" => a.assets = Some(it.next().ok_or("--assets needs a directory")?),
            other => return Err(format!("unknown argument '{other}' (try --help)")),
        }
    }
    Ok(Some(a))
}

/// Parses `WxH` (each 64..=4096).
fn parse_size(v: &str) -> Result<(usize, usize), String> {
    let bad = || format!("bad window size '{v}'; use WxH with 64..=4096, e.g. 960x540");
    let (w, h) = v.split_once('x').ok_or_else(bad)?;
    let (w, h): (usize, usize) = (w.parse().map_err(|_| bad())?, h.parse().map_err(|_| bad())?);
    if (64..=4096).contains(&w) && (64..=4096).contains(&h) {
        Ok((w, h))
    } else {
        Err(bad())
    }
}

impl Args {
    /// True when the arguments ask for a headless benchmark or screenshot run.
    pub fn is_headless_run(&self) -> bool {
        self.bench.is_some() || self.screenshot.is_some()
    }

    /// Benchmark settings for a headless run (defaults differ for bench and screenshot).
    pub fn bench_config(&self) -> BenchConfig {
        let scenario = self.bench.unwrap_or(Scenario::Baseline);
        let mut workload = scenario.workload();
        workload.critters = self.sprites.unwrap_or(workload.critters);
        workload.orbs = self.particles.unwrap_or(workload.orbs);
        BenchConfig {
            scenario,
            workload,
            preset: self.preset.unwrap_or(0),
            frames: self
                .frames
                .unwrap_or(if self.bench.is_some() { 600 } else { 240 }),
            warmup: self.warmup,
            seed: self.seed,
            windowed: self.window,
            window_size: self.window_size,
            screenshot: self.screenshot.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_size;

    #[test]
    fn window_size_parsing() {
        assert_eq!(parse_size("320x180"), Ok((320, 180)));
        for bad in ["320", "axb", "10x10", "5000x500", "320x", "-1x300", ""] {
            assert!(parse_size(bad).is_err(), "{bad}");
        }
    }
}
