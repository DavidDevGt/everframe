# Changelog

Based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning will follow [SemVer](https://semver.org/); see [docs/contributing/versioning.md](docs/contributing/versioning.md).

## [Unreleased]

### Added
- PRD v1.0 and foundational documentation (2026-12-02): README, Social Contract, governance, security, architecture, initial ADRs, benchmark methodology, empty compatibility matrix, guides and glossary.
- MPL-2.0 license text under `LICENSES/`.

- Empty Cargo workspace with placeholder crates `everframe-{math,render,render-software,core}` (no functionality), `rust-toolchain.toml`, `rustfmt.toml` and `deny.toml`. Workspace lints forbid `unsafe` and `unwrap`/`expect`.
- Proposed CI workflows (fmt, clippy, test, deny, docs check): `.gitea/workflows/ci.yml` (self-hosted runner) and `.github/workflows/ci.yml` (hosted, x86_64 + ARM64). Neither has been run yet.

> No functional code and no release exist yet.
