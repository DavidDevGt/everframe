# Release process

Documented so that releases do not depend on one person ([Social Contract §10](../../SOCIAL_CONTRACT.md)).

## Checklist
1. All CI green on x86_64 and ARM64.
2. `cargo deny check` and `cargo audit` clean.
3. Update `CHANGELOG.md` and version numbers.
4. Run demo and Bench on the reference physical devices; archive results.
5. Update the [compatibility matrix](../compatibility/README.md) and known limitations.
6. Build from a clean environment following the public docs.
7. Tag (`vX.Y.Z`), sign the tag, publish release notes crediting contributors.
8. Publish crates and attach reproducible-build instructions.

At least two people hold publishing rights and keys.
