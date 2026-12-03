# ADR-0010: PNG decoding with the `png` crate

- **Status:** Proposed (implemented in 0.2-dev)
- **Date:** 2026-12-02
- **Deciders:** project owner <TBD: confirm>
- **Related RFC:** none

## Context
0.1 only had procedurally generated art, so no external project could bring its own images (MVP-009, AST-001…007). PNG is open, universal and lossless with alpha. The decoder is an untrusted-input surface ([SECURITY.md](../../../SECURITY.md)). The "no hand-written PNG decoder" constraint of the 0.2 brief and the small-core principle both apply.

## Options considered
1. **`png` 0.18 (image-rs), `default-features = false`** — pure Rust, MIT OR Apache-2.0, widely used and maintained, exposes header information before pixel allocation, supports all colour types, bit depths and interlacing, plus decoder memory limits. Grows the normal dependency tree from 5 to 16 external crate versions (see [dependencies](../dependencies.md)); the `zlib-rs` backend is off.
2. **`image` crate** — many formats, far larger dependency tree. Rejected: not needed.
3. **`lodepng`/`libpng` bindings** — C code, cross-compile friction for ARM. Rejected.
4. **QOI (`rapid-qoi` or in-house)** — tiny, but not a tool artists already have; PNG is the format named in the requirements. May be added later behind a feature.
5. **In-house PNG decoder** — forbidden by the brief and a security liability.

## Decision
Use option 1, isolated in `everframe-assets` (`decode_png`, `ImageStore`). The public API exposes only `Sprite`, `AssetError` (strings, no `png` types) and `Limits`, so the decoder can be replaced without API changes. Defaults: max 4096 per side, 4 Mpixel, 16 MiB file; the header is validated **before** pixel memory is allocated.

## Consequences
- Positive: external PNG assets work; every bad input returns a typed, actionable error; loading never occurs in the frame loop by construction (`get` is an index lookup).
- Negative: +11 crate versions in the normal tree, one duplicated `miniz_oxide` version (0.8.9 via `png`, 0.9.1 via `flate2`); stripped x86_64 demo binary grew from 637,656 to 1,162,312 bytes (all 0.2 changes together, not only `png`).
- Risk: decode time and transient memory on a 512 MB ARM device are **unmeasured** (*hypothesis*: small for demo-sized images).
- Follow-up: fuzz `decode_png` (`<TBD>`); measure decode time and peak RSS on the reference device.

## Validation
`crates/everframe-assets/tests/images.rs` (valid formats, corrupt/truncated/oversized files, store semantics). ARM64: the asset tests (including all decode cases) pass natively on a Raspberry Pi Zero 2 W, 2026-12-03; decode time and peak memory on the device remain unmeasured.
