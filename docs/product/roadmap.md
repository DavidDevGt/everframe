# Roadmap

## Phase 0 — Foundations
**Goal:** prove the architecture is viable.
Deliverables: repository, license, Social Contract, architecture decisions, initial benchmark, framebuffer prototype.
**Exit:** an image drawn by the CPU in a window.

## Phase 1 — Minimal runtime
**Goal:** build the functional core.
Deliverables: software renderer, sprites, transparency, input, fixed timestep, resources, scaling, interactive demo.
**Exit:** Everframe Runtime 0.1.0.

## Phase 2 — Real hardware
**Goal:** demonstrate compatibility beyond the development machine.
Deliverables: x86_64 build, ARM64 build, Raspberry Pi tests, memory profiling, public benchmarks, documented limitations.
**Exit:** a verifiable compatibility matrix.

*Status (2026-12-02):* Runtime 0.2 "Real Hardware" is **in progress**; scope and acceptance in [mvp.md](mvp.md#everframe-runtime-02--real-hardware-in-progress), candidate features in [p1-evaluation-0.2.md](p1-evaluation-0.2.md). Software side done on x86_64; on a Raspberry Pi Zero 2 W the build, tests and headless benchmark ran (2026-12-03), the windowed demo passed on the device against a virtual display; a physical display and presentation cost are pending.

## Phase 3 — Performance and maturity
**Goal:** optimize based on data.
Deliverables: batching, compositing optimization, memory profiles, extended benchmarks, scaling improvements, optional graphics backend if measurements justify it.
**Exit:** Everframe Runtime 0.5.0.

## Phase 4 — Ecosystem
**Goal:** make creating projects easier.
Deliverables: CLI tools, project templates, more examples, advanced documentation, developer-tool integration.
**Exit:** Everframe Runtime 1.0.0.

## Phase 5 — Community and education
**Goal:** extend impact beyond code.
Deliverables: Everframe Studio (subject to validation), educational material, hardware reuse guides, the Everframe Revival program, community collaborations.

## Before Phase 0: decisions to close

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
