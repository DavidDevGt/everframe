# Targets and budgets

**These are hypotheses to validate, not promises or results** (PRD §9).

## MVP targets

| Metric | Initial target |
|---|---|
| Simulation | Configurable fixed timestep |
| Main loop | No avoidable per-frame allocations |
| Renderer | Functional without a dedicated GPU |
| Memory | Measurement and profiling available |
| Scaling | Configurable internal resolutions |
| Reproducibility | Benchmarks with recorded configuration |
| Portability | Working build on x86_64 and ARM64 |

## Numeric budgets

To be decided after the first real-hardware measurements (Phase 2). No figures are set without data. Once they exist they will be recorded here per hardware class and scenario:

| Class | Scenario | Resolution | Max frame (ms) | Max RSS (MiB) | Status |
|---|---|---|---|---|---|
| — | — | — | pending | pending | unmeasured |

## Reference frame budget (arithmetic, not measurement)

At 60 Hz the total budget is ≈ 16.7 ms; at 30 Hz, ≈ 33.3 ms. A 640×360 RGBA8 framebuffer is 921,600 B per frame, so a single clear plus its copy already moves ≈ 1.8 MB: hence the importance of avoiding buffer copies.
