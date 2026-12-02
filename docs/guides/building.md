# Building from source (planned)

## Native build
```sh
git clone <repository-url> everframe && cd everframe
cargo build --release
cargo test
```

## ARM64
- **Native** (Raspberry Pi / ARM64 Linux): same commands as above. Note build time and peak memory; on 512 MB devices consider `-j1`, extra swap or cross-compiling.
- **Cross-compile** from x86_64:
```sh
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```
Requires an AArch64 linker and any platform libraries for the target.

## Reproducibility
Commit `Cargo.lock`; record the Rust version (`rust-toolchain.toml`) and profile. Document any flag you used when reporting results ([reporting](../compatibility/reporting.md)).

## Verify
```sh
cargo run --release --example hello-world   # planned
```
Support is only declared for platforms where this builds **and** runs.
