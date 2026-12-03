# Everframe Bench: methodology

Everframe Bench is the public proof of our promises. Status: **prototype** — `first-world --bench` exists and one machine has been measured (see [Results](#results-01-prototype-one-machine)). No low-power device has been measured.

## Honesty rule

No performance figure is published without specifying hardware, version, configuration and scenario. A result on a modern computer does **not** demonstrate efficiency on a Raspberry Pi. Negative results are published too ([Social Contract §6](SOCIAL_CONTRACT.md)). Phrases like "ultralight" or "compatible with any hardware" are prohibited without measurements.

## Scenario levels

| Level | Contents |
|---|---|
| **1 — Baseline** | Background, static sprites, animated sprites, input, basic simulation |
| **2 — Real workload** | Hundreds or thousands of sprites, transparency, transforms, animations, tilemaps, particles, scene changes |
| **3 — Stress** | Up to 10,000 sprites, up to 500 particles, 100 simultaneous animations, controlled memory budget |

Limits are adjustable per hardware class. Definitions in [docs/performance/scenarios.md](docs/performance/scenarios.md).

## Required metrics

Average FPS · 1% low · average frame time · simulation time · render time · peak resident memory · allocations per frame · CPU and architecture · resolution · backend · engine version.
Optional: energy consumption, only when the device can measure it reliably. Definitions in [docs/performance/metrics.md](docs/performance/metrics.md).

## Run protocol

1. Build in `release` mode with the recorded configuration (profile, flags, Rust version).
2. Fix internal resolution, backend, seed and scenario.
3. Warm-up (e.g. 5 s), discarded.
4. Measure a fixed duration (e.g. 60 s) or a fixed number of frames, with **deterministic simulation** and recorded input.
5. Repeat at least 5 times; report median and spread.
6. Record conditions: CPU governor, temperature/throttling, power (battery/mains), background processes.
7. Store results in a machine- and human-readable format.

Details in [docs/performance/methodology.md](docs/performance/methodology.md).

## Result format

`first-world --bench <scenario> --json` prints one JSON document (`schema` 1; bump on any rename or removal):

```json
{"schema":1,
 "runs":[{
   "engine_version":"0.2.0-dev","git_commit":"<12 hex>","git_dirty":false,"release_build":true,
   "cpu_model":"<model>","arch":"aarch64","os":"Linux <kernel>","logical_cpus":4,"total_memory_mib":416,
   "backend":"software","mode":"headless","scenario":"workload",
   "width":320,"height":180,"scale":1,"sprites":400,"orbs":200,"seed":1,
   "frames":600,"warmup_frames":60,"wall_s":0.0,
   "avg_fps":0,"one_percent_low_fps":null,"frame_ms_avg":0,"frame_ms_max":0,
   "sim_ms_avg":0,"render_ms_avg":0,"present_ms_avg":null,
   "sprites_drawn_last_frame":0,"framebuffer_bytes":0,
   "allocs_per_frame":null,"alloc_bytes_per_frame":null,
   "rss_end_bytes":0,"peak_rss_bytes":0,"timer_overhead_ns":0}],
 "summary":{"runs":1,"avg_fps_median":0,"avg_fps_min":0,"avg_fps_max":0}}
```

The zeros above are **placeholders, not results**. `null` means "not measured / not applicable" (for example allocation counters without `--features alloc-stats`, or `1%` low with fewer than 100 frames). `peak_rss_bytes` is the whole process's `VmHWM` since start (libraries, window client, runtime): **not** memory allocated by the runtime. `alloc_bytes_per_frame` and `allocs_per_frame` come only from the `dhat` build, which slows timing; never mix its FPS with the normal build's. `timer_overhead_ns` is the cost of one `Instant::now()`; the frame timing performs about four per frame (measured 17 ns each on the dev PC, about 0.1 % of a 66 µs baseline frame). With `--runs N`, runs share one process, so `peak_rss_bytes` is cumulative; use separate processes if an isolated peak is needed.

## Reproducibility

Every published result must be reproducible with a documented command, a pinned version (`Cargo.lock`) and a versioned scenario. CI runs benchmarks in *smoke* mode to catch gross regressions; official figures come only from identified hardware.

## Regressions

A PR affecting rendering or memory includes a before/after comparison. Proposed alert thresholds (to be calibrated): >5% frame time, or any increase in steady-state allocations per frame.

## Results: 0.1 prototype, one machine

**These numbers describe one very fast desktop CPU. They say nothing about a Raspberry Pi, an old laptop or any ARM device.** Treat them as a regression baseline and as a map of *where the time goes*, not as a performance claim.

### Conditions
| Item | Value |
|---|---|
| Engine | Everframe 0.1.0, working tree on top of commit `2e19022` (uncommitted); release profile (thin LTO, `codegen-units = 1`, `debug = 1`) |
| Rust | 1.99.1 |
| Hardware | AMD Ryzen 7 9800X3D (8 cores / 16 threads), 60,641 MiB RAM, no GPU used |
| OS | Linux 7.0.0-44-generic, x86_64 |
| CPU governor | `performance`, boost enabled (`/sys/devices/system/cpu`) |
| Threads | The benchmark is single-threaded; run under `nice -n 10` |
| Mode | Headless (`--bench`, no window, no presentation): 1 fixed 60 Hz simulation step + 1 render per iteration, uncapped |
| Frames | 600 measured after 60 warm-up frames; seed 1; scripted deterministic input (autopilot) |
| Repetitions | 3 per cell (the protocol above asks for ≥5), median reported |
| Background load | Normal desktop session; not isolated |
| Command | `first-world --bench <scenario> --res <1\|2\|3>` |

### Scenarios as implemented
| Scenario | Content (all on top of backdrop, parallax, ground, hero, ambient fireflies) |
|---|---|
| baseline | nothing extra |
| workload | 400 animated coins (every 3rd rotated, others scaled/flipped) + 200 translucent orbs |
| stress | 10,000 coins + 500 orbs (the maximum; configurable with `--sprites`, `--particles`) |

"Sprites/frame" counts draw calls that touched at least one pixel (the renderer's own counter).

### Results
Resolutions: res 1 = 320×180, res 2 = 640×360, res 3 = 960×540 (integer scale 1×/2×/3×).

| Scenario | Res | Runs | Avg FPS, median (min–max) | 1% low FPS (median) | Render ms | Sim ms | Worst frame ms (max of runs) | RSS MiB at end | Sprites/frame |
|---|---|---|---|---|---|---|---|---|---|
| baseline | 1 | 3 | 13885 (13736–13952) | 10810 | 0.072 | 0.0002 | 0.14 | 3.8 | 125 |
| baseline | 2 | 3 | 2830 (2818–2853) | 1534 | 0.353 | 0.0003 | 0.72 | 5.2 | 125 |
| baseline | 3 | 3 | 1274 (1267–1281) | 780 | 0.785 | 0.0003 | 1.42 | 7.3 | 125 |
| workload | 1 | 3 | 3036 (2926–3060) | 2472 | 0.328 | 0.0011 | 0.54 | 3.8 | 721 |
| workload | 2 | 3 | 875 (867–879) | 600 | 1.142 | 0.0012 | 1.82 | 5.1 | 721 |
| workload | 3 | 3 | 423 (420–424) | 292 | 2.361 | 0.0012 | 3.77 | 7.4 | 721 |
| stress | 1 | 3 | 187 (187–188) | 149 | 5.336 | 0.0100 | 7.43 | 4.2 | 10623 |
| stress | 2 | 3 | 64 (64–64) | 54 | 15.653 | 0.0105 | 21.59 | 5.4 | 10623 |
| stress | 3 | 3 | 33 (33–33) | 29 | 30.595 | 0.0107 | 40.51 | 7.8 | 10623 |

Reading it:
- Cost scales roughly with pixel count: baseline render time ×4.9 from 1× to 2× and ×2.2 from 2× to 3× (pixels ×4 and ×2.25).
- In **stress** the simulation is <0.02 ms; rendering is >99% of the iteration. Even at 960×540 with 10,623 sprites this CPU stays above 30 FPS.
- *Hypothesis (not isolated by a per-path profile):* rotated coins (one third of the sprites, larger bounding boxes, ~1.9 ns/pixel in the micro-probe versus ~0.6 ns/pixel for scaled opaque) dominate the stress render time.
- RSS is the process resident set from `/proc/self/status`: it includes the Rust runtime and shared libraries, and grows with the framebuffer and backdrop. It is not a measure of our allocations.

### Windowed run (presentation included), single sample
`--bench workload --res 2 --window` under **Xvfb** (virtual X server, shared memory, no real display): 247 FPS average, render 1.27 ms, **present 2.78 ms**. Xvfb is not representative of a real display path; a real-display measurement has not been made. The single run has no spread information.

### Optimization measured (blend)
Profiling with `perf` was not possible (`perf_event_paranoid = 4`), so a micro-probe (`crates/everframe-render/tests/probe.rs`) timed each path in ns per destination pixel. It showed alpha blending (≈2.4–3.0 ns/px) was ~4–5× slower than opaque copy (≈0.5–0.7 ns/px). The blend was changed to process red and blue in one 32-bit multiply; the new version is verified bit-identical against the old per-channel one for every (source, destination, alpha) triple.

| Path (12×12 sprite, release, single run each) | Before ns/px | After ns/px | Change |
|---|---|---|---|
| blit, alpha = 128 | 2.38 | 1.88 | −21% |
| scaled 3×, alpha = 128 | 2.99 | 2.27 | −24% |
| blit, opaque | 0.50 | 0.50 | none |
| scaled 3×, opaque | 0.68 | 0.64 | within noise |
| rotated 3×, opaque source | 1.91 | 1.96 | within noise |

Effect on whole scenarios (before: a single run on the earlier build; after: median of 3): baseline res 1 12,478 → 13,885 FPS (+11%), workload res 1 2,733 → 3,036 FPS (+11%), stress res 1–3 unchanged within ~1%. The demo art is mostly opaque, so the faster blend mostly helps translucent clouds, glows and the overlay.

Per-path costs at that time (release build, same machine): `fill_rect` opaque 0.06 ns/px, `clear` 0.03 ns/px.

### Refactor audit: before / after (same machine and protocol)

Post-0.1 engineering refactor (DRY/KISS/SRP; see [CHANGELOG](CHANGELOG.md) and [coding standards](docs/contributing/coding-standards.md)). "Before" is the code described above; "after" is the refactored code. Same conditions as the table above: headless, 600 measured + 60 warm-up frames, seed 1, 3 repetitions per cell, median, `nice -n 10`. The "before" runs were taken earlier the same day, so a second, interleaved A/B was used where a difference looked suspicious (below).

| Scenario | Res | FPS before (min–max) | FPS after (min–max) | Δ FPS | Render ms before → after | 1% low before → after |
|---|---|---|---|---|---|---|
| baseline | 1 | 13885 (13736–13952) | 15250 (15230–15486) | +9.8% | 0.072 → 0.065 | 10810 → 12483 |
| baseline | 2 | 2830 (2818–2853) | 2848 (2810–2878) | +0.6% | 0.353 → 0.351 | 1534 → 1914 |
| baseline | 3 | 1274 (1267–1281) | 1289 (1286–1294) | +1.2% | 0.785 → 0.775 | 780 → 840 |
| workload | 1 | 3036 (2926–3060) | 3132 (3115–3142) | +3.1% | 0.328 → 0.318 | 2472 → 2186 |
| workload | 2 | 875 (867–879) | 877 (868–879) | +0.3% | 1.142 → 1.139 | 600 → 598 |
| workload | 3 | 423 (420–424) | 431 (430–432) | +1.9% | 2.361 → 2.318 | 292 → 330 |
| stress | 1 | 187 (187–188) | 192 (191–192) | +2.5% | 5.336 → 5.205 | 149 → 156 |
| stress | 2 | 64 (64–64) | 65 (65–66) | +2.5% | 15.653 → 15.275 | 54 → 54 |
| stress | 3 | 33 (33–33) | 34 (34–34) | +2.8% | 30.595 → 29.784 | 29 → 27 |

Reading it: **no regression in any cell.** Differences of about 1% or less (baseline 2×/3×, workload 2×) are within run-to-run noise on this machine; baseline 1× (+9.8%) is the only clearly larger change and the 1× scene is the most sensitive to per-row overhead. The refactor was not meant to be an optimization; the speed-ups are a side effect of validating bounds once per region instead of twice per row. The 1% low column has 6 samples per run and is noisy (workload 1× went down while its mean went up).

**A regression was found and fixed during the refactor.** The first version of the new shared per-row helper (`span_mut`, `i64` range arithmetic) measured **−10%** at 960×540 (interleaved A/B, 6 runs each: 1264 vs 1142 FPS; ranges did not overlap), and a second version measured −6.6% at 320×180. Adding `#[inline]` did not help. The final version validates a clipped region once and yields row slices (`Framebuffer::rows_mut`): interleaved A/B against the original binary, 8 runs each: 1× +7.9%, 2× +0.6%, 3× +0.6%. Lesson recorded in the code comment: per-row fixed cost matters in a renderer.

Micro-probe (`cargo test -p everframe-render --release --test probe -- --ignored --nocapture`), single run each, ns per destination pixel: blit opaque 0.50 → 0.46; blit alpha 1.88 → 1.91; scaled opaque 0.64 → 0.61; scaled alpha 2.27 → 2.30; rotated 1.96 → 1.92; `fill_rect` 36×36 opaque 72 → 83 ns per call (0.06 ns/px; +14% per call on a very cheap operation, no visible effect in the scenes). Differences under ~5% are noise.

Other measured effects:

| Metric | Before | After |
|---|---|---|
| Output | 9 images (3 scenarios × 3 resolutions, seed 1, 200 frames) | **byte-identical** (md5 of PPM equal for all 9) |
| Clean release build of the workspace (`--target-dir` empty, `-j8`) | 3.30 s | 3.29 s |
| Stripped `first-world` binary (x86_64) | 637,656 B | 646,808 B (+1.4%; cause not investigated) |
| Heap allocations per frame, headless baseline / workload / stress | 0.000 (first measurement) | 0.000 |
| Heap allocations per frame, windowed demo (Xvfb), overlay hidden | 0.00 | 0.00 |
| Heap allocations per frame, windowed demo, **F1 overlay visible** | **2.03** | **0.02** (the 1 Hz `/proc` read for RSS) |
| Unit tests | 67 | 71 |

Allocation counts come from `first-world --features alloc-stats` (the `dhat` counting allocator, an optional dependency): blocks allocated during the measured frames divided by the frame count, after warm-up. Window-system allocations are included in the demo figures.

Not measured in this refactor: energy, peak RSS, allocation *bytes*, anything on ARM64 (compiled only).

### Limitations
- The x86_64 tables come from one desktop machine; ARM is covered only by the Raspberry Pi Zero 2 W section, headless, 320x180. No old x86 hardware.
- 3 repetitions instead of ≥5; 600 frames (milliseconds to seconds of wall time) instead of 60 s runs. At 13,000+ FPS a run lasts well under a second, so thermal effects are invisible.
- Headless mode excludes presentation and window-system scaling; real demo frame time also includes those.
- 1% low is computed over the 600 measured frames (6 slowest); it reflects scheduler noise on a desktop OS.
- "Allocations per frame" is measured only with the optional `alloc-stats` build (`dhat`), not in the default binary used for the timing tables.
- Peak RSS (`VmHWM`) and allocation bytes are recorded since 0.2-dev (the 0.1 tables above predate them).
- The window title/overlay figures include the 60 FPS pacing sleep unless `--uncapped` is used.

## Results: 0.2-dev regression check (x86_64 only)

Purpose: show that the 0.2 changes (assets, input, report code) did not change rendering cost. Renderer and scene code are byte-identical to the baseline commit (`git diff` of `crates/everframe-render` and `scene.rs` is empty).

- Hardware: AMD Ryzen 7 9800X3D (8C/16T), 60641 MiB, Linux 7.0.0-44-generic, governor `performance`, desktop session running. Not a low-power device.
- Build: release (thin LTO, codegen-units 1), `rustc 1.99.1`, backend software, headless, 320x180, seed 1, 600 measured frames, 60 warm-up, single thread, `nice -n 10`, CPU use capped by the project policy (about half the cores idle).
- Before: commit `209a4bb`, **1 run** per scenario. After: 0.2-dev working tree (based on `209a4bb`, uncommitted at measurement), **5 runs** per scenario, median.

| Scenario | Before avg FPS (1 run) | After median avg FPS (5 runs, min–max) | After 1% low (5 runs) | After peak RSS | Allocs/frame (`alloc-stats`) |
|---|---|---|---|---|---|
| baseline | 15063.4 | 15268.4 (14934.3–15649.9) | 10222–13570 | 4.2 MiB | — |
| workload (400 sprites, 200 orbs) | 3110.6 | 3115.6 (3102.2–3174.5) | 2020–2845 | 4.4 MiB | 0.000, 0.0 bytes |
| stress (10000 sprites, 500 orbs) | 191.6 | 191.7 (190.7–192.3) | 145–156 | 4.6 MiB | — |

Reading: differences (+1.4 %, +0.2 %, +0.05 %) are inside the 5-run spread of the baseline scenario (±2.4 %); **no regression detected**, no improvement claimed. Rendered images: the `--screenshot` baseline-scenario PPM has the identical SHA-256 before and after (`0dd45006…`); other scenes were not re-hashed because the code path is unchanged. This says nothing about ARM or low-power CPUs.

## Results: Raspberry Pi Zero 2 W (first real-hardware measurement)

- Hardware: Raspberry Pi Zero 2 W Rev 1.0, BCM2837 (Cortex-A53) 4 cores at 1.0 GHz (`ondemand` governor, current = max = 1000000 kHz), 415 MiB usable RAM (425116 kB) + 415 MiB swap, Debian GNU/Linux 13 (trixie) aarch64, kernel 6.18.50+rpt-rpi-v8.
- Software: Everframe 0.2.0-dev, commit `a8580f2e0e77` (clean tree), native release build (`cargo 1.100.0`; thin LTO, codegen-units 1, `debug = 1`), binary SHA-256 `80d7ae06…5bb5`.
- Config: backend software, headless (no present), single thread, 320x180 (x1), seed 1, warm-up 120 frames, 5 runs per scenario in separate invocations of `scripts/bench-protocol.sh` (one process per scenario, runs inside it), measured frames 1200 (baseline, workload) and 300 (stress). Run started 2026-12-03T00:12:47Z. `vcgencmd get_throttled` = `0x0` before and after; 48.3 °C at start, end temperature not recorded; load average 0.00–0.17 at start. No other workloads were started deliberately; background services were not inventoried.

| Scenario | Avg FPS, 5 runs | Median | 1% low FPS, 5 runs | Frame ms avg (run 1) | Peak RSS (last run) | x86_64 median (above) | Ratio |
|---|---|---|---|---|---|---|---|
| baseline | 740.3, 741.3, 743.1, 743.0, 742.5 | 742.5 | 655, 645, 660, 663, 665 | 1.35 | 2.9 MiB | 15268.4 | 20.6x |
| workload (400 sprites, 200 orbs) | 221.4, 223.1, 222.9, 222.9, 222.6 | 222.9 | 202, 207, 205, 206, 207 | 4.52 | 3.0 MiB | 3115.6 | 14.0x |
| stress (10000 sprites, 500 orbs) | 16.6 x5 | 16.6 | 16 x5 | 60.23 | 3.3 MiB | 191.7 | 11.5x |

Reading:
- Repeatability is tight (spread within about 0.5 % of the median per scenario), thermal throttling did not occur, and process memory stays about 3 MiB (peak RSS is whole-process `VmHWM`, not runtime-allocated memory).
- Rendering budget: at 60 FPS a frame has 16.7 ms. Baseline (1.35 ms) and workload (4.52 ms) are well inside it for the **render + simulation cost at 320x180 without presenting**; stress (60 ms) is not. This excludes window presentation, which was **not measured on the device**, so it is not evidence that the demo runs at 60 FPS there.
- The Pi is 11–21x slower than the desktop in these scenarios (the ratio shrinks as sprite work dominates). Different CPU, memory system and clock: the ratios are descriptive, not a model.
- Rendered output: `--screenshot` with seed 1 and 120 frames gives the same SHA-256 on the Pi and on x86_64: baseline scenario `0dd45006ed49d99a875da46dc6dc58c774df66fcf29f5421bfb9814cb2c1fbb8`, workload scenario `ff6ee936e4674c3d4f4017fe99c4177d310b7e7e22bfd0ae8a8dd01d848aa20d`. The stress scenario was not compared.
- Allocation counters on the device: see "Allocations on the Pi" below. Not done in this section: windowed benchmark and the 640x360 and 960x540 resolutions (see the windowed sections). Timer overhead there is about 95 ns per `Instant::now()` (about 0.03 % of the 1.35 ms baseline frame).
- Raw files are archived in [docs/performance/results/2026-12-03-a8580f2e0e77-raspberry-pi-zero-2-w/](docs/performance/results/2026-12-03-a8580f2e0e77-raspberry-pi-zero-2-w/README.md) (`environment.txt`, three JSON files). The windowed runs below were printed as text and are not archived as JSON.

## Results: Raspberry Pi Zero 2 W, windowed (presentation included)

Same device, binary (`a8580f2e0e77`) and conditions as the headless section, plus: `xvfb-run -a first-world --bench workload --window --frames 300 --runs 3` (uncapped; window 960x540, internal 320x180, so `minifb` scales 3x on the CPU; **virtual display, Xvfb**, which shares the 4 cores with the demo). 3 runs in one process, 300 measured frames, 60 warm-up.

| Run | Avg FPS | 1% low | Frame ms avg / max | Render ms | Present ms |
|---|---|---|---|---|---|
| 1 | 62.3 | 58.7 | 16.055 / 17.342 | 4.645 | 11.375 |
| 2 | 62.6 | 59.9 | 15.980 / 16.807 | 4.655 | 11.291 |
| 3 | 62.4 | 54.9 | 16.038 / 18.290 | 4.675 | 11.329 |

Reading:
- Presentation is about 70 % of the frame (11.3 ms of 16.0 ms); simulation plus render is unchanged from the headless run (4.5 ms).
- Uncapped throughput is 62.4 FPS median, only about 0.6 ms of slack under the 60 FPS budget (16.7 ms), and 1% low is 54.9–59.9 FPS: **at 60 Hz this scenario would drop occasional frames on this setup**.
- Cause not established. Candidates (*hypotheses*, not measured): CPU upscaling 320x180 to 960x540 inside `minifb`; copying the image to Xvfb over a socket; Xvfb competing for CPU. A real display may behave differently, so this neither bounds nor predicts it. `--window-size` was added to separate them (1:1 vs scaled).
- For comparison, the same measurement was not repeated on x86_64 here, except a single non-official check: 320x180 window, `--frames 200`, Xvfb: present 3.7 ms, render 0.33 ms.

### Presentation cost isolated (same device, Xvfb, `--runs 3`, 300 frames, commit `e301600`)

Binary rebuilt natively from `e301600` (adds `--window-size`; rendering code unchanged). Same conditions as above. Medians of 3 runs; per-run values in parentheses.

| Variant | Internal res | Window | Avg FPS | 1% low FPS | Render ms | Present ms | Frame ms (1000/FPS) |
|---|---|---|---|---|---|---|---|
| 960x540 window (previous table, commit `a8580f2`) | 320x180 | 960x540 | 62.4 | 54.9–59.9 | 4.65 | 11.3 | 16.0 |
| A | 320x180 | 320x180 (1:1) | 162.8 (150.6, 162.8, 163.0) | 142.5–155.6 | 4.64 | 1.47 (1.96, 1.47, 1.47) | 6.1 |
| B (demo defaults) | 640x360 | 960x540 | 31.0 (30.9, 31.0, 31.0) | 29.6–30.0 | 20.75 | 11.50 (11.53, 11.50, 11.42) | 32.3 |
| C | 640x360 | 640x360 (1:1) | 38.4 (37.5, 38.4, 38.4) | 31.1–37.2 | 20.76 | 5.26 (5.85, 5.23, 5.26) | 26.0 |

Findings (measured on this device, Xvfb; a physical display is untested):
- **Presentation cost follows the window's pixel count, not the internal resolution:** 1.47 ms / 57,600 px = 25 ns per window pixel (A), 5.26 ms / 230,400 px = 23 ns (C), 11.3 ms / 518,400 px = 22 ns (960x540). Three points on a near-line; the scaling is not an extra cost visible here (A vs the 960x540 row differ in window pixels by 9x and in cost by about 7.7x). This does not separate `minifb`'s CPU scaling from the transfer to Xvfb: both grow with window pixels.
- **Render cost follows the internal pixel count:** 4.64 ms at 320x180 vs 20.76 ms at 640x360 (4.5x for 4x the pixels).
- **The demo's default (internal 640x360, window 960x540, variant B) runs about 31 FPS on this device**, not 60: render alone (20.8 ms) exceeds the 16.7 ms budget.
- **320x180 internal in a 960x540 window runs 62 FPS uncapped with 0.6 ms slack and a 1% low below 60.** The best measured presentation is 1:1: 320x180 gives 162.8 FPS uncapped.
- Run 1 of A was slower (150.6 FPS, present 1.96 ms); runs 2–3 match each other. Noise source not investigated.
- **Variant D** (320x180 internal, 640x360 window, 3 runs, same conditions; the *hypothesis* of ~100 FPS above held): avg FPS 101.2 median (95.4, 101.2, 101.8), 1% low 85.0–96.3, render 4.66 ms, present 5.15 ms (5.79, 5.15, 5.12). This is the best measured setup on this device that is not 1:1 at 320x180, with the window at twice the internal size; the 1% low stays above 60 FPS in all 3 runs, 8 ms of slack against the 16.7 ms budget.
- Not measured: a physical display, 960x540 internal.

### Allocations on the Pi (`alloc-stats`)

`cargo run -j1 --release -p first-world --features alloc-stats -- --bench workload --frames 600` on the Raspberry Pi Zero 2 W (commit `4471b7c7917a`, clean tree, otherwise the conditions above): **`allocs/frame` 0.000 and `alloc bytes/frame` 0.0** over 600 measured frames, workload scenario, headless, 320x180, seed 1. Same result as on x86_64. This is a separate build with the `dhat` allocator; its 220.0 FPS is **not** a performance result (the counter slows timing). The renderer and scene code are identical between `a8580f2` and `4471b7c`. Baseline and stress were not run with the counter on the device.

## To do

- [x] Machine-readable result format (`schema` 1), peak RSS and allocation bytes: implemented in 0.2-dev.
- [x] Run on real low-power hardware (Raspberry Pi Zero 2 W) with `scripts/bench-protocol.sh` (headless; see above).
- [x] On the Pi: windowed benchmark in Xvfb at window 960x540 (above).
- [x] On the Pi: presentation cost isolated (variants A–D) and `alloc-stats` (0 allocations per frame, workload).
- [ ] A physical display (everything windowed was measured on Xvfb); `alloc-stats` for baseline/stress on the device.
- [ ] Choose an initial set of physical hardware.
- [ ] Define the energy-measurement method (RAPL, USB meter, etc.).
