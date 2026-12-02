# Governance

Everframe must be able to outlive its founders ([Social Contract §10](SOCIAL_CONTRACT.md)). This document defines how decisions are made. It is a starting point and will be adjusted once a real community exists.

## Roles

| Role | Responsibilities | How to obtain |
|---|---|---|
| **Contributor** | Issues, PRs, docs, tests on hardware | Anyone |
| **Reviewer** | Reviews PRs in a specific area | Sustained contributions, nominated by a maintainer |
| **Maintainer** | Merges PRs, cuts releases, moderates | Nomination and maintainer consensus |
| **Emeritus** | Recognition, no active duties | Prolonged inactivity or own decision |

While there are fewer than 3 maintainers the project is in a **founding phase**: founders act as maintainers, document every decision publicly, and commit to onboarding additional maintainers as soon as possible.

## Decision types

| Type | Examples | Process |
|---|---|---|
| **Ordinary** | Bug fixes, refactors, docs, examples | PR with at least 1 approving review |
| **Significant technical** | New dependency, new crate, public API change, asset format | [RFC](docs/contributing/rfc-process.md) + [ADR](docs/architecture/decisions/README.md) |
| **Fundamental** | License, privacy, telemetry, CPU-first, Social Contract, governance | RFC, minimum 21-day comment period, two-thirds maintainer approval and public justification |

## Decision making

1. **Consensus** by default (lazy consensus: no reasoned objections within the period).
2. Without consensus, maintainers vote: simple majority for technical decisions, two-thirds for fundamental ones.
3. Objections must be technical or grounded in project principles, and are recorded.
4. Decisions are documented in an ADR or the RFC thread, never in private channels.

## Fundamental decisions

These cannot change without the fundamental process:

- Telemetry: never mandatory; no external connections during normal execution.
- The software backend is always supported and sufficient to run the runtime.
- No mandatory accounts or payments to use the runtime.
- Code license (MPL-2.0).
- The Social Contract.

## Conflicts of interest and funding

- Funding never creates a barrier to using the software nor steers technical decisions without transparency.
- Sponsors are listed publicly and get no veto.
- Maintainers disclose relevant conflicts of interest before voting.

## Continuity

- Repository, domain, signing keys and publishing credentials do not depend on one person (at least 2 people with access).
- The build and release process is documented in [docs/contributing/release-process.md](docs/contributing/release-process.md).

## Moderation

The [Code of Conduct](CODE_OF_CONDUCT.md) applies. Appeals are handled by a maintainer other than the one who made the original decision.

## Transparency

Public at all times: roadmap, ADRs, RFCs, benchmark results (including negative ones) and the compatibility matrix.
