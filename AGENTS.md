# Fractal Flames — Agent Evolution Report

## Agents Used
1. **ideation.md** — IFS fractal selection, chaos game concept
2. **architecture.md** — Transform representation, rendering pipeline
3. **graphics.md** — Bitmap rendering, run-length display (reused from Moiré)
4. **randomness.md** — TRNG seed, LCG for chaos game iteration
5. **encoding.md** — Fixed-point transform coefficients

## New Patterns
- **Chaos game algorithm**: Random IFS iteration with weighted transform selection. Simple loop: pick transform, apply affine, plot point. Converges to attractor after ~20 iterations.
- **Weighted transform selection**: Cumulative weight lookup for non-uniform probability. Critical for fractals like Barnsley Fern where different parts have different density.
- **Compile-time fixed-point constants**: `const fn fpf(thousandths: i32) -> i32` converts human-readable values to 16.16 FP at compile time. Makes transform definitions readable.

## Metrics
| Metric | Value |
|--------|-------|
| Source files | 4 |
| Estimated LOC | ~800 |
| States | 2 |
| IFS presets | 8 |
| Max iterations | 200,000 |
| Toolkit agents used | 5 of 12 |
