# Architecture: overview

Status: **proposal**. Summary in [ARCHITECTURE.md](../../ARCHITECTURE.md).

## Layers

| Layer | Contents | Depends on |
|---|---|---|
| API | Public developer interface (`App`, `Frame`, `prelude`) | Runtime |
| Runtime | Loop, simulation, animation, resource management, metrics | Math, Input, Assets, Render |
| Render | Render commands + backend trait | Math |
| Backends | Software (mandatory), Legacy GPU, Modern GPU (optional) | Render |
| Platform | Window, events, time, presentation, audio | OS / chosen layer |

Rule: dependencies point downward. No GPU backend may be a core requirement, and the core must not depend on the concrete platform layer (accessed via traits).

## Frame flow

1. **Platform** collects events → **Input** updates its state.
2. **Runtime** accumulates elapsed time and runs N fixed simulation steps (capped).
3. **Simulation and animation** update state.
4. The interpolation factor `alpha` is computed and **render commands** are emitted into the reused frame buffer.
5. The **backend** sorts/groups and executes the commands on the internal framebuffer.
6. The result is **scaled** to the window (nearest or bilinear) and presented.
7. Frame **metrics** are recorded.

## Traceable design requirements

| Requirement | How the architecture covers it |
|---|---|
| RND-015 switch backend without rewriting logic | Render commands + backend trait |
| PRD 6.6 determinism | Fixed timestep, explicitly seeded RNG, simulation never reads the clock |
| PRD 6.7 visible memory | Instrumented allocator, budgets, per-category report |
| PRD 4.3 offline | No networking in the runtime; no network features in the core |
| PRD 6.4 optional audio | Separate crate and feature |

## Backend trait (conceptual sketch)

```rust
// Conceptual. Not a final API.
pub trait RenderBackend {
    fn begin_frame(&mut self, target: &mut FrameTarget);
    fn execute(&mut self, commands: &CommandBuffer, assets: &AssetStore);
    fn present(&mut self, scale: ScaleMode) -> Result<()>;
    fn capabilities(&self) -> Capabilities;
}
```

## Open questions

Resolved through prototypes and [ADRs](decisions/README.md):

- Window/input/audio layer (SDL2 or other).
- Internal pixel format (RGBA8888 vs. BGRA, alignment).
- Asset handle representation (generational indices).
- SIMD strategy (portable vs. architecture-specific) and its fallbacks.
- Use of `unsafe` in inner blending loops.
- One or several crates for platform/input/audio?
