# Everframe Architecture

Summary. Details in [docs/architecture/](docs/architecture/README.md). The overview diagram and key decisions below are **proposed**; the sections "Crates in 0.1" and "Actual data flow" describe what is implemented.

## Overview

```text
                    APPLICATION / GAME
                           |
                    EVERFRAME API
                           |
                  EVERFRAME RUNTIME
                           |
       +-------------------+-------------------+
       |                   |                   |
    Simulation          Resources            Input
       |                   |                   |
       +-------------------+-------------------+
                           |
                    RENDER COMMANDS
                           |
              +------------+------------+
              |            |            |
           Software     Legacy GPU    Modern GPU
           Renderer     Renderer      Renderer
              |            |            |
           CPU/RAM       OpenGL       Optional
                                      backend
```

## Key design decisions

1. **Simulation and rendering decoupled.** Fixed timestep with accumulator; rendering interpolates.
2. **Render commands.** Game logic emits commands; the backend executes them. Enables batching and backend swapping without touching the game (RND-015).
3. **The software backend is the reference.** It defines correct behavior; other backends are compared against it.
4. **Explicit memory.** Budgets, pools and buffer reuse; no avoidable per-frame allocations.
5. **Minimal core, optional extras.** Audio, GPU and tooling are enabled via Cargo features.
6. **Justified dependencies.** See [dependencies.md](docs/architecture/dependencies.md).

## Crates in 0.1 (implemented)

| Crate | Responsibility |
|---|---|
| `everframe-math` | `Vec2`, integer `Rect` (overflow-safe intersection) |
| `everframe-render` | `Framebuffer`, `Sprite`, `Spritesheet`, `BitmapFont` and the `SoftwareRenderer` (all draw operations). Safe Rust, no window dependency |
| `everframe-core` | `FixedTimestep`, `Input` (latched key edges), `Mouse`, `WindowTracker`/`WindowEvents`, `FrameStats` (ring buffer, 1% low), seeded `Rng`, `SystemInfo` / RSS / peak RSS |
| `everframe-assets` | PNG decoding with limits (`png` crate, [ADR-0010](docs/architecture/decisions/0010-png-decoding-with-png-crate.md)), `ImageStore` (shared, reference-counted handles), procedural sprite art, `Animator` / `Clip` (integer-nanosecond, deterministic) |
| `everframe-platform` | Window, keyboard/mouse/size/focus polling and framebuffer presentation via `minifb` ([ADR-0005](docs/architecture/decisions/0005-platform-layer.md)) |
| `examples/first-world` | Demo and benchmark harness, split by responsibility: `cli` (arguments), `demo` (interactive loop), `bench` (headless runner), `report` (result record, text and JSON), `playground` (PNG-based cursor and click bursts), `scene` (world simulation + one small method per render layer), `overlay` (F1 diagnostics) |

Not created (see [ADR-0009](docs/architecture/decisions/0009-immediate-drawing-and-crate-layout-0-1.md)): `everframe-render-software` (merged into `everframe-render`), `everframe-input`, `everframe-bench`, `everframe-audio`.

## Actual data flow (0.1)

```text
 per frame (first-world, windowed)
   Window::poll ──► Input + Mouse (held + latched edges) + WindowEvents (resize / focus / close)
   FixedTimestep.advance(real frame time) ──► n steps   (clamped to 250 ms, max 8 steps)
   n × World::step(controls, 1/60 s)         simulation: never reads a clock, seeded RNG
   render(world) ──► SoftwareRenderer ──► Framebuffer (u32 0xAARRGGBB, owned by us)
   [overlay] ──► same framebuffer
   Window::present(&framebuffer)             no pixel conversion; minifb scales to the window on the CPU
   sleep to 60 FPS (unless --uncapped), FrameStats.record(frame, sim, render)
```

Rendering is **not** interpolated between simulation steps in 0.1 (no step-fraction is exposed; add one when a scene needs it). The picture is drawn in virtual 320×180 coordinates and multiplied by an integer scale (1×, 2×, 3×) at draw time, so the internal resolution changes CPU cost, not the content.

## Dependency direction

```text
everframe-core          (no dependencies)
everframe-math          (no dependencies)
everframe-render   ──►  math
everframe-assets   ──►  math, render
everframe-platform ──►  core, render, minifb
first-world        ──►  all of the above (+ optional dhat behind `alloc-stats`)
```

No cycles, and no library crate depends on `everframe-platform`, so the renderer, simulation, assets and timing are testable without a window. There are **no traits** in 0.1: with one renderer and one window backend a trait would have a single implementation ([ADR-0009](docs/architecture/decisions/0009-immediate-drawing-and-crate-layout-0-1.md)). The abstraction boundary (render commands / backend trait, platform trait) is deferred until a second implementation exists.

Single sources of truth: pixel layout and blending in `everframe-render/src/color.rs`; per-pixel bounds check `pixel_index` and clipped row iterator `Framebuffer::rows_mut` used by every draw path; step length `step_nanos_for`; key mapping `everframe-platform::native` (exhaustive `match`).

## Memory (0.1)

- Framebuffer: `width × height × 4` bytes (225 KiB at 320×180, 900 KiB at 640×360, 2025 KiB at 960×540).
- Particle storage is reserved once at world creation and never grows; removal uses `swap_remove`.
- Overlay text goes through one reused `String`.
- Allocation-free frames are **measured**, not assumed: `first-world --features alloc-stats` counts heap blocks with `dhat` (see [BENCHMARKS.md](BENCHMARKS.md)): 0 per frame in the headless benchmarks and in the windowed demo; with the F1 overlay visible the only allocations are the once-per-second `/proc` read for RSS. Process memory is reported as RSS from `/proc/self/status`, which includes shared libraries.

## `unsafe`

None. All crates build with `#![forbid(unsafe_code)]`. Out-of-bounds drawing is prevented by clipping plus checked slice access, and exercised by randomized tests.

## Detail documents

- [Overview](docs/architecture/README.md)
- [Game loop and timing](docs/architecture/game-loop.md)
- [Rendering pipeline](docs/architecture/rendering.md)
- [Memory management](docs/architecture/memory.md)
- [Assets](docs/architecture/assets.md)
- [Input and platform](docs/architecture/input-platform.md)
- [Dependencies](docs/architecture/dependencies.md)
- [ADRs](docs/architecture/decisions/README.md)
