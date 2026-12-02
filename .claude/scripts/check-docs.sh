#!/usr/bin/env bash
# Deterministic documentation checks. Usage: check-docs.sh [--quick]
#   --quick: links + Spanish only; for the Stop hook (reads hook JSON on stdin).
# Exit 0 = clean; exit 2 = problems (stderr shown to Claude); never blocks twice.
set -u
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(dirname "$0")")")" || exit 0
QUICK=0; [ "${1:-}" = "--quick" ] && QUICK=1
if [ $QUICK = 1 ] && [ ! -t 0 ]; then
  if grep -q '"stop_hook_active"[[:space:]]*:[[:space:]]*true' 2>/dev/null; then exit 0; fi
fi
out=$(mktemp); trap 'rm -f "$out"' EXIT

# 1. Broken relative links (python3 stdlib only)
python3 -I - >>"$out" <<'PY'
import re, os, glob
for f in glob.glob('**/*.md', recursive=True):
    if f.startswith(('target/', '.git/')): continue
    for m in re.finditer(r'\]\(([^)#\s]+)(#[^)]*)?\)', open(f, encoding='utf-8').read()):
        t = m.group(1)
        if t.startswith(('http', 'mailto')): continue
        if not os.path.exists(os.path.normpath(os.path.join(os.path.dirname(f), t))):
            print(f"BROKEN LINK  {f} -> {t}")
PY

# 2. Spanish leftovers (docs must be English)
grep -rnwiE --include='*.md' --exclude-dir=.git --exclude-dir=.claude \
  'los|las|una|del|para|según|también|donde|cuando|porque|versión|estado|objetivo' . \
  | sed 's/^/SPANISH?     /' >>"$out"

problems=$(wc -l <"$out")
if [ "$problems" -gt 0 ]; then cat "$out" >&2; echo "check-docs: $problems problem(s)" >&2; fi

# 3. Informational: open placeholders (never a failure)
if [ $QUICK = 0 ]; then
  echo "--- open <TBD> placeholders:"; grep -rn --include='*.md' --exclude-dir=.claude '<TBD' . || echo "(none)"
fi
[ "$problems" -gt 0 ] && { [ $QUICK = 1 ] && exit 2 || exit 1; }
echo "check-docs: OK"; exit 0
