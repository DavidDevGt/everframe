# Security Policy

## Supported versions

| Version | Support |
|---|---|
| Pre-0.1.0 | No releases published |

This table is updated with each release. Before 1.0.0, only the latest minor version receives fixes.

## Reporting a vulnerability

**Do not open a public issue.** Use the repository's private vulnerability reporting (GitHub Security Advisories or equivalent) or the security contact to be published here: `<TBD: project security contact>`.

Include: version, platform, reproduction steps, estimated impact and, if possible, a proposed fix.

### Target timelines

| Stage | Target |
|---|---|
| Acknowledgement | 5 business days |
| Initial assessment | 10 business days |
| Fix or mitigation plan | 90 days at most |
| Coordinated disclosure | After the fix is released, crediting the reporter if desired |

These are targets for a community project, not contractual guarantees.

## Expected attack surface

- **Asset decoders** (images, audio, fonts): untrusted input; require strict validation, size limits and fuzzing.
- **`unsafe` code**: minimized, isolated in small modules, every block with a `// SAFETY:` comment and mandatory review.
- **Dependencies** (including the window/audio layer): audited for license and vulnerabilities.
- **Project loading**: the runtime must not execute arbitrary code from assets.

## Practices

- `cargo audit` and `cargo deny` in CI.
- Fuzzing of decoders before 1.0.0.
- Documented reproducible builds.
- No telemetry or external connections: the runtime opens no network during normal execution.

## Privacy

The runtime neither collects nor sends data. Diagnostics and errors are local. See [Social Contract §8](SOCIAL_CONTRACT.md).
