---
description: Review documentation changes against Everframe's principles and honesty rule
allowed-tools: Bash(bash .claude/scripts/check-docs.sh:*), Bash(git diff:*), Bash(git status:*), Read, Grep
---
1. Run `bash .claude/scripts/check-docs.sh` and note failures.
2. Look at the changed docs (`git diff` if a repo with changes exists; otherwise the files I mention: $ARGUMENTS).
3. Check only these, nothing else:
   - Performance numbers without hardware/version/config/scenario, or presented as results instead of *hypothesis*.
   - Claims of supported platforms or implemented features that don't exist yet.
   - Contradictions with CPU-first, offline-first, no telemetry, MPL-2.0/CC BY licensing.
   - Fundamental topics edited without an RFC/ADR note.
   - Non-English text, invented contacts/dates, unresolved links.
4. Report a short list `file:line — problem — suggested fix`. If clean, say so in one line. Don't rewrite files unless asked.
