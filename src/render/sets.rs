//! Drawing the set pieces (`sim/setpiece.rs`): trains, airliners, the big wheel, GOLIATH, and the
//! fight in orbit. Everything here is drawn in code, straight into the 640x360 buffer.

use super::draw::*;
use super::figs;
use super::Frame;
use crate::rng::hash2;
use crate::sim::game::Game;
use crate::sim::setpiece::*;
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

/// Paint a rotated box: `f(u, v)` gives the colour at `u` along and `v` down from its middle.
fn boxed(c: &mut Canvas, at: Vec2, ang: f32, w: f32, h: f32, f: impl Fn(f32, f32) -> Option<(u32, bool)>) {
    let s = c.to_screen(at);
    let (sn, cs) = ang.sin_cos();
    let rx = (w * cs).abs() * 0.5 + (h * sn).abs() * 0.5 + 1.0;
    let ry = (w * sn).abs() * 0.5 + (h * cs).abs() * 0.5 + 1.0;
    for y in ((s.y - ry) as i32).max(0)..=((s.y + ry) as i32).min(c.h - 1) {
        for x in ((s.x - rx) as i32).max(0)..=((s.x + rx) as i32).min(c.w - 1) {
            let (dx, dy) = (x as f32 + 0.5 - s.x, y as f32 + 0.5 - s.y);
            let (u, v) = (dx * cs + dy * sn, -dx * sn + dy * cs);
            if let Some((col, glow)) = f(u, v) {
                c.put(x, y, col);
                if glow {
                    c.mark_emit(x, y);
                }
            }
        }
    }
}

/// A carriage's side: 0 the town tram, 1 freight, 2 the royal train.
fn carriage(u: f32, v: f32, w: f32, h: f32, look: u8, n: i32, wreck: bool) -> Option<(u32, bool)> {
    let (hw, hh) = (w * 0.5, h * 0.5);
    if u.abs() > hw - 1.0 || v.abs() > hh {
        return None;
    }
    // Wheels under a skirt.
    if v > hh - 6.0 {
        for wx in [-0.72f32, -0.48, 0.48, 0.72] {
            let d = vec2(u - wx * hw, v - (hh - 5.0)).length();
            if d < 5.0 {
                return Some((if d < 1.8 { 0x8a8a90 } else { 0x1c1c20 }, false));
            }
        }
        return if v < hh - 3.0 && u.abs() < hw - 6.0 { Some((0x242428, false)) } else { None };
    }
    let (body, band, glass) = match look {
        1 => ([0x8a4630, 0x2f5a78, 0x6a6e3a, 0x7a7a80, 0x8a4630][(n % 5) as usize], 0, false),
        2 => (0x5c1020, 0xd8b050, true),
        3 => (0xd4d0c6, 0x7a2a5a, true),
        _ => (0xe8dfc4, 0x1f5a44, true),
    };
    // Rounded roof corners.
    let e = (u.abs() - (hw - 6.0)).max(0.0);
    let r = (-v - (hh - 6.0)).max(0.0);
    if e * e + r * r > 36.0 {
        return None;
    }
    if v < -hh + 3.0 {
        return Some((mul(if look == 1 { body } else { 0x9a9c9c }, 0.8), false));
    }
    if look == 1 {
        // Corrugated steel, a stencilled panel, streaks of rust.
        let rib = (u.rem_euclid(5.0) < 1.4) as i32 as f32;
        let rust = hash2(u as i32 / 2, n, 9) % 11 == 0 && v > 0.0;
        return Some((mul(if rust { 0x5a3018 } else { body }, 1.0 - 0.22 * rib), false));
    }
    let win = v > -hh + 7.0 && v < -hh + 19.0;
    if win && glass {
        let cell = u.rem_euclid(17.0);
        if cell > 3.0 && u.abs() < hw - 5.0 {
            if wreck {
                let broken = hash2(u as i32 / 3, v as i32 / 3, n as u32) % 3 == 0;
                return Some((if broken { 0x0c0c10 } else { 0x46565c }, false));
            }
            // Someone at most of the windows.
            let id = (u / 17.0).floor() as i32;
            let head = vec2(cell - 10.0, v + hh - 14.0).length() < 3.0 || (cell - 10.0).abs() < 4.0 && v > -hh + 16.0;
            let there = hash2(id, n, 3) % 4 != 0;
            return Some((if head && there { 0x3a2c28 } else { 0xffe8b0 }, true));
        }
    }
    if v > -hh + 21.0 && v < -hh + 25.0 {
        return Some((band, false));
    }
    Some((mul(body, if v > 6.0 { 0.82 } else { 1.0 }), false))
}

fn train(f: &mut Frame, b: &Big) {
    let c = &mut f.c;
    let mid = b.pos.y - CAR_H * 0.5;
    for k in 0..5 {
        let x = b.pos.x - b.dir * (CAR_W * (k as f32 + 0.5));
        if (x - c.ox as f32 - 320.0).abs() > 420.0 {
            continue;
        }
        let bump = ((b.pos.x * 0.05 + k as f32 * 1.7).sin() * 0.8).round();
        let dir = b.dir;
        boxed(c, vec2(x, mid + bump), 0.0, CAR_W, CAR_H, |u, v| {
            let (uu, first) = (u * dir, k == 0);
            // The cab: a raked windscreen and a lamp.
            if first && uu > CAR_W * 0.5 - 14.0 {
                let slope = (-v - 4.0).max(0.0) * 0.45;
                if uu > CAR_W * 0.5 - 1.0 - slope {
                    return None;
                }
                if v > -13.0 && v < -2.0 && uu > CAR_W * 0.5 - 13.0 {
                    return Some((0x9ad0e0, true));
                }
                if v > 4.0 && v < 9.0 && uu > CAR_W * 0.5 - 6.0 {
                    return Some((0xfff4c0, true));
                }
            }
            carriage(u, v, CAR_W, CAR_H, b.variant, k, false)
        });
        // Couplings.
        if k > 0 {
            c.wrect(x + b.dir * CAR_W * 0.5 - 2.0, b.pos.y - 12.0, 4.0, 4.0, 0x18181c);
        }
    }
    if b.variant == 2 {
        // The arms on the nose, and a little flag.
        let n = vec2(b.pos.x - b.dir * 10.0, b.pos.y - CAR_H - 1.0);
        c.capsule(n, n - vec2(0.0, 9.0), 0.6, 0.6, 0xd8b050, None);
        c.wrect(n.x - if b.dir > 0.0 { 8.0 } else { 0.0 }, n.y - 9.0, 8.0, 5.0, 0xb01828);
    }
    // The lamp, down the street.
    let s = c.to_screen(b.pos - vec2(0.0, 14.0));
    for k in 0..7 {
        let d = 14.0 + k as f32 * 30.0;
        f.add_light(s.x + b.dir * d, s.y, 0xfff0c0, 340.0 - 40.0 * k as f32, 26.0 + 5.0 * k as f32);
    }
    for k in 0..5 {
        f.add_light(s.x - b.dir * (52.0 + CAR_W * k as f32), s.y - 8.0, 0xffe0a0, 150.0, 46.0);
    }
}

/// An airliner from the side. `u` runs nose to tail (nose at +), `v` down.
fn liner(u: f32, v: f32, look: u8, t: f32) -> Option<(u32, bool)> {
    let hl = PLANE_L * 0.5;
    if look == 2 {
        // A lunar lander: foil, a drum of a body, legs and a bell.
        let (u, v) = (u, v);
        if u.abs() < 44.0 && v > -20.0 && v < 10.0 && u.abs() + v.abs() * 0.5 < 48.0 {
            let foil = hash2((u / 3.0) as i32, (v / 3.0) as i32, 5) % 4;
            if v < -8.0 {
                let win = (u.abs() - 14.0).abs() < 5.0 && v > -17.0 && v < -11.0;
                return Some((if win { 0xffe0a0 } else { 0xb8bcc4 }, win));
            }
            return Some(([0xc89030, 0xe0b050, 0xa87020, 0xd8a040][foil as usize], false));
        }
        for s in [-1.0f32, 1.0] {
            let leg = s * (40.0 + (v - 4.0) * 0.8);
            if v >= 4.0 && v < 24.0 && (u - leg).abs() < 1.6 || v >= 23.0 && v < 26.0 && (u - s * 56.0).abs() < 8.0 {
                return Some((0x8a8e96, false));
            }
        }
        if v >= 10.0 && v < 19.0 && u.abs() < 5.0 + (v - 10.0) * 0.8 {
            return Some((0x4a4a50, false));
        }
        return None;
    }
    let (body, stripe) = if look == 1 { (0x6a7078, 0x3a4048) } else { (0xeef0f0, 0xb82030) };
    // The body: round nose, a tail swept up.
    let half = if u > hl - 26.0 { 11.0 * (1.0 - ((u - (hl - 26.0)) / 26.0).powi(2)).max(0.0).sqrt() } else if u < -hl + 60.0 { 11.0 * ((u + hl) / 60.0).max(0.0).powf(0.6) } else { 11.0 };
    let lift = if u < -hl + 60.0 { -5.0 * (1.0 - (u + hl) / 60.0) } else { 0.0 };
    let w = v - lift;
    // The wing, near side: a swept slab below the middle, with two engines under it.
    let wing = u > -34.0 && u < 26.0 && v > 5.0 + (26.0 - u) * 0.05 && v < 10.0 + (26.0 - u) * 0.12;
    if wing {
        return Some((mul(body, 0.72), false));
    }
    for ex in [16.0f32, -10.0] {
        let e = u - ex;
        if e.abs() < 11.0 && (v - 17.0).abs() < 5.0 {
            if e < -8.0 {
                // Burning at the back.
                return Some((if (t * 21.0 + ex).sin() > 0.0 { 0xffb040 } else { 0xff6020 }, true));
            }
            return Some((if e > 8.0 { 0x202428 } else { mul(stripe, 0.9) }, false));
        }
    }
    // The fin.
    if u < -hl + 44.0 && u > -hl + 2.0 && v < -8.0 && v > -40.0 && u < -hl + 44.0 + (v + 8.0) * 0.8 && u > -hl + 4.0 + (v + 8.0) * 0.25 {
        let dot = vec2(u + hl - 14.0, v + 26.0).length() < 5.0 && look == 0;
        return Some((if dot { 0xf4f0e0 } else { stripe }, false));
    }
    if u.abs() > hl || w.abs() > half {
        return None;
    }
    if look == 0 {
        if u > hl - 20.0 && u < hl - 8.0 && w < -2.0 && w > -8.0 {
            return Some((0x203848, false));
        }
        if u < hl - 30.0 && u > -hl + 40.0 && w > -4.0 && w < -0.5 && u.rem_euclid(6.0) > 2.5 {
            return Some((0xffe8b0, true));
        }
    }
    if w > 1.0 && w < 3.5 {
        return Some((stripe, false));
    }
    Some((mul(body, 1.0 - 0.28 * ((w + 4.0) / 15.0).max(0.0)), false))
}

fn plane(f: &mut Frame, b: &Big, t: f32) {
    let ang = b.ang;
    let (dir, look) = (b.dir, b.variant);
    boxed(&mut f.c, b.pos - vec2(0.0, 6.0), ang, PLANE_L + 4.0, 74.0, |u, v| liner(u * dir, v + 6.0, look, t));
    if look == 0 {
        // "PEYLE AIR" along the side, when it's near enough level to read.
        if ang.abs() < 0.12 {
            let s = f.c.to_screen(b.pos + vec2(28.0 * dir - 18.0, -10.0));
            f.c.text(s.x as i32, s.y as i32, "PEYLE AIR", 0x202838, 1, false);
        }
    }
    let s = f.c.to_screen(b.pos);
    for k in -2..=2 {
        f.add_light(s.x + k as f32 * 44.0, s.y, 0xffc080, 170.0, 44.0);
    }
    f.add_light(s.x, s.y + 16.0, 0xff8030, 380.0, 60.0);
}

/// A chunk of something wrecked.
fn part(c: &mut Canvas, p: &Part, n: i32, t: f32) {
    let (w, h, look) = (p.w, p.h, p.look);
    match look {
        0..=2 => boxed(c, p.pos, p.ang, w, h + 1.0, |u, v| carriage(u, v, w, h, look, n, true)),
        // Slices of airliner, nose first.
        10..=13 => {
            let off = PLANE_L * 0.5 - 28.0 - (look - 10) as f32 * 56.0;
            boxed(c, p.pos, p.ang, w, h.max(34.0), |u, v| {
                let jag = ((v * 0.9).sin() * 3.0).abs();
                if u.abs() > w * 0.5 - jag {
                    return None;
                }
                liner(u + off, v, 0, t).map(|(col, g)| (if g { 0x201c1c } else { mul(col, 0.62) }, false))
            })
        }
        20 | 21 => gondola(c, p.pos, p.ang, n),
        30..=32 => {
            let v0 = look - 30;
            let half = w;
            let side = if n % 2 == 0 { half * 0.5 } else { -half * 0.5 };
            boxed(c, p.pos, p.ang, w, h, |u, v| if u.abs() < w * 0.5 - ((v * 1.3).sin() * 2.0).abs() { slab_px(u - side, v, v0) } else { None })
        }
        50 | 51 => boxed(c, p.pos, p.ang, w, h, |u, v| {
            let jag = (hash2(u as i32 / 3, n, 4) % 4) as f32;
            if v.abs() > h * 0.5 - jag || u.abs() > w * 0.5 - (hash2(v as i32 / 3, n, 6) % 4) as f32 {
                return None;
            }
            let base = if look == 51 { 0x9a948a } else { 0x4a5038 };
            Some((mul(base, 0.8 + 0.08 * (hash2(u as i32 / 4, v as i32 / 4, n as u32) % 5) as f32), false))
        }),
        _ => {}
    }
}

/// Smooth value noise, 0-1.
fn noise(p: Vec2, seed: u32) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let s = f * f * (vec2(3.0, 3.0) - f * 2.0);
    let h = |x: f32, y: f32| (hash2(i.x as i32 + x as i32, i.y as i32 + y as i32, seed) % 1000) as f32 / 1000.0;
    let a = h(0.0, 0.0) + (h(1.0, 0.0) - h(0.0, 0.0)) * s.x;
    let b = h(0.0, 1.0) + (h(1.0, 1.0) - h(0.0, 1.0)) * s.x;
    a + (b - a) * s.y
}

fn gondola(c: &mut Canvas, at: Vec2, ang: f32, n: i32) {
    let col = [0xe04848, 0xe8b830, 0x40a0c8, 0x58b058, 0xd070b0][(n % 5) as usize];
    boxed(c, at + vec2(0.0, 6.0), ang, 17.0, 17.0, |u, v| {
        if v < -4.0 {
            // The canopy.
            return if u.abs() < 8.0 - (-v - 4.0) { Some((mul(col, 0.8), false)) } else { None };
        }
        if v < 1.0 {
            return if u.abs() > 6.0 && u.abs() < 7.5 { Some((0xd0d0d0, false)) } else if (u.abs() - 3.0).abs() < 1.6 && v > -3.0 { Some((0x3a2c28, false)) } else { None };
        }
        if u.abs() < 8.0 - (v - 4.0).max(0.0) * 0.5 && v < 8.0 { Some((col, false)) } else { None }
    });
}

fn wheel(f: &mut Frame, b: &Big, g: &Game, t: f32) {
    let c = &mut f.c;
    let gy = g.ground();
    if matches!(b.phase, BPhase::Wait) {
        // The A-frame it turns in.
        for s in [-1.0f32, 1.0] {
            c.capsule(b.pos, vec2(b.pos.x + s * 40.0, gy), 1.8, 2.6, 0x6a7480, Some(0x96a0aa));
        }
        c.capsule(vec2(b.pos.x - 22.0, gy - 44.0), vec2(b.pos.x + 22.0, gy - 44.0), 1.2, 1.2, 0x6a7480, None);
    }
    // Lying flat, it's a long low tangle.
    let flat = b.phase == BPhase::Wreck;
    let sq = if flat { 0.1 } else { 1.0 };
    let at = if flat { vec2(b.pos.x, gy - 8.0) } else { b.pos };
    let hit = b.hit > 0.0;
    let rim = |a: f32, r: f32| at + vec2(a.cos() * r, a.sin() * r * sq);
    for k in 0..10 {
        let a = b.ang + k as f32 * 0.6283;
        c.line(at, rim(a, WHEEL_R), if hit { 0xffffff } else { 0xb8c0c8 }, 0.95);
        c.line(rim(a, WHEEL_R - 12.0), rim(a + 0.6283, WHEEL_R), 0x8a929c, 0.8);
        c.line(rim(a, WHEEL_R), rim(a + 0.6283, WHEEL_R - 12.0), 0x8a929c, 0.8);
    }
    for r in [WHEEL_R, WHEEL_R - 1.0, WHEEL_R - 12.0] {
        let n = 90;
        for k in 0..n {
            let (a, b2) = (k as f32 / n as f32 * 6.2832, (k + 1) as f32 / n as f32 * 6.2832);
            c.line(rim(a, r), rim(b2, r), if hit { 0xffffff } else { 0xd8dee4 }, 1.0);
        }
    }
    // Bulbs.
    for k in 0..30 {
        let a = b.ang + k as f32 * 0.2094;
        let on = !flat && (k + (t * 6.0) as i32) % 3 != 0;
        let s = c.to_screen(rim(a, WHEEL_R - 6.0));
        if on {
            c.glow(s.x as i32, s.y as i32, [0xff5050, 0xffe060, 0x60d0ff][(k % 3) as usize], 1.0);
        } else {
            c.put(s.x as i32, s.y as i32, 0x4a4a50);
        }
    }
    c.disc(at, 7.0, 0x505a64);
    c.disc(at, 4.0, if hit { 0xffffff } else { 0xc84040 });
    for (n, p) in b.parts.iter().enumerate() {
        if p.look == 20 {
            // They hang upright, swinging with its speed.
            gondola(c, rim(b.ang + p.ang, WHEEL_R), (b.vel.x * 0.0012 + (t * 2.0 + n as f32).sin() * 0.06).clamp(-0.8, 0.8), n as i32);
        }
    }
    let s = f.c.to_screen(at);
    if !flat {
        for k in 0..6 {
            let a = k as f32 * 1.047;
            f.add_light(s.x + a.cos() * WHEEL_R, s.y + a.sin() * WHEEL_R, 0xffd090, 150.0, 40.0);
        }
    }
}

fn bell(c: &mut Canvas, b: &Big) {
    // A bell's profile, rung about its crown while it hangs, rolling once it's down.
    boxed(c, b.pos, b.ang, 40.0, 40.0, |u, v| {
        if v < -17.0 || v > 17.0 {
            return None;
        }
        let k = (v + 17.0) / 34.0;
        let half = 5.0 + 6.0 * (k * 1.4).min(1.0).powf(0.6) + 7.0 * ((k - 0.7) / 0.3).max(0.0).powi(2);
        if v > 13.0 && u.abs() < 3.0 {
            return Some((0x2a2420, false));
        }
        if u.abs() > half {
            return None;
        }
        let band = (v - 6.0).abs() < 1.0 || (v + 9.0).abs() < 0.8;
        let crack = (u - 4.0 - (v * 0.7).sin() * 1.4).abs() < 0.7 && v > 0.0;
        let lit = 1.12 - (u / half + 0.35).abs() * 0.55;
        Some((if crack { 0x201810 } else { mul(if band { 0x8a6428 } else { 0xb08838 }, lit) }, false))
    });
}

fn slab_px(u: f32, v: f32, variant: u8) -> Option<(u32, bool)> {
    let (w, h) = slab_size(variant);
    let (hw, hh) = (w * 0.5, h * 0.5);
    match variant {
        1 => {
            if u.abs() > hw || v.abs() > hh {
                return None;
            }
            let edge = u.abs() > hw - 2.0 || v.abs() > hh - 2.0;
            Some((mul(0xb04a28, if edge { 0.6 } else if u.rem_euclid(5.0) < 1.5 { 0.78 } else { 1.0 }), false))
        }
        2 => {
            if u.abs() > hw || v.abs() > hh || (u.abs() - hw + 6.0).max(0.0) + (v.abs() - hh + 6.0).max(0.0) > 7.0 {
                return None;
            }
            let win = u.rem_euclid(20.0) > 12.0 && v.abs() < 4.0;
            Some((if win { 0xffe0a0 } else { mul(0xc8ccd2, if u.rem_euclid(20.0) < 1.0 { 0.7 } else { 1.0 }) }, win))
        }
        _ => {
            // The top of a spire on its side of a block of tower: slates, a belfry arch, a cross.
            if v < -hh + 24.0 {
                let k = (v + hh) / 24.0;
                if k > 0.3 && u.abs() < (k - 0.3) / 0.7 * hw * 0.8 {
                    return Some((mul(0x4a5464, if (v.rem_euclid(4.0) < 1.0) || (u + v).rem_euclid(7.0) < 1.0 { 0.75 } else { 1.0 }), false));
                }
                if u.abs() < 1.0 && k <= 0.32 || (v + hh - 3.0).abs() < 1.0 && u.abs() < 4.0 {
                    return Some((0xe0c060, false));
                }
                return None;
            }
            if u.abs() > hw * 0.8 || v > hh {
                return None;
            }
            let arch = u.abs() < 7.0 && v > hh - 13.0;
            let joint = v.rem_euclid(5.0) < 1.0 || (u + if (v / 5.0).floor() as i32 % 2 == 0 { 0.0 } else { 5.0 }).rem_euclid(10.0) < 1.0;
            Some((if arch { 0x14141a } else { mul(0x9c948a, if joint { 0.78 } else { 1.0 }) }, false))
        }
    }
}

fn mast(f: &mut Frame, b: &Big, t: f32) {
    let c = &mut f.c;
    let down = b.phase == BPhase::Wreck;
    let k = if down { (b.t / 1.1).min(1.0).powi(2) } else { 0.0 };
    let up = Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + b.dir * k * 1.5);
    let side = up.perp();
    let col = if b.hit > 0.0 { 0xffffff } else { 0xa83a30 };
    let at = |h: f32, s: f32| b.pos + up * h + side * s * (7.0 - h * 0.035);
    for i in 0..13 {
        let (h0, h1) = (i as f32 * 10.0, i as f32 * 10.0 + 10.0);
        let cc = if i % 4 < 2 { col } else { 0xe8e4dc };
        c.line(at(h0, -1.0), at(h1, -1.0), cc, 1.0);
        c.line(at(h0, 1.0), at(h1, 1.0), cc, 1.0);
        c.line(at(h0, -1.0), at(h1, 1.0), mul(cc, 0.75), 1.0);
        c.line(at(h0, 1.0), at(h1, -1.0), mul(cc, 0.75), 1.0);
    }
    // Dishes, and the light on top.
    for h in [70.0f32, 96.0] {
        c.disc(at(h, 1.6), 5.0, 0xd8d8d4);
        c.disc(at(h, 1.9), 2.0, 0x8a8a88);
    }
    let tip = c.to_screen(at(134.0, 0.0));
    if !down {
        let on = (t * 3.0 + b.pos.x).sin() > 0.0;
        if on {
            c.blend_disc(tip, 3.0, 0xff3020, 0.8);
            f.add_light(tip.x, tip.y, 0xff3020, 260.0, 40.0);
        }
        // What it's sending.
        for r in 1..4 {
            let rr = (t * 26.0 + r as f32 * 16.0) % 48.0;
            for a in 0..26 {
                let an = a as f32 * 0.2417;
                f.c.blend((tip.x + an.cos() * rr) as i32, (tip.y + an.sin() * rr) as i32, 0x90c8ff, 0.5 * (1.0 - rr / 48.0));
            }
        }
    }
}

fn substation(f: &mut Frame, b: &Big, t: f32) {
    let c = &mut f.c;
    let down = b.phase == BPhase::Wreck;
    let g = b.pos.y;
    let x = b.pos.x;
    let body = if b.hit > 0.0 { 0xffffff } else if down { 0x2a2c2c } else { 0x5a6a62 };
    // Two transformers with ribs, bushings on top, a gantry over them.
    for s in [-12.0f32, 12.0] {
        c.wrect(x + s - 9.0, g - 24.0, 18.0, 24.0, body);
        for k in 0..5 {
            c.wrect(x + s - 8.0 + k as f32 * 4.0, g - 21.0, 1.0, 18.0, mul(body, 0.7));
        }
        for k in 0..3 {
            let bx = x + s - 6.0 + k as f32 * 6.0;
            c.capsule(vec2(bx, g - 24.0), vec2(bx, g - 31.0 + if down { 4.0 } else { 0.0 }), 1.4, 1.0, 0x9a5a3a, None);
        }
    }
    if !down {
        c.capsule(vec2(x - 23.0, g), vec2(x - 23.0, g - 46.0), 1.0, 1.0, 0x7a848a, None);
        c.capsule(vec2(x + 23.0, g), vec2(x + 23.0, g - 46.0), 1.0, 1.0, 0x7a848a, None);
        c.capsule(vec2(x - 25.0, g - 46.0), vec2(x + 25.0, g - 46.0), 1.2, 1.2, 0x7a848a, None);
        // A yellow warning plate, and the hum of it.
        c.wrect(x - 3.0, g - 15.0, 6.0, 6.0, 0xe8c820);
        let s = c.to_screen(vec2(x - 1.0, g - 14.0));
        c.text(s.x as i32, s.y as i32, "!", 0x141414, 1, false);
        if (t * 13.0 + b.t).sin() > 0.4 {
            let a = vec2(x - 12.0, g - 32.0);
            c.glow_line(a, a + vec2(12.0, -4.0 + (t * 40.0).sin() * 4.0), 0xa0d8ff, 0.3);
            c.glow_line(a + vec2(12.0, -4.0 + (t * 40.0).sin() * 4.0), a + vec2(24.0, 0.0), 0xa0d8ff, 0.3);
        }
        let s = f.c.to_screen(vec2(x, g - 36.0));
        f.add_light(s.x, s.y, 0x90c8ff, 330.0 + 60.0 * (t * 30.0).sin(), 70.0);
    } else {
        for k in 0..12 {
            let fx = ((t * 7.0 + k as f32 * 2.3).sin()) * 20.0;
            let fy = -20.0 - ((t * 11.0 + k as f32).sin() * 0.5 + 0.5) * 16.0;
            let s = f.c.to_screen(vec2(x + fx, g + fy));
            f.c.glow(s.x as i32, s.y as i32, if k % 2 == 0 { 0xff8020 } else { 0xffd040 }, 0.8);
        }
        let s = f.c.to_screen(vec2(x, g - 20.0));
        f.add_light(s.x, s.y, 0xff8030, 340.0, 60.0);
    }
}

fn water_wall(f: &mut Frame, b: &Big, t: f32) {
    let c = &mut f.c;
    let g = b.pos.y;
    // The face curls over ahead of it; behind, it slopes away for a long way.
    for sx in 0..c.w {
        let x = sx as f32 + c.ox as f32;
        let back = (b.pos.x - x) * b.dir;
        if back < -26.0 || back > 420.0 {
            continue;
        }
        let ripple = (x * 0.09 + t * 7.0).sin() * 2.0 + (x * 0.031 - t * 3.0).sin() * 3.0;
        let (top, bottom) = if back < 0.0 {
            // The lip, hanging in the air.
            let k = -back / 26.0;
            (WAVE_H * (1.0 - 0.3 * k * k), WAVE_H * (0.3 + 0.42 * k.powf(0.5)) - 3.0 * (t * 9.0 + x * 0.3).sin())
        } else {
            // The face leans: it's hollow under the lip.
            (WAVE_H * (1.0 - (back / 420.0).powf(1.15)) + ripple * (back / 60.0).min(1.0), 0.0)
        };
        let (y0, y1) = ((g - top) as i32 - c.oy, (g - bottom) as i32 - c.oy);
        for y in y0.max(0)..y1.min(c.h) {
            let d = (y - y0) as f32;
            let foam = d < 3.0 || back < 0.0 && (d < 6.0 || (y1 - y) < 3) || back < 60.0 && (g as i32 - c.oy - y) < 9 + (hash2(sx / 3, (t * 14.0) as i32, 3) % 9) as i32;
            let streak = ((d * 0.5 - t * 16.0 + x * 0.05).sin() * 0.5 + 0.5) * 0.3;
            let col = if foam { 0xe8f4f8 } else { mix(mix(0x3a86a0, 0x123a54, (d / 90.0).min(1.0)), 0x8ac8d8, if back < 70.0 { streak } else { streak * 0.4 }) };
            c.blend(sx, y, col, if foam { 0.95 } else { 0.86 });
        }
    }
}

fn fire_wall(f: &mut Frame, b: &Big, t: f32) {
    let g = b.pos.y;
    {
        let c = &mut f.c;
        for sx in 0..c.w {
            let x = sx as f32 + c.ox as f32;
            let back = (b.pos.x - x) * b.dir;
            if back < -34.0 || back > 460.0 {
                continue;
            }
            // Billows, rolling forward and up, warped by a second, slower churn.
            let bil = noise(vec2(x * 0.028 - b.dir * t * 1.2, t * 0.9), 31) * 70.0 + noise(vec2(x * 0.08, t * 2.4), 32) * 26.0;
            let top = (96.0 + bil) * (1.0 - (back / 460.0).max(0.0)).powf(0.5) * ((back + 34.0) / 60.0).min(1.0).powf(0.45);
            let y0 = (g - top) as i32 - c.oy;
            for y in y0.max(0)..(g as i32 - c.oy + 2).min(c.h) {
                let d = (y - y0) as f32 / top.max(1.0);
                let q = vec2(x * 0.03 - b.dir * t * 1.6, y as f32 * 0.03 + t * 2.2);
                let warp = noise(q * 0.7, 33) * 2.2;
                let n = noise(q + vec2(warp, -warp), 34) * 0.65 + noise(q * 2.7 + vec2(-warp, warp), 35) * 0.35;
                let age = (back / 460.0).max(0.0);
                let heat = (n * 0.95 + d * 0.42 - age * 0.75 - 0.08).clamp(0.0, 1.0);
                let col = if heat > 0.84 {
                    0xfff4b8
                } else if heat > 0.66 {
                    mix(0xffb038, 0xfff0a0, (heat - 0.66) / 0.18)
                } else if heat > 0.46 {
                    mix(0xe04a14, 0xffa830, (heat - 0.46) / 0.2)
                } else if heat > 0.32 {
                    mix(0x3a1814, 0xc83c10, (heat - 0.32) / 0.14)
                } else {
                    0x241c1c
                };
                c.blend(sx, y, col, if heat > 0.4 { 0.94 } else { 0.78 * (d * 8.0).min(1.0) });
                if heat > 0.42 {
                    c.mark_emit(sx, y);
                }
            }
        }
    }
    for k in 0..6 {
        let s = f.c.to_screen(vec2(b.pos.x - b.dir * (k as f32 * 70.0 - 40.0), g - 60.0));
        f.add_light(s.x, s.y, 0xff8830, 620.0, 110.0);
    }
}

fn walker(f: &mut Frame, b: &Big, t: f32) {
    let stone = b.variant == 1;
    let hit = b.hit > 0.0;
    let (hull, dark, rim) = if hit { (0xffffff, 0xe0e0e0, 0xffffff) } else if stone { (0xa49c8e, 0x6e685e, 0xc8c0b0) } else { (0x4c543c, 0x2a2e26, 0x7c8664) };
    if b.phase == BPhase::Wreck {
        return;
    }
    let c = &mut f.c;
    let p = b.pos;
    let down = b.phase == BPhase::Down;
    // Legs, the far one first.
    let hips = b.hips();
    for l in [1usize, 0] {
        let foot = if down { vec2(p.x + (l as f32 * 2.0 - 1.0) * 84.0, p.y + 26.0) } else { b.feet[l] };
        let side = if l == 0 { 1.0 } else { -1.0 };
        let kn = if down { vec2(p.x + (l as f32 * 2.0 - 1.0) * 60.0, p.y - 18.0) } else { knee(hips[l], foot, side) };
        let k = if l == 1 { 0.78 } else { 1.0 };
        c.capsule(hips[l], kn, 9.0, 7.0, mul(hull, k), Some(mul(rim, k)));
        c.capsule(kn, foot - vec2(0.0, 5.0), 6.5, 5.0, mul(dark, k * 1.2), Some(mul(rim, k * 0.8)));
        // The joint: what to hit. It shows red as it goes.
        let left = (b.knees[l] / 320.0).clamp(0.0, 1.0);
        c.disc(kn, 8.0, mul(dark, k));
        c.disc(kn, 5.0, if hit { 0xffffff } else { mix(0xff3020, if stone { 0xd8c890 } else { 0xe0b030 }, left) });
        let s = c.to_screen(kn);
        for d in 0..3 {
            c.glow(s.x as i32 - 1 + d, s.y as i32 - 1, 0xffb060, 0.4 + 0.5 * (1.0 - left));
        }
        c.capsule(foot - vec2(15.0, 4.0), foot + vec2(15.0, -4.0), 4.0, 4.0, mul(dark, k), Some(mul(rim, k * 0.8)));
    }
    if stone {
        // St Ragnar: a robe, a beard, a halo, one hand raised to bless or to flatten.
        for k in 0..5 {
            let x = -22.0 + k as f32 * 11.0;
            c.capsule(p + vec2(x * 0.6, -26.0), p + vec2(x * 1.4, 52.0), 9.0, 8.0, mul(hull, 0.86 + 0.07 * (k % 3) as f32), Some(mul(rim, 0.9)));
        }
        let head = p + vec2(b.dir * 4.0, -52.0);
        c.capsule(p + vec2(0.0, -26.0), head, 13.0, 9.0, hull, Some(rim));
        c.disc(head, 12.0, hull);
        c.capsule(head + vec2(b.dir * 4.0, 5.0), head + vec2(b.dir * 5.0, 20.0), 7.0, 2.5, mul(rim, 0.95), None);
        let s = c.to_screen(head - vec2(0.0, 2.0));
        for a in 0..60 {
            let an = a as f32 * 0.1047;
            c.glow((s.x + an.cos() * 20.0) as i32, (s.y + an.sin() * 20.0) as i32, 0xffc850, 0.9);
        }
        for o in [2.0f32, 8.0] {
            let e = c.to_screen(head + vec2(b.dir * o, -2.0));
            c.glow(e.x as i32, e.y as i32, 0xffe080, 1.0);
            c.glow(e.x as i32 + 1, e.y as i32, 0xffe080, 1.0);
        }
        let hand = p + vec2(b.dir * 40.0, -44.0 + (t * 1.4).sin() * 5.0);
        c.capsule(p + vec2(b.dir * 16.0, -22.0), hand, 7.0, 5.5, hull, Some(rim));
        c.disc(hand, 7.0, rim);
        f.add_light(s.x, s.y, 0xffd070, 300.0, 70.0);
    } else {
        // GOLIATH: a hull like a ship's turret, a slit of a cockpit, a gun under its chin.
        let dir = b.dir;
        boxed(c, p, b.ang, 96.0, 58.0, |u, v| {
            let uu = u * dir;
            let top = -25.0 + (uu - 8.0).max(0.0) * 0.55 + (-uu - 30.0).max(0.0) * 0.8;
            let bot = 24.0 - (uu.abs() - 26.0).max(0.0) * 0.7;
            if v < top || v > bot || uu.abs() > 46.0 {
                return None;
            }
            if hit {
                return Some((0xffffff, false));
            }
            if uu > 16.0 && uu < 42.0 && (v + 6.0 - (uu - 16.0) * 0.12).abs() < 2.0 {
                return Some((0xff5030, true));
            }
            let seam = (uu + 60.0).rem_euclid(17.0) < 1.0 || (v + 40.0).rem_euclid(15.0) < 1.0;
            let stripe = v > 14.0 && v < 19.0;
            let col = if stripe { if (uu + v).rem_euclid(10.0) < 5.0 { 0xd8a820 } else { 0x1a1a1a } } else { hull };
            let grime = (hash2(uu as i32 / 3, v as i32 / 3, 8) % 6) as f32 * 0.02;
            Some((mul(col, if seam { 0.65 } else { 1.05 - (v + 25.0) * 0.007 - grime }), false))
        });
        let s = c.to_screen(p + vec2(-14.0 * dir - 12.0, -2.0));
        if !down {
            c.text(s.x as i32, s.y as i32, "GOLIATH", 0xc8ccb0, 1, false);
        }
        let gun = p + vec2(dir * 30.0, 14.0);
        c.capsule(gun, gun + vec2(dir * 26.0, -3.0), 4.0, 2.6, dark, Some(rim));
        // Its back: a mast, and a stack breathing smoke.
        c.capsule(p + vec2(-dir * 26.0, -22.0), p + vec2(-dir * 30.0, -46.0), 1.0, 0.7, dark, None);
        let e = f.c.to_screen(p + vec2(dir * 30.0, -4.0));
        f.add_light(e.x, e.y, 0xff5030, 300.0, 60.0);
        for k in 0..5 {
            f.add_light(e.x + dir * k as f32 * 26.0, e.y + 12.0 + k as f32 * 16.0, 0xff7050, 130.0, 40.0);
        }
    }
    if down {
        // The core: something the DEP should not have, still beating.
        let s = f.c.to_screen(p + vec2(0.0, -4.0));
        let beat = ((t * 7.0).sin() * 0.5 + 0.5).powi(2);
        let r = 13.0 + 3.0 * beat;
        f.c.blend_disc(s, r + 4.0, 0x120608, 0.9);
        f.c.blend_disc(s, r, 0xa01828, 0.95);
        f.c.blend_disc(s, r * 0.55, 0xff7060, 0.6 + 0.4 * beat);
        for k in 0..6 {
            let a = k as f32 * 1.047 + 0.4;
            f.c.screen_line(s + Vec2::from_angle(a) * r * 0.6, s + Vec2::from_angle(a + 0.3) * (r + 9.0), 0xc02838, 0.9);
        }
        f.add_light(s.x, s.y, 0xff3040, 500.0 + 300.0 * beat, 80.0);
    }
}

fn balloon(c: &mut Canvas, b: &Big, g: &Game, t: f32) {
    let flat = b.phase == BPhase::Wreck;
    // How much air's left.
    let air = match b.phase {
        BPhase::Loose => (1.0 - b.t / 3.4).max(0.2),
        BPhase::Wreck => 0.14,
        _ => 1.0,
    };
    let at = b.pos;
    let up = Vec2::from_angle(b.ang - std::f32::consts::FRAC_PI_2);
    let side = up.perp();
    let q = |u: f32, v: f32| at + side * u * air.max(0.4) + up * v * air;
    if b.phase == BPhase::Live {
        for k in [-34.0f32, -12.0, 12.0, 34.0] {
            c.line(q(k * 0.6, -40.0), vec2(at.x + k * 1.6, g.ground()), 0xc8c8c0, 0.7);
        }
    }
    let hit = b.hit > 0.0;
    let col = |x: u32| if hit { 0xffffff } else if flat { mul(x, 0.8) } else { x };
    // Cape, legs, belly, arms, head: all the same balloon.
    c.capsule(q(0.0, 22.0), q(-6.0, -38.0), 20.0 * air, 30.0 * air, col(0x8a1020), Some(col(0xb03040)));
    for s in [-1.0f32, 1.0] {
        c.capsule(q(s * 11.0, -22.0), q(s * 13.0, -48.0), 9.0 * air, 7.0 * air, col(0x28306a), Some(col(0x5060a8)));
        c.capsule(q(s * 20.0, 14.0), q(s * 37.0, 26.0 + (t * 2.0 + s).sin() * 6.0), 8.0 * air, 8.0 * air, col(0x3440a0), Some(col(0x6478d8)));
    }
    c.capsule(q(0.0, 12.0), q(0.0, -14.0), 23.0 * air, 21.0 * air, col(0x3440a0), Some(col(0x7088e0)));
    c.disc(q(0.0, 2.0), 9.0 * air, col(0xe0c050));
    c.disc(q(0.0, 40.0), 16.0 * air, col(0xf0c8a8));
    c.capsule(q(-12.0, 52.0), q(12.0, 52.0), 4.0 * air, 4.0 * air, col(0xe8c040), None);
    for k in [-12.0f32, 0.0, 12.0] {
        c.disc(q(k, 59.0), 3.6 * air, col(0xf0d860));
    }
    for s in [-1.0f32, 1.0] {
        c.disc(q(s * 5.0, 42.0), 2.0, 0x141420);
        c.disc(q(s * 9.0, 36.0), 2.4 * air, col(0xe88878));
    }
    // A very fixed smile.
    for k in -6..=6 {
        let u = k as f32;
        let p = q(u, 32.0 + u * u * 0.09);
        c.disc(p, 0.9, 0x601018);
    }
}

fn ship(f: &mut Frame, b: &Big, t: f32) {
    let c = &mut f.c;
    let (dir, look) = (b.dir, b.variant);
    let g = b.pos.y;
    // For the ferry still leaving, its stern is the end nearest you.
    let away = look == 1 && matches!(b.phase, BPhase::Wait | BPhase::Brace);
    let back = if away { 1.0 } else { -dir };
    for sx in 0..c.w {
        let x = sx as f32 + c.ox as f32;
        let u = (x - b.pos.x) * back; // 0 at the near end
        if !(0.0..=SHIP_L).contains(&u) {
            continue;
        }
        // The deck line, with a bow that rises and rakes.
        let rake = if away { 0.0 } else { (1.0 - u / 46.0).max(0.0) };
        let deck = 58.0 + 26.0 * (1.0 - u / 110.0).max(0.0).powi(2);
        let sag = (b.ang * (x - b.pos.x)) as i32;
        for y in 0..c.h {
            let v = g - (y + c.oy + sag) as f32; // up from the ground
            if v < 0.0 && v > -6.0 {
                c.put(sx, y, 0x3a2a20);
            }
            if !(0.0..=150.0).contains(&v) {
                continue;
            }
            let cut = rake * (deck - v) * 0.62;
            let col = if v <= deck {
                if u < cut {
                    continue;
                }
                let line = (v - 20.0).abs() < 1.5;
                let base = if look == 1 { if v > 24.0 { 0xe8ecec } else { 0x24508a } } else if v > 20.0 { 0x243848 } else { 0x7a2a22 };
                let rust = hash2(x as i32 / 2 - (b.pos.x as i32 / 2), 3, 1) % 9 == 0 && v < 44.0;
                let weld = (u.rem_euclid(24.0) < 1.0 || v.rem_euclid(16.0) < 1.0) as i32 as f32;
                let port = look == 1 && v > 40.0 && v < 45.0 && u.rem_euclid(11.0) < 5.0;
                if port {
                    c.mark_emit(sx, y);
                    0xffe8b0
                } else {
                    mul(if line { 0xe0e0d8 } else if rust { mix(base, 0x6a3418, 0.6) } else { base }, 1.0 - 0.1 * weld)
                }
            } else if look == 1 {
                // The ferry's decks, windows, a funnel.
                let top = v - deck;
                let house = u > 40.0 && u < SHIP_L - 50.0 && top < 34.0 - ((u - SHIP_L * 0.5).abs() / 60.0).floor() * 4.0;
                let funnel = (u - 250.0).abs() < 15.0 && top < 62.0;
                if funnel && top > 30.0 {
                    if top > 52.0 { 0x141418 } else if top > 44.0 { 0xf0f0f0 } else { 0xc83030 }
                } else if house {
                    let win = top.rem_euclid(11.0) > 4.0 && top.rem_euclid(11.0) < 8.0 && u.rem_euclid(8.0) < 5.0;
                    if win {
                        c.mark_emit(sx, y);
                        0xffe8b0
                    } else {
                        0xf0f2f0
                    }
                } else {
                    continue;
                }
            } else {
                // Containers, stacked three high, and the bridge at the back.
                let top = v - deck;
                if u > SHIP_L - 74.0 && u < SHIP_L - 22.0 && top < 66.0 {
                    let win = top > 50.0 && top < 58.0 && u.rem_euclid(8.0) < 6.0;
                    if win {
                        c.mark_emit(sx, y);
                        0xffe8b0
                    } else {
                        0xdcdcd4
                    }
                } else if u > 60.0 && u < SHIP_L - 80.0 {
                    let (cx, cy) = (((u - 60.0) / 38.0).floor() as i32, (top / 15.0).floor() as i32);
                    let high = 2 + (hash2(cx, 5, 2) % 3) as i32;
                    if cy >= high {
                        continue;
                    }
                    let edge = (u - 60.0).rem_euclid(38.0) < 1.5 || top.rem_euclid(15.0) < 1.2;
                    let col = [0xb04a28, 0x2f6a90, 0x3a7a48, 0xc89a30, 0x8a8a90, 0x7a3a6a][(hash2(cx, cy, 7) % 6) as usize];
                    mul(col, if edge { 0.55 } else if (u - 60.0).rem_euclid(4.0) < 1.2 { 0.82 } else { 1.0 })
                } else {
                    continue;
                }
            };
            c.put(sx, y, col);
        }
    }
    // Its name.
    let nx = b.pos.x + back * 78.0 - if back < 0.0 { 60.0 } else { 0.0 };
    let s = c.to_screen(vec2(nx, g - 38.0));
    c.text(s.x as i32, s.y as i32, if look == 1 { "SPIRIT OF PEYLE" } else { "EVER SO SORRY" }, if look == 1 { 0x24508a } else { 0xe8e4d8 }, 1, false);
    if away {
        // Churning at the stern.
        for k in 0..60 {
            let h = hash2(k, (t * 24.0) as i32, 4);
            let p = vec2(b.pos.x - 34.0 + (h % 70) as f32, g - ((h / 70) % 16) as f32);
            c.wput(p.x, p.y, 0xe8f4f8);
        }
    }
    let s = f.c.to_screen(vec2(b.pos.x + back * 200.0, g - 90.0));
    f.add_light(s.x, s.y, 0xffe0b0, 260.0, 90.0);
}

fn drone(f: &mut Frame, b: &Big, g: &Game, t: f32) {
    let c = &mut f.c;
    let p = b.pos;
    let tilt = b.ang;
    let d = vec2(tilt.cos(), tilt.sin());
    c.capsule(p - d * 9.0, p + d * 9.0, 1.0, 1.0, 0x2a2c30, None);
    c.capsule(p - d * 2.0, p + d * 2.0, 3.2, 3.2, 0xe8e8e4, Some(0xffffff));
    for s in [-1.0f32, 1.0] {
        let r = p + d * 9.0 * s - vec2(0.0, 2.5);
        let w = 5.0 * (0.5 + 0.5 * (t * 70.0 + s).sin().abs());
        c.line(r - vec2(w, 0.0), r + vec2(w, 0.0), 0xa0a4a8, 0.7);
    }
    let lens = p + vec2(b.dir * 2.0, 4.0);
    c.disc(lens, 2.0, 0x101014);
    let s = c.to_screen(p - vec2(0.0, 1.0));
    if (t * 2.5).sin() > 0.0 {
        c.glow(s.x as i32, s.y as i32, 0xff2020, 1.0);
        c.glow(s.x as i32 + 1, s.y as i32, 0xff2020, 1.0);
    }
    // Its light on you.
    let to = g.player.chest();
    let dir = (to - lens).normalize_or(vec2(0.0, 1.0));
    for k in 0..9 {
        let q = f.c.to_screen(lens + dir * (12.0 + k as f32 * 15.0));
        f.add_light(q.x, q.y, 0xf4f4ff, 90.0, 12.0 + k as f32 * 3.4);
    }
}

impl Frame {
    /// The set pieces behind people (the balloon, the wheel, ships) or among them.
    pub fn sets(&mut self, g: &Game, t: f32, over: bool) {
        for b in g.bigs.iter() {
            if b.phase == BPhase::Gone {
                continue;
            }
            let front = matches!(b.kind, BigK::Slab | BigK::Wave | BigK::Fireball | BigK::Barrage | BigK::Drone | BigK::Doom | BigK::Plane | BigK::Bell | BigK::Tractor);
            if front != over {
                continue;
            }
            match b.kind {
                BigK::Train if b.phase != BPhase::Wreck => train(self, b),
                BigK::Plane if b.phase != BPhase::Wreck => plane(self, b, t),
                BigK::Wheel => wheel(self, b, g, t),
                BigK::Bell => bell(&mut self.c, b),
                BigK::Slab if b.phase != BPhase::Wreck => {
                    let (w, h) = slab_size(b.variant);
                    let v0 = b.variant;
                    boxed(&mut self.c, b.pos, b.ang, w, h, |u, v| slab_px(u, v, v0));
                }
                BigK::Mast => mast(self, b, t),
                BigK::Substation => substation(self, b, t),
                BigK::Tractor => {
                    let top = vec2(b.pos.x, 30.0);
                    figs::beam(&mut self.c, top, vec2(b.pos.x, g.ground()), t, 1.0);
                    figs::craft(&mut self.c, vec2(b.pos.x, 34.0 + (t * 1.3).sin() * 3.0), b.dir, 0.0, t, 0.0, 0.3);
                    let s = self.c.to_screen(vec2(b.pos.x, g.ground() - 10.0));
                    self.add_light(s.x, s.y, 0x40e0c8, 620.0, 90.0);
                    self.add_light(s.x, s.y - 90.0, 0x40e0c8, 420.0, 80.0);
                }
                BigK::Wave => water_wall(self, b, t),
                BigK::Fireball => fire_wall(self, b, t),
                BigK::Barrage => {
                    for p in b.parts.iter() {
                        // Where it lands, and the bomb on its way there.
                        let s = self.c.to_screen(p.pos);
                        let k = (p.still / 0.75).clamp(0.0, 1.0);
                        let r = 12.0 + 26.0 * k;
                        for a in 0..48 {
                            let an = a as f32 * 0.1309;
                            self.c.glow((s.x + an.cos() * r) as i32, (s.y + an.sin() * r * 0.3) as i32, 0xff4030, 0.9);
                        }
                        let h = p.pos - vec2(-b.dir * 60.0 * k, 420.0 * k);
                        self.c.capsule(h - vec2(0.0, 7.0), h, 1.4, 2.4, 0x30342a, Some(0x707860));
                    }
                }
                BigK::Walker => walker(self, b, t),
                BigK::Balloon => balloon(&mut self.c, b, g, t),
                BigK::Ship => ship(self, b, t),
                BigK::Doom => {
                    if let Some(bd) = g.world.buildings.get(b.variant as usize) {
                        // Charges on the columns, blinking faster as it runs down.
                        let quick = 3.0 + 14.0 * (b.t / b.max_hp).min(1.0);
                        for k in 0..12 {
                            let h = hash2(k, 7, bd.x0 as u32);
                            let x = bd.x0 + 8 + (h % (bd.x1 - bd.x0 - 16).max(1) as u32) as i32;
                            let y = bd.ground - 12 - (k * 37) % (bd.ground - bd.top - 20).max(1);
                            if (t * quick + k as f32).sin() > 0.0 {
                                let s = self.c.to_screen(vec2(x as f32, y as f32));
                                for d in -1..=1 {
                                    self.c.glow(s.x as i32 + d, s.y as i32, 0xff2020, 1.0);
                                }
                                self.add_light(s.x, s.y, 0xff2020, 240.0, 26.0);
                            }
                        }
                    }
                }
                BigK::Racer => {
                    // Him, smeared by it.
                    let mut r = crate::sim::rival::Rival::new(crate::sim::rival::RKind::Blitz, b.pos, 0);
                    r.m.pos = b.pos;
                    r.m.on_ground = true;
                    r.facing = b.dir;
                    r.m.vel = b.vel;
                    r.phase = b.ang * 0.12;
                    for k in 1..7 {
                        let q = b.pos - vec2(b.dir * k as f32 * 7.0, 14.0);
                        self.c.line(q, q - vec2(b.dir * 26.0, 0.0), 0xf0e040, 0.5 - 0.07 * k as f32);
                    }
                    figs::rival(&mut self.c, &r, t);
                }
                BigK::Drone => drone(self, b, g, t),
                _ => {}
            }
            for (n, p) in b.parts.iter().enumerate() {
                if p.look != 20 && p.look != 40 {
                    part(&mut self.c, p, n as i32, t);
                }
            }
        }
        if over && g.dark > 0.3 {
            // They've brought torches.
            for p in g.people.list.iter() {
                if !p.standing() || !p.role.is_force() || p.act == crate::sim::people::Act::Surrender {
                    continue;
                }
                let h = self.c.to_screen(p.chest());
                if h.x < -160.0 || h.x > VIEW_W as f32 + 160.0 {
                    continue;
                }
                for k in 0..9 {
                    let d = 6.0 + k as f32 * 13.0;
                    self.add_light(h.x + p.facing * d, h.y + k as f32 * 1.6, 0xfff4d8, 420.0 * g.dark, 12.0 + k as f32 * 4.2);
                }
                self.c.glow(h.x as i32 + (p.facing * 5.0) as i32, h.y as i32, 0xfff8e0, g.dark);
            }
        }
    }

    /// The fight that's left the air: the climb, the beating against the black, and the way down.
    pub fn orbit(&mut self, g: &Game, t: f32) {
        let Some(d) = g.duel.filter(|d| d.kind == DuelK::Orbit) else { return };
        let (w, h) = (VIEW_W as f32, VIEW_H as f32);
        let up = (d.t / ORBIT_UP).clamp(0.0, 1.0);
        let fall = ((d.t - ORBIT_FALL) / (ORBIT_LAND - ORBIT_FALL)).clamp(0.0, 1.0);
        let (ox, oy) = (self.c.ox, self.c.oy);
        // Sky to black on the way up; the ground rushing back on the way down.
        let space = up.powf(0.6) * (1.0 - fall.powf(3.0) * 0.4);
        // The Earth's edge drops away, then comes back up to meet you.
        let limb = h * (0.62 + 0.34 * up) - h * 1.2 * fall * fall;
        let rad = 900.0 - 260.0 * up + 1500.0 * fall * fall;
        let c = &mut self.c;
        c.ox = 0;
        c.oy = 0;
        for y in 0..c.h {
            for x in 0..c.w {
                let i = (y * c.w + x) as usize;
                let (fx, fy) = (x as f32, y as f32);
                let dist = vec2(fx - w * 0.5, fy - (limb + rad)).length() - rad;
                let col = if dist < 0.0 {
                    // Sea, land and cloud, lit from the left.
                    // Seen at a slant: it squashes toward the edge.
                    let q = vec2(fx * 0.011 + d.t * 0.05, (-dist).powf(0.72) * 0.055);
                    let land = noise(q, 5) * 0.6 + noise(q * 2.3, 9) * 0.3 + noise(q * 5.0, 2) * 0.1;
                    let qc = q * vec2(1.5, 2.6) + vec2(d.t * 0.06, 3.0);
                    let cloud = noise(qc, 21) * 0.5 + noise(qc * 2.1, 22) * 0.3 + noise(qc * 4.7, 23) * 0.2;
                    let base = if land > 0.56 { mix(0x3a5a34, 0x7a6a44, ((land - 0.56) * 5.0).min(1.0)) } else { mix(0x0c2c58, 0x1c5a86, (land * 1.4).min(1.0)) };
                    let k = 0.4 + 0.75 * (1.0 - fx / w);
                    mul(mix(base, 0xe4eaf0, ((cloud - 0.52) * 6.0).clamp(0.0, 0.92)), k)
                } else {
                    let air = (-dist / 16.0).exp();
                    let star = hash2(x, y, 3) % 700 == 0;
                    let sky = if star { 0xe8ecff } else { 0x02030a };
                    mix(sky, 0x70b8ff, air * 0.9)
                };
                c.px[i] = mix(c.px[i], col, space.max(if fall > 0.0 { 1.0 } else { 0.0 }));
            }
        }
        // The two of you.
        let mid = vec2(w * 0.5 + (t * 0.9).sin() * 8.0, h * 0.46 + (1.0 - up) * 40.0);
        let hit = d.blow < 0.12;
        let recoil = if hit { (0.12 - d.blow) * 60.0 } else { 0.0 };
        let mut pl = g.player.clone();
        let mut r = g.rivals[d.ri].clone();
        pl.m.vel = Vec2::ZERO;
        pl.trail.clear();
        r.m.vel = Vec2::ZERO;
        r.m.on_ground = true;
        r.hit_flash = if hit { 0.1 } else { 0.0 };
        r.state = crate::sim::rival::RState::Idle { t: 1.0 };
        pl.m.on_ground = true;
        pl.disguised = false;
        if fall > 0.0 || up < 1.0 {
            // Up: a white streak behind you. Down: fire in front.
            let heat = if fall > 0.0 { (fall * 1.6).min(1.0) } else { 0.0 };
            for k in 0..220 {
                let hh = hash2(k, (t * 40.0) as i32, 11);
                let a = (hh % 100) as f32 / 100.0;
                let s = ((hh / 100) % 100) as f32 / 100.0 * 2.0 - 1.0;
                let y = if fall > 0.0 { mid.y + 50.0 - a * 230.0 * heat.max(0.2) } else { mid.y + 20.0 + a * 160.0 };
                let wide = if fall > 0.0 { 54.0 * (1.0 - a * 0.7) } else { 12.0 * (1.0 - a) };
                let col = if fall > 0.0 { if a < 0.25 { 0xfff0b0 } else if a < 0.6 { 0xffa030 } else { 0xd03818 } } else { 0xf0f4ff };
                let len = if fall > 0.0 { 14.0 } else { 22.0 };
                c.screen_line(vec2(mid.x + s * wide, y), vec2(mid.x + s * wide * 0.9, y - len), col, if fall > 0.0 { heat * 0.8 } else { 0.6 * (1.0 - up) });
            }
            if fall > 0.0 {
                // The bow shock.
                for a in 0..90 {
                    let an = 0.25 + a as f32 / 90.0 * 2.64;
                    for k in 0..4 {
                        let rr = 62.0 + k as f32;
                        c.glow((mid.x + an.cos() * rr) as i32, (mid.y - 6.0 + an.sin() * rr) as i32, 0xffc060, heat * (1.0 - k as f32 * 0.22));
                    }
                }
            }
        }
        let side = 1.0;
        pl.facing = side;
        pl.aim = vec2(side, 0.1);
        if hit {
            pl.state = crate::sim::player::PState::Punch { t: 0.05, kind: (d.hits % 2) as u8, hit: true, dir: vec2(side, 0.0) };
        } else {
            pl.state = crate::sim::player::PState::Free;
        }
        pl.m.pos = mid + vec2(-13.0 * side, 19.0);
        r.facing = -side;
        r.m.pos = mid + vec2(13.0 * side + recoil * side, 19.0);
        if fall > 0.0 {
            // You on top, all the way.
            pl.m.pos = mid + vec2(-2.0, 0.0);
            r.m.pos = mid + vec2(3.0, 32.0);
        }
        // Twice the size they are on the street: drawn apart, then laid in.
        let mut near = Canvas::new(120, 90);
        near.px.iter_mut().for_each(|p| *p = 0xff00ff);
        let half = vec2(60.0, 46.0);
        pl.m.pos = half + (pl.m.pos - mid);
        r.m.pos = half + (r.m.pos - mid);
        figs::rival(&mut near, &r, t);
        figs::player(&mut near, &pl, t, false);
        for y in 0..near.h * 2 {
            for x in 0..near.w * 2 {
                let q = near.get(x / 2, y / 2);
                if q != 0xff00ff {
                    c.put(x + (mid.x - half.x * 2.0) as i32, y + (mid.y - half.y * 2.0) as i32, q);
                }
            }
        }
        // Blood hangs where it was knocked out of him, in beads.
        for k in 0..(d.hits * 7).min(140) as i32 {
            let hh = hash2(k, 77, 5);
            let a = (hh % 628) as f32 / 100.0;
            let far = 18.0 + ((hh / 700) % 150) as f32 * (0.4 + 0.1 * d.t);
            let p = mid + vec2(a.cos() * far + 16.0, a.sin() * far * 0.6);
            if fall <= 0.0 {
                c.blend_disc(p, 0.8 + (hh % 3) as f32 * 0.6, 0xb01020, 0.95);
            }
        }
        if hit && g.flashes {
            let o = mid + vec2(22.0, -14.0);
            for k in 0..14 {
                let dir = Vec2::from_angle(k as f32 * 0.449 + d.hits as f32);
                c.screen_line(o + dir * 12.0, o + dir * (34.0 + (k % 4) as f32 * 14.0), 0xffffff, 0.8);
            }
            // Rings go out with no air to carry them: this is light, not sound.
            let rr = 10.0 + d.blow * 420.0;
            for k in 0..80 {
                let an = k as f32 * 0.0785;
                c.blend((o.x + an.cos() * rr) as i32, (o.y + an.sin() * rr) as i32, 0xc0e0ff, 0.6);
            }
        }
        c.ox = ox;
        c.oy = oy;
    }
}
