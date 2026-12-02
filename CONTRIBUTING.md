# Contributing to Everframe

Thank you for helping. All contributions are welcome: code, documentation, examples, **tests on real hardware**, translations and bug reports. Please read the [Code of Conduct](CODE_OF_CONDUCT.md) and the [Social Contract](SOCIAL_CONTRACT.md) first.

## Ways to contribute

| Type | How |
|---|---|
| Report a bug | Issue using the template: version, platform, hardware, steps, expected/actual result |
| Propose a feature | Discussion issue; if significant, an [RFC](docs/contributing/rfc-process.md) |
| Test on hardware | Run the benchmarks and submit results using the [report format](docs/compatibility/reporting.md) |
| Document | PR against `docs/` |
| Code | See below |
| Vulnerabilities | **Not** via public issue: see [SECURITY.md](SECURITY.md) |

## Before implementing: the key question

> Does this capability make the runtime more useful, more portable, more efficient or more accessible?

If not, it probably doesn't belong in the core. For large changes, open an issue before writing code.

## Workflow

1. Fork and branch from `main`: `feat/…`, `fix/…`, `docs/…` (see [branching strategy](docs/contributing/branching.md); GitHub is canonical, Gitea is a fallback mirror).
2. Set up your environment per [docs/contributing/development-setup.md](docs/contributing/development-setup.md).
3. Implement with tests.
4. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build --workspace --release`.
5. If you touch performance, attach before/after measurements ([honesty rule](BENCHMARKS.md#honesty-rule)).
6. Open a PR with a full description (what, why, how it was tested, performance/memory impact).

## Code standards

See [docs/contributing/coding-standards.md](docs/contributing/coding-standards.md). Summary:

- Stable Rust, documented MSRV.
- `unsafe` only with justification, `// SAFETY:` and review.
- No avoidable allocations in the run loop.
- No new dependencies without justification ([criteria](docs/architecture/dependencies.md)).
- Understandable errors; no `unwrap()` in library code.
- SPDX header in every file.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): `feat(render): …`, `fix(assets): …`, `docs: …`, `perf(software): …`.

## Provenance (DCO)

The [Developer Certificate of Origin](https://developercertificate.org/) is proposed: sign commits with `git commit -s`. No CLA is required. *(Proposal pending governance confirmation.)*

## Review

- At least one approval from an area reviewer.
- Green CI (format, clippy, tests, licenses, audit).
- Performance PRs require reproducible data.
- Responses within a reasonable time; this is a community project with no SLA.

## Recognition

Contributions are credited in release notes and the changelog.
