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

## Everframe Runtime 0.2 — Real Hardware (in progress)

**Goal:** show that Everframe builds, runs and is measured on real, resource-limited hardware, and close the gaps that prevent using it as infrastructure (external assets, mouse and window events, machine-readable benchmarks).

### In scope
| ID | Item | Status (2026-12-02) |
|---|---|---|
| R02-1 | PNG loading with limits, typed errors, shared/reference-counted `ImageStore` ([ADR-0010](../architecture/decisions/0010-png-decoding-with-png-crate.md)) | Implemented, 10 integration tests |
| R02-2 | Mouse (position in framebuffer pixels, 3 buttons), window size/focus/close events, focus policy | Implemented; verified on a virtual display (Xvfb) only |
| R02-3 | Benchmark result as JSON (`schema` 1) with commit, CPU, peak RSS, alloc blocks/bytes, timer overhead; `--runs N`; `scripts/bench-protocol.sh` | Implemented; x86_64 measured |
| R02-4 | `first-world` exercises external PNG assets, spritesheet animation, mouse, window events, scaling, diagnostics, offline | Implemented |
| R02-5 | Compatibility matrix with distinct states | Done |
| R02-6 | Run the demo and the benchmark protocol on a physical ARM64 device (Raspberry Pi Zero 2 W) | **Partly done (2026-12-03):** native build, 98 tests, benchmark protocol (headless) and renderer output hashes equal to x86_64. Windowed demo, mouse, resize and focus verified on the device **on a virtual display** (Xvfb + openbox, 5/5). **Pending:** a physical display and the presentation cost |

### Out of scope (see [P1 evaluation](p1-evaluation-0.2.md))
Audio, gamepad, tilemap data structure, bilinear filtering, dirty rectangles, interpolation, render commands (ADR-0007), batching, alternative backends, SIMD/threads.

### Acceptance criteria for calling 0.2 done
1. R02-1…R02-5 implemented with tests, `fmt`/`clippy -D warnings`/`test`/`deny`/`machete` clean.
2. No regression versus the 0.1 baseline in the three scenarios on x86_64 (**met** in this working tree: see BENCHMARKS.md).
3. Demo run and functionally verified on at least one **physical ARM64** device, and the benchmark protocol (3 scenarios x 5 runs) filed with `environment.txt`. **Met on a virtual display:** protocol run and results recorded (raw JSON archived in `docs/performance/results/`); demo window, input and events verified on the Pi against Xvfb. **Not met on a physical display.**
4. Compatibility matrix updated from that evidence. **Met** for what was run (virtual display, not a physical one).

**0.2 is nearly complete.** Measured on the Pi (Xvfb): the demo's default settings run about 31 FPS, while `--res 1 --window-size 640x360` runs about 101 FPS; the defaults are not suited to this device and are documented, not changed. One caveat to decide: whether the virtual-display result is accepted for criterion 3, or a physical display run is required. Also measured on the Pi: presentation cost (Xvfb) and 0 allocations per frame (`alloc-stats`, workload). Still open: a physical display.

## Implementation status of 0.1 (prototype, unreleased)

Honest status as of 2026-12-02. "Verified" means executed, not just compiled.

| ID | Status | Evidence / gap |
|---|---|---|
| MVP-001 | Done on x86_64 | Window opens, runs, closes on Esc (Xvfb run, exit code 0) |
| MVP-002 | Done | Own `Framebuffer`; presented through `minifb` |
| MVP-003 | Done | Sprites with position, integer/arbitrary scale, flip, rotation |
| MVP-004 | Done | Straight-alpha blending, exhaustive equivalence test |
| MVP-005 | Done in 0.2-dev (virtual display) | Keyboard, mouse, resize, focus and close; Xvfb-verified, not on a physical session |
| MVP-006 | Done | `Animator` + spritesheet (idle, walk, jump frames) |
| MVP-007 | Done | `FixedTimestep` 60 Hz, tested independent of frame rate |
| MVP-008 | Done | Internal 320×180 / 640×360 / 960×540 shown in a resizable window (aspect-preserving) |
| MVP-009 | Done in 0.2-dev | PNG files load through `ImageStore` with limits, validation, sharing and release; ARM execution pending |
| MVP-010 | Done | FPS, 1% low, frame/sim/render/present ms, sprites, framebuffer bytes, RSS (overlay and `--bench`) |
| MVP-011 | **Mostly done** | x86_64 and ARM64 (Raspberry Pi Zero 2 W) built, tested and benchmarked headless; windowed demo verified on ARM64 against a virtual display; not on a physical display |
| MVP-012 | Partial | Build/run instructions written and followed by the author only; not tested from a clean environment by someone else |

Launch-demo gaps (still true): no audio; the "tile-based scene" is ground and platforms composed from tiles, not a tilemap data format.
