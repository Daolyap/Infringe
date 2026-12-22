//! Drawing for `sim/land.rs`: rotors, wires, ropes, the words on signs, the bog's skin.

use super::draw::*;
use super::{Frame, Look};
use crate::sim::game::Game;
use crate::sim::land::{Board, Rotor};
use crate::sim::mat::*;
use macroquad::math::{vec2, Vec2};

impl Frame {
    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_land(&mut self, g: &Game, l: &Look, t: f32, front: bool) {
        let ld = &g.land;
        if !ld.on {
            return;
        }
        let cam = g.cam.x;
        let near = |x: f32, pad: f32| (x - cam).abs() < 330.0 + pad;
        if front {
            for r in ld.rotors.iter().filter(|r| !r.up && near(r.hub.x, r.len)) {
                self.rotor(r, l);
            }
            for b in ld.blades.iter().filter(|b| near(b.pos.x, b.len)) {
                let (p, q) = b.ends();
                self.c.capsule(p, q, 2.6, 0.9, 0xc4c8cc, Some(0x8a9098));
            }
            self.ropes(g);
            self.bog(g, l, t);
            return;
        }
        self.wires(g, t);
        for r in ld.rotors.iter().filter(|r| r.up && near(r.hub.x, r.len)) {
            self.rotor(r, l);
            // The red light on top, so nothing flies into it by accident.
            if l.night > 0.2 && (t * 0.8 + r.hub.x).sin() > 0.3 {
                let s = self.c.to_screen(r.hub - vec2(0.0, 6.0));
                self.c.glow(s.x as i32, s.y as i32, 0xff3020, 1.0);
                self.add_light(s.x, s.y, 0xff3020, 160.0, 18.0);
            }
        }
        self.signs(g, l);
    }

    fn rotor(&mut self, r: &Rotor, _l: &Look) {
        for k in 0..3 {
            if !r.blades[k] {
                continue;
            }
            let tip = r.tip(k);
            let d = (tip - r.hub).normalize_or_zero();
            let side = d.perp();
            self.c.capsule(r.hub + d * 3.0, r.hub + d * r.len * 0.35, 1.6, 2.9, 0xc8ccd0, Some(0x8a9098));
            self.c.capsule(r.hub + d * r.len * 0.35, tip, 2.7, 0.8, 0xd6dade, Some(0x949aa2));
            self.c.line(r.hub + d * r.len * 0.86 + side, tip, 0xb03028, 0.9);
        }
        self.c.disc(r.hub, 4.5, 0x9aa0a8);
        self.c.disc(r.hub - vec2(1.0, 1.0), 2.6, 0xd8dce0);
    }

    fn wires(&mut self, g: &Game, t: f32) {
        let ps = &g.land.pylons;
        for (a, b) in ps.iter().zip(ps.iter().skip(1)) {
            if !a.up || !b.up || b.top.x < g.cam.x - 340.0 || a.top.x > g.cam.x + 340.0 {
                continue;
            }
            let long = b.top.x - a.top.x;
            for (dy, half) in [(36.0, 25.0), (18.0, 31.0), (2.0, 21.0)] {
                for s in [-1.0f32, 1.0] {
                    let (p, q) = (a.top + vec2(s * half, dy + 4.0), b.top + vec2(s * half, dy + 4.0));
                    let sag = (long * 0.05).min(26.0) + (t * 0.9 + a.top.x + s).sin() * 0.7;
                    let x0 = (p.x.max(g.cam.x - 330.0)) as i32;
                    let x1 = (q.x.min(g.cam.x + 330.0)) as i32;
                    for x in x0..x1 {
                        let u = (x as f32 - p.x) / (q.x - p.x);
                        let y = p.y + (q.y - p.y) * u + sag * 4.0 * u * (1.0 - u);
                        self.c.wblend(x as f32, y, 0x1c2024, if s < 0.0 { 0.35 } else { 0.62 });
                    }
                }
            }
        }
        for (from, at, life) in g.land.live_wires.iter() {
            if (at.x - g.cam.x).abs() > 700.0 {
                continue;
            }
            let mut last = *from;
            for k in 1..=24 {
                let u = k as f32 / 24.0;
                // Down from the arm in a curve, then along the ground.
                let p = vec2(from.x + (at.x - from.x) * u, from.y + (at.y - from.y) * (1.0 - (1.0 - u) * (1.0 - u)));
                self.c.line(last, p, 0x1c2024, 0.8);
                last = p;
            }
            if *life > 0.0 && (t * 37.0).sin() > -0.2 {
                let s = self.c.to_screen(*at);
                self.c.glow(s.x as i32, s.y as i32 - 1, 0xc0f0ff, 1.0);
                self.add_light(s.x, s.y - 2.0, 0x90d0ff, 420.0, 50.0);
            }
        }
    }

    fn ropes(&mut self, g: &Game) {
        for p in g.people.list.iter() {
            let Some(to) = p.rope else { continue };
            let deck = g.world.road_at(p.x);
            let hands = p.y - 26.0;
            self.c.line(vec2(p.x + 1.0, deck - 9.0), vec2(p.x + 1.0, hands), 0x2a2620, 0.95);
            if to < p.y {
                self.c.line(vec2(p.x + 1.0, hands), vec2(p.x + 1.0, p.y + 12.0), 0x2a2620, 0.6);
            }
        }
    }

    /// Peat water in front of whoever's in it, up to its surface.
    fn bog(&mut self, g: &Game, l: &Look, t: f32) {
        let day = 1.0 - 0.7 * l.night;
        for (x0, x1, top) in g.land.bogs.iter() {
            let (a, b) = ((*x0).max(g.cam.x - 330.0) as i32, (*x1).min(g.cam.x + 330.0) as i32);
            for x in a..b {
                let bed = g.world.land_at(x as f32) as i32;
                for y in *top as i32..bed {
                    if g.world.get(x, y) != WATER {
                        continue;
                    }
                    let d = y - *top as i32;
                    let slick = ((x as f32 * 0.21 + t * 0.7).sin() + (x as f32 * 0.057 - t * 0.3).sin()) * 0.5;
                    let col = if d == 0 { mix(0x4a4a34, 0x9aa89a, (0.3 + 0.3 * slick) * day) } else { 0x26200f };
                    self.c.wblend(x as f32, y as f32, col, if d == 0 { 0.9 } else { 0.82 });
                }
            }
        }
    }

    fn signs(&mut self, g: &Game, l: &Look) {
        for s in g.land.signs.iter() {
            if (s.x + s.w) as f32 <= g.cam.x - 330.0 || s.x as f32 > g.cam.x + 330.0 {
                continue;
            }
            let left = (0..12).filter(|k| g.world.get(s.x + 3 + k % 6 * (s.w - 6) / 6, s.y + 3 + k / 6 * (s.h - 6)) == SHEET).count();
            let (face, ink) = match s.board {
                Board::Motorway => (0x1c4c9c, 0xf2f4f0),
                Board::Local => (0xe6e4da, 0x1c1c20),
                Board::Works => (0xd8b020, 0x1c1a14),
            };
            for y in 0..s.h {
                for x in 0..s.w {
                    if g.world.get(s.x + x, s.y + y) == SHEET {
                        let rim = x == 1 || y == 1 || x == s.w - 2 || y == s.h - 2;
                        let c = if rim && x > 0 && y > 0 && x < s.w - 1 && y < s.h - 1 { ink } else { face };
                        self.c.wput((s.x + x) as f32, (s.y + y) as f32, c);
                    }
                }
            }
            if left < 9 {
                continue;
            }
            let news = !s.alt.is_empty() && g.heat.stars >= 2;
            let lines = if news { &s.alt } else { &s.lines };
            let (ox, oy) = (self.c.ox, self.c.oy);
            for (k, line) in lines.iter().enumerate() {
                let x = s.x + (s.w - Canvas::text_w(line, 1)) / 2;
                self.c.text(x - ox, s.y + 4 + k as i32 * 8 - oy, line, if news { 0xffc040 } else { ink }, 1, false);
            }
            if l.night > 0.15 {
                let c = self.c.to_screen(Vec2::new((s.x + s.w / 2) as f32, (s.y + s.h / 2) as f32));
                self.add_light(c.x, c.y, 0xe0e8ff, 240.0 * l.night, s.w as f32 * 0.6);
            }
        }
    }
}
