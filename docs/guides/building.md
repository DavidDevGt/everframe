# Building from source

Verified on: Ubuntu-family Linux, x86_64, Rust 1.99.1 (see [compatibility](../compatibility/README.md)). Other setups are unverified.

## Requirements
- Rust stable with `rustfmt` and `clippy` (`rust-toolchain.toml` selects them; MSRV is `<TBD>`, [ADR-0001](../architecture/decisions/0001-rust-as-language.md)).
- To **run** the demo: an X server (X11 or XWayland) and `libX11` at run time. Nothing is needed at build time beyond Rust, because `x11-dl` loads libX11 dynamically.
- No GPU, no SDL2, no C compiler for the native build.
- For tests, lints and dependency checks: `cargo-deny` (optional, `cargo install cargo-deny`).

## Native build and run
```sh
git clone <repository-url> everframe && cd everframe
cargo build --release
cargo run --release -p first-world              # interactive demo (Esc quits)
cargo run --release -p first-world -- --help    # all options
```

## Tests and checks
```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                  # 71 tests, no window needed
cargo build --workspace --release
cargo deny check                        # licenses, advisories, sources
bash .claude/scripts/check-docs.sh      # docs: links, language, TBD list
# heap allocations per frame (optional, adds the `dhat` dev tool):
cargo run --release -p first-world --features alloc-stats -- --bench workload
# manual micro-benchmark of each draw path (prints ns/pixel):
cargo test -p everframe-render --release --test probe -- --ignored --nocapture
```

## Benchmarks
```sh
cargo run --release -p first-world -- --bench baseline            # headless, 320x180
cargo run --release -p first-world -- --bench workload --res 2    # 640x360
cargo run --release -p first-world -- --bench stress --res 3 --sprites 10000 --particles 500
```
Add `--window` to include presentation cost. Protocol and results: [BENCHMARKS.md](../../BENCHMARKS.md).

## Resource policy
Builds and tests use at most about half of the CPU: `.cargo/config.toml` sets `jobs = 8` and `RUST_TEST_THREADS = 8` (the development machine has 16 logical CPUs). Adjust to your machine; on small devices consider `-j1`.

## Running without a display (CI, containers)
`xvfb-run -a ./target/release/first-world --frames 180` runs the real windowed path against a virtual X server (this is how the x86_64 functional test was done). `--screenshot out.ppm` renders headless to a file.

## Assets (0.2)
The demo loads `cursor.png` and `burst.png` from `--assets <DIR>`; by default it looks for `assets/` beside the binary, then `./assets`, then the source tree's `examples/first-world/assets`. When you copy the binary elsewhere (a device), copy `assets/` too. `python3 scripts/gen-demo-assets.py` regenerates them (stdlib only). Benchmarks do not load assets.

## Windowed functional test (virtual display)
`python3 scripts/xvfb-functional-test.py [binary]` starts Xvfb and openbox, injects a click, a resize, focus loss/regain with a held key and Esc, and checks the `--log-events` output. Needs `Xvfb`, `openbox`, libX11 and libXtst. It is virtual-display evidence, not a physical-hardware result.

## Window size
`--window-size WxH` sets the window (default 960x540). When it differs from the internal resolution, `minifb` scales on the CPU; use the internal size for 1:1 presentation.

## Slow devices (measured on a Raspberry Pi Zero 2 W, Xvfb)
Cost scales with pixels: render with the internal resolution, presentation with the window size. Measured there (workload scenario, uncapped; see [BENCHMARKS.md](../../BENCHMARKS.md)): the demo defaults (internal 640x360, window 960x540) reach about 31 FPS; internal 320x180 with a 640x360 window reaches about 101 FPS (1% low 85–96). For such devices start with:
```sh
./first-world --res 1 --window-size 640x360 --overlay
```
This is measured on one device against a virtual display; a physical display is untested.

## Benchmarks as JSON
`first-world --bench workload --runs 5 --json` or the full protocol `scripts/bench-protocol.sh` ([methodology](../performance/methodology.md)).

## ARM64
- **Native** (Raspberry Pi / ARM64 Linux): the same commands as above. **Not tested yet** (no device was reachable on 2026-12-02); on 512 MB devices consider `-j1`.
- **Cross-compile from x86_64** (this is what was verified; the result was *not run*, see compatibility):
```sh
rustup target add aarch64-unknown-linux-gnu
cargo install cargo-zigbuild      # plus a Zig toolchain on PATH (0.13.0 was used)
cargo zigbuild --release --target aarch64-unknown-linux-gnu -p first-world
```
A plain `cargo build --target aarch64-unknown-linux-gnu` needs an `aarch64-linux-gnu-gcc` cross toolchain installed; one was not available on the development machine, so that path is untested.

Optional native Wayland: `cargo build -p everframe-platform --features wayland` (compiles `minifb`'s Wayland client; **not** verified at run time).

## Reproducibility
`Cargo.lock` is committed; record the Rust version and profile (`[profile.release]`: thin LTO, `codegen-units = 1`, `debug = 1`) when reporting results ([reporting](../compatibility/reporting.md)).
