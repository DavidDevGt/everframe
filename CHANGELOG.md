# Changelog

Based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning will follow [SemVer](https://semver.org/); see [docs/contributing/versioning.md](docs/contributing/versioning.md).

## [Unreleased]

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
