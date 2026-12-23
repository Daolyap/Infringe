//! Drawing for `sim/life.rs`: what strangers wear and carry, the furniture of their scenes, what
//! the town has put up about you, and the bits of people you've kept.

use super::draw::*;
use super::Frame;
use crate::rng::hash2;
use crate::sim::body::*;
use crate::sim::game::Game;
use crate::sim::life::diet::Organ;
use crate::sim::life::memory::{Mark, MarkK};
use crate::sim::life::strangers::{Prop, PropK};
use crate::sim::life::Dress;
use crate::sim::mat::*;
use crate::sim::people::Person;
use crate::sim::rival::RKind;
use crate::sim::world::F_OPEN;
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

/// Over the figure: hats, collars, capes, whatever's in the hand. Called for anyone dressed as
/// something, alive or not (it all stays on in a heap).
pub fn costume(c: &mut Canvas, p: &Person, t: f32) {
    if p.dress == Dress::Plain || p.gone {
        return;
    }
    let b = &p.body;
    let s = b.scale;
    let f = p.facing;
    let (h, n, ch, pe) = (b.p[HEAD], b.p[NECK], b.p[CHEST], b.p[PELVIS]);
    let up = (h - n).normalize_or(vec2(0.0, -1.0));
    let fw = vec2(-up.y, up.x) * f;
    let head = !p.headless && !b.cut[0];
    let on = |x: f32, y: f32| h + fw * x * s + up * y * s;
    let hand = b.p[RHAND];
    let held = p.alive && !b.cut[9] && !b.cut[10];
    let body = |k: f32, x: f32| ch * (1.0 - k) + pe * k + vec2(f * x * s, 0.0);
    match p.dress {
        Dress::Plain => {}
        Dress::Lanyard => {
            // A white shirt front, a tie, and the pass.
            c.capsule(n + vec2(f * 1.6, 1.0), ch + vec2(f * 2.2, 0.0), 1.0, 1.0, 0xe8e8e4, None);
            c.line(n + vec2(f * 1.8, 1.0), ch + vec2(f * 2.6, 2.0), 0xb02838, 1.0);
            let q = c.to_screen(body(0.4, 2.6));
            c.rect(q.x as i32 - 1, q.y as i32, 2, 3, 0xf0f0f0);
            c.put(q.x as i32 - 1, q.y as i32, 0x4070c0);
        }
        Dress::Pint => {
            if head {
                let r = c.to_screen(on(3.2, -0.4));
                c.put(r.x as i32, r.y as i32, 0xd05050);
            }
            if held {
                let q = c.to_screen(hand);
                c.rect(q.x as i32 - 1, q.y as i32 - 4, 3, 4, 0xd89830);
                c.rect(q.x as i32 - 1, q.y as i32 - 5, 3, 1, 0xf8f0e0);
            }
        }
        Dress::Balaclava if head => {
            c.disc(h, 3.5 * s, 0x1c1c20);
            c.capsule(n, h, 2.2 * s, 2.6 * s, 0x1c1c20, None);
            c.capsule(on(1.2, 0.5), on(2.8, 0.5), 0.8, 0.8, p.skin, None);
            let e = c.to_screen(on(2.0, 0.5));
            c.put(e.x as i32, e.y as i32, 0x100c0c);
        }
        Dress::Collar => {
            c.capsule(n + vec2(f * 0.8, 0.0), n + vec2(f * 2.0, 0.4), 0.9, 0.9, 0xf4f0e8, None);
            // The good book.
            if held {
                c.capsule(hand - vec2(1.0, 1.0), hand + vec2(1.4, -1.0), 1.7, 1.7, 0x5a1a1e, Some(0xc8a040));
            }
        }
        Dress::Stag => {
            // A tutu, a sash and the plate.
            for k in -3..=3 {
                let a = pe + vec2(0.0, -1.5);
                c.capsule(a, a + vec2(k as f32 * 2.6, 3.4 - (k as f32).abs() * 0.7), 1.0, 0.8, if k % 2 == 0 { 0xf0a0c8 } else { 0xe07cb0 }, None);
            }
            c.line(n + vec2(-f * 2.0, 1.0), pe + vec2(f * 2.4, -3.0), 0xf4e8a0, 1.0);
            let q = c.to_screen(body(0.1, 1.0));
            c.rect(q.x as i32 - 3, q.y as i32 - 3, 7, 7, 0xf4f4f0);
            c.rect(q.x as i32 - 1, q.y as i32 - 2, 1, 5, 0xd02028);
            c.rect(q.x as i32 - 1, q.y as i32 + 2, 3, 1, 0xd02028);
        }
        Dress::Veil => {
            // The skirt, to the ground, then the veil down her back.
            let hem = (b.p[LFOOT] + b.p[RFOOT]) * 0.5;
            for k in 0..5 {
                let w = 1.0 + k as f32 * 1.1;
                let q = pe + (hem - pe) * (k as f32 / 4.0);
                c.capsule(q - vec2(w, 0.0), q + vec2(w, 0.0), 2.4, 2.4, if k % 2 == 0 { 0xf4f0ea } else { 0xe6e0da }, None);
            }
            if head {
                c.capsule(on(-1.0, 2.6), on(-4.6, -4.0), 2.2 * s, 1.6, 0xf8f6f2, None);
                c.capsule(on(-4.6, -4.0), body(0.6, -6.0), 1.6, 2.4, 0xeae6e2, None);
                for k in -1..=1 {
                    let q = c.to_screen(on(k as f32 * 1.6, 3.4));
                    c.put(q.x as i32, q.y as i32, 0xf0d060);
                }
            }
            if held {
                for (k, col) in [0xe05070u32, 0xf0f0f0, 0xf0a040, 0x50a050].iter().enumerate() {
                    c.disc(hand + vec2((k as f32 - 1.5) * 1.4, -1.0 - (k % 2) as f32), 1.2, *col);
                }
            }
        }
        Dress::Groom => {
            c.capsule(n + vec2(f * 1.4, 1.0), ch + vec2(f * 2.0, 1.0), 1.0, 0.8, 0xf4f4f0, None);
            let q = c.to_screen(n + vec2(f * 1.8, 1.4));
            c.rect(q.x as i32 - 1, q.y as i32, 3, 1, 0x8a2038);
            c.disc(body(0.0, 2.8) - vec2(0.0, 1.0), 0.9, 0xf0f0f0);
        }
        Dress::TopHat if head => {
            c.capsule(on(-3.8, 2.2), on(3.8, 2.2), 0.8, 0.8, 0x141418, None);
            c.capsule(on(0.0, 3.0), on(0.0, 7.4), 2.6 * s, 2.7 * s, 0x1a1a20, Some(0x44444c));
            let col = if p.shirt == 0x141418 { 0x54545c } else { 0xc83030 };
            c.capsule(on(-2.2, 3.4), on(2.2, 3.4), 0.6, 0.6, col, None);
        }
        Dress::Cap if head => {
            c.capsule(on(-2.4, 2.4), on(2.4, 2.9), 1.8 * s, 1.6 * s, 0x14182a, None);
            c.capsule(on(1.6, 1.5), on(4.2, 1.2), 0.7, 0.6, 0x08080c, None);
            let q = c.to_screen(on(2.0, 2.8));
            c.put(q.x as i32, q.y as i32, 0xe8e8f0);
        }
        Dress::Bib => {
            c.capsule(n + vec2(f * 1.2, 0.6), body(0.55, 2.4), 1.6, 2.6, 0xf4f2ea, Some(0xffffff));
            let q = c.to_screen(body(0.2, 2.4));
            for (dx, dy) in [(0, 0), (-1, 2), (1, 3)] {
                c.put(q.x as i32 + dx, q.y as i32 + dy, 0xc03030);
            }
            if held {
                c.line(hand, hand + vec2(f * 1.0, -6.0), 0xd8dce0, 1.0);
                let q = c.to_screen(hand + vec2(f * 1.0, -6.0));
                c.rect(q.x as i32 - 1, q.y as i32 - 1, 3, 1, 0xd8dce0);
            }
        }
        Dress::Beret => {
            if head {
                c.capsule(on(-3.0, 2.6), on(2.0, 3.0), 1.9 * s, 1.5 * s, 0x8a1a2a, None);
                let q = c.to_screen(on(-0.6, 5.0));
                c.put(q.x as i32, q.y as i32, 0x8a1a2a);
            }
            c.capsule(n + vec2(-f, 0.4), n + vec2(f * 1.8, 0.8), 1.2, 1.2, 0xd8b030, None);
            if held {
                // A megaphone.
                c.capsule(hand, hand + vec2(f * 6.0, -1.0), 1.0, 2.8, 0xe8e0d0, Some(0xc03030));
            }
        }
        Dress::Foam => {
            // You, by somebody who's had you described: too round, one eye higher than the other.
            c.capsule(n, pe, 4.6 * s, 4.2 * s, 0x33464a, Some(0x5c7a78));
            for k in 0..3 {
                let q = body(k as f32 * 0.4, 2.6);
                c.capsule(q - vec2(2.0, 0.0), q + vec2(2.0, 0.0), 0.7, 0.7, 0x50686a, None);
            }
            if head {
                c.disc(h, 4.8 * s, 0x33464a);
                c.capsule(on(-1.0, 3.0), on(-6.5, 6.5), 2.6 * s, 1.5 * s, 0x33464a, Some(0x5c7a78));
                // It flops.
                c.capsule(on(-6.5, 6.5), on(-9.0, 4.5 + (t * 5.0).sin()), 1.5 * s, 1.2, 0x2a3a3e, None);
                for (x, y) in [(1.2, 1.4), (3.4, 0.2)] {
                    c.disc(on(x, y), 1.4, 0xf0f0e0);
                    let q = c.to_screen(on(x + 0.4, y));
                    c.put(q.x as i32, q.y as i32, 0x10b0a0);
                }
                c.line(on(0.6, -2.0), on(4.0, -2.6), 0x101418, 1.0);
            }
        }
        Dress::Cape => {
            let sway = (t * 2.0 + p.id as f32).sin() * 1.4 - p.vx * 0.05;
            c.capsule(n + vec2(-f * 1.6, 0.4), body(1.4, -5.0) + vec2(sway, 2.0), 1.6, 3.4, 0x9a2a2a, Some(0xd04a3a));
            // An "A", nearly central.
            let q = c.to_screen(body(0.15, 1.6));
            for (dx, dy) in [(0, -2), (-1, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (1, 1)] {
                c.put(q.x as i32 + dx, q.y as i32 + dy, 0x2a4a8a);
            }
            if head {
                c.capsule(on(0.4, 0.5), on(3.0, 0.5), 0.9, 0.9, 0x2a4a8a, None);
                let q = c.to_screen(on(2.0, 0.5));
                c.put(q.x as i32, q.y as i32, 0xffffff);
            }
        }
        Dress::Clipboard => {
            c.line(n + vec2(f * 1.6, 1.0), ch + vec2(f * 2.4, 2.0), 0x405070, 1.0);
            let q = c.to_screen(if held { hand + vec2(f * 1.0, -2.0) } else { ch });
            c.rect(q.x as i32 - 2, q.y as i32 - 3, 5, 7, 0x8a6438);
            c.rect(q.x as i32 - 1, q.y as i32 - 2, 3, 5, 0xf4f2ea);
            c.rect(q.x as i32 - 1, q.y as i32 - 3, 3, 1, 0xb0b4b8);
        }
        Dress::Guitar => {
            let g = body(0.7, 3.0);
            let nk = (vec2(f * -0.75, -0.55)).normalize();
            c.capsule(g, g + nk * 13.0 * -1.0 * -1.0, 0.8, 0.8, 0x4a2c18, None);
            c.disc(g, 3.2, 0xb8742c);
            c.disc(g - nk * 3.4, 3.8, 0xc8843a);
            c.disc(g - nk * 1.4, 1.1, 0x2a1a10);
            if p.alive {
                let q = g - nk * 1.4 + vec2(0.0, (t * 11.0).sin() * 1.8);
                c.disc(q, 1.3, p.skin);
            }
            if head {
                c.capsule(on(-3.2, 2.6), on(3.4, 2.4), 0.7, 0.7, 0x5a4028, None);
                c.capsule(on(-1.4, 3.0), on(1.4, 3.2), 1.9 * s, 1.7 * s, 0x6a4c30, None);
            }
        }
        Dress::Party if head => {
            let col = [0xe05070, 0x40a0c0, 0xe8b030, 0x60b060][p.id as usize % 4];
            c.capsule(on(-1.0, 2.6), on(-1.8, 7.0), 2.0, 0.5, col, None);
            let q = c.to_screen(on(-1.8, 7.6));
            c.put(q.x as i32, q.y as i32, 0xffffff);
        }
        Dress::Hood => {
            if head {
                c.capsule(on(-1.4, 0.4), on(0.2, 1.8), 3.6 * s, 3.0 * s, 0x6a6458, Some(0x9a9282));
                c.capsule(on(1.4, -0.2), on(2.6, -0.4), 1.6, 1.4, p.skin, None);
                let e = c.to_screen(on(2.4, 0.2));
                c.put(e.x as i32, e.y as i32, 0x141010);
            }
            c.capsule(n, body(0.3, -0.6), 3.0 * s, 3.0 * s, 0x6a6458, None);
            let q = c.to_screen(body(0.2, 2.2));
            c.glow(q.x as i32, q.y as i32, 0x40e0c8, 0.8);
        }
        _ => {}
    }
}

/// An organ, 13 cells square, centred on (cx, cy): the HUD and the street both draw these.
pub fn organ_px(o: Organ) -> [[u32; 13]; 13] {
    let (body, vein) = organ_col(o);
    let shape: [&str; 13] = match o {
        // A foot.
        Organ::Police => ["......##.....", ".....####....", ".....####....", ".....####....", ".....####....", ".....#####...", ".....######..", "....########.", "...##########", "..###########", "..##########.", "..o.o.o.####.", "............."],
        // A finger, on the curl.
        Organ::Armed => ["....####.....", "...######....", "...#oo###....", "...#oo###....", "...######....", "....#####....", "....######...", ".....######..", "......######.", ".......#####.", ".......#####.", ".......####..", "........##..."],
        // A stomach with things in it.
        Organ::Soldier => ["....##.......", "....##.......", "...###.......", "..######.....", "..########...", ".####o#####..", ".##########..", ".###o###o###.", ".###########.", "..####o#####.", "..##########.", "...#######...", ".....###....."],
        // Two glands, dripping.
        Organ::Netter => ["......#......", ".....###.....", "....##.##....", "...##...##...", "..###...###..", ".#####.#####.", ".##o##.##o##.", ".#####.#####.", ".#####.#####.", "..###...###..", "...#.....#...", ".........#...", "...o.....o..."],
        // A windpipe.
        Organ::Sonic => ["..#.......#..", "...#.....#...", "..##.....##..", "...#######...", "....ooooo....", "....#####....", "....ooooo....", "....#####....", "....ooooo....", "....#####....", "...##.#.##...", "..##..#..##..", ".##...#...##."],
        // A heart, lit.
        Organ::Believer => [".............", "..###...###..", ".#####.#####.", ".###########.", ".###########.", ".#####o#####.", ".####ooo####.", "..####o####..", "...###o###...", "....#####....", ".....###.....", "......#......", "............."],
        // A brain, working late.
        Organ::Office => [".............", "...#######...", "..###o#o###..", ".##o##o##o##.", ".#o##o##o###.", ".##o##o###o#.", ".#o##o##o###.", ".##o##o##o##.", "..###o#o###..", "...#######...", ".....###.....", "......##.....", ".......#....."],
        // A liver.
        Organ::Drunk => [".............", "...######....", ".##########..", ".###########.", ".############", ".####o#######", ".#######o####", ".##########..", ".####o####...", "..######.....", "..####.......", "...#.........", "............."],
        // A leg of him, with a frill.
        Organ::Willing => [".o.o.........", "..ooo........", ".oooo........", "...o##.......", "....###......", "....####.....", ".....#####...", ".....#######.", "....########.", "....########.", "....########.", ".....######..", ".......###..."],
        // A gland the shape it wants to be.
        Organ::Fame => ["......#......", "......#......", ".....###.....", ".....###.....", "############.", ".##########..", "..###oo###...", "...##oo##....", "...#######...", "..####.####..", "..##.....##..", ".##.......##.", "............."],
        // An eye that's seen the top.
        Organ::Supe => [".............", "....#####....", "..#########..", ".####ooo####.", ".###ooooo###.", "####oo.oo####", "####o...o####", "####oo.oo####", ".###ooooo###.", ".####ooo####.", "..#########..", "....#####....", "............."],
        // Vertebrae, bolted.
        Organ::Warden => ["....#####....", "..##o###o##..", "....#####....", "......#......", "....#####....", "..##o###o##..", "....#####....", "......#......", "....#####....", "..##o###o##..", "....#####....", "......#......", ".....###....."],
    };
    let mut px = [[0u32; 13]; 13];
    for (y, row) in shape.iter().enumerate() {
        let r = row.as_bytes();
        for x in 0..13 {
            let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < 13 && y < 13 && shape[y as usize].as_bytes()[x as usize] != b'.';
            if r[x] == b'.' {
                continue;
            }
            let (xi, yi) = (x as i32, y as i32);
            let lit = !at(xi, yi - 1) || !at(xi - 1, yi);
            let low = !at(xi, yi + 1) || !at(xi + 1, yi);
            let base = if r[x] == b'o' { vein } else { body };
            px[y][x] = 0xff00_0000 | if lit { mix(base, 0xffffff, 0.35) } else if low { mul(base, 0.6) } else { base };
        }
    }
    px
}

pub fn organ_col(o: Organ) -> (u32, u32) {
    match o {
        Organ::Police => (0x7088b8, 0x384870),
        Organ::Armed => (0xb87a70, 0xe8d0c0),
        Organ::Soldier => (0x8a9058, 0xe8c860),
        Organ::Netter => (0xd87838, 0xf0c070),
        Organ::Sonic => (0x88b0d0, 0x3a5a80),
        Organ::Believer => (0xd0a870, 0xfff4c0),
        Organ::Office => (0xc898a0, 0x804858),
        Organ::Drunk => (0x9a4030, 0xd8a040),
        Organ::Willing => (0xc87858, 0xf8f4ec),
        Organ::Fame => (0xe0b030, 0xfff0b0),
        Organ::Supe => (0xb03850, 0x40d8d0),
        Organ::Warden => (0x788088, 0xd06828),
    }
}

/// A trophy on a cord, about `r` cells across: what you kept of each of them.
pub fn trophy(c: &mut Canvas, at: Vec2, k: RKind, r: f32) {
    let v = |x: f32, y: f32| at + vec2(x, y) * r / 10.0;
    let th = |w: f32| (w * r / 10.0).max(0.6);
    match k {
        RKind::Paragon => {
            // A jaw, gilded.
            for (x0, y0, x1, y1) in [(-8.0, -6.0, -7.0, 2.0), (-7.0, 2.0, 0.0, 7.0), (0.0, 7.0, 7.0, 2.0), (7.0, 2.0, 8.0, -6.0)] {
                c.capsule(v(x0, y0), v(x1, y1), th(2.6), th(2.6), 0xd8a830, Some(0xfff0a0));
            }
            for x in [-5.0, -2.0, 1.0, 4.0] {
                c.capsule(v(x, 2.5), v(x, 0.0), th(1.2), th(1.0), 0xfff8e8, None);
            }
        }
        RKind::Bulwark => {
            c.capsule(v(-5.0, -6.0), v(5.0, 6.0), th(5.5), th(4.0), 0x6a6e76, Some(0xb8bcc4));
            c.line(v(-6.0, 2.0), v(4.0, -5.0), 0x3a3e44, 1.0);
            c.line(v(0.0, 7.0), v(3.0, -2.0), 0x3a3e44, 1.0);
        }
        RKind::Blitz => {
            c.capsule(v(-6.0, 3.0), v(6.0, 5.0), th(3.0), th(2.6), 0xd83a1a, None);
            c.capsule(v(-5.0, -5.0), v(-5.0, 2.0), th(3.0), th(3.2), 0xd83a1a, Some(0xff8060));
            c.line(v(-8.0, 8.0), v(9.0, 8.0), 0xf4f0e0, 1.0);
            c.line(v(-2.0, 0.0), v(4.0, 3.0), 0xf0e040, 1.0);
        }
        RKind::Lumen => {
            for i in 0..14 {
                let a = i as f32 * 0.4488;
                c.disc(v(a.cos() * 7.0, a.sin() * 7.0), th(1.8), 0xc8f8ff);
            }
            c.line(v(0.0, 8.0), v(0.0, 12.0), 0x303438, 1.0);
            let q = c.to_screen(at);
            c.glow(q.x as i32, q.y as i32, 0x40d8f0, 0.6);
        }
        RKind::Gravitas => {
            c.disc(at, th(7.5), 0x3a2868);
            c.disc(v(-1.0, -1.0), th(5.5), 0x6a48b0);
            c.disc(v(-3.0, -3.0), th(1.8), 0xe8d8ff);
            c.line(v(-9.0, 3.0), v(9.0, -3.0), 0xc8a0ff, 0.9);
        }
        RKind::Static => {
            c.capsule(v(-8.0, 0.0), v(8.0, 0.0), th(2.6), th(2.6), 0xc8a860, Some(0xfff0b0));
            c.capsule(v(-5.0, 3.0), v(5.0, 3.0), th(2.2), th(2.2), 0x8a6a30, None);
            for x in [-4.0, 0.0, 3.5] {
                c.disc(v(x, -3.0), th(1.8), 0xe8d070);
            }
            c.glow_line(v(-2.0, -5.0), v(2.0, -10.0), 0x80b0ff, 0.0);
        }
        RKind::Riptide => {
            c.disc(v(2.0, 1.0), th(5.0), 0xd83030);
            c.capsule(v(0.0, -2.0), v(-8.0, -3.0), th(2.2), th(1.8), 0xd83030, Some(0xff9080));
            c.disc(v(2.0, 1.0), th(1.8), 0x501010);
        }
        RKind::Regal => {
            for i in 0..12 {
                let a = i as f32 * 0.5236;
                c.disc(v(a.cos() * 5.0, 3.0 + a.sin() * 5.0), th(1.5), 0xe0c050);
            }
            c.capsule(v(-2.0, -5.0), v(2.0, -5.0), th(2.8), th(2.8), 0x9a1a3a, Some(0xff90b0));
        }
        RKind::Pontifex => {
            for i in 0..16 {
                let a = i as f32 * 0.3927;
                let bend = if (5..8).contains(&i) { 2.5 } else { 0.0 };
                c.disc(v(a.cos() * 8.5, a.sin() * 3.5 + bend), th(1.3), if i % 3 == 0 { 0xfff8d0 } else { 0xffb830 });
            }
        }
        _ => {}
    }
}

/// The little one of you the candles are for: crest, eye, a tin body.
fn effigy(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x - 2, y - 7, 5, 7, 0x6a6e70);
    c.rect(x - 2, y - 7, 5, 1, 0x9aa0a0);
    c.rect(x - 2, y - 11, 4, 4, 0x24282e);
    c.rect(x - 4, y - 13, 4, 2, 0x24282e);
    c.rect(x, y - 10, 2, 1, 0x40e0c8);
}

impl Frame {
    /// A pixel that's only there while the front it's on is.
    fn on_wall(&mut self, g: &Game, x: i32, y: i32, col: u32, k: f32) {
        if !g.world.inb(x, y) {
            return;
        }
        let i = g.world.idx(x, y);
        let m = g.world.mat[i];
        let km = kind(m);
        let has = g.world.bg[i] != 0 && g.world.bg[i] < 16 || km == Kind::Solid && m != GLASS || km == Kind::Prop;
        if g.world.flags[i] & F_OPEN != 0 || !has || km == Kind::Fire {
            return;
        }
        let (sx, sy) = (x - self.c.ox, y - self.c.oy);
        self.c.blend(sx, sy, col, k);
        // A boarded window doesn't shine.
        if sx >= 0 && sy >= 0 && sx < VIEW_W && sy < VIEW_H {
            self.c.emit[(sy * VIEW_W + sx) as usize] = 0;
        }
    }

    fn mark(&mut self, g: &Game, m: &Mark, t: f32) {
        let (x0, y0) = (m.at.x as i32, m.at.y as i32);
        let shut = |x: f32| g.world.buildings.iter().find(|b| x >= b.x0 as f32 && x <= b.x1 as f32).map(|b| super::facade_shut(g, b)).unwrap_or(1.0);
        match &m.k {
            MarkK::Boards { w, h } => {
                let k = shut(m.at.x + *w as f32 * 0.5);
                if k < 0.02 {
                    return;
                }
                for y in 0..*h {
                    for x in 0..*w {
                        let plank = y / 6;
                        // Each cut a bit long, nailed on a bit crooked, one missing.
                        let r = hash2(plank, x0, 61);
                        let lean = (r % 5) as i32 - 2;
                        let yy = y + lean * (x - w / 2) / (w / 2).max(1);
                        let p = yy.div_euclid(6);
                        let rr = hash2(p, x0, 61);
                        if yy.rem_euclid(6) == 5 || p < 0 || x < (rr >> 4) as i32 % 4 || x >= w - (rr >> 7) as i32 % 5 {
                            self.on_wall(g, x0 + x, y0 + y, 0x120c08, k * 0.9);
                            continue;
                        }
                        let base = [0xa88458, 0x957248, 0xb8945f, 0x8a6a48][rr as usize % 4];
                        let grain = 0.86 + (hash2(x / 7, yy, x0 as u32) % 22) as f32 * 0.01;
                        let nail = (x == 3 || x == w - 5 || x == w / 2) && yy.rem_euclid(6) == 2;
                        self.on_wall(g, x0 + x, y0 + y, if nail { 0x2a2624 } else { mul(base, grain) }, k);
                    }
                }
            }
            MarkK::Poster { coat } => {
                let k = shut(m.at.x);
                for y in 0..32 {
                    for x in 0..26 {
                        let torn = y > 28 && hash2(x / 3, x0, 5) % 3 == 0;
                        if torn {
                            continue;
                        }
                        let (cx, cy) = (x - 13, y - 9);
                        let edge = x == 0 || y == 0 || x == 25 || y == 31;
                        let mut col = if edge { 0xb8ae98 } else { 0xe4dcc4 };
                        // The photofit: a coat, and nothing much where the face goes.
                        if (9..24).contains(&y) {
                            if cx * cx + (cy - 3) * (cy - 3) <= 9 {
                                col = if cy == 3 && (cx == 1 || cx == 2) { 0x10a090 } else { 0x3a3434 };
                            } else if y >= 16 && cx.abs() <= 3 + (y - 16) {
                                col = if cx.abs() <= 0 { mul(*coat, 0.7) } else { *coat };
                            }
                        }
                        if y == 27 && (4..22).contains(&x) && x % 4 != 0 {
                            col = 0x5a5248;
                        }
                        self.on_wall(g, x0 + x, y0 + y, col, k);
                    }
                }
                self.wall_text(g, x0 + 2, y0 + 2, "WANTED", 0xa01820, 1, k);
            }
            MarkK::Missing { n } => {
                let k = shut(m.at.x);
                let skin = [0xf1c8a8, 0xc68a64, 0x6e4630, 0xe0ac88][*n as usize % 4];
                let hair = [0x2a1c14, 0x8a6a40, 0xc8c0b0, 0x7a2a1a][(*n >> 3) as usize % 4];
                for y in 0..12 {
                    for x in 0..9 {
                        let mut col = 0xeeeae0;
                        if y < 2 && x % 5 != 0 {
                            col = 0xb02020;
                        } else if (3..9).contains(&y) && (2..7).contains(&x) {
                            col = if y == 3 || (*n >> 6) % 2 == 0 && x == 2 { hair } else if y > 7 { 0x4a5a7a } else { skin };
                        } else if y == 10 && x % 3 != 0 {
                            col = 0x8a8a84;
                        }
                        self.on_wall(g, x0 + x, y0 + y, col, k);
                    }
                }
            }
            MarkK::Paint { text, col } => {
                let k = shut(m.at.x);
                self.wall_text(g, x0, y0, text, *col, 2, k * 0.92);
            }
            MarkK::Flowers { n } => {
                let (sx, sy) = (x0 - self.c.ox, y0 - self.c.oy);
                if !g.world.walk_blocked(x0, y0 + 1) {
                    return;
                }
                for i in 0..4 {
                    let r = hash2(i, *n as i32, 7);
                    let bx = sx - 12 + i * 7;
                    let col = [0xe04858, 0xf4f0e8, 0xf0b840, 0xb868c8, 0xf08aa0][r as usize % 5];
                    // Cellophane, stalks, heads.
                    for d in 0..7 {
                        let w = d / 3 + 1;
                        for x in -w..=w {
                            self.c.blend(bx + x, sy - 1 - d, 0xc8d8dc, 0.35);
                        }
                        self.c.put(bx, sy - 1 - d, 0x3a6a38);
                    }
                    for (dx, dy) in [(-2, -8), (0, -9), (2, -8), (-1, -7), (1, -7)] {
                        self.c.put(bx + dx, sy + dy, col);
                        self.c.put(bx + dx, sy + dy - 1, mix(col, 0xffffff, 0.3));
                    }
                }
                // A frame with someone in it.
                let fx = sx + 16;
                self.c.rect(fx - 4, sy - 12, 9, 12, 0x5a3a20);
                self.c.rect(fx - 3, sy - 11, 7, 10, 0xd8d4c8);
                self.c.rect(fx - 1, sy - 9, 3, 4, [0xe0ac88, 0x9a6444, 0xf1c8a8][*n as usize % 3]);
                self.c.rect(fx - 2, sy - 5, 5, 3, 0x4a6a8a);
            }
            MarkK::Shrine { n } => {
                if !g.world.walk_blocked(x0, y0 + 1) {
                    return;
                }
                self.shrine(x0, y0, *n, t);
            }
        }
    }

    fn shrine(&mut self, x0: i32, y0: i32, n: u32, t: f32) {
        let (sx, sy) = (x0 - self.c.ox, y0 - self.c.oy);
        self.c.rect(sx - 7, sy - 5, 14, 5, 0x5a4a3c);
        self.c.rect(sx - 8, sy - 6, 16, 1, 0x8a7460);
        effigy(&mut self.c, sx, sy - 6);
        for i in 0..7 {
            let r = hash2(i, n as i32, 13);
            let x = sx - 15 + i * 5 + (r % 3) as i32 - 1;
            let up = if (x - sx).abs() < 8 { 6 } else { 0 };
            if (x - sx).abs() < 5 {
                continue;
            }
            let h = 2 + (r >> 5) as i32 % 4;
            self.c.rect(x, sy - up - h, 2, h, 0xe8e0cc);
            let fl = (t * 9.0 + i as f32 * 1.9).sin();
            self.c.glow(x, sy - up - h - 1, 0xffb040, 1.0);
            self.c.glow(x, sy - up - h - 2, 0xffe090, 0.7 + 0.3 * fl);
            self.c.mark_emit(x, sy - up - h - 1);
        }
        self.add_light(sx as f32, sy as f32 - 8.0, 0xffa850, 210.0 + 24.0 * (t * 7.0).sin(), 46.0);
    }

    /// Paint on brick, by hand: it leans, and it runs.
    fn wall_text(&mut self, g: &Game, x: i32, y: i32, s: &str, col: u32, scale: i32, k: f32) {
        for (i, chr) in s.chars().enumerate() {
            let gl = glyph(chr);
            let bx = x + i as i32 * 4 * scale;
            let by = y + if scale > 1 { (hash2(i as i32, x, 3) % 3) as i32 - 1 } else { 0 };
            for (row, bits) in gl.iter().enumerate() {
                for cx in 0..3 {
                    if bits >> (2 - cx) & 1 == 0 {
                        continue;
                    }
                    for dy in 0..scale {
                        for dx in 0..scale {
                            self.on_wall(g, bx + cx * scale + dx, by + row as i32 * scale + dy, col, k);
                        }
                    }
                    if scale > 1 && row == 4 && hash2(bx + cx, y, 9) % 4 == 0 {
                        for d in 0..2 + (hash2(bx, cx, 2) % 5) as i32 {
                            self.on_wall(g, bx + cx * scale, by + 5 * scale + d, col, k * 0.8);
                        }
                    }
                }
            }
        }
    }

    fn prop(&mut self, g: &Game, p: &Prop, t: f32, front: bool) {
        if p.gone {
            return;
        }
        let (sx, sy) = (p.at.x as i32 - self.c.ox, p.at.y as i32 - self.c.oy);
        let f = p.flip;
        let fi = f as i32;
        // Wheels are drawn with the vehicles, so what's in the hearse goes over them.
        if front != (p.k == PropK::Coffin) {
            return;
        }
        let c = &mut self.c;
        match p.k {
            PropK::Cash => {
                c.rect(sx - 7, sy - 34, 15, 34, 0x2a4a8a);
                c.rect(sx - 7, sy - 34, 15, 1, 0x6a90d0);
                c.rect(sx - 7, sy - 34, 1, 34, 0x4a70b0);
                c.text(sx - 7, sy - 32, "CASH", 0xf4e8a0, 1, false);
                c.rect(sx - 5, sy - 25, 11, 8, 0x0c2018);
                for k in 0..3 {
                    c.rect(sx - 4, sy - 24 + k * 2, 5 + (k * 3) % 5, 1, 0x60e0a0);
                }
                for y in 0..3 {
                    for x in 0..3 {
                        c.rect(sx - 4 + x * 3, sy - 15 + y * 2, 2, 1, 0xb8bcc0);
                    }
                }
                c.rect(sx - 4, sy - 7, 9, 2, 0x101010);
                for y in 0..8 {
                    for x in 0..11 {
                        c.mark_emit(sx - 5 + x, sy - 25 + y);
                    }
                }
                self.add_light(sx as f32 - 10.0 * f, sy as f32 - 20.0, 0x60e0a0, 160.0, 34.0);
            }
            PropK::Box | PropK::Table => {
                let (w, h) = if p.k == PropK::Box { (8, 7) } else { (13, 12) };
                if p.k == PropK::Box {
                    c.rect(sx - w, sy - h, w * 2 + 1, h, 0x8a6438);
                    c.rect(sx - w, sy - h, w * 2 + 1, 1, 0xb88c58);
                    c.rect(sx - w, sy - 4, w * 2 + 1, 1, 0x5a4024);
                    c.text(sx - 7, sy - h + 1, "SOAP", 0x3a2814, 1, false);
                } else {
                    // A trestle with a cloth on it: the cells behind only hold it up.
                    c.rect(sx - w, sy - h, w * 2 + 1, h, 0x20242a);
                    c.rect(sx - w - 1, sy - h, w * 2 + 3, 7, 0xd8d4c8);
                    c.rect(sx - w - 1, sy - h, w * 2 + 3, 1, 0xf8f4e8);
                    for k in 0..4 {
                        c.rect(sx - 9 + k * 5, sy - h - 2 - k % 2, 4, 2 + k % 2, [0xf0f0ea, 0xe0d8c0, 0xf0f0ea, 0xc8d0d8][k as usize]);
                    }
                }
            }
            PropK::Crate => {
                let jolt = if !p.open && (t * 0.9).fract() < 0.12 { 1 } else { 0 };
                let (w, h) = (15i32, 24i32);
                let y0 = sy - h - jolt;
                for y in 0..h {
                    for x in -w..=w {
                        let frame = x.abs() >= w - 1 || y < 2 || y >= h - 2 || (x * h / w - (y * 2 - h)).abs() < 3;
                        let col = if p.open && !frame && y > 3 { 0x0c0a0a } else if frame { 0x9a7a4c } else if x.rem_euclid(6) == 0 { 0x5a4428 } else { 0x7a5c36 };
                        c.put(sx + x, y0 + y, col);
                    }
                }
                if !p.open {
                    c.rect(sx - 12, y0 + 8, 25, 7, 0xd06020);
                    c.text(sx - 11, y0 + 9, "DO NOT", 0x18181c, 1, false);
                }
            }
            PropK::Booth => {
                for y in 0..16 {
                    for x in -12..=12 {
                        c.put(sx + x, sy - 16 + y, if (x + 12) / 4 % 2 == 0 { 0xc83030 } else { 0xf0e8d8 });
                    }
                }
                for x in [-12, 11] {
                    c.rect(sx + x, sy - 44, 2, 30, 0x5a4028);
                }
                c.rect(sx - 13, sy - 17, 27, 2, 0x7a5a38);
                // The board over it.
                let s = "SEE THE MONSTER";
                let w = Canvas::text_w(s, 1);
                c.rect(sx - w / 2 - 4, sy - 56, w + 8, 14, 0x1a1420);
                c.rect(sx - w / 2 - 3, sy - 55, w + 6, 12, 0xf0d060);
                c.text(sx - w / 2, sy - 52, s, 0x8a1020, 1, false);
                for k in 0..=(w + 6) / 6 {
                    let on = ((t * 4.0) as i32 + k) % 2 == 0;
                    let x = sx - w / 2 - 3 + k * 6;
                    c.glow(x, sy - 56, 0xffe090, if on { 1.0 } else { 0.25 });
                    c.glow(x, sy - 43, 0xffe090, if on { 0.25 } else { 1.0 });
                }
                self.add_light(sx as f32, sy as f32 - 50.0, 0xffd070, 200.0, 50.0);
            }
            PropK::Bag => {
                // The monster.
                let b = ((t * 1.1).sin() * 0.8) as i32;
                for y in 0..14 {
                    let w = [2, 3, 2, 4, 6, 8, 9, 10, 10, 11, 11, 11, 10, 9][y as usize] + if y > 5 { b } else { 0 };
                    for x in -w..=w {
                        let fold = (x * 2 + y).rem_euclid(9) == 0 && y > 4 || y == 4;
                        c.put(sx + x, sy - 14 + y, if fold { 0x4a4e58 } else { 0x1a1c22 });
                    }
                }
                for x in [-4, 3] {
                    c.rect(sx + x, sy - 7, 2, 2, 0xf0f0e0);
                }
            }
            PropK::Arch => {
                let mut last = vec2(sx as f32 - 24.0, sy as f32);
                for k in 1..=20 {
                    let a = std::f32::consts::PI * (1.0 - k as f32 / 20.0);
                    let q = vec2(sx as f32 + a.cos() * 24.0, sy as f32 - 22.0 - a.sin() * 26.0);
                    let q = if k == 20 { vec2(sx as f32 + 24.0, sy as f32) } else { q };
                    c.screen_line(last, q, 0xe8e4dc, 1.0);
                    last = q;
                    for j in 0..3 {
                        let r = hash2(k, j, 21);
                        let col = [0xf0f0ea, 0xf0a8b8, 0xe05878, 0x5a9a50, 0x4a8a48][r as usize % 5];
                        let (dx, dy) = ((r >> 4) as i32 % 5 - 2, (r >> 8) as i32 % 5 - 2);
                        c.rect(q.x as i32 + dx, q.y as i32 + dy, 2, 2, col);
                    }
                }
            }
            PropK::Camera => {
                for dx in [-7, 0, 7] {
                    c.screen_line(vec2(sx as f32, sy as f32 - 22.0), vec2((sx + dx) as f32, sy as f32), 0x3a3c42, 1.0);
                }
                c.rect(sx - 6, sy - 31, 12, 9, 0x24262c);
                c.rect(sx - 6, sy - 31, 12, 1, 0x5a5e68);
                c.rect(sx + 6 * fi - if f < 0.0 { 5 } else { 0 }, sy - 29, 5, 5, 0x3a3e48);
                c.disc(vec2(p.at.x - 4.0, p.at.y - 34.0), 3.0, 0x1c1e22);
                c.disc(vec2(p.at.x + 3.0, p.at.y - 34.0), 3.0, 0x1c1e22);
                if (t * 1.5).fract() < 0.6 {
                    c.glow(sx - 5 * fi, sy - 30, 0xff3020, 1.0);
                }
            }
            PropK::Light => {
                c.screen_line(vec2(sx as f32, sy as f32 - 44.0), vec2(sx as f32, sy as f32), 0x3a3c42, 1.0);
                for dx in [-6, 6] {
                    c.screen_line(vec2(sx as f32, sy as f32 - 12.0), vec2((sx + dx) as f32, sy as f32), 0x3a3c42, 1.0);
                }
                c.rect(sx - 5, sy - 52, 10, 9, 0x2a2c32);
                for y in 0..7 {
                    c.rect(sx - if f > 0.0 { 6 } else { -4 }, sy - 51 + y, 2, 1, 0xfff4d8);
                    c.mark_emit(sx - 5 * fi, sy - 51 + y);
                }
                self.add_light(sx as f32 - 24.0 * f, sy as f32 - 26.0, 0xfff0d0, 520.0, 60.0);
            }
            PropK::Hat => {
                c.rect(sx - 4, sy - 2, 9, 2, 0x4a3420);
                c.rect(sx - 2, sy - 3, 5, 1, 0x1a1410);
                c.put(sx, sy - 3, 0xe0c060);
                c.put(sx + 2, sy - 3, 0xb0b4b8);
            }
            PropK::Shrine => self.shrine(p.at.x as i32, p.at.y as i32, 5, t),
            PropK::Coffin => {
                let jolt = if !p.open && (t * 0.8).fract() < 0.1 { 1 } else { 0 };
                // A window down the side of the hearse, and him in it.
                c.rect(sx - 17, sy - 9, 33, 11, 0x8aa0b0);
                c.rect(sx - 17, sy - 9, 33, 1, 0xc8d8e0);
                let y = sy - 5 - jolt;
                if p.open {
                    c.rect(sx - 14, y, 27, 5, 0x5a3418);
                    c.rect(sx - 13, y, 25, 2, 0xe8e0e8);
                    c.screen_line(vec2(sx as f32 + 13.0, y as f32), vec2(sx as f32 + 19.0, y as f32 - 14.0), 0x8a5428, 1.0);
                    c.screen_line(vec2(sx as f32 + 14.0, y as f32), vec2(sx as f32 + 20.0, y as f32 - 14.0), 0x6a3c1c, 1.0);
                } else {
                    c.rect(sx - 14, y, 27, 6, 0x7a4822);
                    c.rect(sx - 14, y, 27, 1, 0xb87840);
                    for x in [-9, -1, 7] {
                        c.rect(sx + x, y + 3, 3, 1, 0xe0c060);
                    }
                }
                for (k, x) in [-10, -6, 5, 9].iter().enumerate() {
                    c.rect(sx + x, y - 2, 2, 2, [0xf0f0ea, 0xe04858, 0xf0f0ea, 0xf0b840][k]);
                }
            }
            PropK::Van | PropK::Hearse => {}
        }
        let _ = g;
    }

    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_life(&mut self, g: &Game, t: f32, front: bool) {
        let cx = g.cam.x;
        if !front {
            for m in g.life.marks.iter().filter(|m| (m.at.x - cx).abs() < VIEW_W as f32 * 0.5 + 170.0) {
                self.mark(g, m, t);
            }
        }
        // Enough to see them by.
        if let Some(sc) = g.life.scene.as_ref().filter(|_| !front) {
            let q = self.c.to_screen(sc.at);
            self.add_light(q.x, q.y - 20.0, 0xffe0b8, 150.0, 80.0);
        }
        for p in g.life.props.iter().filter(|p| (p.at.x - cx).abs() < VIEW_W as f32 * 0.5 + 70.0) {
            self.prop(g, p, t, front);
        }
        if !front {
            return;
        }
        // The one you're wearing, at your belt.
        if let Some(k) = g.life.trophy.kind.filter(|_| !g.player.disguised && g.player.alive()) {
            let pl = &g.player;
            let hip = pl.m.pos - vec2(-pl.facing * 1.0, 17.0);
            let swing = vec2((t * 3.0).sin() * 0.5 - pl.m.vel.x * 0.006, 3.0);
            self.c.line(hip, hip + swing, 0x6a5a48, 1.0);
            trophy(&mut self.c, hip + swing + vec2(0.0, 1.5), k, 3.4);
            if g.life.trophy.fired > 0.0 {
                let q = self.c.to_screen(hip + swing);
                self.add_light(q.x, q.y, k.colors().1, 500.0 * g.life.trophy.fired, 40.0);
            }
        }
        // What you've just eaten, on its way down.
        if let Some((o, from, age)) = g.life.going_down {
            let u = (age / 0.8).min(1.0);
            let e = u * u * (3.0 - 2.0 * u);
            let to = g.player.chest();
            let at = from.lerp(to, e) - vec2(0.0, (u * std::f32::consts::PI).sin() * 26.0);
            let s = self.c.to_screen(at);
            let px = organ_px(o);
            for (y, row) in px.iter().enumerate() {
                for (x, col) in row.iter().enumerate() {
                    if col >> 24 != 0 {
                        self.c.put(s.x as i32 - 6 + x as i32, s.y as i32 - 6 + y as i32, col & 0xffffff);
                    }
                }
            }
            self.add_light(s.x, s.y, organ_col(o).0, 220.0, 26.0);
        }
    }
}
