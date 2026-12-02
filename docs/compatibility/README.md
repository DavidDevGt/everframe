# Compatibility matrix

Rule: a platform is declared supported **only** if a build and a functional test exist. Results from a modern PC do not replace tests on limited hardware.

## Platforms

| Platform | Architecture | Status | Builds | Functional test | Version | Notes |
|---|---|---|---|---|---|---|
| Linux Desktop | x86_64 | Primary target | ✅ native, release + debug | ✅ unit tests + windowed run under Xvfb with injected key events (see below) | 0.1 (unreleased) | Never run on a physical X session; Xvfb only |
| Linux ARM64 | AArch64 | Target | ✅ cross-compiled (`cargo zigbuild`, release) | — **never executed** | 0.1 (unreleased) | No ARM hardware or emulator available; compiled only |
| Raspberry Pi | ARM64 | Target | — | — | — | Unverified. No Pi was available |
| Windows | x86_64 | Later | — | — | — | Unverified |
| Android | ARM64 | Later | — | — | — | Unverified |

Legend: ✅ verified · ⚠️ with limitations · ❌ does not work · — unverified.

## Tested devices

| Device | CPU | RAM | OS | Everframe version | Scenarios | Result | Report |
|---|---|---|---|---|---|---|---|
| Development PC (AMD Ryzen 7 9800X3D, 8 cores / 16 threads) | x86_64, 8C/16T | 60641 MiB | Linux 7.0.0-44-generic | 0.1 (unreleased) | headless benchmarks (baseline, workload, stress at 3 resolutions) and a windowed demo run under Xvfb | Pass; numbers in [BENCHMARKS.md](../../BENCHMARKS.md) | not filed as a public report |

## Known limitations

Every limitation discovered is recorded here.

- **ARM64 is compiled, not run.** The aarch64 ELF links (Zig 0.13.0 as linker), but no instruction of it has executed. Any claim about ARM64 or Raspberry Pi behaviour would be a guess. `qemu-user` was not installed; the hosted ARM64 job in `.github/workflows/ci.yml` would run the tests natively but has never run.
- **The only fast machine tested is a very fast desktop CPU.** Results do not predict a Raspberry Pi Zero 2 W or other low-power hardware (*hypothesis*: they will be much slower; unmeasured).
- **Presentation** goes through X11 only (`minifb`); the Wayland feature and other OSes are unverified.
- The windowed test ran against **Xvfb** (no GPU, no compositor, shared-memory X). Real displays, vsync and window managers were not exercised.
- Keyboard is polled once per frame; a key pressed and released between two polls is missed.
- No audio, no gamepad, no touch, no image-file loading in 0.1.
- 1% low figures on a desktop OS depend on scheduler noise; no CPU isolation was used.

## How the x86_64 functional test was done

1. `cargo test --workspace` (renderer tests are headless).
2. Real window under a virtual X server (Xvfb, 1024×768×24): the demo was started, key events were injected with the XTest extension (D held, Space, F2, F1, Esc), the screen was captured with `xwd`, and the process exit code after Esc was checked (0). Observed: the hero moved and the camera scrolled, the jump was visible, F2 switched to 960×540 internal resolution, the overlay toggled. The driver script is not part of the repository yet (`<TBD: add as a tracked test script>`).

## How to contribute

[Report format](reporting.md). Real-hardware tests are among the most valuable contributions.
