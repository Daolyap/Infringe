//! The Peyle Post: missions are its front pages, and the debrief is tomorrow's edition about you.

use super::ui::*;
use crate::render::press;
use macroquad::prelude::*;

pub const INK: Color = Color::new(0.106, 0.098, 0.09, 1.0);
pub const FADED: Color = Color::new(0.36, 0.33, 0.29, 1.0);
pub const RED: Color = Color::new(0.753, 0.10, 0.11, 1.0);
pub const PAPER: Color = Color::new(0.914, 0.882, 0.80, 1.0);

/// A printed photograph, and how much of the 640x360 frame it takes.
pub const PHOTO: (i32, i32) = (520, 330);
pub const CROP: (i32, i32) = (346, 220);

pub fn texture(w: i32, h: i32, rgba: &[u8]) -> Texture2D {
    let t = Texture2D::from_rgba8(w as u16, h as u16, rgba);
    t.set_filter(FilterMode::Linear);
    t
}

/// Newsprint, the photographs already printed, and one spot for the latest.
pub struct Press {
    sheet: Texture2D,
    photos: std::collections::HashMap<String, Texture2D>,
}

impl Press {
    pub fn new() -> Press {
        Press { sheet: texture(480, 520, &press::newsprint(480, 520, 11)), photos: Default::default() }
    }

    /// The photograph that goes with a directive (from `assets/papers`).
    pub fn photo(&mut self, id: &str) -> Option<&Texture2D> {
        // The war's operations use whichever of these fits.
        let id = crate::sim::operations::photo_of(id);
        if !self.photos.contains_key(id) {
            let (_, png) = super::papers_list::PAPERS.iter().find(|p| p.0 == id)?;
            let img = image::load_from_memory(png).ok()?.to_rgb8();
            let px: Vec<u32> = img.pixels().map(|p| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32).collect();
            let (w, h) = (img.width() as i32, img.height() as i32);
            self.photos.insert(id.to_string(), texture(PHOTO.0, PHOTO.1, &press::halftone(&px, w, (0, 0, w, h), PHOTO.0, PHOTO.1)));
        }
        self.photos.get(id)
    }

    /// A page lying on two older ones.
    pub fn sheet(&self, x: f32, y: f32, w: f32, h: f32, s: f32) {
        let tilt = |a: f32, dx: f32, dy: f32, k: f32| {
            draw_texture_ex(&self.sheet, x + dx * s, y + dy * s, Color::new(k, k * 0.98, k * 0.94, 1.0), DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: a, flip_y: true, ..Default::default() });
        };
        draw_rectangle(x + 8.0 * s, y + 10.0 * s, w, h, Color::new(0.0, 0.0, 0.0, 0.4));
        tilt(-0.026, -5.0, 5.0, 0.55);
        tilt(0.018, 5.0, 4.0, 0.7);
        draw_rectangle(x + 3.0 * s, y + 4.0 * s, w, h, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_texture_ex(&self.sheet, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }
}

/// The red box with the name in it. Returns the y under it.
pub fn masthead(ui: &Ui, x: f32, y: f32, w: f32, dateline: &str, price: &str) -> f32 {
    let s = ui.s;
    let h = 64.0 * s;
    draw_rectangle(x, y, w, h, RED);
    let size = 50.0;
    ui.text("THE PEYLE POST", x + 12.0 * s, y + 51.0 * s, size, PAPER, &ui.head);
    let lines = ["THE COUNTY'S FAVOURITE", "SINCE 1888", price];
    for (i, l) in lines.iter().enumerate() {
        let tw = ui.measure(l, 13.0, &ui.bold);
        ui.text(l, x + w - tw - 12.0 * s, y + (20.0 + 16.0 * i as f32) * s, 13.0, PAPER, &ui.bold);
    }
    let y = y + h + 16.0 * s;
    ui.text(dateline, x, y, 13.0, INK, &ui.serif_i);
    draw_rectangle(x, y + 5.0 * s, w, 1.5 * s, INK);
    y + 7.0 * s
}

/// A headline that fills the width in at most `lines` lines. Returns the y under it.
pub fn headline(ui: &Ui, text: &str, x: f32, y: f32, w: f32, max: f32, lines: usize, c: Color) -> f32 {
    let mut size = max;
    let mut ls = ui.wrap(text, w, size, &ui.head);
    while (ls.len() > lines || ls.iter().any(|l| ui.measure(l, size, &ui.head) > w)) && size > 20.0 {
        size -= 2.0;
        ls = ui.wrap(text, w, size, &ui.head);
    }
    let mut yy = y;
    for l in ls.iter() {
        yy += size * 0.98 * ui.s;
        ui.text(l, x, yy, size, c, &ui.head);
        yy += size * 0.14 * ui.s;
    }
    yy + 6.0 * ui.s
}

/// Serif body text in a column. Returns the y of the next line.
pub fn column(ui: &Ui, text: &str, x: f32, y: f32, w: f32, size: f32, c: Color, font: &Font) -> f32 {
    let mut y = y;
    for l in ui.wrap(text, w, size, font) {
        ui.text(&l, x, y, size, c, font);
        y += size * 1.18 * ui.s * if size <= 26.0 { ui.ts } else { 1.0 };
    }
    y
}

/// Someone's rubber stamp, at an angle.
pub fn stamp(ui: &Ui, text: &str, cx: f32, cy: f32, size: f32, rot: f32, c: Color) {
    let w = ui.measure(text, size, &ui.head);
    let s = ui.s;
    let (hw, hh) = (w * 0.5 + 12.0 * s, size * 0.62 * s);
    let r = |x: f32, y: f32| vec2(cx + x * rot.cos() - y * rot.sin(), cy + x * rot.sin() + y * rot.cos());
    let q = [r(-hw, -hh), r(hw, -hh), r(hw, hh), r(-hw, hh)];
    // The ink takes the picture off under it.
    let under = Color::new(PAPER.r, PAPER.g, PAPER.b, 0.78 * c.a);
    draw_triangle(q[0], q[1], q[2], under);
    draw_triangle(q[0], q[2], q[3], under);
    for i in 0..4 {
        draw_line(q[i].x, q[i].y, q[(i + 1) % 4].x, q[(i + 1) % 4].y, 4.0 * s, c);
    }
    let at = r(-w * 0.5, size * 0.42 * s);
    ui.text_rot(text, at.x, at.y, size, c, &ui.head, rot);
}

/// A photograph with a hairline round it and a caption under. Returns the y under both.
pub fn photo(ui: &Ui, t: Option<&Texture2D>, x: f32, y: f32, w: f32, h: f32, caption: &str) -> f32 {
    match t {
        Some(t) => draw_texture_ex(t, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() }),
        None => {
            draw_rectangle(x, y, w, h, Color::new(0.75, 0.72, 0.65, 1.0));
            ui.text("PICTURE WITHHELD", x + 14.0 * ui.s, y + h * 0.5, 26.0, FADED, &ui.head);
        }
    }
    draw_rectangle_lines(x, y, w, h, 2.0 * ui.s, INK);
    column(ui, caption, x, y + h + 14.0 * ui.s, w, 13.0, FADED, &ui.serif_i)
}

/// White on black, for a box's title.
pub fn boxed(ui: &Ui, text: &str, x: f32, y: f32, w: f32, c: Color) -> f32 {
    let s = ui.s;
    draw_rectangle(x, y, w, 21.0 * s, c);
    ui.text(text, x + 7.0 * s, y + 16.0 * s, 15.0, PAPER, &ui.bold);
    y + 21.0 * s
}

/// The line under the masthead: day, edition and weather, the same for the same story.
pub fn dateline(id: &str, late: bool) -> String {
    let h = id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let day = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"][(h % 6) as usize];
    let w = ["Drizzle, then screaming", "Bright spells, falling masonry", "Fog (official)", "Mild. Do not go out in it", "Showers, some of them rain", "Dry, with a chance of tram"][(h / 7 % 6) as usize];
    format!("{}   ·   {}   ·   Weather: {}", day, if late { "LATE FINAL" } else { "First edition" }, w)
}
