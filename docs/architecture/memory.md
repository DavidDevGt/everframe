# Memory management

Covers PRD §6.7. Status: proposal. Memory is a visible, controllable resource.

## Principles

1. **Zero avoidable allocations per frame** in the run loop.
2. **Reuse buffers** (framebuffer, command buffer, temporary lists).
3. **Pools** only where measurements justify them.
4. **Configurable budgets** per category.
5. **Show where, not just how much.**

## Budget categories

| Category | Examples |
|---|---|
| `framebuffer` | Internal buffer, presentation buffers |
| `textures` | Decoded textures and spritesheets |
| `audio` | Loaded effects and music |
| `commands` | Render command buffers |
| `simulation` | Entity state, animations, particles |
| `scratch` | Reused temporary memory |

## Instrumentation

- Per-category counters (current bytes, peak, allocation count).
- **Allocations-per-frame** counter (must be 0 in steady state; reported by Bench).
- Optional instrumented global allocator behind a diagnostics feature.
- Process resident memory (RSS) read from the OS for benchmarks.

## Behavior when exceeding a budget

Configurable: `Warn` (log), `Fail` (understandable error on load) or `Evict` (free unused resources, only with an explicit policy). Default during development: `Warn`.

## Release

Resources are released explicitly (handles) or by reference counting. Never implicitly in the middle of a frame.

## Diagnostics

The memory report must be displayable on screen (overlay), dumpable to a file and comparable across versions.

## Hypotheses to validate

- A 640×360 RGBA8 framebuffer is ≈ 0.9 MiB (640·360·4 = 921,600 B). At 1280×720: ≈ 3.5 MiB.
- Decoded textures will dominate consumption; evaluate compressed or indexed (palette) in-memory formats for very limited hardware.
