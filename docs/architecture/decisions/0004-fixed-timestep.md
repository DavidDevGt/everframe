# ADR-0004: Fixed-timestep simulation decoupled from rendering

- **Status:** Proposed
- **Date:** 2026-12-02

## Decision
Simulation with a configurable fixed step and accumulator, visual interpolation, a `dt` cap and a maximum number of steps per frame. The simulation never reads the real clock. Details in [game-loop](../game-loop.md).

## Consequences
Reproducible determinism with seeds and recorded inputs; logic independent of FPS; cost: interpolation complexity and the need to keep previous state.

## Validation
Reproducibility tests (same seed/inputs → same state) and slow-machine tests (no spiral of death).
