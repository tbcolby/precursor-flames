//! Fractals made of smaller copies of themselves, drawn by going into the
//! copies until one is no bigger than a dot. Copies outside the picture are left
//! out with everything in them, so looking closer costs no more than looking
//! from afar, however close.
//!
//! All arithmetic is 16.16 fixed point.

use precursor_appkit_core::entropy::{below, SimRng};
use precursor_appkit_core::fixed::{cos, sin, step_angle, TURN};

use crate::raster::Raster;

pub const ONE: i32 = 1 << 16;

fn mul(a: i32, b: i32) -> i32 { ((a as i64 * b as i64) >> 16) as i32 }

/// `(x, y) -> (a x + b y + e, c x + d y + f)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Map {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub e: i32,
    pub f: i32,
}

pub const SAME: Map = Map { a: ONE, b: 0, c: 0, d: ONE, e: 0, f: 0 };

impl Map {
    pub fn apply(&self, (x, y): (i32, i32)) -> (i32, i32) {
        (mul(self.a, x) + mul(self.b, y) + self.e, mul(self.c, x) + mul(self.d, y) + self.f)
    }

    /// First `inner`, then this.
    pub fn after(&self, inner: &Map) -> Map {
        let (e, f) = self.apply((inner.e, inner.f));
        Map {
            a: mul(self.a, inner.a) + mul(self.b, inner.c),
            b: mul(self.a, inner.b) + mul(self.b, inner.d),
            c: mul(self.c, inner.a) + mul(self.d, inner.c),
            d: mul(self.c, inner.b) + mul(self.d, inner.d),
            e,
            f,
        }
    }

    /// The way back, if nothing was squeezed flat.
    pub fn back(&self) -> Option<Map> {
        let det = self.a as i64 * self.d as i64 - self.b as i64 * self.c as i64;
        if det.abs() < 1 << 24 {
            return None;
        }
        let over = |v: i32| (((v as i128) << 32) / det as i128) as i32;
        let m = Map { a: over(self.d), b: -over(self.b), c: -over(self.c), d: over(self.a), e: 0, f: 0 };
        let (e, f) = m.apply((self.e, self.f));
        Some(Map { e: -e, f: -f, ..m })
    }

    /// The point that stays where it is.
    fn fixed(&self) -> (i32, i32) {
        // (1 - A) p = t
        let m = Map { a: ONE - self.a, b: -self.b, c: -self.c, d: ONE - self.d, e: 0, f: 0 };
        m.back().map_or((0, 0), |m| m.apply((self.e, self.f)))
    }

    /// Turned by `angle` before it is moved into place.
    fn bent(&self, angle: i32) -> Map {
        let (c, s) = (cos(angle), sin(angle));
        let turn = Map { a: c, b: -s, c: s, d: c, e: 0, f: 0 };
        Map { e: self.e, f: self.f, ..turn.after(self) }
    }
}

/// Thousandths to 16.16.
const fn m(v: i32) -> i32 { (v as i64 * ONE as i64 / 1000) as i32 }

const fn t(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32) -> Map {
    Map { a: m(a), b: m(b), c: m(c), d: m(d), e: m(e), f: m(f) }
}

/// A fractal: its copies, and what else there is to know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fractal {
    pub name: String,
    pub about: &'static str,
    pub maps: Vec<Map>,
    /// Which copy to fall into. It should keep its shape, only smaller and turned.
    pub door: usize,
    /// Whole turned figures side by side: 3 for the snowflake's sides.
    pub sides: u32,
}

/// How many there are to choose from.
pub const KINDS: usize = 8;

pub fn known(i: usize) -> Fractal {
    let (name, about, door, sides, maps): (&str, _, _, _, &[Map]) = match i % KINDS {
        0 => ("Fern", "Four copies: a stem, two leaves, and all the rest.", 1, 1, &[
            t(0, 0, 0, 160, 0, 0),
            t(850, 40, -40, 850, 0, 1600),
            t(200, -260, 230, 220, 0, 1600),
            t(-150, 280, 260, 240, 0, 440),
        ]),
        1 => ("Triangle", "Three halves of itself. Sierpinski, 1915.", 2, 1, &[
            t(500, 0, 0, 500, 0, 0),
            t(500, 0, 0, 500, 500, 0),
            t(500, 0, 0, 500, 250, 433),
        ]),
        2 => ("Tree", "A trunk and two boughs, which are trees.", 1, 1, &[
            t(0, 0, 0, 500, 0, 0),
            t(560, -330, 330, 560, 0, 330),
            t(560, 330, -330, 560, 0, 330),
            t(100, 0, 0, 100, 0, 330),
        ]),
        3 => ("Dragon", "A strip of paper, folded in half again and again.", 0, 1, &[
            t(500, -500, 500, 500, 0, 0),
            t(-500, -500, 500, -500, 1000, 0),
        ]),
        4 => ("Snowflake", "Endlessly long round a small piece of paper. Koch, 1904.", 1, 3, &[
            t(333, 0, 0, 333, 0, 0),
            t(167, -289, 289, 167, 333, 0),
            t(167, 289, -289, 167, 500, 289),
            t(333, 0, 0, 333, 667, 0),
        ]),
        5 => ("Crystal", "Six thirds of itself round a seventh.", 4, 1, &[
            t(333, 0, 0, 333, 0, 0),
            t(333, 0, 0, 333, 0, 667),
            t(333, 0, 0, 333, 0, -667),
            t(333, 0, 0, 333, 577, 333),
            t(333, 0, 0, 333, -577, 333),
            t(333, 0, 0, 333, 577, -333),
            t(333, 0, 0, 333, -577, -333),
        ]),
        6 => ("Leaf", "Four crumpled copies make a maple leaf.", 3, 1, &[
            t(140, 10, 0, 510, -80, -1310),
            t(430, 520, -450, 500, 1490, -750),
            t(450, -490, 470, 470, -1620, -740),
            t(490, 0, 0, 510, 20, 1620),
        ]),
        _ => ("Carpet", "Eight ninths, and eight ninths of that. No floor left.", 7, 1, &[
            t(333, 0, 0, 333, 0, 0),
            t(333, 0, 0, 333, 333, 0),
            t(333, 0, 0, 333, 666, 0),
            t(333, 0, 0, 333, 0, 333),
            t(333, 0, 0, 333, 666, 333),
            t(333, 0, 0, 333, 0, 666),
            t(333, 0, 0, 333, 333, 666),
            t(333, 0, 0, 333, 666, 666),
        ]),
    };
    Fractal { name: name.into(), about, maps: maps.to_vec(), door, sides }
}

/// `size` times smaller (in thousandths), turned by `angle`, mirrored or not, moved.
fn copy(size: i32, angle: i32, mirror: bool, e: i32, f: i32) -> Map {
    let (c, s) = (mul(cos(angle), m(size)), mul(sin(angle), m(size)));
    let k = if mirror { -1 } else { 1 };
    Map { a: k * c, b: -s, c: k * s, d: c, e: m(e), f: m(f) }
}

/// Neighbouring numbers should have nothing in common.
fn mixed(mut n: u32) -> u32 {
    n = (n ^ 0x6c65_6166).wrapping_mul(0x9e37_79b1);
    n = (n ^ n >> 15).wrapping_mul(0x85eb_ca77);
    n ^ n >> 13
}

/// One that nobody has drawn before: half of them plants, half of them crystals.
/// The same number always gives the same one.
pub fn wild(number: u32) -> Fractal {
    let mut rng = SimRng::new(mixed(number));
    let mut draw = |lo: i32, hi: i32| lo + below(&mut rng, (hi - lo + 1) as u32).unwrap_or(0) as i32;
    let degrees = |v: i32| v * TURN / 360;
    if draw(0, 1) == 0 {
        // A stem, the rest of the plant a little higher up, and two or three twigs.
        let grown = draw(700, 860);
        let curl = draw(-14, 14);
        let step = 1000 - grown + draw(0, 150);
        let mut maps = vec![t(0, 0, 0, step, 0, 0), copy(grown, degrees(curl), false, 0, step)];
        let twigs = draw(2, 3);
        let (lean, size) = (draw(28, 68), draw(280, 480));
        for k in 0..twigs {
            let left = k % 2 == 0;
            let turn = if left { lean } else { -lean } + draw(-8, 8);
            maps.push(copy(size + draw(-40, 40), degrees(turn), !left, 0, step * draw(30, 100) / 100));
        }
        return Fractal { name: format!("Plant {number}"), about: "You may be the first to see this one.", maps, door: 1, sides: 1 };
    }
    let points = draw(3, 7);
    // Just touching, or a little more or less.
    let fit = [0, 0, 0, 500, 480, 382, 340, 300][points as usize];
    let size = fit * draw(88, 112) / 100;
    let turn = degrees([0, 0, 180 / points, draw(-40, 40)][draw(0, 3) as usize]);
    let mut maps: Vec<Map> = (0..points)
        .map(|k| {
            let a = step_angle(k, points) + TURN / 4;
            let far = 1000 - size;
            copy(size, step_angle(k, points) + turn, false, cos(a) * far / ONE, sin(a) * far / ONE)
        })
        .collect();
    if draw(0, 2) > 0 {
        let inner = (1000 - 2 * size).clamp(150, 420);
        maps.push(copy(inner, degrees(180 / points) * draw(0, 1), false, 0, 0));
    }
    Fractal { name: format!("Crystal {number}"), about: "You may be the first to see this one.", maps, door: 0, sides: 1 }
}

impl Fractal {
    /// Every copy turned a little further, which bends the whole.
    pub fn bent(&self, angle: i32) -> Fractal {
        let mut f = self.clone();
        // Not what is squeezed flat: stems stay up.
        f.maps.iter_mut().filter(|m| m.back().is_some()).for_each(|m| *m = m.bent(angle));
        f
    }

    /// The whole figures to start from.
    fn wholes(&self) -> Vec<Map> {
        // A third of a turn about the middle of the triangle whose top side is (0,0)-(1,0).
        let (mid, third) = ((m(500), -m(289)), copy(1000, TURN / 3, false, 0, 0));
        let (e, f) = third.apply(mid);
        let third = Map { e: mid.0 - e, f: mid.1 - f, ..third };
        let mut out = vec![SAME];
        for i in 1..self.sides as usize {
            out.push(third.after(&out[i - 1]));
        }
        out
    }

    /// The box round the figure, from points on it.
    fn bounds(&self) -> Bounds {
        // Larger copies get more points, or a slow curl would never reach its end.
        let area = |m: &Map| ((m.a as i64 * m.d as i64 - m.b as i64 * m.c as i64).unsigned_abs() >> 22) as u32 + 20;
        let all: u32 = self.maps.iter().map(area).sum();
        let mut rng = SimRng::new(0x5EED_F1A3);
        let (mut p, wholes) = ((0, 0), self.wholes());
        let mut b: Option<Bounds> = None;
        // The foot of a stem is hardly ever hit, but it stays where it is under its own map.
        let feet: Vec<_> = self.maps.iter().map(Map::fixed).collect();
        for i in 0..3000 {
            let mut at = below(&mut rng, all).unwrap_or(0);
            let next = self.maps.iter().find(|m| {
                let here = at < area(m);
                at = at.saturating_sub(area(m));
                here
            });
            p = if i % 500 == 0 { feet[i / 500 % feet.len()] } else { next.unwrap_or(&self.maps[0]).apply(p) };
            for w in &wholes {
                let q = w.apply(p);
                let b = b.get_or_insert(Bounds { x0: q.0, y0: q.1, x1: q.0, y1: q.1 });
                *b = Bounds { x0: b.x0.min(q.0), y0: b.y0.min(q.1), x1: b.x1.max(q.0), y1: b.y1.max(q.1) };
            }
        }
        let b = b.unwrap_or(Bounds { x0: 0, y0: 0, x1: ONE, y1: ONE });
        let (px, py) = ((b.x1 - b.x0) / 50 + 1, (b.y1 - b.y0) / 50 + 1);
        Bounds { x0: b.x0 - px, y0: b.y0 - py, x1: b.x1 + px, y1: b.y1 + py }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bounds {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

/// A picture in the making.
pub struct Drawing {
    maps: Vec<Map>,
    /// Copies still to go into, each as the way from the figure to pixels.
    todo: Vec<Map>,
    /// Half the size of what counts as a dot.
    fine: i32,
    /// The middle of the figure, and half its width and height.
    mid: (i32, i32),
    half: (i32, i32),
}

impl Drawing {
    pub fn finished(&self) -> bool { self.todo.is_empty() }

    /// Go into at most `most` copies, marking those as small as a dot.
    pub fn step(&mut self, most: usize, out: &mut Raster) {
        let (w, h) = (out.width() as i32, out.height() as i32);
        for _ in 0..most {
            let Some(now) = self.todo.pop() else { return };
            let (x, y) = now.apply(self.mid);
            let rx = mul(now.a.abs(), self.half.0) + mul(now.b.abs(), self.half.1);
            let ry = mul(now.c.abs(), self.half.0) + mul(now.d.abs(), self.half.1);
            if x + rx < 0 || y + ry < 0 || (x - rx) >> 16 >= w || (y - ry) >> 16 >= h {
                continue;
            }
            let size = rx.max(ry);
            // Small enough, or small and on a dot that is dark already: copies
            // that overlap would otherwise be drawn again and again.
            if size < self.fine || (size < 4 * self.fine && out.is_dark(x >> 16, y >> 16)) {
                out.set(x >> 16, y >> 16);
                continue;
            }
            self.todo.extend(self.maps.iter().rev().map(|m| now.after(m)));
        }
    }
}

/// Where the figure is on the screen, and how to fall into it.
pub struct View {
    fractal: Fractal,
    bounds: Bounds,
    /// From the figure to pixels.
    fit: Map,
    /// Frames until the next copy fills the same place, a power of two.
    pub lap: u32,
    /// One frame of falling: a turn and a magnification about the door's fixed point.
    fall: Map,
    out: Option<Map>,
}

impl View {
    /// The figure as large as it fits into `w` by `h` pixels.
    pub fn new(fractal: Fractal, w: i32, h: i32) -> Self {
        let b = fractal.bounds();
        let (bw, bh) = (((b.x1 - b.x0) as i64).max(1), ((b.y1 - b.y0) as i64).max(1));
        let scale = (((w.max(1) as i64) << 32) / bw).min(((h.max(1) as i64) << 32) / bh).min(1 << 28) as i32;
        let (cx, cy) = (b.x0 / 2 + b.x1 / 2, b.y0 / 2 + b.y1 / 2);
        let fit = Map { a: scale, b: 0, c: 0, d: -scale, e: (w << 15) - mul(scale, cx), f: (h << 15) + mul(scale, cy) };
        let door = fractal.maps[fractal.door.min(fractal.maps.len() - 1)];
        let out = door.back();
        // The door as a complex number, and the root of it for one frame.
        let mut z = ((door.a / 2 + door.d / 2) as i64, (door.c / 2 - door.b / 2) as i64);
        let mut lap = 1;
        let size = |z: (i64, i64)| root(z.0 * z.0 + z.1 * z.1);
        while size(z) < ONE as i64 * 90 / 100 && lap < 64 {
            let r = size(z);
            let im = root((r - z.0) / 2 * ONE as i64);
            z = (root((r + z.0) / 2 * ONE as i64), if z.1 < 0 { -im } else { im });
            lap *= 2;
        }
        let one = Map { a: z.0 as i32, b: -z.1 as i32, c: z.1 as i32, d: z.0 as i32, e: 0, f: 0 };
        let mut fall = one.back().unwrap_or(SAME);
        let p = door.fixed();
        let q = fall.apply(p);
        (fall.e, fall.f) = (p.0 - q.0, p.1 - q.1);
        Self { fractal, bounds: b, fit, lap, fall, out }
    }

    pub fn fractal(&self) -> &Fractal { &self.fractal }

    /// The picture after falling for `frames` frames, a little coarser on the way.
    pub fn drawing(&self, frames: u32) -> Drawing {
        // From the figure to pixels, with everything one has fallen through.
        let mut way = self.fit;
        for _ in 0..frames % self.lap {
            way = way.after(&self.fall);
        }
        // Far enough out the picture is the same once more; stop where numbers stay small.
        let mut deep = 0;
        if let Some(out) = &self.out {
            while deep < frames / self.lap && way.a.abs().max(way.b.abs()) < 1 << 27 && deep < 12 {
                let next = way.after(out);
                if next.e.abs().max(next.f.abs()) > 1 << 28 {
                    break;
                }
                way = next;
                deep += 1;
            }
        }
        let b = self.bounds;
        let mid = (b.x0 / 2 + b.x1 / 2, b.y0 / 2 + b.y1 / 2);
        let half = ((b.x1 - b.x0) / 2, (b.y1 - b.y0) / 2);
        let todo = self.fractal.wholes().iter().rev().map(|w| way.after(w)).collect();
        Drawing { maps: self.fractal.maps.clone(), todo, fine: if frames == 0 { ONE * 6 / 10 } else { ONE }, mid, half }
    }
}

fn root(v: i64) -> i64 { precursor_appkit_core::fixed::isqrt(v.max(0) as u64) as i64 }
