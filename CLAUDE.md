# Fractal Flames — Build Notes

## What This Is
IFS fractal renderer for Precursor using the chaos game algorithm with weighted affine transforms.

## Key Decisions
- **Chaos game**: Random iteration (pick transform by weight, apply, plot). Simple to implement, produces high-quality fractals with enough iterations.
- **16.16 fixed-point transforms**: All affine coefficients in fixed-point. fpf() helper converts thousandths to FP at compile time.
- **Weighted selection**: Each transform has a probability weight (0..1000). Barnsley Fern stem is weight=10, main leaf is weight=850.
- **LCG PRNG**: Seeded from TRNG, then deterministic LCG for iteration. 50K iterations is default, up to 200K.
- **Bitmap + run-length**: Same pattern as Moiré — full bitmap then horizontal run display.
- **Transient skip**: First 20 iterations skipped (transient before attractor converges).

## Architecture
- 2 states: Gallery, Viewing
- 8 presets, all transforms defined as static arrays
- ifs.rs is self-contained, testable without Xous
