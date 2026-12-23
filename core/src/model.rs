//! Gallery and viewer state machine. The shell maps GAM keys to
//! [`Key`], calls [`Model::tick`] from the pump while rendering, and draws.

use precursor_appkit_core::keys::Key;
use precursor_appkit_core::layout::ListState;

use crate::ifs::{Render, PRESETS};

pub const ITER_MIN: u32 = 10_000;
pub const ITER_MAX: u32 = 200_000;
pub const ITER_STEP: u32 = 10_000;
pub const ITER_DEFAULT: u32 = 100_000;
/// Points in the small picture under the gallery list.
pub const PREVIEW_POINTS: u32 = 16_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Gallery,
    Viewing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    /// Leave the app (Backspace/F4 in the gallery).
    Leave,
    /// The shell should call [`Model::reseed`] with fresh randomness.
    NewSeed,
}

pub struct Model {
    pub screen: Screen,
    pub list: ListState,
    pub iterations: u32,
    seed: u32,
    area: (i32, i32),
    /// Room under the gallery list; `(0, 0)` for no preview.
    preview: (i32, i32),
    visible: usize,
    render: Option<Render>,
}

impl Model {
    pub fn new(seed: u32) -> Self {
        Self {
            screen: Screen::Gallery,
            list: ListState::default(),
            iterations: ITER_DEFAULT,
            seed,
            area: (0, 0),
            preview: (0, 0),
            visible: 8,
            render: None,
        }
    }

    pub fn preset_index(&self) -> usize { self.list.selected }

    pub fn preset_name(&self) -> &'static str { PRESETS[self.list.selected].name }

    pub fn labels(&self) -> Vec<String> {
        PRESETS.iter().map(|p| p.name.to_string()).collect()
    }

    pub fn render(&self) -> Option<&Render> { self.render.as_ref() }

    pub fn is_rendering(&self) -> bool {
        self.render.as_ref().is_some_and(|r| !r.finished())
    }

    /// Rows the gallery list can show (set by the shell after drawing it).
    pub fn set_visible(&mut self, rows: usize) { self.visible = rows.max(1); }

    /// Drawing area for the fractal. A change restarts a render in progress.
    pub fn set_area(&mut self, w: i32, h: i32) {
        if self.area != (w, h) {
            self.area = (w, h);
            if self.screen == Screen::Viewing {
                self.start();
            }
        }
    }

    /// Room for the picture under the gallery list.
    pub fn set_preview_area(&mut self, w: i32, h: i32) {
        if self.preview != (w, h) {
            self.preview = (w, h);
            self.start_preview();
        }
    }

    /// Start the small picture of the highlighted preset (gallery only).
    fn start_preview(&mut self) {
        if self.screen == Screen::Gallery {
            let (w, h) = self.preview;
            self.render = (w > 0 && h > 0)
                .then(|| Render::new(&PRESETS[self.list.selected], w, h, PREVIEW_POINTS, self.seed));
        }
    }

    pub fn reseed(&mut self, seed: u32) {
        self.seed = seed;
        if self.screen == Screen::Viewing {
            self.start();
        }
    }

    fn start(&mut self) {
        let (w, h) = self.area;
        self.render = Some(Render::new(&PRESETS[self.list.selected], w, h, self.iterations, self.seed));
    }

    /// Advance the render by one slice; newly lit pixels are appended.
    /// Returns true while more work remains.
    pub fn tick(&mut self, new_pixels: &mut Vec<(i32, i32)>) -> bool {
        match self.render.as_mut() {
            Some(r) => {
                r.step(new_pixels);
                !r.finished()
            }
            None => false,
        }
    }

    fn select(&mut self, delta: isize) {
        self.list.step_wrapping(delta, PRESETS.len(), self.visible);
        self.start_preview();
    }

    pub fn on_key(&mut self, key: Key) -> Outcome {
        match self.screen {
            Screen::Gallery => match key {
                Key::Up => self.select(-1),
                Key::Down => self.select(1),
                Key::Left => self.iterations = self.iterations.saturating_sub(ITER_STEP).max(ITER_MIN),
                Key::Right => self.iterations = (self.iterations + ITER_STEP).min(ITER_MAX),
                Key::Enter => {
                    self.screen = Screen::Viewing;
                    self.start();
                }
                k if k.is_back() => return Outcome::Leave,
                _ => {}
            },
            Screen::Viewing => match key {
                Key::Up => {
                    self.iterations = (self.iterations + ITER_STEP).min(ITER_MAX);
                    // More iterations continue the same picture.
                    if let Some(r) = self.render.as_mut() {
                        r.extend(self.iterations);
                    }
                }
                Key::Down => {
                    self.iterations = self.iterations.saturating_sub(ITER_STEP).max(ITER_MIN);
                    self.start();
                }
                Key::F(1) | Key::Char('n') | Key::Char('N') => return Outcome::NewSeed,
                Key::Left | Key::Enter => self.back_to_gallery(),
                k if k.is_back() => self.back_to_gallery(),
                _ => {}
            },
        }
        Outcome::Stay
    }

    fn back_to_gallery(&mut self) {
        self.screen = Screen::Gallery;
        self.render = None;
        self.start_preview();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Model {
        let mut m = Model::new(1);
        m.set_area(336, 440);
        m
    }

    fn run_to_end(m: &mut Model) -> Vec<(i32, i32)> {
        let mut v = Vec::new();
        while m.tick(&mut v) {}
        v
    }

    #[test]
    fn gallery_navigation_and_iterations_clamp() {
        let mut m = model();
        m.on_key(Key::Up);
        assert_eq!(m.preset_index(), PRESETS.len() - 1, "wraps");
        m.on_key(Key::Down);
        assert_eq!(m.preset_index(), 0);
        for _ in 0..30 {
            m.on_key(Key::Left);
        }
        assert_eq!(m.iterations, ITER_MIN);
        for _ in 0..30 {
            m.on_key(Key::Right);
        }
        assert_eq!(m.iterations, ITER_MAX);
    }

    #[test]
    fn back_leaves_only_from_the_gallery() {
        let mut m = model();
        m.on_key(Key::Enter);
        assert_eq!(m.screen, Screen::Viewing);
        assert_eq!(m.on_key(Key::Backspace), Outcome::Stay);
        assert_eq!(m.screen, Screen::Gallery);
        assert_eq!(m.on_key(Key::F(4)), Outcome::Leave);
        m.on_key(Key::Enter);
        assert_eq!(m.on_key(Key::F(4)), Outcome::Stay);
    }

    #[test]
    fn rendering_is_sliced_not_synchronous() {
        let mut m = model();
        m.on_key(Key::Enter);
        // entering the viewer did no iterations at all
        assert_eq!(m.render().unwrap().done(), 0);
        assert!(m.is_rendering());
        let mut v = Vec::new();
        assert!(m.tick(&mut v));
        assert_eq!(m.render().unwrap().done(), crate::ifs::SLICE);
        run_to_end(&mut m);
        assert_eq!(m.render().unwrap().done(), ITER_DEFAULT);
        assert!(!m.is_rendering());
    }

    #[test]
    fn more_iterations_continue_fewer_restart() {
        let mut m = model();
        m.on_key(Key::Enter);
        run_to_end(&mut m);
        let lit = m.render().unwrap().lit();
        m.on_key(Key::Up);
        assert_eq!(m.render().unwrap().done(), ITER_DEFAULT, "must not restart");
        assert!(m.is_rendering());
        run_to_end(&mut m);
        assert!(m.render().unwrap().lit() >= lit);
        m.on_key(Key::Down);
        assert_eq!(m.render().unwrap().done(), 0, "fewer iterations restarts");
    }

    #[test]
    fn new_seed_asks_the_shell_then_restarts_with_a_different_picture() {
        let mut m = model();
        m.on_key(Key::Enter);
        let a = run_to_end(&mut m);
        assert_eq!(m.on_key(Key::Char('n')), Outcome::NewSeed);
        m.reseed(99);
        assert_eq!(m.render().unwrap().done(), 0);
        let b = run_to_end(&mut m);
        assert_ne!(a, b);
    }

    #[test]
    fn area_change_restarts_the_render() {
        let mut m = model();
        m.on_key(Key::Enter);
        run_to_end(&mut m);
        m.set_area(300, 300);
        assert_eq!(m.render().unwrap().done(), 0);
        assert_eq!(m.render().unwrap().width(), 300);
    }

    #[test]
    fn gallery_draws_a_small_picture_of_the_highlighted_preset() {
        let mut m = model();
        m.set_preview_area(336, 200);
        assert!(m.is_rendering());
        assert_eq!(run_to_end(&mut m).iter().filter(|p| p.1 >= 200).count(), 0);
        assert!(!m.is_rendering(), "it stops by itself");
        m.on_key(Key::Down);
        assert!(m.is_rendering(), "a new preset draws again");
        // opening one starts the full-size picture, and coming back the small one
        m.on_key(Key::Enter);
        assert_eq!(m.render().unwrap().height(), 440);
        m.on_key(Key::Backspace);
        assert_eq!(m.render().unwrap().height(), 200);
    }

    #[test]
    fn tick_is_idle_in_the_gallery() {
        let mut m = model();
        assert!(!m.tick(&mut Vec::new()));
    }
}
