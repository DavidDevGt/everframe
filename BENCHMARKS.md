# Everframe Bench: methodology

Everframe Bench is the public proof of our promises. Status: **planned**; no results exist yet.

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

```json
{
  "schema": 1,
  "engine_version": "0.1.0",
  "git_commit": "<hash>",
  "scenario": "level2/tilemap-particles",
  "backend": "software",
  "resolution": [640, 360],
  "hardware": { "cpu": "<model>", "arch": "aarch64", "cores": 4, "ram_mib": 1024, "os": "<os>", "gpu": "none" },
  "config": { "tick_rate": 60, "vsync": false, "seed": 12345 },
  "results": {
    "fps_avg": 0, "fps_1pct_low": 0, "frame_ms_avg": 0,
    "sim_ms_avg": 0, "render_ms_avg": 0,
    "rss_peak_mib": 0, "allocs_per_frame": 0
  },
  "notes": ""
}
```

Zero values are placeholders, **not results**.

## Reproducibility

Every published result must be reproducible with a documented command, a pinned version (`Cargo.lock`) and a versioned scenario. CI runs benchmarks in *smoke* mode to catch gross regressions; official figures come only from identified hardware.

## Regressions

A PR affecting rendering or memory includes a before/after comparison. Proposed alert thresholds (to be calibrated): >5% frame time, or any increase in steady-state allocations per frame.

## To do

- [ ] Define the final format and the `everframe-bench` command.
- [ ] Choose an initial set of physical hardware.
- [ ] Define the energy-measurement method (RAPL, USB meter, etc.).
