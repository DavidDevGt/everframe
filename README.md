# Everframe

> *More life per machine. More possibilities for everyone.*

Everframe is a 2D runtime and rendering engine written in Rust, designed so that more people can create and run interactive experiences on more devices: old computers, modest machines and low-power ARM platforms.

> **Technological progress should not turn working hardware into useless hardware.**

**Status:** foundational proposal (PRD v1.0, December 2, 2026) plus a first working prototype, **0.1 "The First Frame"** (unreleased, not tagged): a CPU software renderer, a fixed-timestep loop, a window and an interactive demo. Everything described as a "target" is a hypothesis to be validated.
**Name:** Everframe is a working name, pending legal and trademark validation.

## Principles

1. **CPU-first.** The software renderer is the foundational backend. A GPU is optional.
2. **Native Rust.** No thin layers over heavyweight engines.
3. **Offline-first.** No accounts, no telemetry, no remote services.
4. **Truly open source.** Code, decisions and limitations are public.
5. **Verifiable efficiency.** No number without hardware, version, configuration and scenario.
6. **Longevity.** Every dependency needs a technical justification.

Details in the [Social Contract](SOCIAL_CONTRACT.md) and the [PRD](docs/product/PRD.md).

## Components

| Component | Description | Status |
|---|---|---|
| **Runtime** | 2D execution: rendering, sprites, animation, input, audio, assets | Prototype 0.1 (no audio, no image-file loading) |
| **Bench** | Public, reproducible benchmarks | Prototype: `first-world --bench` ([BENCHMARKS.md](BENCHMARKS.md)) |
| **Studio** | Visual editor | Out of MVP scope |
| **Revival** | Community initiative around old hardware | Future |

## Platforms

Support is declared only when a build **and** a functional test exist. Today: Linux x86_64 is built and functionally tested (under a virtual X server); Linux ARM64 (Raspberry Pi Zero 2 W) is built, tested, benchmarked headless and functionally verified on a virtual display; a physical display has not been used. See [docs/compatibility/](docs/compatibility/README.md).

## Try it: "Everframe — The First World"

Requirements: Rust (stable, via `rust-toolchain.toml`), Linux with an X server (X11 or XWayland) and `libX11` at run time. No GPU is used. Details and cross-compiling: [docs/guides/building.md](docs/guides/building.md).

```sh
cargo run --release -p first-world                  # interactive demo
cargo run --release -p first-world -- --overlay     # with the diagnostics overlay
cargo run --release -p first-world -- --bench workload --res 2   # headless benchmark
cargo run --release -p first-world -- --bench workload --runs 5 --json   # machine-readable result
cargo run --release -p first-world -- --help
```

| Key | Action |
|---|---|
| A / D or ← / → | Move |
| Space (or W / ↑) | Jump |
| Mouse click | Spawn an animated burst (PNG spritesheet) at the cursor |
| F1 | Show / hide diagnostics |
| F2 | Cycle internal resolution: 320×180 → 640×360 → 960×540 |
| P | Pause |
| Esc | Quit |

### 0.2 "Real Hardware" (in progress)

Added on the working branch: PNG loading with limits and a shared, reference-counted `ImageStore`; mouse, resize, focus and close handling; JSON benchmark results with commit, peak RSS and allocation counters; compatibility matrix with distinct states. On a Raspberry Pi Zero 2 W (2026-12-03) the project builds natively, its 98 tests pass, the headless benchmark runs (about 743 / 223 / 17 FPS in baseline / workload / stress at 320x180, without presentation) and rendered images are bit-identical to x86_64. The windowed demo, mouse, resize and focus also pass on the Pi, **against a virtual display (Xvfb) only**; no physical display and no presentation cost measured yet. 0.2 stays open until that is decided; see [mvp.md](docs/product/mvp.md#everframe-runtime-02--real-hardware-in-progress).

### Implemented in 0.1

Own framebuffer (`0xAARRGGBB`, [ADR-0008](docs/architecture/decisions/0008-framebuffer-pixel-format.md)); software renderer with clear, rectangles, sprite blit, alpha blending, clipping, nearest-neighbour scaling (with horizontal flip), spritesheet regions, rotation and bitmap text; fixed-timestep loop (60 Hz) with clamped frame time; keyboard input; spritesheet animation; procedural original art; diagnostics overlay; three benchmark scenarios. Since 0.2-dev: 98 automated tests (plus an ignored micro-benchmark).

### Not implemented yet

Audio · gamepad (not available through `minifb`) · touch · image formats other than PNG · SIMD or multithreading (none was justified by a measurement) · dirty rectangles · render-command layer ([ADR-0007](docs/architecture/decisions/0007-render-commands.md)) · Windows/macOS/Android · the windowed demo on ARM64 hardware.

## Documentation

| Document | Contents |
|---|---|
| [docs/product/PRD.md](docs/product/PRD.md) | Full product requirements |
| [docs/product/requirements.md](docs/product/requirements.md) | Requirements with IDs |
| [docs/product/mvp.md](docs/product/mvp.md) | MVP 0.1.0 and 0.2 scope and acceptance |
| [docs/product/p1-evaluation-0.2.md](docs/product/p1-evaluation-0.2.md) | Which post-core features were deferred and why |
| [docs/product/roadmap.md](docs/product/roadmap.md) | Phases 0–5 |
| [docs/product/users.md](docs/product/users.md) | Users and use cases |
| [docs/product/risks.md](docs/product/risks.md) | Risks and mitigations |
| [docs/product/success-metrics.md](docs/product/success-metrics.md) | Success metrics |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Architecture summary |
| [docs/architecture/](docs/architecture/README.md) | Detailed architecture and ADRs |
| [BENCHMARKS.md](BENCHMARKS.md) | Benchmark methodology |
| [docs/performance/](docs/performance/README.md) | Budgets, scenarios, metrics |
| [docs/compatibility/](docs/compatibility/README.md) | Compatibility matrix |
| [docs/guides/](docs/guides/README.md) | Developer guides and planned API |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute |
| [GOVERNANCE.md](GOVERNANCE.md) | Governance and decision making |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |
| [CHANGELOG.md](CHANGELOG.md) | Change history |
| [GLOSSARY.md](GLOSSARY.md) | Glossary |

## Licenses

| Material | License |
|---|---|
| Runtime code | [MPL-2.0](LICENSES/MPL-2.0.txt) |
| Documentation | CC BY 4.0 |
| Original examples and assets | CC0 or CC BY 4.0 |
| Brand and logo | Separate trademark policy (pending) |

See [LICENSES/README.md](LICENSES/README.md).

## What Everframe is not

It does not compete with Unreal in 3D, does not replicate Godot's ecosystem and will not ship a mature visual editor from day one. Its space: **2D experiences on small, portable, efficient and fully open infrastructure.**

*Keep creating. Keep sharing. Keep it alive.*
