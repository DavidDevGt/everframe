# Input and platform

Covers PRD §6.3, §6.4 and §8. Status: proposal.

## Unified input model

Applications query a consistent state regardless of the physical device:

- **State**: `is_down(key)`, `just_pressed(key)`, `just_released(key)`, mouse position and buttons.
- **Actions**: configurable mapping of inputs to logical actions (`"jump"`, `"move_left"`).
- **Window events**: close, resize, focus, suspend.
- State is sampled **per simulation tick** to keep determinism and allow record/replay.

| Device | Priority |
|---|---|
| Keyboard | P0 |
| Mouse | P0 |
| Window events | P0 |
| Gamepad | P0 where the platform allows |
| Touch | Expansion |

## Platform layer

Responsible for: creating the window, receiving events, presenting the framebuffer, providing monotonic time and (optionally) audio.

### Candidates

| Option | Pros | Cons / to evaluate |
|---|---|---|
| SDL2 | Mature, window+input+audio, very portable | C dependency, distribution size, ARM linking |
| winit + softbuffer | Pure Rust, light | Gamepad and audio need other crates; maturity on older platforms |
| Own minimal layer (X11/Wayland/Win32) | Maximum control | High maintenance cost |

**Decision:** pending benchmark (see [ADR-0005](decisions/0005-platform-layer.md)). Criteria: builds on x86_64 and ARM64, binary size, presentation latency, support on older distributions, license, maintenance.

## Abstraction

The core only knows traits (`Window`, `Presenter`, `EventSource`, `Clock`, `AudioOutput`); this allows replacing the layer without touching the runtime and testing headless.

## Presentation

Upload the scaled framebuffer to the window with the fewest copies. Strategies to measure: direct blit to the window surface vs. a simple texture. The software backend must not require 3D acceleration.

## Audio (P1, optional)

Effects, music, volume, pause, basic channel mixing. Disabled via the `audio` feature for builds that don't need it.

## Platforms

See the [compatibility matrix](../compatibility/README.md). Order: Linux x86_64 → Linux ARM64 → Raspberry Pi → Windows → Android.
