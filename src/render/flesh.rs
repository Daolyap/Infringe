//! The ship's side of the interface, grown rather than built: membrane panels, the eye that
//! follows the cursor on the title, the dissected body behind EVOLVE and the jars of organs behind
//! POWERS. All of it is drawn in code, in the game's own pixels.

use super::draw::*;
use crate::rng::hash2;
use crate::sim::rival::RKind;
use macroquad::math::{vec2, Vec2};

/// How far a membrane's texture reaches past its panel, for the strands that hold it up.
pub const PAD: i32 = 10;

fn cell(x: i32, y: i32, s: u32) -> f32 {
    (hash2(x, y, s) % 1024) as f32 / 1023.0
}

/// Smooth value noise, 0-1.
pub fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (ix, iy) = (ix as i32, iy as i32);
    let a = cell(ix, iy, s) + (cell(ix + 1, iy, s) - cell(ix, iy, s)) * ux;
    let b = cell(ix, iy + 1, s) + (cell(ix + 1, iy + 1, s) - cell(ix, iy + 1, s)) * ux;
    a + (b - a) * uy
}

/// A picture that doesn't change, worked out once and kept (by `key`; again if its size changes).
pub(super) fn still(key: u8, w: i32, h: i32, f: impl Fn(i32, i32) -> u32) -> std::rc::Rc<Vec<u32>> {
    type Kept = std::collections::HashMap<(u8, i32, i32), std::rc::Rc<Vec<u32>>>;
    thread_local!(static KEPT: std::cell::RefCell<Kept> = Default::default());
    KEPT.with(|k| k.borrow_mut().entry((key, w, h)).or_insert_with(|| std::rc::Rc::new((0..w * h).map(|i| f(i % w, i / w)).collect())).clone())
}

fn fbm(x: f32, y: f32, s: u32) -> f32 {
    noise(x, y, s) * 0.6 + noise(x * 2.1, y * 2.1, s + 7) * 0.27 + noise(x * 4.3, y * 4.3, s + 13) * 0.13
}

/// Wet tissue at a point: folds, a shine along the top of each, and a darker fat between.
pub fn tissue(x: f32, y: f32, s: u32) -> u32 {
    let w = fbm(x * 0.018, y * 0.022, s) * 7.0;
    let f = ((x * 0.035 + w * 2.0 + (y * 0.02).sin()).sin() * 0.5 + 0.5).powf(1.6);
    let c = mix(0x16070c, 0x46161e, f);
    let c = mix(c, 0x6a2a2c, (fbm(x * 0.07, y * 0.09, s + 3) - 0.55).max(0.0) * 1.6);
    // A wet edge along the folds.
    mix(c, 0xb0605a, ((f - 0.86) * 5.0).clamp(0.0, 1.0) * noise(x * 0.09, y * 0.06, s + 5) * 0.4)
}

/// A panel of membrane `w` by `h` pixels, with `PAD` all round for its strands. Two RGBA images:
/// the skin, and the veins in it (white, to be tinted and pulsed).
pub fn membrane(w: i32, h: i32, seed: u32) -> (i32, i32, Vec<u8>, Vec<u8>) {
    let (tw, th) = (w + PAD * 2, h + PAD * 2);
    let mut skin = vec![0u8; (tw * th * 4) as usize];
    let mut glow = vec![0u8; (tw * th * 4) as usize];
    let put = |b: &mut Vec<u8>, x: i32, y: i32, c: u32, a: f32| {
        if x >= 0 && y >= 0 && x < tw && y < th {
            let i = ((y * tw + x) * 4) as usize;
            b[i] = (c >> 16) as u8;
            b[i + 1] = (c >> 8) as u8;
            b[i + 2] = c as u8;
            b[i + 3] = (a * 255.0) as u8;
        }
    };
    let small = w.min(h) < 40;
    // Distance inside the wobbling edge.
    let inside = |x: i32, y: i32| -> f32 {
        let (px, py) = ((x - PAD) as f32, (y - PAD) as f32);
        let r = if small { 5.0 } else { 12.0 };
        let (cx, cy) = (w as f32 * 0.5, h as f32 * 0.5);
        let q = vec2((px - cx).abs() - (cx - r), (py - cy).abs() - (cy - r));
        let d = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r;
        let wob = if small { 2.0 } else { 5.5 };
        // Well inside, the wobble can't matter.
        if d < -14.0 {
            return -d;
        }
        -d - (fbm(px * 0.05, py * 0.05, seed) - 0.35) * wob
    };
    // The weave at half size: it's soft, and it shows through the dark at a tenth.
    let hw = tw / 2 + 1;
    let weave: Vec<u32> = (0..(th / 2 + 1) * hw).map(|i| {
        let (fx, fy) = ((i % hw * 2) as f32, (i / hw * 2) as f32);
        mix(tissue(fx, fy, seed), 0x1c0b12, (noise(fx * 0.02, fy * 0.03, seed + 2) - 0.4).max(0.0) * 0.4)
    }).collect();
    for y in 0..th {
        for x in 0..tw {
            let d = inside(x, y);
            if d < 0.0 {
                continue;
            }
            let (fx, fy) = (x as f32, y as f32);
            // The middle is thin and dark, so text sits on it cleanly.
            let deep = (d / 26.0).min(1.0);
            let c = mix(weave[(y / 2 * hw + x / 2) as usize], 0x12080d, 0.45 + 0.45 * deep);
            let (c, a) = if d < 1.4 {
                (0x240a10, 1.0)
            } else if d < 4.5 {
                // The lip: lit from above.
                let up = inside(x, y - 2) < d - 0.4;
                let k = noise(fx * 0.12, fy * 0.12, seed + 9);
                let base = mix(0x5c1c24, 0x8e3a3a, k);
                (if up && d < 2.8 { mix(base, 0xf0b4a4, 0.35 + 0.35 * k) } else { mul(base, if up { 1.0 } else { 0.72 }) }, 1.0)
            } else if d < 6.5 {
                (mul(c, 0.6), 0.97)
            } else {
                (c, 0.94)
            };
            put(&mut skin, x, y, c, a);
        }
    }
    // Strands holding it up at the corners and here and there along the edge.
    let n = ((w + h) / 60).clamp(4, 14);
    for k in 0..n {
        let r = |j: i32| cell(k, j, seed + 21);
        let (mut p, dir) = match k % 4 {
            0 => (vec2(r(1) * w as f32, 1.0), vec2(r(2) - 0.5, -1.0)),
            1 => (vec2(r(1) * w as f32, h as f32 - 1.0), vec2(r(2) - 0.5, 1.0)),
            2 => (vec2(1.0, r(1) * h as f32), vec2(-1.0, r(2) - 0.5)),
            _ => (vec2(w as f32 - 1.0, r(1) * h as f32), vec2(1.0, r(2) - 0.5)),
        };
        for j in 0..PAD + 4 {
            p += dir.normalize() * 0.9;
            let fat = 1 + (3 - j / 3).max(0);
            for o in 0..fat {
                let q = if dir.y.abs() > dir.x.abs() { vec2(p.x + o as f32, p.y) } else { vec2(p.x, p.y + o as f32) };
                let i = (q + vec2(PAD as f32, PAD as f32)).floor();
                if inside(i.x as i32, i.y as i32) < 1.4 {
                    put(&mut skin, i.x as i32, i.y as i32, if o == 0 { 0x9a4a46 } else { 0x4a161c }, 1.0);
                }
            }
        }
    }
    // Veins: in from the edge, forking.
    let roots = if small { 2 } else { ((w + h) / 70).clamp(4, 12) };
    let mut work: Vec<(Vec2, f32, i32, i32)> = Vec::new();
    for k in 0..roots {
        let r = |j: i32| cell(k, j, seed + 40);
        let side = (hash2(k, 5, seed) % 4) as i32;
        let (p, a) = match side {
            0 => (vec2(r(1) * w as f32, 5.0), 1.57),
            1 => (vec2(r(1) * w as f32, h as f32 - 5.0), -1.57),
            2 => (vec2(5.0, r(1) * h as f32), 0.0),
            _ => (vec2(w as f32 - 5.0, r(1) * h as f32), 3.14),
        };
        let len = (w.min(h) as f32 * 0.32).min(46.0) as i32;
        work.push((p, a + (r(2) - 0.5) * 1.4, len, 2));
    }
    let mut j = 0;
    while let Some((mut p, mut a, len, forks)) = work.pop() {
        for i in 0..len {
            j += 1;
            a += (cell(j, 3, seed + 60) - 0.5) * 0.7;
            p += Vec2::from_angle(a);
            let (x, y) = (p.x as i32 + PAD, p.y as i32 + PAD);
            if inside(x, y) < 4.5 {
                break;
            }
            let k = 1.0 - i as f32 / len as f32;
            put(&mut skin, x, y, mix(0x1a0a10, 0x5a1c28, k), 0.96);
            put(&mut glow, x, y, 0xffffff, 0.15 + 0.6 * k);
            if forks > 0 && cell(j, 9, seed + 61) > 0.94 {
                work.push((p, a + if j % 2 == 0 { 0.8 } else { -0.8 }, (len - i) * 2 / 3, forks - 1));
            }
        }
    }
    (tw, th, skin, glow)
}

/// An eye in the wall. `look` is where it's looking (canvas pixels), `lid` 0 open to 1 shut.
pub fn eye(c: &mut Canvas, at: Vec2, r: f32, look: Vec2, lid: f32, wide: f32, t: f32) {
    let to = look - at;
    let off = to.normalize_or_zero() * (to.length() * 0.12).min(r * 0.34);
    let iris = at + off;
    let ir = r * 0.5;
    let gap = |dx: f32| {
        // The lids: an almond that closes.
        let k = (1.0 - (dx / (r * 1.3)).powi(2)).max(0.0);
        k * r * 0.78 * (1.0 - lid)
    };
    let ri = (r * 1.75) as i32;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
            let (fx, fy) = (dx as f32, dy as f32);
            let e = gap(fx);
            let over = fy.abs() - e;
            let rim = (vec2(fx / 1.3, fy).length() / r - 0.5).max(0.0);
            if over >= 0.0 || fx.abs() > r * 1.3 {
                // The lids, in folds that follow the eye's shape.
                let d = if fx.abs() > r * 1.3 { over + (fx.abs() - r * 1.3) } else { over };
                if d < r * 0.62 {
                    let f = (d * 0.55 - (fx * 0.02).cos() * 2.0 + noise(fx * 0.06, fy * 0.06, 3) * 3.0).sin() * 0.5 + 0.5;
                    let base = mix(0x2c0c14, 0x7a3034, f);
                    let col = if d < 2.0 { mix(0x120408, 0xc87870, if fy < 0.0 { 0.1 } else { 0.55 }) } else { base };
                    c.blend(x, y, col, (1.0 - d / (r * 0.62)).powf(0.6));
                }
                continue;
            }
            let p = vec2(x as f32, y as f32) - iris;
            let d = p.length();
            // The white, which isn't: yellowed, bloodshot, shaded under the lid.
            let mut col = mix(0xb8a888, 0x6a4038, rim.min(1.0));
            let ang = fy.atan2(fx);
            if noise(ang * 9.0, vec2(fx, fy).length() * 0.06, 8) > 0.72 {
                col = mix(col, 0x8a1820, 0.55);
            }
            if d < ir {
                let a = p.y.atan2(p.x);
                let fibre = noise(a * 14.0, d * 0.09, 5);
                let k = d / ir;
                col = mix(mix(0x9affe8, 0x18a890, (k * 1.2).min(1.0)), 0x04302c, fibre * 0.75);
                if k > 0.9 {
                    col = 0x04181a;
                }
                // A slit, wider when it sees something it likes.
                let slit = ir * (0.10 + 0.22 * wide) * (1.0 - (p.y / (ir * 0.86)).powi(2)).max(0.0).sqrt();
                if p.x.abs() < slit {
                    col = 0x020406;
                } else if p.x.abs() < slit + 1.5 {
                    col = mix(col, 0xd8fff0, 0.5);
                }
            }
            let shade = 1.0 - (1.0 - over.abs() / (r * 0.3)).max(0.0) * if fy < 0.0 { 0.65 } else { 0.25 };
            c.put(x, y, mul(col, shade));
        }
    }
    if lid < 0.6 {
        for (o, s, a) in [(vec2(-0.3, -0.34), 0.13, 0.95), (vec2(0.18, 0.2), 0.05, 0.6)] {
            c.blend_disc(at + off * 0.4 + o * r, r * s, 0xf4fffa, a);
        }
    }
    let _ = t;
}

/// A wall of the ship seen close: folds that breathe, veins with light going along them.
pub fn wall(c: &mut Canvas, t: f32, dim: f32) {
    c.ox = 0;
    c.oy = 0;
    let breathe = (t * 0.7).sin() * 3.0;
    let (w, h) = (c.w, c.h);
    // Grown once (it's far too dear to grow every frame), then only stretched as it breathes.
    // Every other pixel in x is enough for something this soft.
    let grown = still(0, w / 2, h + 8, |x, y| {
        let v = vec2((x * 2) as f32 / w as f32 - 0.5, (y - 4) as f32 / h as f32 - 0.5).length();
        mul(tissue((x * 2) as f32, (y - 4) as f32, 77), 1.15 - v * 0.9)
    });
    for x in 0..w / 2 {
        let off = 4.0 + breathe * (x as f32 * 0.026).sin();
        let (o, f) = (off.floor() as i32, off.fract());
        for y in 0..h {
            let a = grown[((y + o) * (w / 2) + x) as usize];
            let b = grown[((y + o + 1).min(h + 7) * (w / 2) + x) as usize];
            let p = mul(mix(a, b, f), dim);
            let i = (y * w + x * 2) as usize;
            c.px[i] = p;
            c.px[i + 1] = p;
        }
    }
    for k in 0..7 {
        let y0 = 30.0 + k as f32 * 52.0;
        let mut y = y0;
        let pulse = (t * 0.35 + k as f32 * 0.37).fract() * (c.w as f32 + 120.0) - 60.0;
        for x in 0..c.w {
            y += (noise(x as f32 * 0.03, k as f32 * 9.0, 31) - 0.5) * 1.6;
            let near = (1.0 - (x as f32 - pulse).abs() / 50.0).max(0.0);
            c.blend(x, y as i32, 0x2a0810, 0.7);
            c.blend(x, y as i32 + 1, 0x8a3038, 0.35);
            if near > 0.0 {
                c.blend(x, y as i32, 0x40e0c8, near * 0.7);
            }
        }
    }
}

/// Where each organ is in the body behind EVOLVE (canvas pixels), in the order of `SKILLS`.
pub const ORGANS: [(f32, f32); 13] = [
    (146.0, 108.0), // chitin: the shoulder plate
    (128.0, 150.0), // mass: the upper arm
    (237.0, 104.0), // shell: the carapace on the other shoulder
    (168.0, 178.0), // mend: the liver
    (172.0, 284.0), // stride: the calf
    (254.0, 146.0), // coil: the tendon in the striking arm
    (207.0, 184.0), // glut: the stomach
    (190.0, 138.0), // resonance: the heart
    (190.0, 212.0), // predator: the gut
    (110.0, 204.0), // grip: the hand
    (216.0, 246.0), // hide: the skin of the thigh
    (190.0, 92.0),  // reflex: the top of the spine
    (190.0, 50.0),  // parasite: the brain
];

/// You, opened up on the slab. `tiers` is how grown each organ is (0-1), `can` whether it could be
/// fed now, `sel` the one being looked at.
pub fn body(c: &mut Canvas, tiers: &[f32], can: &[bool], sel: usize, t: f32) {
    let beat = ((t * 1.15).fract() * 6.283).sin().max(0.0).powi(4);
    let o = |k: usize| vec2(ORGANS[k].0, ORGANS[k].1);
    let v = |x: f32, y: f32| vec2(x, y);
    // The slab, with a drain.
    let slab = still(1, 232, 318, |x, y| mix(0x171c22, 0x232a30, noise((x + 74) as f32 * 0.05, (y + 24) as f32 * 0.05, 4)));
    for y in 24..342 {
        for x in 74..306 {
            let e = (x - 74).min(305 - x).min(y - 24).min(341 - y);
            let col = slab[((y - 24) * 232 + x - 74) as usize];
            c.blend(x, y, if e < 2 { 0x3c464c } else if e < 4 { 0x0c1014 } else { col }, 0.96);
        }
    }
    // What's run out of you.
    let pool = still(2, 220, 280, |x, y| {
        let (fx, fy) = ((x + 80) as f32, (y + 60) as f32);
        let k = vec2((fx - 190.0) / 92.0, (fy - 200.0) / 130.0).length() + fbm(fx * 0.04, fy * 0.04, 9) * 0.9;
        if k > 1.15 { 0 } else if k > 1.1 { 0x0a3030 } else { 0x0c2426 }
    });
    for y in 60..340 {
        for x in 80..300 {
            let col = pool[((y - 60) * 220 + x - 80) as usize];
            if col != 0 {
                c.blend(x, y, col, 0.75);
            }
        }
    }
    let shell = 0x1c262c;
    let rim = Some(0x4a6a72);
    let meat = 0x6a242c;
    // Limbs: shell where it's shut, muscle where it's been opened.
    let limb = |c: &mut Canvas, a: Vec2, b: Vec2, ra: f32, rb: f32, open: bool| {
        c.capsule(a, b, ra, rb, shell, rim);
        if open {
            c.capsule(a, b, ra * 0.62, rb * 0.62, 0x3a1016, None);
            c.capsule(a, b, ra * 0.5, rb * 0.5, meat, Some(0xb05a58));
            let n = (b - a).length() as i32 / 5;
            let along = (b - a) / n.max(1) as f32;
            let perp = vec2(-along.y, along.x).normalize_or_zero();
            for k in 1..n {
                let p = a + along * k as f32;
                c.line(p - perp * ra * 0.34, p + perp * ra * 0.34 + along * 0.5, 0x8a3a3c, 0.7);
            }
        }
    };
    limb(c, v(166.0, 226.0), v(158.0, 276.0), 15.0, 11.0, false);
    limb(c, v(158.0, 262.0), v(172.0, 326.0), 11.0, 6.0, true);
    limb(c, v(214.0, 226.0), v(222.0, 276.0), 15.0, 11.0, true);
    limb(c, v(222.0, 270.0), v(214.0, 326.0), 10.0, 6.0, false);
    limb(c, v(152.0, 108.0), v(124.0, 166.0), 13.0, 9.0, true);
    limb(c, v(124.0, 166.0), v(110.0, 212.0), 9.0, 6.0, false);
    limb(c, v(228.0, 108.0), v(256.0, 160.0), 13.0, 9.0, true);
    limb(c, v(256.0, 160.0), v(270.0, 210.0), 9.0, 6.0, true);
    for (h, s) in [(v(108.0, 214.0), -1.0f32), (v(272.0, 212.0), 1.0)] {
        for k in 0..4 {
            let a = 1.57 + (k as f32 - 1.5) * 0.28 - s * 0.15;
            let m = h + Vec2::from_angle(a) * 13.0;
            c.capsule(h, m, 2.6, 2.0, shell, rim);
            c.capsule(m, m + Vec2::from_angle(a + s * 0.35) * 11.0, 2.0, 0.8, 0x34464e, rim);
        }
    }
    // Feet.
    for x in [172.0, 214.0] {
        for k in -1..=1 {
            c.capsule(v(x, 324.0), v(x + k as f32 * 6.0, 336.0), 3.0, 1.2, shell, rim);
        }
    }
    // The trunk, cut down the middle and pinned back.
    c.capsule(v(190.0, 116.0), v(190.0, 218.0), 44.0, 30.0, shell, rim);
    for y in 104..232 {
        let k = (y - 104) as f32 / 128.0;
        let half = (31.0 * (std::f32::consts::PI * (k * 0.92 + 0.06)).sin().powf(0.45)) as i32;
        for x in -half..=half {
            let d = half - x.abs();
            let col = if d < 2 { 0xb86a60 } else if d < 5 { 0x7a2c30 } else { mix(0x1e080e, 0x3a1218, noise(x as f32 * 0.14, y as f32 * 0.14, 6)) };
            c.put(190 + x, y, col);
        }
        // The flaps of skin, folded out.
        if (112..214).contains(&y) {
            let f = 6 + (noise(y as f32 * 0.09, 2.0, 3) * 7.0) as i32;
            for x in 0..f {
                let col = if x == f - 1 { 0xc88478 } else { mix(0x5a2028, 0x8a4040, x as f32 / f as f32) };
                c.put(190 - half - x, y, col);
                c.put(190 + half + x, y, mul(col, 0.8));
            }
        }
    }
    // Pins.
    for (x, y) in [(151.0, 122.0), (229.0, 122.0), (152.0, 200.0), (228.0, 200.0)] {
        c.line(v(x, y), v(x + (x - 190.0) * 0.16, y - 9.0), 0xc8d0d4, 1.0);
        c.disc(v(x + (x - 190.0) * 0.16, y - 9.0), 2.0, 0x40e0c8);
    }
    // Spine, and ribs sawn short.
    for k in 0..17 {
        let y = 106.0 + k as f32 * 7.2;
        c.capsule(v(187.0, y), v(193.0, y), 2.4, 2.4, 0x8a8a7c, Some(0xd8d8c0));
    }
    for k in 0..6 {
        let y = 116.0 + k as f32 * 9.0;
        for s in [-1.0f32, 1.0] {
            let out = 26.0 - (k as f32 - 2.0).abs() * 1.6;
            let mut a = v(190.0 + s * 5.0, y);
            for j in 1..=5 {
                let f = j as f32 / 5.0;
                let b = v(190.0 + s * (5.0 + out * f), y + (f * 2.4).sin() * 5.0 - breath(t) * f);
                c.capsule(a, b, 1.7, 1.5, 0x9a9a88, Some(0xe4e4cc));
                a = b;
            }
            c.put(a.x as i32, a.y as i32, 0xc02830);
        }
    }
    // Neck and head: long, eyeless from here except for the two slits.
    c.capsule(v(190.0, 104.0), v(190.0, 80.0), 10.0, 9.0, shell, rim);
    c.capsule(v(190.0, 100.0), v(190.0, 82.0), 5.0, 5.0, meat, Some(0xb05a58));
    c.capsule(v(190.0, 70.0), v(190.0, 48.0), 17.0, 21.0, shell, rim);
    c.capsule(v(190.0, 50.0), v(190.0, 46.0), 14.0, 14.0, 0x2a0a12, None);
    for s in [-1.0f32, 1.0] {
        c.capsule(v(190.0 + s * 5.0, 77.0), v(190.0 + s * 13.0, 71.0), 1.6, 1.0, 0x40e0c8, None);
        c.capsule(v(190.0 + s * 18.0, 56.0), v(190.0 + s * 30.0, 34.0), 4.0, 1.2, 0x2a363c, rim);
        c.capsule(v(190.0 + s * 5.0, 88.0), v(190.0 + s * 9.0, 95.0), 1.6, 0.8, 0x34464e, None);
    }
    // Everything is plumbed to the heart; what you've fed is lit.
    let heart = o(7);
    for k in 0..ORGANS.len() {
        if k == 7 {
            continue;
        }
        let e = o(k);
        let bend = vec2((e.y - heart.y) * 0.22, (heart.x - e.x) * 0.18) * if k % 2 == 0 { 1.0 } else { -1.0 };
        let mid = (heart + e) * 0.5 + bend;
        let n = 40;
        let mut a = heart;
        for j in 1..=n {
            let f = j as f32 / n as f32;
            let b = heart * (1.0 - f) * (1.0 - f) + mid * 2.0 * f * (1.0 - f) + e * f * f;
            c.line(a, b, 0x2c0810, 1.0);
            c.line(a + vec2(0.0, 1.0), b + vec2(0.0, 1.0), 0x5a1820, 0.8);
            let lit = tiers.get(k).copied().unwrap_or(0.0);
            if lit > 0.0 {
                let wave = 1.0 - ((f - (t * 0.6 + k as f32 * 0.13).fract()).abs() * 6.0).min(1.0);
                c.line(a, b, 0x40e0c8, 0.25 + 0.35 * lit + 0.4 * wave);
            }
            if k == sel {
                c.line(a, b, 0xf0e4d0, 0.35);
            }
            a = b;
        }
    }
    for k in 0..ORGANS.len() {
        let lit = tiers.get(k).copied().unwrap_or(0.0);
        let on = k == sel;
        let r = 6.0 + 4.0 * lit + if k == 7 { 3.0 + beat * 2.0 } else { 0.0 } + if on { 1.5 } else { 0.0 };
        organ(c, o(k), r, k, lit, t);
        if can.get(k).copied().unwrap_or(false) && !on {
            // Hungry, and you can afford it.
            let a = (t * 3.0 + k as f32).sin() * 0.25 + 0.4;
            ring(c, o(k), r + 3.0, 0x40e0c8, a, 0.0, 6.283);
        }
        if on {
            let q = t * 1.4;
            for j in 0..3 {
                let a0 = q + j as f32 * 2.094;
                ring(c, o(k), r + 5.0, 0xf4ead8, 0.95, a0, a0 + 1.3);
            }
        }
    }
}

fn breath(t: f32) -> f32 {
    (t * 1.3).sin() * 1.2
}

fn ring(c: &mut Canvas, at: Vec2, r: f32, col: u32, a: f32, a0: f32, a1: f32) {
    let n = (r * (a1 - a0)) as i32 + 1;
    for k in 0..=n {
        let q = at + Vec2::from_angle(a0 + (a1 - a0) * k as f32 / n as f32) * r;
        c.blend(q.x as i32, q.y as i32, col, a);
    }
}

/// One organ: lobed, wet, greyer the less it's been fed.
fn organ(c: &mut Canvas, at: Vec2, r: f32, kind: usize, lit: f32, t: f32) {
    let hues = [0x9aa8a0u32, 0x9a3038, 0x7a8a90, 0x7a2a20, 0xa04038, 0xc0a878, 0xb06a50, 0xb01c28, 0xa8605c, 0x8a3a40, 0x5a6a68, 0xd0c8a0, 0xc08088];
    let hue = mix(0x4a3a3c, hues[kind % hues.len()], 0.35 + 0.65 * lit);
    let ri = r as i32 + 3;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            let p = vec2(dx as f32, dy as f32);
            let a = p.y.atan2(p.x);
            let lob = 1.0 + ((a * (2.0 + (kind % 3) as f32) + kind as f32).sin() * 0.13) + (t * 2.0 + kind as f32 + a).sin() * 0.03;
            let d = p.length() / (r * lob);
            if d > 1.12 {
                continue;
            }
            let (x, y) = ((at.x + p.x) as i32, (at.y + p.y) as i32);
            if d > 1.0 {
                c.put(x, y, 0x10050a);
                continue;
            }
            let n = noise(p.x * 0.35 + kind as f32 * 9.0, p.y * 0.35, 12);
            let lightk = 0.75 - (p.x + p.y) / (r * 3.2) - d * d * 0.25;
            let mut col = mul(hue, lightk.clamp(0.25, 1.25));
            // Folds for the brain and gut; fibres for muscle.
            let fold = match kind {
                12 | 8 => ((p.x * 0.9 + (p.y * 0.8).sin() * 1.8).sin() * (p.y * 0.7).cos()).abs() < 0.22,
                1 | 4 | 5 | 9 => (p.x + p.y * 0.5) as i32 % 3 == 0,
                _ => n > 0.72,
            };
            if fold {
                col = mul(col, 0.62);
            }
            if lit > 0.0 && n < 0.24 + lit * 0.12 {
                col = mix(col, 0x40e0c8, 0.6);
            }
            c.put(x, y, col);
        }
    }
    c.blend_disc(at + vec2(-r * 0.35, -r * 0.4), (r * 0.2).max(1.0), 0xffece4, 0.8);
}

/// Where a power's jar stands (canvas pixels: centre of its base), nine on two shelves.
pub fn jar_at(k: usize) -> Vec2 {
    if k < 5 { vec2(66.0 + 58.0 * k as f32, 166.0) } else { vec2(95.0 + 58.0 * (k - 5) as f32, 292.0) }
}

/// What you took, kept. `have` which powers you own, `tiers` 0-3.
pub fn jars(c: &mut Canvas, have: &[bool], tiers: &[u8], sel: usize, t: f32) {
    for y in [166, 292] {
        // A shelf: cartilage.
        for x in 30..338 {
            let w = (noise(x as f32 * 0.05, y as f32, 3) * 3.0) as i32;
            for j in 0..9 + w {
                c.put(x, y + j, if j == 0 { 0xc8a898 } else { mix(0x7a4a44, 0x2a1016, j as f32 / 11.0) });
            }
        }
    }
    for (k, kind) in RKind::POWERS.iter().enumerate() {
        let at = jar_at(k);
        let got = have.get(k).copied().unwrap_or(false);
        let tier = tiers.get(k).copied().unwrap_or(0);
        let on = k == sel && got;
        let (w, h) = (20, 82);
        let (_, accent, _) = kind.colors();
        for y in 0..h {
            for x in -(w as i32)..=w {
                let edge = x.abs() == w || y == h - 1 && x.abs() < w - 1;
                let (px, py) = (at.x as i32 + x, at.y as i32 - 1 - y);
                let shine = x == -w + 4 && y > 14 && y < h - 12;
                if edge || shine {
                    c.blend(px, py, if on { 0xf4ead8 } else { 0x8ab0a8 }, if shine { 0.5 } else { 0.85 });
                } else if y < h - 12 {
                    let fluid = if got { mix(0x0c2a26, accent, 0.18 + 0.1 * tier as f32) } else { 0x0c1212 };
                    c.blend(px, py, mul(fluid, 0.7 + 0.5 * y as f32 / h as f32), 0.9);
                } else {
                    c.blend(px, py, 0x141a1c, 0.7);
                }
            }
        }
        c.rect(at.x as i32 - w - 2, at.y as i32 - h - 7, w * 2 + 5, 7, if got { 0x5a2a2c } else { 0x2a2224 });
        c.rect(at.x as i32 - w - 2, at.y as i32 - h - 7, w * 2 + 5, 1, 0xb87a70);
        if !got {
            continue;
        }
        let mid = at + vec2(0.0, -38.0 + (t * 0.9 + k as f32).sin() * 3.0);
        for b in 0..5 {
            let by = (t * 16.0 + (b * 23 + k as i32 * 11) as f32) % 66.0;
            c.blend((at.x as i32) - 14 + (hash2(b, k as i32, 2) % 28) as i32, at.y as i32 - 4 - by as i32, 0xd8fff0, 0.5);
        }
        trophy(c, mid, k, 8.0 + 2.0 * tier as f32, accent, t);
        for j in 0..3 {
            let lit = j < tier as i32;
            c.disc(at + vec2(-8.0 + 8.0 * j as f32, 5.0), 2.0, if lit { 0x40e0c8 } else { 0x1c0a10 });
        }
    }
}

/// The part of each supe that did it.
pub fn trophy(c: &mut Canvas, at: Vec2, k: usize, r: f32, accent: u32, t: f32) {
    let v = |x: f32, y: f32| at + vec2(x, y) * r / 10.0;
    match k {
        // Paragon: a pair of lungs. Clap.
        0 => {
            c.capsule(v(0.0, -12.0), v(0.0, -4.0), 1.8, 1.6, 0xc8b0a0, None);
            let s = 1.0 + (t * 2.0).sin() * 0.06;
            c.capsule(v(-5.0, -3.0), v(-6.5, 8.0), 4.0 * s, 5.0 * s, 0xa05058, Some(0xe0a0a0));
            c.capsule(v(5.0, -3.0), v(6.5, 8.0), 4.0 * s, 5.0 * s, 0x90464e, Some(0xe0a0a0));
        }
        // Bulwark: a fist, skin like slate.
        1 => {
            c.capsule(v(0.0, 12.0), v(0.0, 2.0), 4.5, 6.0, 0x6a6e76, Some(0xb0b4bc));
            for j in 0..4 {
                c.capsule(v(-6.0 + 4.0 * j as f32, -2.0), v(-6.0 + 4.0 * j as f32, -7.0), 2.4, 2.4, 0x7c8088, Some(0xc0c4cc));
            }
        }
        // Blitz: a heart, far too fast.
        2 => {
            let s = 1.0 + (t * 16.0).sin() * 0.12;
            c.capsule(v(-3.0, -3.0), v(1.0, 8.0), 6.0 * s, 2.5 * s, 0xb82020, Some(0xff8060));
            c.capsule(v(3.5, -3.0), v(1.0, 8.0), 5.4 * s, 2.5 * s, 0xa01820, Some(0xff8060));
            c.capsule(v(1.0, -7.0), v(4.0, -13.0), 1.8, 1.4, 0xd06050, None);
        }
        // Lumen: an eye, still lit.
        3 => {
            c.disc(at, r * 0.85, 0xf0f0ea);
            c.disc(v(2.0, 0.0), r * 0.45, accent);
            c.disc(v(3.0, 0.0), r * 0.2, 0x04181c);
            c.capsule(v(-8.0, 1.0), v(-14.0, 9.0), 1.6, 0.8, 0xc05050, None);
            for j in 0..8 {
                c.glow_line(v(6.0, 0.0), v(6.0 + 8.0 * ((t * 5.0 + j as f32).sin() * 0.5 + 0.5), j as f32 - 4.0), accent, 0.6);
            }
        }
        // Gravitas: an inner ear, heavier than it should be.
        4 => {
            for j in 0..46 {
                let a = j as f32 * 0.3 + t * 0.4;
                let q = at + Vec2::from_angle(a) * (r * (1.05 - j as f32 / 52.0));
                c.disc(q, 2.0, mix(0x4a3a7a, 0xc8a8ff, j as f32 / 46.0));
            }
        }
        // Static: a tongue, forked, sparking.
        5 => {
            c.capsule(v(0.0, -10.0), v(1.0, 4.0), 5.0, 4.0, 0xb05060, Some(0xf0a0a8));
            c.capsule(v(0.0, 3.0), v(-5.0, 12.0), 3.0, 0.9, 0xb05060, None);
            c.capsule(v(1.0, 3.0), v(6.0, 12.0), 3.0, 0.9, 0xa04858, None);
            if (t * 9.0) as i32 % 3 == 0 {
                c.glow_line(v(-5.0, 12.0), v(6.0, 12.0 - 4.0 * (t * 31.0).sin()), accent, 0.7);
            }
        }
        // Riptide: gills.
        6 => {
            for j in 0..5 {
                let x = -8.0 + 4.0 * j as f32;
                let w = (t * 2.0 + j as f32 * 0.6).sin() * 1.6;
                c.capsule(v(x, -9.0), v(x + w, 9.0), 1.8, 0.8, 0x9a3040, Some(0xf0b0b0));
            }
            c.capsule(v(-10.0, -10.0), v(10.0, -10.0), 2.0, 2.0, 0xc0a090, Some(0xf0e0d0));
        }
        // Regal: a jaw, with one gold tooth.
        7 => {
            c.capsule(v(-9.0, -7.0), v(-6.0, 5.0), 2.6, 2.8, 0xc8bca4, Some(0xf4ecd8));
            c.capsule(v(9.0, -7.0), v(6.0, 5.0), 2.6, 2.8, 0xb0a48e, Some(0xf4ecd8));
            c.capsule(v(-6.0, 6.0), v(6.0, 6.0), 3.0, 3.0, 0xc8bca4, Some(0xf4ecd8));
            for j in 0..6 {
                c.rect((v(-6.5 + 2.4 * j as f32, 0.0)).x as i32, v(0.0, 0.5).y as i32, 2, 3, if j == 4 { accent } else { 0xf4f0e0 });
            }
        }
        // Pontifex: vocal cords, burning.
        _ => {
            c.capsule(v(-4.0, -11.0), v(-4.0, 11.0), 3.0, 3.0, 0xb06a50, Some(0xf0c090));
            c.capsule(v(4.0, -11.0), v(4.0, 11.0), 3.0, 3.0, 0x9a5a44, Some(0xf0c090));
            for j in 0..14 {
                let y = 10.0 - ((t * 22.0 + j as f32 * 5.0) % 24.0);
                c.glow(v((j as f32 * 2.3 + t * 3.0).sin() * 3.0, y).x as i32, v(0.0, y).y as i32, accent, 0.8);
            }
        }
    }
}
