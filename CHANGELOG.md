# Changelog

Based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning will follow [SemVer](https://semver.org/); see [docs/contributing/versioning.md](docs/contributing/versioning.md).

## [Unreleased]

### Added — 0.2 "Real Hardware" (in progress, not released; physical ARM64 run still pending)
- `everframe-assets`: PNG decoding (`decode_png`) with `Limits` checked from the header before allocation; `ImageStore` with canonical-path de-duplication, reference-counted `release` and generation-checked `ImageHandle`; typed `AssetError`. New dependency `png` 0.18, external crate versions 5 → 16 ([ADR-0010](docs/architecture/decisions/0010-png-decoding-with-png-crate.md)).
- `everframe-core`: `Mouse`/`MouseButton`, `WindowTracker`/`WindowEvents`, `Input::release_all`/`clear_edges`, `peak_resident_memory_bytes`. `everframe-platform`: `Window::poll` (keyboard + mouse in framebuffer pixels + resize/focus/close), `window_to_framebuffer`, `size`, `focused`, `set_cursor_visible`.
- `first-world`: PNG cursor and click-spawned animated bursts (`assets/`, CC0), window/mouse lines in the F1 overlay, `--assets`, `--log-events`, `--runs`, `--json`; benchmark result record with commit, dirty flag, peak RSS, allocation blocks and bytes, timer overhead; `build.rs` embeds the git commit.
- Scripts: `scripts/bench-protocol.sh`, `scripts/xvfb-functional-test.py`, `scripts/gen-demo-assets.py`.
- Docs: compatibility matrix with six distinct states, ADR-0010, [P1 evaluation](docs/product/p1-evaluation-0.2.md), 0.2 scope and acceptance in [mvp.md](docs/product/mvp.md), regression check in BENCHMARKS.md.

### Changed
- `Window::poll_input` replaced by `Window::poll` (breaking, pre-release). Workspace version is `0.2.0-dev`.
- Bench output: `--bench` text report is built from the same record as the JSON and gains commit, backend, peak RSS and alloc-bytes lines.

### Verified (x86_64 only)
- 98 tests pass (1 ignored); fmt, clippy `-D warnings` (all features), deny, machete clean. Throughput within noise of the 0.1 baseline (BENCHMARKS.md); 0 allocations per frame in the workload scenario. Windowed test on a virtual display (Xvfb + openbox): click, resize, focus loss/regain, Esc.
- Raspberry Pi Zero 2 W (aarch64, 2026-12-03, commit `a8580f2`): native build, 98 tests pass, benchmark protocol 3 x 5 runs headless (median 742.5 / 222.9 / 16.6 FPS), renderer output hashes identical to x86_64. See BENCHMARKS.md.
- Same device, windowed demo on a virtual display (Xvfb + openbox, `TEST_SLOW=3`): 5/5 functional checks pass, same events as x86_64; peak RSS Xvfb 16 MB, openbox 18 MB, demo 8 MB.
- Pi windowed benchmark on Xvfb (workload, 960x540 window): 62.4 FPS median uncapped, present 11.3 ms + render 4.65 ms per frame; 1% low 54.9–59.9, so 60 Hz would drop frames in this setup. New `--window-size WxH` to isolate presentation cost.
- Pi presentation cost follows window pixels (~22–25 ns per window pixel on Xvfb); render cost follows internal pixels. The demo's default (640x360 internal, 960x540 window) measured 31 FPS on the Pi; 320x180 internal in a 960x540 window 62 FPS uncapped; 320x180 1:1 162.8 FPS.
- Pi, internal 320x180 with a 640x360 window: 101.2 FPS median, 1% low 85–96, render 4.66 ms + present 5.15 ms (confirms the window-pixels model).
- Pi `alloc-stats` (workload, commit `4471b7c`): 0.000 allocations and 0.0 bytes per frame. Raw benchmark results archived under `docs/performance/results/`.
- **Not verified:** a physical display, presentation cost on a real screen and input on ARM64 hardware; `alloc-stats` on ARM64; a physical X session; Wayland.

### Added
- PRD v1.0 and foundational documentation (2026-12-02): README, Social Contract, governance, security, architecture, initial ADRs, benchmark methodology, empty compatibility matrix, guides and glossary.
- MPL-2.0 license text under `LICENSES/`.

- Empty Cargo workspace with placeholder crates `everframe-{math,render,render-software,core}` (no functionality), `rust-toolchain.toml`, `rustfmt.toml` and `deny.toml`. Workspace lints forbid `unsafe` and `unwrap`/`expect`.
- Proposed CI workflows (fmt, clippy, test, deny, docs check): `.gitea/workflows/ci.yml` (self-hosted runner) and `.github/workflows/ci.yml` (hosted, x86_64 + ARM64). Neither has been run yet.

### Added — 0.1 "The First Frame" (prototype, not released)
- `everframe-render`: own `Framebuffer` (`0xAARRGGBB`), `Sprite`/`Spritesheet`, `BitmapFont` and `SoftwareRenderer` (clear, rectangles, blit, alpha blend, clipping, nearest-neighbour scale + flip, region draws, rotation, text).
- `everframe-core`: `FixedTimestep`, `Input`, `FrameStats` (1% low), seeded `Rng`, `SystemInfo`.
- `everframe-assets`: procedural art and deterministic `Animator`. `everframe-platform`: `minifb` window.
- `first-world`: interactive demo, diagnostics overlay (F1), resolution switching (F2) and `--bench baseline|workload|stress`.
- ADR-0008, ADR-0009; ADR-0005 updated (provisional `minifb`). Dependency record for `minifb`.
- Packed-channel alpha blend, bit-identical to the per-channel reference; measured 21–24% faster in isolation (see BENCHMARKS.md).

### Changed
- Workspace: `everframe-render-software` placeholder removed (merged into `everframe-render`); added `.cargo/config.toml` (CPU cap), a scoped advisory ignore in `deny.toml`.

### Refactor / audit (post-0.1 prototype)
- DRY: one per-pixel bounds check (`pixel_index`) and one clipped region-of-rows iterator (`Framebuffer::rows_mut`) replace 4 + 4 inlined copies; one step-length definition (`step_nanos_for`); platform key mapping is an exhaustive `match` instead of a parallel table; one particle-population helper; `FrameCtx` replaces 15 repeated draw calls in the scene renderer.
- KISS / SRP: `first-world` split into `cli`, `demo`, `bench`, `scene`, `overlay`; the 190-line `render` function became one small method per layer; the closure-array overlay became sequential `put` calls.
- Allocation fixes: the F1 overlay allocated 2.03 blocks/frame (`format!`); now ~0.02 (the 1 Hz `/proc` read). `one_percent_low_fps` (a sort) now refreshes once per second instead of every frame while the overlay is visible.
- Removed unused API: input release tracking (`take_released`, `clear_edges`), `FixedTimestep::alpha`/`step_seconds`, `Spritesheet::cols`.
- New optional `alloc-stats` feature (`dhat`) to measure allocations per frame; CI and docs now also run `cargo build --workspace --release` and `clippy --workspace`.
- Output verified identical: 9 benchmark-scenario images are byte-for-byte equal before and after. Performance: no regression in any of 9 cells (+0.3% to +9.8%); an intermediate helper that measured −10% was found by A/B and replaced (see BENCHMARKS.md).

### Known gaps
No audio, no image-file loading, ARM64 compiled but never executed, no allocation-counter verification. See [docs/compatibility](docs/compatibility/README.md).
