//! State machine for Fractal Flames.
//!
//! States:
//!   Gallery   — browse and select IFS presets
//!   Viewing   — display rendered fractal
//!   Config    — adjust iteration count

extern crate alloc;
use alloc::vec::Vec;
use alloc::format;

use crate::ifs;

const KEY_UP: char = '\u{F700}';
const KEY_DOWN: char = '\u{F701}';
const KEY_LEFT: char = '\u{F702}';
const KEY_RIGHT: char = '\u{F703}';
const KEY_ENTER: char = '\u{000D}';
const KEY_MENU: char = '\u{2234}';

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Gallery,
    Viewing,
}

pub const RENDER_W: i32 = 336;
pub const RENDER_H: i32 = 456;

pub struct FlamesApp {
    pub state: AppState,
    pub needs_redraw: bool,

    pub cursor: usize,
    pub iterations: i32,

    // Rendered bitmap
    pub bitmap: Vec<u8>,

    pub trng_seed: u32,
}

impl FlamesApp {
    pub fn new() -> Self {
        Self {
            state: AppState::Gallery,
            needs_redraw: true,
            cursor: 0,
            iterations: 50_000,
            bitmap: Vec::new(),
            trng_seed: 12345,
        }
    }

    fn render(&mut self) {
        let preset = &ifs::PRESETS[self.cursor];
        self.bitmap = ifs::render_ifs(
            preset.transforms,
            RENDER_W,
            RENDER_H,
            self.iterations,
            self.trng_seed,
        );
    }

    pub fn handle_key(&mut self, key: char) -> bool {
        self.needs_redraw = true;
        match self.state {
            AppState::Gallery => self.handle_gallery(key),
            AppState::Viewing => self.handle_viewing(key),
        }
    }

    fn handle_gallery(&mut self, key: char) -> bool {
        match key {
            KEY_MENU => return false,
            KEY_UP => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                }
            }
            KEY_DOWN => {
                if self.cursor < ifs::PRESETS.len() - 1 {
                    self.cursor += 1;
                }
            }
            KEY_LEFT | KEY_RIGHT => {
                let delta = if key == KEY_RIGHT { 10_000i32 } else { -10_000 };
                self.iterations = (self.iterations + delta).max(10_000).min(200_000);
            }
            KEY_ENTER => {
                self.render();
                self.state = AppState::Viewing;
            }
            _ => {}
        }
        true
    }

    fn handle_viewing(&mut self, key: char) -> bool {
        match key {
            KEY_MENU | KEY_LEFT | KEY_ENTER => {
                self.state = AppState::Gallery;
            }
            KEY_UP => {
                // More iterations
                self.iterations = (self.iterations + 10_000).min(200_000);
                self.render();
            }
            KEY_DOWN => {
                self.iterations = (self.iterations - 10_000).max(10_000);
                self.render();
            }
            _ => {}
        }
        true
    }

    pub fn set_trng_seed(&mut self, val: u32) {
        self.trng_seed = val;
    }
}
