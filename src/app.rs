//! Keys -> core, and drawing. The fractal is drawn progressively: each pump
//! tick plots only the pixels that turned on, and a full redraw (focus,
//! resize) replays them as horizontal runs.

use flames_core::model::{Model, Outcome, Screen as View};
use gam::menu::Point;
use gam::GlyphStyle;
use precursor_appkit::keys::Key;
use precursor_appkit::rng::Trng;
use precursor_appkit::screen::Screen;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    trng: Trng,
    model: Model,
    status: String,
    /// Top of the content area from the last draw (the fractal's y origin).
    content_top: isize,
}

impl App {
    pub fn new(screen: Screen, trng: Trng) -> Self {
        let (seed, status) = match trng.try_u32() {
            Ok(s) => (s, String::new()),
            Err(_) => (1, "TRNG unavailable: fixed seed".to_string()),
        };
        let mut app = Self { screen, trng, model: Model::new(seed), status, content_top: 0 };
        app.fit_area();
        app
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    pub fn wants_tick(&self) -> bool { self.model.is_rendering() }

    /// Same geometry as `Screen::header` / `Screen::footer`.
    fn fit_area(&mut self) -> (isize, isize) {
        let size = self.screen.size();
        let top = self.screen.line_height(GlyphStyle::Bold) + 8;
        let bottom = size.y - self.screen.line_height(GlyphStyle::Small) - 6;
        self.model.set_area(size.x as i32, (bottom - top).max(1) as i32);
        (top, bottom)
    }

    pub fn on_key(&mut self, key: Key) -> Action {
        match self.model.on_key(key) {
            Outcome::Leave => return Action::Leave,
            Outcome::NewSeed => match self.trng.try_u32() {
                Ok(s) => {
                    self.status.clear();
                    self.model.reseed(s);
                }
                Err(_) => self.status = "TRNG unavailable".to_string(),
            },
            Outcome::Stay => {}
        }
        Action::Stay
    }

    pub fn on_foreground(&mut self) {
        self.screen.refresh_size();
        self.fit_area();
        self.draw();
    }

    /// One render slice: plot just the new pixels, in the list's preview or full size.
    pub fn on_tick(&mut self) {
        let mut fresh = Vec::new();
        self.model.tick(&mut fresh);
        let top = self.content_top;
        self.screen.fill_rects(
            fresh.iter().map(|&(x, y)| {
                let p = Point::new(x as isize, y as isize + top);
                (p, p)
            }),
            gam::menu::PixelColor::Dark,
        );
        self.screen.flush();
    }

    pub fn draw(&mut self) {
        self.screen.clear();
        match self.model.screen {
            View::Gallery => self.draw_gallery(),
            View::Viewing => self.draw_viewing(),
        }
        self.screen.flush();
    }

    fn draw_gallery(&mut self) {
        let top = self.screen.header("Fractals");
        let bottom = self.screen.footer("↑↓ choose · ←→ detail · ⏎ open · Backspace leave");
        let line = self.screen.line_height(GlyphStyle::Small);
        let info = if self.status.is_empty() {
            format!("Detail: {} thousand points", self.model.iterations / 1000)
        } else {
            self.status.clone()
        };
        self.screen.text(bottom - line, GlyphStyle::Small, &info);
        let labels = self.model.labels();
        // The list takes the rows it needs; the highlighted fractal grows in what is left.
        let row_h = self.screen.line_height(GlyphStyle::Regular) + 4;
        let list_bottom = (top + row_h * labels.len() as isize).min(bottom - line);
        let rows = self.screen.list(top, list_bottom, &labels, &self.model.list);
        self.model.set_visible(rows);
        self.content_top = list_bottom + 4;
        let room = bottom - line - 4 - self.content_top;
        let (w, h) = if room >= 60 { (self.screen.size().x as i32, room as i32) } else { (0, 0) };
        self.model.set_preview_area(w, h);
        self.draw_render();
    }

    fn draw_viewing(&mut self) {
        let (top, _) = self.fit_area();
        let title = format!("{} · {} thousand points", self.model.preset_name(), self.model.iterations / 1000);
        self.content_top = self.screen.header(&title).max(top);
        self.screen.footer("↑↓ detail · n grow it again · Backspace list");
        self.draw_render();
    }

    /// Everything drawn so far, as horizontal runs.
    fn draw_render(&self) {
        let top = self.content_top;
        if let Some(r) = self.model.render() {
            self.screen.fill_rects(
                r.runs().into_iter().map(|(y, x0, x1)| {
                    (Point::new(x0 as isize, y as isize + top), Point::new(x1 as isize, y as isize + top))
                }),
                gam::menu::PixelColor::Dark,
            );
        }
    }
}
