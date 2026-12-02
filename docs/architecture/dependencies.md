# Dependency policy

Rule: **every dependency needs a technical justification.** Nothing is adopted just because it is popular. No complete engine is adopted as a foundational dependency.

## Evaluation criteria

1. License compatible with MPL-2.0.
2. Reasonable maintenance (activity, response to vulnerabilities).
3. Portability.
4. Acceptable size and complexity (including transitive dependencies).
5. Builds on x86_64 and ARM64 (and Raspberry Pi).
6. Replaceable if it stops being maintained.

## Process for adding a dependency

1. Open an issue/PR using the template below.
2. Check license (`cargo deny`) and vulnerabilities (`cargo audit`).
3. Measure impact on binary size and build time.
4. Test the build on ARM64.
5. Maintainer approval; if it affects the core, an ADR.

### Template

```markdown
## Dependency: <name> <version>
- Why it is needed:
- Alternatives considered (including implementing in-house):
- License:
- Last release / activity:
- Transitive dependencies added:
- Impact on binary size / build time:
- Verified on ARM64: yes/no
- Plan if it stops being maintained:
```

## Budget

The number of direct and transitive dependencies per release is published as a technical metric ([BENCHMARKS](../../BENCHMARKS.md)). Optional dependencies live behind features.

## Tooling

`cargo deny` (licenses, sources, duplicates), `cargo audit` (vulnerabilities), `cargo tree` and `cargo bloat` (size).

## Dependencies in 0.1

Direct third-party dependency: **one** (`minifb`), used only by `everframe-platform`. Dev-machine build for Linux x86_64 and aarch64: 5 external crates in the normal dependency tree. Licenses reviewed with `cargo deny check` and `cargo metadata`.

### Dependency: minifb 0.28.0
- Why it is needed: open a window, receive keyboard state, and show a CPU `u32` framebuffer scaled to the window, with no GPU API. Writing our own X11 client is possible but out of 0.1 scope.
- Alternatives considered: SDL2 (needs system or bundled C library; **not evaluated**, see [ADR-0005](decisions/0005-platform-layer.md)); `winit` + `softbuffer` (more transitive crates; not evaluated); an in-house X11/Wayland/Win32 layer (cost/benefit unmeasured).
- License: MIT OR Apache-2.0.
- Last release / activity: <TBD: check crates.io before release>.
- Transitive dependencies added (Linux, default features): `x11-dl` (MIT), `libc` (MIT OR Apache-2.0), `once_cell` (MIT OR Apache-2.0), `raw-window-handle` (MIT OR Apache-2.0 OR Zlib). With the optional `wayland` feature: roughly 25 more crates (not reviewed).
- Impact on binary size / build time: stripped release binary of the demo is 637,656 bytes on x86_64 (measured); clean build time not measured.
- Verified on ARM64: **compiled only** (cross, not executed).
- Plan if it stops being maintained: the platform API is four functions; replace with SDL2 or an in-house layer behind the same API.
- Known advisory: `instant` (RUSTSEC-2024-0384, unmaintained) appears in `Cargo.lock` only through minifb's `wasm32` target; it is not compiled on Linux. Ignored in `deny.toml` with that reason.

### Dependency (optional, measurement only): dhat 0.3.3
- Why it is needed: count heap allocations per frame to **verify** the "no allocation in the frame path" rule. Our crates forbid `unsafe`, and a custom global allocator needs it; `dhat` provides one.
- Alternatives considered: a hand-written counting `GlobalAlloc` (needs `unsafe`, would need an ADR and a lint override); `valgrind`/`heaptrack` (not installed, slower, harder to automate); not measuring (leaves the rule unverified).
- Scope: `examples/first-world` only, behind the off-by-default `alloc-stats` feature. It is not linked into the normal build, the libraries, or any release binary.
- License: MIT OR Apache-2.0 (`cargo deny check` passes with `all-features = true`).
- Transitive dependencies added when the feature is on: about 35 crates (`backtrace`, `parking_lot`, `serde`, `serde_json`, `syn`, ...), counted from `cargo tree --features alloc-stats`; not individually reviewed beyond `cargo deny`. `cargo deny` also reports duplicate versions of `bitflags` and `redox_syscall` as warnings.
- Last release / activity: <TBD: check crates.io before release>.
- Verified on ARM64: not built for ARM64 with this feature.
- Plan if it stops being maintained: drop the feature; allocations can be measured with an external tool or a small audited `unsafe` allocator crate behind its own ADR.
