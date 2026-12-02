#!/usr/bin/env bash
# PostToolUse hook: format an edited .rs file. No-op for everything else (fast).
f=$(python3 -I -c 'import sys,json; print(json.load(sys.stdin).get("tool_input",{}).get("file_path",""))' 2>/dev/null)
case "$f" in
  *.rs) [ -f Cargo.toml ] && command -v rustfmt >/dev/null && rustfmt --edition 2021 "$f" 2>&1 | head -20 >&2 ;;
esac
exit 0
