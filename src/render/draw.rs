//! A software canvas: the world is drawn pixel by pixel into a 640x360 buffer.

use macroquad::math::{vec2, Vec2};

#[inline]
pub fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}
#[inline]
pub fn ch(c: u32) -> (f32, f32, f32) {
    (((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32)
}
#[inline]
pub fn pack(r: f32, g: f32, b: f32) -> u32 {
    ((r.clamp(0.0, 255.0) as u32) << 16) | ((g.clamp(0.0, 255.0) as u32) << 8) | b.clamp(0.0, 255.0) as u32
}
#[inline]
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let (ar, ag, ab) = ch(a);
    let (br, bg, bb) = ch(b);
    pack(ar + (br - ar) * t, ag + (bg - ag) * t, ab + (bb - ab) * t)
}
#[inline]
pub fn mul(a: u32, k: f32) -> u32 {
    let (r, g, b) = ch(a);
    pack(r * k, g * k, b * k)
}
#[inline]
pub fn add(a: u32, b: u32, k: f32) -> u32 {
    let (ar, ag, ab) = ch(a);
    let (br, bg, bb) = ch(b);
    pack(ar + br * k, ag + bg * k, ab + bb * k)
}

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    /// World position of the top-left pixel.
    pub ox: i32,
    pub oy: i32,
    /// Figure mask (outline and rim pass).
    pub sil: Vec<u8>,
    pub sil_on: u8,
    /// Pixels that keep their own light (glow).
    pub emit: Vec<u8>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        let n = (w * h) as usize;
        Canvas { w, h, px: vec![0; n], ox: 0, oy: 0, sil: vec![0; n], sil_on: 0, emit: vec![0; n] }
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = (y * self.w + x) as usize;
            self.px[i] = c;
            if self.sil_on != 0 {
                self.sil[i] = self.sil_on;
            }
        }
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> u32 {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize]
        } else {
            0
        }
    }
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: u32, a: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = (y * self.w + x) as usize;
            self.px[i] = mix(self.px[i], c, a.clamp(0.0, 1.0));
        }
    }
    #[inline]
    pub fn glow(&mut self, x: i32, y: i32, c: u32, a: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = (y * self.w + x) as usize;
            self.px[i] = add(self.px[i], c, a);
            self.emit[i] = 255;
        }
    }
    #[inline]
    pub fn mark_emit(&mut self, x: i32, y: i32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.emit[(y * self.w + x) as usize] = 255;
        }
    }
    /// World-space put.
    #[inline]
    pub fn wput(&mut self, x: f32, y: f32, c: u32) {
        self.put(x.floor() as i32 - self.ox, y.floor() as i32 - self.oy, c);
    }
    #[inline]
    pub fn wblend(&mut self, x: f32, y: f32, c: u32, a: f32) {
        self.blend(x.floor() as i32 - self.ox, y.floor() as i32 - self.oy, c, a);
    }
    pub fn to_screen(&self, p: Vec2) -> Vec2 {
        vec2(p.x - self.ox as f32, p.y - self.oy as f32)
    }

    pub fn rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, c: u32) {
        for y in y0.max(0)..(y0 + h).min(self.h) {
            for x in x0.max(0)..(x0 + w).min(self.w) {
                self.put(x, y, c);
            }
        }
    }
    pub fn rect_a(&mut self, x0: i32, y0: i32, w: i32, h: i32, c: u32, a: f32) {
        for y in y0.max(0)..(y0 + h).min(self.h) {
            for x in x0.max(0)..(x0 + w).min(self.w) {
                self.blend(x, y, c, a);
            }
        }
    }
    pub fn wrect(&mut self, x0: f32, y0: f32, w: f32, h: f32, c: u32) {
        self.rect(x0.floor() as i32 - self.ox, y0.floor() as i32 - self.oy, w.round() as i32, h.round() as i32, c);
    }

    /// A capsule from a (radius ra) to b (radius rb), world space. `shade` darkens away from the light.
    pub fn capsule(&mut self, a: Vec2, b: Vec2, ra: f32, rb: f32, c: u32, rim: Option<u32>) {
        let a = self.to_screen(a);
        let b = self.to_screen(b);
        let r = ra.max(rb);
        let x0 = (a.x.min(b.x) - r - 1.0).floor() as i32;
        let x1 = (a.x.max(b.x) + r + 1.0).ceil() as i32;
        let y0 = (a.y.min(b.y) - r - 1.0).floor() as i32;
        let y1 = (a.y.max(b.y) + r + 1.0).ceil() as i32;
        if x1 < 0 || y1 < 0 || x0 >= self.w || y0 >= self.h {
            return;
        }
        let ab = b - a;
        let l2 = ab.length_squared().max(0.0001);
        for y in y0.max(0)..=y1.min(self.h - 1) {
            for x in x0.max(0)..=x1.min(self.w - 1) {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
                let q = a + ab * t;
                let rr = ra + (rb - ra) * t;
                let d = (p - q).length();
                if d <= rr {
                    let mut col = c;
                    if let Some(rc) = rim {
                        // Lit from above-left: the top edge catches the rim colour.
                        let n = (p - q) / rr.max(0.5);
                        let lit = (-n.y * 0.8 - n.x * 0.3).max(0.0);
                        if d > rr - 1.2 && lit > 0.4 {
                            col = mix(col, rc, 0.55);
                        } else if n.y > 0.5 && d > rr * 0.5 {
                            col = mul(col, 0.8);
                        }
                    }
                    self.put(x, y, col);
                }
            }
        }
    }

    pub fn disc(&mut self, c0: Vec2, r: f32, c: u32) {
        let c0 = self.to_screen(c0);
        let ri = r.ceil() as i32 + 1;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let p = vec2(dx as f32, dy as f32);
                if p.length() <= r {
                    self.put((c0.x + dx as f32).floor() as i32, (c0.y + dy as f32).floor() as i32, c);
                }
            }
        }
    }

    /// A blended line in screen pixels (not world cells).
    pub fn screen_line(&mut self, a: Vec2, b: Vec2, c: u32, alpha: f32) {
        let d = b - a;
        let n = d.x.abs().max(d.y.abs()).ceil().max(1.0) as i32;
        if n > 4000 {
            return;
        }
        for i in 0..=n {
            let p = a + d * (i as f32 / n as f32);
            self.blend(p.x.floor() as i32, p.y.floor() as i32, c, alpha);
        }
    }

    /// A blended disc in screen pixels.
    pub fn blend_disc(&mut self, c0: Vec2, r: f32, c: u32, a: f32) {
        let ri = r.ceil() as i32 + 1;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                if ((dx * dx + dy * dy) as f32) <= r * r {
                    self.blend(c0.x as i32 + dx, c0.y as i32 + dy, c, a);
                }
            }
        }
    }

    pub fn line(&mut self, a: Vec2, b: Vec2, c: u32, alpha: f32) {
        let a = self.to_screen(a);
        let b = self.to_screen(b);
        let d = b - a;
        let n = d.x.abs().max(d.y.abs()).ceil().max(1.0) as i32;
        if n > 4000 {
            return;
        }
        for i in 0..=n {
            let p = a + d * (i as f32 / n as f32);
            if alpha >= 1.0 {
                self.put(p.x.floor() as i32, p.y.floor() as i32, c);
            } else {
                self.blend(p.x.floor() as i32, p.y.floor() as i32, c, alpha);
            }
        }
    }

    pub fn glow_line(&mut self, a: Vec2, b: Vec2, c: u32, width: f32) {
        let a = self.to_screen(a);
        let b = self.to_screen(b);
        let d = b - a;
        let n = d.length().ceil().max(1.0) as i32;
        if n > 4000 {
            return;
        }
        let perp = vec2(-d.y, d.x).normalize_or_zero();
        let wi = width.ceil() as i32;
        for i in 0..=n {
            let p = a + d * (i as f32 / n as f32);
            for k in -wi..=wi {
                let q = p + perp * k as f32;
                let f = 1.0 - (k.abs() as f32 / (width + 0.5));
                self.glow(q.x.floor() as i32, q.y.floor() as i32, c, f.max(0.0));
            }
        }
    }

    /// Tiny 3x5 pixel text. World space if `world`, else screen.
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32, scale: i32, shadow: bool) {
        let mut cx = x;
        for chr in s.chars() {
            let g = glyph(chr.to_ascii_uppercase());
            for row in 0..5 {
                for col in 0..3 {
                    if g[row] & (1 << (2 - col)) != 0 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                let px = cx + col as i32 * scale + sx;
                                let py = y + row as i32 * scale + sy;
                                if shadow {
                                    self.put(px + 1, py + 1, 0x101014);
                                }
                                self.put(px, py, c);
                            }
                        }
                    }
                }
            }
            cx += 4 * scale;
        }
    }

    pub fn text_w(s: &str, scale: i32) -> i32 {
        s.chars().count() as i32 * 4 * scale - scale
    }
}

/// 3x5 glyphs, one byte per row (low 3 bits).
pub fn glyph(c: char) -> [u8; 5] {
    match c {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 6, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 2, 4, 7],
        '3' => [6, 1, 2, 1, 6],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 7, 5, 7],
        '7' => [7, 1, 1, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 6],
        '+' => [0, 2, 7, 2, 0],
        '-' => [0, 0, 7, 0, 0],
        '.' => [0, 0, 0, 0, 2],
        ',' => [0, 0, 0, 2, 4],
        '!' => [2, 2, 2, 0, 2],
        '?' => [6, 1, 2, 0, 2],
        '\'' => [2, 2, 0, 0, 0],
        '&' => [2, 5, 2, 5, 3],
        ':' => [0, 2, 0, 2, 0],
        '/' => [1, 1, 2, 4, 4],
        '(' => [1, 2, 2, 2, 1],
        ')' => [4, 2, 2, 2, 4],
        _ => [0, 0, 0, 0, 0],
    }
}
