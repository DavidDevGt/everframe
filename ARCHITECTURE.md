# Everframe Architecture

Summary. Details in [docs/architecture/](docs/architecture/README.md). Everything here is **proposed** and must be validated with prototypes (Phase 0).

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

## Proposed crates

| Crate | Responsibility |
|---|---|
| `everframe-core` | Loop, fixed timestep, lifecycle, simulation, animation |
| `everframe-math` | Vec2, 2D matrices, rectangles, color |
| `everframe-render` | Render commands and backend trait |
| `everframe-render-software` | CPU backend: framebuffer, blending, transforms, scaling |
| `everframe-platform` | Window, presentation, time, events |
| `everframe-input` | Unified input model |
| `everframe-audio` | Optional audio |
| `everframe-assets` | Loading, cache and validation of resources |
| `everframe-bench` | Benchmarks and metrics |

The final crate split is validated with prototypes: crates are not created for aesthetics.

## Detail documents

- [Overview](docs/architecture/README.md)
- [Game loop and timing](docs/architecture/game-loop.md)
- [Rendering pipeline](docs/architecture/rendering.md)
- [Memory management](docs/architecture/memory.md)
- [Assets](docs/architecture/assets.md)
- [Input and platform](docs/architecture/input-platform.md)
- [Dependencies](docs/architecture/dependencies.md)
- [ADRs](docs/architecture/decisions/README.md)
