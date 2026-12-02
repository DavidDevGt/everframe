# MVP: Everframe Runtime 0.1.0

The MVP is not a visual editor nor an engine with hundreds of features. It is a complete technical demonstration that Everframe's thesis works.

## Deliverable

A 2D runtime in Rust that can be built and run an interactive scene through software rendering on x86_64 and ARM64.

## Mandatory features

| ID | Feature | Acceptance criterion |
|---|---|---|
| MVP-001 | Window and lifecycle | Create, run and close an application |
| MVP-002 | Framebuffer | Create and present an image |
| MVP-003 | Sprites | Draw sprites with position and scale |
| MVP-004 | Transparency | Blend sprites correctly |
| MVP-005 | Input | Read keyboard and window events |
| MVP-006 | Animation | Play a spritesheet |
| MVP-007 | Timing | Run simulation with a fixed timestep |
| MVP-008 | Scaling | Show the internal resolution in different window sizes |
| MVP-009 | Assets | Load and reuse resources |
| MVP-010 | Diagnostics | Measure FPS, timings and memory |
| MVP-011 | Portability | Build and run on x86_64 and ARM64 |
| MVP-012 | Documentation | Build and run the examples following public instructions |

## Launch demo

A small interactive 2D world, not an empty benchmark: a real mini-game.

Must include:
- An animated character.
- A tile-based scene.
- Keyboard movement.
- Particles.
- Transparency.
- Music or sound effects if the audio backend is ready.
- Resolution switching.
- Toggleable performance indicators.

It must run in software mode without depending on a modern GPU.

## Completion criteria

The MVP is complete when it:

1. Builds from a clean environment following the documentation.
2. Runs the demo on x86_64.
3. Runs the demo on ARM64.
4. Uses the software backend.
5. Does not depend on a dedicated GPU.
6. Records reproducible metrics.
7. Includes automated tests for critical operations.
8. Has a public license and documentation.
9. Honestly declares verified platforms and limitations.

## Out of scope

Studio/editor, Legacy and Modern GPU backends, Windows and Android support, touch input, bilinear filtering and dirty rectangles (P1, as time allows), CLI tooling and project templates.

## Definition-of-done checklist

- [ ] All MVP-001…012 pass their acceptance criterion
- [ ] P0 requirements in [requirements.md](requirements.md) implemented
- [ ] CI green on x86_64 and ARM64
- [ ] Demo verified on at least one physical ARM64 device
- [ ] Bench results published with full hardware description
- [ ] [Compatibility matrix](../compatibility/README.md) updated
- [ ] CHANGELOG, license headers and dependency audit complete

## Implementation status of 0.1 (prototype, unreleased)

Honest status as of 2026-12-02. "Verified" means executed, not just compiled.

| ID | Status | Evidence / gap |
|---|---|---|
| MVP-001 | Done on x86_64 | Window opens, runs, closes on Esc (Xvfb run, exit code 0) |
| MVP-002 | Done | Own `Framebuffer`; presented through `minifb` |
| MVP-003 | Done | Sprites with position, integer/arbitrary scale, flip, rotation |
| MVP-004 | Done | Straight-alpha blending, exhaustive equivalence test |
| MVP-005 | Partial | Keyboard and window close only; no resize/focus events exposed |
| MVP-006 | Done | `Animator` + spritesheet (idle, walk, jump frames) |
| MVP-007 | Done | `FixedTimestep` 60 Hz, tested independent of frame rate |
| MVP-008 | Done | Internal 320×180 / 640×360 / 960×540 shown in a resizable window (aspect-preserving) |
| MVP-009 | **Not done** | Assets are generated procedurally; there is no file loading, cache or validation of external images |
| MVP-010 | Done | FPS, 1% low, frame/sim/render/present ms, sprites, framebuffer bytes, RSS (overlay and `--bench`) |
| MVP-011 | **Partial** | x86_64 built and run; ARM64 cross-compiled **but never executed** |
| MVP-012 | Partial | Build/run instructions written and followed by the author only; not tested from a clean environment by someone else |

Launch-demo gaps: no audio; the "tile-based scene" is ground and platforms composed from tiles, not a tilemap data format.
