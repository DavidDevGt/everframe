---
description: Create the next ADR from the template and register it in the index
argument-hint: <short title>
allowed-tools: Bash(ls:*), Read, Write, Edit
---
Create an ADR titled "$ARGUMENTS":
1. List `docs/architecture/decisions/` to find the next number `NNNN` (4 digits).
2. Copy `template.md` to `NNNN-<kebab-slug>.md`; fill Context, Options, Decision, Consequences, Validation from the conversation. Status `Proposed` unless I say otherwise. Date = today. Don't invent measurements.
3. Add a row to the table in `decisions/README.md`.
4. If it touches license, privacy, telemetry, CPU-first, the Social Contract or governance, say it is a *fundamental* decision requiring an RFC (`docs/contributing/rfc-process.md`).
5. Run `bash .claude/scripts/check-docs.sh` and report the result.
