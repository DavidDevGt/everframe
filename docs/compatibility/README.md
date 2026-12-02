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
| Linux | AArch64 | **Cross-compiled** (`cargo zigbuild`, release, ELF aarch64, 2026-12-02) | `file` shows `ELF 64-bit LSB pie executable, ARM aarch64` | Executed, functionally verified, performance measured: **no ARM hardware or emulator was reachable**. Commands ready: `scripts/bench-protocol.sh` |
| Raspberry Pi Zero 2 W (reference device) | AArch64, Cortex-A53 x4, 512 MB | **Not tested** | — | Everything |
| Windows | x86_64 | Not tested | — | — |
| macOS | any | Not tested | — | — |
| Android | AArch64 | Not tested | — | — |

## Tested devices

| Device | CPU / RAM | OS | Toolchain | Config | State | Result |
|---|---|---|---|---|---|---|
| Development PC | AMD Ryzen 7 9800X3D (8C/16T) / 60641 MiB | Linux 7.0.0-44-generic x86_64 | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, release (thin LTO, codegen-units 1) | headless, single-thread, seed 1, 320x180, 600 frames, 60 warm-up, 5 runs, governor `performance` | Performance measured | See "Results: 0.2-dev" in [BENCHMARKS.md](../../BENCHMARKS.md) |
| Development PC, virtual display | same, Xvfb 1280x800 + openbox | same | same | `first-world --log-events --overlay`, XTest-injected click, resize, focus loss/regain with a held key, Esc | Functionally verified (virtual) | 5/5 checks passed, 2026-12-02 |
| Development PC, qemu / Docker ARM64 | — | — | — | binfmt for aarch64 is **not** registered; no image run | Not tested | — |

## How to produce the pending ARM64 result

On the device (no Rust needed there), after copying the cross-built binary and `assets/`:
```sh
# build on x86_64:  cargo zigbuild --release --target aarch64-unknown-linux-gnu -p first-world
# copy (you choose the method), then on the device:
./first-world --assets ./assets --log-events --overlay     # interactive check (needs a display)
FRAMES=1200 RUNS=5 scripts/bench-protocol.sh ./first-world  # JSON + environment.txt
```
Then file the report per [reporting.md](reporting.md). Check `environment.txt` for throttling (`get_throttled` must be `0x0`) before trusting numbers.

## Known limitations

Every limitation discovered is recorded here.

- **ARM64 is cross-compiled, not run.** (Unchanged in 0.2-dev.) The aarch64 ELF links (Zig 0.13.0 as linker), but no instruction of it has executed. Any claim about ARM64 or Raspberry Pi behaviour would be a guess. `qemu-user` was not installed; the hosted ARM64 job in `.github/workflows/ci.yml` would run the tests natively but has never run.
- **The only fast machine tested is a very fast desktop CPU.** Results do not predict a Raspberry Pi Zero 2 W or other low-power hardware (*hypothesis*: they will be much slower; unmeasured).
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
