//! A one-bit picture, and what is different between two of them.

/// Dots by rows, 32 to a word, the first in the lowest bit.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
pub struct Raster {
    w: usize,
    h: usize,
    stride: usize,
    bits: Vec<u32>,
}

impl Raster {
    pub fn new(w: usize, h: usize) -> Self {
        let stride = w.div_ceil(32);
        Self { w, h, stride, bits: vec![0; stride * h] }
    }

    pub fn width(&self) -> usize { self.w }
    pub fn height(&self) -> usize { self.h }
    pub fn clear(&mut self) { self.bits.fill(0); }
    pub fn dot(&self, x: usize, y: usize) -> bool { self.bits[y * self.stride + x / 32] >> (x % 32) & 1 == 1 }

    /// Is this dot dark? Outside nothing is.
    pub fn is_dark(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && self.dot(x as usize, y as usize)
    }

    /// Make a dot dark. Anything outside is left out.
    pub fn set(&mut self, x: i32, y: i32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.bits[y as usize * self.stride + x as usize / 32] |= 1 << (x % 32);
        }
    }

    /// Runs `(x, length)` of row `y` that are dark (or light) here and weren't in `old`.
    pub fn new_runs<'a>(&'a self, old: &'a Raster, y: usize, dark: bool) -> Runs<impl Fn(usize) -> u32 + 'a> {
        let same = old.bits.len() == self.bits.len();
        let flip = if dark { 0 } else { !0 };
        let at = y * self.stride;
        let word = move |i: usize| {
            let was = if same { old.bits[at + i] } else { 0 };
            (self.bits[at + i] ^ flip) & (self.bits[at + i] ^ was)
        };
        Runs { word, stride: self.stride, x: 0 }
    }

    /// Dark runs of row `y`.
    pub fn runs(&self, y: usize) -> Runs<impl Fn(usize) -> u32 + '_> {
        Runs { word: move |i| self.bits[y * self.stride + i], stride: self.stride, x: 0 }
    }
}

/// Runs of set bits in a row of words, as `(x, length)`.
pub struct Runs<F> {
    word: F,
    stride: usize,
    x: usize,
}

impl<F: Fn(usize) -> u32> Runs<F> {
    fn seek(&self, x: usize, flip: u32) -> usize {
        let (mut i, mut keep) = (x / 32, !0u32 << (x % 32));
        while i < self.stride {
            let v = ((self.word)(i) ^ flip) & keep;
            if v != 0 {
                return i * 32 + v.trailing_zeros() as usize;
            }
            (i, keep) = (i + 1, !0);
        }
        self.stride * 32
    }
}

impl<F: Fn(usize) -> u32> Iterator for Runs<F> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<(usize, usize)> {
        let start = self.seek(self.x, 0);
        if start >= self.stride * 32 {
            return None;
        }
        self.x = self.seek(start, !0);
        Some((start, self.x - start))
    }
}
