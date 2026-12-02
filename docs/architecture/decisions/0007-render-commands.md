# ADR-0007: Render commands as the boundary between logic and backend

- **Status:** Proposed
- **Date:** 2026-12-02

## Context
We need to switch backends without rewriting logic (RND-015), batch work and test without a window.

## Decision
Logic emits commands into a reusable buffer; the backend sorts, groups and executes them. See [rendering](../rendering.md).

## Consequences
An intermediate layer (small, measurable cost); enables batching, alternative backends, headless tests and record/replay.

## Validation
Phase 0 prototype: measure the layer's cost and verify 0 allocations per frame.
