# Dependency policy

Rule: **every dependency needs a technical justification.** Nothing is adopted just because it is popular. No complete engine is adopted as a foundational dependency.

## Evaluation criteria

1. License compatible with MPL-2.0.
2. Reasonable maintenance (activity, response to vulnerabilities).
3. Portability.
4. Acceptable size and complexity (including transitive dependencies).
5. Builds on x86_64 and ARM64 (and Raspberry Pi).
6. Replaceable if it stops being maintained.

## Process for adding a dependency

1. Open an issue/PR using the template below.
2. Check license (`cargo deny`) and vulnerabilities (`cargo audit`).
3. Measure impact on binary size and build time.
4. Test the build on ARM64.
5. Maintainer approval; if it affects the core, an ADR.

### Template

```markdown
## Dependency: <name> <version>
- Why it is needed:
- Alternatives considered (including implementing in-house):
- License:
- Last release / activity:
- Transitive dependencies added:
- Impact on binary size / build time:
- Verified on ARM64: yes/no
- Plan if it stops being maintained:
```

## Budget

The number of direct and transitive dependencies per release is published as a technical metric ([BENCHMARKS](../../BENCHMARKS.md)). Optional dependencies live behind features.

## Tooling

`cargo deny` (licenses, sources, duplicates), `cargo audit` (vulnerabilities), `cargo tree` and `cargo bloat` (size).
