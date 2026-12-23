# IFS Fractals (flames)

Figures made of smaller copies of themselves, for the [Precursor](https://precursor.dev) handheld. A fern grows leaf by leaf when it opens. Then bend it, fall into it for ever, or press N and grow a plant or a crystal that you may be the first to see.

Not tested on a real device. Checked with the Xous image in an emulator, clippy, lint and host tests; `capture.py` has not been run.

This app draws plain affine iterated function systems. It is not Scott Draves's "flame" algorithm (the repository keeps its original name).

## What there is

- Eight known ones: fern, Sierpinski's triangle and carpet, tree, dragon, Koch's snowflake, crystal, maple leaf.
- **A new one (N).** A random number makes a plant (a stem, the rest of the plant a little higher up, two or three twigs) or a crystal (three to seven copies round a middle). 100,000 of them, each with its number.
- **Falling into it (Enter).** Every one has a door: a copy that keeps its shape, only smaller and turned. The picture turns and grows about the door's fixed point until the copy has taken the place of the whole, and so on without end.
- **Bending (Up/Down).** Every copy is turned a little further than the one it is in, so a small turn curls the whole figure. Stems stay upright.
- Left alone it falls by itself, and after a while the next one grows, a known one and a new one in turn. After about 12,000 ticks everything rests to save the battery; any key wakes it.

## How it works

- No chaos game any more: the figure is gone through copy by copy until one is as small as a dot, so nothing is left to chance, edges are clean and holes stay empty. Copies outside the picture are left out with everything in them, which is why falling costs the same at any depth.
- Copies that overlap are not drawn again where a dot is dark already.
- 16,000 copies a tick at most, so keys stay responsive. While falling a frame is shown when it is complete.
- The figure is measured first and fitted into the screen with one scale.
- 16.16 fixed point throughout. Only dots that changed are painted.

## Keys

| Keys | |
|---|---|
| N or Space | grow a new one |
| Left/Right | the known ones |
| Up/Down | bend |
| Enter | fall into it, stop, fall on |
| R or F1 | grow this one again |
| Backspace or F4 | leave |

The `∴` menu key belongs to the OS.

## Storage

Nothing is saved.

## Layout

```
core/src/ifs.rs     the figures, new ones, drawing, falling
core/src/raster.rs  one-bit picture, what is different between two
core/src/model.rs   growing, falling, the show, keys
core/src/tests.rs   fit, endless falling, new ones, bending, keys
src/main.rs         registration, pump, message routing
src/app.rs          keys -> core, drawing
```

Building: `bin/integrate --xous-root <xous-core> --grade <this repo>` from [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit). Host tests: `cd core && cargo test`. Manifest: `manifest-fragment.json`, key `flames` (GAM app name `gam::APP_NAME_FLAMES`).

## Limitations

- The maple leaf's copies are squeezed as well as turned, so its picture jumps a little once a lap while falling.
- Very bushy plants and the maple leaf take a second or two to grow, and half a second or more for a frame of falling.
- Numbers of new ones can't be typed in.

## Author

Made by Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Apache-2.0, see [LICENSE](LICENSE).
