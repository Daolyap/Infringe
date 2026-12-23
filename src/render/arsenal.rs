//! Drawing for `sim/arsenal.rs`, `sim/hunt.rs` and `sim/lab.rs`: the weapons wherever they are,
//! the world through the hunting sense, and the sandbox's instruments.

use super::draw::*;
use super::Frame;
use crate::rng::hash2;
use crate::sim::arsenal::{arm_dir, arm_reach, ArmK, Lodged};
use crate::sim::body::*;
use crate::sim::game::Game;
use crate::sim::hunt::{Part, Prey};
use crate::sim::people::Role;
use crate::sim::player::{Held, PH};
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

const HAFT: u32 = 0xa87844;
const STEEL_D: u32 = 0x5a6068;
const STEEL_L: u32 = 0xb8c0c8;

/// A weapon from the hand (`grip`) out along `d`; `f` is which side its edge is on.
pub fn weapon(c: &mut Canvas, k: ArmK, grip: Vec2, d: Vec2, f: f32, spin: f32, wet: bool) {
    let p = d.perp() * f;
    let at = |a: f32, b: f32| grip + d * a + p * b;
    let blood = |c: u32| if wet { mix(c, 0x8a1018, 0.6) } else { c };
    match k {
        ArmK::Axe => {
            c.capsule(at(-3.0, 0.0), at(18.0, 0.0), 0.95, 0.95, 0xd0a83a, Some(0xf0d070));
            c.capsule(at(15.5, 0.5), at(16.0, 4.6), 1.6, 3.0, 0xb02a20, Some(0xe05040));
            c.capsule(at(16.0, -1.0), at(16.3, -3.6), 1.3, 0.4, 0xb02a20, None);
            c.capsule(at(12.8, 6.6), at(18.6, 6.9), 0.6, 0.6, blood(STEEL_L), None);
        }
        ArmK::Stool => {
            for s in [-1.0, 0.0, 1.0] {
                c.capsule(at(11.0, s * 2.6), at(-1.0, s * 4.4), 0.7, 0.6, 0x7a5230, None);
            }
            c.capsule(at(4.0, -3.4), at(4.0, 3.4), 0.5, 0.5, 0x7a5230, None);
            c.capsule(at(12.0, -4.2), at(12.0, 4.2), 1.5, 1.5, blood(0x8a3030), Some(0xc05a50));
        }
        ArmK::Stake => {
            c.capsule(at(-2.0, 0.0), at(11.0, 0.0), 1.2, 0.8, 0x8a5a34, Some(0xb88450));
            c.capsule(at(11.0, 0.0), at(14.0, 0.5), 0.8, 0.2, blood(0xd0a878), None);
        }
        ArmK::Bottle => {
            c.capsule(at(-1.0, 0.0), at(2.0, 0.0), 0.7, 0.8, 0x4a7a48, None);
            c.capsule(at(3.4, 0.0), at(7.6, 0.0), 1.7, 1.8, 0x3a6a3a, Some(0x9ad09a));
            c.capsule(at(5.0, -0.6), at(6.4, -0.6), 0.9, 0.9, 0xd8d0b0, None);
        }
        ArmK::Shard => {
            c.capsule(at(-1.0, 0.0), at(2.4, 0.0), 0.7, 1.2, 0x4a7a48, Some(0x9ad09a));
            for (a, b) in [(7.6, -1.4), (6.0, 0.2), (8.4, 1.4)] {
                c.capsule(at(2.6, b * 0.8), at(a, b), 0.7, 0.2, blood(0x9ad0a0), None);
            }
        }
        ArmK::Sign => {
            c.capsule(at(-4.0, 0.0), at(20.0, 0.0), 0.9, 0.9, 0x8a9098, Some(0xc0c8d0));
            plate(c, at(23.0, 0.0), 6.4, 6.4, d, wet);
        }
        ArmK::Sledge => {
            c.capsule(at(-3.0, 0.0), at(19.0, 0.0), 1.05, 1.05, HAFT, Some(0xd0a060));
            c.capsule(at(20.0, -4.4), at(20.0, 4.4), 2.5, 2.5, 0x4a5058, Some(0x98a0a8));
            c.capsule(at(20.0, 5.0), at(20.0, 5.6), 2.4, 2.4, blood(0x7a828a), None);
        }
        ArmK::Chain => {
            for i in 0..7 {
                let a = i as f32 * 1.8;
                let w = (a * 0.5 + spin).sin() * 0.8;
                if i % 2 == 0 {
                    c.capsule(at(a - 0.7, w), at(a + 0.7, w), 0.9, 0.9, 0x8a929a, None);
                } else {
                    c.disc(at(a, w), 0.6, 0x4a5058);
                }
            }
            hook(c, at(12.0, 0.0), d, f, wet);
        }
        ArmK::Gas => {
            c.capsule(at(2.6, 0.0), at(10.0, 0.0), 3.3, 3.3, 0xb83422, Some(0xf08060));
            c.capsule(at(5.4, -2.4), at(5.4, 2.4), 0.9, 0.9, 0xe8e0d0, None);
            c.capsule(at(12.6, -1.7), at(12.6, 1.7), 0.8, 0.8, 0x5a5e64, None);
            c.capsule(at(12.0, 0.0), at(13.6, 0.0), 1.0, 1.0, 0x8a8e94, None);
        }
        ArmK::Saw => {
            c.capsule(at(-3.0, -1.0), at(1.0, -2.6), 0.8, 0.8, 0x222428, None);
            c.capsule(at(0.0, 0.0), at(6.0, 0.0), 2.9, 2.6, 0xd86a1a, Some(0xffb060));
            c.capsule(at(1.0, 1.4), at(4.0, 1.4), 0.9, 0.9, 0x2a2c30, None);
            c.capsule(at(6.0, 0.0), at(13.0, 0.0), 1.1, 0.8, 0x3a3e44, None);
            let o = at(15.0, 0.0);
            c.disc(o, 4.8, blood(0x8a9098));
            for i in 0..9 {
                let a = Vec2::from_angle(spin + i as f32 * 0.698);
                c.wput(o.x + a.x * 5.2, o.y + a.y * 5.2, 0xd8e0e8);
                if i % 3 == 0 {
                    c.wput(o.x + a.x * 2.6, o.y + a.y * 2.6, 0x4a5058);
                }
            }
            c.disc(o, 1.2, 0x2a2c30);
            // The guard over the top.
            for i in 0..12 {
                let a = d.y.atan2(d.x) + f * (-0.4 - i as f32 * 0.17);
                let q = o + Vec2::from_angle(a) * 5.8;
                c.wput(q.x, q.y, 0xd86a1a);
            }
        }
    }
}

fn hook(c: &mut Canvas, at: Vec2, d: Vec2, f: f32, wet: bool) {
    let a0 = d.y.atan2(d.x);
    let col = if wet { 0xa04848 } else { 0xa8b0b8 };
    for i in 0..9 {
        let a = a0 + f * (-1.6 + i as f32 * 0.5);
        let q = at + d * 2.5 + Vec2::from_angle(a) * 2.8;
        c.disc(q, 0.7, if i == 8 { 0xffffff } else { col });
    }
}

/// The face of a sign: a red round with a white bar, `rx` across and `ry` up.
fn plate(c: &mut Canvas, o: Vec2, rx: f32, ry: f32, up: Vec2, wet: bool) {
    let (rx, ry) = (rx.max(1.0), ry.max(1.0));
    let r = rx.max(ry).ceil() as i32 + 1;
    for dy in -r..=r {
        for dx in -r..=r {
            let q = vec2(dx as f32, dy as f32);
            let (u, v) = (q.dot(up.perp()) / rx, q.dot(up) / ry);
            let e = u * u + v * v;
            if e > 1.0 {
                continue;
            }
            let mut col = if e > 0.78 { 0xd8d8d4 } else if v.abs() < 0.2 && u.abs() < 0.68 { 0xf4f0e8 } else { 0xb81c20 };
            if wet && hash2(dx, dy, 9) % 3 == 0 {
                col = 0x6a0a10;
            }
            c.wput(o.x + dx as f32, o.y + dy as f32, col);
        }
    }
}

fn cone(c: &mut Canvas, at: Vec2, ang: f32) {
    let up = vec2(ang.sin(), -ang.cos());
    let side = up.perp();
    c.capsule(at + side * 4.0 + up * 0.6, at - side * 4.0 + up * 0.6, 0.8, 0.8, 0x2a2624, None);
    c.capsule(at + up * 1.6, at + up * 10.0, 3.0, 0.7, 0xe85a18, Some(0xffa060));
    c.capsule(at + up * 4.6, at + up * 6.2, 2.4, 2.0, 0xe8e8e4, None);
}

/// A capsule laid over what's there rather than in place of it.
fn shade(c: &mut Canvas, a: Vec2, b: Vec2, r: f32, col: u32, alpha: f32) {
    let (a, b) = (c.to_screen(a), c.to_screen(b));
    let (x0, x1) = ((a.x.min(b.x) - r) as i32, (a.x.max(b.x) + r) as i32 + 1);
    let (y0, y1) = ((a.y.min(b.y) - r) as i32, (a.y.max(b.y) + r) as i32 + 1);
    for y in y0.max(0)..=y1.min(c.h - 1) {
        for x in x0.max(0)..=x1.min(c.w - 1) {
            let d = seg_dist(vec2(x as f32 + 0.5, y as f32 + 0.5), a, b);
            if d < r {
                c.blend(x, y, col, alpha);
            }
        }
    }
}

const HEART: [u8; 6] = [0b0110110, 0b1111111, 0b1111111, 0b0111110, 0b0011100, 0b0001000];

fn heart(c: &mut Canvas, at: Vec2, col: u32, k: f32, big: bool) {
    let s = c.to_screen(at);
    let (x0, y0) = (s.x as i32 - 3, s.y as i32 - 3);
    for (y, row) in HEART.iter().enumerate() {
        for x in 0..7 {
            if row >> (6 - x) & 1 == 0 {
                continue;
            }
            let edge = x == 0 || x == 6 || y == 5;
            if edge && !big {
                continue;
            }
            let lit = x == 2 && y == 1;
            c.blend(x0 + x as i32, y0 + y as i32, if lit { 0xffffff } else { col }, k);
        }
    }
}

impl Frame {
    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_arsenal(&mut self, g: &Game, t: f32, front: bool) {
        let a = &g.arsenal;
        let near = |x: f32| (x - g.cam.x).abs() < VIEW_W as f32 * 0.5 + 40.0;
        if !front {
            for b in a.boxes.iter().filter(|b| near(b.x)) {
                // A red box with the glass gone, and what it says on it.
                let s = self.c.to_screen(*b);
                self.c.rect(s.x as i32 - 7, s.y as i32 - 12, 15, 26, 0x8a1c18);
                self.c.rect(s.x as i32 - 5, s.y as i32 - 10, 11, 22, 0x2a1614);
                self.c.rect(s.x as i32 - 7, s.y as i32 - 16, 15, 4, 0xe8e0d0);
                self.c.rect(s.x as i32 - 5, s.y as i32 - 15, 11, 1, 0x8a1c18);
            }
            for c in a.cones.iter().filter(|c| near(c.pos.x)) {
                cone(&mut self.c, c.pos, c.ang);
            }
            for l in a.loose.iter().filter(|l| near(l.pos.x) && l.fly <= 0.0 && l.lodged == Lodged::No) {
                self.lying(g, l.kind, l.pos, l.ang, t);
            }
            return;
        }
        // In someone's hand, in someone, in a wall, in the air.
        for (id, k) in a.carry.iter() {
            if let Some(p) = g.people.list.iter().find(|p| p.id == *id && p.standing() && near(p.x)) {
                let h = p.body.p[LHAND];
                weapon(&mut self.c, *k, h, vec2(p.facing * 0.25, 0.97), p.facing, 0.0, false);
            }
        }
        for l in a.loose.iter().filter(|l| near(l.pos.x) && (l.fly > 0.0 || l.lodged != Lodged::No)) {
            let d = Vec2::from_angle(l.ang);
            let f = if d.x < 0.0 { -1.0 } else { 1.0 };
            let n = l.kind.len();
            match l.lodged {
                Lodged::Body { .. } => {
                    // Only what shows.
                    let out = l.pos - d * (n - 3.0);
                    weapon(&mut self.c, l.kind, out, d, f, 0.0, true);
                    self.c.disc(l.pos, 1.8, 0x7a0c14);
                }
                Lodged::Wall => weapon(&mut self.c, l.kind, l.pos - d * n * 0.5, d, f, 0.0, false),
                Lodged::No if l.kind == ArmK::Sign => {
                    // Flat, turning: seen from the side it opens and closes.
                    let v = l.vel.normalize_or(vec2(1.0, 0.0));
                    let k = l.ang.cos();
                    for i in 1..5 {
                        shade(&mut self.c, l.pos - v * (6.0 * i as f32), l.pos - v * (6.0 * i as f32 + 5.0), 2.6 - i as f32 * 0.4, 0xe8e0d8, 0.34 - 0.07 * i as f32);
                    }
                    self.c.capsule(l.pos + v * 6.0 * k, l.pos - v * 16.0 * k, 0.9, 0.9, 0xa0a8b0, None);
                    plate(&mut self.c, l.pos + v * 8.0 * k, 7.0, 1.6 + 1.6 * k.abs(), v.perp(), true);
                }
                Lodged::No => {
                    if l.av.abs() > 8.0 {
                        // The arc it's cutting.
                        for i in 1..5 {
                            let b = Vec2::from_angle(l.ang - l.av.signum() * 0.3 * i as f32);
                            let q = l.pos + b * n * 0.45 - l.vel * 0.004 * i as f32;
                            shade(&mut self.c, q, q + b.perp() * 4.0, 1.4, 0xe8e0d8, 0.4 - 0.08 * i as f32);
                        }
                    }
                    weapon(&mut self.c, l.kind, l.pos - d * n * 0.5, d, f, t * 40.0, false);
                    if l.kind == ArmK::Gas {
                        let s = self.c.to_screen(l.pos - d * 8.0);
                        for i in 0..7 {
                            let j = (hash2(i, (t * 60.0) as i32, 3) % 5) as f32 - 2.0;
                            self.c.glow((s.x - d.x * i as f32 * 1.6 - d.y * j * 0.4) as i32, (s.y - d.y * i as f32 * 1.6 + d.x * j * 0.4) as i32, if i < 3 { 0xfff0c0 } else { 0xff8030 }, 0.9 - 0.1 * i as f32);
                        }
                        self.add_light(s.x, s.y, 0xff9040, 260.0, 40.0);
                    }
                }
            }
        }
        // Yours.
        let pl = &g.player;
        if let Held::Arm { kind, .. } = pl.held {
            let mut d = arm_dir(pl).normalize_or(vec2(pl.facing, 0.0));
            let mut jolt = Vec2::ZERO;
            if a.sawing {
                let h = hash2(g.tick as i32, 4, 4);
                jolt = vec2((h % 3) as f32 - 1.0, (h / 7 % 3) as f32 - 1.0) * 0.6;
            }
            // Where `figs::player` puts the fist.
            let hand = pl.m.pos - vec2(0.0, PH as f32 * 0.82) + d * (arm_reach(pl) + 4.0) + jolt;
            if kind == ArmK::Chain && a.hook.is_some() {
                d = pl.aim;
            }
            let f = pl.facing;
            let edge = if pl.swing_t > 0.0 && !kind.thrust() { f } else { f };
            if let Some(h) = a.hook {
                // The chain, out.
                let v = h.pos - hand;
                let n = (v.length() / 2.6) as i32;
                let sag = if h.back && h.who.is_none() { 7.0 } else { 1.5 };
                for i in 0..=n {
                    let u = i as f32 / n.max(1) as f32;
                    let q = hand + v * u + vec2(0.0, (u * std::f32::consts::PI).sin() * sag + (u * 21.0 + t * 50.0).sin() * 0.7);
                    self.c.disc(q, 1.0, if i % 2 == 0 { STEEL_L } else { STEEL_D });
                }
                hook(&mut self.c, h.pos, if h.back { v.normalize_or(d) } else { d }, f, h.who.is_some());
            } else {
                // The sweep of it.
                if pl.swing_t > 0.0 && !kind.thrust() {
                    let mut was = pl.clone();
                    for i in 1..7 {
                        was.swing_t = pl.swing_t + i as f32 * 0.012;
                        if was.swing_t > crate::sim::arsenal::swing_dur(pl.held) {
                            break;
                        }
                        let b = arm_dir(&was);
                        let r = arm_reach(pl) + kind.len();
                        let o = pl.m.pos - vec2(0.0, PH as f32 * 0.82);
                        shade(&mut self.c, o + b * (r - 7.0), o + b * r, 2.2, 0xf0e8e0, 0.36 - 0.05 * i as f32);
                    }
                }
                if kind == ArmK::Chain && pl.swing_t > 0.0 {
                    // Round and round: the chain out at full stretch, and where it was.
                    let o = pl.m.pos - vec2(0.0, PH as f32 * 0.7);
                    for i in 0..7 {
                        let b = Vec2::from_angle(-pl.swing_t * 40.0 - i as f32 * 0.22);
                        let e = o + vec2(b.x * 56.0, b.y * 15.0);
                        if i == 0 {
                            for j in 3..22 {
                                self.c.disc(o.lerp(e, j as f32 / 22.0), 0.9, if j % 2 == 0 { STEEL_L } else { STEEL_D });
                            }
                            hook(&mut self.c, e, (e - o).normalize_or(d), f, true);
                        } else {
                            shade(&mut self.c, o.lerp(e, 0.4), e, 1.0, 0xe8e0d8, 0.3 - 0.04 * i as f32);
                        }
                    }
                    return self.instruments(g, t);
                }
                weapon(&mut self.c, kind, hand, d, edge, if a.sawing { t * 60.0 } else { 0.4 }, pl.bloody > 0.15);
            }
            if a.sawing {
                let s = self.c.to_screen(hand + d * 15.0);
                self.add_light(s.x, s.y, 0xffc060, 160.0, 26.0);
            }
        } else if !pl.disguised && pl.held == Held::None && pl.alive() && a.sense.k < 0.2 {
            // What you could pick up, named.
            if let Some(i) = g.arm_in_reach() {
                let l = &a.loose[i];
                let s = self.c.to_screen(l.pos);
                let label = format!("RMB {}", l.kind.name());
                let w = Canvas::text_w(&label, 1);
                self.c.text(s.x as i32 - w / 2, s.y as i32 - l.kind.len() as i32 / 2 - 12, &label, 0xe8e0c8, 1, true);
            }
        }
        self.instruments(g, t);
    }

    fn lying(&mut self, g: &Game, k: ArmK, pos: Vec2, ang: f32, t: f32) {
        let d = Vec2::from_angle(ang);
        // A bottle's held by the neck and stood on its end.
        let d = if k == ArmK::Bottle { -d } else { d };
        let f = if d.x < 0.0 { -1.0 } else { 1.0 };
        weapon(&mut self.c, k, pos - d * k.len() * 0.5, d, f, 0.4, false);
        // A glint, so you know it isn't part of the street.
        let u = (t * 0.55 + pos.x * 0.013).fract();
        if u < 0.09 && g.player.held == Held::None {
            let q = self.c.to_screen(pos + d * k.len() * (u / 0.09 - 0.5));
            for (dx, dy, a) in [(0, 0, 1.0), (1, 0, 0.6), (-1, 0, 0.6), (0, 1, 0.6), (0, -1, 0.6), (2, 0, 0.25), (-2, 0, 0.25), (0, 2, 0.25), (0, -2, 0.25)] {
                self.c.glow(q.x as i32 + dx, q.y as i32 + dy, 0xfff4dc, a);
            }
        }
    }

    /// Ropes, welds, serums, and whatever the current's in.
    fn instruments(&mut self, g: &Game, t: f32) {
        let lab = &g.arsenal.lab;
        for l in lab.links.iter() {
            let (Some(a), Some(b)) = (g.end_pos(l.a), g.end_pos(l.b)) else { continue };
            if l.weld {
                let m = (a + b) * 0.5;
                self.c.capsule(a, b, 1.6, 1.6, 0x6a6e74, Some(0xd0d8e0));
                let s = self.c.to_screen(m);
                if l.t < 1.2 {
                    self.c.glow(s.x as i32, s.y as i32, 0xb0e0ff, 1.0);
                    self.add_light(s.x, s.y, 0x90d0ff, 500.0 * (1.2 - l.t), 40.0);
                }
                continue;
            }
            let d = (b - a).length();
            let slack = ((l.len * l.len - d * d).max(0.0)).sqrt() * 0.4;
            let n = (d.max(l.len) / 2.2) as i32 + 1;
            for i in 0..=n {
                let u = i as f32 / n as f32;
                let q = a.lerp(b, u) + vec2(0.0, 4.0 * u * (1.0 - u) * slack.min(26.0));
                let (c0, c1) = if l.chain { (STEEL_L, STEEL_D) } else { (0xd8bc84, 0x8a7044) };
                self.c.disc(q, 0.9, if i % 2 == 0 { c0 } else { c1 });
            }
        }
        if let Some((e, weld)) = lab.tie {
            if let Some(at) = g.end_pos(e) {
                // Waiting for its other end.
                let s = self.c.to_screen(at);
                let r = 5.0 + (t * 7.0).sin() * 1.5;
                for i in 0..20 {
                    let a = Vec2::from_angle(i as f32 * 0.314);
                    self.c.glow((s.x + a.x * r) as i32, (s.y + a.y * r) as i32, if weld { 0x90d0ff } else { 0xd8bc84 }, 0.8);
                }
                let to = g.player.aim_pt;
                let n = ((to - at).length() / 6.0) as i32;
                for i in 0..n.min(200) {
                    let q = self.c.to_screen(at.lerp(to, i as f32 / n as f32));
                    self.c.blend(q.x as i32, q.y as i32, 0xe8e0c8, 0.6);
                }
            }
        }
        for d in lab.doses.iter() {
            let Some(p) = g.people.list.iter().find(|p| p.id == d.id && !p.gone) else { continue };
            // It shows in the veins.
            let col = d.kind.color();
            for (b, (a, c)) in p.body.ends.iter().enumerate() {
                if p.body.lost[b] {
                    continue;
                }
                let u = (t * 1.7 + b as f32 * 0.29).fract();
                let q = self.c.to_screen(p.body.p[*a].lerp(p.body.p[*c], u));
                self.c.glow(q.x as i32, q.y as i32, col, 0.8);
            }
            let q = self.c.to_screen(p.body.p[NECK]);
            self.c.glow(q.x as i32, q.y as i32, col, 0.5 + 0.5 * (t * 6.0).sin().abs());
            self.add_light(q.x, q.y + 6.0, col, 90.0, 18.0);
        }
        if lab.live_t > 0.0 {
            let tick = (t * 30.0) as i32;
            let mut n = 0;
            for (x, y) in lab.live.iter() {
                let (sx, sy) = (x - self.c.ox, y - self.c.oy);
                if sx < 0 || sy < 0 || sx >= VIEW_W || sy >= VIEW_H || hash2(*x, *y, tick as u32) % 46 != 0 || n > 90 {
                    continue;
                }
                n += 1;
                // A short crooked arc off it.
                let (mut px, mut py) = (sx, sy);
                for k in 0..5 {
                    self.c.glow(px, py, if k < 2 { 0xffffff } else { 0x70b0ff }, 1.0 - 0.15 * k as f32);
                    let h = hash2(px + k, py, tick as u32);
                    px += (h % 3) as i32 - 1;
                    py -= (h / 3 % 2) as i32;
                }
                if n % 5 == 0 {
                    self.add_light(sx as f32, sy as f32, 0x70a8ff, 200.0, 30.0);
                }
            }
            if let Some(v) = lab.live_car.and_then(|i| g.vehicles.list.get(i)) {
                for k in 0..14 {
                    let h = hash2(k, tick, 77);
                    let q = self.c.to_screen(v.center() + vec2(((h % 100) as f32 / 100.0 - 0.5) * v.w, ((h / 100 % 100) as f32 / 100.0 - 0.5) * v.h));
                    self.c.glow(q.x as i32, q.y as i32, 0xc0e0ff, 1.0);
                    self.c.glow(q.x as i32 + 1, q.y as i32 - 1, 0x70b0ff, 0.8);
                }
            }
        }
    }

    /// The world through the hunting sense, over everything the street has to say: the colour
    /// drained out of it, and what's left alive showing through.
    pub(super) fn sense_view(&mut self, g: &Game, t: f32) {
        if g.arsenal.lab.frozen {
            for p in self.c.px.iter_mut() {
                let l = ((*p >> 16 & 255) * 3 + (*p >> 8 & 255) * 6 + (*p & 255)) / 10;
                *p = mix(*p, l * 7 / 10 << 16 | l * 8 / 10 << 8 | l, 0.45);
            }
        }
        let s = &g.arsenal.sense;
        let k = s.k;
        if k > 0.01 {
            // Whole numbers and a table: this is every pixel on the screen.
            let cold: Vec<u32> = (0..256).map(|l| pack(l as f32 * 0.60, l as f32 * 0.74, l as f32 * 0.86)).collect();
            let vx: Vec<i32> = (0..VIEW_W).map(|x| ((x as f32 / VIEW_W as f32 - 0.5).powi(2) * 282.0) as i32).collect();
            let a = (k * 0.94 * 256.0) as u32;
            for y in 0..VIEW_H {
                let vy = 230 - ((y as f32 / VIEW_H as f32 - 0.5).powi(2) * 282.0) as i32;
                let row = (y * VIEW_W) as usize;
                for (p, vx) in self.c.px[row..row + VIEW_W as usize].iter_mut().zip(vx.iter()) {
                    let (r, gg, b) = (*p >> 16 & 255, *p >> 8 & 255, *p & 255);
                    // Blood keeps its colour.
                    let to = if r > 84 && r > gg * 2 + 24 && r > b * 2 + 24 {
                        r << 16 | (gg / 2) << 8 | b / 2
                    } else {
                        cold[((9 + (r * 77 + gg * 150 + b * 29 >> 8)) as i32 * (vy - vx) >> 8).clamp(0, 255) as usize]
                    };
                    let rb = ((*p & 0xff00ff) * (256 - a) + (to & 0xff00ff) * a >> 8) & 0xff00ff;
                    let g8 = ((*p & 0xff00) * (256 - a) + (to & 0xff00) * a >> 8) & 0xff00;
                    *p = rb | g8;
                }
            }
            // You're the one thing it lights.
            let w = VIEW_W as usize;
            let o = self.c.to_screen(g.player.chest());
            for y in (o.y as i32 - 50).max(1)..(o.y as i32 + 50).min(VIEW_H - 1) {
                for x in (o.x as i32 - 50).max(1)..(o.x as i32 + 50).min(VIEW_W - 1) {
                    let i = y as usize * w + x as usize;
                    if self.c.sil[i] == 1 && (self.c.sil[i - 1] != 1 || self.c.sil[i + 1] != 1 || self.c.sil[i - w] != 1) {
                        self.c.px[i] = mix(self.c.px[i], 0x38c8b4, 0.75 * k);
                    }
                }
            }
            self.lap("sense drain");
            self.hearts(g, t, k);
            self.lap("hearts");
        }
        // Where you've been.
        for (at, f, left) in s.ghosts.iter() {
            let mut b = Body::new(*at, PH as f32 / 32.0);
            b.pose(&PoseArgs { root: *at, facing: *f, phase: 0.9, pose: Pose::Run, aim: vec2(*f, 0.0), breathe: 0.0 }, Vec2::ZERO, true);
            let al = (left / 0.5).min(1.0) * 0.5;
            for (i, (a, c)) in b.ends.iter().enumerate() {
                shade(&mut self.c, b.p[*a], b.p[*c], THICK[i] * 1.25, 0x1a8a80, al);
            }
            shade(&mut self.c, b.p[HEAD], b.p[HEAD] + vec2(-f * 4.0, -4.0), 3.0, 0x1a8a80, al);
        }
        for (a, b, left) in s.lines.iter() {
            let al = (left / 0.45).clamp(0.0, 1.0);
            let (a, b) = (self.c.to_screen(*a), self.c.to_screen(*b));
            let n = (b - a).normalize_or_zero().perp();
            for i in -7..=7 {
                let o = n * i as f32 * (0.35 + 0.65 * al);
                let w = 1.0 - (i as f32 / 8.0).abs();
                self.c.screen_line(a + o, b + o, if i == 0 { 0xffffff } else { 0x40e8d0 }, al * al * w * 0.75);
            }
        }
        for sl in s.slashes.iter() {
            let age = 0.5 - sl.t;
            let al = (sl.t / 0.5).powi(2);
            let o = self.c.to_screen(sl.at);
            let a0 = sl.dir.y.atan2(sl.dir.x);
            let r = 12.0 + 26.0 * (age / 0.5).sqrt();
            // A crescent across the blow, thick in the middle.
            for i in -26..=26 {
                let u = i as f32 / 26.0;
                let a = a0 + u * 1.25;
                let th = ((1.0 - u * u) * 5.0) as i32;
                for w in 0..=th {
                    let q = o - sl.dir * 10.0 + Vec2::from_angle(a) * (r - w as f32);
                    self.c.blend(q.x as i32, q.y as i32, if w < 2 { 0xffffff } else { 0xe02030 }, al * (1.0 - w as f32 * 0.13));
                }
            }
            if sl.part == Part::Gut {
                // Out the other side.
                for i in -3i32..=3 {
                    let q = o + sl.dir * 4.0;
                    let e = q + sl.dir * (34.0 + 30.0 * age) + sl.dir.perp() * i as f32 * 5.0;
                    self.c.screen_line(q, e, 0xc01424, al * (1.0 - i.abs() as f32 * 0.2));
                }
            }
        }
    }

    fn hearts(&mut self, g: &Game, t: f32, k: f32) {
        let s = &g.arsenal.sense;
        for p in g.people.list.iter().filter(|p| p.alive && !p.gone && (p.body.p[CHEST].x - g.cam.x).abs() < 350.0) {
            let armed = p.weapon().is_some();
            let (vein, col) = if p.faking { (0xb0a010, 0xfff040) } else if p.role.is_hunter() { (0xc05808, 0xff9020) } else if armed { (0x9a5a10, 0xffb040) } else { (0x7a0c18, 0xff2838) };
            let rate = 1.1 + p.fear.min(3.0) * 0.6;
            let beat = (t * rate + p.id as f32 * 0.37).fract();
            for (b, (a, c)) in p.body.ends.iter().enumerate() {
                if p.body.lost[b] || p.body.cut[b] {
                    continue;
                }
                let (pa, pc) = (p.body.p[*a], p.body.p[*c]);
                let loud = armed || p.faking;
                shade(&mut self.c, pa, pc, if loud { THICK[b] * 0.8 } else { 1.0 }, vein, k * if loud { 0.75 } else { 0.8 });
                // The pulse running out along it.
                let q = self.c.to_screen(pa.lerp(pc, beat));
                self.c.blend(q.x as i32, q.y as i32, col, k * (1.0 - beat));
            }
            if !p.headless {
                let h = self.c.to_screen(p.body.p[HEAD]);
                self.c.blend_disc(h, 2.6, vein, k * 0.6);
            }
            let at = p.body.p[CHEST];
            if g.flashes || !armed {
                let o = self.c.to_screen(at);
                let r = 4.0 + 13.0 * beat;
                for i in 0..36 {
                    let a = Vec2::from_angle(i as f32 * 0.1745);
                    self.c.blend((o.x + a.x * r) as i32, (o.y + a.y * r) as i32, col, k * 0.5 * (1.0 - beat).powi(2));
                }
            }
            heart(&mut self.c, at, col, k, beat < 0.28);
            let label = if p.faking { "LYING" } else if p.role.is_hunter() { "DECON" } else if armed && (p.indoors || p.role == Role::Civ) { "ARMED" } else { "" };
            if !label.is_empty() {
                let h = self.c.to_screen(p.body.p[HEAD]);
                self.c.text(h.x as i32 - Canvas::text_w(label, 1) / 2, h.y as i32 - 13, label, col, 1, true);
            }
        }
        for r in g.rivals.iter().filter(|r| r.fighting() && r.dormant.is_none()) {
            heart(&mut self.c, r.chest(), 0xffe070, k, (t * 1.3).fract() < 0.35);
        }
        // The order you'll take them in: the nearest you can reach, then the nearest to that.
        let mut left: Vec<(Vec2, usize)> = s.marks.iter().enumerate().filter(|(_, m)| m.ok).filter_map(|(i, m)| g.mark_at(m).map(|p| (p, i))).collect();
        let mut here = g.player.chest();
        while !left.is_empty() {
            let j = (0..left.len()).min_by(|a, b| (left[*a].0 - here).length().total_cmp(&(left[*b].0 - here).length())).unwrap();
            let (to, _) = left.remove(j);
            let n = ((to - here).length() / 5.0) as i32;
            for i in 0..n {
                if (i + (t * 14.0) as i32) % 3 == 0 {
                    continue;
                }
                let q = self.c.to_screen(here.lerp(to, i as f32 / n as f32));
                self.c.blend(q.x as i32, q.y as i32, 0x50f0d8, k * 0.8);
                self.c.blend(q.x as i32, q.y as i32 + 1, 0x50f0d8, k * 0.4);
            }
            here = to;
        }
        let todo = s.flurry.iter().flat_map(|f| f.todo.iter());
        for m in s.marks.iter().chain(todo) {
            let Some(at) = g.mark_at(m) else { continue };
            let hot = if m.ok { 0xffffff } else { 0x707478 };
            let edge = if m.ok { 0xff2030 } else { 0x44484c };
            // The part itself, lit.
            if let Prey::Person(id) = m.who {
                if let Some(p) = g.people.list.iter().find(|p| p.id == id) {
                    let b = &p.body;
                    match m.part {
                        Part::Head => {
                            let h = self.c.to_screen(b.p[HEAD]);
                            self.c.blend_disc(h, 3.4, edge, 0.9 * k);
                        }
                        Part::Gut => shade(&mut self.c, b.p[CHEST], b.p[PELVIS], 3.0, edge, 0.9 * k),
                        _ => {
                            let (a, c) = b.ends[m.bone];
                            shade(&mut self.c, b.p[a], b.p[c], 2.2, edge, 0.95 * k);
                            let (a, c) = b.ends[(m.bone + 1).min(10)];
                            shade(&mut self.c, b.p[a], b.p[c], 1.9, edge, 0.95 * k);
                        }
                    }
                }
            }
            // Three claw marks across it, closing as they're made.
            let o = self.c.to_screen(at);
            let open = (1.0 - m.t * 9.0).max(0.0) * 9.0;
            for i in -1..=1 {
                let q = o + vec2(i as f32 * 3.0, 0.0) + vec2(open * i as f32, -open);
                for w in 0..2 {
                    self.c.screen_line(q + vec2(2.0 + w as f32, -4.0), q + vec2(-2.0 + w as f32, 4.0), if w == 0 { hot } else { edge }, k);
                }
            }
            if !m.ok {
                self.c.text(o.x as i32 - 11, o.y as i32 - 16, "NO WAY", 0xa0a4a8, 1, true);
            }
        }
    }
}
