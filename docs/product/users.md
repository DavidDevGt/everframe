# Users and use cases

## Primary users

### A. Independent developers
People creating 2D games, interactive experiences, educational tools or small graphical applications.
Need: a predictable runtime, simple APIs, control over memory and performance, small distributions, no mandatory external services.

### B. Students and educators
People learning programming, computer graphics and game development.
Need: readable code, accessible documentation, small examples, the ability to experiment on modest hardware, freedom to modify the engine.

### C. Old-hardware and ARM communities
People maintaining old computers, Raspberry Pis and low-power devices.
Need: real (not just theoretical) compatibility, reproducible builds, documented memory consumption, rendering without a modern GPU, tests on physical hardware.

### D. Tool developers
People building interfaces, visualizers, simulators, multimedia and 2D software.
Need: sprite and geometry rendering, animation, input and audio, Rust integration, an extensible architecture.

## Use cases

1. Create a 2D platformer for PC and ARM.
2. Run a game on a resource-limited computer.
3. Build a graphical application without embedding a full engine.
4. Develop an educational experience on a Raspberry Pi.
5. Learn how a 2D renderer works by reading its implementation.
6. Port a project between architectures without redesigning the whole application.

## Expected developer experience

A developer should be able to: install the tools, create a minimal project, build it, run it offline, draw a sprite, read input, create an animation, query performance metrics and distribute their application.
