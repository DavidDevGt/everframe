# Game loop and timing

Covers PRD §6.6 and §6.2. Status: proposal.

## Goal

Game logic must not depend on how many FPS the device achieves.

## Model: fixed timestep with accumulator

```text
accumulator += min(real_dt, MAX_FRAME_TIME)
while accumulator >= step:
    simulate(step); accumulator -= step   (max MAX_STEPS per frame)
alpha = accumulator / step
render(interpolate(prev_state, curr_state, alpha))
```

## Configurable parameters

| Parameter | Description | Proposed initial value |
|---|---|---|
| `tick_rate` | Simulation frequency | 60 Hz |
| `max_frame_time` | Cap on `real_dt` (protects against system pauses, suspend, window dragging) | 250 ms |
| `max_steps_per_frame` | Avoids the "spiral of death" on slow machines | 5 |
| `interpolation` | Enable visual interpolation | on |
| `frame_cap` | FPS limit / vsync | configurable |

Initial values are hypotheses to validate on real hardware.

## Behavior on slow machines

If rendering takes longer than the step, steps beyond `max_steps_per_frame` are dropped (the simulation slows down instead of freezing) and the event is recorded in the metrics. This must be visible to the developer, never silent.

## Determinism

- The simulation only receives a constant `step`, never real time.
- Random numbers come from an in-house RNG with an explicit seed.
- Update order is stable.
- Inputs are sampled per tick and can be recorded/replayed (useful for tests and benchmarks).
- Known limit: floating-point operations may differ across architectures; the determinism guarantees between x86_64 and ARM64 will be documented.

## Animation

- Advances with simulation time, not render time.
- Supports: looping, one-shot, pause/resume, configurable speed, per-frame events, basic interpolation.
- Frame events are emitted inside the tick so they are deterministic.

## Metric timing

Simulation, command emission, backend execution, presentation and total frame time are measured separately.
