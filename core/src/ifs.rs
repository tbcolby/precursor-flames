//! Iterated function systems: affine presets, viewport fitting and a sliced
//! chaos game. All maths is 16.16 fixed point; nothing here touches Xous.
//!
//! The old renderer assumed every attractor lived in the unit square, so four
//! of the eight presets were mostly off screen (the fern put 0.8% of its
//! points on the display). Each render now measures the attractor with a short
//! deterministic pre-pass and fits it to the drawing area with one uniform
//! scale.

use precursor_appkit_core::entropy::{below, SimRng};

const FP_SHIFT: i32 = 16;
/// 1.0 in 16.16.
pub const FP_ONE: i32 = 1 << FP_SHIFT;

fn fp_mul(a: i32, b: i32) -> i32 { ((a as i64 * b as i64) >> FP_SHIFT) as i32 }

/// An affine map `(x, y) -> (a x + b y + e, c x + d y + f)`, coefficients in
/// 16.16, with a selection weight out of [`WEIGHT_TOTAL`].
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub e: i32,
    pub f: i32,
    pub weight: u32,
}

/// Every preset's weights sum to this.
pub const WEIGHT_TOTAL: u32 = 1000;

impl Transform {
    pub fn apply(&self, x: i32, y: i32) -> (i32, i32) {
        (fp_mul(self.a, x) + fp_mul(self.b, y) + self.e, fp_mul(self.c, x) + fp_mul(self.d, y) + self.f)
    }
}

/// A named IFS.
#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub transforms: &'static [Transform],
    /// Turned copies drawn: 1, or 3 for a figure made of three equal sides.
    pub copies: u32,
}

impl Preset {
    pub fn total_weight(&self) -> u32 { self.transforms.iter().map(|t| t.weight).sum() }
}

/// Thousandths to 16.16 (`fpf(500)` = 0.5).
const fn fpf(thousandths: i32) -> i32 { (thousandths as i64 * FP_ONE as i64 / 1000) as i32 }

const fn t(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, weight: u32) -> Transform {
    Transform { a, b, c, d, e, f, weight }
}

static BARNSLEY_FERN: [Transform; 4] = [
    t(0, 0, 0, fpf(160), 0, 0, 10),
    t(fpf(850), fpf(40), fpf(-40), fpf(850), 0, fpf(1600), 850),
    t(fpf(200), fpf(-260), fpf(230), fpf(220), 0, fpf(1600), 70),
    t(fpf(-150), fpf(280), fpf(260), fpf(240), 0, fpf(440), 70),
];

static SIERPINSKI_TRIANGLE: [Transform; 3] = [
    t(fpf(500), 0, 0, fpf(500), 0, 0, 333),
    t(fpf(500), 0, 0, fpf(500), fpf(500), 0, 333),
    t(fpf(500), 0, 0, fpf(500), fpf(250), fpf(433), 334),
];

static SIERPINSKI_CARPET: [Transform; 8] = [
    t(fpf(333), 0, 0, fpf(333), 0, 0, 125),
    t(fpf(333), 0, 0, fpf(333), fpf(333), 0, 125),
    t(fpf(333), 0, 0, fpf(333), fpf(666), 0, 125),
    t(fpf(333), 0, 0, fpf(333), 0, fpf(333), 125),
    t(fpf(333), 0, 0, fpf(333), fpf(666), fpf(333), 125),
    t(fpf(333), 0, 0, fpf(333), 0, fpf(666), 125),
    t(fpf(333), 0, 0, fpf(333), fpf(333), fpf(666), 125),
    t(fpf(333), 0, 0, fpf(333), fpf(666), fpf(666), 125),
];

static DRAGON_CURVE: [Transform; 2] = [
    t(fpf(500), fpf(-500), fpf(500), fpf(500), 0, 0, 500),
    t(fpf(-500), fpf(-500), fpf(500), fpf(-500), FP_ONE, 0, 500),
];

/// One side of the snowflake; [`Preset::copies`] draws the other two.
static KOCH_SIDE: [Transform; 4] = [
    t(fpf(333), 0, 0, fpf(333), 0, 0, 250),
    t(fpf(167), fpf(-289), fpf(289), fpf(167), fpf(333), 0, 250),
    t(fpf(167), fpf(289), fpf(-289), fpf(167), fpf(500), fpf(289), 250),
    t(fpf(333), 0, 0, fpf(333), fpf(667), 0, 250),
];

/// Hexaflake: a third-size copy at each corner of a hexagon and one in the middle.
static CRYSTAL: [Transform; 7] = [
    t(fpf(333), 0, 0, fpf(333), 0, 0, 142),
    t(fpf(333), 0, 0, fpf(333), 0, fpf(667), 143),
    t(fpf(333), 0, 0, fpf(333), 0, fpf(-667), 143),
    t(fpf(333), 0, 0, fpf(333), fpf(577), fpf(333), 143),
    t(fpf(333), 0, 0, fpf(333), fpf(-577), fpf(333), 143),
    t(fpf(333), 0, 0, fpf(333), fpf(577), fpf(-333), 143),
    t(fpf(333), 0, 0, fpf(333), fpf(-577), fpf(-333), 143),
];

static MAPLE_LEAF: [Transform; 4] = [
    t(fpf(140), fpf(10), 0, fpf(510), fpf(-80), fpf(-1310), 100),
    t(fpf(430), fpf(520), fpf(-450), fpf(500), fpf(1490), fpf(-750), 350),
    t(fpf(450), fpf(-490), fpf(470), fpf(470), fpf(-1620), fpf(-740), 350),
    t(fpf(490), 0, 0, fpf(510), fpf(20), fpf(1620), 200),
];

/// A trunk, two boughs that both start on it, and a small tree at the fork.
static TREE: [Transform; 4] = [
    t(0, 0, 0, fpf(500), 0, 0, 50),
    t(fpf(420), fpf(-420), fpf(420), fpf(420), 0, fpf(200), 400),
    t(fpf(420), fpf(420), fpf(-420), fpf(420), 0, fpf(200), 400),
    t(fpf(100), 0, 0, fpf(100), 0, fpf(200), 150),
];

pub static PRESETS: &[Preset] = &[
    Preset { name: "Barnsley Fern", transforms: &BARNSLEY_FERN, copies: 1 },
    Preset { name: "Sierpinski Triangle", transforms: &SIERPINSKI_TRIANGLE, copies: 1 },
    Preset { name: "Sierpinski Carpet", transforms: &SIERPINSKI_CARPET, copies: 1 },
    Preset { name: "Dragon Curve", transforms: &DRAGON_CURVE, copies: 1 },
    Preset { name: "Koch Snowflake", transforms: &KOCH_SIDE, copies: 3 },
    Preset { name: "Crystal", transforms: &CRYSTAL, copies: 1 },
    Preset { name: "Maple Leaf", transforms: &MAPLE_LEAF, copies: 1 },
    Preset { name: "Tree", transforms: &TREE, copies: 1 },
];

/// Index of the transform chosen by a draw `r` in `0..total weight`
/// (cumulative weights). Out-of-range draws select the last transform.
pub fn select(transforms: &[Transform], r: u32) -> usize {
    let mut cumulative = 0;
    for (i, tf) in transforms.iter().enumerate() {
        cumulative += tf.weight;
        if r < cumulative {
            return i;
        }
    }
    transforms.len().saturating_sub(1)
}

/// A third of a turn clockwise about the middle of the triangle that has the
/// unit side `(0,0)..(1,0)` on top.
fn third_turn((x, y): (i32, i32)) -> (i32, i32) {
    const C: (i32, i32) = (fpf(500), -fpf(289));
    const SIN60: i32 = 56_756;
    let (dx, dy) = (x - C.0, y - C.1);
    (C.0 - dx / 2 + fp_mul(SIN60, dy), C.1 - fp_mul(SIN60, dx) - dy / 2)
}

/// The chaos game: repeatedly pick a transform by weight and apply it.
pub struct Sampler {
    transforms: &'static [Transform],
    copies: u32,
    total: u32,
    x: i32,
    y: i32,
    rng: SimRng,
}

/// Iterations discarded while the point settles onto the attractor.
const TRANSIENT: u32 = 20;

impl Sampler {
    pub fn new(preset: &Preset, seed: u32) -> Self {
        let transforms = preset.transforms;
        let total = transforms.iter().map(|t| t.weight).sum::<u32>().max(1);
        let mut s = Self { transforms, copies: preset.copies.max(1), total, x: 0, y: 0, rng: SimRng::new(seed) };
        for _ in 0..TRANSIENT {
            s.advance();
        }
        s
    }

    fn advance(&mut self) {
        // SimRng never fails, so this cannot panic.
        let r = below(&mut self.rng, self.total).expect("SimRng is infallible");
        let (x, y) = self.transforms[select(self.transforms, r)].apply(self.x, self.y);
        self.x = x;
        self.y = y;
    }

    /// Next point of the attractor, 16.16.
    pub fn next_point(&mut self) -> (i32, i32) {
        self.advance();
        let mut p = (self.x, self.y);
        if self.copies > 1 {
            for _ in 0..below(&mut self.rng, self.copies).expect("SimRng is infallible") {
                p = third_turn(p);
            }
        }
        p
    }
}

/// Bounding box of an attractor, 16.16.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
}

/// Iterations in the measuring pre-pass.
const MEASURE_ITERATIONS: u32 = 8000;
/// Fixed so a preset always gets the same viewport whatever the render seed.
const MEASURE_SEED: u32 = 0x5EED_F1A3;

/// Measure a preset's attractor and pad it by 2% per side (the rare extremes a
/// short pre-pass misses are clipped, not wrapped).
pub fn measure(preset: &Preset) -> Bounds {
    let mut s = Sampler::new(preset, MEASURE_SEED);
    let (x0, y0) = s.next_point();
    let mut b = Bounds { min_x: x0, max_x: x0, min_y: y0, max_y: y0 };
    for _ in 0..MEASURE_ITERATIONS {
        let (x, y) = s.next_point();
        b.min_x = b.min_x.min(x);
        b.max_x = b.max_x.max(x);
        b.min_y = b.min_y.min(y);
        b.max_y = b.max_y.max(y);
    }
    let pad_x = (b.max_x - b.min_x) / 50;
    let pad_y = (b.max_y - b.min_y) / 50;
    Bounds { min_x: b.min_x - pad_x, max_x: b.max_x + pad_x, min_y: b.min_y - pad_y, max_y: b.max_y + pad_y }
}

/// Maps attractor coordinates to pixels with one uniform scale, centred, y up.
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    min_x: i32,
    max_y: i32,
    /// Pixels per unit, 16.16.
    scale: i64,
    off_x: i32,
    off_y: i32,
    pub width: i32,
    pub height: i32,
}

impl Viewport {
    pub fn fit(b: Bounds, width: i32, height: i32) -> Self {
        let bw = (b.max_x as i64 - b.min_x as i64).max(1);
        let bh = (b.max_y as i64 - b.min_y as i64).max(1);
        // pixels / units in 16.16: (px << 32) / (units_q16)
        let sx = ((width.max(1) as i64) << 32) / bw;
        let sy = ((height.max(1) as i64) << 32) / bh;
        let scale = sx.min(sy);
        let used_w = ((bw * scale) >> 32) as i32;
        let used_h = ((bh * scale) >> 32) as i32;
        Self {
            min_x: b.min_x,
            max_y: b.max_y,
            scale,
            off_x: (width - used_w) / 2,
            off_y: (height - used_h) / 2,
            width,
            height,
        }
    }

    /// Pixel for a point, or `None` if it falls outside the area.
    pub fn map(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let px = self.off_x as i64 + (((x as i64 - self.min_x as i64) * self.scale) >> 32);
        let py = self.off_y as i64 + (((self.max_y as i64 - y as i64) * self.scale) >> 32);
        if px < 0 || py < 0 || px >= self.width as i64 || py >= self.height as i64 {
            None
        } else {
            Some((px as i32, py as i32))
        }
    }
}

/// Chaos-game iterations per [`Render::step`] call. Bounds the work done in
/// one message so the UI stays responsive (the old code ran up to 200,000
/// iterations inside the key handler).
pub const SLICE: u32 = 4000;

/// A progressive render into a 1-bit bitmap.
pub struct Render {
    vp: Viewport,
    sampler: Sampler,
    bits: Vec<u8>,
    done: u32,
    target: u32,
    lit: u32,
}

impl Render {
    pub fn new(preset: &Preset, width: i32, height: i32, target: u32, seed: u32) -> Self {
        let vp = Viewport::fit(measure(preset), width, height);
        let bytes = (width.max(0) as usize * height.max(0) as usize).div_ceil(8);
        Self { vp, sampler: Sampler::new(preset, seed), bits: vec![0; bytes], done: 0, target, lit: 0 }
    }

    pub fn width(&self) -> i32 { self.vp.width }

    pub fn height(&self) -> i32 { self.vp.height }

    pub fn done(&self) -> u32 { self.done }

    pub fn target(&self) -> u32 { self.target }

    pub fn finished(&self) -> bool { self.done >= self.target }

    /// Pixels set so far.
    pub fn lit(&self) -> u32 { self.lit }

    /// Raise the iteration target; rendering continues where it stopped.
    pub fn extend(&mut self, target: u32) { self.target = self.target.max(target); }

    pub fn is_set(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.vp.width || y >= self.vp.height {
            return false;
        }
        let i = (y * self.vp.width + x) as usize;
        self.bits[i / 8] & (0x80 >> (i % 8)) != 0
    }

    /// Run at most [`SLICE`] iterations and append the pixels that turned on.
    /// Returns the number of iterations performed.
    pub fn step(&mut self, new_pixels: &mut Vec<(i32, i32)>) -> u32 {
        let n = SLICE.min(self.target.saturating_sub(self.done));
        for _ in 0..n {
            let (x, y) = self.sampler.next_point();
            if let Some((px, py)) = self.vp.map(x, y) {
                let i = (py * self.vp.width + px) as usize;
                let mask = 0x80 >> (i % 8);
                if self.bits[i / 8] & mask == 0 {
                    self.bits[i / 8] |= mask;
                    self.lit += 1;
                    new_pixels.push((px, py));
                }
            }
        }
        self.done += n;
        n
    }

    /// Horizontal runs `(y, x0, x1)` (inclusive) of set pixels, for a full redraw.
    /// One at a time, because a busy fractal has more runs than an app has memory for.
    pub fn runs(&self) -> impl Iterator<Item = (i32, i32, i32)> + '_ {
        let (mut x, mut y) = (0, 0);
        core::iter::from_fn(move || {
            while y < self.vp.height {
                while x < self.vp.width && !self.is_set(x, y) {
                    x += 1;
                }
                if x < self.vp.width {
                    let start = x;
                    while x < self.vp.width && self.is_set(x, y) {
                        x += 1;
                    }
                    return Some((y, start, x - 1));
                }
                (x, y) = (0, y + 1);
            }
            None
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: i32 = 336;
    const H: i32 = 440;

    /// Plot `n` points and return (on-screen fraction, min/max pixel x and y).
    fn plot(p: &Preset, seed: u32, n: u32) -> (f64, (i32, i32, i32, i32)) {
        let vp = Viewport::fit(measure(p), W, H);
        let mut s = Sampler::new(p, seed);
        let (mut on, mut ext) = (0u32, (i32::MAX, i32::MIN, i32::MAX, i32::MIN));
        for _ in 0..n {
            let (x, y) = s.next_point();
            if let Some((px, py)) = vp.map(x, y) {
                on += 1;
                ext = (ext.0.min(px), ext.1.max(px), ext.2.min(py), ext.3.max(py));
            }
        }
        (on as f64 / n as f64, ext)
    }

    /// Playtest: "Crystal" was one straight diagonal line, "Koch Snowflake" was a
    /// single side of one, and the tree's boughs hung in the air beside it.
    #[test]
    fn no_preset_is_a_line_and_all_but_the_dragon_stand_straight() {
        for p in PRESETS {
            let mut r = Render::new(p, W, H, 200_000, 11);
            while !r.finished() {
                r.step(&mut Vec::new());
            }
            assert!(r.lit() > 4_000, "{}: only {} pixels", p.name, r.lit());
            let runs = r.runs().collect::<Vec<_>>();
            let (x0, x1) = (runs.iter().map(|r| r.1).min().unwrap(), runs.iter().map(|r| r.2).max().unwrap());
            let (y0, y1) = (runs.first().unwrap().0, runs.last().unwrap().0);
            assert!((x1 - x0) * 100 > W * 50 && (y1 - y0) * 100 > H * 40, "{}: {}x{}", p.name, x1 - x0, y1 - y0);
            assert!((x0 + x1 - W).abs() <= 8 && (y0 + y1 - H).abs() <= 8, "{} is off centre", p.name);
        }
    }

    #[test]
    fn snowflake_has_three_equal_sides() {
        let p = PRESETS.iter().find(|p| p.name == "Koch Snowflake").unwrap();
        let mut s = Sampler::new(p, 4);
        // the corners of the triangle the three sides stand on
        let near = |q: (i32, i32), x: i32, y: i32| (q.0 - x).abs() < FP_ONE / 50 && (q.1 - y).abs() < FP_ONE / 50;
        let (mut top, mut left, mut bottom) = (0, 0, 0);
        for _ in 0..60_000 {
            let q = s.next_point();
            top += near(q, FP_ONE, 0) as u32;
            left += near(q, 0, 0) as u32;
            bottom += near(q, FP_ONE / 2, -56_756) as u32;
        }
        let (lo, hi) = (top.min(left).min(bottom), top.max(left).max(bottom));
        assert!(lo > 20 && hi < 3 * lo, "corners visited {top} {left} {bottom}");
    }

    #[test]
    fn weights_are_valid_for_every_preset() {
        for p in PRESETS {
            assert_eq!(p.total_weight(), WEIGHT_TOTAL, "{}", p.name);
            assert!(p.transforms.iter().all(|t| t.weight > 0), "{}", p.name);
        }
    }

    #[test]
    fn select_honours_the_weights_exactly() {
        for p in PRESETS {
            let mut counts = vec![0u32; p.transforms.len()];
            for r in 0..p.total_weight() {
                counts[select(p.transforms, r)] += 1;
            }
            for (c, t) in counts.iter().zip(p.transforms) {
                assert_eq!(*c, t.weight, "{}", p.name);
            }
        }
    }

    /// Audit: the fern put 0.8% of its points on screen, dragon 58%, tree 48%.
    #[test]
    fn every_preset_lands_on_screen() {
        for p in PRESETS {
            for seed in [1, 0xDEAD_BEEF, 42] {
                let (frac, _) = plot(p, seed, 100_000);
                assert!(frac > 0.995, "{} seed {seed}: only {:.3} on screen", p.name, frac);
            }
        }
    }

    #[test]
    fn attractor_fills_the_limiting_dimension() {
        for p in PRESETS {
            let (_, (x0, x1, y0, y1)) = plot(p, 7, 100_000);
            let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
            assert!(w * 100 >= W * 90 || h * 100 >= H * 90, "{}: {w}x{h} in {W}x{H}", p.name);
            // centred in the other dimension within a few pixels
            assert!(((x0 + x1) - (W - 1)).abs() <= 12 || ((y0 + y1) - (H - 1)).abs() <= 12, "{} not centred", p.name);
        }
    }

    /// Audit: x and y were scaled independently, stretching the carpet.
    #[test]
    fn aspect_is_preserved() {
        let find = |name: &str| PRESETS.iter().find(|p| p.name == name).unwrap();
        let (_, (x0, x1, y0, y1)) = plot(find("Sierpinski Carpet"), 3, 200_000);
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        assert!((w - h).abs() <= 4, "carpet {w}x{h} should be square");
        let (_, (x0, x1, y0, y1)) = plot(find("Sierpinski Triangle"), 3, 200_000);
        let ratio = (y1 - y0 + 1) as f64 / (x1 - x0 + 1) as f64;
        assert!((ratio - 0.866).abs() < 0.03, "triangle height/width = {ratio}");
    }

    #[test]
    fn viewport_maps_corners_inside_and_outside() {
        let b = Bounds { min_x: 0, max_x: 2 * FP_ONE, min_y: 0, max_y: FP_ONE };
        let vp = Viewport::fit(b, 200, 200);
        // 2:1 box in a square: full width, centred vertically, y up
        assert_eq!(vp.map(0, FP_ONE), Some((0, 50)));
        let (rx, ry) = vp.map(2 * FP_ONE - 1, 0).unwrap();
        assert!(rx >= 198 && (148..=150).contains(&ry));
        assert_eq!(vp.map(-FP_ONE, 0), None);
        assert_eq!(vp.map(0, 2 * FP_ONE), None);
    }

    #[test]
    fn steps_are_bounded_and_continue() {
        let mut r = Render::new(&PRESETS[0], W, H, 50_000, 9);
        let mut px = Vec::new();
        assert_eq!(r.step(&mut px), SLICE);
        assert_eq!(r.done(), SLICE);
        let lit_after_one = r.lit();
        // extending resumes: nothing already drawn is lost or redrawn
        r.extend(60_000);
        let mut more = Vec::new();
        while !r.finished() {
            r.step(&mut more);
        }
        assert_eq!(r.done(), 60_000);
        assert!(r.lit() > lit_after_one);
        assert_eq!(r.lit() as usize, px.len() + more.len());
        let mut all = px;
        all.extend(more);
        let mut dedup = all.clone();
        dedup.sort_unstable();
        dedup.dedup();
        assert_eq!(dedup.len(), all.len(), "a pixel was reported twice");
        // a finished render does no more work
        assert_eq!(r.step(&mut Vec::new()), 0);
    }

    #[test]
    fn same_seed_same_picture_different_seed_differs() {
        let run = |seed| {
            let mut r = Render::new(&PRESETS[3], W, H, 20_000, seed);
            let mut v = Vec::new();
            while !r.finished() {
                r.step(&mut v);
            }
            v
        };
        assert_eq!(run(5), run(5));
        assert_ne!(run(5), run(6));
    }

    #[test]
    fn runs_cover_exactly_the_set_pixels() {
        let mut r = Render::new(&PRESETS[1], W, H, 30_000, 2);
        let mut v = Vec::new();
        while !r.finished() {
            r.step(&mut v);
        }
        let covered: u32 = r.runs().map(|(_, a, b)| (b - a + 1) as u32).sum();
        assert_eq!(covered, r.lit());
        assert!(r.runs().all(|(y, a, b)| r.is_set(a, y) && r.is_set(b, y)));
    }
}
