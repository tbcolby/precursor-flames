//! Which fractal is shown, growing, still or falling into itself.

use precursor_appkit_core::fixed::TURN;
use precursor_appkit_core::keys::Key;

use crate::ifs::{known, wild, Drawing, Fractal, View, KINDS};
use crate::raster::Raster;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Leave,
    /// The shell should call [`Model::grow_wild`] with a fresh random number.
    NewNumber,
}

/// Copies to go into in one tick. Bounds the work between two keys.
pub const SLICE: usize = 16_000;
/// How far one press bends, and how far it goes.
const BEND: i32 = TURN / 120;
const MOST_BEND: i32 = 10;
/// Ticks without a key before it starts to fall by itself, before the words go,
/// and before everything rests.
const STILL: u32 = 100;
const QUIET: u32 = 160;
const REST: u32 = 12_000;
/// Frames of falling in the show before the next one grows.
const FRAMES: u32 = 40;

pub struct Model {
    view: View,
    kind: usize,
    /// The number of a wild one.
    wild: Option<u32>,
    bend: i32,
    size: (i32, i32),
    /// Going into itself.
    pub falling: bool,
    /// Stopped by hand.
    pub held: bool,
    frames: u32,
    drawing: Option<Drawing>,
    /// What is seen, and the next frame in the making.
    picture: Raster,
    next: Raster,
    quiet: u32,
}

impl Model {
    /// Pictures of `w` by `h` pixels, of which the upper `fit` are free of words.
    pub fn new(w: i32, h: i32, fit: i32) -> Self {
        let raster = Raster::new(w.max(1) as usize, h.max(1) as usize);
        let view = View::new(known(0), w, fit);
        let drawing = Some(view.drawing(0));
        Self {
            view,
            kind: 0,
            wild: None,
            bend: 0,
            size: (w, fit),
            falling: false,
            held: false,
            frames: 0,
            drawing,
            next: raster.clone(),
            picture: raster,
            quiet: 0,
        }
    }

    pub fn picture(&self) -> &Raster { &self.picture }

    pub fn fractal(&self) -> &Fractal { self.view.fractal() }

    /// Which of [`KINDS`], unless it is a wild one.
    pub fn kind(&self) -> Option<usize> { self.wild.is_none().then_some(self.kind) }

    /// How often one has fallen through the door.
    pub fn depth(&self) -> u32 { self.frames / self.view.lap }

    pub fn growing(&self) -> bool { self.frames == 0 && self.drawing.is_some() }

    pub fn animating(&self) -> bool { self.drawing.is_some() || (!self.held && self.quiet < REST) }

    /// Show the words along the bottom? They go when nobody has pressed a key for a while.
    pub fn words(&self) -> bool { self.held || self.quiet < QUIET }

    /// Work for a moment. True if there is something new to see.
    pub fn tick(&mut self) -> bool {
        self.quiet = self.quiet.saturating_add(1);
        if let Some(d) = &mut self.drawing {
            // Growing is worth watching; falling is not, half drawn.
            let growing = self.frames == 0;
            d.step(SLICE, if growing { &mut self.picture } else { &mut self.next });
            if !d.finished() {
                return growing;
            }
            self.drawing = None;
            if !growing {
                core::mem::swap(&mut self.picture, &mut self.next);
            }
            return true;
        }
        if self.held || self.quiet >= REST {
            return false;
        }
        if self.falling {
            // The show goes on to the next one, a known one and a wild one in turn.
            if self.quiet > STILL && self.frames >= FRAMES {
                match self.wild {
                    None => self.show(Some((self.kind as u32 + 1) * 7919 + self.quiet)),
                    Some(_) => {
                        self.kind = (self.kind + 1) % KINDS;
                        self.show(None);
                    }
                }
                return true;
            }
            self.frames += 1;
            self.next.clear();
            self.drawing = Some(self.view.drawing(self.frames));
        } else if self.quiet >= STILL {
            self.falling = true;
        }
        false
    }

    fn show(&mut self, wild: Option<u32>) {
        self.wild = wild;
        self.bend = 0;
        self.falling = false;
        self.held = false;
        self.regrow();
    }

    /// The same one again, as it is bent now.
    fn regrow(&mut self) {
        let f = self.wild.map_or_else(|| known(self.kind), wild);
        let f = if self.bend == 0 { f } else { f.bent(self.bend * BEND) };
        self.view = View::new(f, self.size.0, self.size.1);
        self.picture.clear();
        self.frames = 0;
        self.drawing = Some(self.view.drawing(0));
    }

    /// One that nobody has drawn before.
    pub fn grow_wild(&mut self, random: u32) { self.show(Some(random % 100_000)); }

    pub fn on_key(&mut self, key: Key) -> Outcome {
        self.quiet = 0;
        match key {
            Key::Left | Key::Right => {
                // From a wild one back to the shelf, where it was left.
                if self.wild.is_none() || key == Key::Right {
                    let d = if key == Key::Right { 1 } else { KINDS - 1 };
                    self.kind = (self.kind + d) % KINDS;
                }
                self.show(None);
            }
            Key::Up | Key::Down => {
                let b = (self.bend + if key == Key::Up { 1 } else { -1 }).clamp(-MOST_BEND, MOST_BEND);
                if b != self.bend {
                    self.bend = b;
                    (self.falling, self.held) = (false, false);
                    self.regrow();
                }
            }
            Key::Char(' ' | 'n' | 'N') => return Outcome::NewNumber,
            Key::Enter => {
                if self.falling {
                    self.held = !self.held;
                } else {
                    (self.falling, self.held) = (true, false);
                }
            }
            Key::Char('r' | 'R') | Key::F(1) => {
                (self.falling, self.held) = (false, false);
                self.regrow();
            }
            k if k.is_back() => return Outcome::Leave,
            _ => {}
        }
        Outcome::Stay
    }
}
