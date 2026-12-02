---
description: Pre-commit checks (docs always; Rust only if Cargo.toml exists)
allowed-tools: Bash(bash .claude/scripts/check-docs.sh:*), Bash(cargo fmt:*), Bash(cargo clippy:*), Bash(cargo test:*), Bash(cargo deny check:*), Bash(ls:*), Bash(git status:*), Bash(git diff:*)
---
1. `bash .claude/scripts/check-docs.sh`.
2. If `Cargo.toml` exists, run in order and stop at the first failure: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build --workspace --release`, `cargo deny check`. Otherwise say "no Rust workspace".
3. Summarize only failures (file:line + cause) and unresolved `<TBD>` count. If everything passes, reply in one line. Do not commit.
