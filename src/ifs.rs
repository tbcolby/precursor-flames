//! Iterated Function System (IFS) fractal generation.
//!
//! Uses the chaos game algorithm: pick a random transform, apply to current
//! point, plot the result. After many iterations, the attractor emerges.
//!
//! All math in 16.16 fixed-point.

extern crate alloc;
use alloc::vec::Vec;

const FP_SHIFT: i32 = 16;
const FP_ONE: i32 = 1 << FP_SHIFT;

fn fp(n: i32) -> i32 { n << FP_SHIFT }
fn fp_mul(a: i32, b: i32) -> i32 { ((a as i64 * b as i64) >> FP_SHIFT) as i32 }

/// An affine transform: (x, y) → (ax + by + e, cx + dy + f)
/// All values in 16.16 fixed-point.
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub a: i32, pub b: i32, pub c: i32, pub d: i32,
    pub e: i32, pub f: i32,
    pub weight: i32, // probability weight (0..1000)
}

impl Transform {
    pub fn apply(&self, x: i32, y: i32) -> (i32, i32) {
        let nx = fp_mul(self.a, x) + fp_mul(self.b, y) + self.e;
        let ny = fp_mul(self.c, x) + fp_mul(self.d, y) + self.f;
        (nx, ny)
    }
}

/// Named IFS preset.
#[derive(Debug, Clone)]
pub struct IfsPreset {
    pub name: &'static str,
    pub transforms: &'static [Transform],
}

/// Helper to create fixed-point from millionths (i.e., value * 1000 / 1000).
/// fp_from(500) = 0.5 in 16.16
const fn fpf(thousandths: i32) -> i32 {
    (thousandths as i64 * FP_ONE as i64 / 1000) as i32
}

// ─── Classic IFS Fractals ───

static BARNSLEY_FERN: [Transform; 4] = [
    Transform { a: 0,       b: 0,       c: 0,       d: fpf(160), e: 0,       f: 0,        weight: 10 },
    Transform { a: fpf(850), b: fpf(40),  c: fpf(-40), d: fpf(850), e: 0,       f: fpf(1600), weight: 850 },
    Transform { a: fpf(200), b: fpf(-260), c: fpf(230), d: fpf(220), e: 0,       f: fpf(1600), weight: 70 },
    Transform { a: fpf(-150), b: fpf(280), c: fpf(260), d: fpf(240), e: 0,       f: fpf(440),  weight: 70 },
];

static SIERPINSKI_TRIANGLE: [Transform; 3] = [
    Transform { a: fpf(500), b: 0,       c: 0,       d: fpf(500), e: 0,       f: 0,        weight: 333 },
    Transform { a: fpf(500), b: 0,       c: 0,       d: fpf(500), e: fpf(500), f: 0,        weight: 333 },
    Transform { a: fpf(500), b: 0,       c: 0,       d: fpf(500), e: fpf(250), f: fpf(433), weight: 334 },
];

static SIERPINSKI_CARPET: [Transform; 8] = [
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: 0,        f: 0,        weight: 125 },
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: fpf(333), f: 0,        weight: 125 },
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: fpf(666), f: 0,        weight: 125 },
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: 0,        f: fpf(333), weight: 125 },
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: fpf(666), f: fpf(333), weight: 125 },
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: 0,        f: fpf(666), weight: 125 },
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: fpf(333), f: fpf(666), weight: 125 },
    Transform { a: fpf(333), b: 0, c: 0, d: fpf(333), e: fpf(666), f: fpf(666), weight: 125 },
];

static DRAGON_CURVE: [Transform; 2] = [
    Transform { a: fpf(500), b: fpf(-500), c: fpf(500),  d: fpf(500), e: 0, f: 0, weight: 500 },
    Transform { a: fpf(-500), b: fpf(-500), c: fpf(500), d: fpf(-500), e: FP_ONE, f: 0, weight: 500 },
];

static KOCH_SNOWFLAKE: [Transform; 4] = [
    Transform { a: fpf(333), b: 0,        c: 0,        d: fpf(333), e: 0,        f: 0,        weight: 250 },
    Transform { a: fpf(167), b: fpf(-289), c: fpf(289), d: fpf(167), e: fpf(333), f: 0,        weight: 250 },
    Transform { a: fpf(167), b: fpf(289),  c: fpf(-289), d: fpf(167), e: fpf(500), f: fpf(289), weight: 250 },
    Transform { a: fpf(333), b: 0,        c: 0,        d: fpf(333), e: fpf(666), f: 0,        weight: 250 },
];

static CRYSTAL: [Transform; 3] = [
    Transform { a: fpf(618), b: 0,       c: 0,       d: fpf(618), e: fpf(191), f: fpf(191), weight: 333 },
    Transform { a: fpf(382), b: 0,       c: 0,       d: fpf(382), e: fpf(618), f: 0,        weight: 333 },
    Transform { a: fpf(382), b: 0,       c: 0,       d: fpf(382), e: 0,        f: fpf(618), weight: 334 },
];

static MAPLE_LEAF: [Transform; 4] = [
    Transform { a: fpf(600), b: fpf(-50),  c: fpf(50),  d: fpf(600), e: fpf(200), f: fpf(100), weight: 250 },
    Transform { a: fpf(50),  b: 0,        c: 0,        d: fpf(450), e: fpf(475), f: fpf(-50), weight: 250 },
    Transform { a: fpf(400), b: fpf(100),  c: fpf(-100), d: fpf(400), e: fpf(300), f: fpf(200), weight: 250 },
    Transform { a: fpf(300), b: fpf(-150), c: fpf(150), d: fpf(300), e: fpf(100), f: fpf(400), weight: 250 },
];

static TREE: [Transform; 3] = [
    Transform { a: 0,       b: 0,       c: 0,       d: fpf(500), e: fpf(500), f: 0,        weight: 50 },
    Transform { a: fpf(420), b: fpf(-420), c: fpf(420), d: fpf(420), e: fpf(300), f: fpf(500), weight: 475 },
    Transform { a: fpf(420), b: fpf(420), c: fpf(-420), d: fpf(420), e: fpf(300), f: fpf(500), weight: 475 },
];

pub static PRESETS: &[IfsPreset] = &[
    IfsPreset { name: "Barnsley Fern",       transforms: &BARNSLEY_FERN },
    IfsPreset { name: "Sierpinski Triangle", transforms: &SIERPINSKI_TRIANGLE },
    IfsPreset { name: "Sierpinski Carpet",   transforms: &SIERPINSKI_CARPET },
    IfsPreset { name: "Dragon Curve",        transforms: &DRAGON_CURVE },
    IfsPreset { name: "Koch Snowflake",      transforms: &KOCH_SNOWFLAKE },
    IfsPreset { name: "Crystal",             transforms: &CRYSTAL },
    IfsPreset { name: "Maple Leaf",          transforms: &MAPLE_LEAF },
    IfsPreset { name: "Tree",               transforms: &TREE },
];

/// Run the chaos game algorithm.
/// Returns a 1-bit bitmap (row-major, MSB first).
pub fn render_ifs(
    transforms: &[Transform],
    width: i32,
    height: i32,
    iterations: i32,
    rng_seed: u32,
) -> Vec<u8> {
    let row_bytes = (width / 8) as usize;
    let mut bitmap = alloc::vec![0u8; row_bytes * height as usize];

    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut rng = rng_seed;

    // Precompute cumulative weights
    let total_weight: i32 = transforms.iter().map(|t| t.weight).sum();

    for i in 0..iterations {
        // LCG random
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        let r = ((rng >> 16) as i32) % total_weight;

        // Select transform by weight
        let mut cumulative = 0;
        let mut selected = 0;
        for (j, t) in transforms.iter().enumerate() {
            cumulative += t.weight;
            if r < cumulative {
                selected = j;
                break;
            }
        }

        let (nx, ny) = transforms[selected].apply(x, y);
        x = nx;
        y = ny;

        // Skip first 20 iterations (transient)
        if i < 20 { continue; }

        // Map fixed-point to screen
        // Assume attractor fits roughly in [0, FP_ONE] × [0, FP_ONE]
        let sx = (x as i64 * width as i64 / FP_ONE as i64) as i32;
        let sy = height - 1 - (y as i64 * height as i64 / FP_ONE as i64) as i32;

        if sx >= 0 && sx < width && sy >= 0 && sy < height {
            let idx = (sy * width + sx) as usize;
            bitmap[idx / 8] |= 0x80 >> (idx % 8);
        }
    }

    bitmap
}
