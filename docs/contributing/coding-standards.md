# Coding standards

## Language
- Stable Rust; MSRV documented and tested in CI.
- `#![forbid(unsafe_code)]` in every crate that doesn't need `unsafe`.

## `unsafe`
Allowed only for measured performance or required FFI. Keep it in small modules; each block needs `// SAFETY:` explaining invariants; each use needs review and a test (preferably also under Miri).

## Performance
- No allocations in the per-frame path; reuse buffers.
- Measure before optimizing; attach data to perf PRs.
- Provide a scalar fallback for every SIMD path; verify equivalence.
- Don't assume an optimization helps on every platform.

## API and errors
- Small public surface; document every public item.
- Typed errors with actionable messages; no `unwrap()`/`expect()` in library code outside tests and proven invariants.
- No panics for bad user input (assets, configuration).

## Dependencies
Follow the [dependency policy](../architecture/dependencies.md).

## Style
`rustfmt` defaults; `clippy` clean. SPDX header in every file. Names in English; comments explain *why*.
