//! The county as the ship sees it: a hide, pinned out, with the roads for scars and a little of each
//! district standing on it. What's ours has grown over. Behind the war map (`app/warmap.rs`).

use super::draw::*;
use super::flesh::{noise, still, tissue};
use crate::rng::hash2;
use crate::sim::gen::District;
use crate::sim::operations::{neighbours, EARTH, SKY};
use macroquad::math::{vec2, Vec2};

const TEAL: u32 = 0x40e0c8;
const ORANGE: u32 = 0xe8791c;
const BONE: u32 = 0xe6dccb;

/// Where each district is on the hide (canvas pixels), in the order of `EARTH`, then `SKY`.
pub const AT: [(f32, f32); 13] = [
    (190.0, 160.0), // High
    (124.0, 172.0), // Estate
    (326.0, 176.0), // Docks
    (300.0, 262.0), // Seafront
    (256.0, 178.0), // Civic
    (104.0, 236.0), // Works
    (188.0, 286.0), // Sprawl
    (88.0, 112.0),  // Moor
    (214.0, 100.0), // Motorway
    (212.0, 222.0), // Metro
    (48.0, 172.0),  // Prison
    (292.0, 40.0),  // the Halo
    (356.0, 46.0),  // the Moon
];

/// How far from its middle a district answers to the cursor.
pub const REACH: f32 = 24.0;

pub fn district(i: usize) -> District {
    EARTH.into_iter().chain(SKY).nth(i).unwrap_or(District::High)
}

/// How things stand in a district.
#[derive(Clone, Copy, Default)]
pub struct Spot {
    /// Resistance left (0-1).
    pub left: f32,
    pub held: bool,
    pub dug: bool,
    pub supe: bool,
    pub raid: bool,
    pub open: bool,
}

fn at(i: usize) -> Vec2 {
    vec2(AT[i].0, AT[i].1)
}

/// Inside the hide's edge (positive), in pixels, more or less.
fn hide(x: f32, y: f32) -> f32 {
    let (dx, dy) = ((x - 192.0) / 178.0, (y - 198.0) / 128.0);
    let a = dy.atan2(dx);
    let r = 1.0 + 0.07 * (a * 3.0 + 0.8).sin() + 0.05 * (a * 5.0).cos() + (noise(a * 6.0 + 20.0, 3.0, 19) - 0.5) * 0.10;
    // Squarer than an egg: skins are.
    let d = (dx.abs().powf(2.8) + dy.abs().powf(2.8)).powf(1.0 / 2.8);
    (r - d) * 130.0
}

/// The road from one district to another: `f` along it (0-1).
fn road(a: Vec2, b: Vec2, k: usize, f: f32) -> Vec2 {
    let bend = (b - a).perp() * 0.12 * if k % 2 == 0 { 1.0 } else { -1.0 };
    let m = (a + b) * 0.5 + bend;
    a * (1.0 - f) * (1.0 - f) + m * 2.0 * f * (1.0 - f) + b * f * f
}

/// A little of the place, standing on the hide. `ink` is what it's drawn in.
fn sign(c: &mut Canvas, d: District, p: Vec2, ink: u32, t: f32) {
    let (x, y) = (p.x as i32, p.y as i32);
    let lit = 0xffd890;
    let dim = mul(ink, 0.62);
    let house = |c: &mut Canvas, x: i32, y: i32, w: i32, h: i32| {
        c.rect(x, y - h, w, h, ink);
        for r in 0..=w / 2 {
            c.rect(x + r, y - h - 1 - r.min(4), (w - 2 * r).max(0), 1, dim);
        }
        c.rect(x + w / 2 - 1, y - h + 2, 2, 2, lit);
    };
    match d {
        District::High => {
            house(c, x - 12, y + 8, 7, 7);
            house(c, x + 5, y + 8, 7, 9);
            c.rect(x - 3, y - 9, 5, 17, ink);
            c.rect(x - 2, y - 7, 3, 3, lit);
            c.rect(x - 1, y - 12, 1, 3, dim);
        }
        District::Estate => {
            for (k, h) in [15, 19, 12].iter().enumerate() {
                let bx = x - 12 + k as i32 * 9;
                c.rect(bx, y + 8 - h, 6, *h, ink);
                for j in 0..h / 4 {
                    for i in 0..2 {
                        if hash2(j + i * 9, k as i32, 3) % 3 != 0 {
                            c.rect(bx + 1 + i * 3, y + 9 - h + j * 4, 1, 2, lit);
                        }
                    }
                }
            }
        }
        District::Docks => {
            c.rect(x - 4, y - 10, 2, 18, ink);
            c.rect(x - 11, y - 10, 24, 2, ink);
            c.rect(x + 9, y - 8, 1, 7, dim);
            c.rect(x + 6, y - 1, 7, 4, ORANGE);
            c.rect(x - 12, y + 4, 9, 4, dim);
            c.rect(x + 2, y + 4, 9, 4, ink);
            for k in -12..13 {
                c.put(x + k, y + 9 + ((k as f32 * 0.8 + t * 2.0).sin() * 0.9) as i32, 0x5a9ab0);
            }
        }
        District::Seafront => {
            for k in 0..30 {
                let q = Vec2::from_angle(k as f32 * 0.2094) * 9.0;
                c.put(x + q.x as i32, y - 2 + q.y as i32, ink);
            }
            for k in 0..6 {
                let q = Vec2::from_angle(k as f32 * 1.0472 + t * 0.25);
                c.line(vec2(x as f32, y as f32 - 2.0), vec2(x as f32, y as f32 - 2.0) + q * 8.0, dim, 1.0);
                c.rect(x + (q.x * 9.0) as i32 - 1, y - 2 + (q.y * 9.0) as i32 - 1, 2, 2, lit);
            }
            c.line(vec2(x as f32, y as f32 - 2.0), vec2(x as f32 - 5.0, y as f32 + 9.0), ink, 1.0);
            c.line(vec2(x as f32, y as f32 - 2.0), vec2(x as f32 + 5.0, y as f32 + 9.0), ink, 1.0);
        }
        District::Civic => {
            c.rect(x - 4, y - 13, 8, 21, ink);
            c.rect(x - 1, y - 18, 1, 5, dim);
            c.rect(x - 12, y - 1, 7, 9, dim);
            c.rect(x + 5, y - 5, 7, 13, dim);
            for j in 0..5 {
                c.rect(x - 3, y - 11 + j * 4, 6, 1, lit);
            }
        }
        District::Works => {
            c.rect(x - 11, y - 2, 13, 10, ink);
            for k in 0..4 {
                c.rect(x - 11 + k * 4, y - 7, 1, 15, dim);
            }
            c.rect(x - 11, y - 7, 13, 1, dim);
            c.rect(x + 5, y - 10, 4, 18, ink);
            for k in 0..3 {
                let r = (t * 0.4 + k as f32 * 0.33).fract();
                c.blend_disc(vec2(x as f32 + 7.0 + r * 6.0, y as f32 - 12.0 - r * 8.0), 1.0 + r * 2.4, 0xa89890, 0.5 * (1.0 - r));
            }
        }
        District::Sprawl => {
            for k in 0..5 {
                house(c, x - 17 + k * 7, y + 8 - (k % 2) * 3, 5, 4 + (k * 3) % 5);
            }
        }
        District::Moor => {
            for (dx, h) in [(-10, 9), (-3, 13), (5, 11)] {
                c.rect(x + dx, y + 7 - h, 4, h, ink);
                c.rect(x + dx + 3, y + 7 - h, 1, h, dim);
            }
            c.rect(x - 5, y - 8, 15, 3, ink);
            for k in -14..15 {
                c.put(x + k, y + 7 + (k * k) / 70, dim);
            }
        }
        District::Motorway => {
            for k in -15..=15 {
                let dy = (k * k) / 60;
                c.rect(x + k, y - 4 + dy, 1, 3, ink);
            }
            for k in [-9, 0, 9] {
                c.rect(x + k - 1, y - 1, 2, 9, dim);
            }
            for k in 0..3 {
                let q = ((t * 7.0 + k as f32 * 11.0) % 30.0) as i32 - 15;
                c.rect(x + q, y - 6 + (q * q) / 60, 2, 2, if k == 1 { 0xff6050 } else { lit });
            }
        }
        District::Metro => {
            for k in -11..=11i32 {
                let h = (100 - (k * k) * 100 / 144).max(0);
                let h = ((h as f32).sqrt() * 1.3) as i32;
                c.rect(x + k, y + 7 - h, 1, h, if k.abs() > 8 { ink } else { 0x140a10 });
                c.put(x + k, y + 6 - h, ink);
            }
            c.rect(x - 5, y - 1, 10, 8, dim);
            c.rect(x - 4, y, 8, 3, lit);
            c.put(x - 4, y + 5, 0xfff4d0);
            c.put(x + 3, y + 5, 0xfff4d0);
        }
        District::Prison => {
            c.rect(x - 13, y - 1, 26, 9, ink);
            for k in [-13, 9] {
                c.rect(x + k, y - 8, 4, 16, ink);
                c.rect(x + k, y - 9, 4, 1, dim);
            }
            for k in 0..5 {
                c.rect(x - 7 + k * 3, y + 2, 1, 4, 0x201018);
            }
            // The light that goes round.
            let a = (t * 0.7).sin();
            for k in 0..14 {
                c.blend(x - 11 + (a * k as f32) as i32, y - 10 - k / 2, lit, 0.5 * (1.0 - k as f32 / 14.0));
            }
        }
        District::Moon => {
            c.disc(p, 11.0, mul(ink, 0.85));
            for (dx, dy, r) in [(-4.0, -3.0, 2.6), (4.0, 2.0, 3.2), (-1.0, 6.0, 1.8), (5.0, -6.0, 1.5)] {
                c.disc(p + vec2(dx, dy), r, mul(ink, 0.6));
            }
            c.rect(x - 6, y + 1, 4, 2, ORANGE);
        }
        District::Orbit => {
            for k in 0..60 {
                let a = k as f32 * 0.10472;
                let q = vec2(a.cos() * 13.0, a.sin() * 5.0);
                c.rect(x + q.x as i32, y + q.y as i32, 2, 1, if a.sin() > 0.0 { ink } else { dim });
            }
            c.rect(x - 3, y - 3, 6, 5, ink);
            c.rect(x - 2, y - 2, 4, 1, lit);
            if (t * 1.5).fract() < 0.4 {
                c.put(x, y - 5, 0xff4030);
            }
        }
    }
}

/// The hide, the roads, and every district as it stands. `sel` is the one being looked at.
pub fn county(c: &mut Canvas, spots: &[Spot], sel: usize, t: f32) {
    c.ox = 0;
    c.oy = 0;
    // The hide itself never changes.
    let (w, h) = (400, 290);
    let skin = still(60, w, h, |x, y| {
        let (fx, fy) = (x as f32, (y + 56) as f32);
        let d = hide(fx, fy);
        if d < 0.0 {
            return if d > -5.0 { 0x01000000 } else { 0 };
        }
        let grain = noise(fx * 0.045, fy * 0.05, 71) * 0.6 + noise(fx * 0.16, fy * 0.19, 72) * 0.4;
        let base = mix(0x4c2a28, 0x7a4c40, grain);
        // Contours: old stretch marks, near enough to hills.
        let hill = noise(fx * 0.02, fy * 0.024, 73) * 9.0;
        let base = if hill.fract() < 0.09 { mix(base, 0x9a6a58, 0.5) } else { base };
        let base = mix(base, tissue(fx, fy, 74), 0.25);
        // The sea, down the right-hand side: gone dark, and wet.
        let sea = fx + (fy - 170.0) * 0.12 - 338.0 + (noise(fy * 0.05, 2.0, 75) - 0.5) * 26.0;
        let base = if sea > 0.0 { mix(0x16303c, 0x28505a, (fy * 0.4 + fx * 0.1 + noise(fx * 0.1, fy * 0.1, 76) * 8.0).sin() * 0.5 + 0.5) } else if sea > -2.5 { 0xc89a80 } else { base };
        // The edge curls and has dried.
        if d < 3.0 { mix(0xc89080, 0x8a5044, d / 3.0) } else if d < 9.0 { mul(base, 0.62 + d * 0.042) } else { base }
    });
    for y in 0..h {
        for x in 0..w {
            let v = skin[(y * w + x) as usize];
            if v >> 24 != 0 {
                c.blend(x, y + 56, 0x000000, 0.5);
            } else if v != 0 {
                c.put(x, y + 56, v);
            }
        }
    }
    // Pins, and the thread that stretches it.
    for k in 0..16 {
        let a = k as f32 * 0.3927 + 0.2;
        let dir = Vec2::from_angle(a);
        let mut r = 60.0;
        while hide(192.0 + dir.x * r, 198.0 + dir.y * r) > 5.0 {
            r += 2.0;
        }
        let p = vec2(192.0, 198.0) + dir * r;
        c.line(p, p + dir * 40.0, 0xa89a88, 0.35);
        c.disc(p, 1.6, 0xd0d4d8);
        c.put(p.x as i32 - 1, p.y as i32 - 1, 0xffffff);
    }
    // Roads: scars, stitched. Between what's ours they've filled.
    for (i, d) in EARTH.into_iter().enumerate() {
        for n in neighbours(d) {
            let j = EARTH.iter().position(|x| x == n).unwrap_or(0);
            if j < i {
                continue;
            }
            let ours = spots[i].held && spots[j].held;
            let creep = spots[i].held != spots[j].held;
            let steps = (at(i) - at(j)).length() as i32;
            for s in 0..steps {
                let f = s as f32 / steps as f32;
                let p = road(at(i), at(j), i + j, f);
                let (x, y) = (p.x as i32, p.y as i32);
                // From the held end towards the other.
                let along = if spots[i].held { f } else { 1.0 - f };
                if ours || creep && along < 0.55 {
                    let wave = (along * 4.0 - t * 0.9).fract().abs();
                    let k = (1.0 - (wave - 0.5).abs() * 5.0).max(0.0);
                    c.rect(x - 1, y - 1, 3, 3, 0x5a1420);
                    c.put(x, y, mix(0xb04048, TEAL, k));
                } else {
                    c.put(x, y, 0x2a1216);
                    c.put(x, y + 1, 0x9a6a5a);
                    if s % 7 == 0 {
                        let side = (road(at(i), at(j), i + j, (f + 0.02).min(1.0)) - p).perp().normalize_or_zero() * 2.6;
                        c.line(p - side, p + side, 0x1a0a0e, 0.8);
                    }
                }
            }
        }
    }
    for (i, s) in spots.iter().enumerate().take(13) {
        let p = at(i);
        let d = district(i);
        let on = i == sel;
        let r = 19.0;
        if s.held {
            // Grown over: a mound, breathing.
            let b = 1.0 + 0.05 * (t * 1.9 + i as f32).sin();
            for k in 0..9 {
                let a = k as f32 * 0.698 + 0.3;
                let q = p + vec2(a.cos() * r * 0.8, a.sin() * r * 0.66) * b;
                c.capsule(p, q, 9.0, 5.5 * b, 0x541822, Some(0xa84c4c));
            }
        } else {
            c.blend_disc(p + vec2(1.0, 2.0), r - 2.0, 0x000000, 0.35);
            c.disc(p, r - 3.0, if s.open { 0x2c1418 } else { 0x181014 });
        }
        // The ring: what's left against you, in their colours.
        let segs = 240;
        for k in 0..segs {
            let f = k as f32 / segs as f32;
            let q = Vec2::from_angle(f * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2);
            let full = !s.held && f < s.left && k % 20 < 17;
            let col = if s.held { mix(0x7a2a34, TEAL, 0.35 + 0.35 * (t * 2.0 + k as f32 * 0.09).sin()) } else if full { ORANGE } else { 0x140a0c };
            for w in 0..3 {
                let z = p + q * (r - 1.5 + w as f32);
                c.put(z.x as i32, z.y as i32, if w == 0 { mul(col, 0.7) } else { col });
            }
        }
        sign(c, d, p, if s.held { 0xd88c80 } else if s.open { BONE } else { 0x5c5458 }, t);
        if s.held {
            let blink = (t * 0.6 + i as f32 * 0.37).fract() > 0.93;
            for (dx, dy) in [(-9, 5), (8, -6), (3, 10)] {
                let e = p + vec2(dx as f32, dy as f32);
                c.disc(e, 2.6, 0x2a0810);
                if !blink {
                    c.disc(e, 1.6, TEAL);
                    c.put(e.x as i32, e.y as i32, 0x04181a);
                }
            }
        }
        if s.dug {
            // Tape round it, and a sandbag or two.
            for k in 0..26 {
                let a = 0.55 + k as f32 * 0.08;
                let z = p + Vec2::from_angle(a) * (r + 4.0);
                c.rect(z.x as i32 - 1, z.y as i32 - 1, 3, 3, if k / 2 % 2 == 0 { ORANGE } else { 0x1a1a1e });
            }
        }
        if s.supe {
            // A star: somebody's in charge.
            let z = p + vec2(15.0, -15.0);
            c.disc(z, 5.5, 0x3a2808);
            for k in 0..5 {
                let a = k as f32 * 1.2566 - 1.5708;
                c.capsule(z, z + Vec2::from_angle(a) * 4.4, 1.5, 0.5, 0xffd050, None);
            }
        }
        if s.raid && (t * 2.4).fract() < 0.65 {
            // They're coming, from everywhere.
            for k in 0..4 {
                let a = k as f32 * 1.5708 + 0.785;
                let q = Vec2::from_angle(a);
                let z = p + q * (r + 5.0 + 3.0 * (t * 5.0).sin().abs());
                c.capsule(z + q * 6.0, z, 3.4, 0.4, 0xff3828, None);
            }
        }
        if on {
            for k in 0..240 {
                let q = Vec2::from_angle(k as f32 * 0.02618 + t * 0.4);
                if k % 40 < 29 {
                    for w in 0..2 {
                        let z = p + q * (r + 4.0 + w as f32);
                        c.put(z.x as i32, z.y as i32, 0xfff4e0);
                    }
                }
            }
        }
    }
}
