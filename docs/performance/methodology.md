# Measurement methodology

## Environment preparation

- CPU governor fixed (`performance`) and noted; on Raspberry Pi, check throttling (`vcgencmd get_throttled`) and cooling.
- Stable power; no background tasks.
- Same compiler, `Cargo.lock` and flags in all compared runs.
- Note kernel, OS, Rust version, build profile and active features.

## Execution

- Deterministic simulation with seed and recorded input.
- Discarded warm-up; fixed measurement window.
- vsync **off** to measure capacity; an additional pass with vsync on to measure real experience.
- At least 5 repetitions; report median, minimum, maximum.

## Statistics

- 1% low: computed over individual frame times (99th percentile of frame time, expressed in FPS).
- Never average FPS across different scenarios.
- Report frame times (ms) as well as FPS: FPS hides stutter.

## Memory

- Peak RSS read from the OS throughout the run.
- Per-category breakdown with the instrumented allocator (separate run: instrumentation alters timings).
- Allocations per frame with the instrumented allocator, in steady state.

## Separate component measurement

Simulation, command emission, backend execution, scaling and presentation are measured separately to find bottlenecks.

## Profiling

Suggested tools: `perf`, `flamegraph`, `valgrind --tool=massif`/`heaptrack`, `cargo bloat`. Profiles are never mixed with headline-number benchmarks.

## Publication

Each result includes the full JSON, a reproduction command and notes on conditions. They are archived in `docs/performance/results/<date>-<hardware>/`.
