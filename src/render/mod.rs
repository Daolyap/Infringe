//! Turns a `Game` into pixels: sky, skyline, the cells and back walls, building fronts,
//! figures and vehicles, particles, effects, then light (ambient by hour plus a blurred light
//! map), rain, and an outline round you and the supes so you read at night.

pub mod backdrop;
pub mod draw;
pub mod figs;
pub mod ship;
pub mod cine;
pub mod icon;
pub mod portrait;
pub mod sets;
pub mod land;
pub mod flesh;
mod conditions;
pub mod support;
mod wrecks;
mod arsenal;
pub mod life;
mod heist;
pub mod county;
mod deep;
pub mod press;

use crate::rng::hash2;
use crate::sim::game::{BeamOwner, Fx, Game, ProjK};
use crate::sim::gen::Style;
use crate::sim::maps::plan;
use crate::sim::mat::*;
use crate::sim::player::Held;
use crate::sim::vehicles::VKind;
use crate::sim::world::{PK, F_LIT, F_OPEN};
use crate::{VIEW_H, VIEW_W};
use draw::*;
use macroquad::math::{vec2, Vec2};

/// Interior back-wall colours by palette index.
const BG: [u32; 18] = [
    0x000000, 0x6a5a4a, 0x5a6a5a, 0x7a6a5a, 0x4a5a6a, 0x6a4a4a, 0x8a7a64, 0x5a4a5a, 0x6a6a5a, 0x4a4a4a, 0x7a5a44, 0x5a6a7a, 0x6a5a6a, 0x707060, 0x5a5040, 0x3a3e40, 0x2a1e18, 0x5a5448,
];

pub struct Look {
    pub night: f32,
    pub dusk: f32,
    pub ambient: f32,
    /// Snow lying: sills, far roofs, the moors.
    pub snow: bool,
}

pub fn look(hour: f32) -> Look {
    // 0 at noon, 1 at midnight.
    let d = ((hour - 12.0).abs() / 12.0).clamp(0.0, 1.0);
    let night = ((d - 0.5) / 0.25).clamp(0.0, 1.0);
    let dusk = (1.0 - ((d - 0.55).abs() / 0.12)).clamp(0.0, 1.0);
    let ambient = 1.0 - night * 0.53 - dusk * 0.12;
    Look { night, dusk, ambient, snow: false }
}

pub fn origin(g: &Game, shake: Vec2) -> (i32, i32) {
    let z = g.cam;
    ((z.x - VIEW_W as f32 * 0.5 + shake.x).round() as i32, (z.y - VIEW_H as f32 * 0.5 + shake.y).round() as i32)
}

/// Orbit: black, hard stars, the Earth's limb curving across below, the Sun's glare.
fn orbit_sky(c: &mut Canvas, t: f32, cam_x: f32, ground_screen: i32) {
    for y in 0..c.h {
        for x in 0..c.w {
            c.px[(y * c.w + x) as usize] = 0x020208;
        }
    }
    for i in 0..300 {
        let h = hash2(i, 13, 71);
        let x = ((h % 4000) as f32 - cam_x * 0.02).rem_euclid(c.w as f32) as i32;
        let y = ((h / 4000) % c.h as u32) as i32;
        c.blend(x, y, 0xffffff, 0.35 + (h % 9) as f32 * 0.07);
    }
    // The Earth: a huge disc whose top edge crosses the lower screen, drifting as you move.
    let r = 1400.0f32;
    let cx = c.w as f32 * 0.5 - cam_x * 0.03 % 400.0;
    let cy = ground_screen as f32 + r - 40.0;
    for y in 0..c.h {
        let dy = y as f32 - cy;
        if dy.abs() > r {
            continue;
        }
        let half = (r * r - dy * dy).sqrt();
        let (x0, x1) = (((cx - half) as i32).max(0), ((cx + half) as i32).min(c.w));
        for x in x0..x1 {
            let lx = x as f32 - cx;
            let depth = (r - (lx * lx + dy * dy).sqrt()) / r;
            // Continents and cloud bands from a few sines: smooth shapes, no noise.
            let wx = x as f32 + cam_x * 0.03 + t * 2.0;
            let wy = y as f32 * 3.0;
            let land = (wx * 0.011).sin() + (wx * 0.027 + wy * 0.013).sin() * 0.7 + (wy * 0.021 - wx * 0.004).sin() * 0.5 > 0.9;
            let cx2 = wx + t * 3.0;
            let cloud = (cx2 * 0.019 + (wy * 0.06).sin() * 2.0).sin() * (wy * 0.035 + cx2 * 0.002).sin() > 0.55;
            let base = if cloud { 0xe8eef4 } else if land { 0x3a6a40 } else { 0x1c4a8c };
            let col = mix(0x6aa0ff, base, (depth * 30.0).min(1.0));
            c.px[(y * c.w + x) as usize] = col;
        }
    }
    // The Sun.
    let (sx, sy) = (60 + (cam_x * 0.01) as i32 % 40, 40);
    for dy in -26..=26 {
        for dx in -26..=26 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 26.0 {
                c.blend(sx + dx, sy + dy, 0xfff6e0, if d < 7.0 { 1.0 } else { (1.0 - d / 26.0).powf(2.0) * 0.8 });
            }
        }
    }
}

/// The Moon: black sky, hard stars, the Earth hanging over the horizon, grey hills.
fn moon_sky(c: &mut Canvas, t: f32, cam_x: f32, ground_screen: i32) {
    for y in 0..c.h {
        let col = mix(0x000000, 0x0a0a12, y as f32 / c.h as f32);
        for x in 0..c.w {
            c.px[(y * c.w + x) as usize] = col;
        }
    }
    for i in 0..260 {
        let h = hash2(i, 11, 77);
        let x = ((h % 3000) as f32 - cam_x * 0.01).rem_euclid(c.w as f32) as i32;
        let y = ((h / 3000) % (c.h as u32 * 3 / 4)) as i32;
        let b = 0.4 + (h % 7) as f32 * 0.09;
        c.blend(x, y, 0xffffff, b);
    }
    // The Earth, three-quarters lit, with drifting cloud.
    let (ex, ey, r) = (c.w - 150 - (cam_x * 0.005) as i32 % 40, 64, 26);
    for dy in -r..=r {
        for dx in -r..=r {
            let d2 = dx * dx + dy * dy;
            if d2 > r * r {
                continue;
            }
            let land = hash2((dx + (t * 0.6) as i32) / 6, dy / 5, 31) % 3 == 0;
            let cloud = hash2((dx * 2 + (t * 1.5) as i32) / 7, dy / 3, 32) % 5 == 0;
            let mut col = if cloud { 0xf0f4f8 } else if land { 0x4a8a4a } else { 0x2a5ab0 };
            // Terminator: the left quarter in shadow.
            let lit = ((dx as f32 / r as f32) + 0.5).clamp(0.0, 1.0);
            col = mul(col, 0.12 + 0.88 * lit);
            if d2 > (r - 2) * (r - 2) {
                col = mix(col, 0x80b0ff, 0.5 * lit);
            }
            c.px[((ey + dy) * c.w + ex + dx) as usize] = col;
        }
    }
    // Far hills, then near hills.
    for (par, col, amp, base) in [(0.1, 0x3a3a3e, 60.0, 50), (0.3, 0x55555a, 34.0, 18)] {
        let off = cam_x * par;
        for x in 0..c.w {
            let wx = x as f32 + off;
            let hgt = ((wx * 0.004).sin() * 0.6 + (wx * 0.011 + 1.3).sin() * 0.3 + (wx * 0.031).sin() * 0.1) * amp;
            let top = ground_screen - base - hgt.abs() as i32;
            for y in top.max(0)..c.h.min(ground_screen + 40) {
                c.px[(y * c.w + x) as usize] = col;
            }
        }
    }
}

fn by_rain(k: f32) -> i32 {
    (k * 70.0) as i32
}

fn cell_color(g: &Game, x: i32, y: i32, l: &Look, t: f32) -> Option<(u32, bool)> {
    let w = &g.world;
    if !w.inb(x, y) {
        return None;
    }
    let i = w.idx(x, y);
    let m = w.mat[i];
    let st = w.stain[i];
    if m == AIR {
        let b = w.bg[i];
        if b == 0 {
            return None;
        }
        if b == plan::MURAL {
            let v = w.plan.mural.get(i).copied().unwrap_or(0);
            let mut col = v & 0xff_ffff;
            if st > 0 {
                col = mix(col, 0x5a0408, (st as f32 / 255.0) * 0.9);
            }
            return Some((col, v & plan::GLOW != 0));
        }
        let mut col = BG[b as usize % BG.len()];
        // Wallpaper: faint stripes and a skirting board.
        let stripe = if b < 15 && (x + (b as i32) * 3) % 7 == 0 { 0.92 } else { 1.0 };
        col = mul(col, stripe * 0.62);
        if w.flags[i] & F_LIT != 0 && b < 16 {
            col = mix(col, mul(0xe8c890, 0.75), 0.35 * l.night + 0.1);
        }
        if st > 0 {
            col = mix(col, 0x5a0408, (st as f32 / 255.0) * 0.9);
        }
        return Some((col, false));
    }
    let k = kind(m);
    let mut col = rgb_of(shade_color(m, w.shade[i]));
    let mut glow = mat(m).glow;
    match m {
        FIRE => {
            let life = w.shade[i] as f32 / 180.0;
            let fl = ((t * 30.0 + x as f32 * 0.7 + y as f32 * 1.3).sin() * 0.5 + 0.5) * 0.4;
            col = mix(0xff3010, 0xffe070, (life * 0.8 + fl).min(1.0));
            glow = true;
        }
        SMOKE => {
            let a = (w.shade[i] as f32 / 200.0).min(0.85);
            return Some((mix(0x000000, col, 1.0), false)).map(|(c, g)| (c | ((a * 255.0) as u32) << 24, g));
        }
        GLASS => {
            let b = w.bg[i];
            let behind = if b == 0 { 0x8ab0c8 } else { mul(BG[b as usize % BG.len()], 0.7) };
            col = mix(behind, 0xa8d8f0, 0.45);
            if (x + y) % 9 == 0 {
                col = mix(col, 0xffffff, 0.4);
            }
        }
        WATER => {
            let wave = ((t * 2.0 + x as f32 * 0.08).sin() * 0.5 + 0.5) * 0.15;
            col = mix(col, 0x7ab0d0, wave + if y < g.world.ground_y && w.get(x, y - 1) == AIR { 0.4 } else { 0.0 });
        }
        SCREEN => {
            let flick = (hash2(x / 4, y / 3, (t * 3.0) as u32) % 40) as f32 / 255.0;
            col = mix(0x305878, 0x80c0f0, flick * 3.0);
            glow = true;
        }
        LAMP => {
            glow = l.night > 0.15 || l.dusk > 0.3 || w.plan.under.map(|u| y >= u - 66).unwrap_or(false);
            if !glow {
                col = 0xb8b0a0;
            }
        }
        SIGN => {
            glow = l.night > 0.15 || l.dusk > 0.2;
        }
        _ => {}
    }
    if st > 0 && k != Kind::Liquid {
        let a = (st as f32 / 255.0) * 0.85;
        let blood = if st > 180 { 0x4a0206 } else { 0x7a0a10 };
        col = mix(col, blood, a);
    }
    Some((col, glow))
}

#[inline]
fn rgb_of(c: [u8; 3]) -> u32 {
    draw::rgb(c[0], c[1], c[2])
}

/// How shut a building's front is (1 shut, 0 open), from where you are.
fn facade_shut(g: &Game, b: &crate::sim::world::Building) -> f32 {
    if b.style == plan::CUTAWAY {
        return 0.0;
    }
    let p = g.player.m.pos;
    let inside_x = p.x > b.x0 as f32 + 2.0 && p.x < b.x1 as f32 - 2.0;
    let in_body = p.y <= b.ground as f32 + 2.0 && p.y > b.top as f32 - 20.0;
    let upstairs = p.y < b.ground as f32 - 6.0 && in_body;
    let d = if p.x < b.x0 as f32 { b.x0 as f32 - p.x } else if p.x > b.x1 as f32 { p.x - b.x1 as f32 } else { 0.0 };
    if inside_x && in_body {
        0.0
    } else if upstairs && d < 60.0 {
        d / 60.0
    } else {
        1.0
    }
}

fn facade_px(b: &crate::sim::world::Building, x: i32, y: i32, interior: u32, lit: bool, l: &Look) -> (u32, bool) {
    let style = Style::from_u8(b.style);
    let lx = x - b.x0;
    let w = b.x1 - b.x0 + 1;
    let fy = b.ground - y; // height above the street
    let sh = b.storey_h;
    let storey = fy / sh;
    let sy = fy % sh; // height within storey, from its floor
    let face = draw::rgb(b.face[0], b.face[1], b.face[2]);
    // Wall texture.
    let wall = match style {
        Style::Terrace | Style::Shop | Style::Pub => {
            let course = y.div_euclid(4);
            let off = if course % 2 == 0 { 0 } else { 4 };
            if y.rem_euclid(4) == 0 || (x + off).rem_euclid(8) == 0 {
                mul(face, 0.7)
            } else {
                mul(face, 0.92 + (hash2(x.div_euclid(8), course, b.seed) % 16) as f32 / 100.0)
            }
        }
        Style::Office | Style::Dep | Style::Tower => {
            if lx % 24 == 0 || sy == 0 || sy == 1 {
                mul(face, 0.82)
            } else {
                face
            }
        }
        Style::Warehouse => {
            if lx % 4 < 2 {
                mul(face, 0.85)
            } else {
                face
            }
        }
        Style::Module => {
            if lx % 20 == 0 || sy == 0 || sy == sh / 2 {
                mul(face, 0.78)
            } else if sy < 4 {
                mix(face, 0xd8a030, 0.6)
            } else {
                face
            }
        }
        Style::Church => {
            if y.rem_euclid(10) == 0 || (x + (y / 10) * 7).rem_euclid(14) == 0 {
                mul(face, 0.75)
            } else {
                face
            }
        }
    };
    // Grime running down from the roof line and gathering at the foot, and the eaves' shadow.
    let top = b.storeys as i32 * sh - fy;
    let mut soil = 1.0f32;
    if top < 3 {
        soil *= 0.62;
    } else if top < 6 {
        soil *= 0.82;
    }
    if top < 52 {
        let streak = hash2(x, b.seed as i32, 77) % 100;
        if streak < 22 && top < 8 + streak as i32 * 2 {
            soil *= 0.93;
        }
    }
    if fy < 7 {
        soil *= 0.86 + fy as f32 * 0.02;
    }
    let wall = if soil < 1.0 { mul(wall, soil) } else { wall };
    // Pilasters at the ends.
    if lx < 4 || lx >= w - 4 {
        return (mul(face, 0.7 * soil), false);
    }
    let window = |col: u32| -> (u32, bool) {
        let glass = if lit { mix(mul(interior, 1.3), 0xffd890, 0.25 * l.night) } else { mix(mul(interior, 0.55), 0x7898b0, 0.35) };
        let shine = if (lx + fy) % 11 == 0 { 0.3 } else { 0.0 };
        let _ = col;
        (mix(glass, 0xffffff, shine * (1.0 - l.night)), lit && l.night > 0.2)
    };
    match style {
        Style::Shop | Style::Pub if storey == 0 => {
            // Shopfront: fascia sign, a big window, a door.
            if sy >= sh - 10 {
                let sign = if style == Style::Pub { 0x1a2a1a } else { mix(face, 0x2a3a6a, 0.6) };
                return (sign, false);
            }
            let door = lx > w - 26 && lx < w - 10;
            if door {
                if sy < 32 {
                    return (if lx == w - 25 || lx == w - 11 { 0x2a1a10 } else { mix(interior, 0x40302a, 0.6) }, false);
                }
                return (wall, false);
            }
            if lx > 8 && lx < w - 30 && sy > 4 && sy < sh - 12 {
                if (lx - 8) % 30 == 0 {
                    return (0x2a2a2a, false);
                }
                return window(interior);
            }
            if sy <= 4 {
                return (mul(face, 0.6), false);
            }
            (wall, false)
        }
        Style::Warehouse => {
            // Roller doors.
            if storey == 0 && sy < 60 && (lx % 90) > 20 && (lx % 90) < 70 {
                return (if sy % 4 == 0 { 0x4a5a60 } else { 0x6a7a80 }, false);
            }
            if sy > 70 && sy < 80 && lx % 30 > 6 && lx % 30 < 24 {
                return window(interior);
            }
            (wall, false)
        }
        Style::Module => {
            // Round portholes, an airlock on the ground floor.
            if storey == 0 && (lx - w / 2).abs() < 9 && sy < 34 {
                return (if (lx - w / 2).abs() == 8 || sy == 33 { 0x606870 } else { 0x2a3038 }, false);
            }
            let cx = (lx - 10).rem_euclid(28) - 7;
            let cy = sy - sh / 2 - 2;
            if lx > 10 && lx < w - 10 && cx * cx + cy * cy <= 36 {
                if cx * cx + cy * cy >= 25 {
                    return (0x707880, false);
                }
                return window(interior);
            }
            (wall, false)
        }
        Style::Church => {
            if sy > 30 && sy < 100 && (lx % 40) > 14 && (lx % 40) < 26 {
                // Pointed windows of coloured glass.
                let top = 100 - ((lx % 40) - 20).abs() * 2;
                if sy < top {
                    let pal = [0xc03030, 0x3050c0, 0xd0b030, 0x30a050];
                    let c = pal[((sy / 8 + lx / 5) % 4) as usize];
                    return (mix(c, 0xffffff, if lit { 0.3 } else { 0.0 }), l.night > 0.2);
                }
            }
            if storey == 0 && sy < 40 && (lx - w / 2).abs() < 10 {
                return (0x3a2414, false);
            }
            (wall, false)
        }
        _ => {
            // Rows of windows with sills.
            let (ww, gap) = match style {
                Style::Office | Style::Dep => (18, 6),
                Style::Tower => (12, 12),
                _ => (12, 16),
            };
            let period = ww + gap;
            let col_i = (lx - 8).rem_euclid(period);
            let in_win_x = lx >= 8 && col_i < ww && lx < w - 8;
            let (wy0, wy1) = match style {
                Style::Office | Style::Dep => (8, sh - 6),
                _ => (12, sh - 10),
            };
            if storey == 0 && matches!(style, Style::Terrace | Style::Tower | Style::Office | Style::Dep) {
                let door = (lx - w / 2).abs() < 7;
                if door && sy < 34 {
                    return (if style == Style::Terrace { 0x2a3a5a } else { mix(interior, 0x303840, 0.5) }, false);
                }
            }
            if in_win_x && sy >= wy0 && sy < wy1 {
                // The reveal: the wall's thickness throws a line of shadow on the glass.
                if sy == wy1 - 1 || col_i == 0 {
                    return (mul(face, 0.42), false);
                }
                // What they've hung in it: curtains, a blind, or nothing.
                let n = hash2((lx - 8).div_euclid(period), storey, b.seed ^ 0x51);
                let cloth = [0xb8a890, 0x8a5a58, 0x5a7088, 0x9a9468, 0xc8c0b0][(n >> 6) as usize % 5];
                let hung = match n % 5 {
                    0 | 1 => col_i <= 2 || col_i >= ww - 2,
                    2 => sy > wy1 - 3 - (n >> 9) as i32 % ((wy1 - wy0) / 2).max(1),
                    _ => false,
                };
                if hung && matches!(style, Style::Terrace | Style::Tower | Style::Shop | Style::Pub) {
                    let fold = if n % 5 == 2 { if sy % 3 == 0 { 0.82 } else { 1.0 } } else if col_i % 2 == 0 { 0.85 } else { 1.0 };
                    let k = if lit { 0.9 } else { 0.55 };
                    return (mul(cloth, fold * k), lit && l.night > 0.2);
                }
                if col_i == ww / 2 && matches!(style, Style::Terrace) {
                    return (0xe8e0d0, false);
                }
                return window(interior);
            }
            if in_win_x && sy == wy0 - 1 {
                return (if l.snow { 0xeef4fb } else { mul(face, 1.25) }, false);
            }
            (wall, false)
        }
    }
}

pub struct Frame {
    pub c: Canvas,
    light: Vec<f32>,
    light2: Vec<f32>,
    lw: i32,
    lh: i32,
    back: backdrop::Backdrop,
    /// What the weather and the ship's parts bake or keep (`conditions.rs`, `support.rs`).
    scratch: conditions::Scratch,
    /// Where the last frame's time went (ms by section): `--bench` averages it.
    pub laps: Vec<(&'static str, f32)>,
    lap_t: std::time::Instant,
    /// How much daylight gets to each block of the light map (`deep.rs`).
    sun: Vec<f32>,
}

impl Frame {
    pub fn new() -> Frame {
        let lw = VIEW_W / 4 + 2;
        let lh = VIEW_H / 4 + 2;
        Frame { c: Canvas::new(VIEW_W, VIEW_H), light: vec![0.0; (lw * lh * 3) as usize], light2: vec![0.0; (lw * lh * 3) as usize], lw, lh, back: backdrop::Backdrop::new(), scratch: Default::default(), laps: Vec::new(), lap_t: std::time::Instant::now(), sun: Vec::new() }
    }

    fn lap(&mut self, name: &'static str) {
        let now = std::time::Instant::now();
        self.laps.push((name, (now - self.lap_t).as_secs_f32() * 1000.0));
        self.lap_t = now;
    }

    pub fn rgba(&self, out: &mut [u8]) {
        for (i, p) in self.c.px.iter().enumerate() {
            out[i * 4] = (p >> 16) as u8;
            out[i * 4 + 1] = (p >> 8) as u8;
            out[i * 4 + 2] = *p as u8;
            out[i * 4 + 3] = 255;
        }
    }

    fn add_light(&mut self, sx: f32, sy: f32, col: u32, k: f32, r: f32) {
        let (cr, cg, cb) = ch(col);
        let lx = sx / 4.0;
        let ly = sy / 4.0;
        let rr = r / 4.0;
        let ri = rr.ceil() as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let x = lx as i32 + dx;
                let y = ly as i32 + dy;
                if x < 0 || y < 0 || x >= self.lw || y >= self.lh {
                    continue;
                }
                let d = ((x as f32 - lx).powi(2) + (y as f32 - ly).powi(2)).sqrt() / rr.max(0.5);
                if d >= 1.0 {
                    continue;
                }
                let f = (1.0 - d).powi(2) * k / (255.0 * 255.0);
                let i = ((y * self.lw + x) * 3) as usize;
                self.light[i] += cr * f;
                self.light[i + 1] += cg * f;
                self.light[i + 2] += cb * f;
            }
        }
    }

    pub fn render(&mut self, g: &Game, shake: Vec2, t: f32) {
        self.laps.clear();
        self.lap_t = std::time::Instant::now();
        let (ox, oy) = origin(g, shake);
        let mut l = look(g.hour);
        // A blackout: no light but what somebody's carrying.
        if g.district == crate::sim::gen::District::Moor {
            // No lamps out here: the moon has to do.
            l.ambient = l.ambient.max(0.58);
        }
        l.ambient *= 1.0 - 0.62 * g.dark;
        l.snow = g.condition(crate::sim::conditions::Kind::Snow);
        let l = l;
        {
            let c = &mut self.c;
            c.ox = ox;
            c.oy = oy;
            c.sil.iter_mut().for_each(|s| *s = 0);
            c.emit.iter_mut().for_each(|s| *s = 0);
            c.sil_on = 0;
        }
        self.light.iter_mut().for_each(|v| *v = 0.0);
        let ground_screen = if g.world.plan.under.is_some() { g.world.road_y } else { g.world.ground_y } - oy;
        if g.district == crate::sim::gen::District::Orbit {
            orbit_sky(&mut self.c, t, g.cam.x, ground_screen);
        } else if g.district.off_world() {
            moon_sky(&mut self.c, t, g.cam.x, ground_screen);
        } else {
            self.back.draw(&mut self.c, g, &l, t, ground_screen);
        }
        if g.dark > 0.02 {
            // The far town goes out as well.
            for p in self.c.px.iter_mut() {
                *p = mul(*p, 1.0 - 0.5 * g.dark);
            }
        }
        self.draw_support_sky(g, t);
        self.lap("backdrop");
        // Is a pixel still sky (for lighting)?
        let mut is_sky = vec![true; (VIEW_W * VIEW_H) as usize];
        let land: Vec<i32> = (0..VIEW_W).map(|sx| g.world.land_at((sx + ox) as f32) as i32).collect();
        // Cells.
        for sy in 0..VIEW_H {
            // The ground is a cutaway: it falls into shadow with depth, so the street stays the
            // brightest thing on the screen and the pipes read as buried.
            for sx in 0..VIEW_W {
                let under = sy + oy - land[sx as usize] - 4;
                let deep = if under <= 0 { 0.0 } else { (under as f32 / 12.0).min(1.0) };
                let sink = 1.0 - 0.42 * deep;
                let (x, y) = (sx + ox, sy + oy);
                if let Some((col, glow)) = cell_color(g, x, y, &l, t) {
                    let col = if deep > 0.0 && !glow { mul(col & 0xffffff, sink) | (col & 0xff00_0000) } else { col };
                    let i = (sy * VIEW_W + sx) as usize;
                    let a = col >> 24;
                    if a > 0 {
                        self.c.px[i] = mix(self.c.px[i], col & 0xffffff, a as f32 / 255.0);
                    } else {
                        self.c.px[i] = col;
                        is_sky[i] = false;
                    }
                    if glow {
                        self.c.emit[i] = 255;
                    }
                }
            }
        }
        self.lap("cells");
        // Falling pieces.
        for p in g.world.pieces.iter() {
            if (p.x - g.cam.x).abs() > p.radius + VIEW_W as f32 {
                continue;
            }
            for cell in p.cells.iter() {
                let (wx, wy) = p.to_world(cell);
                let mut col = rgb_of(shade_color(cell.mat, cell.shade));
                if cell.stain > 0 {
                    col = mix(col, 0x5a0408, cell.stain as f32 / 300.0);
                }
                for (dx, dy) in [(0.0, 0.0), (0.5, 0.0), (0.0, 0.5)] {
                    let sx = (wx + dx).floor() as i32 - ox;
                    let sy = (wy + dy).floor() as i32 - oy;
                    if sx >= 0 && sy >= 0 && sx < VIEW_W && sy < VIEW_H {
                        let i = (sy * VIEW_W + sx) as usize;
                        self.c.px[i] = col;
                        is_sky[i] = false;
                    }
                }
            }
        }
        // People behind shut fronts (seen through the windows).
        let shut: Vec<f32> = g.world.buildings.iter().map(|b| facade_shut(g, b)).collect();
        let inside = |x: f32, y: f32| -> Option<usize> {
            g.world.buildings.iter().position(|b| x >= b.x0 as f32 && x <= b.x1 as f32 && y < b.ground as f32 - 2.0 && y > (b.ground - b.storeys as i32 * b.storey_h) as f32)
        };
        let in_view = |x: f32| (x - g.cam.x).abs() < VIEW_W as f32 * 0.6 + 40.0;
        for p in g.people.list.iter() {
            if p.gone || !in_view(p.body.p[3].x) {
                continue;
            }
            let c = p.body.center();
            if p.indoors && !p.ragdoll && inside(c.x, c.y + 6.0).map(|b| shut[b] > 0.5).unwrap_or(false) {
                figs::person(&mut self.c, p, t);
            }
        }
        self.lap("indoors");
        // Building fronts.
        for (bi, b) in g.world.buildings.iter().enumerate() {
            let k = shut[bi];
            if k <= 0.01 || b.x1 < ox || b.x0 > ox + VIEW_W {
                continue;
            }
            let body_top = b.ground - b.storeys as i32 * b.storey_h;
            for y in body_top.max(oy)..b.ground.min(oy + VIEW_H) {
                for x in b.x0.max(ox)..=b.x1.min(ox + VIEW_W - 1) {
                    let i = g.world.idx(x, y);
                    if g.world.flags[i] & F_OPEN != 0 {
                        continue;
                    }
                    let m = g.world.mat[i];
                    let km = kind(m);
                    // Only where there's still building: the back wall, furniture or structure.
                    let has = g.world.bg[i] != 0 && (g.world.bg[i] < 16 || g.world.bg[i] == 17) || km == Kind::Solid && m != GLASS || km == Kind::Prop;
                    if !has || km == Kind::Fire || m == SMOKE {
                        continue;
                    }
                    let si = ((y - oy) * VIEW_W + (x - ox)) as usize;
                    let interior = self.c.px[si];
                    let lit = g.world.flags[i] & F_LIT != 0 && g.dark < 0.15 + 0.7 * ((bi * 7) % 11) as f32 / 11.0;
                    let (col, glow) = facade_px(b, x, y, interior, lit, &l);
                    self.c.px[si] = mix(interior, col, k);
                    is_sky[si] = false;
                    if glow {
                        self.c.emit[si] = 200;
                    }
                }
            }
            // Name over the door.
            if !b.name.is_empty() && k > 0.5 && !b.toppled {
                let s = &b.name;
                let style = Style::from_u8(b.style);
                let (tx, ty) = match style {
                    Style::Shop | Style::Pub => ((b.x0 + b.x1) / 2 - Canvas::text_w(s, 1) / 2, b.ground - b.storey_h + 3),
                    Style::Dep => ((b.x0 + b.x1) / 2 - Canvas::text_w(s, 1) / 2, body_top + 6),
                    Style::Church => ((b.x0 + b.x1) / 2 - Canvas::text_w(s, 1) / 2, b.ground - 113),
                    _ => ((b.x0 + b.x1) / 2 - Canvas::text_w(s, 1) / 2, b.ground - 44),
                };
                let col = if style == Style::Pub { 0xe8c870 } else { 0xf0f0e8 };
                let mid = ((tx + tx + Canvas::text_w(s, 1)) / 2, ty + 2);
                if g.world.inb(mid.0, mid.1) && g.world.bg[g.world.idx(mid.0, mid.1)] == 0 && kind(g.world.get(mid.0, mid.1)) != Kind::Solid {
                    continue;
                }
                self.c.text(tx - ox, ty - oy, s, col, 1, false);
                if l.night > 0.2 {
                    self.add_light((tx - ox + Canvas::text_w(s, 1) / 2) as f32, (ty - oy) as f32, col, 120.0, 30.0);
                }
            }
        }
        self.sets(g, t, false);
        self.draw_conditions(g, t, false);
        self.weather_solid(g, &mut is_sky, false);
        self.draw_support(g, t, false);
        self.draw_wrecks(g, t, false);
        self.draw_arsenal(g, t, false);
        self.draw_life(g, t, false);
        self.draw_ops(g, t, false);
        self.draw_land(g, &l, t, false);
        self.draw_deep(g, t, false);
        self.lap("fronts");
        self.shadows(g, &l, &in_view);
        // Vehicles.
        for v in g.vehicles.list.iter() {
            if !in_view(v.pos.x) {
                continue;
            }
            figs::vehicle(&mut self.c, v, t);
            let s = self.c.to_screen(v.center());
            if v.dmg.burning(v.hp) && !v.exploded && v.kind.road() {
                self.add_light(s.x + v.facing * v.w * 0.35, s.y - 4.0, 0xff7a28, 190.0, 40.0);
            }
            if !v.exploded && l.night > 0.1 && !v.kind.flies() && v.dmg.off & crate::sim::wrecks::BUMPER_F == 0 {
                self.add_light(s.x + v.facing * (v.w * 0.5 + 20.0), s.y, 0xfff0c0, 200.0 * l.night, 46.0);
            }
            if v.siren {
                let on = (t * 8.0) as i32 % 2 == 0;
                self.add_light(s.x, s.y - v.h, if on { 0x3060ff } else { 0xff2020 }, 260.0, 60.0);
            }
            if v.fire > 0.0 {
                self.add_light(s.x, s.y - 6.0, 0xff8030, 300.0, 70.0);
            }
            if v.kind == VKind::Heli && !v.exploded && l.night > 0.2 {
                // Searchlight down at you.
                let from = v.center() + vec2(0.0, 8.0);
                let to = g.player.chest();
                let d = (to - from).normalize_or(vec2(0.0, 1.0));
                for k in 0..40 {
                    let p = from + d * (k as f32 * 8.0);
                    let sp = self.c.to_screen(p);
                    self.add_light(sp.x, sp.y, 0xf0f0ff, 40.0, 10.0 + k as f32 * 0.6);
                }
            }
        }
        for lm in g.people.limbs.iter().filter(|l| in_view(l.p[0].x)) {
            figs::limb(&mut self.c, lm);
        }
        // Outdoor people and the dead.
        for p in g.people.list.iter() {
            if p.gone || !in_view(p.body.p[3].x) {
                continue;
            }
            let c = p.body.center();
            let behind = p.indoors && !p.ragdoll && inside(c.x, c.y + 6.0).map(|b| shut[b] > 0.5).unwrap_or(false);
            if !behind {
                figs::person(&mut self.c, p, t);
            }
        }
        // Supes.
        for r in g.rivals.iter() {
            if r.gone || r.dormant.is_some() {
                continue;
            }
            figs::rival(&mut self.c, r, t);
            if r.kind == crate::sim::rival::RKind::Lumen {
                let s = self.c.to_screen(r.chest());
                self.add_light(s.x, s.y, 0x60e8ff, 220.0, 50.0);
            }
        }
        // You.
        let held_car = matches!(g.player.held, Held::Car(_));
        let aboard = g.extract.map(|e| e.grabbed && e.lift >= 1.0).unwrap_or(false);
        if !aboard && g.wrecks.drive.is_none() {
            figs::player(&mut self.c, &g.player, t, held_car);
        }
        if g.player.net > 0.0 {
            let c0 = g.player.chest();
            for k in -3..=3 {
                let o = k as f32 * 5.0;
                self.c.line(c0 + vec2(o - 10.0, -18.0), c0 + vec2(o + 10.0, 18.0), 0xb8b4a8, 0.9);
                self.c.line(c0 + vec2(o + 10.0, -18.0), c0 + vec2(o - 10.0, 18.0), 0xb8b4a8, 0.9);
            }
        }
        // A lamp post in your hands: held out where you aim, or round in the swing.
        if let Held::Club { .. } = g.player.held {
            let f = g.player.facing;
            let d = match g.swing_angle() {
                Some(a) => vec2(a.sin() * f, -a.cos()),
                None => (g.player.aim + vec2(0.0, -0.6)).normalize_or(vec2(f, -0.5)),
            };
            let hand = g.player.chest() + d * 4.0;
            self.c.capsule(hand - d * 4.0, hand + d * 34.0, 1.3, 1.3, 0x5a6068, Some(0x8a929a));
            self.c.capsule(hand + d * 30.0, hand + d * 34.0 + d.perp() * f * 5.0, 1.2, 1.0, 0x5a6068, None);
            let lamp = self.c.to_screen(hand + d * 34.0 + d.perp() * f * 5.0);
            self.c.glow(lamp.x as i32, lamp.y as i32, 0xffe8a0, 0.7);
        }
        let eye = self.c.to_screen(g.player.head());
        self.add_light(eye.x, eye.y, 0x40e0c8, if g.player.disguised { 40.0 } else { 110.0 }, 24.0);
        // Held car drawn over you.
        if let Held::Car(vi) = g.player.held {
            if let Some(v) = g.vehicles.list.get(vi) {
                figs::vehicle(&mut self.c, v, t);
            }
        }
        // The ship come for you: the beam, then the hull over it.
        if let Some(e) = g.extract {
            let (_, grab, leave, _) = e.kind.beats();
            let belly = e.pos + vec2(0.0, 13.0);
            let warm = ((e.t - (grab - 0.25)) / 0.25).clamp(0.0, 1.0);
            if warm > 0.0 && (e.lift < 1.0 || e.t < leave + 0.1) {
                let ground = if e.grabbed { e.at } else { g.player.m.pos };
                figs::beam(&mut self.c, belly, ground, t, warm * if e.lift >= 1.0 { 0.5 } else { 1.0 });
                let s = self.c.to_screen(ground);
                self.add_light(s.x, s.y - 6.0, 0x40e0c8, 420.0 * warm, 60.0);
            }
            let side = if e.vel.x.abs() > 30.0 { e.vel.x.signum() } else { e.side };
            let tilt = (e.vel.y / 900.0).clamp(-0.45, 0.45) * side;
            let burn = (e.vel.length() / 900.0).min(1.0);
            figs::craft(&mut self.c, e.pos, side, tilt, t, e.hit, burn);
            let s = self.c.to_screen(e.pos);
            self.add_light(s.x - side * 50.0, s.y, 0x40e0c8, 300.0, 50.0);
            self.add_light(s.x, s.y + 14.0, 0x40e0c8, 160.0, 30.0);
        }
        self.sets(g, t, true);
        self.draw_conditions(g, t, true);
        self.draw_support(g, t, true);
        self.draw_wrecks(g, t, true);
        self.draw_arsenal(g, t, true);
        self.draw_life(g, t, true);
        self.draw_ops(g, t, true);
        self.weather_solid(g, &mut is_sky, true);
        self.draw_land(g, &l, t, true);
        self.draw_deep(g, t, true);
        // Particles.
        for p in g.world.parts.iter() {
            let sx = p.x.floor() as i32 - ox;
            let sy = p.y.floor() as i32 - oy;
            if sx < -4 || sy < -4 || sx >= VIEW_W + 4 || sy >= VIEW_H + 4 {
                continue;
            }
            match p.kind {
                PK::Smoke | PK::Dust => {
                    let a = (p.life * 0.5).min(0.5);
                    let s = p.size as i32;
                    self.c.rect_a(sx - s / 2, sy - s / 2, s, s, p.col, a);
                }
                PK::Spark | PK::Ember => {
                    self.c.glow(sx, sy, p.col, 1.0);
                    if p.kind == PK::Ember {
                        self.add_light(sx as f32, sy as f32, 0xff8030, 40.0, 8.0);
                    }
                }
                _ => {
                    let s = p.size as i32;
                    if s <= 1 {
                        self.c.put(sx, sy, p.col);
                    } else {
                        self.c.rect(sx, sy, s, s, p.col);
                    }
                    if p.kind == PK::Glass {
                        self.c.mark_emit(sx, sy);
                    }
                }
            }
        }
        // Guns lying about.
        for pk in g.pickups.iter() {
            let len = if pk.weapon == crate::sim::people::Weapon::Rifle { 8.0 } else { 4.0 };
            self.c.capsule(pk.pos - vec2(len * 0.5, 1.0), pk.pos + vec2(len * 0.5, -1.0), 0.9, 0.9, 0x1a1a1e, None);
            if (t * 3.0 + pk.pos.x).sin() > 0.9 {
                let s = self.c.to_screen(pk.pos - vec2(0.0, 2.0));
                self.c.glow(s.x as i32, s.y as i32, 0xfff0d0, 0.6);
            }
        }
        // Projectiles.
        for pr in g.proj.iter() {
            let a = pr.pos - pr.vel.normalize_or_zero() * match pr.kind {
                ProjK::Bullet { .. } | ProjK::Shot { .. } => 14.0,
                _ => 4.0,
            };
            match pr.kind {
                ProjK::Pole { .. } => {
                    // The post in flight, head first.
                    let d = pr.vel.normalize_or(vec2(1.0, 0.0));
                    self.c.capsule(pr.pos - d * 30.0, pr.pos, 1.3, 1.3, 0x5a6068, Some(0x8a929a));
                    self.c.disc(pr.pos, 1.8, 0xf0e0a0);
                }
                ProjK::Flash => {
                    // A grey can, its fuse light blinking faster as it runs down.
                    let s = self.c.to_screen(pr.pos);
                    self.c.rect(s.x as i32 - 1, s.y as i32 - 2, 3, 4, 0x4a4c50);
                    if (t * (8.0 + (1.1 - pr.life) * 30.0)).sin() > 0.0 {
                        self.c.glow(s.x as i32, s.y as i32 - 3, 0xff4020, 0.9);
                    }
                }
                ProjK::Net => {
                    // A weighted mesh, spinning open.
                    let s = self.c.to_screen(pr.pos);
                    let r = 5.0;
                    for k in 0..4 {
                        let ang = t * 9.0 + k as f32 * 0.785;
                        let d = vec2(ang.cos(), ang.sin()) * r;
                        self.c.line(pr.pos - d, pr.pos + d, 0xb8b4a8, 0.9);
                    }
                    for k in 0..4 {
                        let ang = t * 9.0 + k as f32 * 1.571;
                        self.c.put((s.x + ang.cos() * r) as i32, (s.y + ang.sin() * r) as i32, 0xd06020);
                    }
                }
                ProjK::Pulse => {
                    // A ring of pressure.
                    let s = self.c.to_screen(pr.pos);
                    let r = 6.0 + (0.38 - pr.life).max(0.0) * 40.0;
                    let d = pr.vel.normalize_or(vec2(1.0, 0.0));
                    for k in -8..=8 {
                        let ang = d.y.atan2(d.x) + k as f32 * 0.12;
                        self.c.blend((s.x + ang.cos() * r) as i32, (s.y + ang.sin() * r) as i32, 0xc0e0ff, 0.8);
                    }
                }
                ProjK::Bullet { .. } | ProjK::Shot { .. } => self.c.glow_line(a, pr.pos, 0xffe8a0, 0.0),
                ProjK::Rocket => {
                    self.c.capsule(a, pr.pos, 1.5, 1.5, 0x4a5236, None);
                    let s = self.c.to_screen(a);
                    self.c.glow(s.x as i32, s.y as i32, 0xffa040, 1.0);
                    self.add_light(s.x, s.y, 0xff9040, 200.0, 30.0);
                }
                ProjK::Bomb => {
                    self.c.capsule(a - pr.vel.normalize_or_zero() * 4.0, pr.pos, 2.0, 2.0, 0x30342a, None);
                }
                ProjK::Bolt => {
                    self.c.glow_line(a, pr.pos, 0x80f0ff, 1.5);
                    let s = self.c.to_screen(pr.pos);
                    self.add_light(s.x, s.y, 0x60e8ff, 220.0, 30.0);
                }
            }
        }
        // Beams.
        for b in g.beams.iter() {
            let col = if b.owner == BeamOwner::Player { 0x50f0d8 } else { 0xb0f4ff };
            self.c.glow_line(b.from, b.end, col, 1.6);
            self.c.glow_line(b.from, b.end, 0xffffff, 0.3);
            let n = 10;
            for k in 0..=n {
                let p = b.from + (b.end - b.from) * (k as f32 / n as f32);
                let s = self.c.to_screen(p);
                self.add_light(s.x, s.y, col, 160.0, 28.0);
            }
        }
        // Effects.
        for f in g.fx.iter() {
            match f {
                Fx::Ring { at, r, t: ft, col, .. } => {
                    let s = self.c.to_screen(*at);
                    let n = (*r * 6.3) as i32 + 8;
                    let a = (ft / 0.35).min(1.0) * 0.8;
                    for k in 0..n {
                        let ang = k as f32 / n as f32 * 6.283;
                        self.c.blend((s.x + ang.cos() * r) as i32, (s.y + ang.sin() * r * 0.45) as i32, *col, a);
                    }
                }
                Fx::Flash { at, r, t: ft } => {
                    let s = self.c.to_screen(*at);
                    self.add_light(s.x, s.y, 0xffe0a0, 900.0 * ft.min(0.15) / 0.15, r * 3.0);
                    let ri = if g.flashes { (*r * 0.4) as i32 } else { -1 };
                    for dy in -ri..=ri {
                        for dx in -ri..=ri {
                            if dx * dx + dy * dy <= ri * ri {
                                self.c.glow(s.x as i32 + dx, s.y as i32 + dy, 0xfff0c0, 0.7);
                            }
                        }
                    }
                }
                Fx::Tracer { a, b, col, .. } => self.c.glow_line(*a, *b, *col, 0.0),
                Fx::Text { .. } => {}
            }
        }
        // Relic.
        if let Some((p, _)) = g.relic {
            let s = self.c.to_screen(p);
            let k = (t * 4.0).sin() * 0.5 + 0.5;
            self.c.rect(s.x as i32 - 3, s.y as i32 - 6, 6, 6, 0x303038);
            self.c.glow(s.x as i32, s.y as i32 - 3, 0x40e0c8, 0.6 + k * 0.4);
            self.add_light(s.x, s.y - 3.0, 0x40e0c8, 200.0 + 100.0 * k, 40.0);
        }

        self.lap("figures");
        // ---- light
        let under = self.daylight(g, oy);
        if l.ambient < 0.98 || l.dusk > 0.02 || g.flash > 0.0 || under {
            // Glowing cells and lit windows feed the light map.
            for ly in 0..self.lh {
                for lx in 0..self.lw {
                    let sx = lx * 4 + 2;
                    let sy = ly * 4 + 2;
                    if sx >= VIEW_W || sy >= VIEW_H {
                        continue;
                    }
                    let i = (sy * VIEW_W + sx) as usize;
                    if self.c.emit[i] > 0 {
                        let (r, gg, b) = ch(self.c.px[i]);
                        let li = ((ly * self.lw + lx) * 3) as usize;
                        let k = 0.22;
                        self.light[li] += r / 255.0 * k;
                        self.light[li + 1] += gg / 255.0 * k;
                        self.light[li + 2] += b / 255.0 * k;
                    }
                }
            }
            for lp in g.lamps.iter() {
                let s = self.c.to_screen(*lp);
                if under && lp.y > g.world.road_y as f32 - 70.0 && s.x > -60.0 && s.x < VIEW_W as f32 + 60.0 {
                    self.tube_light(g, *lp, s, t);
                    continue;
                }
                if s.x > -60.0 && s.x < VIEW_W as f32 + 60.0 && g.lamp_lit(*lp) {
                    // Down onto the pavement, not just round the head.
                    let k = (l.night + l.dusk * 0.5) * (1.0 - g.dark).max(0.0);
                    self.add_light(s.x, s.y + 6.0, 0xffd8a0, 700.0 * k, 46.0);
                    self.add_light(s.x, s.y + 48.0, 0xffcf90, 1150.0 * k, 86.0);
                }
            }
            // Blur twice.
            for _ in 0..2 {
                let (lw, lh) = (self.lw as usize, self.lh as usize);
                let row = lw * 3;
                for y in 0..lh {
                    for x in 0..lw {
                        let i = y * row + x * 3;
                        if y > 0 && y + 1 < lh && x > 0 && x + 1 < lw {
                            for k in i..i + 3 {
                                self.light2[k] = (self.light[k] + self.light[k - 3] + self.light[k + 3] + self.light[k - row] + self.light[k + row]) * 0.2;
                            }
                            continue;
                        }
                        for k in i..i + 3 {
                            let (mut s, mut n) = (self.light[k], 1.0);
                            for (ok, j) in [(x > 0, k.wrapping_sub(3)), (x + 1 < lw, k + 3), (y > 0, k.wrapping_sub(row)), (y + 1 < lh, k + row)] {
                                if ok {
                                    s += self.light[j];
                                    n += 1.0;
                                }
                            }
                            self.light2[k] = s / n;
                        }
                    }
                }
                std::mem::swap(&mut self.light, &mut self.light2);
            }
            // Which 4x4 blocks no light reaches: most of the screen, and they skip the sampling.
            let (lw, lh) = (self.lw as usize, self.lh as usize);
            let sum = |x: usize, y: usize| {
                let i = (y.min(lh - 1) * lw + x.min(lw - 1)) * 3;
                self.light[i] + self.light[i + 1] + self.light[i + 2]
            };
            let dark: Vec<bool> = (0..lw * lh).map(|i| {
                let (x, y) = (i % lw, i / lw);
                sum(x, y) + sum(x + 1, y) + sum(x, y + 1) + sum(x + 1, y + 1) < 0.02
            }).collect();
            let amb = l.ambient;
            let night_tint = (0.80, 0.86, 1.08);
            let tn = 1.0 - l.night * 0.4;
            let low = l.dusk * (1.0 - l.night);
            let ar = amb * (night_tint.0 + (1.0 - night_tint.0) * tn) * (1.0 + 0.16 * low);
            let ag = amb * (night_tint.1 + (1.0 - night_tint.1) * tn) * (1.0 - 0.04 * low);
            let ab = amb * (night_tint.2 + (1.0 - night_tint.2) * tn) * (1.0 - 0.14 * low);
            let mut across = vec![0.0f32; lw * 3];
            for sy in 0..VIEW_H {
                // This row of the light map, blended down between its two neighbours once.
                let (y0, ty) = ((sy >> 2) as usize, (sy & 3) as f32 / 4.0);
                let (a, b) = (y0 * lw * 3, (y0 + 1).min(lh - 1) * lw * 3);
                for k in 0..lw * 3 {
                    across[k] = self.light[a + k] * (1.0 - ty) + self.light[b + k] * ty;
                }
                for sx in 0..VIEW_W {
                    let i = (sy * VIEW_W + sx) as usize;
                    if self.c.emit[i] > 0 {
                        continue;
                    }
                    // Under the street, only what daylight gets down there.
                    let day = if under { self.sun[(sy >> 2) as usize * lw + (sx >> 2) as usize] } else { 1.0 };
                    if dark[(sy >> 2) as usize * lw + (sx >> 2) as usize] {
                        if !is_sky[i] {
                            let (r, gg, b) = ch(self.c.px[i]);
                            self.c.px[i] = pack(r * ar * day, gg * ag * day, b * ab * day);
                        }
                        continue;
                    }
                    // Bilinear sample of the light map.
                    let tx = (sx & 3) as f32 / 4.0;
                    let q = (sx >> 2) as usize * 3;
                    let r = (q + 3).min(lw * 3 - 3);
                    let mut lr = [0.0f32; 3];
                    for (k, v) in lr.iter_mut().enumerate() {
                        *v = across[q + k] * (1.0 - tx) + across[r + k] * tx;
                    }
                    if is_sky[i] {
                        // The air itself glows a little round a light.
                        let s = lr[0] + lr[1] + lr[2];
                        if s > 0.06 && l.ambient < 0.98 {
                            let (r, gg, b) = ch(self.c.px[i]);
                            let k = 34.0 / (1.0 + s * 0.4);
                            self.c.px[i] = pack(r + lr[0] * k, gg + lr[1] * k, b + lr[2] * k);
                        }
                        continue;
                    }
                    for v in lr.iter_mut() {
                        *v = *v * 1.3 / (1.0 + *v);
                    }
                    let (r, gg, b) = ch(self.c.px[i]);
                    self.c.px[i] = pack(r * (ar * day + lr[0]), gg * (ag * day + lr[1]), b * (ab * day + lr[2]));
                }
            }
        }
        self.lap("light");
        // The cones under the street lamps, rain and dust hanging in them.
        let k = (l.night + l.dusk * 0.4) * (1.0 - g.dark).max(0.0);
        if k > 0.1 && !g.district.off_world() {
            for lp in g.lamps.iter() {
                let s = self.c.to_screen(*lp);
                if s.x < -40.0 || s.x > VIEW_W as f32 + 40.0 || under && lp.y > g.world.road_y as f32 - 70.0 || !g.lamp_lit(*lp) {
                    continue;
                }
                for d in 0..57 {
                    let half = 3.0 + d as f32 * 0.42;
                    let a = k * (0.20 - d as f32 * 0.0021) * (1.0 + 0.35 * g.rain);
                    let y = s.y as i32 + d;
                    for dx in -(half as i32)..=half as i32 {
                        let e = 1.0 - (dx as f32 / half).abs().powi(3);
                        let x = s.x as i32 + dx;
                        if x >= 0 && y >= 0 && x < VIEW_W && y < VIEW_H {
                            let i = (y * VIEW_W + x) as usize;
                            self.c.px[i] = add(self.c.px[i], 0xffd090, a * e * 1.25);
                        }
                    }
                }
            }
        }
        // Rain.
        if g.rain > 0.0 {
            // (A storm draws its own, driven.)
            let n = if g.condition(crate::sim::conditions::Kind::Storm) { 0 } else { (g.rain * 260.0) as i32 };
            for k in 0..n {
                let h = hash2(k, 3, 7);
                let speed = 600.0;
                let x = ((h % 997) as f32 * 0.643 + t * 60.0 + ox as f32 * 0.0).rem_euclid(VIEW_W as f32) as i32;
                let y = (((h / 997) % 1000) as f32 + t * speed).rem_euclid(VIEW_H as f32 + 20.0) as i32 - 10;
                if g.world.plan.under.map(|u| y + oy > u - 4).unwrap_or(false) {
                    continue;
                }
                for d in 0..5 {
                    self.c.blend(x - d / 3, y + d, 0xb0c0d8, 0.35);
                }
            }
            // And where it lands: small crowns on the road and the roofs.
            let wet = by_rain(g.rain);
            for k in 0..wet {
                let age = (t * 5.0 + k as f32 * 0.37).fract();
                let turn = (t * 5.0 + k as f32 * 0.37).floor() as i32;
                let x = (hash2(k, turn, 19) % VIEW_W as u32) as i32;
                let Some(gy) = g.world.surface_below(x + ox, oy.max(0), VIEW_H) else { continue };
                let y = gy - oy - 1;
                let r = (age * 3.0) as i32;
                let a = 0.5 * (1.0 - age);
                self.c.blend(x - r, y - r / 2, 0xc0d0e4, a);
                self.c.blend(x + r, y - r / 2, 0xc0d0e4, a);
                self.c.blend(x, y, 0xc0d0e4, a * 0.7);
            }
        }
        self.lap("cones, rain");
        // Outline and rim round you and the supes.
        let w = VIEW_W;
        for y in 1..VIEW_H - 1 {
            for x in 1..w - 1 {
                let i = (y * w + x) as usize;
                if self.c.sil[i] != 0 {
                    // Rim on the top edge.
                    if self.c.sil[i - w as usize] == 0 {
                        self.c.px[i] = add(self.c.px[i], if self.c.sil[i] == 1 { 0x4a7080 } else { 0x606060 }, 0.8);
                    }
                    continue;
                }
                let n = self.c.sil[i - 1] | self.c.sil[i + 1] | self.c.sil[i - w as usize] | self.c.sil[i + w as usize];
                if n != 0 {
                    self.c.px[i] = mix(self.c.px[i], 0x06070a, 0.85);
                }
            }
        }
        self.lap("outline");
        self.supersonic(g, t);
        self.sense_view(g, t);
        // World text (score pops, labels).
        for f in g.fx.iter() {
            if let Fx::Text { at, s, t: ft, col } = f {
                let sp = self.c.to_screen(*at);
                let wpx = Canvas::text_w(s, 1);
                let c = if *ft < 0.3 { mix(0x000000, *col, ft / 0.3) } else { *col };
                self.c.text(sp.x as i32 - wpx / 2, sp.y as i32, s, c, 1, true);
            }
        }
        self.orbit(g, t);
        // Impact frame: two tones and lines bursting from the blow.
        if g.impact > 0.0 && g.flashes {
            for p in self.c.px.iter_mut() {
                let (r, gg, b) = ((*p >> 16) & 255, (*p >> 8) & 255, *p & 255);
                let lum = (r * 3 + gg * 6 + b) / 10;
                let red = r > gg + 60 && r > b + 60;
                // Inverted: your dark shape and the deep shadows go white, the lit world black.
                *p = if red { 0xc01424 } else if lum < 58 { 0xf2ece0 } else { 0x0c0608 };
            }
            let o = self.c.to_screen(g.impact_at);
            for k in 0..28 {
                let a = k as f32 * 0.2244 + (g.tick % 7) as f32 * 0.05;
                let (dx, dy) = (a.cos(), a.sin());
                let r0 = 26.0 + (crate::rng::hash2(k, g.tick as i32, 5) % 30) as f32;
                for st in 0..90 {
                    let d = r0 + st as f32 * 3.0;
                    let (x, y) = ((o.x + dx * d) as i32, (o.y + dy * d) as i32);
                    if x >= 0 && y >= 0 && x < self.c.w && y < self.c.h && st % 2 == 0 {
                        self.c.px[(y * self.c.w + x) as usize] = 0xf2ece0;
                    }
                }
            }
        }
        // Flash.
        if g.flash > 0.0 {
            for p in self.c.px.iter_mut() {
                *p = mix(*p, 0xffffff, g.flash * 0.5);
            }
        }
        self.finisher(g, t);
        self.lens_blood(g);
        // Flashbanged: the world burned out to white (grey, with flashes off), fading back.
        if g.blind > 0.0 {
            let k = (g.blind / 1.4).min(1.0);
            let (col, k) = if g.flashes { (0xfaf8f0, k) } else { (0x6a6a6a, k * 0.7) };
            for p in self.c.px.iter_mut() {
                *p = mix(*p, col, k);
            }
        }
        if g.player.disguised {
            // Nothing.
        }
        let _ = Kind::Gas;
    }

    /// Contact shadows: a dark smear on the ground under anyone and anything standing on it, and
    /// under you in the air, so you can see where you'll land.
    fn shadows(&mut self, g: &Game, l: &Look, in_view: &dyn Fn(f32) -> bool) {
        let k = 0.42 - 0.2 * l.night;
        let blob = |c: &mut Canvas, x: f32, y: f32, half: f32, a: f32| {
            let s = c.to_screen(vec2(x, y));
            for dy in 0..3 {
                for dx in -(half as i32)..=half as i32 {
                    let e = 1.0 - (dx as f32 / half.max(1.0)).powi(2);
                    c.blend(s.x as i32 + dx, s.y as i32 + dy, 0x000000, a * e * [1.0, 0.6, 0.25][dy as usize]);
                }
            }
        };
        for p in g.people.list.iter().filter(|p| !p.gone && !p.indoors && in_view(p.body.p[3].x)) {
            if p.standing() {
                blob(&mut self.c, p.x, p.y, 7.0, k);
            } else if p.body.asleep {
                let c = p.body.center();
                blob(&mut self.c, c.x, c.y + 3.0, 13.0, k * 0.8);
            }
        }
        for v in g.vehicles.list.iter().filter(|v| !v.gone && !v.kind.flies() && in_view(v.pos.x)) {
            let c = v.center();
            if let Some(y) = g.world.surface_below(c.x as i32, c.y as i32, 60) {
                blob(&mut self.c, c.x, y as f32, v.w * 0.52, k);
            }
        }
        let air = |x: f32, y: f32| g.world.surface_below(x as i32, y as i32 - 3, 220).map(|gy| (gy as f32, ((gy as f32 - y) / 220.0).clamp(0.0, 1.0)));
        let you = g.player.m.pos;
        let rivals = g.rivals.iter().filter(|r| !r.gone && r.dormant.is_none()).map(|r| r.m.pos);
        for q in std::iter::once(you).chain(rivals) {
            if let Some((gy, up)) = air(q.x, q.y) {
                blob(&mut self.c, q.x, gy, 9.0 + 8.0 * up, k * 1.1 * (1.0 - up * 0.75));
            }
        }
    }

    /// Speed lines as you build toward the sound barrier; past it, the vapour cone round you and
    /// the shock ring of the boom running out across the screen.
    fn supersonic(&mut self, g: &Game, t: f32) {
        use crate::sim::player::BOOM_T;
        let pl = &g.player;
        let build = (pl.boom_t / BOOM_T).min(1.0);
        let k = if pl.supersonic { 1.0 } else { build * build * 0.6 };
        let v = pl.m.vel;
        if k > 0.02 && v.length() > 200.0 {
            let d = v.normalize();
            let n = (14.0 + 56.0 * k) as i32;
            let span = (VIEW_W + VIEW_H) as f32;
            for i in 0..n {
                let h = crate::rng::hash2(i, 17, 3);
                // Lines run past you, against your heading.
                let along = ((h % 1000) as f32 / 1000.0 * span - t * (900.0 + 600.0 * k)).rem_euclid(span) - span * 0.5;
                let across = ((h / 1000) % 1000) as f32 / 1000.0 * span - span * 0.5;
                let c0 = vec2(VIEW_W as f32 * 0.5, VIEW_H as f32 * 0.5) + d * along + d.perp() * across;
                // Keep clear of the middle, where you are.
                if (c0 - vec2(VIEW_W as f32 * 0.5, VIEW_H as f32 * 0.5)).length() < 60.0 {
                    continue;
                }
                let len = 24.0 + (h % 50) as f32 * k;
                self.c.screen_line(c0, c0 - d * len, 0xf4f6ff, 0.28 * k + 0.06);
            }
        }
        if pl.supersonic {
            // The vapour cone: a pale bell opening back from just ahead of you, banded where
            // the condensation comes and goes.
            let d = v.normalize_or(vec2(pl.facing, 0.0));
            let apex = self.c.to_screen(pl.chest()) + d * 16.0;
            let len = 66.0;
            for st in 0..len as i32 {
                let s = st as f32;
                let f = s / len;
                let half = 4.0 + 22.0 * f.sqrt();
                let mid = apex - d * s;
                let fade = (1.0 - f).powf(0.7);
                let band = 0.6 + 0.4 * (s * 0.7 - t * 34.0).sin();
                let steps = (half * 2.0) as i32 + 1;
                for j in 0..=steps {
                    let u = j as f32 / steps as f32 * 2.0 - 1.0;
                    let q = mid + d.perp() * half * u;
                    let a = if u.abs() > 0.86 { 0.8 * fade } else { 0.2 * fade * band };
                    self.c.blend(q.x as i32, q.y as i32, 0xffffff, a);
                }
            }
        }
        if g.boom_fx > 0.0 {
            let o = self.c.to_screen(g.boom_at);
            let age = 0.5 - g.boom_fx;
            let r = 20.0 + age * 900.0;
            let a = (g.boom_fx / 0.5) * 0.7;
            let n = (r * 6.3) as i32;
            for i in 0..n {
                let ang = i as f32 / n as f32 * std::f32::consts::TAU;
                for w in 0..3 {
                    let rr = r - w as f32 * 2.0;
                    let (x, y) = ((o.x + ang.cos() * rr) as i32, (o.y + ang.sin() * rr) as i32);
                    self.c.blend(x, y, 0xffffff, a * (1.0 - w as f32 * 0.3));
                }
            }
        }
    }

    /// A finisher: the world drained and reddened through the flurry, the hard cut to the red
    /// close-up, then darkness closing in on the wind-up.
    fn finisher(&mut self, g: &Game, t: f32) {
        use crate::sim::game::{FIN_BLOW, FIN_CLOSE, FIN_WIND};
        let Some(f) = g.finisher else { return };
        if f.t >= FIN_CLOSE && f.t < FIN_WIND {
            self.close_up((f.t - FIN_CLOSE) / (FIN_WIND - FIN_CLOSE), g.tick, t);
            return;
        }
        let head = g.rivals.get(f.ri).map(|r| r.m.pos - vec2(0.0, r.m.h as f32 * 0.55)).unwrap_or(g.player.chest());
        let o = self.c.to_screen(head);
        let wind = if f.t >= FIN_WIND { ((f.t - FIN_WIND) / (FIN_BLOW - FIN_WIND)).min(1.0) } else { 0.0 };
        let drain = (f.t / 0.3).min(1.0) * 0.45;
        let fist = self.c.to_screen(g.player.chest() - vec2(g.player.facing * 10.0, 2.0));
        for y in 0..self.c.h {
            for x in 0..self.c.w {
                let i = (y * self.c.w + x) as usize;
                let p = self.c.px[i];
                let (r, gg, b) = ((p >> 16) & 255, (p >> 8) & 255, p & 255);
                let lum = (r * 3 + gg * 6 + b) / 10;
                // Drained toward a dried-blood monochrome; red stays red.
                let mono = ((lum * 5 / 4).min(255) << 16) | ((lum * 2 / 3) << 8) | (lum * 2 / 3);
                let mut q = if r > gg + 60 { p } else { mix(p, mono, drain) };
                // The wind-up: darkness closes in on your fist.
                if wind > 0.0 {
                    let d = (vec2(x as f32, y as f32) - fist).length();
                    let k = (wind * (d / 140.0).min(1.0)).min(0.85);
                    q = mix(q, 0x050102, k);
                }
                self.c.px[i] = q;
            }
        }
        // A blow landing: lines burst from the face.
        if let Some(r) = g.rivals.get(f.ri) {
            if r.hit_flash > 0.0 && g.flashes {
                for k in 0..18 {
                    let a = k as f32 * 0.349 + (g.tick % 5) as f32 * 0.2;
                    let (dx, dy) = (a.cos(), a.sin());
                    let r0 = 10.0 + (crate::rng::hash2(k, g.tick as i32, 9) % 14) as f32;
                    self.c.screen_line(o + vec2(dx, dy) * r0, o + vec2(dx, dy) * (r0 + 30.0 + (k % 3) as f32 * 14.0), 0xfff0e0, 0.7);
                }
            }
        }
        if wind > 0.0 {
            // A glint gathering on the knuckles.
            let gr = 3.0 + wind * 9.0;
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_2 + t * 2.0;
                let d = vec2(a.cos(), a.sin());
                self.c.screen_line(fist - d * gr * 2.2, fist + d * gr * 2.2, 0xfff4ec, 0.85 * wind);
            }
            self.c.blend_disc(fist, gr * 0.5, 0xffffff, 0.9 * wind);
        }
    }

    /// The close-up: your face, filling the frame, in reds, mostly shadow, the eyes burning.
    /// Drawn in code: a gaunt skull of a head shaded from a signed distance, a heavy brow over
    /// deep sockets, slit eyes with bloom and a flare, a set mouth, blood; it pushes in.
    fn close_up(&mut self, u: f32, tick: u64, t: f32) {
        const RAMP: [u32; 6] = [0x070102, 0x180306, 0x34060b, 0x640b13, 0xa8141e, 0xf0482e];
        let (w, h) = (self.c.w, self.c.h);
        let s = 1.42 + 0.22 * u;
        let (cx, cy) = (w as f32 * 0.52 + 8.0 * u, h as f32 * 0.5 + 26.0 * s);
        fn ell(x: f32, y: f32, ex: f32, ey: f32, rx: f32, ry: f32) -> f32 {
            let (dx, dy) = ((x - ex) / rx, (y - ey) / ry);
            ((dx * dx + dy * dy).sqrt() - 1.0) * rx.min(ry)
        }
        fn smin(a: f32, b: f32, k: f32) -> f32 {
            let hh = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
            b + (a - b) * hh - k * hh * (1.0 - hh)
        }
        let head = |x: f32, y: f32| -> f32 {
            let cran = ell(x, y, 0.0, -34.0, 108.0, 128.0);
            let cheek = ell(x, y, 0.0, 14.0, 126.0, 46.0);
            let jaw = ell(x, y, 0.0, 74.0, 70.0, 74.0);
            smin(smin(cran, cheek, 18.0), jaw, 26.0)
        };
        let rot = |x: f32, y: f32, ex: f32, ey: f32, a: f32| -> (f32, f32) {
            let (dx, dy) = (x - ex, y - ey);
            (dx * a.cos() + dy * a.sin(), -dx * a.sin() + dy * a.cos())
        };
        let light = (0.72f32, -0.40f32, 0.56f32);
        // Shaded at half resolution, each sample a 2x2 block: chunkier, and a quarter the cost.
        for py in (0..h).step_by(2) {
            for px in (0..w).step_by(2) {
                let x = (px as f32 - cx) / s;
                let y = (py as f32 - cy) / s;
                let grain = (crate::rng::hash2(px, py, (tick % 4) as u32) % 100) as f32 / 100.0;
                let d = head(x, y);
                let mut idx: i32;
                let mut col = 0u32;
                if d > 0.0 {
                    // Behind: near black, warmer toward the head, rage lines streaming past.
                    let r = ((x * x + y * y).sqrt() / 300.0).min(1.0);
                    idx = if r + (grain - 0.5) * 0.12 < 0.6 { 1 } else { 0 };
                    let band = crate::rng::hash2(0, py / 2, 77);
                    let len = 30 + (band % 180) as i32;
                    let off = ((band / 180) % 640) as f32 - t * 1100.0;
                    let sx = (px as f32 - off).rem_euclid(w as f32 + 220.0);
                    if band % 6 == 0 && (sx as i32) < len {
                        idx = if band % 4 == 0 { 3 } else { 2 };
                    }
                } else {
                    // Lit hard from the right: most of the face falls into shadow.
                    let gx = head(x + 1.0, y) - d;
                    let gy = head(x, y + 1.0) - d;
                    let z = (-d / 50.0).min(1.0);
                    let (nx, ny, nz) = (gx * (1.0 - z), gy * (1.0 - z), z.max(0.05));
                    let l = (nx * nx + ny * ny + nz * nz).sqrt();
                    let sh = (nx * light.0 + ny * light.1 + nz * light.2) / l;
                    let side = (0.55 + 0.45 * (x / 110.0)).clamp(0.2, 1.0);
                    idx = (sh * side * 4.6 - 0.5 + (grain - 0.5) * 0.8) as i32;
                    if d > -3.5 && gx > 0.2 {
                        idx = 5;
                    } else if d > -7.0 && gx > 0.35 {
                        idx = idx.max(4);
                    } else if d > -2.5 && gx < -0.2 {
                        // A faint far-side rim keeps the shape out of the dark.
                        idx = idx.max(2);
                    }
                    // Cheekbones catch the light; the hollows under them don't.
                    let hollow = ell(x.abs(), y, 72.0, 48.0, 36.0, 17.0);
                    let bone = ell(x, y, 70.0, 16.0, 42.0, 8.0);
                    if hollow < 0.0 {
                        idx -= if hollow < -5.0 { 2 } else { 1 };
                    } else if bone < 0.0 && idx >= 2 {
                        idx += 1;
                    }
                    // A heavy brow in a V, lit along its top, its shadow over the sockets.
                    let brow = -48.0 + 0.3 * (x.abs() - 8.0).max(0.0);
                    if x.abs() < 104.0 {
                        if y > brow - 14.0 && y < brow - 10.0 {
                            idx = if x > -20.0 { 4 } else { 2 };
                        } else if y >= brow - 10.0 && y < brow + 10.0 {
                            idx = idx.min(1);
                        }
                    }
                    // Cracks up the skull.
                    for (k, (x0, sl)) in [(-34.0f32, 0.3f32), (40.0, -0.2)].iter().enumerate() {
                        let yy = y + 160.0;
                        let cxk = x0 + yy * sl + (yy * 0.23 + k as f32 * 2.0).sin() * 4.0;
                        if (x - cxk).abs() < 1.1 && y < brow - 16.0 {
                            idx = 0;
                        }
                    }
                    // Nostrils: two slits.
                    for side in [-1.0f32, 1.0] {
                        let (nx2, ny2) = rot(x, y, side * 8.0, 40.0, side * 0.5);
                        if (nx2 / 3.0).powi(2) + (ny2 / 8.0).powi(2) < 1.0 {
                            idx = 0;
                        }
                    }
                    // A set mouth: a hard downturned line, a lit lip under it.
                    let my = 88.0 + 0.006 * x * x;
                    if x.abs() < 46.0 {
                        if (y - my).abs() < 1.6 {
                            idx = 0;
                        } else if y > my + 1.6 && y < my + 4.0 && x > -10.0 {
                            idx = idx.max(3);
                        }
                    }
                    // Deep sockets, and in them the eyes: narrow, slanted, white-hot.
                    for side in [-1.0f32, 1.0] {
                        let (sx, sy) = rot(x, y, side * 46.0, -14.0, side * -0.3);
                        if (sx / 34.0).powi(2) + (sy / 18.0).powi(2) < 1.0 {
                            idx = 0;
                            let (ex, ey) = rot(x, y, side * 44.0, -13.0, side * -0.4);
                            let eye = (ex / 21.0).powi(2) + (ey / 4.2).powi(2);
                            if eye < 1.0 {
                                let flick = 0.85 + 0.15 * (t * 31.0 + side).sin();
                                col = if eye < 0.32 * flick { 0xfff6f0 } else if eye < 0.68 { 0xff9a6c } else { 0xff3a24 };
                            }
                        }
                    }
                    // Blood thrown across the face: streaks down from up-left, and spots.
                    let streak = crate::rng::hash2(((x + y * 0.6) / 4.0) as i32, 0, 41);
                    if streak % 9 == 0 && x > -40.0 && x < 100.0 && y > -30.0 && y < (streak % 90) as f32 {
                        idx = idx.min(1);
                    }
                    let spot = crate::rng::hash2((x / 1.5) as i32, (y / 1.5) as i32, 43);
                    if spot % 97 == 0 {
                        idx = 0;
                    }
                }
                let base = if col != 0 { col } else { RAMP[idx.clamp(0, 5) as usize] };
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    if px + dx < w && py + dy < h {
                        self.c.px[((py + dy) * w + px + dx) as usize] = base;
                    }
                }
            }
        }
        // Bloom round the eyes, and a thin flare off each across the frame.
        for side in [-1.0f32, 1.0] {
            let e = vec2(cx + side * 44.0 * s, cy - 13.0 * s);
            let rr = 44.0 * s;
            for dy in -(rr as i32)..=(rr as i32) {
                for dx in -(rr as i32)..=(rr as i32) {
                    let d = ((dx * dx) as f32 * 0.4 + (dy * dy) as f32 * 2.0).sqrt() / rr;
                    let k = (1.0 - d).powi(2) * 0.6;
                    if d < 1.0 && k > 0.03 {
                        self.c.glow(e.x as i32 + dx, e.y as i32 + dy, 0xff2418, k);
                    }
                }
            }
            for dx in -220..220 {
                let k = (1.0 - (dx as f32).abs() / 220.0).powi(3) * 0.45;
                self.c.glow(e.x as i32 + dx, e.y as i32, 0xff5030, k);
            }
        }
        // The cut in: a frame of white.
        if u < 0.06 {
            for p in self.c.px.iter_mut() {
                *p = mix(*p, 0xfff0e8, 0.7);
            }
        }
    }

    /// Blood on the lens after a supersonic hit: spatter at the edges that runs and fades.
    fn lens_blood(&mut self, g: &Game) {
        if g.lens_blood <= 0.0 {
            return;
        }
        let a = g.lens_blood.min(1.0);
        let run = (1.0 - a) * 40.0;
        for i in 0..14 {
            let h = crate::rng::hash2(i, g.lens_seed as i32, 11);
            // Mostly round the edges, where it would hit the glass and not the middle of the shot.
            let side = h % 4;
            let u = ((h / 4) % 1000) as f32 / 1000.0;
            let depth = ((h / 4000) % 70) as f32;
            let (x, y) = match side {
                0 => (u * VIEW_W as f32, depth),
                1 => (u * VIEW_W as f32, VIEW_H as f32 - depth),
                2 => (depth, u * VIEW_H as f32),
                _ => (VIEW_W as f32 - depth, u * VIEW_H as f32),
            };
            let r = 2.5 + ((h / 300000) % 9) as f32;
            let col = if i % 3 == 0 { 0x5a0608 } else { 0x8a0c10 };
            // A ragged blot, not a disc: the edge breaks up.
            let ri = (r * 1.6) as i32 + 1;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    let n = (crate::rng::hash2(dx + i * 31, dy + g.lens_seed as i32, 19) % 100) as f32 / 100.0;
                    if d < r || (d < r * 1.6 && n > 0.55 + (d - r) / r) {
                        self.c.blend(x as i32 + dx, y as i32 + dy, col, 0.8 * a);
                    }
                }
            }
            // A run down from it.
            for k in 0..(run * (0.4 + u)) as i32 {
                self.c.blend(x as i32, y as i32 + r as i32 + k, col, 0.6 * a);
                self.c.blend(x as i32 + 1, y as i32 + r as i32 + k, col, 0.4 * a);
            }
            // Droplets thrown off it.
            for k in 0..7 {
                let hh = crate::rng::hash2(i * 9 + k, g.lens_seed as i32, 13);
                let dx = (hh % 50) as f32 - 25.0;
                let dy = ((hh / 50) % 50) as f32 - 25.0;
                self.c.blend_disc(vec2(x + dx, y + dy), 0.6 + (hh % 3) as f32 * 0.6, col, 0.75 * a);
            }
        }
    }
}
