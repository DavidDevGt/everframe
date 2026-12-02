# Testing

| Layer | Approach |
|---|---|
| Math / simulation | Unit and property-based tests; determinism tests (same seed + inputs → same state) |
| Renderer | Exact-pixel tests against small reference images; scalar reference for blending; clipping and bounds properties |
| Assets | Valid and malformed fixtures; size/overflow limits; fuzzing |
| Timing | Fake clock: pauses, slow frames, step cap |
| Platform | Headless tests via traits; manual checklist on real windows |
| Benchmarks | Smoke mode in CI; official numbers only from identified hardware |

## CI (proposed)
Format, clippy, tests, `cargo deny`, `cargo audit` on x86_64 and ARM64 runners; documentation build; license headers.

Implemented so far (*proposed*, not yet run on a real runner; see [development setup](development-setup.md#ci)): fmt, clippy, test, `cargo deny` and the docs check. Still *pending*: `cargo audit`, license-header check, smoke benchmarks and the ARM64 runner on Gitea.

## Real hardware
Run the demo and Bench on physical devices before each release and update the [compatibility matrix](../compatibility/README.md).
