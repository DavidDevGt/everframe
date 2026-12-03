# ADR-0005: Window, input and audio layer

- **Status:** Proposed — provisional choice for 0.1: `minifb`; SDL2 comparison still pending
- **Date:** 2026-12-02

## Context
SDL2 is the initial candidate; pure-Rust alternatives and in-house layers exist. See the comparison in [input-platform](../input-platform.md). 0.1 needs only: a window, a way to push a CPU `u32` framebuffer scaled to the window, and keyboard state. No audio, gamepad or touch.

## Decision
**For 0.1 only:** use `minifb` 0.28 (MIT OR Apache-2.0), X11 backend by default, native Wayland behind the `wayland` feature of `everframe-platform`. The core crates do not depend on it; only `everframe-platform` does, behind a small API (`Window::new`, `present`, `poll` (keyboard, mouse, size, focus, close; replaced `poll_input` in 0.2), `is_open`).

Why, from what was actually checked on the development machine:
- **SDL2 was not evaluated.** The SDL2 development package is not installed here; using the `sdl2` crate would need either a system install or a bundled C build (CMake + C toolchain) — more setup, a C dependency in a Rust-only core, and cross-compiling complexity. That is a reason to try `minifb` first, not evidence that SDL2 is worse.
- `minifb` takes our `0x00RRGGBB` `u32` buffer directly (no conversion, see [ADR-0008](0008-framebuffer-pixel-format.md)) and scales it to the window on the CPU.
- Dependency footprint with the default features (Linux, normal build): 5 external crates — `minifb`, `x11-dl`, `libc`, `once_cell`, `raw-window-handle`. `x11-dl` loads libX11 at run time, so there is no link-time dependency on X11 headers.

## Known limitations of this choice
- X11 only unless the `wayland` feature is enabled (not tested at runtime); under a Wayland desktop it runs through XWayland.
- No audio, gamepad, touch, clipboard, or IME. Keyboard is polled per frame, so very short taps between two polls can be missed.
- `minifb` 0.28 pulls `instant` (unmaintained advisory RUSTSEC-2024-0384) **only** for `wasm32`; ignored in `deny.toml` with that justification.
- Window scaling is done by `minifb` on the CPU; its cost is included in the measured "present" time.

## Decision criteria (unchanged)
Builds on x86_64/ARM64/Raspberry Pi; binary size and dependencies; presentation latency; gamepad and audio; license; maintenance; support on older distributions; replaceability.

## Validation still required
- Run on real ARM64 hardware (compiled only so far).
- SDL2 prototype for comparison (build, binary size, latency, audio/gamepad).
- Native Wayland run.
