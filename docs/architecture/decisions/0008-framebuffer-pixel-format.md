# ADR-0008: Framebuffer pixel format is `0xAARRGGBB` in a `u32`

- **Status:** Proposed (implemented in 0.1)
- **Date:** 2026-12-02

## Context
The software renderer writes every pixel on the CPU and the window system must show the result. A per-frame format conversion would be pure overhead on exactly the machines we target. The 0.1 presentation layer (`minifb`, see [ADR-0005](0005-platform-layer.md)) takes a `&[u32]` where each pixel is `0x00RRGGBB`.

## Options considered
1. **`u32` `0xAARRGGBB`** (this is B,G,R,A bytes in memory on little-endian). Matches the default X11 24/32-bit visual and `minifb` directly; one aligned 32-bit load/store per pixel; channel extraction is shifts and masks.
2. **RGBA8888 byte order** (R,G,B,A in memory). The common "image file" layout, but requires a swizzle of the whole frame before presentation to X11 — rejected for the per-frame conversion cost.
3. **Premultiplied alpha.** Makes blending cheaper (one multiply per channel instead of two) and is the better basis for filtering. Costs: art and decoders must premultiply, and straight-alpha is simpler to author and test. *Hypothesis:* worth evaluating once image decoding exists; not measured.
4. **RGB565.** Halves framebuffer memory and bandwidth; attractive for very small ARM devices. Costs: precision loss, conversion in every blend. Deferred until a measured memory or bandwidth problem exists.

## Decision
- Framebuffer: `u32` per pixel, `0xAARRGGBB`, row-major, no row padding, alpha always written as `0xFF` (the destination is opaque).
- Sprites: same layout with **straight (non-premultiplied)** alpha.
- Blending: integer-only `src over dst` with exact rounding (`div255`), deterministic across platforms.
- Maximum framebuffer/sprite side: 8192 px (bounds the allocation and keeps index math far from overflow).

## Consequences
- Zero per-frame conversion on the X11 path (the only presentation path verified in 0.1).
- On a big-endian or non-X11 target the format may need a conversion step; none is supported or tested yet.
- Rounding behaviour is part of the public contract (tests compare exact pixel values).

## Validation
- Unit tests compare exact blended values, and a packed-channel blend is verified against a per-channel reference over **every** (source channel, destination channel, alpha) triple (`crates/everframe-render/src/color.rs`).
- Micro-benchmark of blend cost: `cargo test -p everframe-render --release --test probe -- --ignored --nocapture` ([results](../../../BENCHMARKS.md)).
- Not validated: RGB565 and premultiplied alpha alternatives; presentation on Wayland-native, Windows, macOS.
