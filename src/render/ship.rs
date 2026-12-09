//! The ship, drawn into the same pixel buffer: a ribbed organic hold, the tanks, the handler's
//! jar, the robed automatons, and you.

use super::draw::*;
use super::figs;
use crate::rng::hash2;
use crate::sim::player::{Mods, Player};
use crate::{VIEW_H, VIEW_W};
use macroquad::math::vec2;

pub fn ship(c: &mut Canvas, t: f32, specimens: usize, beat: f32) {
    c.ox = 0;
    c.oy = 0;
    c.sil.iter_mut().for_each(|s| *s = 0);
    c.emit.iter_mut().for_each(|s| *s = 0);
    let w = VIEW_W;
    let h = VIEW_H;
    let floor = h - 60;
    // Walls: ribs of something grown, not built.
    for y in 0..h {
        for x in 0..w {
            let k = y as f32 / h as f32;
            let base = mix(0x0a0c10, 0x18141a, k);
            let rib = ((x as f32 * 0.09 + (y as f32 * 0.02).sin() * 2.0).sin() * 0.5 + 0.5).powf(6.0);
            let vein = if hash2(x / 3, y / 3, 11) % 97 == 0 { 0.4 } else { 0.0 };
            let mut col = mix(base, 0x2a2430, rib * 0.6);
            col = mix(col, 0x4a1a24, vein);
            c.px[(y * w + x) as usize] = col;
        }
    }
    // Arches.
    for a in 0..5 {
        let cx = 64 + a * 128;
        for y in 0..floor {
            let r = 150.0;
            let dy = (floor - y) as f32;
            let half = (r * r - (r - dy).powi(2)).max(0.0).sqrt();
            for s in [-1.0f32, 1.0] {
                let x = cx as f32 + s * half;
                for dx in 0..4 {
                    c.put(x as i32 + dx, y, 0x1e1a22);
                }
            }
        }
    }
    // Floor.
    for y in floor..h {
        for x in 0..w {
            let k = (y - floor) as f32 / 60.0;
            let col = mix(0x14121a, 0x08080c, k);
            let tile = if (x + y * 2) % 32 == 0 { 0.8 } else { 1.0 };
            c.px[(y * w + x) as usize] = mul(col, tile);
        }
    }
    // Tanks.
    for i in 0..6 {
        let tx = 30 + i * 46 + if i >= 3 { 300 } else { 0 };
        let ty0 = floor - 150;
        let tw = 30;
        for y in ty0..floor {
            for x in tx..tx + tw {
                let edge = x == tx || x == tx + tw - 1;
                let col = if edge { 0x3a4a48 } else { mix(0x0e3a30, 0x1e6a50, ((y - ty0) as f32 / 150.0) * 0.5) };
                c.put(x, y, col);
                if !edge {
                    c.mark_emit(x, y);
                }
            }
        }
        c.rect(tx - 2, ty0 - 8, tw + 4, 8, 0x2a2a30);
        c.rect(tx - 2, floor - 6, tw + 4, 6, 0x2a2a30);
        // Bubbles.
        for b in 0..6 {
            let by = floor - 10 - ((t * 20.0 + b as f32 * 25.0 + i as f32 * 13.0) % 130.0) as i32;
            let bx = tx + 4 + (hash2(b, i, 1) % (tw as u32 - 8)) as i32 + ((t * 2.0 + b as f32).sin() * 2.0) as i32;
            c.glow(bx, by, 0x60c0a0, 0.6);
        }
        // A floating body, if we've caught any.
        if (i as usize) < specimens.max(2) {
            let bob = (t * 0.8 + i as f32).sin() * 3.0;
            let cx = (tx + tw / 2) as f32;
            let cy = (ty0 + 70) as f32 + bob;
            let col = if (i as usize) < specimens { 0x6a5a4a } else { 0x3a3020 };
            c.capsule(vec2(cx, cy - 18.0), vec2(cx, cy + 6.0), 4.0, 3.0, mul(col, 0.7), None);
            c.disc(vec2(cx + 1.0, cy - 24.0), 3.6, mul(col, 0.8));
            c.capsule(vec2(cx - 2.0, cy + 6.0), vec2(cx - 3.0, cy + 30.0), 2.2, 1.6, mul(col, 0.6), None);
            c.capsule(vec2(cx + 2.0, cy + 6.0), vec2(cx + 4.0, cy + 29.0), 2.2, 1.6, mul(col, 0.6), None);
            c.capsule(vec2(cx - 3.0, cy - 16.0), vec2(cx - 8.0, cy - 4.0), 1.8, 1.4, mul(col, 0.6), None);
            c.capsule(vec2(cx + 3.0, cy - 16.0), vec2(cx + 7.0, cy - 30.0), 1.8, 1.4, mul(col, 0.6), None);
        }
    }
    // The handler: a jar with a mind in it, pulsing when she speaks.
    let jx = w / 2;
    let jy = floor - 120;
    let pulse = (t * 2.0).sin() * 0.5 + 0.5 + beat;
    for y in -50..50 {
        for x in -34..34 {
            let d = ((x * x) as f32 / (34.0 * 34.0) + (y * y) as f32 / (50.0 * 50.0)).sqrt();
            if d < 1.0 {
                let col = if d > 0.94 { 0x4a6a68 } else { mix(0x0a2a2a, 0x1a5a58, 1.0 - d) };
                c.put(jx + x, jy + y, col);
                c.mark_emit(jx + x, jy + y);
            }
        }
    }
    // The brain.
    for y in -22..22 {
        for x in -26..26 {
            let d = ((x * x) as f32 / (26.0 * 26.0) + (y * y) as f32 / (22.0 * 22.0)).sqrt();
            if d < 1.0 {
                let fold = ((x as f32 * 0.5 + (y as f32 * 0.35).sin() * 3.0).sin() * (y as f32 * 0.4).cos()).abs();
                let col = mix(0xc08088, 0x6a3040, fold);
                let col = mix(col, 0x40e0c8, pulse * 0.25 * (1.0 - d));
                c.put(jx + x, jy - 6 + y, col);
            }
        }
    }
    for k in 0..30 {
        let a = k as f32 / 30.0 * 6.283;
        let r = 40.0 + pulse * 8.0;
        c.glow(jx + (a.cos() * r) as i32, jy + (a.sin() * r * 1.3) as i32, 0x40e0c8, 0.25 * pulse);
    }
    // Stand and cables.
    c.rect(jx - 20, jy + 50, 40, floor - jy - 50, 0x1a1a22);
    for k in 0..5 {
        let x0 = jx - 16 + k * 8;
        for y in jy + 50..floor {
            let x = x0 + ((y as f32 * 0.1 + k as f32).sin() * 2.0) as i32;
            c.put(x, y, 0x3a1a22);
        }
    }
    // The table: a slab with glyphs.
    let tx = jx - 70;
    let ty = floor - 26;
    c.rect(tx, ty, 140, 6, 0x2a2a32);
    c.rect(tx + 10, ty + 6, 120, 20, 0x14141a);
    for k in 0..14 {
        let gx = tx + 8 + k * 9;
        let on = (t * 3.0 + k as f32).sin() > 0.0;
        c.glow(gx, ty + 2, if on { 0x40e0c8 } else { 0x205048 }, 0.8);
    }
    // Robed automatons.
    for (ax, f) in [(150, 1.0f32), (w - 150, -1.0)] {
        let base = vec2(ax as f32, floor as f32);
        c.capsule(base + vec2(0.0, -6.0), base + vec2(0.0, -34.0), 9.0, 6.0, 0x3a1a1e, Some(0x5a2a30));
        c.disc(base + vec2(f * 1.0, -40.0), 5.0, 0x2a1418);
        c.glow((ax as f32 + f * 3.0) as i32, floor - 40, 0xe04040, 0.8);
    }
    // You.
    let mut p = Player::new(vec2(jx as f32 - 110.0, floor as f32), Mods::default());
    p.facing = 1.0;
    p.m.on_ground = true;
    p.aim = vec2(1.0, -0.2);
    figs::player(c, &p, t, false);
    // Light: dim everything, then let the tanks and jar light the room.
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if c.emit[i] > 0 {
                continue;
            }
            let dj = (((x - jx) * (x - jx) + (y - jy) * (y - jy)) as f32).sqrt();
            let k = 0.55 + (1.0 - (dj / 260.0)).max(0.0) * (0.5 + pulse * 0.3);
            let (r, g, b) = ch(c.px[i]);
            c.px[i] = pack(r * k * 0.95, g * k * 1.05, b * k * 1.05);
        }
    }
}
