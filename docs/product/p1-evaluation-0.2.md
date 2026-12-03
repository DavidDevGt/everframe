# P1 feature evaluation for 0.2

Purpose: decide which post-core capabilities enter 0.2. Criteria, in order: need to build a simple game, mission impact (old / low-power hardware), implementation cost, maintenance cost, memory impact, performance impact, testability. Ratings are the author's judgement (*hypothesis*), not measurements; cost is relative (S/M/L).

| Candidate | Needed for a simple game? | Cost | Memory / perf impact | Decision for 0.2 | Reason |
|---|---|---|---|---|---|
| Tilemap data structure | Yes, soon (levels) | S–M | Small RAM; fewer per-tile draw loops | **Deferred to 0.3** | The demo composes tiles in code; a data format needs a file format decision (Tiled import vs own) that should follow real-hardware results |
| Gamepad | Often | M–L | None | **Deferred; blocked by backend** | `minifb` 0.28 has no gamepad API. Needs an evdev/other layer (new dependency, platform work) and hardware to test. Not faked |
| Audio | Often | L | Mixer buffers; extra dependency/device layer | **Deferred** | Unverifiable on the target device today; keep core small |
| Dirty rectangles | Only if profiling on the reference device shows full-frame cost matters | M | Could cut fill cost on static scenes | **Deferred until measured on ARM** | Baseline render is 0.066 ms/frame at 320x180 on the dev PC; no evidence yet on Cortex-A53 |
| Bilinear filtering | No (pixel art) | M | Slower than nearest | **Not planned** | Hurts the low-power goal without a game need |
| Interpolated rendering | Only for high refresh display | S–M | Small | **Deferred** | 60 Hz fixed step is adequate; add when a scene shows judder |
| Render-command layer (ADR-0007) | No | L | Extra indirection/allocation risk | **Not introduced** | The immediate API ([ADR-0009](../architecture/decisions/0009-immediate-drawing-and-crate-layout-0-1.md)) has no demonstrated shortcoming: 0 allocs/frame, no second backend exists. Revisit when a second backend or batching is justified by a measurement |
| Batching | No | M | Unknown | **Deferred** | No profile points at draw-call overhead |
| Alternative backend | No | L | — | **Not planned** | Software renderer is the reference (ADR-0002) |

What 0.2 includes instead is limited to the P0 gaps: external assets, mouse and window events, reproducible benchmarks and the physical-hardware run.
