#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Official benchmark protocol (docs/performance/methodology.md): 3 scenarios x 5 runs,
# JSON per scenario plus an environment record, in one results directory.
# Runs ON the machine being measured (for example a Raspberry Pi). Read-only:
# it only reads /proc and /sys, writes inside the output directory, and
# installs nothing.
#
# Usage: scripts/bench-protocol.sh [path/to/first-world] [output-dir]
# Env:   FRAMES (default 1200; stress uses FRAMES/4)  RUNS (default 5)  WARMUP (default 120)
set -eu
BIN="${1:-./first-world}"
FRAMES="${FRAMES:-1200}"
RUNS="${RUNS:-5}"
WARMUP="${WARMUP:-120}"
[ -x "$BIN" ] || { echo "binary not found or not executable: $BIN" >&2; exit 1; }

COMMIT="$("$BIN" --bench baseline --frames 100 --json | sed -n 's/.*"git_commit":"\([^"]*\)".*/\1/p' | head -n1)"
OUT="${2:-bench-results/${COMMIT:-unknown}-$(uname -m)-$(date +%Y%m%d-%H%M%S)}"
mkdir -p "$OUT"

{
  echo "date_utc: $(date -u +%FT%TZ)"
  echo "uname: $(uname -a)"
  echo "model: $( (tr -d "\\0" < /proc/device-tree/model) 2>/dev/null || echo unknown)"
  grep -m1 -E 'model name|Model|Hardware' /proc/cpuinfo || true
  grep -E 'MemTotal|MemAvailable|SwapTotal' /proc/meminfo
  echo "cpus_online: $(nproc)"
  for f in /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor \
           /sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq \
           /sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq \
           /sys/class/thermal/thermal_zone0/temp; do
    [ -r "$f" ] && echo "$(basename "$f"): $(cat "$f")"
  done
  command -v vcgencmd >/dev/null 2>&1 && { vcgencmd get_throttled; vcgencmd measure_temp; } || true
  echo "load: $(cat /proc/loadavg)"
  echo "frames=$FRAMES runs=$RUNS warmup=$WARMUP (stress uses frames/4)"
  echo "binary_sha256: $(sha256sum "$BIN" | cut -d' ' -f1)"
} > "$OUT/environment.txt"

for scenario in baseline workload stress; do
  n="$FRAMES"; [ "$scenario" = stress ] && n=$((FRAMES / 4))
  echo "== $scenario ($RUNS runs x $n frames)"
  "$BIN" --bench "$scenario" --frames "$n" --warmup "$WARMUP" --runs "$RUNS" --json > "$OUT/$scenario.json"
done
# Re-read throttling after the run: a non-zero value means results are suspect.
command -v vcgencmd >/dev/null 2>&1 && vcgencmd get_throttled >> "$OUT/environment.txt" || true
echo "results in $OUT"
