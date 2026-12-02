# ADR-0009: Immediate drawing API and a smaller crate layout for 0.1

- **Status:** Proposed (implemented in 0.1)
- **Date:** 2026-12-02

## Context
[ADR-0007](0007-render-commands.md) proposes a render-command boundary and the original plan listed separate `everframe-render` (trait) and `everframe-render-software` crates. In 0.1 there is exactly one backend (CPU) and one caller. A trait with one implementation and a command buffer nobody batches would be ceremony, which the project rules forbid until a use case exists.

## Decision
1. `SoftwareRenderer` exposes **immediate** methods (`clear`, `fill_rect`, `draw_sprite`, `draw_sprite_region`, `draw_sprite_scaled`, `draw_sprite_rotated`, `draw_text`). No backend trait, no command buffer in 0.1.
2. The software renderer lives in `everframe-render` together with `Framebuffer`, `Sprite`, `Spritesheet` and the bitmap font. The placeholder crate `everframe-render-software` is removed.
3. Crates in 0.1: `everframe-math`, `everframe-render`, `everframe-core` (timestep, input state, stats, RNG, system info), `everframe-assets` (procedural art, animation), `everframe-platform` (window), and the `first-world` example (demo + benchmark harness). `everframe-input` and `everframe-bench` are **not** created: input state is ~100 lines inside core, and the benchmark harness shares the demo's scene code.
4. Simulation never reads a clock and uses an explicitly seeded RNG.

## Consequences
- Less code and indirection; the draw path is directly inlinable and testable without a window.
- When a second backend, or a measured need for sorting/batching, appears, introduce the command layer then (ADR-0007) — the renderer methods become the backend's primitives.
- ADR-0007 stays *Proposed*; its "0 allocations per frame" and "cost of the layer" validation is not done because the layer does not exist.

## Validation
`cargo test --workspace` (renderer tests run headless, no window).

The per-frame no-allocation property is now **measured** with an optional `dhat` counting allocator (`first-world --features alloc-stats`; `unsafe` stays forbidden in our code because `dhat` carries the allocator): 0 blocks/frame in the baseline, workload and stress benchmarks and in the windowed demo. A first measurement found 2.03 allocs/frame with the F1 overlay on (it built strings with `format!` every frame); fixed, now ~0.02 (the 1 Hz `/proc` read). See [BENCHMARKS](../../../BENCHMARKS.md).

Post-0.1 audit: no `Arc`/`Rc`/`Mutex`/`RefCell`, no `unsafe`, no traits; `dyn Error` only at the application edge; `collect`/`clone` only during start-up. These were verified by search, not assumed.
