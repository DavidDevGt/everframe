# Metrics

| Metric | Definition | Unit |
|---|---|---|
| Average FPS | Total frames / measurement duration | fps |
| Average frame time | Mean of each frame's total time | ms |
| 1% low | FPS equivalent of the 99th percentile frame time | fps |
| Simulation time | Time in simulation and animation steps per frame | ms |
| Render time | Command emission + backend execution + scaling/presentation | ms |
| Peak resident memory | Peak process RSS | MiB |
| Allocations per frame | Heap allocations per frame (steady state) | count |
| Dropped steps | Simulation steps skipped by the `max_steps_per_frame` limit | count |
| Binary size | `release` binary of the demo | KiB |
| Build time | From scratch, on identified hardware | s |
| Dependencies | Direct and transitive | count |
| Energy (optional) | Consumption during the scenario | W / Wh |

All are recorded with: CPU and architecture, resolution, backend and engine version.
