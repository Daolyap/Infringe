//! The living UI (ported from Project Infringe's `Organ`): wet dark membranes
//! with pulsing flesh rims and creeping veins, bars of twisted sinew that
//! fray where they're torn, Jeimubian runes, words that decode from runes
//! into letters, key caps with a closing ring of thorns. Barlow Condensed.

use macroquad::prelude::*;

pub const BONE: Color = Color::new(0.93, 0.9, 0.84, 1.0);
pub const FLESH: Color = Color::new(0.42, 0.08, 0.09, 1.0);
pub const BILE: Color = Color::new(0.45, 0.95, 0.78, 1.0);
pub const DARK: Color = Color::new(0.035, 0.02, 0.025, 1.0);
pub const BLOOD: Color = Color::new(0.75, 0.08, 0.08, 1.0);

pub struct Fonts {
    pub bold: Font,
    pub semi: Font,
    pub medium: Font,
}

impl Fonts {
    pub fn load() -> Fonts {
        let f = |b: &[u8]| {
            let mut f = load_ttf_font_from_bytes(b).expect("font");
            f.set_filter(FilterMode::Linear);
            f
        };
        Fonts {
            bold: f(include_bytes!("../../assets/fonts/BarlowCondensed-Bold.ttf")),
            semi: f(include_bytes!("../../assets/fonts/BarlowCondensed-SemiBold.ttf")),
            medium: f(include_bytes!("../../assets/fonts/BarlowCondensed-Medium.ttf")),
        }
    }
}

pub fn with_a(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn lighten(c: Color, k: f32) -> Color {
    Color::new(c.r + (1.0 - c.r) * k, c.g + (1.0 - c.g) * k, c.b + (1.0 - c.b) * k, c.a)
}

pub fn darken(c: Color, k: f32) -> Color {
    Color::new(c.r * (1.0 - k), c.g * (1.0 - k), c.b * (1.0 - k), c.a)
}

pub fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}

/// A heartbeat: 0..1, a double thump `bpm` times a minute.
pub fn beat(t: f32, bpm: f32) -> f32 {
    let p = (t * bpm / 60.0).fract();
    let a = (-((p - 0.05) * 22.0).powi(2)).exp();
    let b = 0.6 * (-((p - 0.22) * 22.0).powi(2)).exp();
    (a + b).min(1.0)
}

fn noise(x: f32, seed: f32) -> f32 {
    (x * 1.7 + seed * 3.1).sin() * 0.5 + (x * 3.3 - seed * 1.3).sin() * 0.3 + (x * 7.1 + seed).sin() * 0.2
}

/// A rounded rectangle's outline that breathes and wobbles.
pub fn outline(r: Rect, t: f32, seed: f32, wobble: f32, n: usize) -> Vec<Vec2> {
    let c = r.center();
    let rad = (r.w.min(r.h) * 0.22).min(18.0);
    let (hx, hy) = (r.w * 0.5 - rad, r.h * 0.5 - rad);
    let per = 4.0 * (hx + hy) * 2.0 / 2.0 + 2.0 * std::f32::consts::PI * rad;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let d = per * i as f32 / n as f32;
        // Walk the perimeter: right edge down, bottom, left, top, with corners.
        let segs = [(2.0 * hy, 0), (std::f32::consts::FRAC_PI_2 * rad, 1), (2.0 * hx, 2), (std::f32::consts::FRAC_PI_2 * rad, 3), (2.0 * hy, 4), (std::f32::consts::FRAC_PI_2 * rad, 5), (2.0 * hx, 6), (std::f32::consts::FRAC_PI_2 * rad, 7)];
        let mut left = d;
        let mut p = vec2(0.0, 0.0);
        let mut nrm = vec2(1.0, 0.0);
        for (len, k) in segs {
            if left <= len {
                let f = left / len.max(0.001);
                match k {
                    0 => {
                        p = vec2(hx + rad, -hy + 2.0 * hy * f);
                        nrm = vec2(1.0, 0.0);
                    }
                    2 => {
                        p = vec2(hx - 2.0 * hx * f, hy + rad);
                        nrm = vec2(0.0, 1.0);
                    }
                    4 => {
                        p = vec2(-hx - rad, hy - 2.0 * hy * f);
                        nrm = vec2(-1.0, 0.0);
                    }
                    6 => {
                        p = vec2(-hx + 2.0 * hx * f, -hy - rad);
                        nrm = vec2(0.0, -1.0);
                    }
                    _ => {
                        let corner = [vec2(hx, hy), vec2(-hx, hy), vec2(-hx, -hy), vec2(hx, -hy)][(k - 1) / 2];
                        let a = ((k - 1) / 2) as f32 * std::f32::consts::FRAC_PI_2 + f * std::f32::consts::FRAC_PI_2;
                        nrm = vec2(a.cos(), a.sin());
                        p = corner + nrm * rad;
                    }
                }
                break;
            }
            left -= len;
        }
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let w = wobble * (noise(a * 3.0 + t * 0.9, seed) + 0.35 * noise(a * 11.0 - t * 1.7, seed + 2.0));
        out.push(c + p + nrm * w);
    }
    out
}

fn polyline(pts: &[Vec2], w: f32, col: Color, closed: bool) {
    for i in 0..pts.len().saturating_sub(1) {
        draw_line(pts[i].x, pts[i].y, pts[i + 1].x, pts[i + 1].y, w, col);
    }
    if closed && pts.len() > 2 {
        let (a, b) = (pts[pts.len() - 1], pts[0]);
        draw_line(a.x, a.y, b.x, b.y, w, col);
    }
}

/// An organic panel: dark wet body, a flesh rim that pulses, veins creeping in.
pub fn membrane(r: Rect, t: f32, seed: f32, tint: Color, alpha: f32) {
    let pts = outline(r, t, seed, 3.0, 72);
    let c = r.center();
    let pulse = beat(t + seed * 0.37, 52.0);
    let edge = mix(DARK, darken(tint, 0.5), 0.5);
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        draw_triangle(c, a, b, with_a(DARK, alpha));
        // A darker-red band near the rim.
        let a2 = c + (a - c) * 0.86;
        let b2 = c + (b - c) * 0.86;
        draw_triangle(a2, a, b, with_a(edge, alpha * 0.55));
        draw_triangle(a2, b, b2, with_a(edge, alpha * 0.55));
    }
    // Veins.
    let vc = with_a(lighten(tint, 0.25), (0.18 + 0.18 * pulse) * alpha);
    let n = ((r.w * r.w + r.h * r.h).sqrt() / 120.0).clamp(2.0, 7.0) as usize;
    for v in 0..n {
        let start = pts[((seed * 13.0 + v as f32 * 7.3).fract().abs() * pts.len() as f32) as usize % pts.len()];
        let dir = (c - start).normalize_or_zero();
        let side = vec2(-dir.y, dir.x);
        let lenv = r.w.min(r.h) * (0.25 + 0.2 * ((v as f32 * 0.618 + seed).fract()));
        let line: Vec<Vec2> = (0..9)
            .map(|k| {
                let f = k as f32 / 8.0;
                start + dir * lenv * f + side * (f * 5.0 + v as f32 + t * 0.6).sin() * 6.0 * f
            })
            .collect();
        polyline(&line, 1.4, vc, false);
        let mid = line[5];
        let off = (side * if v % 2 == 0 { 1.0 } else { -1.0 } + dir).normalize_or_zero() * lenv * 0.3;
        draw_line(mid.x, mid.y, mid.x + off.x, mid.y + off.y, 1.0, with_a(vc, 0.7));
    }
    polyline(&pts, 2.2, with_a(lighten(tint, 0.15 + 0.25 * pulse), 0.85 * alpha), true);
    polyline(&pts, 0.8, with_a(BONE, (0.06 + 0.1 * pulse) * alpha), true);
}

/// A bar of twisted fibres filling `frac`; past it the strands are torn.
pub fn sinew(r: Rect, frac: f32, col: Color, t: f32, seed: f32, strands: usize) {
    let frac = frac.clamp(0.0, 1.0);
    let pulse = beat(t, 60.0 + (1.0 - frac) * 90.0);
    let sheath = outline(Rect::new(r.x - 5.0, r.y - 5.0, r.w + 10.0, r.h + 10.0), t, seed, 1.6, 40);
    let c = vec2(r.x + r.w * 0.5, r.y + r.h * 0.5);
    for i in 0..sheath.len() {
        draw_triangle(c, sheath[i], sheath[(i + 1) % sheath.len()], with_a(DARK, 0.72));
    }
    let end = r.x + r.w * frac;
    let cy = r.y + r.h * 0.5;
    let amp = r.h * 0.42;
    for s in 0..strands {
        let ph = s as f32 * std::f32::consts::TAU / strands as f32 + seed;
        let steps = ((r.w * frac / 6.0) as usize).max(2);
        let line: Vec<Vec2> = (0..=steps)
            .map(|k| {
                let x = r.x + (end - r.x) * k as f32 / steps as f32;
                vec2(x, cy + (x * 0.07 + ph + t * 2.0).sin() * amp * (0.75 + 0.25 * (x * 0.013 + s as f32).sin()))
            })
            .collect();
        if frac > 0.01 {
            polyline(&line, 2.0 + pulse * 1.2, with_a(darken(col, 0.35 - 0.12 * s as f32 / strands as f32), 0.95), false);
            polyline(&line, 0.8, with_a(lighten(col, 0.35), 0.35 + 0.3 * pulse), false);
        }
        if frac < 0.999 {
            let y0 = cy + (end * 0.07 + ph + t * 2.0).sin() * amp;
            let tw = (t * 13.0 + s as f32 * 2.1).sin() * 2.0;
            draw_line(end, y0, end + 4.0 + (s % 3) as f32 * 3.0, y0 + (s as f32 - strands as f32 * 0.5) * 2.5 + tw, 1.2, with_a(darken(col, 0.2), 0.8));
        }
    }
    let mut kx = r.x + 10.0;
    while kx < end - 4.0 {
        draw_circle(kx, cy, 2.2 + pulse, with_a(lighten(col, 0.2), 0.75));
        kx += 46.0;
    }
    if frac < 0.999 {
        draw_line(end + 10.0, cy, r.x + r.w, cy, 1.0, with_a(col, 0.12));
    }
}

/// One Jeimubian rune (stable per code).
pub fn rune(code: u32, at: Vec2, h: f32, col: Color, t: f32) {
    let w = h * 0.62;
    let mut rng = crate::sim::rng::Rng::new(code as u64 * 7919 + 13);
    let strokes = 2 + rng.below(3);
    let th = (h * 0.11).max(1.2);
    for _ in 0..strokes {
        let a = vec2(rng.below(3) as f32 * 0.5, rng.below(4) as f32 / 3.0);
        let mut b = vec2(rng.below(3) as f32 * 0.5, rng.below(4) as f32 / 3.0);
        if a == b {
            b = vec2(1.0 - a.x, 1.0 - a.y);
        }
        let bend = rng.range(-0.35, 0.35);
        let nrm = vec2(-(b - a).y, (b - a).x);
        let line: Vec<Vec2> = (0..6)
            .map(|k| {
                let f = k as f32 / 5.0;
                let p = a.lerp(b, f) + nrm * bend * (f * std::f32::consts::PI).sin();
                at + vec2(p.x * w, p.y * h)
            })
            .collect();
        polyline(&line, th, col, false);
    }
    let nd = vec2(rng.below(3) as f32 * 0.5, rng.below(4) as f32 / 3.0);
    draw_circle(at.x + nd.x * w, at.y + nd.y * h, th * (0.9 + 0.3 * (t * 3.0).sin()), col);
}

/// Runes for each character of `text` from `pos` (top-left); returns the width.
pub fn glyphs(text: &str, pos: Vec2, h: f32, col: Color, t: f32) -> f32 {
    let mut x = pos.x;
    let w = h * 0.62;
    for (i, ch) in text.chars().enumerate() {
        if ch == ' ' {
            x += w * 0.6;
            continue;
        }
        rune(ch as u32, vec2(x, pos.y), h, col, t + i as f32 * 0.3);
        x += w + h * 0.16;
    }
    x - pos.x
}

/// Text with a soft shadow. `y` is the baseline.
pub fn text(font: &Font, s: &str, x: f32, y: f32, size: f32, col: Color) {
    let p = |dx: f32, dy: f32, c: Color| {
        draw_text_ex(s, x + dx, y + dy, TextParams { font: Some(font), font_size: size as u16, color: c, ..Default::default() });
    };
    p(1.5, 1.5, Color::new(0.0, 0.0, 0.0, col.a * 0.75));
    p(0.0, 0.0, col);
}

pub fn width(font: &Font, s: &str, size: f32) -> f32 {
    measure_text(s, Some(font), size as u16, 1.0).width
}

/// Words arrive as runes and settle into letters over `0.6 s` of `age`.
pub fn decode(font: &Font, s: &str, x: f32, y: f32, size: f32, col: Color, age: f32) {
    let n = s.chars().count();
    let settled = ((age / 0.6).clamp(0.0, 1.0) * n as f32) as usize;
    let head: String = s.chars().take(settled).collect();
    text(font, &head, x, y, size, col);
    let mut cx = x + width(font, &head, size);
    let h = size * 0.62;
    for (i, ch) in s.chars().enumerate().skip(settled).take(6) {
        if ch == ' ' {
            cx += size * 0.25;
            continue;
        }
        let flick = (ch as u32).wrapping_add((age * 20.0) as u32);
        rune(flick, vec2(cx, y - h), h, with_a(mix(BILE, col, 0.4), col.a * (1.0 - (i - settled) as f32 * 0.2)), age);
        cx += h * 0.7;
    }
}

/// A key cap: a dark pod with the key's letter, a thorn ring closing with
/// `left` (1 = full time left). `hot` brightens it.
pub fn pod(font: &Font, c: Vec2, r: f32, key: &str, col: Color, t: f32, left: f32, hot: f32) {
    let pts = outline(Rect::new(c.x - r, c.y - r, r * 2.0, r * 2.0), t, key.len() as f32, 1.5, 32);
    for i in 0..pts.len() {
        draw_triangle(c, pts[i], pts[(i + 1) % pts.len()], with_a(DARK, 0.9));
    }
    polyline(&pts, 2.0 + hot * 2.0, with_a(lighten(col, hot * 0.4), 0.9), true);
    // Thorns around, as many as time left.
    let n = 18;
    for k in 0..n {
        if (k as f32) >= left * n as f32 {
            break;
        }
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 / n as f32 * std::f32::consts::TAU;
        let (ca, sa) = (a.cos(), a.sin());
        draw_line(c.x + ca * r * 1.12, c.y + sa * r * 1.12, c.x + ca * r * 1.38, c.y + sa * r * 1.38, 2.0, with_a(col, 0.85));
    }
    let fs = r * if key.len() > 2 { 0.62 } else { 1.0 };
    let w = width(font, key, fs);
    text(font, key, c.x - w * 0.5, c.y + fs * 0.36, fs, mix(BONE, col, 0.25));
}

/// A ring of thorns (a progress ring): `frac` of it grown.
pub fn thorn_ring(c: Vec2, r: f32, frac: f32, col: Color, t: f32) {
    let n = 28;
    for k in 0..n {
        let f = k as f32 / n as f32;
        let a = -std::f32::consts::FRAC_PI_2 + f * std::f32::consts::TAU;
        let (ca, sa) = (a.cos(), a.sin());
        let live = f < frac;
        let len = if live { 7.0 + 2.0 * (t * 6.0 + k as f32).sin() } else { 3.0 };
        draw_line(c.x + ca * r, c.y + sa * r, c.x + ca * (r + len), c.y + sa * (r + len), if live { 2.2 } else { 1.0 }, with_a(col, if live { 0.95 } else { 0.25 }));
    }
}

/// An eye that opens (`open` 0..1): the alert stars.
pub fn eye(c: Vec2, w: f32, open: f32, col: Color, t: f32) {
    let h = w * 0.42 * open.max(0.08);
    let n = 16;
    let mut top = Vec::new();
    let mut bot = Vec::new();
    for k in 0..=n {
        let f = k as f32 / n as f32;
        let x = c.x - w * 0.5 + w * f;
        let s = (f * std::f32::consts::PI).sin();
        top.push(vec2(x, c.y - h * s));
        bot.push(vec2(x, c.y + h * s * 0.8));
    }
    for k in 0..n {
        draw_triangle(top[k], top[k + 1], bot[k + 1], with_a(DARK, 0.9));
        draw_triangle(top[k], bot[k + 1], bot[k], with_a(DARK, 0.9));
    }
    if open > 0.3 {
        let pr = h * 0.75;
        draw_circle(c.x, c.y, pr, with_a(col, 0.9));
        draw_circle(c.x + (t * 0.7).sin() * pr * 0.3, c.y, pr * 0.4, DARK);
    }
    polyline(&top, 1.6, with_a(lighten(col, 0.2), 0.9), false);
    polyline(&bot, 1.6, with_a(lighten(col, 0.2), 0.9), false);
}
