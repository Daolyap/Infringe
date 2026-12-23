//! HMP Dreadnought: wings, yards, walls and a riot waiting to start (`sim/riot.rs`).

use super::plan::*;
use crate::rng::{hash2, Rng};
use crate::sim::gen::*;
use crate::sim::mat::*;
use crate::sim::world::{Building, World};
use macroquad::math::vec2;

const GY: i32 = GROUND_Y;
/// Cell doors are this far apart along a landing.
const BAY: i32 = 42;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    Wing,
    Canteen,
    Laundry,
    Admin,
    Yard,
}

const WINGS: &[&str] = &["A WING (REMAND)", "B WING (LIFERS)", "C WING (LATERS)", "D WING (VULNERABLE)", "E WING (CELEBRITIES)", "F WING (F FOR WING)"];
const NOTICES: &[&[&str]] = &[
    &["DAYS SINCE", "LAST RIOT", "0"],
    &["NO SMILING", "ON LANDINGS"],
    &["REHABILITATION", "THIS WAY", "(BRICKED UP)"],
    &["REPORT ALL", "TUNNELS TO", "D. BURROWS"],
    &["VISITS ARE", "A PRIVILEGE", "SO IS AIR"],
    &["THIS WING IS", "SPONSORED", "BY ANOTHER"],
    &["CHESS CLUB", "CANCELLED", "(STABBING)"],
    &["CHOIR", "THURSDAYS", "NO SHANKS"],
];

pub fn build(mut world: World, seed: u64, width: i32, hour: f32) -> Town {
    let mut lay = Rng::new(seed ^ 0xD4EA_D0);
    let mut g = Gen::new(&mut world, seed, hour);
    g.mural_on();
    g.ground(0, width, ASPHALT);
    // Outside: a bus stop nobody waits at, a car park, a sign.
    g.lamp(60);
    g.bench(150);
    g.bus_stop(330);
    g.lamp(300);
    g.lamp(500);
    g.rect(420, GY - 30, 422, GY, POST);
    g.rect(530, GY - 30, 532, GY, POST);
    g.board(476, GY - 44, "HMP DREADNOUGHT: TURN BACK", 0xf0ece0, SIGN, false);
    g.rect(420, GY - 33, 532, GY - 30, POST);
    for _ in 0..3 {
        let x = g.rng.range(380.0, 560.0);
        g.spawns.push(Spawn { x, y: GY as f32, xmin: 0.0, xmax: 600.0, indoors: false, believer: false });
    }
    let gate = 620;
    gatehouse(&mut g, gate, 150);
    let gate1 = gate + 150;
    // Inside: the same prison, never in the same order.
    let mut parts = vec![Part::Wing, Part::Canteen, Part::Laundry, Part::Admin, Part::Yard, Part::Wing];
    parts.push(if lay.chance(0.5) { Part::Wing } else { Part::Yard });
    for i in (1..parts.len()).rev() {
        parts.swap(i, lay.int(0, i as i32 + 1) as usize);
    }
    // Somewhere open to come in to, and never two yards or two wings side by side if it can help it.
    if let Some(k) = parts.iter().position(|p| *p == Part::Yard) {
        parts.swap(0, k);
    }
    for i in 1..parts.len() - 1 {
        if parts[i] == parts[i - 1] {
            if let Some(j) = (i + 1..parts.len()).find(|j| parts[*j] != parts[i]) {
                parts.swap(i, j);
            }
        }
    }
    let end = width - 330;
    let mut sizes: Vec<i32> = parts
        .iter()
        .map(|p| match p {
            Part::Wing => BAY * lay.int(14, 18) + 60,
            Part::Canteen => lay.int(340, 420),
            Part::Laundry => lay.int(270, 330),
            Part::Admin => lay.int(200, 240),
            Part::Yard => lay.int(440, 560),
        })
        .collect();
    while sizes.iter().sum::<i32>() + 50 * parts.len() as i32 > end - gate1 - 60 && parts.len() > 1 {
        parts.pop();
        sizes.pop();
    }
    let gap = ((end - gate1 - 20 - sizes.iter().sum::<i32>()) / (parts.len() as i32 + 1)).max(40);
    let mut names: Vec<&str> = WINGS.to_vec();
    let mut x = gate1 + gap;
    for (part, w) in parts.iter().zip(sizes) {
        // Between them: a wire fence, a lamp, somebody on patrol.
        if gap > 60 {
            g.lamp(x - gap / 2);
            fence(&mut g, x - gap / 2 - 26, x - gap / 2 - 10);
        }
        match part {
            Part::Wing => {
                let name = names.swap_remove(lay.int(0, names.len() as i32) as usize);
                let st = lay.int(3, 5);
                wing(&mut g, x, w, st, name);
            }
            Part::Canteen => canteen(&mut g, x, w),
            Part::Laundry => laundry(&mut g, x, w),
            Part::Admin => admin(&mut g, x, w),
            Part::Yard => yard(&mut g, x, w, lay.chance(0.5)),
        }
        x += w + gap;
    }
    // The back wall, a gate the bins go out of, and the moor.
    wall(&mut g, end);
    tower(&mut g, end - 46);
    for _ in 0..3 {
        let x = g.rng.int(end + 60, width - 60);
        g.tree(x);
    }
    g.landmarks.push((gate as f32 + 75.0, "HMP Dreadnought".into()));
    let (spawns, lamps, landmarks) = g.finish();
    world.seal_buildings();
    Town { world, spawns, lamps, player_spawn: vec2(200.0, GY as f32), district: District::Prison, landmarks, road: (0.0, gate as f32 - 6.0) }
}

fn brick(x: i32, y: i32, base: u32, seed: u32) -> u32 {
    let row = y.div_euclid(4);
    let off = if row % 2 == 0 { 0 } else { 4 };
    if y.rem_euclid(4) == 0 || (x + off).rem_euclid(8) == 0 {
        tone(base, 0.78)
    } else {
        tone(base, 0.95 + (hash2((x + off).div_euclid(8), row, seed) % 10) as f32 / 100.0)
    }
}

fn fence(g: &mut Gen, x0: i32, x1: i32) {
    for x in x0..x1 {
        for y in GY - 44..GY {
            if (x + y).rem_euclid(6) == 0 || (x - y).rem_euclid(6) == 0 || y == GY - 44 || x == x0 {
                g.put(x, y, POST);
            }
        }
    }
}

/// The outer wall, with razor wire, and a door in it for the bins.
fn wall(g: &mut Gen, x: i32) {
    g.wall(x, GY - 130, x + 14, GY - 40, BRICK, 3);
    g.rect(x, GY - 40, x + 14, GY, DOOR);
    g.rect(x - 3, GY - 134, x + 17, GY - 130, CONCRETE);
    for k in 0..6 {
        for a in 0..14 {
            let t = a as f32 * 0.45;
            g.put((x as f32 - 2.0 + k as f32 * 3.4 + t.cos() * 3.0) as i32, (GY as f32 - 138.0 + t.sin() * 3.0) as i32, POST);
        }
    }
}

/// A block you always see into: end walls with doors, one-way floors, stairs at alternate ends.
#[allow(clippy::too_many_arguments)]
fn block(g: &mut Gen, x0: i32, w: i32, storeys: i32, sh: i32, face: u8, name: &str, stairs: bool, paint: impl Fn(i32, i32, i32) -> u32) {
    let x1 = x0 + w;
    let top = GY - storeys * sh;
    g.paint(x0, top, x1, GY, |x, y| {
        let s = (GY - 1 - y) / sh;
        Some(paint(x, GY - s * sh - y, s))
    });
    let seed = x0 as u32;
    for (a, b) in [(x0, x0 + 8), (x1 - 8, x1)] {
        g.wall(a, top, b, GY, face, seed);
        g.rect(a, GY - 38, b, GY, DOOR);
        for s in 1..storeys {
            // A barred window at the end of each landing.
            let y = GY - s * sh;
            g.rect(a, y - 34, b, y - 14, GLASS);
            for k in 0..3 {
                g.rect(a, y - 34 + k * 8, b, y - 33 + k * 8, STEEL);
            }
        }
    }
    for s in 1..=storeys {
        let y = GY - s * sh;
        g.slab(x0 + 8, x1 - 8, y, 4, CONCRETE);
        g.rect(x0, y, x0 + 8, y + 4, CONCRETE);
        g.rect(x1 - 8, y, x1, y + 4, CONCRETE);
        if stairs && s < storeys {
            let lo = y + sh;
            if s % 2 == 1 {
                g.stair(x0 + 14, lo, y, 1, 0x4a5a6a);
            } else {
                g.stair(x1 - 15, lo, y, -1, 0x4a5a6a);
            }
        }
    }
    // A parapet, and vents nobody's fitted through yet.
    g.rect(x0 - 2, top - 7, x0 + 6, top, CONCRETE);
    g.rect(x1 - 6, top - 7, x1 + 2, top, CONCRETE);
    let mut x = x0 + 70;
    while x < x1 - 50 {
        g.rect(x, top - 12, x + 18, top, SHEET);
        x += g.rng.int(110, 200);
    }
    let b = Building { x0, x1: x1 - 1, top: top - 7, ground: GY, style: CUTAWAY, storeys: storeys as u8, storey_h: sh, cells0: 0, cells: 0, toppled: false, dirty: true, name: name.into(), seed, face: [120, 110, 100] };
    g.w.buildings.push(b);
}

fn gatehouse(g: &mut Gen, x0: i32, w: i32) {
    block(g, x0, w, 3, 46, STONE, "THE GATEHOUSE", true, |x, up, s| {
        if s == 0 {
            // The arch: cobbles and shadow.
            return tone(0x4a4640, if (x / 9 + up / 7) % 2 == 0 { 0.85 } else { 1.0 });
        }
        if up < 14 { tone(0x3a5a4a, if up == 13 { 1.3 } else { 0.9 }) } else { tone(0xb8b4a0, 0.8) }
    });
    let x1 = x0 + w;
    // Two turrets, for confidence.
    for x in [x0 - 8, x1 - 16] {
        g.wall(x, GY - 190, x + 24, GY - 138, STONE, 9);
        for k in 0..3 {
            g.rect(x + k * 9, GY - 197, x + k * 9 + 6, GY - 190, STONE);
        }
        g.rect(x + 10, GY - 176, x + 13, GY - 156, GLASS);
    }
    g.board((x0 + x1) / 2, GY - 160, "HMP DREADNOUGHT", 0xf0ece0, SIGN, false);
    g.rect((x0 + x1) / 2 - 26, GY - 149, (x0 + x1) / 2 - 24, GY - 138, POST);
    g.rect((x0 + x1) / 2 + 24, GY - 149, (x0 + x1) / 2 + 26, GY - 138, POST);
    g.notice(x0 + 110, GY - 36, &["LEAVE HOPE", "AND PHONES"], 0xe8e4d4, 0x7a1c1c);
    for s in 1..3 {
        g.furniture(Style::Office, x0 + 70, x1 - 10, GY - s * 46);
    }
    g.lamps.push(vec2((x0 + 75) as f32, (GY - 40) as f32));
    g.rect(x0 + 70, GY - 42, x0 + 80, GY - 40, LAMP);
    for k in 0..3 {
        g.cast(Job::Officer, (x0 + 30 + k * 40) as f32, (GY - if k == 1 { 46 } else { 0 }) as f32, x0 as f32 + 12.0, x1 as f32 - 12.0);
    }
}

fn wing(g: &mut Gen, x0: i32, w: i32, storeys: i32, name: &str) {
    let x1 = x0 + w;
    let sh = 46;
    let paint = *g.rng.pick(&[0x4a7a6a, 0x4a6a8a, 0x8a6a3a, 0x7a4a4a, 0x5a6a4a]);
    let seed = g.rng.next_u64() as u32;
    block(g, x0, w, storeys, sh, BRICK, name, true, |x, up, _| {
        // Painted brick, gloss to shoulder height so it wipes down.
        match up {
            0..=1 => 0x2a2a2c,
            2..=17 => brick(x, up, tone(paint, 0.82), seed),
            18 => tone(paint, 0.5),
            _ => tone(brick(x, up, 0xc8c2aa, seed), 0.86 - (up - 18) as f32 * 0.006),
        }
    });
    let id = g.w.plan.wings.len() as u8;
    g.w.plan.wings.push((x0 as f32, x1 as f32, name.split(" (").next().unwrap_or(name).into()));
    let mut number = 1;
    for s in 0..storeys {
        let y = GY - s * sh;
        let mut k = 0;
        let mut x = x0 + 34;
        while x < x1 - 30 {
            k += 1;
            // Not behind a flight of stairs.
            let stairs = |t: i32| t % 2 == 0 && x < x0 + 74 || t % 2 == 1 && x > x1 - 74;
            let clear = !(s < storeys - 1 && stairs(s));
            // A notice where a door might be, now and then.
            let post = (x + 6 - x0 - 97).rem_euclid(126);
            if clear && s > 0 && (k + s) % 5 == 4 && (36..90).contains(&post) {
                let n = NOTICES[g.rng.int(0, NOTICES.len() as i32) as usize];
                g.notice(x + 6, y - 40, n, 0xe8e4d0, 0x2a2a30);
            } else if clear {
                g.w.plan.cells.push(Cell { at: vec2(x as f32, y as f32), wing: id, occupied: hash2(x, s, seed) % 100 < 46, open: 0.0, fuse: -1.0, hp: 34.0 });
                g.write(x, y - 39, &format!("{}", number), 0x4a4a48, 1);
            }
            number += 1;
            x += BAY;
        }
        // Lights over the landing, and what holds it up.
        let mut x = x0 + 60;
        while x < x1 - 40 {
            g.rect(x, y - sh + 4, x + 18, y - sh + 6, LAMP);
            g.lamps.push(vec2(x as f32 + 9.0, (y - sh + 5) as f32));
            x += 126;
        }
        let mut x = x0 + 97;
        while x < x1 - 60 {
            g.rect(x, y - sh + 4, x + 2, y, POST);
            x += 126;
        }
        // Officers on every landing; inmates out for association on the ground.
        for _ in 0..if s == 0 { 3 } else { 1 } {
            let px = g.rng.range(x0 as f32 + 90.0, x1 as f32 - 90.0);
            g.cast(Job::Officer, px, y as f32, x0 as f32 + 14.0, x1 as f32 - 14.0);
        }
        if s == 0 {
            for _ in 0..5 {
                let px = g.rng.range(x0 as f32 + 80.0, x1 as f32 - 80.0);
                g.cast(Job::Inmate, px, y as f32, x0 as f32 + 14.0, x1 as f32 - 14.0);
            }
            // A pool table with one ball.
            let tx = (x0 + x1) / 2 + g.rng.int(-80, 40);
            g.rect(tx, y - 14, tx + 40, y - 10, PROP);
            g.rect(tx + 3, y - 10, tx + 6, y, PROP);
            g.rect(tx + 34, y - 10, tx + 37, y, PROP);
            g.rect(tx + 18, y - 16, tx + 20, y - 14, PINT);
        }
    }
    // The lock box: by a door, at hitting height.
    let bx = if hash2(x0, 1, seed) % 2 == 0 { x1 - 22 } else { x0 + 97 + 126 - 20 };
    g.w.plan.boxes.push(LockBox { at: vec2(bx as f32, GY as f32 - 26.0), wing: id, broken: false });
    // Its name on the roof, where the helicopters can read it.
    let mid = (x0 + x1) / 2;
    let top = GY - storeys * sh;
    let sw = width_of(name, 1) + 10;
    g.rect(mid - sw / 2 + 4, top - 10, mid - sw / 2 + 6, top, POST);
    g.rect(mid + sw / 2 - 6, top - 10, mid + sw / 2 - 4, top, POST);
    g.board(mid, top - 21, name, 0xf0ece0, SIGN, false);
    g.landmarks.push((mid as f32, format!("{} Wing", &name[..1])));
}

fn canteen(g: &mut Gen, x0: i32, w: i32) {
    let x1 = x0 + w;
    let sh = 80;
    block(g, x0, w, 1, sh, BRICK, "THE CANTEEN", false, |x, up, _| {
        // White tiles, mostly.
        let grout = up % 7 == 0 || x.rem_euclid(7) == 0;
        let id = hash2(x.div_euclid(7), up / 7, 21) % 40;
        let base = if up < 28 { 0x8aa098 } else if id == 0 { 0x8a8a78 } else { 0xccc8b8 };
        tone(base, if grout { 0.62 } else { 0.82 })
    });
    // The hatch.
    let hx = if g.rng.chance(0.5) { x0 + 60 } else { x1 - 60 };
    g.paint_rect(hx - 32, GY - 50, hx + 32, GY - 18, 0x2a2824);
    g.paint_rect(hx - 34, GY - 53, hx + 34, GY - 50, 0x7a7c80);
    g.rect(hx - 34, GY - 18, hx + 34, GY - 14, PROP);
    g.rect(hx - 32, GY - 14, hx + 32, GY, PROP);
    for k in 0..4 {
        g.rect(hx - 26 + k * 16, GY - 23, hx - 18 + k * 16, GY - 18, POST);
    }
    let menu = *g.rng.pick::<&[&str]>(&[&["TODAY", "GREY", "GREY (V)"], &["MENU", "PIE. DO NOT", "ASK WHOSE"], &["SECONDS ARE", "FOR INFORMERS"]]);
    let mx = (x0 + x1) / 2;
    g.notice(mx, GY - 68, menu, 0x24382c, 0xe8e8d8);
    let mut x = x0 + 24;
    while x < x1 - 56 {
        if (x + 20 - hx).abs() > 60 {
            // Bolted down, both the table and the stools.
            g.rect(x, GY - 14, x + 40, GY - 12, PROP);
            g.rect(x + 18, GY - 12, x + 22, GY, POST);
            for sx in [x + 4, x + 31] {
                g.rect(sx, GY - 8, sx + 6, GY - 7, PROP);
                g.rect(sx + 2, GY - 7, sx + 4, GY, POST);
            }
            g.rect(x + 8, GY - 16, x + 14, GY - 14, PINT);
            g.rect(x + 25, GY - 16, x + 31, GY - 14, PINT);
        }
        x += 62;
    }
    hang_lights(g, x0, x1, GY - sh);
    for k in 0..11 {
        let px = g.rng.range(x0 as f32 + 24.0, x1 as f32 - 24.0);
        g.cast(if k % 4 == 3 { Job::Officer } else { Job::Inmate }, px, GY as f32, x0 as f32 + 14.0, x1 as f32 - 14.0);
    }
    g.landmarks.push((mx as f32, "The Canteen".into()));
}

fn hang_lights(g: &mut Gen, x0: i32, x1: i32, ceil: i32) {
    let mut x = x0 + 40;
    while x < x1 - 50 {
        g.strip(x, ceil + 4, 8);
        x += 92;
    }
}

fn laundry(g: &mut Gen, x0: i32, w: i32) {
    let x1 = x0 + w;
    let sh = 74;
    block(g, x0, w, 1, sh, BRICK, "THE LAUNDRY", false, |x, up, _| {
        let damp = (hash2(x / 6, 0, 5) % 20) as i32 + 14;
        let c = brick(x, up, 0x9aa8a8, 5);
        tone(c, if up > sh - damp { 0.6 } else { 0.8 })
    });
    // A row of machines, each with somebody's whites going round pink.
    let mut x = x0 + 26;
    while x < x0 + w / 2 {
        g.rect(x, GY - 28, x + 24, GY, PROP);
        for yy in GY - 28..GY {
            for xx in x..x + 24 {
                let (dx, dy) = (xx - x - 12, yy - (GY - 12));
                let d = dx * dx + dy * dy;
                let edge = yy == GY - 28 || xx == x;
                g.put_s(xx, yy, if d < 50 { GLASS } else { POST }, if d < 78 && d >= 50 { 70 } else if yy < GY - 23 { 90 } else if edge { 210 } else { 200 });
            }
        }
        g.rect(x + 17, GY - 26, x + 21, GY - 24, BOOTH);
        x += 27;
    }
    // Sheets on a line.
    let y = GY - 52;
    g.rect(x0 + w / 2 + 10, y, x1 - 16, y + 1, POST);
    for x in [x0 + w / 2 + 10, x1 - 17] {
        g.rect(x, GY - sh + 4, x + 1, y, POST);
    }
    let mut x = x0 + w / 2 + 16;
    while x < x1 - 40 {
        let l = g.rng.int(14, 24);
        for yy in y + 1..y + l {
            for xx in x..x + 16 {
                g.put_s(xx, yy, FABRIC, 128 + ((xx - x) % 5 * 10) as u8);
            }
        }
        x += 23;
    }
    g.notice(x0 + w / 2 - 14, GY - 56, &["WASH AT 40", "YEARS"], 0xe8e4d0, 0x2a4a6a);
    hang_lights(g, x0, x1, GY - sh);
    for k in 0..6 {
        let px = g.rng.range(x0 as f32 + 24.0, x1 as f32 - 24.0);
        g.cast(if k % 3 == 2 { Job::Officer } else { Job::Inmate }, px, GY as f32, x0 as f32 + 14.0, x1 as f32 - 14.0);
    }
    g.landmarks.push(((x0 + x1) as f32 * 0.5, "The Laundry".into()));
}

fn admin(g: &mut Gen, x0: i32, w: i32) {
    let x1 = x0 + w;
    let sh = 46;
    let floors = 3;
    block(g, x0, w, floors, sh, CONCRETE, "ADMINISTRATION", true, |x, up, s| {
        if s == 2 {
            // The governor's: oak panels, a picture rail, wallpaper nobody else got.
            return if up < 20 {
                tone(0x5a3a24, if (x - x0).rem_euclid(16) < 2 || up == 19 || up == 3 { 0.6 } else { 0.95 })
            } else if up == 20 || up == 21 {
                0x7a5a34
            } else {
                tone(0x3a4a3a, if (x + up / 3).rem_euclid(6) == 0 { 1.2 } else { 0.95 })
            };
        }
        if up < 3 { 0x3a3a3c } else { tone(0xb4b8b0, 0.76) }
    });
    for s in 0..2 {
        let (a, b) = if s == 0 { (x0 + 70, x1 - 14) } else { (x0 + 14, x1 - 70) };
        g.furniture(Style::Office, a, b, GY - s * sh);
        g.rect((x0 + x1) / 2, GY - s * sh - sh + 4, (x0 + x1) / 2 + 18, GY - s * sh - sh + 6, LAMP);
        g.lamps.push(vec2((x0 + x1) as f32 * 0.5 + 9.0, (GY - s * sh - sh + 5) as f32));
    }
    let fy = GY - 2 * sh;
    let mid = (x0 + x1) / 2;
    // A desk with a green lamp, and a portrait of himself.
    g.rect(mid - 20, fy - 15, mid + 24, fy - 12, PROP);
    g.rect(mid - 18, fy - 12, mid - 6, fy, PROP);
    g.rect(mid + 10, fy - 12, mid + 22, fy, PROP);
    g.rect(mid + 14, fy - 21, mid + 20, fy - 19, LAMP);
    g.rect(mid + 16, fy - 19, mid + 17, fy - 15, POST);
    g.lamps.push(vec2(mid as f32 + 17.0, fy as f32 - 20.0));
    g.paint_rect(mid - 8, fy - 41, mid + 8, fy - 21, 0xb89040);
    g.paint_rect(mid - 6, fy - 39, mid + 6, fy - 23, 0x2a2824);
    g.paint_rect(mid - 2, fy - 36, mid + 3, fy - 30, 0xd8b094);
    g.paint_rect(mid - 2, fy - 37, mid + 3, fy - 35, 0xc8c8c0);
    g.paint_rect(mid - 5, fy - 30, mid + 6, fy - 23, 0x3a3440);
    g.w.plan.boxes.push(LockBox { at: vec2(mid as f32 + 46.0, fy as f32 - 26.0), wing: 255, broken: false });
    g.write(mid + 46, fy - 41, "ALL DOORS", 0xe8d8a0, 1);
    g.cast(Job::Governor, mid as f32 - 26.0, fy as f32, x0 as f32 + 14.0, x1 as f32 - 14.0);
    g.cast(Job::Officer, mid as f32 + 40.0, fy as f32, x0 as f32 + 14.0, x1 as f32 - 14.0);
    g.cast(Job::Officer, mid as f32, GY as f32, x0 as f32 + 14.0, x1 as f32 - 14.0);
    g.landmarks.push((mid as f32, "The Governor's Office".into()));
}

/// An open yard: wire, weights, a wall to walk along, a tower to be watched from.
fn yard(g: &mut Gen, x0: i32, w: i32, second: bool) {
    let x1 = x0 + w;
    fence(g, x0, x0 + 22);
    fence(g, x1 - 22, x1);
    tower(g, x0 + w / 2);
    if second {
        tower(g, x1 - 50);
    }
    let mut x = x0 + 46;
    while x < x1 - 70 {
        if (x + 14 - x0 - w / 2).abs() > 40 {
            match g.rng.int(0, 4) {
                0 => g.bench(x),
                1 => {
                    // Weights.
                    g.rect(x, GY - 9, x + 26, GY - 7, PROP);
                    g.rect(x + 3, GY - 7, x + 5, GY, POST);
                    g.rect(x + 21, GY - 7, x + 23, GY, POST);
                    g.rect(x - 3, GY - 19, x + 29, GY - 18, POST);
                    g.rect(x - 5, GY - 23, x - 2, GY - 14, POST);
                    g.rect(x + 28, GY - 23, x + 31, GY - 14, POST);
                    g.rect(x + 4, GY - 18, x + 5, GY - 9, POST);
                }
                2 => g.bin(x),
                _ => {
                    // A hoop with no net: nets are rope.
                    g.rect(x, GY - 70, x + 2, GY, POST);
                    g.rect(x + 2, GY - 72, x + 4, GY - 54, BOOTH);
                    g.rect(x + 4, GY - 58, x + 13, GY - 57, POST);
                }
            }
        }
        x += g.rng.int(56, 90);
    }
    for k in 0..12 {
        let px = g.rng.range(x0 as f32 + 30.0, x1 as f32 - 30.0);
        g.cast(if k % 4 == 3 { Job::Officer } else { Job::Inmate }, px, GY as f32, x0 as f32 + 24.0, x1 as f32 - 24.0);
    }
    g.landmarks.push(((x0 + x1) as f32 * 0.5, "The Exercise Yard".into()));
}

/// A watchtower: a lattice leg, a cabin with one bored man in it, and the light.
fn tower(g: &mut Gen, x: i32) {
    let floor = GY - 154;
    for y in floor + 4..GY {
        let spread = 8 + (y - floor) / 14;
        for dx in -spread..=spread {
            let edge = dx.abs() >= spread - 1;
            let lat = (y + dx).rem_euclid(26) < 2 || (y - dx).rem_euclid(26) < 2;
            if edge || lat && y < GY - 8 {
                g.put(x + dx, y, POST);
            }
        }
    }
    g.slab(x - 26, x + 26, floor, 4, STEEL);
    g.rect(x - 26, floor - 10, x - 24, floor, SHEET);
    g.rect(x + 24, floor - 10, x + 26, floor, SHEET);
    g.rect(x - 26, floor - 40, x - 25, floor - 10, POST);
    g.rect(x + 25, floor - 40, x + 26, floor - 10, POST);
    g.rect(x - 30, floor - 44, x + 30, floor - 40, SHEET);
    g.rect(x - 1, floor - 52, x + 1, floor - 44, POST);
    // The lamp, slung under.
    g.rect(x - 5, floor + 4, x + 5, floor + 6, POST);
    g.rect(x - 4, floor + 6, x + 4, floor + 11, LAMP);
    let k = g.w.plan.lights.len() as f32;
    g.w.plan.lights.push(Search { at: vec2(x as f32, floor as f32 + 9.0), ang: 1.57, phase: k * 2.1, seen: 0.0 });
    g.cast(Job::TowerGuard, x as f32, floor as f32, x as f32 - 20.0, x as f32 + 20.0);
}
