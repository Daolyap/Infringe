//! Screen-space UI helpers: the font, scaled text, and menu lists that work by mouse or keys.
//! The look is biological: membranes, a pulse, teal glow on dark.

use macroquad::prelude::*;

pub const TEAL: Color = Color::new(0.25, 0.88, 0.78, 1.0);
pub const TEAL_DIM: Color = Color::new(0.12, 0.42, 0.38, 1.0);
pub const BONE: Color = Color::new(0.90, 0.87, 0.80, 1.0);
pub const BLOOD: Color = Color::new(0.75, 0.08, 0.10, 1.0);

pub struct Ui {
    pub bold: Font,
    pub semi: Font,
    pub med: Font,
    /// The Peyle Post's faces: headlines, and three weights of body.
    pub head: Font,
    pub serif: Font,
    pub serif_b: Font,
    pub serif_i: Font,
    /// Membranes already grown, by size: skin and veins.
    skins: std::cell::RefCell<std::collections::HashMap<(i32, i32), (Texture2D, Texture2D)>>,
    pub s: f32,
    pub t: f32,
    /// Accessibility: body text (26 and under) is drawn this much larger.
    pub ts: f32,
}

impl Ui {
    pub fn new() -> Ui {
        let bold = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/BarlowCondensed-Bold.ttf")).unwrap();
        let semi = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/BarlowCondensed-SemiBold.ttf")).unwrap();
        let med = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/BarlowCondensed-Medium.ttf")).unwrap();
        let head = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/Anton-Regular.ttf")).unwrap();
        let serif = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/OldStandard-Regular.ttf")).unwrap();
        let serif_b = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/OldStandard-Bold.ttf")).unwrap();
        let serif_i = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/OldStandard-Italic.ttf")).unwrap();
        Ui { bold, semi, med, head, serif, serif_b, serif_i, skins: Default::default(), s: 1.0, t: 0.0, ts: 1.0 }
    }

    pub fn begin(&mut self, t: f32) {
        self.s = (screen_height() / 720.0).max(0.5);
        self.t = t;
    }

    /// Glyphs are baked at a few sizes only; anything in between is scaled. Animating the size
    /// (banners, the rank, the streak) used to bake a fresh atlas every frame and dropped frames.
    fn baked(px: f32) -> (u16, f32) {
        const SIZES: [u16; 9] = [12, 16, 20, 24, 32, 44, 64, 96, 144];
        let px = px.max(6.0);
        let b = SIZES.iter().copied().find(|&b| b as f32 >= px).unwrap_or(144);
        (b, px / b as f32)
    }

    fn px(&self, size: f32) -> f32 {
        size * self.s * if size <= 26.0 { self.ts } else { 1.0 }
    }

    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color, font: &Font) -> f32 {
        let (fs, k) = Self::baked(self.px(size));
        draw_text_ex(s, x, y, TextParams { font: Some(font), font_size: fs, font_scale: k, color: c, ..Default::default() });
        measure_text(s, Some(font), fs, k).width
    }

    /// Text turned by `rot` radians about its start.
    pub fn text_rot(&self, s: &str, x: f32, y: f32, size: f32, c: Color, font: &Font, rot: f32) {
        let (fs, k) = Self::baked(self.px(size));
        draw_text_ex(s, x, y, TextParams { font: Some(font), font_size: fs, font_scale: k, color: c, rotation: rot, ..Default::default() });
    }

    pub fn measure(&self, s: &str, size: f32, font: &Font) -> f32 {
        let (fs, k) = Self::baked(self.px(size));
        measure_text(s, Some(font), fs, k).width
    }

    pub fn shadow_text(&self, s: &str, x: f32, y: f32, size: f32, c: Color, font: &Font) -> f32 {
        self.text(s, x + 2.0 * self.s, y + 2.0 * self.s, size, Color::new(0.0, 0.0, 0.0, c.a * 0.8), font);
        self.text(s, x, y, size, c, font)
    }

    pub fn center(&self, s: &str, cx: f32, y: f32, size: f32, c: Color, font: &Font) {
        let w = self.measure(s, size, font);
        self.shadow_text(s, cx - w * 0.5, y, size, c, font);
    }

    /// Word-wrap into lines no wider than `w`.
    pub fn wrap(&self, s: &str, w: f32, size: f32, font: &Font) -> Vec<String> {
        let mut lines = Vec::new();
        let mut cur = String::new();
        for word in s.split_whitespace() {
            let next = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
            if self.measure(&next, size, font) > w && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            } else {
                cur = next;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }

    /// A membrane: living tissue stretched to fit, with veins that light on the ship's pulse.
    pub fn panel(&self, x: f32, y: f32, w: f32, h: f32) {
        use crate::render::flesh::{membrane, PAD};
        let px = 2.0 * self.s;
        // Grown in steps, so a panel that changes size doesn't regrow every frame.
        let (gw, gh) = ((((w / px) / 6.0).round() as i32 * 6).max(18), (((h / px) / 6.0).round() as i32 * 6).max(12));
        let mut skins = self.skins.borrow_mut();
        if skins.len() > 48 {
            skins.clear();
        }
        let (skin, veins) = skins.entry((gw, gh)).or_insert_with(|| {
            let (tw, th, a, b) = membrane(gw, gh, (gw * 7 + gh * 13) as u32);
            let t = |d: &[u8]| {
                let t = Texture2D::from_rgba8(tw as u16, th as u16, d);
                t.set_filter(FilterMode::Nearest);
                t
            };
            (t(&a), t(&b))
        });
        let (kx, ky) = (w / gw as f32, h / gh as f32);
        let (ox, oy) = (x - PAD as f32 * kx, y - PAD as f32 * ky);
        let size = Some(vec2(w + 2.0 * PAD as f32 * kx, h + 2.0 * PAD as f32 * ky));
        draw_texture_ex(skin, ox, oy, WHITE, DrawTextureParams { dest_size: size, ..Default::default() });
        // Two beats close together, then a rest.
        let b = (self.t * 0.9).fract();
        let k = (1.0 - (b - 0.1).abs() * 9.0).max(0.0) + 0.7 * (1.0 - (b - 0.32).abs() * 9.0).max(0.0);
        draw_texture_ex(veins, ox, oy, Color::new(TEAL.r, TEAL.g, TEAL.b, 0.10 + 0.38 * k), DrawTextureParams { dest_size: size, ..Default::default() });
    }
}

/// A vertical menu. Returns Some(index) when chosen.
pub struct Menu {
    pub sel: usize,
    /// First row shown when the list scrolls.
    pub top: usize,
}

impl Menu {
    pub fn new() -> Menu {
        Menu { sel: 0, top: 0 }
    }

    pub fn nav(&mut self, n: usize) -> bool {
        if n == 0 {
            return false;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) || super::pad::menu_down() {
            self.sel = (self.sel + 1) % n;
            return true;
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || super::pad::menu_up() {
            self.sel = (self.sel + n - 1) % n;
            return true;
        }
        self.sel = self.sel.min(n - 1);
        false
    }

    /// Draw items; hover selects, click or Enter chooses.
    pub fn draw(&mut self, ui: &Ui, items: &[(String, bool)], x: f32, y: f32, size: f32, gap: f32) -> Option<usize> {
        self.draw_rows(ui, items, x, y, size, gap, usize::MAX)
    }

    /// As `draw`, showing at most `rows` items and scrolling to keep the selection in view.
    pub fn draw_rows(&mut self, ui: &Ui, items: &[(String, bool)], x: f32, y: f32, size: f32, gap: f32, rows: usize) -> Option<usize> {
        let (mx, my) = mouse_position();
        let mut chosen = None;
        let rows = rows.max(1);
        if items.len() > rows {
            let wheel = mouse_wheel().1;
            if wheel > 0.0 {
                self.top = self.top.saturating_sub(1);
            } else if wheel < 0.0 {
                self.top += 1;
            }
            if self.sel < self.top {
                self.top = self.sel;
            }
            if self.sel >= self.top + rows && wheel == 0.0 {
                self.top = self.sel + 1 - rows;
            }
            self.top = self.top.min(items.len() - rows);
            self.sel = self.sel.clamp(self.top, self.top + rows - 1);
            if self.top > 0 {
                ui.shadow_text("MORE ^", x, y - gap * 0.7 * ui.s, size * 0.6, TEAL_DIM, &ui.bold);
            }
            if self.top + rows < items.len() {
                ui.shadow_text("MORE v", x, y + rows as f32 * gap * ui.s - gap * 0.3 * ui.s, size * 0.6, TEAL_DIM, &ui.bold);
            }
        } else {
            self.top = 0;
        }
        for (i, (label, enabled)) in items.iter().enumerate() {
            if i < self.top || i >= self.top + rows {
                continue;
            }
            let yy = y + (i - self.top) as f32 * gap * ui.s;
            let w = ui.measure(label, size, &ui.bold) + 30.0 * ui.s;
            let h = gap * ui.s;
            let hover = mx >= x - 10.0 && mx <= x + w && my >= yy - h * 0.8 && my <= yy + h * 0.2;
            if hover && (mouse_delta_position().length() > 0.0) {
                self.sel = i;
            }
            let on = self.sel == i;
            let col = if !enabled {
                Color::new(0.4, 0.4, 0.42, 1.0)
            } else if on {
                TEAL
            } else {
                BONE
            };
            if on {
                let pulse = (ui.t * 6.0).sin() * 0.5 + 0.5;
                // An eye opens beside it, and a cut opens under it.
                let (ex, ey, r) = (x - 13.0 * ui.s, yy - size * 0.36 * ui.s, size * 0.24 * ui.s);
                draw_ellipse(ex, ey, r * 1.35, r * (0.75 + 0.1 * pulse), 0.0, TEAL);
                draw_ellipse(ex, ey, r * (0.22 + 0.12 * pulse), r * 0.72, 0.0, Color::new(0.02, 0.03, 0.04, 1.0));
                let cut = ui.measure(label, size, &ui.bold);
                draw_triangle(vec2(x + 6.0 * ui.s, yy + size * 0.12 * ui.s), vec2(x + 6.0 * ui.s, yy + size * 0.2 * ui.s), vec2(x + 6.0 * ui.s + cut, yy + size * 0.13 * ui.s), BLOOD);
            }
            ui.shadow_text(label, x + if on { 6.0 * ui.s } else { 0.0 }, yy, size, col, &ui.bold);
            if *enabled && on && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || super::pad::menu_ok() || (hover && is_mouse_button_pressed(MouseButton::Left))) {
                chosen = Some(i);
            }
        }
        chosen
    }
}
