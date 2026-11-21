# IFS Fractals (flames): agent notes

- Package `flames`; GAM app name `gam::APP_NAME_FLAMES` (manifest key `flames`, context name "IFS Fractals"); xous-names server `_IFS Fractals_`.
- `core/` (`flames-core`) holds presets, `measure` + `Viewport::fit`, the sliced `Render` and the `Model` state machine, with no Xous dependencies. Run `cd core && cargo test`.
- Randomness is `entropy::SimRng` seeded from the TRNG (picture variety only, never secrets).
- `src/` is the shell: `UxType::Framebuffer`, raw keys, a 40 ms pump that runs only while rendering in the foreground, progressive drawing with `Screen::fill_rects`.
- Gate: `xous-dev-toolkit/bin/integrate --xous-root <tree> --grade <repo>`.
