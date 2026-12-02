# RFC process

Needed for significant technical decisions and fundamental changes (see [GOVERNANCE](../../GOVERNANCE.md)).

## Steps
1. Open a draft RFC (`docs/rfcs/NNNN-title.md`) using the template below.
2. Discussion period: at least 14 days for technical RFCs, 21 for fundamental.
3. Maintainers decide per governance; the outcome is recorded.
4. If accepted, a corresponding [ADR](../architecture/decisions/README.md) is added and the work is tracked in issues.

## Template
```markdown
# RFC NNNN: Title
- Author(s):
- Status: Draft | Accepted | Rejected | Withdrawn
- Date:

## Summary
## Motivation (what problem, for whom)
## Detailed design
## Alternatives considered
## Impact
- Performance and memory (with measurement plan)
- Portability (x86_64, ARM64, old hardware)
- Dependencies added
- Compatibility / breaking changes
## Social Contract check
Does it respect CPU-first, offline-first, privacy and open formats?
## Unresolved questions
```
