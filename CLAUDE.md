# Everframe

CPU-first 2D runtime in Rust (working name). **Current state: documentation plus an empty Cargo workspace (4 placeholder crates under `crates/`, no functionality, no releases).** Source of truth: `docs/product/PRD.md`.

## Non-negotiable principles
- CPU-first: software renderer is the reference backend; GPU is optional, never a core requirement.
- Offline-first, no telemetry, no accounts, no network crates in the core.
- Verifiable efficiency: **never state a performance figure without hardware, engine version, config and scenario.** Unmeasured numbers are labeled *hypothesis*.
- Every dependency needs a written technical justification (`docs/architecture/dependencies.md`).
- Core must stay small; ask "does this make the runtime more useful/portable/efficient/accessible?"

## Documentation conventions
- All docs are written in **English**, even if the user writes in Spanish.
- Label status honestly: *proposed*, *planned*, *hypothesis*, *pending*. Never claim a platform is supported without a build AND a functional test (`docs/compatibility/README.md`).
- Placeholders are explicit: `<TBD: ...>`. Don't invent contacts, results or dates.
- Significant technical decisions → ADR in `docs/architecture/decisions/` (use `/new-adr`). Changes to license, privacy, telemetry, CPU-first or the Social Contract are *fundamental* (RFC + `GOVERNANCE.md` process): don't edit them casually.
- Licenses: code MPL-2.0, docs CC BY 4.0, examples/assets CC0 or CC BY 4.0.

## Commands
- Docs check (links, Spanish text, TBD list): `bash .claude/scripts/check-docs.sh`
- `/review-docs` — review current doc changes · `/preflight` — pre-commit checks · `/new-adr <title>`
- Rust (workspace exists, placeholder crates only): `cargo fmt --all --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test --workspace` · `cargo deny check` (verified passing on the empty workspace).

- Toolchain: `rust-toolchain.toml` (stable + rustfmt/clippy), `rustfmt.toml`, `deny.toml`; MSRV is `<TBD>` (ADR-0001). Workspace lints in the root `Cargo.toml` forbid `unsafe` and `unwrap`/`expect`.
- CI: `.gitea/workflows/ci.yml` (self-hosted; Gitea prefers it) and `.github/workflows/ci.yml` (hosted, x86_64 + ARM64). **Keep both in sync** when changing a step. Both *proposed*, never run yet.

## Map (read on demand, don't preload)
- `crates/` — Cargo workspace (currently 4 placeholder crates; add crates only when a prototype justifies them)
- `ARCHITECTURE.md` + `docs/architecture/` — layers, loop, rendering, memory, assets, platform, ADRs
- `docs/product/` — PRD, requirements (IDs: RND/ANI/INP/AUD/AST/SIM/MEM/NFR), MVP, roadmap
- `BENCHMARKS.md` + `docs/performance/` — methodology, metrics, scenarios
- Planned crates: `everframe-{core,math,render,render-software,platform,input,audio,assets,bench}`

## Git & security
- No commits/pushes unless asked. No force-push, no `reset --hard`.
- Never read or write `.env*`, keys or credentials. Don't send project/user details to external services.
- Decoders are untrusted-input surfaces; `unsafe` needs `// SAFETY:` and review.
