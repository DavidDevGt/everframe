# Getting started (planned)

Goal (PRD §10.2): install the tools, create a project, build it, run it offline, draw a sprite, read input, animate, query metrics and distribute.

## 1. Prerequisites
- Rust stable toolchain (MSRV to be defined).
- Platform libraries required by the chosen window layer (see [ADR-0005](../architecture/decisions/0005-platform-layer.md)).
- No GPU, account or network connection required to run.

## 2. Create a project *(planned)*
```sh
cargo new my-game && cd my-game
cargo add everframe   # not yet published
```

## 3. Hello world *(conceptual)*
```rust
use everframe::prelude::*;

fn main() -> Result<()> {
    let mut app = App::new()
        .title("Everframe Demo")
        .resolution(640, 360)
        .renderer(Renderer::Software)
        .build()?;

    app.run(|frame| {
        frame.clear(Color::BLACK);
        frame.draw_sprite("hero", Vec2::new(120.0, 90.0));
        Ok(())
    })
}
```

## 4. Next steps
Read input, play an animation, show the performance overlay, and run the [benchmarks](../../BENCHMARKS.md) on your own hardware.
