# Everframe

CPU-first 2D runtime in Rust (working name). **Current state: documentation plus a working 0.1 prototype and 0.2-dev work in progress (5 crates + `examples/first-world`: software renderer, fixed-timestep loop, `minifb` window, PNG assets, mouse/window events, demo and JSON benchmark harness). Unreleased; ARM64 built, tested and benchmarked headless on a Raspberry Pi Zero 2 W (windowed demo verified on ARM only on a virtual display).** Source of truth: `docs/product/PRD.md`.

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
- Rust (98 tests): `cargo fmt --all --check` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo test --workspace` · `cargo build --workspace --release` · `cargo deny check` (passing on the 0.1 workspace; one scoped advisory ignore in deny.toml).

- Toolchain: `rust-toolchain.toml` (stable + rustfmt/clippy), `rustfmt.toml`, `deny.toml`; MSRV is `<TBD>` (ADR-0001). Workspace lints in the root `Cargo.toml` forbid `unsafe` and `unwrap`/`expect`.
- CI: `.gitea/workflows/ci.yml` (self-hosted; Gitea prefers it) and `.github/workflows/ci.yml` (hosted, x86_64 + ARM64). **Keep both in sync** when changing a step. Both *proposed*, never run yet.

## Map (read on demand, don't preload)
- `crates/` — `everframe-{math,render,core,assets,platform}`; `examples/first-world` is the demo + `--bench` harness. Add crates only when a prototype justifies them (ADR-0009)
- `ARCHITECTURE.md` + `docs/architecture/` — layers, loop, rendering, memory, assets, platform, ADRs
- `docs/product/` — PRD, requirements (IDs: RND/ANI/INP/AUD/AST/SIM/MEM/NFR), MVP, roadmap
- `BENCHMARKS.md` + `docs/performance/` — methodology, metrics, scenarios
- Still planned (not created): `everframe-{input,audio,bench}`; `render-software` was merged into `everframe-render`

## Resource limits (machine safety)
- Never run the computer at its limit: use **at most ~50% of maximum CPU power**. The CPU is powerful and RAM/GPU are plentiful, but always conserve resources.
- Cap parallelism to about half the cores (`cargo build -j N/2`, `cargo test -- --test-threads=N/2`, `nice -n 10`); avoid many parallel agents/processes and unbounded heavy loops.
- Record the cap in the config when reporting benchmark results.

- Run demo: `cargo run --release -p first-world`; benchmark: `-- --bench baseline|workload|stress`; ARM64 cross-build: `cargo zigbuild --release --target aarch64-unknown-linux-gnu -p first-world`.
- Allocation check: `cargo run --release -p first-world --features alloc-stats -- --bench workload` (expects 0 allocs/frame).
- Windowed test without a display: `python3 scripts/xvfb-functional-test.py` (Xvfb + openbox + XTest). Official benchmark protocol: `scripts/bench-protocol.sh`.

## Git & security
- No commits/pushes unless asked. No force-push, no `reset --hard`.
- Follow [docs/contributing/branching.md](docs/contributing/branching.md): never commit to `main`; use a topic branch (`feat/`, `fix/`, `docs/`, `perf/`, `refactor/`, `adr/`) and squash-merge by PR. GitHub (`github`) is canonical; Gitea (`origin`) is a fallback mirror; after merging a PR run `bash scripts/sync-mirror.sh`.
- Never read or write `.env*`, keys or credentials. Don't send project/user details to external services.
- Decoders are untrusted-input surfaces; `unsafe` needs `// SAFETY:` and review.
