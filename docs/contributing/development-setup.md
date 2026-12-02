# Development setup

## Requirements
- Rust stable (via `rustup`) with `rustfmt` and `clippy`.
- Window layer: an X server (X11/XWayland) and `libX11` at run time ([ADR-0005](../architecture/decisions/0005-platform-layer.md), provisional `minifb`). No build-time system libraries.
- Optional tools: `cargo-deny`, `cargo-audit`, `cargo-bloat`, `cargo-fuzz`, `perf`.

## Workflow
```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
cargo deny check
```

## Tips
- Develop and test headless whenever possible (no window needed for renderer tests).
- Test on an ARM64 device or emulator (QEMU) before claiming portability; QEMU is not a performance measurement.
- Keep a clean-environment build (container or fresh VM) to verify the documented instructions.

## CI
Two workflow files run the same steps (fmt, clippy, test, deny, docs check):
- `.gitea/workflows/ci.yml`: Gitea Actions on a self-hosted runner (*proposed*, not yet run).
- `.github/workflows/ci.yml`: GitHub Actions on hosted runners, x86_64 and ARM64 (*proposed*, not yet run).

Gitea uses `.gitea/workflows` when present and ignores `.github/workflows`, so they do not both run on Gitea. Keep them in sync when changing a step. Commands are defined in `CLAUDE.md`.
