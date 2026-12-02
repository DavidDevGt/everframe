# ADR-0001: Rust as the core language

- **Status:** Proposed
- **Date:** 2026-12-02

## Context
We need memory safety, resource control, predictable performance and x86_64/ARM64 portability without a garbage collector.

## Options considered
1. **Rust** — memory safety, no GC, good cross-platform support; learning curve, compile times.
2. C/C++ — control and ecosystem; no memory guarantees, larger error surface.
3. A garbage-collected language — productivity; pauses and memory use on limited hardware.

## Decision
Native Rust core. No thin Rust layer over a heavyweight engine. `unsafe` is minimized and isolated.

## Consequences
We gain the language's guarantees; we accept longer compile times on modest hardware (measure and document). Defines MSRV and toolchain policy.

## Validation
Build on x86_64 and ARM64 from a clean environment (Phase 0); measure compile time on a Raspberry Pi.
