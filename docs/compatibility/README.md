# Compatibility matrix

Rule: a platform is declared supported **only** if a build and a functional test exist. Results from a modern PC do not replace tests on limited hardware.

## Status vocabulary

Each cell uses exactly one of these, and a state implies **only** itself:

| State | Meaning |
|---|---|
| Not tested | Nothing was attempted |
| Cross-compiled | A binary was produced on another machine; never executed |
| Built | Compiled on that platform itself |
| Executed | The binary ran there (any output), without functional checks |
| Functionally verified | A defined functional test passed there (window, input, demo behaviour) |
| Performance measured | Benchmarks per [BENCHMARKS.md](../../BENCHMARKS.md) were run there and are filed |

Emulation (QEMU) and virtual displays (Xvfb) are always labelled as such and never count as physical hardware.

## Platforms

Evidence is for commit `209a4bb` + the uncommitted 0.2-dev working tree (see "Tested devices" for exact versions).

| Platform | Architecture | Highest state reached | Evidence | Not yet reached |
|---|---|---|---|---|
| Linux desktop, X11 | x86_64 | Performance measured (headless) · Functionally verified (**Xvfb + openbox virtual display**, not a physical X session) | `cargo test --workspace`; `scripts/xvfb-functional-test.py`; benchmarks below | Physical display, vsync, real window managers other than openbox |
| Linux | AArch64 | **Performance measured (headless)** on the Raspberry Pi Zero 2 W below. Also cross-compiled from x86_64 (`cargo zigbuild`, ELF aarch64) | Native build and 98 tests on the device; benchmark protocol 3 scenarios x 5 runs; screenshots bit-identical to x86_64 | **Functionally verified on a virtual display (Xvfb + openbox) only**: windowed demo, mouse, resize, focus, Esc. Not tested: a physical display. Measured on the Pi: 0 allocations per frame (workload, `alloc-stats`) |
| Raspberry Pi Zero 2 W Rev 1.0 (reference device) | AArch64, BCM2837 x4 at 1.0 GHz, 415 MiB usable RAM | **Performance measured (headless)**; Built; Executed (unit and integration tests) | Commit `a8580f2`, 2026-12-03 UTC | **Functionally verified** on a virtual display (5/5 checks) and for renderer output (hash equal to x86_64 for 2 scenes). A physical display was never used |
| Windows | x86_64 | Not tested | — | — |
| macOS | any | Not tested | — | — |
| Android | AArch64 | Not tested | — | — |

## Tested devices

| Device | CPU / RAM | OS | Toolchain | Config | State | Result |
|---|---|---|---|---|---|---|
| Development PC | AMD Ryzen 7 9800X3D (8C/16T) / 60641 MiB | Linux 7.0.0-44-generic x86_64 | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, release (thin LTO, codegen-units 1) | headless, single-thread, seed 1, 320x180, 600 frames, 60 warm-up, 5 runs, governor `performance` | Performance measured | See "Results: 0.2-dev" in [BENCHMARKS.md](../../BENCHMARKS.md) |
| Development PC, virtual display | same, Xvfb 1280x800 + openbox | same | same | `first-world --log-events --overlay`, XTest-injected click, resize, focus loss/regain with a held key, Esc | Functionally verified (virtual) | 5/5 checks passed, 2026-12-02 |
| Raspberry Pi Zero 2 W Rev 1.0 | BCM2837 (Cortex-A53) x4, 1.0 GHz fixed (`ondemand`, cur = max), 415 MiB (425116 kB) + 415 MiB swap | Debian GNU/Linux 13 (trixie) aarch64, kernel 6.18.50+rpt-rpi-v8 | native `cargo 1.100.0`, release (thin LTO, codegen-units 1), build `-j1` (5 min 40 s) | headless, single thread, seed 1, 320x180, `scripts/bench-protocol.sh` FRAMES=1200 (stress 300) RUNS=5 WARMUP=120; `throttled=0x0` before and after; 48.3 °C at start (end temperature not recorded) | Performance measured (headless); Built; Executed | See "Results: Raspberry Pi Zero 2 W" in [BENCHMARKS.md](../../BENCHMARKS.md). Raw files archived in [docs/performance/results/](../performance/results/2026-12-03-a8580f2e0e77-raspberry-pi-zero-2-w/README.md) |
| Raspberry Pi Zero 2 W Rev 1.0 (same device), virtual display | same | same OS; Xvfb + openbox installed with `apt --no-install-recommends` | binary built from `a8580f2`, test script from `249c20c`; `TEST_SLOW=3`; `first-world --log-events --overlay`; XTest click, resize to 700x500, focus loss/regain with a held key, Esc | Functionally verified (virtual display) | 5/5 checks passed, same events as on x86_64 (`click 93,108`, `resize 700x500`, focus lost with 0 keys held, focus gained with 1 held). Peak RSS: Xvfb 16056 kB, openbox 18432 kB, demo 7996 kB; MemAvailable 240000 kB at the end. 2026-12-03 |
| Development PC, qemu / Docker ARM64 | — | — | — | binfmt for aarch64 is **not** registered; no image run | Not tested | — |

## How to produce the remaining ARM64 results

Done on 2026-12-03: native build, tests, headless benchmark protocol, screenshot hashes, and the windowed functional test on a virtual display. **Still pending:** a run on a physical display, the presentation cost (`--window` benchmark) and the `alloc-stats` run. On the device (no Rust needed if you copy the cross-built binary and `assets/`):
```sh
# build on x86_64:  cargo zigbuild --release --target aarch64-unknown-linux-gnu -p first-world
# copy (you choose the method), then on the device:
./first-world --assets ./assets --log-events --overlay     # interactive check (needs a display)
FRAMES=1200 RUNS=5 scripts/bench-protocol.sh ./first-world  # JSON + environment.txt
```
Then file the report per [reporting.md](reporting.md). Check `environment.txt` for throttling (`get_throttled` must be `0x0`) before trusting numbers.

## Known limitations

Every limitation discovered is recorded here.

- **ARM64 windowed path: virtual display only.** Window creation, keyboard, mouse, resize and focus ran on the Pi against Xvfb + openbox, never against a physical display, real window manager or GPU path. Presentation cost on Xvfb was measured (about 11.3 ms per frame at a 960x540 window, see [BENCHMARKS.md](../../BENCHMARKS.md)); on a physical display it was not. The cross-built aarch64 binary (Zig as linker) was not the one measured: the Pi build was native. `qemu-user` was not installed; the hosted ARM64 job in `.github/workflows/ci.yml` would run the tests natively but has never run.
- **One low-power device only.** The Raspberry Pi Zero 2 W was measured; other ARM boards and old x86 machines were not, and the desktop numbers do not predict them.
- **Presentation** goes through X11 only (`minifb`); the Wayland feature and other OSes are unverified.
- The windowed test ran against **Xvfb** (no GPU, no compositor, shared-memory X). Real displays, vsync and window managers were not exercised.
- Keyboard, mouse, size and focus are polled once per frame; a key pressed and released between two polls is missed. There are no queued events.
- **Gamepad: not available** through `minifb` 0.28 (no joystick API). Not faked; would need a different or additional backend (see [input-platform](../architecture/input-platform.md)). No audio, no touch, no mouse wheel.
- PNG is the only image format. `minifb` 0.28 panics (`expect`) inside its X11 resize path if image allocation fails; not reproducible here, noted as a backend risk.
- 1% low figures on a desktop OS depend on scheduler noise; no CPU isolation was used.

## How the x86_64 functional test was done

1. `cargo test --workspace` (renderer tests are headless).
2. Real window under a virtual X server (Xvfb, 1024×768×24): the demo was started, key events were injected with the XTest extension (D held, Space, F2, F1, Esc), the screen was captured with `xwd`, and the process exit code after Esc was checked (0). Observed: the hero moved and the camera scrolled, the jump was visible, F2 switched to 960×540 internal resolution, the overlay toggled. The 0.1 driver script was not kept; since 0.2-dev the test is tracked as `scripts/xvfb-functional-test.py` and also covers mouse, resize and focus.

## How to contribute

[Report format](reporting.md). Real-hardware tests are among the most valuable contributions.
