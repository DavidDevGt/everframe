# Coding standards

## Language
- Stable Rust; MSRV documented and tested in CI.
- `#![forbid(unsafe_code)]` in every crate that doesn't need `unsafe`.

## `unsafe`
Allowed only for measured performance or required FFI. Keep it in small modules; each block needs `// SAFETY:` explaining invariants; each use needs review and a test (preferably also under Miri).

## Performance
- No allocations in the per-frame path; reuse buffers.
- Measure before optimizing; attach data to perf PRs.
- Provide a scalar fallback for every SIMD path; verify equivalence.
- Don't assume an optimization helps on every platform.

## API and errors
- Small public surface; document every public item.
- Typed errors with actionable messages; no `unwrap()`/`expect()` in library code outside tests and proven invariants.
- No panics for bad user input (assets, configuration).

## Design guidelines
How DRY, KISS and SOLID are applied here (examples are real code, not aspirations):
- **One source of truth for each piece of knowledge.** The per-pixel bounds check is `pixel_index` and the clipped row run is `Framebuffer::rows_mut`; every draw path and accessor goes through them. The step length is `step_nanos_for`. The pixel layout and blend live only in `everframe-render/src/color.rs`. Do not copy these; call them.
- **Do not abstract on the second copy.** Prefer a small private helper to a trait or generic. A trait needs *real* variability (a second implementation that exists). Today there are no traits: one renderer, one window backend ([ADR-0009](../architecture/decisions/0009-immediate-drawing-and-crate-layout-0-1.md)). Introduce the boundary when the second implementation arrives, with the contract written in its documentation.
- **One responsibility per module.** In `first-world`: `cli` (arguments), `demo` (interactive loop), `bench` (headless runner), `scene` (world + layers), `overlay` (diagnostics). Library crates depend only downward: `math` ← `render` ← `assets`; `core` has no dependencies; `platform` depends on `core` and `render`; nothing in the libraries depends on `platform`.
- **Functions should fit on a screen.** If a function is a list of independent steps (a render pass, a frame), make each step a small method and keep the order in one short caller.
- **Exhaustive `match` over parallel tables** when two lists must stay in sync (see `everframe-platform::native`), so the compiler enforces it.
- **No public API "for later".** Remove unused public items instead of keeping them for a future need.
- **Hot paths:** no allocation, no `format!`/`to_string()`/`collect()` per frame; reuse buffers (`write!` into a kept `String`). Verify with `--features alloc-stats` (see [BENCHMARKS](../../BENCHMARKS.md)).
- **Refactors must be provably behaviour-preserving:** compare rendered output (e.g. `--screenshot` on fixed seeds and frame counts) before and after, then run the benchmarks and attach the comparison.

## Dependencies
Follow the [dependency policy](../architecture/dependencies.md).

## Style
`rustfmt` defaults; `clippy` clean. SPDX header in every file. Names in English; comments explain *why*.
