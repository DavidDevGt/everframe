# Glossary

| Term | Definition |
|---|---|
| **ADR** | Architecture Decision Record: a record of an architectural decision. |
| **Alpha blending** | Mixing a source pixel with the destination according to its opacity. |
| **Backend** | A concrete rendering implementation (software, legacy GPU, modern GPU). |
| **Batching** | Grouping compatible operations to reduce state changes and repeated work. |
| **Bilinear** | Scaling that interpolates between 4 neighboring pixels; smoother, costlier. |
| **Clipping** | Restricting drawing to an allowed region. |
| **CPU-first** | Principle: CPU rendering is a core capability; the GPU only accelerates. |
| **Dirty rectangles** | Technique that redraws only modified regions. Enabled by profile and measurement. |
| **Fixed timestep** | Simulation advancing in constant-duration steps, decoupled from rendering. |
| **Framebuffer** | Memory holding the internal image before it is presented to the window. |
| **Internal resolution** | Size of the logical framebuffer, independent of window size. |
| **MVP** | Everframe Runtime 0.1.0. |
| **1% low** | FPS (or frame time) representative of the worst 1% of frames; measures stutter. |
| **Nearest-neighbor** | Scaling that copies the closest pixel; sharp and cheap. |
| **Render commands** | Intermediate list of draw orders, separating preparation from execution. |
| **Revival** | Community initiative for reusing hardware. |
| **RFC** | Public proposal for a significant change. |
| **RSS / resident memory** | Physical memory occupied by the process. |
| **Spritesheet** | Image containing several frames or sprites. |
| **Tilemap** | Level built from a grid of reusable tiles. |
