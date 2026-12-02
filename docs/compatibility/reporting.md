# How to report a hardware test

1. Build in `release` following the [building guide](../guides/building.md).
2. Run the demo and the [Bench](../../BENCHMARKS.md) scenarios.
3. Open a "Compatibility report" issue or a PR adding a row to the matrix, including:

```markdown
**Device:** (model, year)
**CPU / architecture:**
**RAM:**
**GPU / driver (or "none"):**
**OS and version (kernel):**
**Everframe version / commit:**
**Rust (version) and how you built:**
**Platform layer (X11/Wayland/…):**
**Demo result:** works / limitations / fails
**Bench results:** (attach JSON)
**Conditions:** CPU governor, temperature, power
**Notes / problems:**
```

Negative reports are just as valuable.
