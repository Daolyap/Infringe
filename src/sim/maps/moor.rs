//! Peyle Moor: hills, dry stone walls, a village, a farm, a ruined abbey, the standing stones,
//! turbines on the ridge, pylons over everything and a bog in the bottom.

use crate::rng::hash2;
use crate::sim::gen::*;
use crate::sim::land::{Board, Land, Pylon, Rotor, Sign};
use crate::sim::mat::*;
use crate::sim::world::World;
use macroquad::math::vec2;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Site {
    Village,
    Farm,
    Abbey,
    Stones,
    Bog,
    Ridge,
}

impl Site {
    /// (width, lowest, highest) above the plain.
    fn size(self) -> (i32, i32, i32) {
        match self {
            Site::Village => (1020, 4, 40),
            Site::Farm => (600, 10, 50),
            Site::Abbey => (430, 16, 64),
            Site::Stones => (400, 84, 112),
            Site::Bog => (440, 2, 14),
            Site::Ridge => (760, 90, 122),
        }
    }
}

pub fn build(mut world: World, seed: u64, width: i32, hour: f32) -> Town {
    let mut g = Gen::new(&mut world, seed ^ 0x3003, hour);
    let mut land = Land { on: true, own_traffic: true, ..Default::default() };

    // Which places, in what order; a short map leaves some out.
    let mut order = vec![Site::Village, Site::Bog, Site::Stones, Site::Farm, Site::Ridge, Site::Abbey];
    for i in (1..order.len()).rev() {
        let j = g.rng.int(0, i as i32 + 1) as usize;
        order.swap(i, j);
    }
    // The Council's the landmark: never lost to a short map.
    while order.iter().map(|s| s.size().0).sum::<i32>() + 340 + (order.len() as i32 + 1) * 230 > width {
        let Some(i) = order.iter().rposition(|s| *s != Site::Stones) else { break };
        order.remove(i);
    }
    let used: i32 = order.iter().map(|s| s.size().0).sum::<i32>() + 340;
    let gaps = order.len() as i32 + 1;
    let spare = (width - used).max(0) / gaps;

    // Heights: flat at the sites, rolling between them.
    let mut h = vec![0f32; width as usize];
    let mut sites: Vec<(Site, i32, i32)> = Vec::new();
    let mut last = (0i32, 340i32, g.rng.int(4, 16));
    let fill = |h: &mut Vec<f32>, x0: i32, x1: i32, v: i32| (x0..x1.min(width)).for_each(|x| h[x as usize] = v as f32);
    fill(&mut h, 0, 340, last.2);
    let roll = |h: &mut Vec<f32>, g: &mut Gen, a: (i32, i32), b: (i32, i32)| {
        let (x0, x1) = (a.0, b.0.min(width));
        let n = (x1 - x0).max(1) as f32;
        // One hump or a pair, never higher than walking pace can take.
        let humps = if n > 620.0 { g.rng.int(1, 3) } else { 1 } as f32;
        let amp = (n * 0.09 / humps).min(56.0) * g.rng.range(0.5, 1.0) * if g.rng.chance(0.25) { -0.5 } else { 1.0 };
        let ph = g.rng.f() * 6.0;
        for x in x0..x1 {
            let u = (x - x0) as f32 / n;
            let s = u * u * (3.0 - 2.0 * u);
            let edge = (u * (1.0 - u) * 4.0).min(1.0);
            let hump = (u * humps * std::f32::consts::PI).sin().powi(2) * amp;
            h[x as usize] = (a.1 as f32 + (b.1 - a.1) as f32 * s + hump + (x as f32 * 0.021 + ph).sin() * 3.0 * edge).max(0.0);
        }
    };
    let mut x = 340;
    for s in order.iter() {
        let (w, lo, hi) = s.size();
        let gap = (spare as f32 * g.rng.range(0.8, 1.1)) as i32;
        let reach = (gap as f32 * 0.2) as i32;
        let v = g.rng.int(lo, hi + 1).clamp((last.2 - reach).max(0), last.2 + reach);
        roll(&mut h, &mut g, (x, last.2), (x + gap, v));
        x += gap;
        fill(&mut h, x, x + w, v);
        sites.push((*s, x, x + w));
        x += w;
        last = (x - w, x, v);
    }
    roll(&mut h, &mut g, (x, last.2), (width, 6));
    // Nothing steeper than about one in two and a half.
    for x in 1..width as usize {
        h[x] = h[x].min(h[x - 1] + 0.4);
    }
    for x in (0..width as usize - 1).rev() {
        h[x] = h[x].min(h[x + 1] + 0.4);
    }
    // Dead level where things are built.
    for (_, x0, x1) in sites.iter() {
        let v = h[((x0 + x1) / 2) as usize].round();
        for x in x0 + 6..x1 - 6 {
            h[x as usize] = v;
        }
    }
    // The bog's a basin: its bed is the land.
    let mut water = Vec::new();
    for (s, x0, x1) in sites.iter() {
        if *s == Site::Bog {
            let top = (GROUND_Y as f32 - h[*x0 as usize]) as i32;
            for x in x0 + 20..x1 - 20 {
                let e = ((x - x0 - 20).min(x1 - 20 - x) as f32 / 26.0).min(1.0);
                // Tussocks stand proud of it here and there.
                let tuft = ((x as f32 * 0.052).sin() * 1.4 - 0.75).max(0.0) * 16.0;
                h[x as usize] = (h[x as usize] - (13.0 * e - tuft).max(0.0)).max(-16.0);
            }
            water.push((x0 + 20, x1 - 20, top + 2));
            land.bogs.push((*x0 as f32 + 20.0, *x1 as f32 - 20.0, top as f32 + 2.0));
        }
    }
    let surf: Vec<i16> = h.iter().map(|v| (GROUND_Y as f32 - v).round() as i16).collect();
    let at = |x: i32| surf[x.clamp(0, width - 1) as usize] as i32;
    let in_bog = |x: i32| water.iter().any(|b| x > b.0 - 8 && x < b.1 + 8);

    // Earth: turf, soil, a few bands of rock, and a thin old road over the top of it.
    let seed32 = seed as u32;
    for x in 0..width {
        let s = at(x);
        let village = sites.iter().any(|(k, a, b)| matches!(k, Site::Village | Site::Farm) && x > a + 10 && x < b - 10);
        for y in s..WORLD_H {
            let d = y - s;
            // Stones in the soil, thicker with depth: rounded lumps, not courses.
            let (cx, cy) = ((x + (d / 12) * 7) / 17, d / 12);
            let n = hash2(cx, cy, seed32);
            let (ex, ey) = ((x + cy * 7) - cx * 17 - 8 + (n % 5) as i32 - 2, d - cy * 12 - 6 + (n >> 4) as i32 % 5 - 2);
            let (ra, rb) = (3 + (n >> 8) as i32 % 5, 2 + (n >> 12) as i32 % 3);
            let rock = d > 14 && n % 100 < 14 + d as u32 / 3 && ex * ex * rb * rb + ey * ey * ra * ra <= ra * ra * rb * rb;
            let m = if y >= WORLD_H - 4 {
                BEDROCK
            } else if d < 2 && !in_bog(x) {
                if village { PAVING } else { ASPHALT }
            } else if d < 6 {
                GRASS
            } else if rock {
                STONE
            } else {
                DIRT
            };
            let shade = match m {
                STONE => (70 - ey * 6 + (hash2(x / 3, d / 2, seed32) % 16) as i32) as u8,
                GRASS => 96 + (hash2(x / 2, d, seed32) % 60) as u8 - if in_bog(x) { 50 } else { 0 },
                ASPHALT => 120 + (hash2(x / 3, 1, seed32) % 40) as u8,
                PAVING => if x % 7 == 0 { 70 } else { 104 + (hash2(x / 7, 2, seed32) % 40) as u8 },
                _ => 100 + (hash2(x, y, m as u32 * 77) % 57) as u8,
            };
            g.put_s(x, y, m, shade);
            if d >= 4 {
                let i = g.w.idx(x, y);
                g.w.bg[i] = 16;
            }
        }
        for b in water.iter().filter(|b| x >= b.0 && x < b.1) {
            for y in b.2..s {
                g.put(x, y, WATER);
            }
        }
    }

    // The places themselves.
    for (s, x0, x1) in sites.clone() {
        let gy = at((x0 + x1) / 2);
        let keep = g.w.ground_y;
        g.w.ground_y = if s == Site::Bog { at(x0 + 4) } else { gy };
        match s {
            Site::Village => village(&mut g, &mut land, x0, x1),
            Site::Farm => farm(&mut g, x0, x1),
            Site::Abbey => abbey(&mut g, x0, x1),
            Site::Stones => stones(&mut g, &mut land, x0, x1),
            Site::Bog => {
                sign(&mut g, &mut land, x0 - 30, Board::Works, &["PUBLIC FOOTPATH", "(DISPUTED)"]);
                g.landmarks.push(((x0 + x1) as f32 * 0.5, "Sorrow Bottom".into()));
                walkers(&mut g, x0 + 60, x1 - 60, 2);
            }
            Site::Ridge => {
                let n = 3;
                for k in 0..n {
                    let x = x0 + 110 + k * (x1 - x0 - 200) / (n - 1).max(1) + g.rng.int(-20, 21);
                    turbine(&mut g, &mut land, x);
                }
                g.landmarks.push(((x0 + x1) as f32 * 0.5, "Windy Peyle".into()));
                sign(&mut g, &mut land, x0 + 30, Board::Local, &["WINDY PEYLE", "POWERS 9 KETTLES"]);
                walkers(&mut g, x0 + 40, x1 - 40, 3);
            }
        }
        g.w.ground_y = keep;
    }

    // Pylons stride across it all, wherever they won't stand on a roof.
    let mut x = 420 + g.rng.int(0, 120);
    while x < width - 60 {
        let bad = sites.iter().any(|(s, a, b)| !matches!(s, Site::Bog) && x > a - 26 && x < b + 26) || in_bog(x);
        if !bad {
            let top = pylon(&mut g, x, at(x));
            land.pylons.push(Pylon { top, up: true });
            x += g.rng.int(330, 430);
        } else {
            x += 30;
        }
    }

    // Walls, trees, boulders and what grows, between places.
    let wild = |x: i32| x > 380 && !in_bog(x) && !sites.iter().any(|(s, a, b)| !matches!(s, Site::Ridge) && x > a - 12 && x < b + 12);
    let mut x = 420;
    while x < width - 200 {
        if !wild(x) {
            x += 20;
            continue;
        }
        match g.rng.int(0, 9) {
            0..=2 => {
                let n = g.rng.int(90, 240);
                for k in 0..n {
                    let xx = x + k;
                    if wild(xx) && xx < width - 40 {
                        // Fallen in, in places.
                        let sag = (((xx as f32 * 0.043).sin() - 0.72).max(0.0) * 30.0) as i32;
                        wall_col(&mut g, xx, at(xx), (13 - sag + (hash2(xx / 5, 3, seed32) % 2) as i32).max(3), seed32);
                    }
                }
                x += n + 30;
            }
            3 | 4 => {
                thorn(&mut g, x, &at, seed32);
                x += g.rng.int(40, 120);
            }
            5 => {
                // A boulder you walk past.
                let r = g.rng.int(7, 14);
                for dy in -r..=1 {
                    for dx in -r - 3..=r + 3 {
                        if dx * dx * r * r + dy * dy * (r + 3) * (r + 3) <= r * r * (r + 3) * (r + 3) && at(x + dx) > at(x) + dy {
                            let s = 150 - (dy + r) * 60 / r + dx * 2;
                            g.put_s(x + dx, at(x) + dy, DRYSTONE, s.clamp(60, 190) as u8);
                        }
                    }
                }
                x += g.rng.int(60, 160);
            }
            6 => {
                walkers(&mut g, x, x + 60, 2);
                x += 100;
            }
            _ => x += g.rng.int(80, 200),
        }
    }
    for x in 360..width - 10 {
        let (s, z) = (at(x), (x as f32 * 0.0071 + seed32 as f32 % 9.0).sin() + (x as f32 * 0.019).sin() * 0.6);
        let village = !wild(x) && !in_bog(x) && x > 380;
        if g.w.get(x, s) == AIR || kind(g.w.get(x, s)) == Kind::Liquid || kind(g.w.get(x, s - 1)) != Kind::Empty {
            continue;
        }
        let n = hash2(x, 17, seed32);
        let (m, tall) = if in_bog(x) {
            (BRACKEN, if n % 3 == 0 { 5 + (n >> 4) as i32 % 9 } else { 0 })
        } else if village {
            (BRACKEN, if n % 6 == 0 { 2 } else { 0 })
        } else if z > 0.45 {
            (HEATHER, 3 + (hash2(x / 3, 5, seed32) % 5) as i32 + (n % 2) as i32)
        } else if z < -0.75 {
            (BRACKEN, if n % 5 < 3 { 5 + (hash2(x / 4, 6, seed32) % 8) as i32 } else { 2 })
        } else {
            (BRACKEN, if n % 3 == 0 { 1 + (n >> 5) as i32 % 3 } else { 0 })
        };
        for k in 0..tall {
            if g.w.get(x, s - 1 - k) == AIR {
                let sh = 80 + k * 90 / tall.max(1) + (n >> 8) as i32 % 40;
                g.put_s(x, s - 1 - k, m, sh.clamp(40, 200) as u8);
            }
        }
    }

    let player_spawn = vec2(200.0, at(200) as f32);
    let keep = g.w.ground_y;
    g.w.ground_y = at(150);
    g.bus_stop(120);
    sign(&mut g, &mut land, 250, Board::Local, &["PEYLE MOOR", "NEXT BUS: THURSDAY"]);
    g.w.ground_y = keep;

    let (spawns, lamps, landmarks) = g.finish();
    world.seal_buildings();
    world.land_h = surf.clone();
    world.road_h = surf;
    world.land_plan = Some(Box::new(land));
    Town { world, spawns, lamps, player_spawn, district: District::Moor, landmarks, road: (0.0, width as f32) }
}

/// Ramblers, and people regretting a cottage.
fn walkers(g: &mut Gen, x0: i32, x1: i32, n: i32) {
    for _ in 0..n {
        let x = g.rng.range(x0 as f32, x1.max(x0 + 1) as f32);
        let y = (100..WORLD_H).find(|y| matches!(g.w.get(x as i32, *y), GRASS | ASPHALT | PAVING)).unwrap_or(GROUND_Y) as f32;
        g.spawns.push(Spawn { x, y, xmin: 0.0, xmax: g.w.w as f32, indoors: false, believer: false });
    }
}

/// One column of a dry stone wall: rough courses, a row of copes along the top.
fn wall_col(g: &mut Gen, x: i32, s: i32, tall: i32, seed: u32) {
    for k in 0..tall {
        let course = k / 3;
        let stone = (x + course * 4 + (hash2(course, 7, seed) % 3) as i32) / 6;
        let joint = (x + course * 4 + (hash2(course, 7, seed) % 3) as i32) % 6 == 0 || k % 3 == 2 && k < tall - 3;
        let cope = k >= tall - 3 && x % 4 != 0;
        let sh = if joint && !cope { 48 } else { 104 + (hash2(stone, course, seed) % 56) as i32 + if cope { 24 } else { 0 } };
        if cope && k == tall - 1 && x % 4 == 1 {
            continue;
        }
        if g.w.get(x, s - 1 - k) == AIR {
            g.put_s(x, s - 1 - k, DRYSTONE, sh.min(210) as u8);
        }
    }
}

/// The feet of a shed's steel columns and an office's low lintels, made something you walk past.
pub(super) fn walk_through(g: &mut Gen, b: &crate::sim::world::Building) {
    for y in b.ground - 46..b.ground {
        for x in b.x0 + 4..b.x1 - 3 {
            match g.w.get(x, y) {
                STEEL if y >= b.ground - 41 => g.put_s(x, y, POST, 120),
                CONCRETE if y >= b.ground - 40 => g.put(x, y, DOOR),
                _ => {}
            }
        }
    }
}

/// A thorn tree, all of it leaning away from the weather. High enough to walk under.
fn thorn(g: &mut Gen, x: i32, at: &dyn Fn(i32) -> i32, seed: u32) {
    let s = at(x);
    let tall = g.rng.int(58, 76);
    let lean = g.rng.range(0.2, 0.55);
    let bend = |k: i32| (lean * k as f32 * k as f32 / tall as f32) as i32;
    for k in -3..tall {
        let half = if k < 5 { 3 } else if k < tall / 2 { 2 } else { 1 };
        for dx in -half..half {
            let (xx, y) = (x + bend(k.max(0)) + dx, s - 1 - k);
            if g.w.get(xx, y) == AIR {
                g.put(xx, y, TRUNK);
            }
        }
    }
    // Shelves of leaf, longest downwind.
    for n in 0..5 {
        let k = tall + 4 - n * 2 + (hash2(x, n, seed) % 9) as i32;
        let cx = x + bend(tall) - 10 + n * 9;
        let (rx, ry) = (15 + (hash2(x, n + 9, seed) % 8) as i32, 6 + (hash2(x, n + 19, seed) % 4) as i32);
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let rough = (hash2((cx + dx) / 2, (s - k + dy) / 2, seed) % 34) as i32;
                if (dx * dx * 100 / (rx * rx) + dy * dy * 100 / (ry * ry)) < 72 + rough && s - k + dy < at(cx + dx) - 52 {
                    let sh = 150 - (dy + ry) * 70 / (ry * 2) + rough;
                    g.put_s(cx + dx, s - k + dy, FOLIAGE, sh.clamp(50, 200) as u8);
                }
            }
        }
    }
}

/// A sign on two posts at `x`.
pub(super) fn sign(g: &mut Gen, land: &mut Land, x: i32, board: Board, lines: &[&str]) {
    let w = lines.iter().map(|l| l.len() as i32 * 4 - 1).max().unwrap_or(20) + 9;
    let h = lines.len() as i32 * 8 + 5;
    let gy = g.w.ground_y;
    let y = gy - 64 - h;
    for px in [x + 4, x + w - 6] {
        let foot = g.w.surface_below(px, gy - 30, 60).unwrap_or(gy);
        g.rect(px, y + h, px + 2, foot, POST);
    }
    g.rect(x, y, x + w, y + h, SHEET);
    land.signs.push(Sign { x, y, w, h, board, lines: lines.iter().map(|s| s.to_string()).collect(), alt: Vec::new() });
}

/// Turn a brick building into a stone one.
fn in_stone(g: &mut Gen, b: &mut crate::sim::world::Building, face: [u8; 3]) {
    b.face = face;
    for y in b.top - 12..b.ground {
        for x in b.x0 - 4..b.x1 + 5 {
            if g.w.get(x, y) == BRICK {
                let s = if y.rem_euclid(5) == 0 || (x + y / 5 * 3).rem_euclid(9) == 0 { 76 } else { 104 + (hash2(x / 9, y / 5, b.seed) % 44) as u8 };
                g.put_s(x, y, STONE, s);
            }
        }
    }
}

fn village(g: &mut Gen, land: &mut Land, x0: i32, x1: i32) {
    let name = *g.rng.pick(&["LITTLE MIRE", "UPPER DREDGE", "NETHER REGRET", "MUCH BINDING"]);
    let under = *g.rng.pick(&["TWINNED WITH NOWHERE", "PLEASE DRIVE ON", "BEST KEPT 1974", "NO"]);
    sign(g, land, x0 + 12, Board::Local, &[name, under]);
    let title: String = name.split(' ').map(|w| format!("{}{} ", &w[..1], w[1..].to_lowercase())).collect();
    g.landmarks.push(((x0 + x1) as f32 * 0.5, title.trim().into()));
    // One pub, a shop that's shut, homes; now and then a church too big for them.
    let mut plan = vec![Style::Terrace, Style::Pub, Style::Terrace, Style::Shop, Style::Terrace];
    for i in (1..plan.len()).rev() {
        let j = g.rng.int(0, i as i32 + 1) as usize;
        plan.swap(i, j);
    }
    if g.rng.chance(0.6) {
        plan[0] = Style::Church;
    }
    let mut x = x0 + 118;
    for (k, s) in plan.into_iter().enumerate() {
        let w = match s {
            Style::Church => 170,
            Style::Pub => 140,
            Style::Shop => 104,
            _ => g.rng.int(92, 126),
        };
        if x + w > x1 - 20 {
            break;
        }
        let storeys = if s == Style::Pub { 2 } else { g.rng.int(1, 3) };
        let mut b = g.building(x, w, storeys, s);
        let tone = g.rng.int(0, 18) as u8;
        let face = if s == Style::Pub { [206, 200, 184] } else { [134 + tone, 126 + tone, 108 + tone] };
        in_stone(g, &mut b, face);
        match s {
            Style::Pub => b.name = g.rng.pick(&["THE LAST STRANGER", "THE HANGED RAMBLER", "THE WET BOOT", "THE MUTUAL SUSPICION"]).to_string(),
            Style::Shop => b.name = g.rng.pick(&["POST OFFICE (SHUT)", "ORGANIC ROPE", "FUDGE & ANTIQUES"]).to_string(),
            _ => {}
        }
        g.w.buildings.push(b);
        x += w;
        let gap = g.rng.int(34, 62);
        match k {
            0 => g.phone_box(x + 10),
            1 => g.bench(x + 8),
            3 => g.bin(x + 14),
            _ => {}
        }
        if k % 2 == 0 {
            g.lamp(x + gap - 8);
        }
        walkers(g, x, x + gap, 2);
        x += gap;
    }
}

fn farm(g: &mut Gen, x0: i32, x1: i32) {
    let gy = g.w.ground_y;
    let mut b = g.building(x0 + 30, 116, 2, Style::Terrace);
    in_stone(g, &mut b, [150, 142, 122]);
    b.name = String::new();
    g.w.buildings.push(b);
    g.landmarks.push(((x0 + x1) as f32 * 0.5, g.rng.pick(&["Grudge Farm", "Bleak End Farm", "Subsidy Farm"]).to_string()));
    // The barn, red once.
    let bx = x0 + 200 + g.rng.int(0, 30);
    let mut b = g.building(bx, 200, 1, Style::Warehouse);
    b.face = [122, 52, 40];
    b.name = "KEEP OUT".into();
    for y in b.top - 2..gy {
        for x in bx - 1..bx + 202 {
            if g.w.get(x, y) == SHEET {
                g.put_s(x, y, WOOD, if x % 9 == 0 { 70 } else { 110 + (hash2(x / 9, 1, b.seed) % 30) as u8 });
            }
        }
    }
    walk_through(g, &b);
    for k in 0..3 {
        bale(g, bx + 30 + k * 26, gy);
    }
    g.w.buildings.push(b);
    // The silo.
    let sx = bx + 216;
    for y in gy - 96..gy {
        for x in sx..sx + 28 {
            let s = 150 - (x - sx - 10).abs() * 4 - if (gy - y) % 16 == 0 { 40 } else { 0 };
            g.put_s(x, y, DRYSTONE, s as u8);
        }
    }
    for k in 0..12 {
        g.rect(sx + k, gy - 97 - k, sx + 28 - k, gy - 96 - k, SHEET);
    }
    g.lamp(x0 + 172);
    // Bales in the yard, and something to keep off whatever still flies here.
    let mut x = sx + 50;
    while x < x1 - 40 {
        bale(g, x, gy);
        if g.rng.chance(0.5) {
            bale(g, x + 11, gy - 19);
        }
        x += g.rng.int(24, 48);
    }
    let cx = x0 + 14;
    g.rect(cx, gy - 34, cx + 2, gy, TRUNK);
    g.rect(cx - 9, gy - 27, cx + 11, gy - 25, TRUNK);
    g.rect(cx - 4, gy - 27, cx + 6, gy - 12, FABRIC);
    g.rect(cx - 2, gy - 36, cx + 4, gy - 28, HAY);
    g.rect(cx - 4, gy - 38, cx + 6, gy - 36, FABRIC);
    walkers(g, x0 + 150, x0 + 190, 1);
    walkers(g, sx + 40, x1 - 30, 2);
}

/// A round bale, end on.
fn bale(g: &mut Gen, x: i32, foot: i32) {
    let r = 10;
    for dy in -r..=r {
        for dx in -r..=r {
            let d2 = dx * dx + dy * dy;
            if d2 <= r * r {
                let ring = (d2 as f32).sqrt() as i32;
                g.put_s(x + dx, foot - r + dy, HAY, (if ring % 3 == 0 { 92 } else { 140 }) + (hash2(x + dx, dy, 2) % 24) as u8);
            }
        }
    }
}

/// The abbey: a west front with a window gone, an arcade marching off, and the odd stump.
fn abbey(g: &mut Gen, x0: i32, x1: i32) {
    let gy = g.w.ground_y;
    let seed = g.rng.next_u64() as u32;
    let st = |g: &mut Gen, x: i32, y: i32| {
        let s = if y.rem_euclid(7) == 0 || (x + y.div_euclid(7) * 5).rem_euclid(12) == 0 { 84 } else { 136 + (hash2(x / 12, y / 7, seed) % 40) as i32 };
        g.put_s(x, y, DRYSTONE, s as u8);
    };
    // West front, 92 wide.
    let a = x0 + 40;
    for x in 0..92 {
        let edge = ((x as f32 * 0.31).sin() * 5.0 + (hash2(x / 4, 1, seed) % 9) as f32) as i32;
        let tall = if x < 18 || x >= 74 { 128 - (x % 74) / 3 * 2 } else { 104 - (x - 46).abs() / 4 + 6 } - edge.max(0);
        for k in 0..tall {
            let door = (x - 46).abs() < 13 && k < 44 - (x - 46).abs();
            let u = (x - 46).abs();
            let window = u < 20 && k > 54 && k < 98 - u * u / 12 && !(u < 2 && k < 78) && !(k == 70 || k == 71);
            if !door && !window {
                st(g, a + x, gy - 1 - k);
            }
        }
    }
    // The arcade: pointed arches between pillars, breaking off as it goes.
    let mut x = a + 110;
    let mut k = 0;
    while x < x1 - 60 {
        let whole = 3 - k;
        let ph = if whole > 0 { 78 } else { g.rng.int(18, 52) };
        for dx in 0..9 {
            for y in 0..ph - (dx % 4) {
                st(g, x + dx, gy - 1 - y);
            }
        }
        if whole > 1 {
            for dx in 9..52 {
                let u = (dx - 30i32).abs();
                let from = 74 - u * u / 13;
                for y in from.max(40)..88 - (hash2(dx / 3, k as i32, seed) % 6) as i32 {
                    st(g, x + dx, gy - 1 - y);
                }
            }
        }
        x += 52;
        k += 1;
    }
    // Something to stand on, along the top of the front.
    for x in a + 20..a + 72 {
        let Some(y) = (gy - 130..gy).find(|y| g.w.get(x, *y) == DRYSTONE) else { continue };
        g.put_s(x, y, STONE, 150);
        let i = g.w.idx(x, y);
        g.w.flags[i] |= crate::sim::world::F_SLAB;
    }
    g.landmarks.push(((x0 + x1) as f32 * 0.5, "Peyle Abbey (closed by the King)".into()));
    walkers(g, x0 + 30, x1 - 30, 3);
}

/// The Old Council: nine standing stones, a few with a lintel, round a flat one.
fn stones(g: &mut Gen, land: &mut Land, x0: i32, x1: i32) {
    let gy = g.w.ground_y;
    let mid = (x0 + x1) / 2;
    let seed = g.rng.next_u64() as u32;
    let mut tops: Vec<(i32, i32, i32)> = Vec::new();
    for k in 0..8 {
        let off = [-168, -124, -84, -48, 48, 84, 124, 168][k] + g.rng.int(-4, 5);
        let (w, tall) = (g.rng.int(13, 20), g.rng.int(46, 74));
        let lean = g.rng.sym() * 0.08;
        for y in 0..tall {
            // Rough: narrower at the top, a bite out of a shoulder.
            let t = y as f32 / tall as f32;
            let half = (w as f32 * 0.5 * (1.0 - t * t * 0.35) + (hash2(k as i32, y / 6, seed) % 3) as f32 - 1.0) as i32;
            let cx = mid + off + (lean * y as f32) as i32;
            for dx in -half..=half {
                let moss = y < 8 + (hash2(cx + dx, 4, seed) % 8) as i32;
                let s = 128 - dx * 40 / half.max(1) + (hash2((cx + dx) / 3, y / 5, seed) % 26) as i32 - if moss { 46 } else { 0 };
                g.put_s(cx + dx, gy - 1 - y, DRYSTONE, s.clamp(40, 200) as u8);
            }
        }
        tops.push((mid + off, tall, w));
    }
    // Lintels where two are of a height, or near enough with a shove.
    for (i, j) in [(0usize, 1usize), (2, 3), (4, 5), (6, 7)] {
        if g.rng.chance(0.55) {
            let (a, b) = (tops[i], tops[j]);
            let y = gy - a.1.min(b.1);
            for x in a.0 - 9..b.0 + 10 {
                for d in 0..9 {
                    if (x + d) % 23 != 0 {
                        g.put_s(x, y - d, DRYSTONE, (150 - d * 9 + (hash2(x / 4, d / 3, seed) % 22) as i32) as u8);
                    }
                }
            }
        }
    }
    // The flat one.
    for x in mid - 20..mid + 20 {
        for d in 0..5 {
            g.put_s(x, gy - 13 - d, DRYSTONE, (168 - d * 8 + (hash2(x / 3, d, seed) % 16) as i32) as u8);
        }
    }
    g.rect(mid - 14, gy - 13, mid - 8, gy, DRYSTONE);
    g.rect(mid + 8, gy - 13, mid + 14, gy, DRYSTONE);
    land.altar = Some(vec2(mid as f32, gy as f32 - 14.0));
    g.landmarks.push((mid as f32, "The Old Council".into()));
    sign(g, land, x0 + 4, Board::Works, &["ANCIENT MONUMENT", "PLEASE DO NOT SACRIFICE"]);
    for _ in 0..5 {
        let x = mid as f32 + g.rng.sym() * 110.0;
        g.spawns.push(Spawn { x, y: gy as f32, xmin: 0.0, xmax: g.w.w as f32, indoors: false, believer: true });
    }
}

/// A turbine: a stone plinth walkers pass, a white tower, and a rotor `sim/land.rs` turns.
fn turbine(g: &mut Gen, land: &mut Land, x: i32) {
    let gy = g.w.ground_y;
    let tall = g.rng.int(172, 206);
    for k in 0..tall {
        let half = 6 - k * 3 / tall;
        for dx in -half..=half {
            let s = 150 - (dx + half) * 70 / (half * 2).max(1);
            let m = if k < 46 { DRYSTONE } else { HULL };
            g.put_s(x + dx, gy - 1 - k, m, (s + if k < 46 { 50 } else { 0 }) as u8);
        }
    }
    let hub = vec2(x as f32, (gy - tall - 4) as f32);
    g.rect(x - 9, gy - tall - 8, x + 7, gy - tall, HULL);
    let len = g.rng.range(66.0, 82.0);
    let ang = g.rng.f() * 2.0;
    let mut r = Rotor::new(hub, len, ang);
    r.av = g.rng.range(1.1, 1.9);
    land.rotors.push(r);
}

/// A lattice pylon. Returns the middle of its arms.
fn pylon(g: &mut Gen, x: i32, gy: i32) -> macroquad::math::Vec2 {
    let tall = 148;
    for k in 0..tall {
        let t = k as f32 / tall as f32;
        let half = (15.0 * (1.0 - t).powf(1.4) + 3.0) as i32;
        let m = if k < 46 { POST } else { STEEL };
        let c = |g: &mut Gen, xx: i32| {
            // (Never into the hillside.)
            if kind(g.w.get(xx, gy - 1 - k)) != Kind::Solid {
                g.put_s(xx, gy - 1 - k, m, 112);
            }
        };
        for s in [-1, 1] {
            c(g, x + s * half);
            c(g, x + s * (half - 1).max(0));
        }
        let period = 22;
        let u = (k % period) as f32 / period as f32;
        let d = ((u * 2.0 - 1.0) * half as f32) as i32;
        c(g, x + d);
        c(g, x - d);
        if k % period == 0 {
            for dx in -half..=half {
                c(g, x + dx);
            }
        }
    }
    // Feet follow the slope.
    for s in [-17, -16, 16, 17] {
        for y in gy - 4..gy + 10 {
            if g.w.get(x + s, y) == AIR {
                g.put_s(x + s, y, POST, 112);
            }
        }
    }
    for (up, half) in [(104, 26), (122, 32), (138, 22)] {
        g.rect(x - half, gy - up - 2, x + half + 1, gy - up, STEEL);
        for s in [-1, 1] {
            g.rect(x + s * (half - 1), gy - up, x + s * (half - 1) + 1, gy - up + 5, STEEL);
        }
    }
    vec2(x as f32, (gy - 140) as f32)
}
