# ADR-0003: MPL-2.0 for runtime code

- **Status:** Proposed
- **Date:** 2026-12-02

## Context
We want commercial and non-commercial use, games keeping their own license, and improvements to engine files staying open.

## Options considered
1. **MPL-2.0** — file-level copyleft, OSI-approved.
2. MIT/Apache-2.0 — maximum permissiveness; allows closed forks of the engine.
3. GPL/LGPL — stronger copyleft; friction with statically linked games (common in Rust).

## Decision
MPL-2.0 for code; CC BY 4.0 for documentation; CC0/CC BY 4.0 for examples and assets; separate trademark policy.

## Consequences
A game is not required to publish its code. Dependencies must be MPL-2.0-compatible. Requires SPDX headers and `cargo deny`.

## Validation
Legal review before publishing; license audit of dependencies and assets.
