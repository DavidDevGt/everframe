# ADR-0005: Window, input and audio layer

- **Status:** Pending benchmark
- **Date:** 2026-12-02

## Context
SDL2 is the initial candidate; pure-Rust alternatives and in-house layers exist. See the comparison in [input-platform](../input-platform.md).

## Decision
**Not decided.** A build, distribution and performance test (Phase 0) will be run with at least SDL2 and one Rust alternative.

## Decision criteria
Builds on x86_64/ARM64/Raspberry Pi; binary size and dependencies; presentation latency; gamepad and audio; license; maintenance; support on older distributions; replaceability (the core only sees traits).

## Validation
A "window + framebuffer + events" prototype per candidate; results published in [docs/performance/](../../performance/README.md).
