# Everframe

> *More life per machine. More possibilities for everyone.*

Everframe is a 2D runtime and rendering engine written in Rust, designed so that more people can create and run interactive experiences on more devices: old computers, modest machines and low-power ARM platforms.

> **Technological progress should not turn working hardware into useless hardware.**

**Status:** foundational proposal (PRD v1.0, December 2, 2026). Only an empty Cargo workspace (placeholder crates, no functionality) and no release exist yet. Everything described as a "target" is a hypothesis to be validated.
**Name:** Everframe is a working name, pending legal and trademark validation.

## Principles

1. **CPU-first.** The software renderer is the foundational backend. A GPU is optional.
2. **Native Rust.** No thin layers over heavyweight engines.
3. **Offline-first.** No accounts, no telemetry, no remote services.
4. **Truly open source.** Code, decisions and limitations are public.
5. **Verifiable efficiency.** No number without hardware, version, configuration and scenario.
6. **Longevity.** Every dependency needs a technical justification.

Details in the [Social Contract](SOCIAL_CONTRACT.md) and the [PRD](docs/product/PRD.md).

## Components

| Component | Description | Status |
|---|---|---|
| **Runtime** | 2D execution: rendering, sprites, animation, input, audio, assets | Planned (MVP 0.1.0) |
| **Bench** | Public, reproducible benchmarks | Planned |
| **Studio** | Visual editor | Out of MVP scope |
| **Revival** | Community initiative around old hardware | Future |

## Platforms

Support is declared only when a build **and** a functional test exist. Until then the matrix is empty: see [docs/compatibility/](docs/compatibility/README.md).

## Documentation

| Document | Contents |
|---|---|
| [docs/product/PRD.md](docs/product/PRD.md) | Full product requirements |
| [docs/product/requirements.md](docs/product/requirements.md) | Requirements with IDs |
| [docs/product/mvp.md](docs/product/mvp.md) | MVP 0.1.0 scope and acceptance |
| [docs/product/roadmap.md](docs/product/roadmap.md) | Phases 0–5 |
| [docs/product/users.md](docs/product/users.md) | Users and use cases |
| [docs/product/risks.md](docs/product/risks.md) | Risks and mitigations |
| [docs/product/success-metrics.md](docs/product/success-metrics.md) | Success metrics |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Architecture summary |
| [docs/architecture/](docs/architecture/README.md) | Detailed architecture and ADRs |
| [BENCHMARKS.md](BENCHMARKS.md) | Benchmark methodology |
| [docs/performance/](docs/performance/README.md) | Budgets, scenarios, metrics |
| [docs/compatibility/](docs/compatibility/README.md) | Compatibility matrix |
| [docs/guides/](docs/guides/README.md) | Developer guides and planned API |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute |
| [GOVERNANCE.md](GOVERNANCE.md) | Governance and decision making |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |
| [CHANGELOG.md](CHANGELOG.md) | Change history |
| [GLOSSARY.md](GLOSSARY.md) | Glossary |

## Licenses

| Material | License |
|---|---|
| Runtime code | [MPL-2.0](LICENSES/MPL-2.0.txt) |
| Documentation | CC BY 4.0 |
| Original examples and assets | CC0 or CC BY 4.0 |
| Brand and logo | Separate trademark policy (pending) |

See [LICENSES/README.md](LICENSES/README.md).

## What Everframe is not

It does not compete with Unreal in 3D, does not replicate Godot's ecosystem and will not ship a mature visual editor from day one. Its space: **2D experiences on small, portable, efficient and fully open infrastructure.**

*Keep creating. Keep sharing. Keep it alive.*
