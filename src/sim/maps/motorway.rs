//! The Peyle Orbital: a raised motorway over the town. Banks of earth at either side of a
//! viaduct; every span of it stands on one pier, cut off from the next by a joint, so one pier
//! gone is one span down. A ramp nobody finished, a services nobody wanted.

use super::moor::{sign, walk_through};
use crate::rng::hash2;
use crate::sim::gen::*;
use crate::sim::land::{Board, Land, Pump, Sign, Span};
use crate::sim::mat::*;
use crate::sim::world::{World, F_SLAB};
use macroquad::math::vec2;

/// The deck's surface, and how thick it is.
pub const DECK: i32 = GROUND_Y - 138;
const THICK: i32 = 11;
/// How far a bank takes to come down to the street.
const BATTER: i32 = 200;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// Earth up to the deck; `services` has the petrol.
    Bank { services: bool },
    Viaduct,
    /// The ramp to nowhere, and the waste ground past it.
    Ramp,
}

pub fn build(mut world: World, seed: u64, width: i32, hour: f32) -> Town {
    let mut g = Gen::new(&mut world, seed ^ 0x0B17, hour);
    let mut land = Land { on: true, own_traffic: true, ..Default::default() };

    // The order of things. The ramp is always at an end.
    let services_first = g.rng.chance(0.5);
    let ramp_w = 980;
    let left = width - ramp_w;
    let mut parts: Vec<(Part, i32)> = if left > 5200 && g.rng.chance(0.7) {
        let a = g.rng.int(900, 1080);
        let b = g.rng.int(900, 1080);
        let v = left - a - b;
        let v1 = v * g.rng.int(42, 60) / 100;
        vec![(Part::Bank { services: services_first }, a), (Part::Viaduct, v1), (Part::Bank { services: !services_first }, b), (Part::Viaduct, v - v1), (Part::Ramp, ramp_w)]
    } else {
        let a = (left * 2 / 5).clamp(700, 1150);
        vec![(Part::Bank { services: true }, a), (Part::Viaduct, left - a), (Part::Ramp, ramp_w)]
    };
    let flip = g.rng.chance(0.5);
    if flip {
        parts.reverse();
    }

    // Heights.
    let gy = GROUND_Y;
    let mut land_h = vec![gy as i16; width as usize];
    let mut road_h = vec![DECK as i16; width as usize];
    let mut at = 0;
    let mut placed: Vec<(Part, i32, i32)> = Vec::new();
    for (p, w) in parts.iter() {
        placed.push((*p, at, at + w));
        at += w;
    }
    // The ramp climbs from its viaduct end for 560 cells and stops.
    const CLIMB: i32 = 560;
    let ramp_y = |u: i32| DECK - (u * u / 3600).min(CLIMB * CLIMB / 3600);
    for (p, x0, x1) in placed.iter() {
        for x in (*x0).max(0)..(*x1).min(width) {
            let i = x as usize;
            match p {
                Part::Bank { .. } => {
                    // A bank slopes away inside its own ground, where a viaduct meets it.
                    let l = if *x0 > 0 { x - x0 } else { BATTER };
                    let r = if *x1 < width { x1 - 1 - x } else { BATTER };
                    let k = l.min(r).min(BATTER);
                    land_h[i] = (gy + (DECK - gy) * k / BATTER) as i16;
                }
                Part::Viaduct => {}
                Part::Ramp => {
                    let u = if flip { x1 - 1 - x } else { x - x0 };
                    road_h[i] = if u < CLIMB { ramp_y(u) as i16 } else { gy as i16 };
                }
            }
        }
    }

    // Earth and street.
    let s32 = seed as u32;
    for x in 0..width {
        let s = land_h[x as usize] as i32;
        let up = s < gy - 4;
        let flat = s == DECK;
        for y in s..WORLD_H {
            let d = y - s;
            let m = if y >= WORLD_H - 4 {
                BEDROCK
            } else if d < 4 {
                if up && !flat { GRASS } else { ASPHALT }
            } else if up && flat && d < 9 {
                RUBBLE_BASE
            } else {
                DIRT
            };
            let stone = m == DIRT && hash2(x / 4, y / 3, s32) % 23 == 0;
            g.put(x, y, m);
            if stone {
                g.put_s(x, y, DIRT, 178);
            }
            if d >= 4 {
                let i = g.w.idx(x, y);
                g.w.bg[i] = 16;
            }
        }
        // Rough grass on the banks.
        if up && !flat {
            let n = hash2(x, 17, s32);
            for k in 0..(if n % 3 == 0 { 2 + (n >> 5) as i32 % 5 } else { 1 }) {
                g.put_s(x, s - 1 - k, BRACKEN, 90 + (n >> 8) as u8 % 60);
            }
        }
    }
    g.utilities(width);

    // The deck: from bank to bank and out along the ramp, a joint between every span.
    let bays: Vec<(i32, i32)> = {
        let mut v: Vec<(i32, i32)> = Vec::new();
        for (p, x0, x1) in placed.iter() {
            let (a, b) = match p {
                Part::Bank { .. } => continue,
                Part::Viaduct => (*x0, *x1),
                Part::Ramp => if flip { (x1 - CLIMB, *x1) } else { (*x0, x0 + CLIMB) },
            };
            match v.last_mut() {
                Some(l) if l.1 == a => l.1 = b,
                _ => v.push((a, b)),
            }
        }
        v
    };
    let mut piers: Vec<i32> = Vec::new();
    for (a, b) in bays.iter().copied() {
        // The deck runs a little way over the bank on its own bearings.
        let reach = |x: i32, d: i32| {
            // (Only if there's a bank there: the ramp's far end has nothing.)
            (0..BATTER + 4).map(|k| x + d * k).find(|x| *x > 0 && *x < width && land_h[*x as usize] as i32 <= DECK)
        };
        let (from, to) = (reach(a - 1, -1), reach(b, 1));
        let (open_l, open_r) = (from.is_some(), to.is_some());
        let (d0, d1) = (from.unwrap_or(a), to.unwrap_or(b));
        // Anchored aprons over the batter, then spans.
        let s0 = if open_l { a - 40 } else { a };
        let s1 = if open_r { b + 40 } else { b };
        for x in d0.max(0)..d1.min(width) {
            deck_col(&mut g, x, road_h[x as usize] as i32, land_h[x as usize] as i32, s32);
        }
        let n = ((s1 - s0) as f32 / 262.0).round().max(1.0) as i32;
        for k in 0..n {
            let (x0, x1) = (s0 + (s1 - s0) * k / n, s0 + (s1 - s0) * (k + 1) / n);
            if k > 0 || open_l {
                joint(&mut g, x0, road_h[x0 as usize] as i32);
            }
            if k == n - 1 && open_r {
                joint(&mut g, x1, road_h[(x1 - 1) as usize] as i32);
            }
            let px = (x0 + x1) / 2;
            pier(&mut g, px, road_h[px as usize] as i32 + THICK, s32);
            piers.push(px);
            land.spans.push(Span { x0: x0 + 1, x1: x1 - 1, pier: px, fell: false });
        }
    }

    // Lights along the top, and the signs over it.
    let news = ["MONSTER ON CARRIAGEWAY", "EXPECT DELAYS, SCREAMING"];
    let jokes: [&[&str]; 9] = [
        &["PEYLE (SOUTH)  THE NORTH", "NEITHER RECOMMENDED"],
        &["TIREDNESS KILLS", "SO DOES HE"],
        &["QUEUE AHEAD", "QUEUE BEHIND"],
        &["SERVICES 1M", "LOWER YOUR EXPECTATIONS"],
        &["AVERAGE SPEED CHECK", "AVERAGE: DISAPPOINTING"],
        &["PEYLE ORBITAL M0", "ALL ROUTES LEAD HERE"],
        &["KEEP TWO CHEVRONS APART", "AS A NATION"],
        &["CONGESTION", "THAT'S IT, THAT'S THE SIGN"],
        &["DON'T LOOK DOWN", "HIGHWAYS AGENCY (SOLD)"],
    ];
    let first = g.rng.int(0, 9) as usize;
    let mut k = 0;
    for (i, px) in piers.iter().enumerate() {
        let y = road_h[*px as usize] as i32;
        let on_ramp = y != DECK;
        if i % 3 == 1 && !on_ramp {
            let lines = jokes[(first + k) % 9];
            k += 1;
            gantry(&mut g, &mut land, *px - 60, lines, &news);
        } else {
            let keep = g.w.ground_y;
            g.w.ground_y = road_h[(*px + 34) as usize] as i32;
            g.lamp(*px + 34);
            g.w.ground_y = keep;
        }
    }

    // The banks: a services, and a depot.
    for (p, x0, x1) in placed.clone() {
        let (a, b) = (if x0 > 0 { x0 + BATTER } else { x0 }, if x1 < width { x1 - BATTER } else { x1 });
        g.w.ground_y = DECK;
        match p {
            Part::Bank { services: true } => services(&mut g, &mut land, a, b),
            Part::Bank { services: false } => depot(&mut g, &mut land, a, b),
            _ => {}
        }
        g.w.ground_y = gy;
    }

    // Under it: whatever's cheap enough to be there.
    let mut kinds = vec![0, 1, 2, 3, 4, 5, 2, 0, 4, 1, 3, 5];
    for i in (1..kinds.len()).rev() {
        let j = g.rng.int(0, i as i32 + 1) as usize;
        kinds.swap(i, j);
    }
    let mut slots: Vec<(i32, i32)> = Vec::new();
    let mut sorted = piers.clone();
    sorted.sort();
    for w in sorted.windows(2) {
        let (a, b) = (w[0] + 22, w[1] - 22);
        // Room to stand up in, and no bank in the way.
        if b - a > 170 && b - a < 330 && (a..b).step_by(8).all(|x| land_h[x as usize] as i32 == gy) {
            slots.push((a, b));
        }
    }
    let mut yard_named = false;
    let mut shop_n = g.rng.int(0, 6) as usize;
    for (n, (a, b)) in slots.iter().copied().enumerate() {
        match kinds[n % kinds.len()] {
            0 => lockups(&mut g, a, b),
            1 => {
                scrapyard(&mut g, a, b, s32);
                if !yard_named {
                    yard_named = true;
                    g.landmarks.push(((a + b) as f32 * 0.5, "Honest Ken's Scrap".into()));
                    sign(&mut g, &mut land, a + 4, Board::Works, &["HONEST KEN'S", "WE NEVER SAW IT"]);
                }
            }
            2 => tents(&mut g, a, b),
            3 => {
                let w = g.rng.int(190, 212).min(b - a - 14);
                let x = a + (b - a - w) / 2;
                let bd = g.building(x, w, 1, Style::Warehouse);
                walk_through(&mut g, &bd);
                g.w.buildings.push(bd);
                street_people(&mut g, a, a + 8, 1);
            }
            4 => {
                // Two low shops, side by side.
                let w = (b - a - 34) / 2;
                for k in 0..2 {
                    let style = if g.rng.chance(0.3) { Style::Pub } else { Style::Shop };
                    let mut bd = g.building(a + 8 + k * (w + 18), w.clamp(80, 120), 1, style);
                    bd.name = ["CAFE UNDERPASS", "TYRES (USED)", "THE LOW BRIDGE", "BETS & DEBTS", "KEBAB VIADUCT", "NOISE CLINIC"][shop_n % 6].to_string();
                    shop_n += 1;
                    g.w.buildings.push(bd);
                }
                street_people(&mut g, a, b, 2);
            }
            _ => {
                g.bench(a + 30);
                g.bin(a + 60);
                skip(&mut g, b - 80, s32);
                street_people(&mut g, a, b, 2);
            }
        }
        // Sodium light under the deck, every other bay.
        if n % 2 == 0 {
            // (Clear of the joint, or it would hold the two spans together.)
            let x = (a + b) / 2 + 30;
            let under = DECK + THICK;
            g.rect(x - 5, under, x + 5, under + 3, LAMP);
            g.lamps.push(vec2(x as f32, under as f32 + 2.0));
        }
    }
    if let (Some(a), Some(b)) = (slots.first(), slots.last()) {
        g.landmarks.push(((a.0 + b.1) as f32 * 0.5, "Under the Orbital".into()));
    }

    // The ramp's end: bare steel, a barrier, and what's come off it lying below.
    let (rx0, rx1) = placed.iter().find(|p| p.0 == Part::Ramp).map(|p| (p.1, p.2)).unwrap_or((0, 0));
    let (end, dir) = if flip { (rx1 - CLIMB, -1) } else { (rx0 + CLIMB - 1, 1) };
    let top = ramp_y(CLIMB - 1);
    for (k, n) in [(2, 15), (5, 9), (8, 18)] {
        for d in 0..n {
            g.put(end + dir * (1 + d), top + k + d * d / 70, STEEL);
        }
    }
    let bx = end - dir * 26;
    let by = road_h[bx as usize] as i32;
    for d in -11..=11 {
        for y in 0..5 {
            g.put_s(bx + d, by - 13 + y, BOOTH, if (d + y + 40) / 4 % 2 == 0 { 230 } else { 110 });
        }
    }
    for px in [bx - 9, bx - 8, bx + 7, bx + 8] {
        for y in by - 8..by + 4 {
            if g.w.get(px, y) == AIR {
                g.put(px, y, POST);
            }
        }
    }
    g.w.ground_y = road_h[(end - dir * 250) as usize] as i32;
    sign(&mut g, &mut land, end - dir * 250 - 40, Board::Works, &["ROAD CLOSED AHEAD", "OPENS SPRING 1994"]);
    g.w.ground_y = gy;
    land.ramp_end = end as f32;
    land.ramp_dir = dir as f32;
    g.landmarks.push((end as f32, "Spaghetti Junction't".into()));
    let mut x = 60;
    while x < 330 {
        scrap_stack(&mut g, end + dir * x - 16, gy, 1 + (x / 40) % 3, s32);
        x += g.rng.int(44, 90);
    }
    let waste = if flip { (rx0 + 20, rx1 - CLIMB - 20) } else { (rx0 + CLIMB + 20, rx1 - 20) };
    street_people(&mut g, waste.0, waste.1, 3);
    let lx = (waste.0 + waste.1) / 2;
    g.lamp(lx);

    let px = 200;
    let player_spawn = vec2(px as f32, land_h[px as usize] as f32);
    let (spawns, lamps, landmarks) = g.finish();
    world.seal_buildings();
    world.land_h = land_h;
    world.road_h = road_h;
    world.land_plan = Some(Box::new(land));
    Town { world, spawns, lamps, player_spawn, district: District::Motorway, landmarks, road: (0.0, width as f32) }
}

const RUBBLE_BASE: u8 = CONCRETE;

/// A column of deck: tarmac on a concrete slab with a lip, a slab to come up through from below.
fn deck_col(g: &mut Gen, x: i32, y: i32, land: i32, seed: u32) {
    for d in 0..THICK {
        let (m, s) = if d < 3 {
            (ASPHALT, 118 + (hash2(x / 3, d, seed) % 30) as i32)
        } else {
            // Shuttering marks, and a stain under every so many.
            (CONCRETE, 138 - (d - 3) * 5 - if x % 22 == 0 { 26 } else { 0 } - if hash2(x / 5, 3, seed) % 9 == 0 { d * 3 } else { 0 })
        };
        g.put_s(x, y + d, m, s.clamp(50, 200) as u8);
        // (Where the bank comes up into it, the bank's solid: that's your way up. The ramp's solid
        // too: you can't walk uphill on a slab.)
        if g.w.inb(x, y + d) && y + d < land && y == DECK {
            let i = g.w.idx(x, y + d);
            g.w.flags[i] |= F_SLAB;
        }
    }
    // The central barrier: a rail on short posts.
    for d in 0..3 {
        g.put_s(x, y - 9 + d, POST, 170 - d as u8 * 34);
    }
    if x % 14 == 0 {
        for d in 0..6 {
            g.put_s(x, y - 6 + d, POST, 100);
        }
    }
}

/// Cut the deck at `x`: a one-cell gap under a cover plate that belongs to the left-hand side, so
/// nothing walking over it notices, and either side can fall without the other.
fn joint(g: &mut Gen, x: i32, y: i32) {
    for yy in y - 10..y + THICK + 2 {
        for xx in [x, x + 1] {
            let gap = if yy == y { xx == x + 1 } else { xx == x };
            if gap && g.w.inb(xx, yy) {
                let i = g.w.idx(xx, yy);
                g.w.mat[i] = AIR;
                g.w.flags[i] &= !F_SLAB;
            }
        }
    }
    if g.w.inb(x, y) {
        g.put_s(x, y, STEEL, 170);
        g.put_s(x - 1, y, STEEL, 170);
        if y == DECK {
            for xx in [x - 1, x] {
                let i = g.w.idx(xx, y);
                g.w.flags[i] |= F_SLAB;
            }
        }
    }
}

/// One pier, its head spread under the span. You walk past its foot.
fn pier(g: &mut Gen, px: i32, under: i32, seed: u32) {
    let gy = g.w.ground_y;
    for y in under..gy {
        let d = y - under;
        let half = if d < 22 { 9 + (22 - d) * (22 - d) / 11 } else { 9 };
        for dx in -half..half {
            let m = if gy - y <= 46 { DRYSTONE } else { CONCRETE };
            let streak = hash2(px + dx, 7, seed) % 7 == 0 && d < 60 + (hash2(px + dx, 8, seed) % 40) as i32;
            let s = 146 - (dx + half) * 40 / (half * 2) - if streak { 20 } else { 0 } - if (gy - y) % 32 == 0 { 24 } else { 0 };
            g.put_s(px + dx, y, m, (s - if m == DRYSTONE { 6 } else { 0 }) as u8);
        }
    }
    // Hazard paint round the foot, for the cars that found it anyway.
    for y in gy - 13..gy - 5 {
        for dx in -9..9 {
            if (dx + y).rem_euclid(8) < 4 {
                g.put_s(px + dx, y, HAY, 150);
            }
        }
    }
}

fn gantry(g: &mut Gen, land: &mut Land, x: i32, lines: &[&str], alt: &[&str]) {
    let w = lines.iter().chain(alt.iter()).map(|l| l.len() as i32 * 4 - 1).max().unwrap_or(40) + 11;
    let h = 21;
    let y = DECK - 58 - h;
    for px in [x - 8, x + w + 6] {
        g.rect(px, y - 2, px + 3, DECK, POST);
    }
    // A lattice boom behind the board.
    for xx in x - 8..x + w + 9 {
        g.put_s(xx, y - 2, POST, 140);
        g.put_s(xx, y + h + 1, POST, 110);
    }
    g.rect(x, y - 1, x + w, y + h + 1, SHEET);
    land.signs.push(Sign { x, y, w, h, board: Board::Motorway, lines: lines.iter().map(|s| s.to_string()).collect(), alt: alt.iter().map(|s| s.to_string()).collect() });
}

fn street_people(g: &mut Gen, x0: i32, x1: i32, n: i32) {
    let y = g.w.ground_y as f32;
    for _ in 0..n {
        let x = g.rng.range(x0 as f32, x1.max(x0 + 1) as f32);
        g.spawns.push(Spawn { x, y, xmin: 0.0, xmax: g.w.w as f32, indoors: false, believer: false });
    }
}

/// Peyle Services: the forecourt, the shop, somewhere to sleep if it comes to that.
fn services(g: &mut Gen, land: &mut Land, a: i32, b: i32) {
    let gy = g.w.ground_y;
    let quiet = if a < 60 { a + 330 } else { a + 30 };
    // The canopy and its pumps.
    let mut x = quiet;
    let (cw, n) = (186, 3);
    for px in [x + 14, x + cw - 18] {
        g.rect(px, gy - 64, px + 4, gy, POST);
    }
    g.rect(x, gy - 74, x + cw, gy - 64, SHEET);
    g.rect(x, gy - 73, x + cw, gy - 69, SIGN);
    for k in 0..3 {
        g.rect(x + 34 + k * 54, gy - 64, x + 44 + k * 54, gy - 62, LAMP);
        g.lamps.push(vec2((x + 39 + k * 54) as f32, gy as f32 - 62.0));
    }
    // One tank line under them all.
    g.rect(x + 20, gy + 12, x + cw - 20, gy + 15, GASPIPE);
    for k in 0..n {
        let p = x + 36 + k * 54;
        g.rect(p - 6, gy - 25, p + 7, gy, BOOTH);
        g.rect(p - 3, gy - 21, p + 4, gy - 1, GASPIPE);
        g.rect(p - 4, gy - 24, p + 5, gy - 20, SCREEN);
        // (Its riser stops short of the surface, or people fall down the hole.)
        g.rect(p, gy + 4, p + 2, gy + 12, GASPIPE);
        g.rect(p + 8, gy - 18, p + 9, gy - 6, POST);
        land.pumps.push(Pump { at: vec2(p as f32, gy as f32), live: true });
    }
    g.landmarks.push(((x + cw / 2) as f32, "Peyle Services".into()));
    street_people(g, x + 20, x + cw - 20, 3);
    x += cw + 24;
    sign(g, land, x, Board::Motorway, &["UNLEADED 189.9", "DIESEL 199.9", "HOPE   --.-"]);
    x += 84;
    let mut shop = vec![(Style::Shop, 150, 1, "THE WILTED BEAN"), (Style::Office, 190, 3, "THE TRAVELHUTCH")];
    if g.rng.chance(0.5) {
        shop.reverse();
    }
    for (s, w, st, name) in shop {
        if x + w > b - 20 {
            break;
        }
        let mut bd = g.building(x, w, st, s);
        walk_through(g, &bd);
        bd.name = name.into();
        g.w.buildings.push(bd);
        x += w + 12;
        g.bin(x);
        g.lamp(x + 26);
        street_people(g, x, x + 40, 2);
        x += 52;
    }
}

/// The works depot that's been here longer than the works.
fn depot(g: &mut Gen, land: &mut Land, a: i32, b: i32) {
    let gy = g.w.ground_y;
    let x = if a < 60 { a + 330 } else { a + 30 };
    sign(g, land, x, Board::Works, &["ROAD WORKS 1997-", "SORRY FOR ANY PROGRESS"]);
    let mut bd = g.building(x + 116, 150, 2, Style::Module);
    walk_through(g, &bd);
    bd.name = "SITE OFFICE".into();
    bd.face = [178, 170, 132];
    g.w.buildings.push(bd);
    g.landmarks.push(((x + 190) as f32, "Contraflow Depot".into()));
    // Cones, all of them.
    let mut cx = x + 290;
    while cx < (x + 520).min(b - 20) {
        for k in 0..9 {
            let half = (k + 1) / 3;
            for dx in -half..=half {
                g.put_s(cx + dx, gy - 10 + k, BOOTH, if (4..6).contains(&k) { 250 } else { 128 });
            }
        }
        g.rect(cx - 4, gy - 1, cx + 5, gy, BOOTH);
        cx += g.rng.int(13, 26);
    }
    // Grit.
    let mx = (x + 560).min(b - 60);
    for dx in -34i32..=34 {
        for y in 0..(24 - dx.abs() * 24 / 34) {
            g.put(mx + dx, gy - 1 - y, SAND);
        }
    }
    g.lamp(x + 280);
    street_people(g, x + 100, x + 500, 4);
}

/// A row of garages. What's in them is nobody's business.
fn lockups(g: &mut Gen, a: i32, b: i32) {
    let gy = g.w.ground_y;
    let n = ((b - a - 16) / 46).min(5);
    let w = n * 46 + 6;
    let x0 = a + (b - a - w) / 2;
    let h = 46;
    let seed = g.rng.next_u64() as u32;
    g.bg_rect(x0, gy - h, x0 + w, gy, 15, false);
    for k in 0..=n {
        // Party walls you walk past.
        let x = x0 + k * 46;
        g.rect(x, gy - h, x + 6, gy, DRYSTONE);
    }
    g.wall(x0, gy - h - 8, x0 + w, gy - h, BRICK, seed);
    g.rect(x0 - 3, gy - h - 11, x0 + w + 3, gy - h - 8, SLATE);
    for k in 0..n {
        let x = x0 + 6 + k * 46;
        if g.rng.chance(0.3) {
            // Left open: somebody's whole life in boxes.
            let mut cx = x + 2;
            while cx < x + 32 {
                let t = g.rng.int(8, 26);
                let m = *g.rng.pick(&[PROP, FABRIC, DOOR]);
                g.rect(cx, gy - t, cx + 9, gy, m);
                cx += 11;
            }
            g.spawns.push(Spawn { x: x as f32 + 36.0, y: gy as f32, xmin: 0.0, xmax: g.w.w as f32, indoors: false, believer: false });
            continue;
        }
        let tone = g.rng.int(60, 200);
        for y in gy - h + 4..gy {
            for xx in x..x + 40 {
                let s = tone - if (gy - y) % 6 == 0 { 36 } else { 0 } - if xx == x || xx == x + 39 { 30 } else { 0 };
                g.put_s(xx, y, if tone > 150 { DRYSTONE } else { DOOR }, s.clamp(20, 220) as u8);
            }
        }
        g.rect(x + 18, gy - 18, x + 23, gy - 16, POST);
    }
}

fn scrap_stack(g: &mut Gen, x: i32, gy: i32, n: i32, seed: u32) {
    for k in 0..n {
        let off = (hash2(x, k, seed) % 5) as i32 - 2;
        let m = [POST, FABRIC, DRYSTONE, TRUNK][(hash2(x, k + 9, seed) % 4) as usize];
        for dy in 0..11 {
            for dx in 0..34 {
                // Crushed: creases, a slot of glass where a window was, a wheel arch.
                let crease = (dx * 3 + dy * 5 + k * 7) % 13 < 2 || dy == 10;
                let slot = dy == 3 && dx > 9 && dx < 25;
                let s = if slot { 20 } else if crease { 60 } else { 118 + (hash2(x + dx / 6, dy / 3, seed + k as u32) % 60) as i32 };
                g.put_s(x + dx + off, gy - (k + 1) * 11 + dy, m, s as u8);
            }
        }
    }
}

fn scrapyard(g: &mut Gen, a: i32, b: i32, seed: u32) {
    let gy = g.w.ground_y;
    let mut x = a + 10;
    while x < b - 40 {
        let n = g.rng.int(2, 7);
        scrap_stack(g, x, gy, n, seed);
        x += g.rng.int(40, 58);
    }
    street_people(g, a, b, 2);
}

/// People live here.
fn tents(g: &mut Gen, a: i32, b: i32) {
    let gy = g.w.ground_y;
    let mut x = a + 8;
    while x < b - 46 {
        let (w, h) = (g.rng.int(32, 46), g.rng.int(18, 26));
        let m = *g.rng.pick(&[FABRIC, HAY, BRACKEN, HEATHER]);
        for dy in 0..h {
            let u = dy as f32 / h as f32;
            let half = (w as f32 * 0.5 * (1.0 - u * u).sqrt()) as i32;
            for dx in -half..=half {
                let flap = dx.abs() < (h - dy) / 4 && dy < h - 5;
                let s = if flap { 24 } else if dx % 9 == 0 { 96 } else { 150 - (dx + half) * 40 / w };
                g.put_s(x + w / 2 + dx, gy - 1 - dy, m, s as u8);
            }
        }
        x += w + 4;
        if g.rng.chance(0.5) && x < b - 60 {
            // A brazier, lit.
            g.rect(x + 2, gy - 9, x + 11, gy, POST);
            g.rect(x + 3, gy - 12, x + 10, gy - 9, BOOTH);
            g.rect(x + 5, gy - 14, x + 8, gy - 12, BOOTH);
            x += 18;
        }
        x += g.rng.int(4, 16);
    }
    street_people(g, a, b, 4);
}

/// A skip, over full.
fn skip(g: &mut Gen, x: i32, seed: u32) {
    let gy = g.w.ground_y;
    for dy in 0..17 {
        let inset = (dy as i32) / 3;
        for dx in inset..52 - inset {
            g.put_s(x + dx, gy - 17 + dy, HAY, if dx % 12 < 2 { 60 } else { 118 });
        }
    }
    for dx in 4..48 {
        for k in 0..(hash2(x + dx / 5, 3, seed) % 9) as i32 {
            let m = [PROP, FABRIC, DOOR][(hash2(dx / 5, 5, seed) % 3) as usize];
            g.put(x + dx, gy - 18 - k, m);
        }
    }
}
