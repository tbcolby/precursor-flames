# IFS Fractals (flames): agent notes

- Package `flames`; GAM app name `gam::APP_NAME_FLAMES` (manifest key `flames`, context name "IFS Fractals"); xous-names server `_IFS Fractals_`.
- `core/` (`flames-core`) holds the maps, wild ones, `View`/`Drawing` (deterministic, sliced, culled) and the `Model`, with no Xous dependencies. Run `cd core && cargo test`.
- A fractal's `door` must be a map that keeps shapes (turn and scale only), or falling jumps once a lap.
- `wild(number)` must keep giving the same figure.
- `src/` is the shell: `UxType::Framebuffer`, raw keys, pump while something grows or falls, TRNG read only for a new one.
- Gate: `xous-dev-toolkit/bin/integrate --xous-root <tree> --grade <repo>`.
