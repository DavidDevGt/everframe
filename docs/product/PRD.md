# EVERFRAME — Product Requirements Document (PRD)

**Version:** 1.0 · **Date:** December 2, 2026 · **Status:** Foundational proposal
**Category:** Open Source · Game Technology · Rust · 2D Runtime
**Name:** Everframe — working name, pending legal and trademark validation.
**Tagline:** *More life per machine. More possibilities for everyone.*

> Derived documents: [requirements](requirements.md) · [MVP](mvp.md) · [roadmap](roadmap.md) · [users](users.md) · [risks](risks.md) · [success metrics](success-metrics.md).

---

## 1. Product vision

### 1.1 The idea

Everframe is a 2D execution and rendering engine written in Rust, designed so that more people can create and run interactive experiences on more devices, including old equipment, modest computers and low-power ARM platforms.

> **Technological progress should not turn working hardware into useless hardware.**

The industry usually measures progress by graphical power, visual complexity and ever-higher hardware requirements. Everframe proposes another measure: how many experiences can we create, run and share with the resources that already exist.

We don't want an engine that needs a modern GPU to prove it works. We want one that can prove its value when no GPU is available.

Everframe will be:
- A high-performance 2D runtime.
- A lightweight alternative for projects that don't need giant engines.
- An educational tool for learning graphics programming and game development.
- An open platform for experimenting with old and ARM hardware.
- A community project that documents, shares and preserves technical knowledge.

### 1.2 The mission

Democratize the creation and execution of interactive software through open, efficient, accessible and durable technology.

A student with an old computer should be able to learn to make a game. A school should be able to reuse equipment that still works. A developer should be able to distribute a 2D experience without demanding cutting-edge hardware. A community should be able to study, modify and improve the tools it uses.

We do not promise that any device can run any game. We promise to work so that as many devices as possible stay useful.

### 1.3 The big bet

**Everframe does not optimize only for more FPS. It optimizes to widen access to digital creation.**

Performance, memory consumption, portability, battery life and ease of distribution are not secondary features. They are part of the product definition.

---

## 2. The problem

| Problem | Consequence | Everframe's response |
|---|---|---|
| Engines too big for small projects | More complexity and resource use | Modular, lightweight 2D runtime |
| Dependence on a modern GPU | Old equipment is excluded | CPU renderer as a foundational backend |
| High memory consumption | Fewer compatible devices | Memory budgets and explicit management |
| Unnecessary dependencies | Large distributions, complex maintenance | Minimal, justified dependencies |
| Software obsolescence | Working hardware stops being usable | Compatibility and efficiency as permanent goals |
| Closed or hard-to-modify tools | Less developer autonomy | Open code, documentation and formats |
| Unrepresentative benchmarks | Performance hard to compare | Public, reproducible scenarios |

### What we are not trying to solve

Everframe does not aim to replace every existing engine. It does not compete with Unreal Engine in 3D, replicate Godot's ecosystem, or offer a visual editor comparable to mature commercial tools from day one.

Its opportunity is a specific space: **2D experiences with small, portable, efficient and fully open infrastructure.**

---

## 3. Users and use cases

See [users.md](users.md). Summary: independent developers, students and educators, old-hardware and ARM communities, and tool developers. Scenarios: 2D platformer for PC and ARM; running a game on limited hardware; graphical apps without a full engine; educational experiences on Raspberry Pi; learning a 2D renderer by reading it; porting between architectures.

---

## 4. Non-negotiable principles

These are product and architecture constraints, not marketing statements.

1. **CPU-first.** Software rendering is a core capability. A GPU may accelerate work but is never required.
2. **Native Rust.** The core is implemented in Rust for memory safety, resource control, portability and performance. No superficial Rust layer over a heavyweight engine.
3. **Offline-first.** The runtime works without Internet. No mandatory accounts, remote servers or external services.
4. **Real Open Source.** Source code, development processes, technical decisions and limitations are public. The license allows studying, modifying and redistributing the software per its terms.
5. **Verifiable efficiency.** No "ultralight" or "compatible with any hardware" without measurements. Each performance claim has identified hardware, engine version, configuration, test scenario and reproducible results.
6. **Longevity.** Technical decisions consider maintenance, compatibility and future availability. No dependency is adopted just because it is popular.

---

## 5. Product scope

Four components.

### 5.1 Everframe Runtime
The heart of the project. Runs 2D interactive experiences. Includes rendering, sprites, animation, input, audio, resources, memory management, timing, resolution scaling and platform integration.

### 5.2 Everframe Bench
The public proof of our promises. Measures average FPS, 1% low, simulation time, render time, resident memory, allocations per frame, energy consumption when reliably measurable, and compatibility per architecture. Results must be reproducible from a documented configuration. See [BENCHMARKS.md](../../BENCHMARKS.md).

### 5.3 Everframe Studio
The future authoring experience: scene editor, entity inspector, preview, animation editor, asset manager, performance profiler. **Not part of the MVP.**

### 5.4 Everframe Revival
The mission brought to the real world: a community initiative to show that efficient software can extend the useful life of working equipment. Future activities: tests on old hardware, reuse guides, educational workshops, demos on modest machines, collaboration with communities and schools. It is not a promise to refurbish equipment at launch.

---

## 6. Functional requirements

Full list with IDs in [requirements.md](requirements.md).

### 6.1 2D renderer — P0
A framebuffer-based software renderer. Required: framebuffer management; sprites and spritesheets; transparency and alpha blending; 2D position, scale and rotation; rectangles and basic primitives; clipping and draw regions; internal-resolution scaling to the window; nearest-neighbor (P0) and optional bilinear (P1); bitmap-font text; tilemaps, particles and dirty rectangles (P1); backend switching without rewriting game logic (P1).

**Implementation philosophy.** Avoid unnecessary work: batching of compatible operations, predictable memory access, no buffer copies, minimal state changes, separation between command preparation and execution, resource reuse. No optimization is assumed beneficial on all platforms: dirty rectangles, for example, are enabled according to usage profile and measurements.

### 6.2 Animation — P0
Spritesheet animations; configurable speed; looping; one-shot; pause/resume; basic interpolation; frame events. Animation advance is decoupled from render rate.

### 6.3 Input — P0
Keyboard, mouse, gamepad where the platform allows, window events; touch as an expansion goal. Applications query a consistent input model regardless of physical device.

### 6.4 Audio — P1
Effects, music, volume control, pause/resume, basic channel mixing, audio resource loading. Audio can be disabled in builds that don't need it.

### 6.5 Resources and assets — P0
Load textures and spritesheets; reuse shared resources; explicit release; format validation; understandable errors; avoid duplicate loads of identical resources. Open, widely documented formats are prioritized.

### 6.6 Timing and simulation — P0
Fixed-timestep simulation decoupled from rendering: configurable frequency, time accumulator, visual interpolation when needed, delta-time control, deterministic behavior with seeds and reproducible conditions, protection against long system pauses. Game logic must not depend directly on how many FPS the device achieves.

### 6.7 Memory management — P0
Memory is a visible, controllable resource: usage measurement, buffer reuse, no unnecessary allocations in the run loop, pools for frequently used resources when justified, controlled release, configurable budgets, diagnostic tools. The engine must show where memory is consumed, not only how much.

---

## 7. Proposed technical architecture

Detail in [ARCHITECTURE.md](../../ARCHITECTURE.md) and [docs/architecture/](../architecture/README.md).

### 7.1 General architecture

```text
                    APPLICATION / GAME
                           |
                    EVERFRAME API
                           |
                  EVERFRAME RUNTIME
                           |
       +-------------------+-------------------+
       |                   |                   |
    Simulation          Resources            Input
       |                   |                   |
       +-------------------+-------------------+
                           |
                    RENDER COMMANDS
                           |
              +------------+------------+
              |            |            |
           Software     Legacy GPU    Modern GPU
           Renderer     Renderer      Renderer
              |            |            |
           CPU/RAM       OpenGL       Optional
                                      backend
```

The architecture allows adding backends without making them core requirements.

### 7.2 Rendering backends
- **A — Software (mandatory):** CPU rendering, controlled framebuffer, compatibility as priority, no dedicated GPU, no modern graphics APIs.
- **B — Legacy GPU (optional, post-MVP):** explores OpenGL when there is a real advantage on older platforms. Compatibility depends on detected and tested capabilities; all OpenGL implementations are not assumed equal.
- **C — Modern GPU (future):** may use a modern API through an optional implementation, without increasing base runtime size or requirements when unused.

### 7.3 Initial project structure

```text
everframe/
├── Cargo.toml
├── crates/
│   ├── everframe-core/
│   ├── everframe-render/
│   ├── everframe-render-software/
│   ├── everframe-platform/
│   ├── everframe-input/
│   ├── everframe-audio/
│   ├── everframe-assets/
│   ├── everframe-math/
│   └── everframe-bench/
├── examples/
│   ├── hello-world/
│   ├── sprite-animation/
│   ├── tilemap/
│   └── particles/
├── benchmarks/
├── docs/
│   ├── architecture/
│   ├── performance/
│   ├── compatibility/
│   └── contributing/
├── tests/
└── LICENSES/
```

The final crate split must be validated with prototypes. No independent modules are created for aesthetics if that adds complexity or overhead.

### 7.4 Dependencies
Each dependency needs a technical justification. Criteria: compatible license; reasonable maintenance; portability; acceptable size and complexity; builds on target architectures; replaceable if it stops being maintained. SDL2 is a candidate for the window, input and audio layer but must be evaluated against other options through a build, distribution and performance test. No complete engine is adopted as a foundational dependency. See [dependencies.md](../architecture/dependencies.md).

---

## 8. Target platforms and hardware

### 8.1 Initial platforms

| Platform | Architecture | Goal |
|---|---|---|
| Linux Desktop | x86_64 | Primary development platform |
| Linux ARM64 | AArch64 | Portability and low-power hardware |
| Raspberry Pi | ARM64 | Validation on limited resources |
| Windows | x86_64 | Later expansion |
| Android | ARM64 | Later expansion |

Support is declared only when a build and a functional test exist for that platform.

### 8.2 Hardware classes

| Class | Example | Goal |
|---|---|---|
| Very limited | Raspberry Pi Zero 2 W | Run small 2D scenes |
| Old | Core 2 Duo / similar | Keep simple 2D experiences alive |
| Modest | PC with integrated GPU | Run general 2D projects |
| Modern | Current PC | Use extra resources without requiring them |

Results from a modern computer are never a substitute for tests on limited hardware.

### 8.3 Internal resolutions
Configurable, e.g. 320×180, 426×240, 640×360, 1280×720. Scaling preserves aspect ratio when the project requests it. The engine imposes no single resolution.

---

## 9. Performance: measurable targets

Initial hypotheses to validate; not commercial promises or demonstrated results.

### 9.1 MVP targets
Configurable fixed timestep · main loop without avoidable per-frame allocations · renderer functional without a dedicated GPU · memory measurement and profiling · configurable internal resolutions · benchmarks with recorded configuration · working x86_64 and ARM64 builds.

### 9.2 Benchmark scenarios
Not only an empty screen. Three levels: **Baseline**, **Real workload**, **Stress test** (up to 10,000 sprites, up to 500 particles, 100 simultaneous animations, controlled memory budget). Limits are adjustable per hardware. See [scenarios](../performance/scenarios.md).

### 9.3 Required metrics
Average FPS, 1% low, average frame time, simulation time, render time, peak resident memory, allocations per frame, CPU and architecture, resolution, backend, engine version. Energy consumption is an additional metric when the device can measure it reliably.

### 9.4 Honesty rule
No performance figure is published without specifying hardware and scenario. 120 FPS on a modern computer does not demonstrate that Everframe is efficient on a Raspberry Pi.

---

## 10. Developer experience

### 10.1 Desired API
Understandable to a Rust developer. Conceptual example:

```rust
use everframe::prelude::*;

fn main() -> Result<()> {
    let mut app = App::new()
        .title("Everframe Demo")
        .resolution(640, 360)
        .renderer(Renderer::Software)
        .build()?;

    app.run(|frame| {
        frame.clear(Color::BLACK);

        frame.draw_sprite(
            "hero",
            Vec2::new(120.0, 90.0),
        );

        Ok(())
    })
}
```

This expresses the direction of the API; it is not an implemented interface nor a final design decision.

### 10.2 Expected experience
A developer should be able to: install the tools, create a minimal project, build it, run it offline, draw a sprite, read input, create an animation, query performance metrics, and distribute their application. The first working example must be small, understandable and easy to modify.

---

## 11. Non-functional requirements

| Area | Requirement |
|---|---|
| Security | Leverage Rust guarantees and minimize unsafe code |
| Portability | Support x86_64 and ARM64 |
| Privacy | No invasive telemetry or mandatory collection |
| Connectivity | The runtime works offline |
| Distribution | No accounts or remote services required |
| Maintainability | Documented architecture and automated tests |
| Interoperability | Open formats and documented APIs |
| Accessibility | Clear documentation and simple examples |
| Stability | Versioning and change policy |
| Reproducibility | Documented builds and benchmarks |

---

## 12. Security, privacy and trust

Everframe does not need to know who plays a game in order to run it. Therefore: no mandatory telemetry; no device data sent to external servers; no accounts; no external connections during normal execution; errors and diagnostics accessible locally; dependencies reviewed for security and license. Projects using Everframe may implement their own services, but they are not runtime requirements. See [SECURITY.md](../../SECURITY.md).

---

## 13. License and open source model

### 13.1 Recommended license
**MPL-2.0 for runtime code.** An OSI-approved license; allows use in commercial and non-commercial projects; lets games keep their own license; requires distributed modifications to covered files to remain available under MPL. It does not force publishing a game's full code merely for using the engine.

### 13.2 Other materials

| Material | Proposed license |
|---|---|
| Runtime code | MPL-2.0 |
| Documentation | CC BY 4.0 |
| Original examples and assets | CC0 or CC BY 4.0 |
| Brand and logo | Independent trademark policy |

Before publishing, all dependency licenses and asset rights will be reviewed.

### 13.3 Sustainability model
Everframe must not depend on selling the runtime to survive. Possible future sources: donations, sponsorships, grants, educational collaborations, support services, third-party-funded development. Funding may never become an artificial barrier to using the software.

---

## 14. Social Contract

Everframe adopts a charter of commitments. The ten points are in [SOCIAL_CONTRACT.md](../../SOCIAL_CONTRACT.md).

---

## 15. MVP

Summary in [mvp.md](mvp.md). The deliverable is **Everframe Runtime 0.1.0**: a Rust 2D runtime that builds and runs an interactive scene via software rendering on x86_64 and ARM64, with twelve mandatory features (MVP-001…012), a launch demo that is a small real 2D world (animated character, tile scene, keyboard movement, particles, transparency, optional audio, resolution switching, toggleable performance indicators) and nine completion criteria.

---

## 16. Roadmap

Phases 0–5; see [roadmap.md](roadmap.md). Outputs: Phase 0 — a CPU-drawn image in a window; Phase 1 — Runtime 0.1.0; Phase 2 — verifiable compatibility matrix; Phase 3 — Runtime 0.5.0; Phase 4 — Runtime 1.0.0; Phase 5 — Studio (subject to validation), education and Revival.

---

## 17. Success metrics

Technical, adoption and impact metrics; see [success-metrics.md](success-metrics.md). They must not become artificial targets that incentivize inflating numbers over improving the product.

---

## 18. Risks and mitigations

See [risks.md](risks.md). Strategic risk: building too large an engine. Before implementing a feature ask: *does this make the runtime more useful, more portable, more efficient or more accessible?* If not, it probably doesn't belong in the core.

---

## 19. Governance and contributions

Public processes for proposing features, discussing architectural changes, reporting vulnerabilities, reviewing code, accepting contributions, managing versions, publishing builds and documenting decisions. Recommended files: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `GOVERNANCE.md`, `ARCHITECTURE.md`, `BENCHMARKS.md`, `LICENSE`, `CHANGELOG.md`. Decisions affecting compatibility, license, privacy or fundamental principles require public justification.

---

## 20. Philosophical and normative references

Everframe does not seek to appropriate the history of free software. It is inspired by its principles and applies them to a concrete problem: technological accessibility and hardware longevity.

- **Open Source Initiative — Open Source Definition:** https://opensource.org/osd
- **Debian Social Contract:** https://www.debian.org/social_contract
- **GNU Manifesto and the four freedoms:** https://www.gnu.org/gnu/manifesto.html
- **UN Pact for the Future** (digital public goods and open technologies for inclusive development): https://www.un.org/pact-for-the-future/
- **UNCTAD — Digital Economy Report 2024** (environmental impacts of the digital economy, e-waste and device life cycles): https://unctad.org/publication/digital-economy-report-2024

These references are inspiration and context. They do not imply that Everframe is affiliated with, certified or endorsed by those organizations.

---

## 21. Decisions to close before implementation

| Decision | Initial proposal | Status |
|---|---|---|
| Name | Everframe | Pending validation |
| Language | Rust | Proposed |
| Main renderer | Software / CPU | Non-negotiable |
| GPU | Optional | Proposed |
| Initial architecture | x86_64 + ARM64 | Proposed |
| Code license | MPL-2.0 | Proposed |
| Window and input | SDL2 or other minimal layer | Requires benchmark |
| Visual editor | Out of MVP | Decided |
| Audio | Optional module | Proposed |
| Telemetry | Not mandatory | Non-negotiable |

---

## 22. Definition of success: the first proof of existence

Imagine two machines. A modern computer with a powerful GPU, and another that most would consider too old to create anything interesting. On both, the same small 2D world runs. On both, the character moves. On both, the animation plays. On both, one can experiment, learn and modify the code.

The experience need not be identical in performance. The architecture must adapt to available resources and communicate its limits. But no machine should be excluded by an arbitrary design decision. That will be the first moment Everframe has demonstrated its reason to exist.

---

## 23. Final statement

Everframe doesn't want to prove that old hardware can compete with modern hardware. It wants to prove it can still do valuable things.

We believe innovation is not only about replacing what came before. It is also about understanding it, improving it and finding new possibilities in what we already have.

We want to build tools that don't hide how they work. Software that doesn't depend on a permanent connection. Technology that can be studied, repaired and shared.

We want creating games, learning programming and building digital experiences to be a possibility wider than access to an expensive computer.

**We don't build technology so hardware ages faster. We build tools so people's possibilities last longer.**

### EVERFRAME

**Keep creating. Keep sharing. Keep it alive.**
