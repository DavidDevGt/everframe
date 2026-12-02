# ADR-0006: No telemetry or networking at runtime

- **Status:** Accepted (non-negotiable)
- **Date:** 2026-12-02

## Decision
The runtime collects no data, requires no accounts and opens no external connections during normal execution. Diagnostics and errors are local. Projects may add their own services; they are not part of the runtime.

## Consequences
No dependency that makes network calls without the game developer's explicit consent. CI verifies the core does not depend on networking crates. Changing this requires the fundamental process.
