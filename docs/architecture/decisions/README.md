# Architecture Decision Records (ADR)

Every relevant technical decision is recorded as a numbered ADR, immutable once accepted (replaced by another ADR that marks it *Superseded*). Use the [template](template.md).

| ADR | Title | Status |
|---|---|---|
| [0001](0001-rust-as-language.md) | Rust as the core language | Proposed |
| [0002](0002-software-renderer-first.md) | Software renderer as the foundational backend | Accepted (non-negotiable) |
| [0003](0003-mpl-2-license.md) | MPL-2.0 for runtime code | Proposed |
| [0004](0004-fixed-timestep.md) | Fixed-timestep simulation decoupled from rendering | Proposed |
| [0005](0005-platform-layer.md) | Window, input and audio layer | Pending benchmark |
| [0006](0006-no-telemetry.md) | No telemetry or networking at runtime | Accepted (non-negotiable) |
| [0007](0007-render-commands.md) | Render commands as the boundary between logic and backend | Proposed |

Statuses: Proposed · Pending · Accepted · Rejected · Superseded.
