//! The Peyle Underground: platforms, tunnels and trains, with the street overhead.
//!
//! The line runs along `GROUND_Y`. Above it is a roof of earth and concrete, and on that a real
//! street (`STREET`), with its own shops, traffic and police. Break enough of the roof and that
//! piece of the street comes down, with whatever's on it.

use super::plan::*;
use crate::rng::{hash2, Rng};
use crate::sim::body::CHEST;
use crate::sim::game::*;
use crate::sim::gen::*;
use crate::sim::mat::*;
use crate::sim::people::*;
use crate::sim::player::{Input, PState};
use crate::sim::setpiece::{BPhase, BigK, CAR_H, CAR_W};
use crate::sim::vehicles::VState;
use crate::sim::world::{Building, Particle, World, PK};
use crate::sim::Cue;
use macroquad::math::{vec2, Vec2};

/// The street's surface.
pub const STREET: i32 = 270;
/// The ceiling of a station, and of the lower tunnels between them.
pub const VAULT: i32 = 320;
pub const BORE: i32 = 350;

const NAMES: &[&str] = &[
    "PEYLE CROSS", "NOTTING HELL GATE", "ELEPHANT & CARCASS", "UPPER WAILING", "LOWER STANDING", "WORMWOOD LANE", "COCKFAILERS", "TOOTING BEQUEST", "DULLWICH", "MUDCHUTE PALACE", "ST RAGNAR'S", "BARELY ON THE HILL", "CLAPHAM JUNCTURE", "OVAL-ISH",
];
const GHOSTS: &[&str] = &["DOWN STREET (OFF)", "ADMIRALTY LANE", "KING WILLIAM ROAD", "NORTH END, ENDED"];
/// (tiles, dado and band, sign)
const TILES: &[(u32, u32, u32)] = &[
    (0xd8d2bc, 0x1f5a44, 0x1c3e78),
    (0xd2d0c8, 0x7a2430, 0x1a1c22),
    (0xc8ccd0, 0x27508a, 0x7a2430),
    (0xdac89a, 0x5a3a24, 0x1f4a3a),
    (0xc4d0c4, 0x3c3c44, 0x9a5a1c),
    (0xd6c8cc, 0x5c2c5c, 0x2a2a30),
];
const POSTERS: &[&[&str]] = &[
    &["SEE IT", "SAY IT", "REGRET IT"],
    &["VISIT PEYLE", "YOU HAVE", "NO CHOICE"],
    &["PLANNED WORKS", "SATURDAY TO", "THE GRAVE"],
    &["SMILE", "YOU ARE ON", "41 CAMERAS"],
    &["LITTER IS", "EVIDENCE"],
    &["LONELY?", "SO IS THE", "DRIVER"],
    &["HAVE YOU", "CONSIDERED", "WALKING?"],
    &["BAKEWELL'S", "PIES. DON'T", "ASK"],
    &["THIS POSTER", "REPLACES A", "WINDOW"],
    &["DEP: THE", "EXCEPTIONAL", "ARE WATCHING"],
    &["LOST: ONE", "LEG. LEFT.", "SENTIMENTAL"],
    &["THE CAPED", "MUSICAL", "MUST END SOON"],
    &["TANNING HELL", "NOW 2 FOR 1", "BURNS"],
    &["PLEASE STAND", "ON THE RIGHT", "SIDE OF HIM"],
    &["CHURCH OF THE", "FALLING LIGHT", "SUNDAYS 10AM"],
];
const OLD_POSTERS: &[&[&str]] = &[&["DIG FOR", "PEYLE"], &["CARELESS TALK", "IS ENCOURAGED"], &["LAST TRAIN", "3 MAY 1932"], &["KEEP CALM.", "THAT'S ALL", "WE HAVE"]];

/// State for one descent (`Game::metro`).
#[derive(Clone, Default)]
pub struct Metro {
    /// Seconds until the next train.
    pub train_t: f32,
    /// Trains sent so far.
    pub sent: u32,
    /// The train on the line: (its id, the stop it last served).
    pub train: Option<u32>,
    pub served: i32,
    /// At a platform: seconds left with the doors open.
    pub dwell: f32,
    cave_t: f32,
    /// Bits of street down in the tunnel.
    pub falls: u32,
}

pub fn build(mut world: World, seed: u64, width: i32, hour: f32) -> Town {
    let mut lay = Rng::new(seed ^ 0x3E7_0);
    let mut g = Gen::new(&mut world, seed, hour);
    g.mural_on();
    // The line, laid out: a station, then tunnels with something at the end of each.
    let mut middle = vec![ZoneK::Station, ZoneK::Station, ZoneK::Station, ZoneK::Ghost, ZoneK::Flood, ZoneK::Depot];
    for i in (1..middle.len()).rev() {
        middle.swap(i, lay.int(0, i as i32 + 1) as usize);
    }
    let mut order = vec![ZoneK::Station];
    order.extend(middle);
    let mut names: Vec<&str> = NAMES.to_vec();
    let wid = |k: ZoneK, r: &mut Rng| match k {
        ZoneK::Station => r.int(620, 740),
        ZoneK::Ghost => r.int(480, 580),
        ZoneK::Depot => r.int(760, 880),
        ZoneK::Flood => r.int(460, 620),
        ZoneK::Tunnel => 0,
    };
    let mut spans: Vec<(ZoneK, i32)> = order.iter().map(|k| (*k, wid(*k, &mut lay))).collect();
    let mut spare = width - 60 - spans.iter().map(|s| s.1).sum::<i32>();
    while spare < 220 * spans.len() as i32 && spans.len() > 2 {
        spare += spans.pop().unwrap().1;
    }
    let gap = spare / spans.len() as i32;
    let mut x = 60;
    let mut zones = vec![Zone { kind: ZoneK::Tunnel, x0: 0, x1: 60, ceil: BORE, name: String::new() }];
    for (k, (kind, w)) in spans.iter().enumerate() {
        let name = match kind {
            ZoneK::Station => names.swap_remove(lay.int(0, names.len() as i32) as usize).to_string(),
            ZoneK::Ghost => lay.pick(GHOSTS).to_string(),
            ZoneK::Depot => "PEYLE DEPOT".into(),
            _ => String::new(),
        };
        let ceil = if *kind == ZoneK::Flood { BORE } else { VAULT };
        zones.push(Zone { kind: *kind, x0: x, x1: x + w, ceil, name });
        x += w;
        let next = if k + 1 == spans.len() { width } else { x + (gap + lay.int(-60, 60)).max(160) };
        zones.push(Zone { kind: ZoneK::Tunnel, x0: x, x1: next, ceil: BORE, name: String::new() });
        x = next;
    }
    // Earth all the way, the road on top, then the line cut through it.
    for z in zones.iter() {
        for x in z.x0..z.x1 {
            for y in STREET..g.w.h {
                let m = if y >= g.w.h - 4 {
                    BEDROCK
                } else if y < STREET + 4 {
                    ASPHALT
                } else if y >= z.ceil && y < GROUND_Y {
                    AIR
                } else if y >= z.ceil - 7 && y < z.ceil || (GROUND_Y..GROUND_Y + 5).contains(&y) {
                    CONCRETE
                } else {
                    DIRT
                };
                g.put(x, y, m);
                if y >= STREET + 4 {
                    let i = g.w.idx(x, y);
                    g.w.bg[i] = 16;
                }
            }
        }
    }
    // The street: everything here thinks the ground is up there.
    let halls: Vec<(i32, i32, i32)> = zones
        .iter()
        .filter(|z| z.kind == ZoneK::Station)
        .map(|z| {
            let dir = if lay.chance(0.5) { 1 } else { -1 };
            let foot = if dir > 0 { z.x0 + 150 + lay.int(0, 60) } else { z.x1 - 150 - lay.int(0, 60) };
            (foot, dir, z.x0)
        })
        .collect();
    let hall = |h: &(i32, i32, i32)| {
        let top = h.0 + h.1 * (GROUND_Y - STREET);
        if h.1 > 0 { (top - 76, top + 130) } else { (top - 130, top + 76) }
    };
    g.w.ground_y = STREET;
    g.w.road_y = STREET;
    street(&mut g, width, &halls.iter().map(|h| hall(h)).collect::<Vec<_>>());
    g.utilities(width);
    g.w.ground_y = GROUND_Y;
    g.w.plan.under = Some(STREET + 4);
    let mut look = lay.int(0, TILES.len() as i32) as usize;
    let mut stations = 0;
    for z in zones.clone().iter() {
        match z.kind {
            ZoneK::Station => {
                let (tile, dado, sign) = TILES[look % TILES.len()];
                look += 1 + lay.int(0, 2) as usize;
                let h = halls[stations];
                stations += 1;
                station(&mut g, z, (tile, dado, sign), h, hall(&h), stations == 1);
            }
            ZoneK::Ghost => ghost(&mut g, z),
            ZoneK::Depot => depot(&mut g, z),
            ZoneK::Tunnel => tunnel(&mut g, z, false),
            ZoneK::Flood => tunnel(&mut g, z, true),
        }
        if !z.name.is_empty() {
            let nice = z.name.clone();
            g.landmarks.push(((z.x0 + z.x1) as f32 * 0.5, title(&nice)));
        }
    }
    // Headwalls where a tunnel meets a taller vault: dark portals.
    let first = zones.iter().find(|z| z.kind == ZoneK::Station).cloned().unwrap();
    let foot = halls[0].0;
    let start = if halls[0].1 > 0 { (foot + 60).min(first.x1 - 120) } else { (foot - 60).max(first.x0 + 120) };
    let (spawns, lamps, landmarks) = g.finish();
    world.plan.zones = zones;
    world.seal_buildings();
    Town { world, spawns, lamps, player_spawn: vec2(start as f32, GROUND_Y as f32), district: District::Metro, landmarks, road: (0.0, width as f32) }
}

/// "PEYLE CROSS" to "Peyle Cross", for banners.
fn title(s: &str) -> String {
    let mut up = true;
    s.chars()
        .map(|c| {
            let o = if up { c } else { c.to_ascii_lowercase() };
            up = matches!(c, ' ' | '(' | '-');
            o
        })
        .collect()
}

/// A short street on the roof, leaving room for the ticket halls.
fn street(g: &mut Gen, width: i32, halls: &[(i32, i32)]) {
    let mut x = 30;
    let mut lamp = 0;
    while x < width - 60 {
        let gap = g.rng.int(24, 80);
        if let Some(h) = halls.iter().find(|h| x + gap + 90 > h.0 && x < h.1) {
            x = h.1 + 12;
            continue;
        }
        match g.rng.int(0, 7) {
            0 => g.bin(x + gap / 2),
            1 => g.bench(x + gap / 2 - 9),
            2 if gap > 60 => g.tree(x + gap / 2),
            3 if gap > 50 => g.bus_stop(x + 4),
            4 => g.phone_box(x + gap / 2 - 7),
            _ => {}
        }
        lamp += gap;
        if lamp > 120 {
            lamp = 0;
            g.lamp(x + 10);
        }
        for _ in 0..g.rng.int(0, 3) {
            let px = g.rng.range(x as f32, (x + gap) as f32);
            g.spawns.push(Spawn { x: px, y: STREET as f32, xmin: 0.0, xmax: width as f32, indoors: false, believer: false });
        }
        x += gap;
        let room = halls.iter().filter(|h| h.0 > x).map(|h| h.0 - 10).min().unwrap_or(width - 30) - x;
        if room < 90 {
            continue;
        }
        let bw = g.rng.int(90, 140).min(room);
        let style = *g.rng.pick(&[Style::Terrace, Style::Terrace, Style::Shop, Style::Shop, Style::Shop, Style::Pub]);
        let storeys = g.rng.int(1, 4).min(3);
        let b = g.building(x, bw, storeys.max(1), style);
        g.w.buildings.push(b);
        x += bw;
    }
}

/// Glazed bricks, a dado, a band at the top; the trench beyond the platform's edge.
fn tiles(g: &mut Gen, z: &Zone, tile: u32, dado: u32, grime: f32, seed: u32) {
    let c = z.ceil;
    g.paint(z.x0, c, z.x1, GROUND_Y, |x, y| {
        if y >= GROUND_Y - 13 {
            // The track, down past the edge: sleepers, the far rail, the near one.
            let v = y - (GROUND_Y - 13);
            return Some(match v {
                0 => 0x3a3a3c,
                3 | 9 => 0x8a8e94,
                4 | 10 => 0x3c3e42,
                _ if x.rem_euclid(14) < 5 && v > 4 => 0x2c241e,
                _ => 0x17161a,
            });
        }
        let up = GROUND_Y - 13 - y;
        // The vault's ribs, darker towards the crown.
        let crown = ((c + 26 - y) as f32 / 26.0).clamp(0.0, 1.0);
        if y < c + 14 {
            let rib = x.rem_euclid(48) < 4;
            return Some(tone(0x8a867c, (if rib { 0.62 } else { 0.8 }) * (1.0 - 0.4 * crown) * (1.0 - grime * 0.5)));
        }
        let base = if up < 22 { dado } else if y < c + 20 { dado } else { tile };
        let (bw, bh) = (8, 4);
        let row = y.div_euclid(bh);
        let off = if row % 2 == 0 { 0 } else { 4 };
        let grout = y.rem_euclid(bh) == 0 || (x + off).rem_euclid(bw) == 0;
        let id = hash2((x + off).div_euclid(bw), row, seed);
        // Grime runs down, and tiles come off.
        if grime > 0.0 && (id % 100) as f32 <= grime * 16.0 && !grout {
            return Some(0x4a443c);
        }
        let streak = if hash2(x / 3, 0, seed) % 9 == 0 { 0.12 + grime * 0.3 } else { 0.0 };
        let k = (if grout { 0.74 } else { 0.92 + (id % 12) as f32 / 100.0 }) - streak * (1.0 - up as f32 / 110.0) - grime * 0.35;
        Some(tone(base, k * (1.0 - 0.25 * crown)))
    });
    // The edge: a yellow line you're to stand behind.
    for x in z.x0..z.x1 {
        g.put_s(x, GROUND_Y, if grime > 0.0 { PAVING } else { PLATE }, if grime > 0.0 { 120 } else { 150 });
        for y in GROUND_Y + 1..GROUND_Y + 5 {
            g.put_s(x, y, PAVING, if (x - z.x0) % 24 == 0 { 80 } else { 128 });
        }
    }
    // Where the tunnels go in: darkness with a stone surround.
    for (x0, x1, s) in [(z.x0, z.x0 + 26, 1), (z.x1 - 26, z.x1, -1)] {
        g.paint(x0, c, x1, GROUND_Y - 13, |x, y| {
            let d = if s > 0 { x - z.x0 } else { z.x1 - 1 - x };
            let lip = BORE + 4;
            if y < lip { None } else if d < 20 { Some(tone(0x201e20, 1.0 - 0.03 * (20 - d) as f32)) } else if d < 26 { Some(tone(0x8a867c, if (y / 10) % 2 == 0 { 0.7 } else { 0.8 })) } else { None }
        });
    }
}

fn column(g: &mut Gen, x: i32, c: i32) {
    for y in c..GROUND_Y {
        let half = if y < c + 5 { 6 } else if y < c + 8 || y >= GROUND_Y - 5 { 4 } else { 3 };
        for dx in -half..half {
            let s = 80 + (dx + half) * 90 / (2 * half);
            g.put_s(x + dx, y, POST, s as u8);
        }
    }
}

fn station(g: &mut Gen, z: &Zone, (tile, dado, sign): (u32, u32, u32), h: (i32, i32, i32), hall: (i32, i32), first: bool) {
    let c = z.ceil;
    let seed = g.rng.next_u64() as u32;
    tiles(g, z, tile, dado, 0.0, seed);
    // Name plates and posters, turn about, along the wall.
    let mut x = z.x0 + 66;
    let mut k = 0;
    let mut bag: Vec<usize> = (0..POSTERS.len()).collect();
    while x < z.x1 - 56 {
        if k % 3 == 0 {
            let w = width_of(&z.name, 1) + 14;
            let y = c + 40;
            g.paint_rect(x - w / 2 - 2, y - 2, x + w / 2 + 2, y + 13, 0xe8e6dc);
            g.paint_rect(x - w / 2, y, x + w / 2, y + 11, sign);
            g.write(x, y + 3, &z.name, 0xf4f2ea, 1);
            x += w / 2 + 44;
        } else {
            let p = POSTERS[bag.swap_remove(g.rng.int(0, bag.len() as i32) as usize)];
            if bag.is_empty() {
                bag = (0..POSTERS.len()).collect();
            }
            let (paper, ink) = *g.rng.pick(&[(0xe8dcb8, 0x5a1a1a), (0x24486a, 0xf0e8d0), (0x7a1c28, 0xf4e4c0), (0xd8e0dc, 0x1c2a3a), (0x2a2a30, 0xf0c850), (0xd89a3a, 0x241810)]);
            let drop = g.rng.int(0, 5);
            g.notice(x, c + 46 + drop, p, paper, ink);
            x += 62 + g.rng.int(0, 16);
        }
        k += 1;
    }
    // Strip lights, columns, benches, machines.
    let mut x = z.x0 + 40;
    // Nothing hung where heads go by on the escalator.
    let (m0, m1) = (h.0 + h.1 * 56, h.0 + h.1 * 136);
    let (m0, m1) = (m0.min(m1), m0.max(m1));
    while x < z.x1 - 50 {
        if x + 26 < m0 || x > m1 + 4 {
            g.strip(x, c, 12);
        }
        x += 96;
    }
    // A bulkhead lamp under the stairs instead.
    let bx = h.0 + h.1 * 124;
    g.rect(bx - 4, GROUND_Y - 78, bx + 4, GROUND_Y - 74, LAMP);
    g.rect(bx - 1, GROUND_Y - 116, bx + 1, GROUND_Y - 78, POST);
    g.lamps.push(vec2(bx as f32, GROUND_Y as f32 - 76.0));
    let shaft = (h.0.min(h.0 + h.1 * (GROUND_Y - STREET)) - 14, h.0.max(h.0 + h.1 * (GROUND_Y - STREET)) + 14);
    let mut x = z.x0 + 44;
    while x < z.x1 - 30 {
        if x < shaft.0 - 4 || x > shaft.1 + 4 {
            column(g, x, c);
        }
        x += 128;
    }
    let mut x = z.x0 + 80;
    while x < z.x1 - 60 {
        match g.rng.int(0, 5) {
            0 | 1 => g.bench(x),
            2 => g.bin(x),
            3 => {
                // A machine that sells one kind of crisps.
                g.rect(x, GROUND_Y - 34, x + 16, GROUND_Y, PROP);
                g.rect(x + 2, GROUND_Y - 31, x + 14, GROUND_Y - 14, SCREEN);
                g.rect(x + 3, GROUND_Y - 9, x + 13, GROUND_Y - 6, POST);
            }
            _ => {}
        }
        x += g.rng.int(70, 130);
    }
    // Departure boards.
    for x in [z.x0 + (z.x1 - z.x0) / 3, z.x0 + (z.x1 - z.x0) * 3 / 4] {
        let x = if x + 44 < m0 || x - 44 > m1 { x } else if x < (m0 + m1) / 2 { m0 - 46 } else { m1 + 46 };
        g.rect(x - 30, c, x - 29, c + 16, POST);
        g.rect(x + 29, c, x + 30, c + 16, POST);
        g.board(x, c + 16, "", 0xffb030, SCREEN, true);
    }
    shaft_up(g, h, hall, (tile, dado, sign), &z.name);
    // The people who thought today would be ordinary.
    let n = g.rng.int(10, 16);
    for _ in 0..n {
        let x = g.rng.range(z.x0 as f32 + 40.0, z.x1 as f32 - 40.0);
        g.spawns.push(Spawn { x, y: GROUND_Y as f32, xmin: 0.0, xmax: g.w.w as f32, indoors: false, believer: false });
    }
    let _ = first;
}

/// The escalator, the hole it goes up through, and the ticket hall it comes out in.
fn shaft_up(g: &mut Gen, (foot, dir, _): (i32, i32, i32), (h0, h1): (i32, i32), (tile, dado, sign): (u32, u32, u32), name: &str) {
    let rise = GROUND_Y - STREET;
    let wall = |x: i32, y: i32| {
        let grout = y.rem_euclid(4) == 0 || (x + if y.div_euclid(4) % 2 == 0 { 0 } else { 4 }).rem_euclid(8) == 0;
        tone(tile, if grout { 0.6 } else { 0.8 })
    };
    // The slot: headroom over the treads all the way up.
    for d in 0..=rise {
        let x = foot + d * dir;
        let tread = GROUND_Y - d;
        for y in (tread - 62).max(STREET + 4)..tread + 6 {
            if y >= VAULT || y < STREET {
                continue;
            }
            let i = g.w.idx(x, y);
            g.w.mat[i] = AIR;
        }
        g.paint(x, (tread - 62).max(STREET), x + 1, (tread + 6).min(VAULT + 14), |x, y| Some(wall(x, y)));
        if tread + 6 < VAULT && tread + 6 >= STREET + 4 {
            // Concrete under the machinery.
            for y in tread + 6..(tread + 12).min(VAULT) {
                g.put(x, y, CONCRETE);
            }
        }
    }
    let top = foot + dir * rise;
    g.w.plan.shafts.push((foot.min(top) - 60, foot.max(top) + 60));
    // The grating over it, and the steps.
    let (a, b) = if dir > 0 { (top - 64, top) } else { (top + 1, top + 65) };
    g.slab(a, b, STREET, 4, STEEL);
    g.stair(foot, GROUND_Y, STREET, dir, 0x6a6e76);
    // The ticket hall.
    let roof = STREET - 66;
    g.paint(h0, roof, h1, STREET, |x, y| {
        let up = STREET - y;
        if up < 18 {
            return Some(tone(dado, if up == 17 { 1.4 } else { 0.8 }));
        }
        Some(wall(x, y))
    });
    g.w.plan.mural.len();
    g.rect(h0 - 4, roof - 6, h1 + 4, roof, CONCRETE);
    for (x0, x1) in [(h0, h0 + 5), (h1 - 5, h1)] {
        g.wall(x0, roof, x1, STREET - 40, BRICK, 7);
        g.rect(x0, STREET - 40, x1, STREET, DOOR);
    }
    let mid = (h0 + h1) / 2;
    let sw = width_of(name, 1) + 10;
    g.rect(mid - sw / 2 + 3, roof - 8, mid - sw / 2 + 5, roof - 6, POST);
    g.rect(mid + sw / 2 - 5, roof - 8, mid + sw / 2 - 3, roof - 6, POST);
    g.board(mid, roof - 19, name, 0xf4f2ea, SIGN, false);
    let _ = sign;
    let mut x = h0 + 30;
    while x < h1 - 40 {
        g.strip(x, roof, 6);
        x += 84;
    }
    // Barriers, a ticket window, and the notice.
    let bx = if dir > 0 { top + 18 } else { top - 60 };
    for k in 0..4 {
        g.rect(bx + k * 14, STREET - 15, bx + k * 14 + 3, STREET, POST);
        g.rect(bx + k * 14, STREET - 17, bx + k * 14 + 3, STREET - 15, BOOTH);
    }
    let wx = if dir > 0 { h1 - 46 } else { h0 + 46 };
    g.paint_rect(wx - 14, STREET - 38, wx + 14, STREET - 20, 0x24262a);
    g.paint_rect(wx - 12, STREET - 36, wx + 12, STREET - 22, 0x5a6a60);
    g.write(wx, STREET - 32, "NO", 0xe8e0c8, 1);
    let gx = if dir > 0 { h0 + 52 } else { h1 - 52 };
    let joke = *g.rng.pick::<&[&str]>(&[&["ESCALATOR", "OUT OF ORDER", "SINCE 1987"], &["LIFT CLOSED", "LIFT FALLEN"], &["STAND ON", "THE RIGHT", "SIDE OF LAW"]]);
    g.notice(gx, STREET - 58, joke, 0xe8c850, 0x1c1a18);
    for _ in 0..g.rng.int(2, 5) {
        let x = g.rng.range(h0 as f32 + 12.0, h1 as f32 - 12.0);
        g.spawns.push(Spawn { x, y: STREET as f32, xmin: 0.0, xmax: g.w.w as f32, indoors: false, believer: false });
    }
    let b = Building { x0: h0, x1: h1 - 1, top: roof - 6, ground: STREET, style: CUTAWAY, storeys: 1, storey_h: 66, cells0: 0, cells: 0, toppled: false, dirty: true, name: format!("{} STATION", name), seed: 7, face: [120, 40, 40] };
    g.w.buildings.push(b);
}

/// A bored tunnel: iron rings, cables, a dim light here and there. `wet`: it's let the river in.
fn tunnel(g: &mut Gen, z: &Zone, wet: bool) {
    let c = z.ceil;
    let seed = g.rng.next_u64() as u32;
    g.paint(z.x0, c, z.x1, GROUND_Y, |x, y| {
        let v = y - c;
        let up = GROUND_Y - y;
        // The bore is round: lighter at the waist.
        let k = 0.55 + 0.45 * (v as f32 / 98.0 * 3.14).sin().max(0.0);
        if up <= 8 {
            return Some(match up {
                7 => 0x7c8086,
                6 => 0x34363a,
                _ if x.rem_euclid(14) < 5 => 0x30261e,
                _ => tone(0x2a2826, 0.8 + (hash2(x / 2, y / 2, seed) % 30) as f32 / 100.0),
            });
        }
        if (v == 30 || v == 34 || v == 38) && !wet {
            let sag = (x.rem_euclid(40) - 20).abs() == 20;
            return Some(if sag { 0x8a8a80 } else { [0x4a2020, 0x1c1c20, 0x203a4a][(v as usize - 30) / 4] });
        }
        let ring = x.rem_euclid(22);
        let bolt = ring == 3 && y.rem_euclid(9) == 0;
        let base = if wet { 0x4a5250 } else { 0x5a5652 };
        let rust = if hash2(x / 5, y / 14, seed) % 13 == 0 { 0.82 } else { 1.0 };
        // Green up to where the water's been.
        let base = if wet && up < 46 { crate::render::draw::mix(base, 0x2c4030, 0.6) } else { base };
        Some(tone(base, k * rust * if ring < 2 { 0.55 } else if bolt { 1.35 } else if y.rem_euclid(36) == 0 { 0.7 } else { 0.95 }))
    });
    let mut x = z.x0 + 90;
    while x < z.x1 - 50 {
        if !(wet && g.rng.chance(0.5)) {
            g.rect(x - 2, c + 20, x + 8, c + 21, POST);
            g.rect(x, c + 21, x + 6, c + 25, LAMP);
            g.lamps.push(vec2(x as f32 + 3.0, c as f32 + 23.0));
        }
        x += g.rng.int(150, 220);
    }
    if wet {
        // The bed dips; the water doesn't.
        let bed = GROUND_Y + 20;
        for x in z.x0 + 10..z.x1 - 10 {
            let d = (x - z.x0 - 10).min(z.x1 - 11 - x);
            let floor = (GROUND_Y + d / 3).min(bed);
            for y in GROUND_Y..floor {
                g.put(x, y, if y > GROUND_Y + 1 { WATER } else { AIR });
                let i = g.w.idx(x, y);
                g.w.plan.mural[i] = 0;
                g.w.bg[i] = 16;
            }
            for y in floor..floor + 5 {
                g.put(x, y, CONCRETE);
            }
        }
        let mid = (z.x0 + z.x1) / 2;
        g.notice(mid, c + 34, &["CAUTION", "WET FLOOR"], 0xe8c850, 0x1c1a18);
        g.landmarks.push((mid as f32, "The Flooded Section".into()));
        // Things that floated here and stayed.
        for _ in 0..3 {
            let x = g.rng.int(z.x0 + 80, z.x1 - 90);
            let w = g.rng.int(10, 20);
            g.rect(x, bed - 12, x + w, bed, PROP);
        }
    }
}

/// Closed in 1932. Nobody told the congregation.
fn ghost(g: &mut Gen, z: &Zone) {
    let c = z.ceil;
    let seed = g.rng.next_u64() as u32;
    tiles(g, z, 0xb8a884, 0x4a3428, 0.75, seed);
    let mid = (z.x0 + z.x1) / 2;
    let w = width_of(&z.name, 2) + 16;
    g.paint_rect(mid - w / 2 - 2, c + 34, mid + w / 2 + 2, c + 58, 0x6a5a40);
    g.paint_rect(mid - w / 2, c + 36, mid + w / 2, c + 56, 0x2c2420);
    let name = z.name.clone();
    g.write(mid, c + 41, &name, 0xb8a880, 2);
    for (k, x) in [z.x0 + 80, z.x1 - 80].iter().enumerate() {
        g.notice(*x, c + 46, OLD_POSTERS[(seed as usize + k * 3) % OLD_POSTERS.len()], 0xa89468, 0x3a2418);
    }
    // Somebody's sprayed over it.
    let s = *g.rng.pick(&["HE IS UNDER US", "THE LIGHT FELL HERE", "SOMETHING EATS THE RATS", "TRAIN STILL COMES"]);
    let off = g.rng.int(-60, 60);
    g.write(mid + off, c + 74, s, 0x7a1c1c, 1);
    let mut x = z.x0 + 50;
    while x < z.x1 - 30 {
        column(g, x, c);
        x += 150;
    }
    // Candles, crates, sandbags left from the last war.
    let mut x = z.x0 + 60;
    while x < z.x1 - 60 {
        match g.rng.int(0, 4) {
            0 => {
                for (dx, h) in [(0, 9), (4, 6), (7, 11)] {
                    g.rect(x + dx, GROUND_Y - h, x + dx + 2, GROUND_Y, PINT);
                    g.rect(x + dx, GROUND_Y - h - 2, x + dx + 2, GROUND_Y - h, LAMP);
                }
                g.lamps.push(vec2(x as f32 + 5.0, GROUND_Y as f32 - 10.0));
            }
            1 => g.rect(x, GROUND_Y - 16, x + 20, GROUND_Y, PROP),
            2 => {
                g.rect(x, GROUND_Y - 6, x + 30, GROUND_Y, FABRIC);
                g.rect(x + 5, GROUND_Y - 12, x + 26, GROUND_Y - 6, FABRIC);
            }
            _ => g.bench(x),
        }
        x += g.rng.int(46, 90);
    }
    g.strip(mid - 11, c, 12);
    for _ in 0..g.rng.int(5, 9) {
        let x = g.rng.range(z.x0 as f32 + 60.0, z.x1 as f32 - 60.0);
        g.spawns.push(Spawn { x, y: GROUND_Y as f32, xmin: 0.0, xmax: g.w.w as f32, indoors: false, believer: true });
    }
}

/// The depot: two carriages that'll be fixed by spring, a gantry, a workshop.
fn depot(g: &mut Gen, z: &Zone) {
    let c = z.ceil;
    let seed = g.rng.next_u64() as u32;
    g.paint(z.x0, c, z.x1, GROUND_Y, |x, y| {
        // Brick arches, blind, with a dark bay in each.
        let u = (x - z.x0).rem_euclid(120) - 60;
        let r = 46;
        let spring = c + 62;
        let inside = u.abs() < r && (y > spring || (u * u + (y - spring) * (y - spring)) < r * r);
        let course = y.div_euclid(4);
        let off = if course % 2 == 0 { 0 } else { 4 };
        let mortar = y.rem_euclid(4) == 0 || (x + off).rem_euclid(8) == 0;
        let id = hash2((x + off).div_euclid(8), course, seed);
        let ring = (u * u + (y - spring) * (y - spring)) < (r + 6) * (r + 6) && u.abs() < r + 6 && y <= spring || u.abs() < r + 6 && y > spring;
        let base = if inside { 0x4a3a34 } else if ring { 0x8a5a44 } else { 0x74493a };
        Some(tone(base, if mortar { 0.68 } else { 0.86 + (id % 16) as f32 / 100.0 }))
    });
    let mid = (z.x0 + z.x1) / 2;
    g.paint_rect(mid - 74, c + 12, mid + 74, c + 26, 0x1f4a3a);
    g.write(mid, c + 14, "PEYLE DEPOT", 0xe8e0c8, 2);
    g.notice(z.x0 + 100, c + 56, &["DAYS SINCE", "AN ACCIDENT", "0"], 0xe8e4d4, 0x7a1c1c);
    g.notice(z.x1 - 60, c + 50, &["IF IT MOVES", "REPORT IT"], 0xe8c850, 0x1c1a18);
    // The gantry: a rail near the crown, hoists, hooks.
    g.rect(z.x0 + 30, c + 30, z.x1 - 30, c + 33, POST);
    let mut x = z.x0 + 40;
    while x < z.x1 - 40 {
        g.rect(x, c, x + 3, c + 30, POST);
        if g.rng.chance(0.5) {
            let l = g.rng.int(18, 40);
            g.rect(x + 20, c + 33, x + 21, c + 33 + l, POST);
            g.rect(x + 17, c + 33 + l, x + 24, c + 38 + l, BOOTH);
        }
        x += 90;
    }
    let mut x = z.x0 + 60;
    while x < z.x1 - 70 {
        g.strip(x, c, 8);
        x += 130;
    }
    for k in 0..6 {
        let x = z.x0 + 50 + k * (z.x1 - z.x0 - 100) / 5;
        g.rect(x - 2, c, x + 2, GROUND_Y, POST);
    }
    // Carriages up on nothing much.
    let n = if z.x1 - z.x0 > 820 { 3 } else { 2 };
    for k in 0..n {
        let x = z.x0 + 90 + k * (z.x1 - z.x0 - 120) / n + g.rng.int(0, 30);
        carriage(g, x, k);
    }
    let mut x = z.x0 + 40;
    while x < z.x1 - 60 {
        if !g.w.body_blocked(x, GROUND_Y - 38) && !g.w.body_blocked(x + 30, GROUND_Y - 38) {
            // A bench with somebody's tea on it.
            g.rect(x, GROUND_Y - 14, x + 26, GROUND_Y - 12, PROP);
            g.rect(x + 2, GROUND_Y - 12, x + 4, GROUND_Y, PROP);
            g.rect(x + 22, GROUND_Y - 12, x + 24, GROUND_Y, PROP);
            g.rect(x + 8, GROUND_Y - 17, x + 11, GROUND_Y - 14, PINT);
        }
        x += g.rng.int(110, 180);
    }
    for _ in 0..7 {
        let x = g.rng.range(z.x0 as f32 + 50.0, z.x1 as f32 - 50.0);
        g.cast(Job::Engineer, x, GROUND_Y as f32, 0.0, g.w.w as f32);
    }
}

/// A carriage you can walk through: sheet steel, windows, seats, poles.
fn carriage(g: &mut Gen, x0: i32, n: i32) {
    let (w, h) = (112, 46);
    let (x1, y0) = (x0 + w, GROUND_Y - h);
    let col = [0xd8d4c8, 0x5a6a78, 0x9a6a3a][n as usize % 3];
    g.paint(x0, y0 + 4, x1, GROUND_Y, |x, y| {
        let v = y - y0;
        let u = (x - x0).rem_euclid(18);
        Some(if v < 8 { tone(col, 0.6) } else if (10..26).contains(&v) && u > 3 { 0x2c3238 } else if (30..33).contains(&v) { 0x7a2a5a } else { tone(col, if u == 0 { 0.5 } else { 0.66 }) })
    });
    g.slab(x0, x1, y0, 4, SHEET);
    for (a, b) in [(x0, x0 + 3), (x1 - 3, x1)] {
        g.rect(a, y0 + 4, b, y0 + 9, SHEET);
        g.rect(a, y0 + 9, b, GROUND_Y, DOOR);
    }
    for k in 0..4 {
        let x = x0 + 14 + k * 24;
        g.rect(x, GROUND_Y - 9, x + 12, GROUND_Y - 6, FABRIC);
        g.rect(x, GROUND_Y - 17, x + 2, GROUND_Y - 9, FABRIC);
        g.rect(x + 1, GROUND_Y - 6, x + 11, GROUND_Y, PROP);
        g.rect(x + 17, y0 + 4, x + 18, GROUND_Y, POST);
    }
}

// ---------------------------------------------------------------------- the running of it

/// What the departure boards say.
pub fn board_text(g: &Game) -> [String; 2] {
    let stop = |k: usize| {
        let v: Vec<&str> = g.world.plan.zones.iter().filter(|z| z.kind == ZoneK::Station).map(|z| z.name.as_str()).collect();
        let s: String = v.get(k % v.len().max(1)).copied().unwrap_or("NOWHERE").chars().take(12).collect();
        s
    };
    let m = &g.metro;
    if m.falls > 2 {
        return ["SERVICE SUSPENDED".into(), "STREET ON LINE".into()];
    }
    if g.bigs.iter().any(|b| b.kind == BigK::Train && b.tube && b.phase == BPhase::Wreck) {
        return ["SEVERE DELAYS".into(), "PERSON ON TRACK".into()];
    }
    let to = stop(m.sent as usize + 1);
    if m.train.is_some() {
        return [to, "DUE. STAND CLEAR".into()];
    }
    let s = m.train_t.max(0.0);
    [to, if s > 60.0 { "NOT TODAY".into() } else { format!("{} SEC", (s / 5.0).ceil() as i32 * 5) }]
}

impl Game {
    /// Feet level of the floor you're nearest: the street's, or the line's.
    pub fn level_y(&self) -> f32 {
        let road = self.world.road_y as f32;
        if self.player.m.pos.y <= road + 20.0 { road } else { self.ground() }
    }

    /// Are you under the street?
    pub fn underground(&self) -> bool {
        self.world.plan.under.map(|u| self.player.m.pos.y > u as f32 + 20.0).unwrap_or(false)
    }

    pub(crate) fn step_metro(&mut self, _inp: &Input, dt: f32) {
        if self.district != District::Metro || self.cinematic {
            return;
        }
        self.metro.cave_t -= dt;
        // The line: one train at a time, up and down it.
        let live = self.metro.train.map(|id| self.bigs.iter().any(|b| b.id == id && b.alive())).unwrap_or(false);
        if !live {
            if self.metro.train.take().is_some() {
                let wrecked = self.bigs.iter().any(|b| b.tube && b.phase == BPhase::Wreck);
                self.metro.train_t = if wrecked { 45.0 } else { self.rng.range(12.0, 22.0) };
            } else if self.metro.sent == 0 && self.metro.train_t <= 0.0 {
                self.metro.train_t = 7.0;
            }
            self.metro.train_t -= dt;
            if self.metro.train_t <= 0.0 && self.metro.falls <= 2 && self.events {
                self.send_train();
            }
        }
        // The escalator, once.
        let p = self.player.m.pos;
        if self.world.stairs.iter().any(|(lo, hi)| (lo.x - p.x).abs() < 40.0 && (lo.y - p.y).abs() < 20.0 || (hi.x - p.x).abs() < 40.0 && (hi.y - p.y).abs() < 20.0) {
            self.tip(tip::STAIRS, "Stairs: hold jump and walk into them. Hold down to drop back through. Or use the roof, once.");
        }
        // Somewhere it's always dripping.
        if self.tick % 9 == 0 {
            let x = self.cam.x + self.rng.sym() * 330.0;
            if let Some(z) = self.world.plan.zone_at(x).filter(|z| matches!(z.kind, ZoneK::Flood | ZoneK::Ghost)) {
                let y = z.ceil as f32 + 1.0;
                self.world.parts_push(Particle { x, y, vx: 0.0, vy: 20.0, col: 0x6a90a0, kind: PK::Dust, mat: AIR, life: 0.9, size: 1 });
            }
        }
    }

    /// The next train, in from one end.
    pub fn send_train(&mut self) {
        let dir = if self.metro.sent % 2 == 0 { 1.0 } else { -1.0 };
        let x = if dir > 0.0 { -40.0 } else { self.world.w as f32 + 40.0 };
        // Don't make you wait for it to come the whole way.
        let you = self.player.m.pos.x;
        let x = if (you - x).abs() > 1900.0 { you - dir * 1900.0 } else { x };
        self.metro.sent += 1;
        let id = self.tube_train(vec2(x, self.ground()), dir, 330.0);
        self.metro.train = Some(id);
        self.metro.served = -1;
        self.metro.dwell = 0.0;
        self.cues.push(Cue::Horn(vec2(x, self.ground())));
    }

    /// A service train. In the tunnels it's a train like any other: get in front of it. At a
    /// platform it runs on the far side of the edge, slows, stops and lets people on and off.
    pub(crate) fn step_tube(&mut self, i: usize, inp: &Input, dt: f32) {
        let (phase, dir, nose) = (self.bigs[i].phase, self.bigs[i].dir, self.bigs[i].pos);
        if phase != BPhase::Live {
            self.step_train(i, inp, dt);
            return;
        }
        let w = self.world.w as f32;
        let len = CAR_W * 5.0;
        if dir > 0.0 && nose.x - len > w + 60.0 || dir < 0.0 && nose.x + len < -60.0 {
            self.bigs[i].phase = BPhase::Gone;
            return;
        }
        // The next stop: its nose at the far end of the platform.
        let stop = self.world.plan.zones.iter().enumerate().filter(|(_, z)| z.kind == ZoneK::Station).map(|(k, z)| (k as i32, if dir > 0.0 { z.x1 as f32 - 40.0 } else { z.x0 as f32 + 40.0 })).filter(|(k, x)| *k != self.metro.served && (x - nose.x) * dir > -8.0).min_by(|a, b| (a.1 - nose.x).abs().total_cmp(&(b.1 - nose.x).abs()));
        let cruise = 330.0;
        let mut want = cruise;
        if let Some((k, x)) = stop {
            let left = (x - nose.x) * dir;
            if left < 330.0 {
                want = (left * 1.25).clamp(26.0, cruise);
            }
            if left < 4.0 {
                self.metro.served = k;
                self.metro.dwell = 4.5;
                self.alight(nose.x, dir);
            }
        }
        if self.metro.dwell > 0.0 {
            self.metro.dwell -= dt;
            want = 0.0;
            if self.metro.dwell <= 0.0 {
                self.board_train(nose.x, dir);
                self.cues.push(Cue::Horn(nose));
            }
        }
        let on_platform = |x: f32, s: &Game| s.world.plan.zone_at(x).map(|z| matches!(z.kind, ZoneK::Station | ZoneK::Ghost)).unwrap_or(false);
        if !on_platform(nose.x, self) && self.metro.dwell <= 0.0 {
            self.bigs[i].goal_x = want.max(120.0);
            self.step_train(i, inp, dt);
            return;
        }
        let b = &mut self.bigs[i];
        let v = b.vel.x * dir;
        let v = v + (want - v).clamp(-420.0 * dt, 160.0 * dt);
        b.vel.x = v * dir;
        b.pos.x += b.vel.x * dt;
        b.goal_x = cruise;
        let nose = b.pos;
        self.ride_roof(i, dt);
        if v > 60.0 {
            // Nobody on the platform's in the way. Somebody thrown off it is.
            let (a, z) = if dir > 0.0 { (nose.x - 50.0, nose.x + 10.0) } else { (nose.x - 10.0, nose.x + 50.0) };
            let mut hits = Vec::new();
            for (k, p) in self.people.list.iter().enumerate() {
                let c = p.body.p[CHEST];
                if p.ragdoll && !p.gone && !p.held && p.body.vel(CHEST).length() > 170.0 && c.x > a && c.x < z && c.y > nose.y - CAR_H {
                    hits.push((k, c, p.by_player));
                }
            }
            let mut cues = std::mem::take(&mut self.cues);
            for (k, c, by) in hits {
                self.people.method = How::Crush;
                let (dead, _) = self.people.hurt(k, c, vec2(dir * v * 1.6, -240.0), 200.0, &mut self.world, &mut cues, by);
                if dead && by {
                    self.fx.push(Fx::Text { at: c - vec2(0.0, 24.0), s: "MIND THE GAP".into(), t: 1.2, col: 0xffd060 });
                    self.style.add_bonus(80.0);
                }
            }
            self.cues = cues;
            if self.tick % 9 == 0 {
                self.cues.push(Cue::Rumble(nose, 0.25));
                let d = (self.cam.x - nose.x).abs();
                self.shake((0.1 - d / 6000.0).max(0.0));
            }
        }
        // Wreckage or half a street on the line, under its wheels.
        if v > 120.0 {
            let heap = (0..5).filter(|k| self.world.walk_blocked((nose.x + dir * 6.0) as i32, nose.y as i32 - 6 - k * 6)).count();
            if heap >= 3 {
                self.wreck_train(i, 0.8);
            }
        }
    }

    /// The doors open: a few get off.
    fn alight(&mut self, nose: f32, dir: f32) {
        if self.people.alive_count(|p| (p.x - nose).abs() < 700.0) > 45 {
            return;
        }
        let scared = self.violence_t > 0.0;
        for k in 0..if scared { 2 } else { 5 } {
            let x = nose - dir * (CAR_W * (0.5 + k as f32 * 0.9));
            let i = self.people.spawn(Role::Civ, x, self.ground());
            let p = &mut self.people.list[i];
            p.xmin = 30.0;
            p.xmax = self.world.w as f32 - 30.0;
            p.act = Act::Walk;
            p.target = x + if k % 2 == 0 { 260.0 } else { -260.0 };
            p.t = 9.0;
        }
    }

    /// And close: anyone calm enough to have been waiting for it is on board.
    fn board_train(&mut self, nose: f32, dir: f32) {
        let tail = nose - dir * CAR_W * 5.0;
        let (a, b) = (nose.min(tail), nose.max(tail));
        let gy = self.ground();
        let mut n = 0;
        for p in self.people.list.iter_mut() {
            if n < 6 && p.standing() && !p.held && p.role == Role::Civ && p.side == 0 && p.ride.is_none() && p.fear < 3.0 && p.x > a && p.x < b && (p.y - gy).abs() < 4.0 && matches!(p.act, Act::Idle | Act::Chat | Act::Phone | Act::Flee) && p.blood > 90.0 {
                p.gone = true;
                p.counted = true;
                n += 1;
            }
        }
    }

    /// Something broke at (x, y). If that leaves too little of the roof over a stretch of the
    /// line, the stretch goes.
    pub(crate) fn roof_broke(&mut self, x: f32, y: f32) {
        let Some(road) = self.world.plan.under else { return };
        if self.metro.cave_t > 0.0 || y < road as f32 - 16.0 || y > BORE as f32 + 14.0 {
            return;
        }
        let Some(ceil) = self.world.plan.zone_at(x).map(|z| z.ceil) else { return };
        let (mut run, mut best, mut at) = (0, 0, x);
        let mut xx = x as i32 - 90;
        while xx < x as i32 + 90 {
            let shaft = self.world.plan.shafts.iter().any(|s| xx > s.0 && xx < s.1);
            let left = (road..ceil).step_by(3).filter(|&yy| self.world.walk_blocked(xx, yy)).count() as i32 * 3;
            if !shaft && left < (ceil - road) * 45 / 100 {
                run += 2;
                if run > best {
                    best = run;
                    at = xx as f32 - run as f32 * 0.5;
                }
            } else {
                run = 0;
            }
            xx += 2;
        }
        if best >= 30 {
            self.cave_in(at);
        }
    }

    /// The street over `x` comes down, and everything on it.
    pub fn cave_in(&mut self, x: f32) {
        let Some(road) = self.world.plan.under else { return };
        let ceil = self.world.plan.zone_at(x).map(|z| z.ceil).unwrap_or(BORE);
        self.metro.cave_t = 1.2;
        self.metro.falls += 1;
        self.count("cavein", 1.0);
        let half = self.rng.range(55.0, 80.0);
        let (mut a, mut b) = ((x - half) as i32, (x + half) as i32);
        // A building goes whole or not at all.
        for _ in 0..2 {
            for bd in self.world.buildings.iter() {
                if !bd.toppled && bd.x1 > a && bd.x0 < b {
                    a = a.min(bd.x0 - 5);
                    b = b.max(bd.x1 + 6);
                }
            }
        }
        let (a, b) = (a.max(6), b.min(self.world.w - 6));
        // Two ragged cracks, from the rooftops down to the crown of the tunnel.
        for (cx, s) in [(a, 1), (b, -1)] {
            let jag = |y: i32| if y < road - 4 { 0 } else { (hash2(y / 5, cx, 3) % 7) as i32 - 3 };
            for y in 40..ceil + 2 {
                let (j, before) = (jag(y), jag(y - 1));
                let _ = s;
                for xx in cx + j.min(before) - 1..=cx + j.max(before) + 1 {
                    if structural(self.world.get(xx, y)) {
                        self.world.set(xx, y, AIR);
                    }
                }
                if y % 6 == 0 && y > road {
                    self.world.parts_push(Particle { x: (cx + j) as f32, y: y as f32, vx: self.rng.sym() * 40.0, vy: 30.0, col: 0x6a5a4c, kind: PK::Dust, mat: AIR, life: 1.4, size: 3 });
                }
            }
        }
        // What was propping it: columns, rods, the machinery of the stairs.
        for y in ceil..ceil + 4 {
            for xx in a..b {
                if self.world.get(xx, y) == POST {
                    self.world.set(xx, y, AIR);
                }
            }
        }
        self.world.free_fall = 0.36;
        self.world.recheck(a - 6, road - 8, b + 6, ceil + 4);
        for v in self.vehicles.list.iter_mut().filter(|v| !v.gone && !v.kind.flies() && v.pos.x > a as f32 && v.pos.x < b as f32 && v.pos.y <= road as f32 + 8.0) {
            v.state = VState::Loose;
            v.vel = vec2(v.vel.x * 0.4, 90.0);
            v.av = self.rng.sym() * 1.4;
            v.by_player = true;
        }
        let at = vec2((a + b) as f32 * 0.5, road as f32);
        self.cues.push(Cue::Creak(at));
        self.cues.push(Cue::Rumble(at, 1.0));
        self.shake((0.9 - (self.cam - at).length() / 900.0).max(0.1));
        self.fx.push(Fx::Text { at: at - vec2(0.0, 30.0), s: "THE STREET GIVES WAY".into(), t: 1.6, col: 0xffc060 });
        self.stats.souls += 3;
        self.style.add_bonus(120.0);
        self.people.alarm(&self.world, at, 420.0, 1.6);
        self.people.alarm(&self.world, vec2(at.x, self.ground() - 20.0), 420.0, 1.6);
        if !self.news.iter().any(|n| n.starts_with("SINKHOLE")) {
            self.news.push("SINKHOLE: 'THE STREET IS NOW ALSO THE UNDERGROUND', SAYS COUNCIL".into());
        }
        let _ = PState::Free;
    }

    /// Where reinforcements on foot come in: `side` of you, on your level, out of sight if it can.
    pub(crate) fn foot_entry(&self, side: f32) -> Option<Vec2> {
        let y = self.level_y();
        for s in [side, -side] {
            for d in [370.0, 340.0, 420.0, 300.0, 480.0] {
                let x = self.player.m.pos.x + s * d;
                if x < 40.0 || x > self.world.w as f32 - 40.0 {
                    continue;
                }
                // Up onto whatever's there, or down to it.
                for lift in 0..34 {
                    let fy = y as i32 + 24 - lift;
                    let floor = self.world.walk_blocked(x as i32, fy);
                    if floor && (1..34).all(|k| !self.world.walk_blocked(x as i32, fy - k)) {
                        return Some(vec2(x, fy as f32));
                    }
                }
            }
        }
        None
    }
}

/// Somewhere to put a person's feet near `at`: straight down from chest height.
pub fn floor_at(w: &World, at: Vec2) -> Option<Vec2> {
    w.surface_below(at.x as i32, at.y as i32 - 12, 60).filter(|y| (1..32).all(|k| !w.walk_blocked(at.x as i32, y - k))).map(|y| vec2(at.x, y as f32))
}
