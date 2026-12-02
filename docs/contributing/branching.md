# Branching strategy

Status: *proposed*. Trunk-based development with short-lived branches. Chosen because the project is pre-1.0 with few maintainers; a long-lived `develop` branch (GitFlow) would add overhead without benefit.

## Remotes

| Remote | Host | Role |
|---|---|---|
| `github` | GitHub | **Canonical.** Pull requests, issues, releases and tags live here. |
| `origin` | Gitea (self-hosted) | **Fallback mirror.** Used when GitHub is unavailable. Kept in sync with `main` and tags. |

- Normal flow: merge on GitHub, then push the same `main` and tags to Gitea.
- During a GitHub outage: maintainers may merge on Gitea. When GitHub returns, reconcile **before** any new work: fast-forward the side that is behind. Never force-push to resolve divergence; if histories diverged, resolve with a normal merge reviewed by a second maintainer.
- Sync command: `bash scripts/sync-mirror.sh`. It fetches both remotes, fast-forwards local `main` and pushes to whichever remote is behind (GitHub → Gitea normally, Gitea → GitHub after an outage). It needs a clean working tree, never force-pushes, and aborts if the two `main` branches diverged.
- CI exists in both hosts (`.github/workflows/ci.yml`, `.gitea/workflows/ci.yml`); keep them in sync (see [CLAUDE.md](../../CLAUDE.md)).

## Branches

- `main`: always builds and passes CI. The only integration branch. No direct pushes, except the mirror sync above.
- Short-lived topic branches from `main`, merged back by pull request and deleted after merge. Target lifetime: days, not weeks.
  - Prefixes: `feat/`, `fix/`, `docs/`, `perf/`, `refactor/`, `adr/`.
- `release/X.Y`: created only when a published version needs a patch while `main` has moved on. Not needed before the first release.

## Merging

- Squash merge by default: one commit per PR, linear `main`.
- Rebase on `main` before merging. No merge commits, no force-push to `main`.
- Required checks: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, docs check.
- At least one maintainer review. `<TBD: required approvals once there is more than one maintainer>`.
- Changes to license, privacy, telemetry, CPU-first or the Social Contract are *fundamental*: they follow the [RFC process](rfc-process.md) and [GOVERNANCE.md](../../GOVERNANCE.md), not this flow.

## Releases and hotfixes

- Signed tags `vX.Y.Z` on `main`; see [Release process](release-process.md) and [Versioning](versioning.md).
- Hotfix: fix on `main`, cherry-pick to `release/X.Y`, tag there.

## Branch protection

Apply on both hosts: require PR and passing CI for `main`, block force-push and deletion. `<TBD: confirm settings are applied on each host>`.
