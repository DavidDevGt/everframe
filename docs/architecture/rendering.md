# Rendering pipeline

Covers PRD §6.1 and §7.2. Status: proposal.

## Backends

| Backend | Priority | Description |
|---|---|---|
| **A — Software** | Mandatory | CPU, controlled framebuffer, no GPU or modern graphics APIs. Reference backend. |
| **B — Legacy GPU** | Optional, post-MVP | OpenGL when there is a real advantage on older platforms; based on detected capabilities. |
| **C — Modern GPU** | Future | Optional modern API; does not grow the base runtime if unused. |

## Stages

1. **Preparation**: logic emits `RenderCommand`s into a reusable buffer (no per-frame allocation).
2. **Sorting and batching**: compatible operations (same texture, same blend mode) are grouped while preserving layer order.
3. **Execution**: the backend draws into the internal framebuffer.
4. **Scaling and presentation**: internal resolution → window.

Separating preparation from execution is a design requirement: it enables batching, windowless tests and backend swapping.

## Minimum commands

| Command | Requirement |
|---|---|
| `Clear(color)` | RND-001 |
| `Sprite { texture, region, transform, tint, blend }` | RND-002/003/004/005 |
| `Rect / Line / Primitive` | RND-006 |
| `Text { font, string, pos }` (bitmap fonts) | RND-011 |
| `Tilemap { map, camera }` | RND-012 |
| `Particles { emitter }` | RND-013 |
| `SetClip(rect)` | RND-007 |

## Framebuffer

- Pixel format and alignment: see the open question in the [overview](README.md#open-questions).
- The internal framebuffer is independent of the window (typical resolutions: 320×180, 426×240, 640×360, 1280×720).
- A single reused buffer; no unnecessary copies between framebuffer and presentation.

## Alpha blending

- Choose between straight and premultiplied alpha (ADR pending). Premultiplied simplifies and speeds up blending.
- Fast paths: opaque pixels (direct copy), fully transparent (skip), unrotated sprites (contiguous rows).
- Tests compare against a scalar reference implementation.

## Transforms

2D position, scale and rotation. Unrotated or integer-scale cases use fast paths; the general case uses per-pixel inverse sampling.

## Window scaling

| Mode | Priority | Notes |
|---|---|---|
| Nearest-neighbor | P0 | Default; keeps pixels sharp |
| Bilinear | P1 | Optional; higher cost |
| Preserve aspect ratio | Configurable | Letterbox if needed; optional integer scaling |

## Dirty rectangles (P1)

Not assumed to always help. Enabled by profile and measurement: with scrolling or a moving camera nearly the whole frame changes and tracking cost may exceed the savings. Decided with data from [Everframe Bench](../../BENCHMARKS.md).

## Clipping

Every command respects the active clip region; clipping is resolved before the per-pixel inner loop.

## Renderer testing

- Exact-pixel tests for primitives, blending, clipping and scaling (small reference images).
- Property-based tests of invariants (never write outside the framebuffer, etc.).
- Same output on x86_64 and ARM64 for the software backend (or documented differences).
- Headless execution in CI with no window or GPU.
