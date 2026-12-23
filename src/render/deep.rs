//! Drawing for the Underground and the prison (`sim/maps/plan.rs`): signboards, daylight coming
//! down through a broken roof, strip lights, cell doors, lock boxes, searchlights, uniforms.

use super::draw::*;
use super::Frame;
use crate::rng::hash2;
use crate::sim::body::*;
use crate::sim::game::Game;
use crate::sim::maps::metro::board_text;
use crate::sim::maps::plan::*;
use crate::sim::mat::*;
use crate::sim::people::{Act, Person};
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

/// What little there is to see by down there with every light out.
const GLOOM: f32 = 0.27;

impl Frame {
    /// Work out how much daylight reaches each block of the screen. False on maps with no roof.
    pub(super) fn daylight(&mut self, g: &Game, oy: i32) -> bool {
        let Some(road) = g.world.plan.under else { return false };
        let (lw, lh) = (self.lw as usize, self.lh as usize);
        self.sun.resize(lw * lh, 1.0);
        let ox = self.c.ox;
        for y in 0..lh {
            let wy = oy + y as i32 * 4 + 2;
            let row = y * lw;
            if wy < road - 66 {
                self.sun[row..row + lw].iter_mut().for_each(|v| *v = 1.0);
                continue;
            }
            for x in 0..lw {
                let wx = (ox + x as i32 * 4 + 2).clamp(0, g.world.w - 1);
                let solid = kind(g.world.get(wx, wy)) == Kind::Solid;
                let up = |d: i32| -> f32 {
                    if y == 0 {
                        return if wy < road { 1.0 } else { 0.0 };
                    }
                    self.sun[row - lw + (x as i32 + d).clamp(0, lw as i32 - 1) as usize]
                };
                // Straight down, and spreading a little.
                let mut v = (up(0) * 0.6 + (up(-1) + up(1)) * 0.2) * if solid { 0.6 } else { 0.985 };
                if y == 0 && wy >= road {
                    // The street's off the top of the screen: look up from here.
                    v = if (road..wy).step_by(6).any(|yy| kind(g.world.get(wx, yy)) == Kind::Solid) { 0.0 } else { 0.8 };
                }
                if wy < road {
                    // The street itself, and what's on it: as light as the day is.
                    v = 1.0;
                }
                self.sun[row + x] = v;
            }
        }
        for (i, v) in self.sun.iter_mut().enumerate() {
            let wy = oy + (i / lw) as i32 * 4 + 2;
            // The buried earth keeps a little of its colour near the surface, so it reads as earth.
            let shallow = (1.0 - (wy - road) as f32 / 46.0).clamp(0.0, 1.0) * 0.2;
            *v = v.max(GLOOM + shallow);
        }
        true
    }

    /// A lamp under the street: on whatever the hour. Strips are cold and one in eight has a
    /// fault; bulkheads and candles are small and warm.
    pub(super) fn tube_light(&mut self, g: &Game, at: Vec2, s: Vec2, t: f32) {
        if !g.lamp_lit(at) {
            return;
        }
        let id = hash2(at.x as i32, at.y as i32, 4);
        let kind = g.world.plan.zone_at(at.x).map(|z| z.kind);
        let mut k = (1.0 - g.dark).max(0.0);
        let tick = (t * 14.0) as i32;
        if at.y > g.ground() - 30.0 {
            // Candles.
            k = 0.7 + 0.2 * ((t * 7.0 + at.x).sin() * (t * 3.1).cos());
            self.add_light(s.x, s.y, 0xffa850, 520.0 * k, 60.0);
            return;
        }
        let faulty = id % 8 == 0 || kind == Some(ZoneK::Ghost);
        if faulty && (hash2(tick, at.x as i32, 6) % 5 == 0 || hash2(tick / 9, at.x as i32, 7) % 4 == 0) {
            k *= 0.12;
        }
        if matches!(kind, Some(ZoneK::Tunnel | ZoneK::Flood)) {
            self.add_light(s.x, s.y + 4.0, 0xffc070, 640.0 * k, 46.0);
            self.add_light(s.x, s.y + 44.0, 0xffb060, 640.0 * k, 92.0);
            return;
        }
        let col = if kind == Some(ZoneK::Depot) { 0xffe4b8 } else { 0xe4f0e8 };
        self.add_light(s.x, s.y + 8.0, col, 460.0 * k, 52.0);
        self.add_light(s.x, s.y + 58.0, col, 720.0 * k, 92.0);
    }

    pub(super) fn draw_deep(&mut self, g: &Game, t: f32, front: bool) {
        let p = &g.world.plan;
        if p.mural.is_empty() {
            return;
        }
        if front {
            self.search_beams(g, t);
            return;
        }
        let (ox, oy) = (self.c.ox, self.c.oy);
        let near = |x: f32, r: f32| (x - ox as f32) > -r && (x - ox as f32) < VIEW_W as f32 + r;
        for b in p.boards.iter().filter(|b| near(b.at.0 as f32, 80.0)) {
            if g.world.get(b.at.0, b.at.1 + 2) != b.mat {
                continue;
            }
            if b.live {
                self.c.rect(b.at.0 - 38 - ox, b.at.1 - 2 - oy, 76, 17, 0x0c0b0a);
                for (k, l) in board_text(g).iter().enumerate() {
                    let y = b.at.1 + k as i32 * 8 - oy;
                    self.c.text(b.at.0 - 34 - ox, y, l, b.col, 1, false);
                    for q in 0..34 {
                        self.c.mark_emit(b.at.0 - 34 - ox + q * 2, y + 2);
                    }
                }
            } else {
                self.c.text(b.at.0 - Canvas::text_w(&b.text, 1) / 2 - ox, b.at.1 - oy, &b.text, b.col, 1, false);
            }
        }
        // Cell doors, in the wall behind the landing.
        for d in p.cells.iter().filter(|d| near(d.at.x, 20.0)) {
            let (x, y) = (d.at.x as i32, d.at.y as i32);
            if y - oy < 0 || y - 40 - oy > VIEW_H || g.world.inb(x + 6, y - 14) && g.world.bg[g.world.idx(x + 6, y - 14)] != MURAL {
                continue;
            }
            let (sx, sy) = (x - ox, y - oy);
            // The doorway: dark, a bunk in it, and the door rolled across as far as it is.
            self.c.rect(sx - 1, sy - 32, 16, 31, 0x2c2e32);
            self.c.rect(sx, sy - 31, 14, 30, 0x0e0d10);
            self.c.rect(sx + 1, sy - 9, 10, 2, 0x4a4438);
            self.c.rect(sx + 1, sy - 11, 8, 2, 0x6a6a5a);
            let slide = (d.open * 12.0) as i32;
            let dent = d.hp < 33.0;
            for xx in 0..14 - slide {
                for yy in 0..30 {
                    let u = xx + slide;
                    let hatch = yy > 5 && yy < 9 && u > 4 && u < 10;
                    let rivet = (u == 1 || u == 12) && yy % 6 == 2;
                    let mut c = if hatch { 0x15161a } else if rivet { 0xa0a8b0 } else if yy == 0 || u == 0 { 0x8a94a0 } else { 0x66717e };
                    if dent && hash2(u / 3, yy / 4, x as u32) % 3 == 0 {
                        c = mul(c, 0.6);
                    }
                    if yy > 15 && yy < 18 && u > 2 && u < 11 {
                        c = 0x3c444e;
                    }
                    self.c.put(sx + xx, sy - 31 + yy, c);
                }
            }
            // Somebody's hands on the hatch, if there's somebody.
            if d.occupied && d.open <= 0.0 {
                let look = ((t * 0.6 + x as f32).sin() * 3.0) as i32;
                self.c.rect(sx + 6 + look.clamp(-1, 2), sy - 25, 2, 2, 0xc89a78);
            }
        }
        for b in p.boxes.iter().filter(|b| near(b.at.x, 20.0)) {
            let s = self.c.to_screen(b.at);
            let (x, y) = (s.x as i32, s.y as i32);
            self.c.rect(x - 7, y - 8, 14, 16, 0x16161a);
            self.c.rect(x - 6, y - 7, 12, 14, if b.broken { 0x3a1a1a } else { 0xa81c20 });
            self.c.rect(x - 5, y - 6, 10, 1, if b.broken { 0x4a2a2a } else { 0xe05050 });
            self.c.rect(x - 2, y + 1, 4, 4, 0xd8d0b0);
            // Conduit, up to the landing above.
            self.c.rect(x - 1, y - 16, 2, 8, 0x3a3c40);
            let on = b.broken && (t * 9.0).sin() > 0.3 || !b.broken && (t * 2.4).sin() > -0.2;
            if on {
                let col = if b.broken { 0x80c8ff } else { 0x40ff60 };
                self.c.rect(x - 1, y - 4, 3, 2, col);
                self.c.mark_emit(x, y - 4);
                self.add_light(s.x, s.y - 4.0, col, 170.0, 24.0);
            }
            if !b.broken {
                // A little warm light on it at any hour: it's meant to be found.
                self.add_light(s.x, s.y, 0xff5040, 150.0, 26.0);
            }
        }
    }

    /// The searchlights: a cone of lit air down to whatever stops it.
    fn search_beams(&mut self, g: &Game, t: f32) {
        for l in g.world.plan.lights.iter() {
            if (l.at.x - g.cam.x).abs() > 760.0 || !g.searching(l) {
                continue;
            }
            let d = Vec2::from_angle(l.ang);
            let side = vec2(-d.y, d.x);
            let hot = l.seen > 0.25;
            let col = if hot { 0xffd8c0 } else { 0xf4f0d8 };
            let day = super::look(g.hour).ambient;
            let a = (1.15 - day).max(0.12) * 0.34;
            let mut end = 500.0;
            let mut k = 14.0;
            while k < 500.0 {
                let p = l.at + d * k;
                if g.world.walk_blocked(p.x as i32, p.y as i32) {
                    end = k;
                    break;
                }
                k += 3.0;
            }
            let mut k = 6.0;
            while k < end {
                let half = 2.0 + k * 0.075;
                let c = self.c.to_screen(l.at + d * k);
                let fade = 1.0 - k / 620.0;
                let n = half.ceil() as i32;
                for q in -n..=n {
                    let e = 1.0 - (q as f32 / half).abs().powi(2);
                    if e <= 0.0 {
                        continue;
                    }
                    let p = c + side * q as f32;
                    // Motes in it.
                    let mote = 0.85 + 0.3 * ((p.x * 0.31 + t * 2.0).sin() * (p.y * 0.23 - t).cos());
                    self.c.glow(p.x as i32, p.y as i32, col, a * e * fade * mote);
                }
                k += 1.0;
            }
            // Where it lands.
            let s = self.c.to_screen(l.at + d * (end - 6.0));
            let r = 14.0 + end * 0.085;
            self.add_light(s.x, s.y, col, 900.0, r);
            self.add_light(s.x, s.y, col, 700.0, r * 1.7);
            let h = self.c.to_screen(l.at);
            self.c.blend_disc(l.at, 4.0, 0xffffff, 0.9);
            self.add_light(h.x, h.y, col, 260.0, 30.0);
        }
    }
}

/// Uniforms: the number on an inmate's chest, an officer's tie and epaulettes, what they're
/// swinging, a riot shield.
pub fn kit(c: &mut Canvas, p: &Person) {
    let b = &p.body;
    let f = p.facing;
    match p.kit {
        1 if !b.cut[2] => {
            let m = b.p[CHEST].lerp(b.p[PELVIS], 0.2);
            let s = c.to_screen(m);
            for k in 0..3 {
                c.put(s.x as i32 - 1 + k, s.y as i32, 0xe8e0d0);
                c.put(s.x as i32 - 1 + k, s.y as i32 + 1, if (p.id + k as u32) % 2 == 0 { 0x2a2018 } else { 0xe8e0d0 });
            }
        }
        2 if !b.cut[2] => {
            let n = b.p[NECK].lerp(b.p[CHEST], 0.25) + vec2(f * 1.4, 0.0);
            c.capsule(n, n.lerp(b.p[PELVIS] + vec2(f * 1.4, 0.0), 0.5), 0.7, 0.8, 0x14161c, None);
            let s = c.to_screen(b.p[NECK] + vec2(-f * 1.4, 1.2));
            c.put(s.x as i32, s.y as i32, 0x14161c);
            c.put(s.x as i32 + 1, s.y as i32, 0x14161c);
        }
        3 if p.standing() && p.act != Act::Surrender => {
            // Clear plastic, scratched, with something written on it.
            let at = b.p[LHAND] + vec2(f * 3.0, 1.0);
            let s = c.to_screen(at);
            for dy in -11..=10 {
                for dx in -1..=1 {
                    c.blend(s.x as i32 + dx, s.y as i32 + dy, if dx == 0 { 0xa8c0cc } else { 0x708894 }, 0.62);
                }
            }
            for dx in -1..=1 {
                c.put(s.x as i32 + dx, s.y as i32 - 2, 0x14182a);
            }
        }
        _ => {}
    }
    // Batons out.
    if matches!(p.kit, 2 | 3) && p.standing() && p.fight.is_some() && !b.cut[9] && !b.cut[10] {
        let hand = b.p[RHAND];
        let d = (hand - b.p[RELB]).normalize_or(vec2(f, 0.0));
        c.capsule(hand - d * 2.0, hand + d * 9.0, 0.9, 0.8, 0x101014, Some(0x4a4c54));
    } else if p.kit == 1 && p.id % 5 == 0 && p.standing() && p.fight.is_some() {
        let hand = b.p[RHAND];
        let d = (hand - b.p[RELB]).normalize_or(vec2(f, 0.0));
        c.capsule(hand, hand + d * 4.0, 0.6, 0.4, 0xc8d0d8, None);
    }
}
