//! UI rendering for Fractal Flames.

extern crate alloc;
use alloc::format;
use alloc::string::String;

use gam::{Gam, Point, Line, TextView, TextBounds, GlyphStyle};

use crate::app::{FlamesApp, AppState, RENDER_W, RENDER_H};
use crate::ifs;

const SCREEN_W: i16 = 336;
const HEADER_H: i16 = 30;
const FOOTER_Y: i16 = 490;

fn draw_header(gam: &Gam, title: &str) {
    gam.draw_rectangle(Point::new(0, 0), Point::new(SCREEN_W, HEADER_H)).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, 2), Point::new(SCREEN_W - 8, HEADER_H)),
    );
    tv.style = GlyphStyle::Bold;
    tv.invert = true;
    tv.text = String::from(title);
    gam.post_textview(&mut tv).ok();
}

fn draw_footer(gam: &Gam, text: &str) {
    gam.draw_line(Line::new(Point::new(0, FOOTER_Y), Point::new(SCREEN_W, FOOTER_Y))).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, FOOTER_Y + 4), Point::new(SCREEN_W - 8, FOOTER_Y + 40)),
    );
    tv.style = GlyphStyle::Small;
    tv.text = String::from(text);
    gam.post_textview(&mut tv).ok();
}

pub fn draw(gam: &Gam, app: &FlamesApp) {
    gam.clear().ok();

    match app.state {
        AppState::Gallery => draw_gallery(gam, app),
        AppState::Viewing => draw_viewing(gam, app),
    }

    gam.redraw().ok();
}

fn draw_gallery(gam: &Gam, app: &FlamesApp) {
    draw_header(gam, "Fractal Flames");

    let start_y: i16 = 45;
    let line_h: i16 = 38;

    for (i, preset) in ifs::PRESETS.iter().enumerate() {
        let y = start_y + (i as i16) * line_h;
        let selected = i == app.cursor;

        if selected {
            gam.draw_rectangle(
                Point::new(4, y - 2),
                Point::new(SCREEN_W - 4, y + line_h - 6),
            ).ok();
        }

        let label = format!("{} ({}T)",
            preset.name, preset.transforms.len());

        let mut tv = TextView::new(
            TextBounds::BoundingBox(
                Point::new(12, y),
                Point::new(SCREEN_W - 12, y + line_h),
            ),
        );
        tv.style = GlyphStyle::Regular;
        if selected { tv.invert = true; }
        tv.text = label;
        gam.post_textview(&mut tv).ok();
    }

    // Iterations display
    let info_y = start_y + (ifs::PRESETS.len() as i16) * line_h + 10;
    let mut tv = TextView::new(
        TextBounds::BoundingBox(
            Point::new(12, info_y),
            Point::new(SCREEN_W - 12, info_y + 40),
        ),
    );
    tv.style = GlyphStyle::Small;
    tv.text = format!("Iterations: {} (Left/Right to adjust)", app.iterations);
    gam.post_textview(&mut tv).ok();

    draw_footer(gam, "Up/Down: browse  Enter: render  Menu: quit");
}

fn draw_viewing(gam: &Gam, app: &FlamesApp) {
    let preset = &ifs::PRESETS[app.cursor];
    let title = format!("{} ({}K iter)", preset.name, app.iterations / 1000);
    draw_header(gam, &title);

    // Render bitmap with run-length optimization
    let content_y: i16 = HEADER_H + 2;
    let row_bytes = (RENDER_W / 8) as usize;

    for py in 0..RENDER_H as usize {
        let screen_y = content_y + py as i16;
        if screen_y >= FOOTER_Y { break; }

        let row_start = py * row_bytes;
        let mut x = 0i16;
        while (x as i32) < RENDER_W {
            let byte_idx = row_start + (x as usize / 8);
            if byte_idx >= app.bitmap.len() { break; }
            let byte = app.bitmap[byte_idx];
            let bit = 7 - (x as usize % 8);

            if (byte >> bit) & 1 == 1 {
                let run_start = x;
                while (x as i32) < RENDER_W {
                    let bi = row_start + (x as usize / 8);
                    if bi >= app.bitmap.len() { break; }
                    let b = app.bitmap[bi];
                    let bt = 7 - (x as usize % 8);
                    if (b >> bt) & 1 == 0 { break; }
                    x += 1;
                }
                gam.draw_line(Line::new(
                    Point::new(run_start, screen_y),
                    Point::new(x - 1, screen_y),
                )).ok();
            } else {
                x += 1;
            }
        }
    }

    draw_footer(gam, "Up/Down: iterations  Enter/Left: back");
}
