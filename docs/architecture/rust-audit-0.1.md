# Rust language audit — 0.1 prototype

Status: *proposed* (findings and recommendations; not an ADR). Scope: how Everframe uses Rust, not a redesign.

## Method and coverage (read this first)

- Commit audited: `34295d8` plus the fix listed below. Machine for all measurements: AMD Ryzen 7 9800X3D (8 cores / 16 threads), Linux x86_64, release profile (`lto = "thin"`, `codegen-units = 1`, `debug = 1`), benchmark is single-threaded, builds capped at 8 jobs.
- **Read line by line:** `everframe-math`, `everframe-render` (`framebuffer`, `draw`, `sprite`, `color`, `error`), `everframe-core` (`time`, `rng`, `input`, `sysinfo`), `everframe-assets/animation`, `everframe-platform`, workspace and crate manifests.
- **Searched with grep only, not read in full:** `everframe-assets/{art,paint}`, `everframe-core/stats`, `render/font` (glyph table), and `examples/first-world` (`scene`, `demo`, `overlay`, `bench`, `cli`). Conclusions about these are weaker.
- **Not verified:** ARM64 execution (compiled only), any non-Linux platform, any other machine's performance.

## A. Language assessment

| Area | Assessment |
|---|---|
| Ownership | Clear single owners: `SoftwareRenderer` owns its `Framebuffer`; `Sprite`/`Spritesheet` own their pixels; draw calls borrow `&Sprite`. No `Rc`/`Arc`/`RefCell`. Clones found: only in tests and one CLI string. |
| Borrowing / lifetimes | No explicit lifetimes needed in the audited code. `rows_mut` returns `impl Iterator<Item = (i32, &mut [u32])>` with elided lifetimes. |
| Type system | Invariants (non-zero, ≤ `MAX_DIMENSION`) are enforced at construction and fields are private, so every later `as usize` is on a validated value. `Key` mapping is an exhaustive `match`, so a new key fails to compile until mapped. |
| Errors | Library errors are typed (`RenderError`, `PlatformError`), with actionable `Display`. No `unwrap`/`expect` in library code (workspace lints deny them). `Box<dyn Error>` appears only in the example binary, which is the right place. |
| Numerics | Rect math widens to `i64` before intersecting. Scaled blit uses 16.16 fixed point in `i64`; the worst-case magnitudes stay below 2^61. One defect found and fixed (finding 1). |
| Memory | `alloc-stats` run: 0.000 allocs/frame in the `workload` scenario (600 frames, 640x360). |
| Concurrency | Single thread. Correct for the MVP (CPU renderer, deterministic simulation); no change recommended. |
| `unsafe` | None; `#![forbid(unsafe_code)]` in every crate. No audited operation justifies it. |
| Portability | Core and render are pure safe Rust with no target `cfg`. Linux-only pieces are explicit: `/proc` readers in `sysinfo` (return `None`/`"unknown"` elsewhere) and `minifb` with the `x11` feature. ARM64: compiled, **not executed**. |

## B. Idiomacy report

Idiomatic and worth keeping: exhaustive `match` for key mapping; `Option` for out-of-bounds reads; `Result` with `# Errors` docs; `const fn` for `Color` and `step_nanos_for`; integer-nanosecond time (deterministic); iterator-based `rows_mut` that was benchmarked against a per-row helper (see the doc comment in `framebuffer.rs`); optional heavy dependency behind a Cargo feature.

Nothing found that imitates C++/Java/Python patterns in the audited code.

## C. Justification matrix

| Component | Use of Rust | Alternative considered | Verdict |
|---|---|---|---|
| `everframe-math` | Small `Copy` types, overflow-safe `Rect` | none needed | Fully justified |
| `everframe-render` | Safe indexing and slicing, no `unsafe`, benchmarked inner loops | `unsafe` unchecked indexing: rejected, no measured need | Fully justified |
| `everframe-core` | Deterministic time, RNG and input state; zero dependencies | none | Fully justified |
| `everframe-assets` | Owned images plus `'static` clip tables | runtime-loaded clips (see finding 5) | Justified with trade-offs |
| `everframe-platform` | Thin safe wrapper over `minifb`; no per-frame pixel conversion | native API directly: more code, no benefit shown | Justified with trade-offs |
| Benchmarks / demo | Same crates and lints as the core | looser rules for harness code: not needed | Justified with trade-offs |

## D. Findings

| # | Severity | Location | Finding | Status |
|---|---|---|---|---|
| 1 | Medium | `SoftwareRenderer::draw_text` | `col * scale`, `row * scale`, `ADVANCE * scale` and `pen - x` overflowed `i32` for a huge public `scale` (panic in debug, silent wrap in release). Reproduced by test. | **Fixed** (saturating ops) |
| 2 | Low | `draw_text` / `DrawStats` | Text is drawn as one `fill_rect` per lit font pixel: each counts in `rects_drawn` and pays a clip and iterator setup. Overlay-only today. | Pending: measure before changing |
| 3 | Low | tests in `render`, `first-world` | `unwrap_or_else(\|_\| unreachable!())` discards the error. A `clippy.toml` with `allow-unwrap-in-tests = true` would allow plain `unwrap` in tests. | Recommended, not applied |
| 4 | Low | `Framebuffer::pixels_mut`, `Color(pub u32)` | Docs say alpha is always `0xFF`, but a caller can write any value. Harmless today because presentation ignores the top byte. | Informational |
| 5 | Low | `assets::Clip::frames: &'static [usize]` | Clips cannot be built from runtime-loaded data. Revisit when asset loading lands. | Informational |
| 6 | Info | `PlatformError(String)` | No `source()`. Defensible: avoids exposing `minifb::Error` in the public API. | Keep |
| 7 | Info | root `Cargo.toml` | Edition 2021; MSRV is `<TBD>` (ADR-0001). `debug = 1` in release makes the binary 5,923,888 bytes (size without debug info not measured). | Informational |

## E. Changes implemented

1. Finding 1: `crates/everframe-render/src/draw.rs` uses `saturating_mul` / `saturating_sub` in `draw_text`, plus regression test `text_with_extreme_scale_does_not_overflow`. Saturation is the right semantics because clipping already discards anything off-screen.

Tried and **reverted**: replacing `#[inline(always)]` with `#[inline]` on `blend_over`/`div255`. No measurable difference (below), so the earlier choice stays.

## F. Performance impact

Scenario `--bench workload --res 2 --frames 600`, seed 1, x86_64 Ryzen 7 9800X3D, release, single thread. Average render time per frame:

| Build | Runs (ms) |
|---|---|
| `#[inline(always)]` (kept) | 1.136, 1.124, 1.143, 1.141, 1.131; control 1.139, 1.129, 1.142 |
| `#[inline]` (reverted) | 1.136, 1.123, 1.131, 1.120, 1.129 |

Difference is within run-to-run noise. Screenshot output of both builds is byte-identical. The `draw_text` fix is outside the measured hot path; frame time was not re-measured separately. Allocations: 0.000/frame. Binary: 5,923,888 bytes (with `debug = 1`). Compilation time not measured. No ARM64 numbers exist.

## G. Verdict

1. Rust is used correctly in the audited code: ownership is simple, invariants live in constructors, errors are typed, and there is no `unsafe`.
2. The architecture uses the language's strengths where it matters (private invariants, exhaustive matches, borrowed slices in hot loops).
3. No non-idiomatic patterns found in the audited files.
4. No abstraction cost was demonstrated; the one micro-choice tested (`inline(always)`) is neutral.
5. Rust is justified for the core: it needs no dependencies and no `unsafe` at the measured performance.
6. The demo and benchmark harness need less rigor than the core (`Box<dyn Error>` is acceptable there).
7. Ready to grow, with two watch items: asset loading (finding 5) and text drawing cost (finding 2). Neither is a defect today.

Limits: the files listed under "grep only" and every non-x86_64 claim remain unverified.

## Validation run

`cargo fmt --all -- --check` OK · `cargo clippy --workspace --all-targets --all-features -- -D warnings` OK · `cargo test --workspace` 72 passed, 0 failed · `cargo build --workspace --release` OK · `cargo deny check` advisories, bans, licenses, sources OK · `cargo machete` no unused dependencies · default dependency tree has no `dhat` (`alloc-stats` adds it; 16 → 47 unique crates).
