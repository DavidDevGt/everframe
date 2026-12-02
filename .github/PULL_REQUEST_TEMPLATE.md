## What and why

## How it was tested

## Performance / memory impact
<!-- Any number needs hardware, version, configuration and scenario (BENCHMARKS.md). "None" is fine. -->

## Checklist
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build --workspace --release`, `cargo deny check`
- [ ] `bash .claude/scripts/check-docs.sh` if docs changed
- [ ] New dependency justified in docs/architecture/dependencies.md
- [ ] ADR/RFC linked if the decision is significant
