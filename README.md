# IFS Fractals (flames)

Iterated function system fractals for the [Precursor](https://precursor.dev) handheld. Eight classic attractors are drawn with the chaos game on the 1-bit display, fitted to the screen and rendered progressively.

Version 0.2. Not yet run on Renode or hardware: `capture.py` is written but unrun.

This app draws plain affine IFS attractors. It does not implement fractal-flame variations or log-density colouring, so it is not Scott Draves's "flame" algorithm (the repository keeps its original name).

## Features

- Eight presets: Barnsley Fern, Sierpinski Triangle and Carpet, Dragon Curve, Koch Snowflake, Crystal, Maple Leaf, Tree.
- Each preset is measured with a short deterministic pre-pass and fitted to the drawing area with one uniform scale, centred, so shapes keep their proportions and none runs off screen.
- 10K to 200K chaos-game iterations. The render runs in slices of 4,000 iterations from a pump (40 ms apart), so the keys stay responsive and the picture builds up on screen. Raising the iteration count while viewing continues the same picture; lowering it restarts.
- The point sequence is seeded from the hardware TRNG on start and again with `N` (a different random walk over the same attractor). The seed only varies the picture; it is not used for anything secret.
- The pump runs only while a render is in progress and the app is in front.

## Keys

Every screen leaves with Backspace or F4 (the `∴` menu key belongs to the OS).

| Screen | Keys |
|--------|------|
| Gallery | Up/Down choose a preset, Left/Right change iterations, Enter render, Backspace/F4 leave the app |
| Viewer | Up/Down more/fewer iterations, N or F1 new seed, Left/Enter/Backspace/F4 back to the gallery |

## Storage

Nothing is saved.

## Layout

```
core/          flames-core: presets, viewport fitting, sliced chaos game, state machine (16 tests)
src/main.rs    registration, render pump, message routing
src/app.rs     keys -> core, drawing
```

Building: `bin/integrate --xous-root <xous-core> --grade <this repo>` from [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit). Host tests: `cd core && cargo test`. Manifest: `manifest-fragment.json`, key `flames` (GAM app name `gam::APP_NAME_FLAMES`).

## Fixed from the 0.1 audit

- Viewport hard-wired to the unit square: four of eight presets were clipped or invisible (the fern put 0.8% of its points on screen). Tests now require more than 99.5% of points on screen for every preset, and that the attractor fills at least 90% of the limiting dimension.
- x and y were scaled independently (stretched triangle and carpet): one uniform scale, tested on the carpet (square) and triangle (height/width 0.866).
- The whole render ran inside the key handler: now 4,000 iterations per pump message.
- Weighted selection used `% total_weight` of an LCG; it now uses the unbiased `entropy::below` over `SimRng`, and a test checks that each transform is chosen exactly `weight` times over the weight range. A zero total weight can no longer divide by zero (`Sampler` clamps, and a test requires every preset to sum to 1000).
- One GAM call per pixel run on every redraw, and a full redraw on every focus change: progressive drawing plots only new pixels in batched GAM messages; a full redraw replays horizontal runs.
- Apple PUA arrows, `∴` as quit, `terminate_process`, `UxType::Chat`, hard-coded 336x536 layout, wrong `target_os` gate: replaced by appkit keys, `relinquish_focus`, a framebuffer app sized from the canvas.
- Doc comment and unused import errors.

## Limitations

- 1-bit points only: a 200K-iteration picture looks denser than a 50K one only where the attractor has more distinct pixels to fill; there is no density shading.
- A full redraw (after switching away and back) issues one GAM rectangle per horizontal run; scattered point clouds such as the fern take a moment.
- The viewport comes from an 8,000-iteration pre-pass padded by 2%; the rarest extreme points can fall just outside and are clipped.

## Author

Made by Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Apache-2.0, see [LICENSE](LICENSE).
