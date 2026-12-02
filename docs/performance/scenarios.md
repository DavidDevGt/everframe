# Benchmark scenarios

Numbers are adjustable upper limits; on limited hardware they are reduced and documented.

## Level 1 — Baseline

| ID | Description |
|---|---|
| L1-clear | `clear` + presentation only (measures scaling/presentation cost) |
| L1-static | Background + N static sprites |
| L1-animated | Spritesheet-animated sprites |
| L1-input | Input + basic simulation |

## Level 2 — Real workload

| ID | Description |
|---|---|
| L2-sprites | Hundreds/thousands of sprites with transparency and transforms |
| L2-tilemap | Tilemap with camera scrolling |
| L2-particles | Particles with alpha |
| L2-scene-switch | Scene changes (asset load/release) |
| L2-demo | The MVP demo in benchmark mode (recorded input) |

## Level 3 — Stress

| ID | Limit |
|---|---|
| L3-sprites | Up to 10,000 sprites |
| L3-particles | Up to 500 particles |
| L3-animations | 100 simultaneous animations |
| L3-memory | Controlled memory budget; verifies behavior when exceeded |

## Variables

Internal resolution (320×180, 426×240, 640×360, 1280×720), scaling mode, entity count, dirty rectangles on/off.

## Hardware classes

| Class | Example | Goal |
|---|---|---|
| Very limited | Raspberry Pi Zero 2 W | Small 2D scenes |
| Old | Core 2 Duo or similar | Simple 2D experiences |
| Modest | PC with integrated GPU | General 2D projects |
| Modern | Current PC | Use extra resources without requiring them |

Each scenario defines, per class, the recommended size and acceptable threshold (to be set after the first measurements).
