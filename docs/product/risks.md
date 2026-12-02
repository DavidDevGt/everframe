# Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| CPU rendering too slow for complex scenes | High | Realistic scenarios, profiles and documented limits |
| Hardware fragmentation | High | Compatibility matrix and per-architecture testing |
| Premature over-optimization | High | Measure first, optimize later |
| Dependencies that hinder ARM | High | Early prototypes and justified dependencies |
| Excessive scope | High | Protect the MVP and postpone Studio |
| Insufficient maintenance | High | Documentation, governance and contributions |
| Unrealistic expectations for old hardware | High | Per-device-class targets and honest testing |
| Graphics backend complexity | Medium | Keep it optional and separate |

## Strategic risk: building too large an engine

Everframe would fail if it tried to become a general-purpose engine from the start. Before implementing a feature, ask:

> Does this capability make the runtime more useful, more portable, more efficient or more accessible?

If not, it probably doesn't belong in the core.

## Additional risks to track

| Risk | Mitigation |
|---|---|
| Name conflict (trademark) | Legal validation before publication; the name is provisional |
| Single-person dependency | [Governance](../../GOVERNANCE.md): shared access, documented processes |
| Unsafe code in blending loops | Isolate, test against a scalar reference, review |
| Malformed assets | Strict validation and fuzzing |
| Cross-architecture floating-point differences | Document determinism guarantees; test both architectures |
| Metrics becoming goals | Do not optimize numbers for their own sake ([success metrics](success-metrics.md)) |
