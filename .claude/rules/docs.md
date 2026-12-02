---
paths:
  - "**/*.md"
---
- Write in English. Keep tables and IDs consistent with `docs/product/requirements.md` (RND-xxx, MVP-xxx, ...).
- Honesty rule: no performance number without hardware, version, configuration and scenario; mark estimates as *hypothesis*.
- Use *proposed / planned / pending* for anything not implemented; never imply working code or verified platforms.
- Relative links must resolve; run `bash .claude/scripts/check-docs.sh` after structural edits.
- Don't invent contact addresses, dates, benchmark results or legal conclusions: use `<TBD: ...>`.
- Link to ADRs for the "why"; don't duplicate content that lives in another doc, link to it.
