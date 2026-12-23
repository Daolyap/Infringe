//! Drawing for `sim/conditions.rs`: lying snow, fog, storms, heat, and what the rest of them bring.

use super::draw::*;
use super::{look, Frame};
use crate::rng::hash2;
use crate::sim::conditions::{Drift, Kind};
use crate::sim::game::Game;
use crate::sim::mat;
use crate::sim::people::Act;
use crate::sim::vehicles::{VKind, VState};
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};
use std::rc::Rc;

/// Seamless noise, 256 across and 128 down.
const NW: i32 = 256;
const NH: i32 = 128;

/// Things baked once, and lists kept between frames.
#[derive(Default)]
pub struct Scratch {
    noise: Option<Rc<Vec<u8>>>,
    pub hull: Option<super::support::Hull>,
    /// Pixels of snow laid over the sky this frame: they want lighting like the ground.
    laid: Vec<usize>,
    veil: Vec<u8>,
    turn: i32,
}

impl Scratch {
    pub fn noise(&mut self) -> Rc<Vec<u8>> {
        self.noise
            .get_or_insert_with(|| {
                let v = |x: f32, y: f32, p: i32, q: i32, seed: u32| {
                    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
                    let s = |a: f32| a * a * (3.0 - 2.0 * a);
                    let (fx, fy) = (s(x - xi as f32), s(y - yi as f32));
                    let h = |i: i32, j: i32| (hash2(i.rem_euclid(p), j.rem_euclid(q), seed) % 1024) as f32 / 1023.0;
                    let a = h(xi, yi) + (h(xi + 1, yi) - h(xi, yi)) * fx;
                    let b = h(xi, yi + 1) + (h(xi + 1, yi + 1) - h(xi, yi + 1)) * fx;
                    a + (b - a) * fy
                };
                Rc::new(
                    (0..NW * NH)
                        .map(|i| {
                            let (x, y) = ((i % NW) as f32, (i / NW) as f32);
                            let n = v(x / 64.0, y / 32.0, 4, 4, 11) * 0.5 + v(x / 32.0, y / 16.0, 8, 8, 12) * 0.28 + v(x / 16.0, y / 8.0, 16, 16, 13) * 0.22;
                            (n * 255.0) as u8
                        })
                        .collect(),
                )
            })
            .clone()
    }
}

#[inline]
pub fn at(tile: &[u8], x: i32, y: i32) -> u8 {
    tile[((y & (NH - 1)) * NW + (x & (NW - 1))) as usize]
}

/// Mix in whole numbers: `a` is 0..=256.
#[inline]
fn mixi(p: u32, q: u32, a: u32) -> u32 {
    let rb = ((p & 0xff00ff) * (256 - a) + (q & 0xff00ff) * a) >> 8 & 0xff00ff;
    let g = ((p & 0x00ff00) * (256 - a) + (q & 0x00ff00) * a) >> 8 & 0x00ff00;
    rb | g
}

/// How grey the weather makes the sky (0-1), as rain does.
pub fn gloom(g: &Game) -> f32 {
    if g.condition(Kind::Fog) || g.condition(Kind::Storm) {
        1.0
    } else if g.condition(Kind::Snow) {
        0.75
    } else {
        0.0
    }
}

impl Frame {
    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_conditions(&mut self, g: &Game, t: f32, front: bool) {
        self.scratch.laid.clear();
        if g.conditions.list.is_empty() {
            return;
        }
        let has = |k| g.condition(k);
        if !front {
            if has(Kind::Heatwave) {
                self.shimmer(g, t);
            }
            if has(Kind::Snow) {
                self.snow(g, false);
            }
            if has(Kind::Hunted) {
                self.scans(g, t);
            }
            return;
        }
        if has(Kind::Snow) {
            self.snow(g, true);
        }
        if has(Kind::Curfew) {
            // Patrol cars parked with their lights going, and no siren.
            for v in g.vehicles.list.iter().filter(|v| v.kind == VKind::Police && v.cruise == 0.0 && !v.exploded && v.state != VState::Held) {
                let q = self.c.to_screen(v.pos - vec2(0.0, v.h + 1.0));
                if q.x < -90.0 || q.x > VIEW_W as f32 + 90.0 {
                    continue;
                }
                let on = ((t * 2.6).fract() < 0.5) as i32;
                for x in 0..4 {
                    self.c.glow(q.x as i32 - 4 + x + on * 5, q.y as i32, 0x4078ff, 1.0);
                }
                self.add_light(q.x + 30.0 * (on as f32 * 2.0 - 1.0), q.y, 0x3060ff, 420.0, 80.0);
            }
        }
        if has(Kind::Viral) {
            for p in g.people.list.iter().filter(|p| p.act == Act::Film && p.standing()) {
                let q = self.c.to_screen(p.body.p[crate::sim::body::RHAND]);
                if q.x < 0.0 || q.x > VIEW_W as f32 {
                    continue;
                }
                self.c.glow(q.x as i32, q.y as i32 - 1, 0xc0dcff, 1.0);
                self.c.glow(q.x as i32, q.y as i32 - 2, 0xc0dcff, 0.8);
                self.add_light(q.x, q.y, 0xa0c8ff, 90.0, 20.0);
                if (t * 2.0 + p.id as f32 * 0.3).fract() < 0.5 {
                    self.c.rect(q.x as i32 - 1, q.y as i32 - 22, 2, 2, 0xff3030);
                    self.c.mark_emit(q.x as i32, q.y as i32 - 22);
                }
            }
        }
        if let Some(at) = g.conditions.jammer {
            self.jammer(at, t);
        }
        if let Some(r) = &g.conditions.riot {
            for m in &r.thrown {
                let a = m.t * 14.0;
                let d = vec2(a.cos(), a.sin());
                if m.petrol {
                    self.c.capsule(m.pos - d * 2.0, m.pos + d * 1.5, 1.4, 0.8, 0x3a6a40, None);
                    for k in 0..5 {
                        let q = self.c.to_screen(m.pos - m.vel * (0.008 * k as f32) + d * 2.0);
                        self.c.glow(q.x as i32, q.y as i32, if k < 2 { 0xffe080 } else { 0xff7020 }, 1.0 - k as f32 * 0.18);
                    }
                    let q = self.c.to_screen(m.pos);
                    self.add_light(q.x, q.y, 0xff9040, 200.0, 30.0);
                } else {
                    self.c.capsule(m.pos - d * 1.6, m.pos + d * 1.6, 1.2, 1.2, 0x9a4a38, None);
                }
            }
        }
        if has(Kind::Storm) {
            self.storm(g, t);
        }
        if has(Kind::Fog) {
            self.fog(g, t);
        }
    }

    /// The snow drawn over the sky, and anything the fog's in front of, wants the ground's light.
    pub(super) fn weather_solid(&mut self, g: &Game, is_sky: &mut [bool], front: bool) {
        for i in self.scratch.laid.drain(..) {
            is_sky[i] = false;
        }
        if front && g.condition(Kind::Fog) {
            is_sky.fill(false);
        }
    }

    // ------------------------------------------------------------- snow

    fn snow(&mut self, g: &Game, front: bool) {
        let c = &g.conditions;
        let (ox, oy) = (self.c.ox, self.c.oy);
        let you = g.player.m.pos;
        let inside = g.world.building_at(you.x).filter(|b| {
            let b = &g.world.buildings[*b];
            you.x > b.x0 as f32 + 2.0 && you.x < b.x1 as f32 - 2.0 && you.y > b.top as f32 - 20.0
        });
        let hole = inside.map(|b| (g.world.buildings[b].x0, g.world.buildings[b].x1));
        for sx in 0..VIEW_W {
            let x = sx + ox;
            if x < 0 || x >= g.world.w {
                continue;
            }
            let i = x as usize;
            let lay = |f: &mut Frame, s: Drift| {
                if s.y < 0 || s.d < 16 {
                    return;
                }
                let deep = (s.d as i32 + 8) / 32;
                let sy = s.y as i32 - oy;
                // In front of the feet it's only the last cell or two: they stand in it.
                let (a, b) = if front { ((-deep + 2).min(-1), 1) } else { (-deep, 2) };
                for y in a..b {
                    let yy = sy + y;
                    if yy < 0 || yy >= VIEW_H {
                        continue;
                    }
                    let wy = s.y as i32 + y;
                    if y < 0 && g.world.get(x, wy) != mat::AIR {
                        continue;
                    }
                    let k = (y + deep) as f32 / (deep + 2) as f32;
                    let grain = hash2(x, wy, 6) % 8;
                    let mut col = if y == -deep { 0xffffff } else { mix(0xf2f7fd, 0xaebfd6, k) };
                    if grain == 0 {
                        col = mix(col, 0x9fb2cc, 0.4);
                    }
                    let st = g.world.stain[g.world.idx(x, s.y as i32)].max(if s.y > 0 { g.world.stain[g.world.idx(x, s.y as i32 + 1)] } else { 0 });
                    if st > 24 {
                        // Bright on the white, soaking down.
                        let a = (st as f32 / 170.0).min(1.0) * if grain < 2 { 0.55 } else { 0.95 };
                        col = mix(col, if st > 150 { 0x8c0610 } else { 0xb81c26 }, a);
                    }
                    let p = (yy * VIEW_W + sx) as usize;
                    f.c.px[p] = col;
                    f.c.emit[p] = 0;
                    if !front {
                        f.scratch.laid.push(p);
                    }
                }
            };
            lay(self, c.snow[i]);
            if hole.map(|(a, b)| x < a || x > b).unwrap_or(true) {
                lay(self, c.street[i]);
            }
        }
        if !front {
            return;
        }
        for v in g.vehicles.list.iter().filter(|v| v.kind == VKind::Car && v.cruise == 0.0 && v.ang == 0.0 && v.state == VState::Stop && v.dmg.shape.worst < 0.3 && !v.exploded && (v.pos.x - g.cam.x).abs() < 380.0) {
            // Parked cars have been there a while: their roofs and bonnets.
            for (a, b, up) in [(-0.23, 0.08, v.h), (0.24, 0.47, v.h * 0.55 + 1.0), (-0.49, -0.37, v.h * 0.57 + 1.0)] {
                for x in (a * v.w) as i32..(b * v.w) as i32 {
                    let q = self.c.to_screen(v.pos + vec2(x as f32 * v.facing, -up));
                    let n = (hash2(x, v.pos.x as i32, 4) % 3 == 0) as i32;
                    for y in -1 - n..=1 {
                        self.c.put(q.x as i32, q.y as i32 + y, if y == 1 { 0xb8c8dc } else { 0xf4f8ff });
                    }
                }
            }
        }
        // Still coming down.
        let night = look(g.hour).ambient;
        let col = mul(0xf4f8ff, 0.35 + 0.65 * night);
        let t = c.t;
        for k in 0..260 {
            let h = hash2(k, 5, 23);
            let big = k % 3 == 0;
            let par = if big { 1.15 } else { 0.7 + (h % 30) as f32 / 100.0 };
            let fall = if big { 46.0 } else { 27.0 + (h % 13) as f32 };
            let x = ((h % 1009) as f32 * 0.72 + (t * 0.8 + k as f32).sin() * 9.0 + g.wind() * t * 60.0 - g.cam.x * par).rem_euclid(VIEW_W as f32 + 20.0) - 10.0;
            let y = ((h >> 10) as f32 % 997.0 * 0.5 + t * fall - g.cam.y * par).rem_euclid(VIEW_H as f32 + 20.0) - 10.0;
            let (wx, wy) = (x as i32 + ox, y as i32 + oy);
            if wx < 0 || wx >= g.world.w {
                continue;
            }
            let i = wx as usize;
            let covered = wy > c.roof[i] as i32 && (c.street[i].y < 0 || hole.map(|(a, b)| wx >= a && wx <= b).unwrap_or(false));
            if covered || wy > g.world.ground_y {
                continue;
            }
            self.c.blend(x as i32, y as i32, col, if big { 0.95 } else { 0.7 });
            if big {
                self.c.blend(x as i32 + 1, y as i32, col, 0.8);
                self.c.blend(x as i32, y as i32 + 1, col, 0.8);
            }
        }
    }

    // ------------------------------------------------------------- fog

    fn fog(&mut self, g: &Game, t: f32) {
        let tile = self.scratch.noise();
        let l = look(g.hour);
        let col = mix(mix(0xc2cad0, 0xb8a4a0, l.dusk), 0x98a4b4, l.night);
        let you = self.c.to_screen(g.player.chest());
        let (hw, hh) = (VIEW_W / 2, VIEW_H / 2);
        let (cx, cy) = (g.cam.x as i32, g.cam.y as i32);
        // Half its rows a frame (all of them the first time): it moves too slowly to tell.
        let all = self.scratch.veil.is_empty();
        self.scratch.veil.resize((hw * hh) as usize, 0);
        self.scratch.turn ^= 1;
        let turn = self.scratch.turn;
        let gather = (g.conditions.t / 1.5).min(1.0);
        for y in (0..hh).filter(|y| all || y & 1 == turn) {
            let dy = (y * 2) as f32 - you.y;
            let row = (y * hw) as usize;
            for x in 0..hw {
                let dx = (x * 2) as f32 - you.x;
                let d = (dx * dx + dy * dy * 1.5).sqrt();
                let k = ((d - 58.0) / 128.0).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k);
                let n = at(&tile, x + (cx + (t * 9.0) as i32) / 2, y + cy / 2) as i32 + at(&tile, x + (cx * 5 / 4 - (t * 15.0) as i32) / 2, y + 40 + cy / 2) as i32;
                // Banks of it, stepped.
                let a = 46.0 + 170.0 * k + (n - 256) as f32 * (0.30 + 0.12 * k);
                let a = (a + ((x & 1) * 2 + (y & 1)) as f32 * 3.0) * gather;
                self.scratch.veil[row + x as usize] = ((a as i32).clamp(0, 236) & !7) as u8;
            }
        }
        for y in 0..VIEW_H {
            let v = ((y / 2) * hw) as usize;
            let row = (y * VIEW_W) as usize;
            for x in 0..VIEW_W as usize {
                let a = self.scratch.veil[v + x / 2] as u32;
                let p = &mut self.c.px[row + x];
                *p = mixi(*p, col, a);
                if a > 150 {
                    self.c.emit[row + x] = 0;
                }
            }
        }
        // Torches, blunt in it.
        for p in g.people.list.iter().filter(|p| p.standing() && p.role.is_force() && p.act != Act::Surrender) {
            let q = self.c.to_screen(p.chest());
            if q.x < -90.0 || q.x > VIEW_W as f32 + 90.0 {
                continue;
            }
            for k in 0..74 {
                let half = 1.0 + k as f32 * 0.17;
                let a = 0.24 * (1.0 - k as f32 / 74.0);
                for y in -(half as i32)..=half as i32 {
                    let (sx, sy) = (q.x as i32 + (p.facing * (k as f32 + 5.0)) as i32, q.y as i32 + y + k / 9);
                    self.c.blend(sx, sy, 0xfff6dc, a * (1.0 - (y as f32 / (half + 1.0)).powi(2)));
                }
            }
            self.c.glow(q.x as i32 + (p.facing * 5.0) as i32, q.y as i32, 0xfffae8, 1.0);
            for k in 0..5 {
                self.add_light(q.x + p.facing * (8.0 + 16.0 * k as f32), q.y, 0xfff4d8, 70.0, 12.0 + k as f32 * 4.0);
            }
        }
        for v in g.vehicles.list.iter().filter(|v| !v.exploded && !v.kind.flies() && v.cruise > 0.0) {
            let q = self.c.to_screen(v.pos + vec2(v.facing * v.w * 0.5, -v.h * 0.4));
            if q.x < -60.0 || q.x > VIEW_W as f32 + 60.0 {
                continue;
            }
            self.c.blend_disc(q, 4.0, 0xfff4d0, 0.5);
            self.c.blend_disc(q, 9.0, 0xfff4d0, 0.22);
            self.add_light(q.x + v.facing * 20.0, q.y, 0xfff0c0, 300.0, 50.0);
        }
    }

    // ------------------------------------------------------------- storm

    fn storm(&mut self, g: &Game, t: f32) {
        let c = &g.conditions;
        let w = g.wind();
        let dir = if w >= 0.0 { 1.0 } else { -1.0 };
        let amb = look(g.hour).ambient;
        let (near, far) = (mul(0xc8d6ea, 0.45 + 0.55 * amb), mul(0x93a3ba, 0.45 + 0.55 * amb));
        for k in 0..330 {
            let h = hash2(k, 9, 31);
            let close = k % 3 == 0;
            let speed = if close { 820.0 } else { 560.0 };
            let y = ((h >> 10) as f32 % 997.0 + t * speed).rem_euclid(VIEW_H as f32 + 40.0) - 20.0;
            let turn = (((h >> 10) as f32 % 997.0 + t * speed) / (VIEW_H as f32 + 40.0)).floor() as i32;
            let x = ((hash2(k, turn, 77) % 1000) as f32 * 0.86 - 110.0) + dir * (y * 0.62) - if dir < 0.0 { -220.0 } else { 220.0 };
            let x = x.rem_euclid(VIEW_W as f32 + 40.0) - 20.0;
            let len = if close { 13 } else { 8 };
            for d in 0..len {
                self.c.blend((x + dir * d as f32 * 0.62) as i32, y as i32 + d, if close { near } else { far }, if close { 0.55 } else { 0.34 });
            }
        }
        // Gusts: long low streaks of spray over the road, with the odd bit of somebody's post in them.
        let force = ((w.abs() - 0.5) / 0.5).clamp(0.0, 1.0);
        let gy = g.world.ground_y - self.c.oy;
        for k in 0..14 {
            let h = hash2(k, 2, 57);
            let x = ((h % 1000) as f32 + dir * t * (330.0 + (h >> 11) as f32 % 170.0)).rem_euclid(VIEW_W as f32 + 160.0) - 80.0;
            let y = gy as f32 - 4.0 - (h >> 5) as f32 % 60.0 + (t * 5.0 + k as f32).sin() * 3.0;
            for d in 0..46 {
                self.c.blend((x - dir * d as f32) as i32, (y + (d as f32 * 0.12).sin() * 1.5) as i32, near, 0.34 * force * (1.0 - d as f32 / 46.0));
            }
            if k % 5 == 0 {
                let a = t * 9.0 + k as f32;
                let q = vec2(x, y - 14.0 - 22.0 * (t * 1.7 + k as f32).sin().abs());
                for s in -3..=3 {
                    let r = vec2(a.cos(), a.sin() * 0.6) * s as f32;
                    self.c.blend((q.x + r.x) as i32, (q.y + r.y) as i32, 0xe8e4d8, 0.9);
                    self.c.blend((q.x + r.x) as i32, (q.y + r.y) as i32 + 1, 0xb8b4a8, 0.9);
                }
            }
        }
        // Gathering: a corona on whatever it's chosen.
        if let Some((_, left)) = c.gather {
            let q = self.c.to_screen(c.gather_at);
            let k = 1.0 - (left / 0.85).clamp(0.0, 1.0);
            self.add_light(q.x, q.y, 0xa0c0ff, 500.0 * k, 60.0);
            for n in 0..7 {
                let a = -1.57 + (n as f32 - 3.0) * 0.38 + (t * 31.0 + n as f32 * 2.0).sin() * 0.2;
                let len = (5.0 + 13.0 * k) * (0.5 + 0.5 * (t * 47.0 + n as f32 * 1.7).sin().abs());
                for d in 2..len as i32 {
                    let p = q + vec2(a.cos(), a.sin()) * d as f32;
                    self.c.glow(p.x as i32, p.y as i32, 0xb8d0ff, 1.0 - d as f32 / len);
                }
            }
        }
        for b in c.bolts.iter() {
            // It flickers: full, gone, again.
            let k = if b.t < 0.07 { 1.0 } else if b.t < 0.11 { 0.2 } else { (1.0 - (b.t - 0.11) / 0.23).max(0.0) };
            for (i, s) in b.pts.windows(2).enumerate() {
                let col = mul(0x9fb8ff, k);
                self.c.glow_line(s[0], s[1], col, 2.4);
                self.c.glow_line(s[0], s[1], mul(0xffffff, k), 0.8);
                let q = self.c.to_screen(s[1]);
                self.add_light(q.x, q.y, 0xa0c0ff, 700.0 * k, 90.0);
                if i % 3 == 1 {
                    // Forks.
                    let mut a = s[1];
                    let side = if hash2(i as i32, s[1].x as i32, 3) % 2 == 0 { 1.0 } else { -1.0 };
                    for n in 0..5 {
                        let q = a + vec2(side * (6.0 + (hash2(n, i as i32, 8) % 9) as f32), 9.0 + (hash2(n, i as i32, 9) % 8) as f32);
                        self.c.glow_line(a, q, mul(0x9fb8ff, k * (1.0 - n as f32 * 0.17)), 0.6);
                        a = q;
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------- the rest

    /// Heat off the road: the air near it swims, and there's water that isn't there.
    fn shimmer(&mut self, g: &Game, t: f32) {
        let gy = g.world.ground_y - self.c.oy;
        for y in (gy - 86).max(0)..gy.min(VIEW_H) {
            let up = (gy - y) as f32;
            let k = 1.0 - up / 86.0;
            let s = ((y as f32 * 0.42 + t * 7.0).sin() + (y as f32 * 0.19 - t * 4.3).sin()) * 1.05 * k;
            let s = s.round() as i32;
            if s == 0 {
                continue;
            }
            let row = (y * VIEW_W) as usize;
            let w = VIEW_W as usize;
            if s > 0 {
                self.c.px.copy_within(row..row + w - s as usize, row + s as usize);
            } else {
                self.c.px.copy_within(row + (-s) as usize..row + w, row);
            }
        }
        let you = self.c.to_screen(g.player.m.pos).x;
        for x in 0..VIEW_W {
            let far = (((x as f32 - you).abs() - 110.0) / 90.0).clamp(0.0, 1.0);
            let pool = ((x + self.c.ox) as f32 * 0.021).sin() + ((x + self.c.ox) as f32 * 0.047 + t * 0.3).sin() * 0.5;
            if pool > 0.25 && far > 0.0 {
                let a = (pool - 0.25).min(1.0) * far * (0.75 + 0.25 * (x as f32 * 0.9 + t * 9.0).sin());
                self.c.blend(x, gy, 0xe8f0f4, a * 0.8);
                self.c.blend(x, gy + 1, 0xc8dce8, a * 0.45);
            }
        }
    }

    /// Where a hunter's looking, and how close is too close.
    fn scans(&mut self, g: &Game, t: f32) {
        if !g.player.disguised {
            return;
        }
        for p in g.people.list.iter().filter(|p| p.standing() && p.role.is_hunter()) {
            let q = self.c.to_screen(p.head());
            if q.x < -110.0 || q.x > VIEW_W as f32 + 110.0 {
                continue;
            }
            let sweep = 60.0 + 34.0 * (t * 3.0 + p.id as f32).sin();
            for k in 6..95 {
                let half = k as f32 * 0.24;
                let hot = (k as f32 - sweep).abs() < 2.0;
                let a = if hot { 0.34 } else { 0.07 * (1.0 - k as f32 / 95.0) };
                for y in -(half as i32)..=half as i32 {
                    self.c.blend(q.x as i32 + p.facing as i32 * k, q.y as i32 + y + k / 8, 0xff9040, a);
                }
            }
        }
    }

    /// DECON's dish, on its van's roof, shouting over everything.
    fn jammer(&mut self, at: Vec2, t: f32) {
        let top = at - vec2(0.0, 14.0);
        let q = self.c.to_screen(top);
        if q.x < -120.0 || q.x > VIEW_W as f32 + 120.0 {
            return;
        }
        self.c.capsule(top, top - vec2(0.0, 13.0), 1.0, 1.0, 0x8a8a90, None);
        let turn = (t * 2.2).sin();
        let hub = top - vec2(0.0, 14.0);
        for k in -6i32..=6 {
            let y = k as f32;
            let bow = (36.0 - y * y) * 0.09 * turn;
            self.c.capsule(hub + vec2(-bow, y * 0.9), hub + vec2(-bow + 1.0, y * 0.9), 1.0, 1.0, if k % 3 == 0 { 0xb8b8c0 } else { 0xe0e0e4 }, None);
        }
        let h = self.c.to_screen(hub);
        self.c.glow((h.x + turn * 5.0) as i32, h.y as i32, 0xff3030, 1.0);
        self.add_light(h.x, h.y, 0xff4040, 200.0, 40.0);
        for n in 0..3 {
            let f = (t * 0.9 + n as f32 / 3.0).fract();
            let r = 8.0 + f * 66.0;
            for a in 0..70 {
                let a = a as f32 / 70.0 * 6.283;
                if (a * 9.0 + t * 20.0).sin() > 0.0 {
                    self.c.blend((h.x + a.cos() * r) as i32, (h.y + a.sin() * r) as i32, 0xff5050, 0.55 * (1.0 - f));
                }
            }
        }
    }
}
