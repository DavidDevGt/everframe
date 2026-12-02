# ADR-0002: Software renderer as the foundational backend

- **Status:** Accepted (non-negotiable)
- **Date:** 2026-12-02

## Context
The mission is that old or GPU-less hardware stays useful.

## Decision
The software (CPU, framebuffer) backend is mandatory, is the reference backend and the only one required for the MVP. GPUs are optional accelerators and may not become a core requirement or grow the base runtime.

## Consequences
Every runtime feature must have a path in the software backend. Performance is tuned with batching, fast paths and SIMD with fallback. Changing this ADR requires the fundamental process ([GOVERNANCE](../../../GOVERNANCE.md)).

## Validation
The MVP demo runs without a dedicated GPU on x86_64 and ARM64; headless CI.
