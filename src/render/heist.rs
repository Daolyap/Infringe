//! Drawing for `sim/heist.rs`: the cases and what's in them, the ship waiting over the street,
//! marked people, the opportunities, and what grows on ground that's already ours.

use super::draw::*;
use super::flesh::noise;
use super::{facade_shut, figs, Frame};
use crate::rng::hash2;
use crate::sim::game::Game;
use crate::sim::heist::{Case, ExtraK, SHIP_UP};
use crate::sim::mat::{kind, Kind, POST};
use crate::sim::world::F_OPEN;
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

const ORANGE: u32 = 0xe8791c;
const GLOW: u32 = 0x40e0c8;

/// A piece of one of us, floating. `at` its middle, in the world.
fn specimen(c: &mut Canvas, at: Vec2, look: u8, t: f32) {
    let v = |x: f32, y: f32| at + vec2(x, y);
    let beat = (t * 2.2).sin();
    match look {
        // An eye on its nerve.
        0 => {
            c.capsule(v(-1.0, 1.0), v(-2.0 + beat, 7.0), 0.9, 0.5, 0xc05058, None);
            c.disc(at, 3.4, 0xf0ead8);
            c.disc(v(0.9, 0.0), 1.8, 0x18a890);
            c.disc(v(1.2, 0.0), 0.8, 0x04181c);
        }
        // A hand, still trying the glass.
        1 => {
            c.capsule(v(0.0, 6.0), v(0.0, 1.0), 1.7, 2.4, 0x2a3a42, Some(0x6a8a92));
            for k in 0..4 {
                let x = -2.6 + 1.8 * k as f32;
                let up = if (t * 2.0) as i32 % 4 == k { 1.4 } else { 0.0 };
                c.capsule(v(x, 0.0), v(x * 1.3, -5.0 - up), 0.8, 0.5, 0x34464e, Some(0x6a8a92));
            }
        }
        // A heart with opinions.
        2 => {
            let s = 1.0 + beat * 0.12;
            c.capsule(v(-1.4, -1.5), v(0.5, 4.0), 3.0 * s, 1.2, 0xa02028, Some(0xff9080));
            c.capsule(v(1.9, -1.5), v(0.5, 4.0), 2.7 * s, 1.2, 0x8a1822, Some(0xff9080));
            c.capsule(v(0.5, -4.0), v(2.0, -7.0), 0.9, 0.7, 0xc05050, None);
        }
        // A brain and as much of the spine as they could get.
        3 => {
            c.disc(v(-1.4, -4.0), 2.7, 0xb87880);
            c.disc(v(1.6, -4.2), 2.5, 0xa06870);
            for k in 0..6 {
                c.disc(v((t * 1.6 + k as f32 * 0.7).sin() * 0.9, -1.0 + k as f32 * 1.7), 1.0, if k % 2 == 0 { 0xd8d0b8 } else { 0x9a9280 });
            }
        }
        // A jaw.
        4 => {
            let g = 1.0 + beat.max(0.0) * 1.5;
            c.capsule(v(-3.0, -2.0 - g), v(3.0, -2.0 - g), 1.3, 1.3, 0x34464e, Some(0x6a8a92));
            c.capsule(v(-3.0, 2.0 + g), v(3.0, 2.0 + g), 1.3, 1.3, 0x2a3a42, Some(0x6a8a92));
            for k in 0..4 {
                let x = -2.4 + 1.6 * k as f32;
                c.capsule(v(x, -1.0 - g), v(x, 0.4 - g), 0.6, 0.3, 0xf4f0e0, None);
                c.capsule(v(x + 0.8, 1.0 + g), v(x + 0.8, -0.4 + g), 0.6, 0.3, 0xf4f0e0, None);
            }
        }
        // Something with no name yet, coiled up.
        _ => {
            for k in 0..22 {
                let a = k as f32 * 0.42 + t * 0.7;
                c.disc(at + Vec2::from_angle(a) * (4.8 - k as f32 * 0.19), 1.3, mix(0x284048, 0x9affe8, k as f32 / 22.0));
            }
        }
    }
}

fn case(f: &mut Frame, k: &Case, t: f32) {
    let c = &mut f.c;
    let s = c.to_screen(k.pos);
    let (x, y) = (s.x as i32, s.y as i32);
    // The plinth: DECON orange and black, and a lock that doesn't matter.
    for dy in 0..5 {
        for dx in -7..=7i32 {
            let stripe = (dx + dy).rem_euclid(6) < 3;
            c.put(x + dx, y - 1 - dy, if dy == 4 { 0x8a8e94 } else if dy == 0 { 0x16181c } else if stripe { ORANGE } else { 0x1c1e22 });
        }
    }
    if k.taken {
        // Emptied: a broken rim, and the wet down the front.
        for dx in -6..=6i32 {
            let h = (hash2(dx, 3, k.look as u32) % 7) as i32;
            for dy in 0..h {
                c.blend(x + dx, y - 6 - dy, 0xb8e8e0, if dy == h - 1 { 0.9 } else { 0.35 });
            }
            if hash2(dx, 9, 4) % 3 == 0 {
                for dy in 0..3 {
                    c.blend(x + dx, y - 5 + dy, GLOW, 0.5);
                }
            }
        }
        return;
    }
    for dy in 5..22 {
        for dx in -6..=6i32 {
            let edge = dx.abs() == 6;
            let deep = 0.75 + 0.25 * ((dy as f32 * 0.5 + t * 2.0).sin());
            let col = if edge { 0x9ad8cc } else { mul(0x0f5a52, deep) };
            c.blend(x + dx, y - 1 - dy, col, if edge { 0.9 } else { 0.82 });
        }
    }
    for b in 0..3 {
        let up = (t * 9.0 + b as f32 * 6.0) % 16.0;
        c.blend(x - 4 + b * 4, y - 6 - up as i32, 0xd8fff4, 0.7);
    }
    specimen(c, k.pos - vec2(0.0, 13.0 + (t * 1.1 + k.look as f32).sin()), k.look, t);
    for dy in 8..18 {
        c.blend(x - 4, y - 1 - dy, 0xffffff, 0.35);
    }
    c.rect(x - 7, y - 25, 15, 3, 0x2a2c32);
    c.rect(x - 7, y - 25, 15, 1, 0x9a9ea6);
    let on = (t * 2.0).fract() < 0.5;
    c.put(x + 5, y - 24, if on { 0xff4030 } else { 0x501010 });
    c.mark_emit(x + 5, y - 24);
    for dy in 8..20 {
        c.mark_emit(x - 3 + dy % 7, y - 1 - dy);
    }
    f.add_light(s.x, s.y - 12.0, GLOW, 210.0, 34.0);
}

/// Seen through the wall, once you know it's there.
fn ghost(c: &mut Canvas, k: &Case, t: f32) {
    let s = c.to_screen(k.pos);
    let (x, y) = (s.x as i32, s.y as i32);
    let a = 0.45 + 0.25 * (t * 3.0).sin();
    for dy in 0..24 {
        for dx in -6..=6i32 {
            let edge = dx.abs() == 6 || dy == 0 || dy == 23;
            if edge || (dx + dy + (t * 6.0) as i32).rem_euclid(5) == 0 {
                c.blend(x + dx, y - 1 - dy, GLOW, if edge { a } else { a * 0.5 });
            }
        }
    }
}

impl Frame {
    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_ops(&mut self, g: &Game, t: f32, front: bool) {
        let o = &g.ops;
        if o.infested {
            self.growth(g, t, front);
        }
        if !front {
            for k in o.cases.iter().filter(|k| (k.pos.x - g.cam.x).abs() < 360.0) {
                let b = g.world.buildings.iter().find(|b| k.pos.x > b.x0 as f32 && k.pos.x < b.x1 as f32 && k.pos.y > b.top as f32 && k.pos.y <= b.ground as f32 + 1.0);
                let open = g.world.inb(k.pos.x as i32, k.pos.y as i32 - 10) && g.world.flags[g.world.idx(k.pos.x as i32, k.pos.y as i32 - 10)] & F_OPEN != 0;
                let shut = b.map(|b| facade_shut(g, b) > 0.4 && !open).unwrap_or(false);
                if !shut {
                    case(self, k, t);
                } else if k.cased && !k.taken {
                    ghost(&mut self.c, k, t);
                }
            }
            for e in o.extras.iter().filter(|e| (e.at.x - g.cam.x).abs() < 480.0) {
                match e.k {
                    ExtraK::House if !e.done => {
                        // Their tape, all along the front of it.
                        let b = &g.world.buildings[e.i];
                        for (row, y0) in [(0, b.ground - 15), (1, b.ground - b.storey_h - 9)] {
                            for x in b.x0..=b.x1 {
                                let sag = (((x - b.x0) as f32 * 0.09).sin() * 1.6) as i32;
                                for dy in 0..4 {
                                    let y = y0 + sag + dy;
                                    if g.world.inb(x, y) && g.world.bg[g.world.idx(x, y)] != 0 {
                                        let col = if (x + dy + row * 3).rem_euclid(12) < 7 { ORANGE } else { 0xf0e8d8 };
                                        self.c.put(x - self.c.ox, y - self.c.oy, if dy == 3 { mul(col, 0.7) } else { col });
                                    }
                                }
                            }
                        }
                    }
                    ExtraK::Post if !e.done => {
                        let s = self.c.to_screen(e.at - vec2(0.0, 37.0));
                        let (x, y) = (s.x as i32, s.y as i32);
                        if g.world.get(e.at.x as i32, e.at.y as i32 - 36) == POST {
                            for dy in -3..=4i32 {
                                for dx in -4..=4i32 {
                                    self.c.put(x + dx, y + dy, if (dx + dy).rem_euclid(5) < 3 { ORANGE } else { 0x22242a });
                                }
                            }
                            self.c.disc(e.at - vec2(0.0, 44.0), 2.4, 0xc8ccd2);
                            let on = (t * 1.6).fract() < 0.3;
                            self.c.put(x, y - 7, if on { 0xff4030 } else { 0x601818 });
                            self.c.mark_emit(x, y - 7);
                            // Listening.
                            let r = (t * 0.8).fract();
                            for k in 0..28 {
                                let q = Vec2::from_angle(k as f32 * 0.2244) * (4.0 + r * 34.0);
                                self.c.blend(x + q.x as i32, y - 7 + q.y as i32, 0xff9050, 0.5 * (1.0 - r));
                            }
                        }
                    }
                    _ => {}
                }
            }
            if let Some(h) = o.heist.as_ref().filter(|h| !h.lost && !h.away) {
                // Where it'll be: a ring on the ground nobody else notices.
                let s = self.c.to_screen(h.ship);
                let k = 0.5 + 0.5 * (t * 2.0).sin();
                for dx in -44..=44i32 {
                    let e = 1.0 - (dx as f32 / 44.0).abs();
                    self.c.blend(s.x as i32 + dx, s.y as i32 - 1, GLOW, 0.25 + 0.45 * k * e);
                    if (dx + (t * 12.0) as i32).rem_euclid(11) == 0 {
                        self.c.blend(s.x as i32 + dx, s.y as i32 - 2 - ((t * 7.0) as i32 + dx.abs()) % 6, GLOW, 0.8);
                    }
                }
                self.add_light(s.x, s.y - 4.0, GLOW, 110.0 + 60.0 * k, 40.0);
            }
            return;
        }
        for m in o.marks.iter().filter(|m| !m.done) {
            let p = &g.people.list[m.i];
            let s = self.c.to_screen(p.head());
            if p.gone || (s.x - VIEW_W as f32 * 0.5).abs() > VIEW_W as f32 * 0.5 {
                continue;
            }
            let (x, y) = (s.x as i32, s.y as i32 - 11 + ((t * 4.0).sin() * 1.5) as i32);
            let run = m.running > 0.0 && (t * 8.0).fract() < 0.5;
            for d in 0..4 {
                for dx in -(3 - d)..=(3 - d) {
                    self.c.put(x + dx, y + d, if run { 0xffffff } else { 0xff7a28 });
                    self.c.mark_emit(x + dx, y + d);
                }
            }
        }
        if let Some(h) = o.heist.as_ref().filter(|h| h.left.is_some() && !h.away) {
            // Waiting, in plain sight, with the door open.
            let at = h.ship - vec2(0.0, SHIP_UP + (t * 1.4).sin() * 3.0);
            if (at.x - g.cam.x).abs() < 420.0 {
                figs::beam(&mut self.c, at + vec2(0.0, 13.0), h.ship, t, if h.got >= h.need { 0.7 } else { 0.25 });
                figs::craft(&mut self.c, at, -1.0, 0.0, t, 0.0, 0.1);
                let s = self.c.to_screen(at);
                self.add_light(s.x, s.y + 14.0, GLOW, 260.0, 46.0);
            }
        }
    }

    /// What grows once a district is ours: a skin over the road, vines up the fronts, sacs on the
    /// lamp posts, and things on the air.
    fn growth(&mut self, g: &Game, t: f32, front: bool) {
        let (ox, oy) = (self.c.ox, self.c.oy);
        let gy = g.world.ground_y;
        let breathe = 1.0 + 0.12 * (t * 1.7).sin();
        if !front {
            // The light's wrong here.
            for p in self.c.px.iter_mut() {
                *p = (*p & 0xffffff) - ((*p >> 3) & 0x1f1f1f) + 0x050c0a;
            }
            // Up the fronts, wherever there's still a front.
            for b in g.world.buildings.iter().filter(|b| b.x1 > ox && b.x0 < ox + VIEW_W) {
                let body = b.ground - b.storeys as i32 * b.storey_h;
                for k in 0..7 {
                    let mut x = b.x0 as f32 + (hash2(b.x0, k, 5) % (b.x1 - b.x0).max(1) as u32) as f32;
                    let tall = (b.ground - body) as f32 * (0.35 + 0.6 * (hash2(b.x0, k, 6) % 100) as f32 / 100.0);
                    let mut y = b.ground as f32;
                    while b.ground as f32 - y < tall {
                        let up = (b.ground as f32 - y) / tall;
                        x += (noise(y * 0.06, k as f32 * 7.0 + b.x0 as f32, 12) - 0.5) * 2.0;
                        y -= 1.0;
                        let (ix, iy) = (x as i32, y as i32);
                        if ix < b.x0 || ix > b.x1 || iy < oy || iy >= oy + VIEW_H || !g.world.inb(ix, iy) || g.world.bg[g.world.idx(ix, iy)] == 0 && kind(g.world.get(ix, iy)) != Kind::Solid {
                            continue;
                        }
                        let fat = 1 + ((1.0 - up) * 3.4) as i32;
                        for dx in 0..=fat {
                            self.c.put(ix + dx - ox, iy - oy, if dx == 0 { 0xa04a4c } else { 0x5a1c26 });
                        }
                        // Buds.
                        if hash2(iy, k, b.x0 as u32) % 19 == 0 {
                            let lit = 0.5 + 0.5 * (t * 2.0 + iy as f32 * 0.2 + k as f32).sin();
                            for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                                self.c.put(ix + dx - ox, iy + dy - oy, mix(0x7a2a34, GLOW, if dx == 0 && dy == 0 { 0.4 + 0.6 * lit } else { 0.35 * lit }));
                            }
                            self.c.mark_emit(ix - ox, iy - oy);
                        }
                    }
                }
            }
            for l in g.lamps.iter().filter(|l| (l.x - g.cam.x).abs() < 340.0) {
                if g.world.get(l.x as i32, l.y as i32) == 0 {
                    continue;
                }
                let sway = (t * 1.1 + l.x).sin() * 1.5;
                let at = *l + vec2(sway, 9.0);
                self.c.capsule(*l, at, 0.8, 1.2, 0x6a2a30, None);
                self.c.capsule(at, at + vec2(0.0, 3.0), 3.2 * breathe, 4.0 * breathe, 0x6e2630, Some(0xd87a70));
                let s = self.c.to_screen(at + vec2(0.0, 3.0));
                self.c.glow(s.x as i32, s.y as i32, GLOW, 0.8);
                self.add_light(s.x, s.y, GLOW, 90.0, 22.0);
            }
            return;
        }
        // The road's skin: only where there's road under it.
        for sx in 0..VIEW_W {
            let x = sx + ox;
            let n = noise(x as f32 * 0.035, 1.0, 41);
            let h = ((n - 0.28).max(0.0) * 19.0 * breathe) as i32;
            if h == 0 || !g.world.inb(x, gy) || !g.world.walk_blocked(x, gy) || g.world.walk_blocked(x, gy - 1) {
                continue;
            }
            for d in 0..h {
                let col = if d == h - 1 { 0xb45c56 } else { mix(0x3a0e18, 0x742832, d as f32 / h as f32) };
                self.c.put(sx, gy - 1 - d - oy, col);
            }
            if hash2(x, 2, 7) % 31 == 0 {
                self.c.glow(sx, gy - h - oy, GLOW, 0.5 + 0.5 * (t * 2.4 + x as f32).sin());
            }
        }
        for k in 0..46 {
            let sp = 7.0 + (hash2(k, 1, 3) % 12) as f32;
            let x = ((hash2(k, 2, 3) % 700) as f32 + (t * 0.6 + k as f32).sin() * 14.0 - ox as f32 * 0.8).rem_euclid(VIEW_W as f32);
            let y = ((hash2(k, 4, 3) % 400) as f32 - t * sp).rem_euclid(VIEW_H as f32 * 0.9);
            self.c.glow(x as i32, y as i32, if k % 4 == 0 { 0xd87a70 } else { GLOW }, 0.35 + 0.3 * (t * 2.0 + k as f32).sin());
        }
    }
}
