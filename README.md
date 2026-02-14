# Fractal Flames

An iterated function system (IFS) fractal renderer for the [Precursor](https://precursor.dev) handheld, generating classic fractals via the chaos game algorithm on the 336×536 monochrome 1-bit display.

## Features

- **8 classic fractals** — Barnsley Fern, Sierpinski Triangle/Carpet, Dragon Curve, Koch Snowflake, Crystal, Maple Leaf, Tree
- **Adjustable iterations** — 10K to 200K chaos game iterations
- **Hardware TRNG** — Seeded from Precursor's true random number generator
- **Run-length bitmap display** — Efficient rendering of dense point clouds
- **16.16 fixed-point** — All transform math in integer arithmetic

## Presets

| Name | Transforms | Description |
|------|-----------|-------------|
| Barnsley Fern | 4 | Classic fern fractal |
| Sierpinski Triangle | 3 | Self-similar triangle |
| Sierpinski Carpet | 8 | Square fractal with holes |
| Dragon Curve | 2 | Heighway dragon |
| Koch Snowflake | 4 | Snowflake boundary curve |
| Crystal | 3 | Golden ratio crystal |
| Maple Leaf | 4 | Leaf-shaped attractor |
| Tree | 3 | Binary tree fractal |

## Controls

| Key | Action |
|-----|--------|
| Up/Down | Browse presets / adjust iterations in viewer |
| Left/Right | Adjust iteration count in gallery |
| Enter | Render fractal / return to gallery |
| Menu | Quit |

## Architecture

- `ifs.rs` — Affine transforms, chaos game algorithm, 8 presets with weighted transforms, bitmap rendering
- `app.rs` — 2-state machine (Gallery → Viewing), iteration adjustment
- `ui.rs` — Gallery list, run-length bitmap display
- `main.rs` — Xous event loop with TRNG

---

## Development

This app was developed using the methodology described in [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit) — an LLM-assisted approach to Precursor app development on macOS ARM64.

---

## Author

Made by Tyler Colby — [Colby's Data Movers, LLC](https://colbysdatamovers.com)

Contact: [tyler@colbysdatamovers.com](mailto:tyler@colbysdatamovers.com) | [GitHub Issues](https://github.com/tbcolby/precursor-flames/issues)

---

## License

Licensed under the Apache License, Version 2.0.

See [LICENSE](LICENSE) for the full text.
