//! Keys -> core, and drawing: the fractal over the whole screen, and words along
//! the bottom while somebody is there to read them.

use flames_core::ifs::KINDS;
use flames_core::model::{Model, Outcome};
use flames_core::raster::Raster;
use gam::menu::{PixelColor, Point};
use gam::GlyphStyle;
use precursor_appkit::keys::Key;
use precursor_appkit::rng::Trng;
use precursor_appkit::screen::{Screen, MARGIN};

/// Height of the words along the bottom.
const WORDS: isize = 78;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    trng: Trng,
    model: Model,
    status: &'static str,
    /// The picture as it is on the screen, and how many rows of it.
    shown: Raster,
    shown_rows: isize,
}

impl App {
    pub fn new(screen: Screen, trng: Trng) -> Self {
        let size = screen.size();
        let model = Model::new(size.x as i32, size.y as i32, (size.y - WORDS) as i32);
        Self { screen, trng, model, status: "", shown: Raster::default(), shown_rows: 0 }
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    /// The pump runs only while something grows or moves.
    pub fn wants_tick(&self) -> bool { self.model.animating() }

    pub fn on_tick(&mut self) {
        let growing = self.model.growing();
        let news = self.model.tick();
        if self.rows() != self.shown_rows || growing != self.model.growing() {
            self.draw();
        } else if news {
            self.draw_changes();
        }
    }

    pub fn on_key(&mut self, key: Key) -> Action {
        self.status = "";
        match self.model.on_key(key) {
            Outcome::Leave => return Action::Leave,
            Outcome::NewNumber => match self.trng.try_u32() {
                Ok(n) => self.model.grow_wild(n),
                Err(_) => self.status = "No seeds just now. Try again.",
            },
            Outcome::Stay => {}
        }
        Action::Stay
    }

    pub fn on_foreground(&mut self) {
        self.screen.refresh_size();
        self.draw();
    }

    /// Rows of the picture that can be seen.
    fn rows(&self) -> isize { self.screen.size().y - if self.model.words() { WORDS } else { 0 } }

    /// Runs of dots in row `y` as rectangles.
    fn run(y: usize) -> impl Fn((usize, usize)) -> (Point, Point) {
        move |(x, n)| (Point::new(x as isize, y as isize), Point::new((x + n) as isize - 1, y as isize))
    }

    pub fn draw(&mut self) {
        self.screen.clear();
        let rows = self.rows();
        let picture = self.model.picture();
        for y in 0..(rows as usize).min(picture.height()) {
            self.screen.fill_rects(picture.runs(y).map(Self::run(y)), PixelColor::Dark);
        }
        if self.model.words() {
            self.draw_words(rows);
        }
        self.screen.flush();
        self.shown.clone_from(picture);
        self.shown_rows = rows;
    }

    /// Only what is different from the last frame.
    fn draw_changes(&mut self) {
        let picture = self.model.picture();
        for y in 0..(self.shown_rows as usize).min(picture.height()) {
            for (dark, ink) in [(false, PixelColor::Light), (true, PixelColor::Dark)] {
                self.screen.fill_rects(picture.new_runs(&self.shown, y, dark).map(Self::run(y)), ink);
            }
        }
        self.screen.flush();
        self.shown.clone_from(picture);
    }

    fn draw_words(&self, top: isize) {
        let (size, m) = (self.screen.size(), &self.model);
        self.screen.line(Point::new(0, top), Point::new(size.x - 1, top));
        let line = |y: isize, style, text: &str| {
            self.screen.text_in(Point::new(MARGIN, top + y), Point::new(size.x - MARGIN, top + y + 17), style, text);
        };
        let f = m.fractal();
        self.screen.text_in(Point::new(MARGIN, top + 4), Point::new(220, top + 22), GlyphStyle::Bold, &f.name);
        let n = KINDS as isize;
        for i in 0..n {
            let x = size.x - MARGIN - (n - i) * 10;
            let r = if m.kind() == Some(i as usize) { 2 } else { 0 };
            self.screen.fill(Point::new(x - r, top + 12 - r), Point::new(x + r + 1, top + 13 + r), PixelColor::Dark);
        }
        line(23, GlyphStyle::Small, if self.status.is_empty() { f.about } else { self.status });
        let fall = match (m.falling, m.held) {
            (true, false) => "⏎ stop here",
            (true, true) => "⏎ fall on",
            _ => "⏎ fall into it",
        };
        line(43, GlyphStyle::Small, &format!("n grow a new one · {fall} · ↑↓ bend"));
        line(60, GlyphStyle::Small, "←→ the known ones · r again · Backspace leave");
    }
}
