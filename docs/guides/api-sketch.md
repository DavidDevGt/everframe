# API sketch

Conceptual only: **not** an implemented interface nor a final design decision.

## Principles
- Simple for a Rust developer; small surface area.
- Explicit resources and memory; no hidden allocations in the frame callback.
- Backend-agnostic: game code never mentions a backend beyond configuration.
- Errors are values (`Result`), understandable and local.

## Sketch
```rust
let mut app = App::new()
    .title("Demo")
    .resolution(640, 360)
    .tick_rate(60)
    .scale_mode(ScaleMode::NearestKeepAspect)
    .renderer(Renderer::Software)
    .memory_budget(Budget::mib(64))
    .build()?;

let hero = app.assets().load_spritesheet("assets/hero.png", "assets/hero.ron")?;

app.run(
    |sim, input| {                         // fixed-step update
        if input.is_down(Key::Right) { sim.hero.x += 1.0; }
        Ok(())
    },
    |frame, alpha| {                       // render, interpolated
        frame.clear(Color::BLACK);
        frame.draw_sprite(hero, sim.hero.lerp(alpha));
        Ok(())
    },
)
```

Open questions are tracked in the [architecture overview](../architecture/README.md#open-questions).
