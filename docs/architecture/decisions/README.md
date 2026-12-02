# Architecture Decision Records (ADR)

Every relevant technical decision is recorded as a numbered ADR, immutable once accepted (replaced by another ADR that marks it *Superseded*). Use the [template](template.md).

| ADR | Title | Status |
|---|---|---|
| [0001](0001-rust-as-language.md) | Rust as the core language | Proposed |
| [0002](0002-software-renderer-first.md) | Software renderer as the foundational backend | Accepted (non-negotiable) |
| [0003](0003-mpl-2-license.md) | MPL-2.0 for runtime code | Proposed |
| [0004](0004-fixed-timestep.md) | Fixed-timestep simulation decoupled from rendering | Proposed |
| [0005](0005-platform-layer.md) | Window, input and audio layer | Proposed (provisional: `minifb` for 0.1; SDL2 comparison pending) |
| [0006](0006-no-telemetry.md) | No telemetry or networking at runtime | Accepted (non-negotiable) |
| [0007](0007-render-commands.md) | Render commands as the boundary between logic and backend | Proposed |
| [0008](0008-framebuffer-pixel-format.md) | Framebuffer pixel format is `0xAARRGGBB` in a `u32` | Proposed (implemented in 0.1) |
| [0009](0009-immediate-drawing-and-crate-layout-0-1.md) | Immediate drawing API and a smaller crate layout for 0.1 | Proposed (implemented in 0.1) |

| [0010](0010-png-decoding-with-png-crate.md) | PNG decoding with the `png` crate | Proposed (implemented in 0.2-dev) |

Statuses: Proposed · Pending · Accepted · Rejected · Superseded.
