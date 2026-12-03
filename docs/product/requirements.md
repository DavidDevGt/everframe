# Requirements

Priorities: **P0** mandatory for the MVP · **P1** important, post-MVP or when ready · Expansion: future. Source: [PRD](PRD.md).

## Renderer (PRD §6.1)

| ID | Requirement | Priority |
|---|---|---|
| RND-001 | Create and manage a framebuffer | P0 |
| RND-002 | Draw sprites | P0 |
| RND-003 | Render spritesheets | P0 |
| RND-004 | Apply transparency and alpha blending | P0 |
| RND-005 | Apply 2D position, scale and rotation | P0 |
| RND-006 | Render rectangles and basic primitives | P0 |
| RND-007 | Apply clipping and draw regions | P0 |
| RND-008 | Scale internal resolution to the window | P0 |
| RND-009 | Support nearest-neighbor | P0 |
| RND-010 | Support optional bilinear filtering | P1 |
| RND-011 | Render text using bitmap fonts | P0 |
| RND-012 | Render tilemaps | P1 |
| RND-013 | Support particles | P1 |
| RND-014 | Implement dirty rectangles when beneficial | P1 |
| RND-015 | Allow switching backend without rewriting game logic | P1 |

## Animation (PRD §6.2) — P0

| ID | Requirement |
|---|---|
| ANI-001 | Spritesheet animations |
| ANI-002 | Configurable speed |
| ANI-003 | Looping playback |
| ANI-004 | One-shot animations |
| ANI-005 | Pause and resume |
| ANI-006 | Basic interpolation |
| ANI-007 | Events attached to frames |
| ANI-008 | Animation advance decoupled from render rate |

## Input (PRD §6.3)

| ID | Requirement | Priority |
|---|---|---|
| INP-001 | Keyboard | P0 |
| INP-002 | Mouse | P0 |
| INP-003 | Gamepad where the platform allows | P0 |
| INP-004 | Window events | P0 |
| INP-005 | Consistent input model across devices | P0 |
| INP-006 | Touch input | Expansion |

Status of 0.2-dev (honest): INP-001 done · INP-002 done (position + 3 buttons; no wheel) · INP-003 **not available** (`minifb` has no gamepad API; documented, not faked) · INP-004 done (close, resize, focus; polled) · INP-005 done for keyboard + mouse · INP-006 not started. Verified on a virtual display only.

## Audio (PRD §6.4) — P1

| ID | Requirement |
|---|---|
| AUD-001 | Sound effects playback |
| AUD-002 | Music |
| AUD-003 | Volume control |
| AUD-004 | Pause and resume |
| AUD-005 | Basic channel mixing |
| AUD-006 | Audio resource loading |
| AUD-007 | Audio can be disabled at compile time |

## Assets (PRD §6.5) — P0

| ID | Requirement |
|---|---|
| AST-001 | Load textures and spritesheets |
| AST-002 | Reuse shared resources |
| AST-003 | Explicit release of resources |
| AST-004 | Format validation |
| AST-005 | Understandable error reporting |
| AST-006 | Avoid duplicate loads of identical resources |
| AST-007 | Prefer open, widely documented formats |

Status of 0.2-dev: AST-001 done for images (PNG) and regular-grid spritesheets (no descriptor file yet) · AST-002/006 done (`ImageStore` dedupes by canonical path) · AST-003 done (reference-counted `release`) · AST-004/005 done (typed `AssetError`, limits) · AST-007 PNG. Not done: archive packaging, audio assets.

## Timing and simulation (PRD §6.6) — P0

| ID | Requirement |
|---|---|
| SIM-001 | Fixed timestep, decoupled from rendering |
| SIM-002 | Configurable simulation frequency |
| SIM-003 | Time accumulator |
| SIM-004 | Visual interpolation when needed |
| SIM-005 | Delta time control |
| SIM-006 | Deterministic behavior with seeds and reproducible conditions |
| SIM-007 | Protection against long system pauses |

## Memory (PRD §6.7) — P0

| ID | Requirement |
|---|---|
| MEM-001 | Memory usage measurement |
| MEM-002 | Buffer reuse |
| MEM-003 | No unnecessary allocations in the run loop |
| MEM-004 | Pools for frequently used resources when justified |
| MEM-005 | Controlled release of resources |
| MEM-006 | Configurable budgets |
| MEM-007 | Diagnostic tools showing where memory is used |

## Non-functional (PRD §11)

| ID | Area | Requirement |
|---|---|---|
| NFR-001 | Security | Leverage Rust guarantees; minimize `unsafe` |
| NFR-002 | Portability | Support x86_64 and ARM64 |
| NFR-003 | Privacy | No invasive telemetry or mandatory collection |
| NFR-004 | Connectivity | The runtime works offline |
| NFR-005 | Distribution | No accounts or remote services required |
| NFR-006 | Maintainability | Documented architecture and automated tests |
| NFR-007 | Interoperability | Open formats and documented APIs |
| NFR-008 | Accessibility | Clear documentation and simple examples |
| NFR-009 | Stability | Versioning and change policy |
| NFR-010 | Reproducibility | Documented builds and benchmarks |

## Resolutions (PRD §8.3)

The runtime must allow configuring internal resolutions such as 320×180, 426×240, 640×360 and 1280×720, preserving aspect ratio when requested. No single resolution is imposed.
