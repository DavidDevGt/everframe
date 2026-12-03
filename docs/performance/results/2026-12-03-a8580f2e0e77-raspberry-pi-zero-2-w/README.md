# Raspberry Pi Zero 2 W: benchmark protocol results, 2026-12-03

Raw output of `scripts/bench-protocol.sh` (`FRAMES=1200 RUNS=5 WARMUP=120`; stress uses 300 frames), copied unmodified from the device. Interpretation, conditions and comparison with x86_64 are in [BENCHMARKS.md](../../../../BENCHMARKS.md#results-raspberry-pi-zero-2-w-first-real-hardware-measurement).

- Device: Raspberry Pi Zero 2 W Rev 1.0, Debian GNU/Linux 13 aarch64, kernel 6.18.50+rpt-rpi-v8, governor `ondemand` (current = max = 1 GHz).
- Software: Everframe 0.2.0-dev at commit `a8580f2e0e77`, clean tree, native release build.
- Files: `environment.txt` (`throttled=0x0` before and after), `baseline.json`, `workload.json`, `stress.json` (`schema` 1, 5 runs each).
- Not included: the windowed (Xvfb) runs, which were printed as text only, and the `alloc-stats` run (a separate build at commit `4471b7c`, see BENCHMARKS.md).
