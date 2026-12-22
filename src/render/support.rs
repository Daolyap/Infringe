//! Drawing for `sim/support.rs`: the ship's parts, all of them alive.

use super::draw::*;
use super::Frame;
use crate::rng::hash2;
use crate::sim::game::Game;
use crate::sim::mat::shade_color;
use crate::sim::support::*;
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

const TEAL: u32 = 0x40e0c8;

/// The colour a call is known by: its marker, its card.
pub fn hue(c: Call) -> u32 {
    match c {
        Call::Lash => 0xffa050,
        Call::Pod => 0xff6070,
        Call::Spores => 0xd8c040,
        Call::Tendril => TEAL,
        Call::Polyp => 0xd070b0,
        Call::Eclipse => 0x9080e0,
    }
}

fn bez(a: Vec2, b: Vec2, c: Vec2, t: f32) -> Vec2 {
    a.lerp(b, t).lerp(b.lerp(c, t), t)
}

/// The ship from underneath, crossing: baked once.
pub struct Hull {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    /// Which pixels are its lights.
    pub lit: Vec<(i32, i32, f32)>,
}

pub fn hull() -> Hull {
    let (w, h) = (1400i32, 176i32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut lit = Vec::new();
    for x in 0..w {
        let f = x as f32;
        // Blunt at the front, drawn out behind.
        let nose = (f / 170.0).min(1.0).powf(0.45);
        let tail = ((w as f32 - f) / 420.0).min(1.0).powf(0.7);
        let lump = (f * 0.021).sin() * 7.0 + (f * 0.053 + 1.0).sin() * 4.0 + (f * 0.11).sin() * 2.0;
        let belly = (122.0 + lump) * nose * tail;
        for y in 0..h {
            let v = y as f32 / belly.max(1.0);
            if v > 1.0 {
                continue;
            }
            // Round: darkest up top, the lower edge catching the town's light.
            let edge = (belly - y as f32).max(0.0);
            let n = hash2(x / 2, y / 2, 5) % 16;
            let mut col = mix(0x0c090b, 0x3a1c22, v * v);
            // Ribs under the skin, bowed.
            let bow = ((f + (v - 0.5) * 26.0 * (f * 0.017).cos()) % 41.0) / 41.0;
            col = mix(col, 0x55292e, (1.0 - (bow - 0.5).abs() * 5.0).clamp(0.0, 1.0) * (0.25 + 0.5 * v));
            // Veins.
            let vein = ((f * 0.05 + (y as f32 * 0.09).sin() * 1.6).sin() * (y as f32 * 0.07 + f * 0.012).sin()).abs();
            if vein < 0.035 {
                col = mix(col, 0x7a2430, 0.7);
            }
            col = mul(col, 0.88 + n as f32 / 90.0);
            if edge < 2.0 {
                col = 0x9a5a58;
            } else if edge < 9.0 {
                col = mix(col, 0x140a0c, 0.55 * (1.0 - (edge - 2.0) / 7.0));
            }
            px[(y * w + x) as usize] = col | 0xff00_0000;
        }
        // Openings along it, lit from inside.
        if x % 58 == 20 && belly > 60.0 {
            let y = (belly * 0.62 + (hash2(x, 1, 3) % 22) as f32) as i32;
            lit.push((x, y, 2.0 + (hash2(x, 2, 3) % 3) as f32));
        }
        // Things hanging off it.
        if x % 23 == 7 && belly > 50.0 {
            let len = 12 + (hash2(x, 7, 9) % 34) as i32;
            for k in 0..len {
                let y = belly as i32 + k - 2;
                let xx = x + ((k as f32 * 0.16 + f).sin() * 2.4) as i32;
                let half = if k < len / 2 { 1 } else { 0 };
                for q in 0..=half {
                    if y >= 0 && y < h && xx + q < w && xx + q >= 0 {
                        px[(y * w + xx + q) as usize] = mix(0x4a2028, 0x1a0c10, k as f32 / len as f32) | 0xff00_0000;
                    }
                }
            }
        }
    }
    Hull { w, h, px, lit }
}

impl Frame {
    /// Behind the town, over the sky: the ship crossing it.
    pub(super) fn draw_support_sky(&mut self, g: &Game, t: f32) {
        let left = g.support.eclipse;
        if left <= 0.0 {
            return;
        }
        let hull = self.scratch.hull.get_or_insert_with(hull);
        let age = ECLIPSE_T - left;
        // In over the roofs, across for a long while, and off.
        let x0 = if age < 2.5 {
            let k = age / 2.5;
            640.0 - 700.0 * (1.0 - (1.0 - k) * (1.0 - k))
        } else if left > 2.5 {
            -60.0 - 700.0 * (age - 2.5) / (ECLIPSE_T - 5.0)
        } else {
            let k = 1.0 - left / 2.5;
            -760.0 - 640.0 * k * k
        } as i32;
        let y0 = -8 + ((t * 0.5).sin() * 3.0) as i32 - (self.c.oy - (g.world.ground_y - 316)) / 8;
        // It breathes, a little, along its length.
        let sway: [i32; VIEW_W as usize] = std::array::from_fn(|sx| (((sx as i32 - x0) as f32 * 0.02 - t * 0.8).sin() * 1.6) as i32);
        for y in 0..hull.h {
            let sy = y + y0;
            if sy < 0 || sy >= VIEW_H {
                continue;
            }
            for sx in 0..VIEW_W {
                let u = sx - x0;
                if u < 0 || u >= hull.w {
                    continue;
                }
                let v = y + sway[sx as usize];
                if v < 0 || v >= hull.h {
                    continue;
                }
                let p = hull.px[(v * hull.w + u) as usize];
                if p != 0 {
                    self.c.px[(sy * VIEW_W + sx) as usize] = p & 0xffffff;
                }
            }
        }
        for (i, (x, y, r)) in hull.lit.iter().enumerate() {
            let sx = x + x0;
            if sx < -8 || sx > VIEW_W + 8 {
                continue;
            }
            let k = 0.55 + 0.45 * (t * 1.7 - i as f32 * 0.6).sin();
            let ri = *r as i32 + 1;
            for dy in -ri..=ri {
                for dx in -ri * 2..=ri * 2 {
                    let d = ((dx * dx) as f32 * 0.3 + (dy * dy) as f32).sqrt() / r;
                    if d < 1.4 {
                        self.c.blend(sx + dx, y + y0 + dy, if d < 0.7 { 0xb0fff0 } else { 0x208878 }, (1.4 - d).min(1.0) * k);
                    }
                }
            }
        }
    }

    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_support(&mut self, g: &Game, t: f32, front: bool) {
        let s = &g.support;
        let ox = self.c.ox as f32;
        let near = |x: f32, pad: f32| {
            let sx = x - ox;
            sx > -pad && sx < VIEW_W as f32 + pad
        };
        if !front {
            for p in s.pods.iter().filter(|p| p.landed && near(p.pos.x, 60.0)) {
                pod(&mut self.c, p, t);
                let q = self.c.to_screen(p.pos);
                let k = if p.t < 0.7 { 120.0 } else { 220.0 * (p.meat / 100.0) + 30.0 };
                self.add_light(q.x, q.y - 16.0, 0xff6070, k, 46.0);
            }
            for p in s.polyps.iter().filter(|p| near(p.at.x, 120.0)) {
                polyp(&mut self.c, p, t);
                let q = self.c.to_screen(p.at);
                self.add_light(q.x, q.y - 26.0, 0xd070b0, 160.0, 40.0);
            }
            // Where the pod's coming down: its shadow, tightening.
            for m in s.markers.iter().filter(|m| m.landed && m.call == Call::Pod) {
                let k = (m.t / m.call.delay()).min(1.0);
                let r = 46.0 - 26.0 * k;
                let q = self.c.to_screen(m.pos);
                for x in -(r as i32)..=r as i32 {
                    let e = 1.0 - (x as f32 / r).powi(2);
                    for y in 0..3 {
                        self.c.blend(q.x as i32 + x, q.y as i32 + y, 0x000000, (0.3 + 0.5 * k) * e);
                    }
                }
            }
            return;
        }
        // Markers: a wet little light, and the line it's calling up.
        for m in s.markers.iter().filter(|m| near(m.pos.x, 80.0)) {
            let col = hue(m.call);
            let q = self.c.to_screen(m.pos);
            let beat = 0.5 + 0.5 * (m.t * 18.0).sin();
            self.c.disc(m.pos - vec2(0.0, 2.0), 2.6, 0x4a2430);
            for (dx, dy) in [(0, -2), (1, -2), (0, -3), (-1, -2), (0, -1)] {
                self.c.glow(q.x as i32 + dx, q.y as i32 + dy, col, 0.6 + 0.4 * beat);
            }
            self.add_light(q.x, q.y - 3.0, col, 260.0 + 160.0 * beat, 44.0);
            if !m.landed {
                let back = m.pos - m.vel * 0.035;
                self.c.glow_line(back, m.pos, col, 0.6);
                continue;
            }
            let k = (m.t / m.call.delay().max(0.1)).min(1.0);
            let top = 0;
            for y in top..q.y as i32 - 4 {
                let f = 1.0 - (q.y as i32 - y) as f32 / 420.0;
                let run = ((y as f32 * 0.05 + t * 9.0).fract() < 0.4) as i32 as f32;
                let a = (0.10 + 0.22 * run + 0.35 * k * k) * f.max(0.0);
                // Its own colour, whatever sky's behind it.
                self.c.blend(q.x as i32, y, col, a * 1.5);
                self.c.mark_emit(q.x as i32, y);
                if k > 0.6 && m.call == Call::Lash {
                    self.c.blend(q.x as i32 - 1, y, col, a * 0.7);
                    self.c.blend(q.x as i32 + 1, y, col, a * 0.7);
                }
            }
            // Rings going out along the ground.
            for n in 0..2 {
                let f = (m.t * 1.6 + n as f32 * 0.5).fract();
                let r = 4.0 + f * 24.0;
                for x in [-r, r] {
                    self.c.glow((q.x + x) as i32, q.y as i32 - 1, col, 1.0 - f);
                    self.c.glow((q.x + x * 0.94) as i32, q.y as i32 - 1, col, 0.6 * (1.0 - f));
                }
            }
        }
        for l in s.lashes.iter() {
            self.lash(l, t);
        }
        for p in s.pods.iter().filter(|p| !p.landed && near(p.pos.x, 40.0)) {
            // Coming down hot.
            for k in 0..70 {
                let f = k as f32 / 70.0;
                let half = (8.0 * (1.0 - f)) as i32;
                let y = p.pos.y - 26.0 - k as f32 * 1.6;
                let q = self.c.to_screen(vec2(p.pos.x + (y * 0.2 + t * 40.0).sin() * f * 3.0, y));
                for x in -half..=half {
                    self.c.blend(q.x as i32 + x, q.y as i32, if f < 0.3 { 0xffb080 } else { 0xc04030 }, 0.75 * (1.0 - f));
                    self.c.mark_emit(q.x as i32 + x, q.y as i32);
                }
            }
            pod(&mut self.c, p, t);
            let q = self.c.to_screen(p.pos);
            self.add_light(q.x, q.y - 14.0, 0xff8050, 420.0, 60.0);
        }
        for p in s.pods.iter().filter(|p| p.feeding) {
            // It feeds you itself.
            let to = g.player.chest();
            for k in 0..3 {
                let a = p.pos - vec2((k as f32 - 1.0) * 6.0, 18.0);
                let mid = a.lerp(to, 0.5) - vec2(0.0, 18.0 + 6.0 * (t * 7.0 + k as f32).sin());
                for n in 0..18 {
                    let f = n as f32 / 17.0;
                    let q = bez(a, mid, to + vec2(0.0, k as f32 * 3.0 - 3.0), f);
                    let pulse = (f * 6.0 - t * 5.0 + k as f32).fract() < 0.3;
                    self.c.disc(q, if pulse { 2.1 } else { 1.3 }, if pulse { 0xd85060 } else { 0x8a2838 });
                }
            }
        }
        for td in s.tendrils.iter().filter(|t| near(t.tip.x, 160.0)) {
            tendril(&mut self.c, td, t);
            let q = self.c.to_screen(td.tip);
            self.add_light(q.x, q.y, TEAL, 240.0, 50.0);
        }
        for r in s.rabid.iter() {
            if let Some(p) = g.people.list.iter().find(|p| p.id == r.id && p.standing()) {
                let h = self.c.to_screen(p.head());
                let f = p.facing as i32;
                self.c.glow(h.x as i32 + f, h.y as i32 - 1, 0xffe060, 1.0);
                self.c.glow(h.x as i32 + f * 2, h.y as i32 - 1, 0xffe060, 0.6);
                self.c.blend(h.x as i32 + f * 2, h.y as i32 + 2, 0xe8e0c0, 0.7);
                self.c.blend(h.x as i32 + f * 2, h.y as i32 + 3, 0xe8e0c0, 0.4);
            }
        }
        for c in s.clouds.iter().filter(|c| near(c.at.x, c.r + 10.0)) {
            self.spores(c, t);
        }
    }

    fn lash(&mut self, l: &Lash, t: f32) {
        // Bent back along its length like the whip it is, thrashing a little.
        let grow = (l.t / 0.12).min(1.0);
        let fade = ((LASH_T - l.t) / 0.2).clamp(0.0, 1.0);
        let end = l.from.lerp(l.tip, grow);
        let mid = l.from.lerp(end, 0.55) - vec2(l.dir * (58.0 + 16.0 * (t * 11.0).sin()), 0.0);
        let n = (end - l.from).length().max(2.0) as i32;
        for i in 0..=n {
            let f = i as f32 / n as f32;
            let q = self.c.to_screen(bez(l.from, mid, end, f));
            if q.y < -4.0 || q.y > VIEW_H as f32 + 4.0 {
                continue;
            }
            let w = (3.0 + 3.0 * f + (f * 60.0 - t * 50.0).sin() * 1.0) * fade.max(0.15);
            let wi = (w * 2.4) as i32;
            for x in -wi..=wi {
                let d = x.abs() as f32 / w;
                let (col, a) = if d < 0.45 { (0xf4fff8, 1.0) } else if d < 1.0 { (0xffa040, 0.9) } else { (0xb02818, 0.42 * (2.4 - d) / 1.4) };
                self.c.blend(q.x as i32 + x, q.y as i32, col, a * fade);
                self.c.mark_emit(q.x as i32 + x, q.y as i32);
            }
            // Sinew, winding round it.
            for ph in [0.0f32, 2.1, 4.2] {
                let a = f * 34.0 - t * 22.0 + ph;
                if a.cos() > -0.2 {
                    let x = (q.x + a.sin() * (w + 1.5)) as i32;
                    self.c.put(x, q.y as i32, 0x5a1018);
                    self.c.mark_emit(x, q.y as i32);
                }
            }
            if i % 26 == 0 {
                self.add_light(q.x, q.y, 0xffa050, 420.0 * fade, 60.0);
            }
        }
        let q = self.c.to_screen(l.tip);
        self.add_light(q.x, q.y - 6.0, 0xffc080, 1500.0 * fade, 120.0);
        for y in -12i32..=5 {
            for x in -26i32..=26 {
                let d = ((x * x) as f32 * 0.16 + (y * y) as f32).sqrt() / 11.0;
                if d < 1.0 {
                    self.c.glow(q.x as i32 + x, q.y as i32 + y, if d < 0.4 { 0xfff4d0 } else { 0xff7020 }, (1.0 - d) * fade);
                }
            }
        }
    }

    fn spores(&mut self, c: &Cloud, t: f32) {
        let tile = self.scratch.noise();
        let q = self.c.to_screen(c.at);
        let fade = ((CLOUD_T - c.t) / 2.0).clamp(0.0, 1.0) * (c.t / 0.4).min(1.0);
        let (rx, ry) = (c.r as i32, (c.r / 1.5) as i32);
        for y in -ry..=ry {
            let sy = q.y as i32 + y;
            if sy < 0 || sy >= VIEW_H {
                continue;
            }
            for x in -rx..=rx {
                let sx = q.x as i32 + x;
                if sx < 0 || sx >= VIEW_W {
                    continue;
                }
                let d = ((x * x) as f32 + (y * y) as f32 * 2.25).sqrt() / c.r;
                if d >= 1.0 {
                    continue;
                }
                let n = super::conditions::at(&tile, x * 2 + (t * 14.0) as i32, y * 2 + (t * 9.0) as i32) as f32 / 255.0;
                let n2 = super::conditions::at(&tile, x * 3 - (t * 22.0) as i32, y * 3 + 60) as f32 / 255.0;
                let a = ((1.0 - d) * 1.5 + (n + n2 - 1.05) * 1.3).clamp(0.0, 1.0) * fade;
                // In steps, like everything else here.
                let a = ((a * 5.0 + (hash2(sx & 3, sy & 3, 1) % 8) as f32 / 9.0).floor() / 5.0).min(1.0);
                if a > 0.0 {
                    self.c.blend(sx, sy, if n > 0.56 { 0xd8c858 } else if n > 0.44 { 0xa89838 } else { 0x6e6a28 }, a * 0.62);
                }
            }
        }
        for k in 0..46 {
            let h = hash2(k, 3, 17);
            let a = (h % 628) as f32 / 100.0 + t * (0.25 + (h >> 9) as f32 % 5.0 * 0.06);
            let r = c.r * (0.25 + (h >> 4) as f32 % 70.0 / 100.0);
            let p = vec2(q.x + a.cos() * r, q.y + a.sin() * r / 1.5 + (t * 2.0 + k as f32).sin() * 3.0);
            self.c.glow(p.x as i32, p.y as i32, 0xfff080, 0.8 * fade);
        }
        self.add_light(q.x, q.y, 0xd8c040, 150.0 * fade, c.r);
    }
}

/// A sac of meat: whole on the way down, split into petals once it's sat a moment.
fn pod(c: &mut Canvas, p: &Pod, t: f32) {
    let open = if p.landed { ((p.t - 0.7) / 0.35).clamp(0.0, 1.0) } else { 0.0 };
    let dry = if p.meat <= 0.0 { ((p.t - 4.0) / 6.0).clamp(0.0, 0.6) } else { 0.0 };
    let base = p.pos;
    let squash = if p.landed { 1.0 - 0.25 * (-p.t * 9.0).exp() * (p.t * 40.0).cos() } else { 1.12 };
    if open > 0.0 {
        // Back petals, then the meat, then the front ones.
        let petal = |c: &mut Canvas, side: f32, lean: f32, len: f32| {
            let tip = base + vec2(side * (4.0 + lean * open), -len * (1.0 - 0.5 * open));
            let knee = base + vec2(side * (8.0 + lean * 0.7 * open), -len * 0.55);
            c.capsule(base - vec2(0.0, 2.0), knee, 4.0, 3.4, mix(0x7a2c3c, 0x3a2a2a, dry), Some(0xc87880));
            c.capsule(knee, tip, 3.4, 1.0, mix(0x8a3444, 0x3a2a2a, dry), Some(0xe098a0));
        };
        petal(c, -1.0, 13.0, 25.0);
        petal(c, 1.0, 13.0, 25.0);
        let k = p.meat / 100.0;
        if k > 0.0 {
            let throb = 1.0 + 0.05 * (t * 7.0).sin();
            for (dx, r, col) in [(-5.0f32, 6.0f32, 0xa83040u32), (5.0, 6.0, 0x98283a), (0.0, 8.5, 0xc04050)] {
                let r = r * (0.4 + 0.6 * k) * throb;
                let at = base + vec2(dx * (0.5 + 0.5 * k), -r - 1.0);
                c.disc(at, r, mul(col, 0.8));
                c.disc(at - vec2(0.8, 1.2), r * 0.74, col);
                let q = c.to_screen(at - vec2(r * 0.35, r * 0.4));
                c.blend(q.x as i32, q.y as i32, 0xffd8d8, 0.8);
                c.blend(q.x as i32 + 1, q.y as i32, 0xffd8d8, 0.5);
            }
            // Fat.
            for n in 0..5 {
                let q = c.to_screen(base + vec2((n as f32 - 2.0) * 3.4 * k, -4.0 - 9.0 * k * (1.0 - (n as f32 - 2.0).abs() * 0.3)));
                c.put(q.x as i32, q.y as i32, 0xe8c8a8);
                c.put(q.x as i32 + 1, q.y as i32, 0xe8c8a8);
            }
        }
        petal(c, -1.0, 22.0, 15.0);
        petal(c, 1.0, 22.0, 15.0);
        return;
    }
    let (rx, ry) = (11.0 / squash.sqrt(), 16.0 * squash);
    let mid = c.to_screen(base - vec2(0.0, ry - 2.0));
    let split = if p.landed { (p.t / 0.7).min(1.0) } else { 0.0 };
    for y in -(ry as i32) - 1..=ry as i32 + 1 {
        for x in -(rx as i32) - 1..=rx as i32 + 1 {
            let (u, v) = (x as f32 / rx, y as f32 / ry);
            // Narrow at the top, heavy below.
            let wide = 0.72 + 0.28 * (v * 1.4).clamp(-1.0, 1.0);
            let d = (u / wide).powi(2) + v * v;
            if d > 1.0 {
                continue;
            }
            let lit = (-u * 0.4 - v * 0.6).max(0.0);
            let mut col = mix(0x5a2030, 0xa04a58, lit);
            let rib = ((u / wide) * 3.6 + 0.5).fract();
            if rib < 0.2 {
                col = mul(col, 0.62);
            }
            if (u + v * 0.3).abs() < 0.10 + 0.18 * split && split > 0.0 && v.abs() < 0.75 {
                col = mix(0xff9080, 0xffe0c0, (t * 20.0).sin().abs());
            }
            if d > 0.86 {
                col = mul(col, 0.55);
            }
            c.put(mid.x as i32 + x, mid.y as i32 + y, col);
        }
    }
    let g = c.to_screen(base - vec2(4.0, ry * 1.5));
    c.blend(g.x as i32, g.y as i32, 0xffe0e0, 0.9);
    c.blend(g.x as i32, g.y as i32 + 1, 0xffe0e0, 0.6);
}

fn tendril(c: &mut Canvas, td: &Tendril, t: f32) {
    let root = vec2(td.at.x - td.dir * 70.0 + (t * 1.3).sin() * 8.0, -110.0);
    let sway = (t * 5.0).sin() * 14.0;
    let mid = root.lerp(td.tip, 0.55) + vec2(-td.dir * 46.0 + sway, 0.0);
    let n = (((td.tip - root).length() / 5.0) as i32).clamp(8, 130);
    let mut last = root;
    for i in 1..=n {
        let f = i as f32 / n as f32;
        // A wave runs down it.
        let q = bez(root, mid, td.tip, f) + vec2((f * 16.0 - t * 13.0).sin() * 3.5 * (1.0 - f), 0.0);
        let r = 10.0 - 6.8 * f.powf(0.8) + (f * 40.0 - t * 9.0).sin() * 0.5;
        let band = i % 4 == 0;
        // Lit on the back, dark along the belly.
        c.capsule(last, q, r, r, 0x3a1620, None);
        let off = vec2(-td.dir * r * 0.22, -r * 0.1);
        c.capsule(last + off, q + off, r * 0.74, r * 0.74, if band { 0x54202e } else { 0x702c3c }, Some(0xb8687a));
        last = q;
    }
    for i in 1..n {
        let f = i as f32 / n as f32;
        let q = bez(root, mid, td.tip, f) + vec2((f * 16.0 - t * 13.0).sin() * 3.5 * (1.0 - f), 0.0);
        let r = 10.0 - 6.8 * f.powf(0.8);
        let s = c.to_screen(q);
        if i % 2 == 0 {
            // Suckers down the inside.
            let x = s.x + td.dir * r * 0.55;
            c.put(x as i32, s.y as i32, 0xe0a8a8);
            c.put(x as i32 + 1, s.y as i32, 0x3a1218);
        }
        if i % 5 == 0 {
            let k = 0.5 + 0.5 * (t * 8.0 - f * 20.0).sin();
            let x = (s.x - td.dir * r * 0.4) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                c.blend(x + dx, s.y as i32 + dy, mix(0x1a5a54, 0x90fff0, k), 1.0);
                c.mark_emit(x + dx, s.y as i32 + dy);
            }
        }
    }
    // Wound round whatever it's got.
    if td.t > TEND_GRAB * 0.9 && !matches!(td.grip, Grip::Street) {
        let k = ((td.t - TEND_GRAB) / 0.2).clamp(0.0, 1.0);
        let r = match td.grip {
            Grip::Car(_) => 20.0,
            Grip::Roof => 17.0,
            _ => 8.0,
        };
        let turns = 2.4 * k;
        let m = (5.0 * r) as i32;
        for i in 0..(m as f32 * k) as i32 {
            let a = i as f32 / m as f32 * turns * std::f32::consts::TAU;
            let f = i as f32 / m as f32;
            // The near side of each loop only.
            if a.sin() > -0.25 {
                let q = td.tip + vec2(a.cos() * r, -7.0 + f * 20.0 + a.sin() * 2.5);
                c.disc(q, 2.8 - 1.4 * f, 0x7a3444);
                let s = c.to_screen(q);
                c.blend(s.x as i32 - 1, s.y as i32 - 2, 0xd08890, 0.8);
            }
        }
    }
    if td.t >= TEND_GRAB && !td.slammed {
        let ang = (td.t * 7.0).sin() * 0.12;
        let (sn, cs) = ang.sin_cos();
        for cell in td.chunk.iter() {
            let (dx, dy) = (cell.dx as f32, cell.dy as f32 + 8.0);
            let col = shade_color(cell.mat, cell.shade);
            c.wput(td.tip.x + dx * cs - dy * sn, td.tip.y + dx * sn + dy * cs, rgb(col[0], col[1], col[2]));
        }
    }
}

fn polyp(c: &mut Canvas, p: &Polyp, t: f32) {
    let up = if p.t < 0.8 { (p.t / 0.8).powf(0.6) } else { ((POLYP_T + 1.2 - p.t) / 1.2).clamp(0.05, 1.0) };
    let flash = p.hit > 0.0 && (t * 40.0).sin() > 0.0;
    let tone = |col: u32| if flash { mix(col, 0xffffff, 0.6) } else { mix(0x6a5050, col, up.max(0.4)) };
    let base = p.at;
    let lean = (t * 1.9 + base.x).sin() * 3.0;
    let head = base + vec2(lean, -27.0 * up);
    // Roots gripping whatever it's on.
    for k in -3i32..=3 {
        let x = k as f32 * 5.5 * up;
        c.capsule(base - vec2(0.0, 6.0 * up), base + vec2(x, -0.5), 2.6, 0.8, tone(0x5a2438), Some(0xa06078));
    }
    c.capsule(base - vec2(0.0, 2.0), base - vec2(-lean * 0.4, 15.0 * up), 7.0 * up, 4.6 * up, tone(0x7a3048), Some(0xc87890));
    c.capsule(base - vec2(-lean * 0.4, 15.0 * up), head, 4.6 * up, 6.4 * up, tone(0x8a3850), Some(0xd88aa0));
    // The whips.
    for (k, (at, ago)) in p.whips.iter().enumerate() {
        let ph = t * 2.6 + k as f32 * 2.1;
        let idle = head + vec2((ph).sin() * 20.0 + (k as f32 - 1.0) * 14.0, -14.0 - 8.0 * (ph * 0.8).cos()) * up;
        let out = if *ago < 0.09 { ago / 0.09 } else { (1.0 - (ago - 0.09) / 0.22).max(0.0) };
        let tip = idle.lerp(*at, out);
        let mid = head.lerp(tip, 0.5) + vec2(0.0, -16.0 * (1.0 - out * 1.2)) + vec2(0.0, (ph * 2.0).sin() * 3.0);
        let mut last = head;
        for n in 1..=14 {
            let f = n as f32 / 14.0;
            let q = bez(head, mid, tip, f);
            c.capsule(last, q, 2.3 - 1.5 * f, 2.1 - 1.5 * f, tone(0x9a4060), Some(0xe8a0b0));
            last = q;
        }
        c.disc(tip, 1.6, tone(0xf0d8c0));
    }
    // A mouth, with an eye in it.
    let q = c.to_screen(head);
    let gape = 0.5 + 0.5 * (t * 3.0).sin();
    for y in -4i32..=4 {
        for x in -5i32..=5 {
            let d = (x as f32 / 5.0).powi(2) + (y as f32 / (1.8 + 2.4 * gape)).powi(2);
            if d < 1.0 && up > 0.5 {
                c.put(q.x as i32 + x, q.y as i32 + y, if d > 0.62 { 0xe8d8c0 } else { 0x24060c });
            }
        }
    }
    c.glow(q.x as i32, q.y as i32, 0xffb0e0, 1.0 * up);
    c.glow(q.x as i32 + 1, q.y as i32, 0xffb0e0, 0.7 * up);
}
