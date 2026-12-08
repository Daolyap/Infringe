//! Builds a street: ground, pavement, and a row of buildings seen in cutaway
//! (walls, floors, windows, wallpaper, furniture), each different. Seeded, so
//! the same seed gives the same street.

use super::material::Mat;
use super::rng::Rng;
use super::world::World;

/// The layer behind the cells (`World::bg`). 0 is open sky.
pub mod bg {
    pub const SKY: u8 = 0;
    pub const PAPER_A: u8 = 1;
    pub const PAPER_B: u8 = 2;
    pub const PAPER_C: u8 = 3;
    pub const BRICK: u8 = 4;
    pub const WINDOW: u8 = 5;
    pub const CONCRETE: u8 = 6;
    pub const TILE: u8 = 7;
    pub const PANEL: u8 = 8;
    pub const SHOP: u8 = 9;
    pub const COUNT: usize = 10;
}

pub const STOREY: i32 = 75; // 3 m
pub const MORTAR: u8 = 8;

pub struct Street {
    pub ground: i32,
    pub buildings: Vec<Building>,
    /// The districts along it, left to right.
    pub zones: Vec<Zone>,
    /// Where the road ends (the sea beyond, or the world's edge).
    pub land_end: i32,
    /// Where the player starts (cells).
    pub start: (f32, f32),
    /// Gas and water mains under the pavement (see mains.rs).
    pub mains: Vec<Main>,
    /// The elevated railway (train.rs), if this street has one.
    pub line: Option<Line>,
    /// Things you can see from down the street and steer by.
    pub landmarks: Vec<Landmark>,
}

#[derive(Clone, Debug)]
pub struct Landmark {
    pub x: i32,
    pub name: &'static str,
}

/// A long town gets a landmark about this often (cells; ~110 m).
pub const LANDMARK_EVERY: i32 = 2800;

/// The viaduct: from x0 to x1 (portal to portal), trains run with their
/// wheels on `rail_y` (the top of the rails).
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub x0: i32,
    pub x1: i32,
    pub rail_y: i32,
}

/// The deck's height above the street, and its piers' spacing.
pub const DECK_H: i32 = 190;
pub const PIER_EVERY: i32 = 150;

/// Where the railway crosses (long streets only): part of a town district,
/// well away from where you start.
fn rail_span(seed: u64, zones: &[Zone], w: i32) -> Option<(i32, i32)> {
    if w < 2400 {
        return None;
    }
    let mut rng = Rng::new(seed ^ 0x7A11);
    let len = 760 + rng.below(240) as i32;
    zones
        .iter()
        .filter(|z| !matches!(z.kind, District::Park | District::Seafront) && z.x1 - z.x0 > len + 160 && z.x0 + 80 > 600)
        .map(|z| {
            let room = z.x1 - z.x0 - len - 160;
            let a = (z.x0 + 80 + rng.below(room.max(1) as u32) as i32).max(700);
            (a, a + len)
        })
        .next()
        .or_else(|| {
            // Else the end of the first district.
            let z = zones.first()?;
            (z.x1 - len - 100 > 800).then(|| (z.x1 - len - 100, z.x1 - 100))
        })
}

/// A brick-arched viaduct: piers, a concrete deck with ballast and steel
/// rails, parapets, and a portal at each end where the line goes into a
/// cutting (trains come out of one and into the other).
fn viaduct(w: &mut World, x0: i32, x1: i32, ground: i32) -> Line {
    let deck = ground - DECK_H;
    // Portals: brick towers with a dark tunnel mouth at deck level.
    for &(a, b) in &[(x0 - 60, x0), (x1, x1 + 60)] {
        bricks(w, a, deck - 120, b, ground);
        fill(w, a, deck - 128, b, deck - 120, Mat::Concrete);
        fill_bg(w, a, deck - 70, b, deck, bg::CONCRETE);
        for y in deck - 66..deck {
            for x in a..b {
                w.set(x, y, Mat::Air);
            }
        }
    }
    // Piers.
    let mut px = x0 + PIER_EVERY / 2;
    while px < x1 - 20 {
        bricks(w, px - 9, deck + 10, px + 9, ground);
        // A haunch into the deck.
        for k in 0..12 {
            fill(w, px - 9 - (12 - k), deck + 10 + k, px - 9, deck + 11 + k, Mat::Brick);
            fill(w, px + 9, deck + 10 + k, px + 9 + (12 - k), deck + 11 + k, Mat::Brick);
        }
        px += PIER_EVERY;
    }
    // Deck, ballast, sleepers and rails.
    fill(w, x0 - 60, deck, x1 + 60, deck + 10, Mat::Concrete);
    for x in x0 - 60..x1 + 60 {
        for y in deck - 4..deck {
            if x % 9 < 3 && y == deck - 4 {
                w.set_shade(x, y, Mat::Wood, 90);
            } else {
                w.set(x, y, Mat::ConcreteRubble);
            }
        }
        for y in deck - 7..deck - 4 {
            w.set(x, y, Mat::Steel);
        }
    }
    Line { x0: x0 - 60, x1: x1 + 60, rail_y: deck - 7 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Utility {
    Gas,
    Water,
}

/// A run of pipe under the street: yellow gas, blue water, `y` its top row.
#[derive(Clone, Debug)]
pub struct Main {
    pub kind: Utility,
    pub x0: i32,
    pub x1: i32,
    pub y: i32,
    /// Where it broke, and seconds since.
    pub burst: Option<(i32, f32)>,
    /// Gas: how far the fireball has run each way (cells).
    pub run: i32,
}

/// Gas mains this deep under the pavement (top row), water deeper; pipes are
/// this many cells thick.
pub const GAS_DEPTH: i32 = 13;
pub const WATER_DEPTH: i32 = 21;
pub const PIPE: i32 = 3;

/// Lay mains under the pavement wherever there's open ground (not through
/// basements), in runs at least `MIN_RUN` long.
fn lay_mains(w: &mut World, ground: i32) -> Vec<Main> {
    const MIN_RUN: i32 = 120;
    let mut out = Vec::new();
    for (kind, depth, m) in [(Utility::Gas, GAS_DEPTH, Mat::PaintYellow), (Utility::Water, WATER_DEPTH, Mat::PaintBlue)] {
        let y = ground + depth;
        let ww = w.w as i32;
        let free: Vec<bool> = (0..ww).map(|x| (y - 2..y + PIPE + 2).all(|yy| w.get(x, yy) == Mat::Dirt)).collect();
        let open = |x: i32| free[x as usize];
        let mut x = 0;
        while x < ww {
            if !open(x) {
                x += 1;
                continue;
            }
            let x0 = x;
            while x < ww && open(x) {
                x += 1;
            }
            let (a, b) = (x0 + 4, x - 4);
            if b - a >= MIN_RUN {
                for xx in a..b {
                    for yy in y..y + PIPE {
                        // A seam every 40 cells.
                        if xx % 40 == 0 {
                            w.set_shade(xx, yy, m, 80);
                        } else {
                            w.set(xx, yy, m);
                        }
                    }
                }
                out.push(Main { kind, x0: a, x1: b, y, burst: None, run: 0 });
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum District {
    HighStreet,
    Residential,
    Business,
    Park,
    Seafront,
    /// Sheds, yards and a works chimney.
    Industrial,
}

impl District {
    pub fn name(self) -> &'static str {
        match self {
            District::HighStreet => "HIGH STREET",
            District::Residential => "TERRACES",
            District::Business => "BUSINESS DISTRICT",
            District::Park => "THE PARK",
            District::Seafront => "THE SEAFRONT",
            District::Industrial => "THE WORKS",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub x0: i32,
    pub x1: i32,
    pub kind: District,
}

#[derive(Clone, Debug)]
pub struct Building {
    pub x0: i32,
    pub x1: i32,
    pub top: i32,
    pub storeys: i32,
    pub style: Style,
    /// The name on a shop's or pub's sign.
    pub name: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Terrace,
    Office,
    Pub,
    Tenement,
    Shop,
    /// A wide shed of one or two tall storeys (built as an office, fronted
    /// in corrugated steel).
    Warehouse,
}

pub fn street(seed: u64, w: usize, h: usize) -> (World, Street) {
    let mut world = World::new(w, h, seed);
    let mut rng = Rng::new(seed ^ 0x5717_EE7);
    let ground = h as i32 - 150;
    ground_layers(&mut world, ground);
    let zones = plan(&mut rng, w as i32);
    // The railway: a stretch of the town kept clear for the viaduct.
    let rail = rail_span(seed, &zones, w as i32);
    let mut buildings = Vec::new();
    let mut landmarks = Vec::new();
    let long = w as i32 >= LONG_TOWN;
    let mut last_mark = 600 - LANDMARK_EVERY / 2;
    let mut land_end = w as i32;
    for z in &zones {
        match z.kind {
            District::Park => park(&mut world, &mut rng, z.x0, z.x1, ground),
            District::Seafront => land_end = seafront(&mut world, &mut rng, z.x0, z.x1, ground),
            _ => {
                let styles: &[Style] = match z.kind {
                    District::HighStreet => &[Style::Shop, Style::Pub, Style::Shop, Style::Terrace, Style::Tenement, Style::Shop],
                    District::Residential => &[Style::Terrace, Style::Terrace, Style::Tenement, Style::Terrace, Style::Shop],
                    District::Industrial => &[Style::Warehouse, Style::Warehouse, Style::Pub, Style::Warehouse],
                    _ => &[Style::Office, Style::Office, Style::Shop, Style::Office],
                };
                let mut x = (z.x0 + 20 + rng.below(40) as i32).max(200);
                let mut k = rng.below(styles.len() as u32) as usize;
                loop {
                    let style = styles[k % styles.len()];
                    k += 1 + rng.below(2) as usize;
                    let tall = z.kind == District::Business;
                    let (bw, storeys) = match style {
                        Style::Terrace => (220 + rng.below(60) as i32, 2 + rng.below(2) as i32),
                        Style::Office if tall => (300 + rng.below(100) as i32, 5 + rng.below(4) as i32),
                        Style::Office => (300 + rng.below(100) as i32, 4 + rng.below(3) as i32),
                        Style::Pub => (260 + rng.below(40) as i32, 2),
                        Style::Tenement => (260 + rng.below(60) as i32, 3 + rng.below(2) as i32),
                        Style::Shop => (200 + rng.below(40) as i32, 1 + rng.below(2) as i32),
                        Style::Warehouse => (420 + rng.below(220) as i32, 1 + rng.below(2) as i32),
                    };
                    // Leave the sky above the tallest towers.
                    let storeys = storeys.min((ground - 70) / STOREY);
                    // Landmarks along a long town, in the gaps between buildings.
                    if long && x - last_mark > LANDMARK_EVERY && x + 260 < z.x1 - 20 && rail.map_or(true, |(r0, r1)| x + 260 < r0 - 30 || x > r1 + 30) {
                        let used: Vec<&str> = landmarks.iter().map(|m: &Landmark| m.name).collect();
                        let (lw, name) = landmark(&mut world, &mut rng, x + 40, ground, z.kind, &used);
                        landmarks.push(Landmark { x: x + 40 + lw / 2, name });
                        last_mark = x;
                        x += lw + 100;
                        continue;
                    }
                    if x + bw > z.x1 - 20 {
                        break;
                    }
                    if let Some((r0, r1)) = rail {
                        if x + bw > r0 - 30 && x < r1 + 30 {
                            x = r1 + 40;
                            continue;
                        }
                    }
                    let b = build(&mut world, &mut rng, x, bw, storeys, ground, style);
                    buildings.push(b);
                    x += bw + 50 + rng.below(140) as i32;
                }
            }
        }
    }
    lamps(&mut world, &buildings, ground, land_end);
    let line = rail.map(|(r0, r1)| viaduct(&mut world, r0, r1, ground));
    let mains = lay_mains(&mut world, ground);
    world.wake_rect(0, 0, w as i32, h as i32);
    let start = (80.0, ground as f32 - 1.0);
    (world, Street { ground, buildings, zones, land_end, start, mains, line, landmarks })
}

/// Two or three districts along the street; a seafront only at the far end,
/// never where you start.
/// From this width a street is a whole town: districts by length, landmarks.
pub const LONG_TOWN: i32 = 8000;

fn plan(rng: &mut Rng, w: i32) -> Vec<Zone> {
    if w >= LONG_TOWN {
        return plan_town(rng, w);
    }
    let town = [District::HighStreet, District::Residential, District::Business, District::HighStreet];
    let n = if w < 2000 { 1 } else { 2 + rng.below(2) as usize };
    let sea = w >= 2400 && rng.chance(0.4);
    let mut kinds = Vec::new();
    for i in 0..n {
        let last = i + 1 == n;
        let k = if last && sea {
            District::Seafront
        } else if i > 0 && !last && rng.chance(0.35) && kinds.last() != Some(&District::Park) {
            District::Park
        } else {
            let mut k = town[rng.below(town.len() as u32) as usize];
            if kinds.last() == Some(&k) {
                k = town[(town.iter().position(|t| *t == k).unwrap() + 1) % town.len()];
            }
            k
        };
        kinds.push(k);
    }
    // Widths: parks and seafronts are short stretches.
    let mut weights: Vec<f32> = kinds.iter().map(|k| match k { District::Park => 0.6, District::Seafront => 0.7, _ => 1.0 + rng.f32() * 0.5 }).collect();
    let total: f32 = weights.iter().sum();
    let mut zones = Vec::new();
    let mut x = 160;
    let span = w - 160;
    for (i, k) in kinds.iter().enumerate() {
        weights[i] /= total;
        let x1 = if i + 1 == kinds.len() { w } else { x + (span as f32 * weights[i]) as i32 };
        zones.push(Zone { x0: x, x1, kind: *k });
        x = x1;
    }
    zones[0].x0 = 0;
    zones
}

/// A long town: a district every ~100 m, never the same twice running,
/// the high street first (where you come down), parks as breathers, the
/// works away from the centre, the sea at the far end now and then.
fn plan_town(rng: &mut Rng, w: i32) -> Vec<Zone> {
    let n = (w / 2600).max(3) as usize;
    let sea = rng.chance(0.5);
    let pool = [District::HighStreet, District::Residential, District::Business, District::Industrial, District::Residential, District::HighStreet];
    let mut kinds = vec![District::HighStreet];
    for i in 1..n {
        let last = i + 1 == n;
        let prev = kinds[i - 1];
        let k = if last && sea {
            District::Seafront
        } else if prev != District::Park && !last && rng.chance(0.2) {
            District::Park
        } else {
            let mut k = pool[rng.below(pool.len() as u32) as usize];
            let mut tries = 0;
            while (k == prev || (k == District::Industrial && i < 2)) && tries < 8 {
                k = pool[rng.below(pool.len() as u32) as usize];
                tries += 1;
            }
            k
        };
        kinds.push(k);
    }
    let mut weights: Vec<f32> = kinds.iter().map(|k| match k { District::Park => 0.45, District::Seafront => 0.35, _ => 0.85 + rng.f32() * 0.5 }).collect();
    let total: f32 = weights.iter().sum();
    let mut zones = Vec::new();
    let mut x = 0;
    for (i, k) in kinds.iter().enumerate() {
        weights[i] /= total;
        let x1 = if i + 1 == kinds.len() { w } else { x + (w as f32 * weights[i]) as i32 };
        zones.push(Zone { x0: x, x1, kind: *k });
        x = x1;
    }
    zones
}

/// A landmark at x (its width and name): a clock tower on the high street
/// and among offices, a works chimney in the works, a memorial elsewhere.
/// Solid brick and stone standing on the street: they break and topple.
fn landmark(w: &mut World, rng: &mut Rng, x: i32, ground: i32, d: District, used: &[&str]) -> (i32, &'static str) {
    const CLOCK: &str = "THE CLOCK TOWER";
    const CHIMNEY: &str = "THE WORKS CHIMNEY";
    const MEMORIAL: &str = "THE MEMORIAL";
    const WATER: &str = "THE WATER TOWER";
    const MAST: &str = "THE RADIO MAST";
    let prefs: &[&str] = match d {
        District::HighStreet => &[CLOCK, MEMORIAL, WATER],
        District::Business => &[MAST, CLOCK, WATER],
        District::Industrial => &[CHIMNEY, WATER, MAST],
        _ => &[MEMORIAL, WATER, CLOCK],
    };
    // The district's own kinds, a new one if any is left, never the same
    // as the last one along the street.
    let last = used.last().copied();
    let pick = prefs.iter().find(|n| !used.contains(n)).or_else(|| prefs.iter().find(|n| Some(**n) != last)).copied().unwrap_or(prefs[0]);
    let put = |w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32, m: Mat| {
        for y in y0..y1 {
            for xx in x0..x1 {
                if w.inside(xx, y) {
                    w.set(xx, y, m);
                }
            }
        }
    };
    match pick {
        WATER => {
            // A steel water tower: four legs, cross-braces, a riveted tank.
            let (lw, leg_h) = (110, 230);
            let top = ground - leg_h;
            for lx in [x + 8, x + 34, x + 72, x + 98] {
                put(w, lx, top, lx + 5, ground, Mat::Steel);
            }
            for k in 0..3 {
                let y = ground - 60 - k * 60;
                put(w, x + 8, y, x + 103, y + 3, Mat::Steel);
            }
            put(w, x - 6, top - 120, x + lw + 6, top, Mat::Steel);
            for k in (0..120).step_by(20) {
                put(w, x - 6, top - 120 + k, x + lw + 6, top - 118 + k, Mat::PaintSilver);
            }
            for k in 0..20 {
                let half = (lw / 2 + 6) * (20 - k) / 20;
                put(w, x + lw / 2 - half, top - 121 - k, x + lw / 2 + half, top - 120 - k, Mat::Steel);
            }
            (lw, WATER)
        }
        MAST => {
            // A lattice radio mast with red lamps.
            let h = 560;
            for k in 0..h {
                let half = 18 - k * 14 / h;
                let y = ground - 1 - k;
                put(w, x + 20 - half, y, x + 20 - half + 2, y + 1, Mat::Steel);
                put(w, x + 20 + half - 2, y, x + 20 + half, y + 1, Mat::Steel);
                if k % 24 < 2 {
                    put(w, x + 20 - half, y, x + 20 + half, y + 1, Mat::Steel);
                }
            }
            for k in [h / 3, 2 * h / 3, h - 2] {
                put(w, x + 18, ground - k - 4, x + 23, ground - k, Mat::Lamp);
            }
            put(w, x - 6, ground - 12, x + 46, ground, Mat::Concrete);
            (40, MAST)
        }
        CLOCK => {
            // The clock tower: brick shaft, stone bands, a clock face each
            // way, a slate spire.
            let (tw, th) = (72, 360 + rng.below(60) as i32);
            let top = ground - th;
            bricks(w, x, top, x + tw, ground);
            for k in (1..th / 70).map(|k| ground - k * 70) {
                put(w, x - 2, k, x + tw + 2, k + 5, Mat::Concrete);
            }
            put(w, x - 4, top, x + tw + 4, top + 8, Mat::Concrete);
            // The face: a white disc, a dark rim, two hands, lit at night.
            let (cx, cy, r) = (x + tw / 2, top + 50, 24);
            for y in cy - r..=cy + r {
                for xx in cx - r..=cx + r {
                    let d2 = (xx - cx).pow(2) + (y - cy).pow(2);
                    if d2 <= r * r {
                        w.set_shade(xx, y, if d2 >= (r - 3).pow(2) { Mat::PaintBlack } else { Mat::PaintWhite }, 128);
                    }
                }
            }
            put(w, cx - 1, cy - 18, cx + 1, cy, Mat::PaintBlack);
            put(w, cx, cy - 1, cx + 13, cy + 1, Mat::PaintBlack);
            // The spire.
            for k in 0..60 {
                let half = (tw / 2 + 4) * (60 - k) / 60;
                put(w, cx - half, top - k, cx + half, top - k + 1, Mat::RoofTile);
            }
            (tw, CLOCK)
        }
        CHIMNEY => {
            // The works chimney: tapering brick with soot bands.
            let th = 480 + rng.below(80) as i32;
            for k in 0..th {
                let half = 24 - k * 12 / th;
                let m = if (k / 40) % 6 == 5 { Mat::Concrete } else { Mat::Brick };
                put(w, x + 30 - half, ground - k - 1, x + 30 + half, ground - k, m);
            }
            put(w, x, ground - 20, x + 60, ground, Mat::Concrete);
            (60, CHIMNEY)
        }
        _ => {
            // A memorial: steps, a plinth and an obelisk.
            put(w, x, ground - 8, x + 90, ground, Mat::Concrete);
            put(w, x + 10, ground - 16, x + 80, ground - 8, Mat::Concrete);
            put(w, x + 25, ground - 60, x + 65, ground - 16, Mat::Concrete);
            for k in 0..170 {
                let half = 12 - k * 6 / 170;
                put(w, x + 45 - half, ground - 61 - k, x + 45 + half, ground - 60 - k, Mat::Concrete);
            }
            for k in 0..8 {
                put(w, x + 45 - (8 - k) * 6 / 8, ground - 231 - k, x + 45 + (8 - k) * 6 / 8, ground - 230 - k, Mat::Concrete);
            }
            (90, MEMORIAL)
        }
    }
}

/// Turf, a paved path, trees, benches and a pond.
fn park(w: &mut World, rng: &mut Rng, x0: i32, x1: i32, ground: i32) {
    for x in x0..x1 {
        for y in ground..ground + 3 {
            w.set(x, y, Mat::Grass);
        }
    }
    // A pond in the middle third.
    let pw = ((x1 - x0) / 4).clamp(60, 160);
    let px = x0 + (x1 - x0) / 2 - pw / 2 + rng.range(-40.0, 40.0) as i32;
    for x in px..px + pw {
        let t = (x - px) as f32 / pw as f32;
        let depth = ((t * std::f32::consts::PI).sin() * 16.0) as i32 + 2;
        for y in ground..ground + depth {
            w.set(x, y, if y < ground + depth - 2 { Mat::Water } else { Mat::Sand });
        }
    }
    // Trees and benches, clear of the pond.
    let mut x = x0 + 40 + rng.below(40) as i32;
    while x < x1 - 40 {
        if x > px - 40 && x < px + pw + 40 {
            x = px + pw + 40;
            continue;
        }
        if rng.chance(0.72) {
            tree(w, rng, x, ground);
            x += 50 + rng.below(50) as i32;
        } else {
            bench(w, x, ground);
            x += 70 + rng.below(40) as i32;
        }
    }
}

fn prop_fill(w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32, m: Mat) {
    for y in y0..y1 {
        for x in x0..x1 {
            if w.inside(x, y) {
                w.set(x, y, m);
                let i = w.idx(x as usize, y as usize);
                w.flags[i] |= super::world::F_PROP;
            }
        }
    }
}

/// A trunk and a ragged canopy (props: people pass, blows and fire take them).
pub fn tree(w: &mut World, rng: &mut Rng, x: i32, ground: i32) {
    let h = 60 + rng.below(50) as i32;
    prop_fill(w, x - 2, ground - h, x + 3, ground, Mat::Wood);
    let r = 20 + rng.below(14) as i32;
    let (cx, cy) = (x, ground - h - r / 2);
    for dy in -r..=r {
        for dx in -r - 6..=r + 6 {
            let d = ((dx * dx) as f32 * 0.7 + (dy * dy) as f32).sqrt();
            let edge = r as f32 * (0.8 + 0.3 * ((super::rng::hash2(dx / 3, dy / 3, x as u32) % 100) as f32 / 100.0));
            if d < edge {
                prop_fill(w, cx + dx, cy + dy, cx + dx + 1, cy + dy + 1, Mat::Leaves);
            }
        }
    }
}

fn bench(w: &mut World, x: i32, ground: i32) {
    prop_fill(w, x, ground - 12, x + 34, ground - 9, Mat::Wood);
    prop_fill(w, x, ground - 22, x + 34, ground - 19, Mat::Wood);
    prop_fill(w, x + 2, ground - 22, x + 4, ground, Mat::PaintBlack);
    prop_fill(w, x + 30, ground - 22, x + 32, ground, Mat::PaintBlack);
}

/// A promenade with railings, beach huts on the sand, then the sea to the
/// world's edge. Returns where the road ends.
fn seafront(w: &mut World, rng: &mut Rng, x0: i32, x1: i32, ground: i32) -> i32 {
    let prom = x0 + 120;
    // The sea wall and the beach falling away under it.
    let beach_w = 220;
    for x in prom..x1 {
        let drop = if x < prom + beach_w { 30 + (x - prom) * 30 / beach_w } else { 60 };
        for y in ground - 1..ground + drop {
            if w.inside(x, y) {
                w.set(x, y, Mat::Air);
            }
        }
        for y in ground + drop..ground + drop + 30 {
            if w.inside(x, y) {
                w.set(x, y, Mat::Sand);
            }
        }
    }
    // The sea wall itself.
    for y in ground..ground + 40 {
        for x in prom..prom + 6 {
            w.set(x, y, Mat::Concrete);
        }
    }
    // The sea: from the far end of the beach, a few metres deep, to the edge.
    let sea_x = prom + beach_w - 60;
    let level = ground + 44;
    for x in sea_x..x1 {
        for y in level..ground + 90 {
            if w.inside(x, y) && w.get(x, y) == Mat::Air {
                w.set(x, y, Mat::Water);
            }
        }
    }
    // Railings along the promenade's edge.
    prop_fill(w, prom - 2, ground - 22, prom + 4, ground - 20, Mat::PaintSilver);
    for x in (prom - 100..prom).step_by(14) {
        prop_fill(w, x, ground - 22, x + 1, ground, Mat::PaintSilver);
    }
    prop_fill(w, prom - 100, ground - 22, prom, ground - 20, Mat::PaintSilver);
    // Beach huts on the sand.
    let mut x = prom + 20;
    let paints = [Mat::PaintRed, Mat::PaintBlue, Mat::PaintYellow, Mat::PaintGreen, Mat::PaintWhite];
    while x < sea_x - 30 {
        let floor = (0..200).map(|d| ground + d).find(|&y| w.get(x + 12, y) == Mat::Sand).unwrap_or(ground + 40);
        let paint = paints[rng.below(paints.len() as u32) as usize];
        prop_fill(w, x, floor - 34, x + 26, floor, paint);
        prop_fill(w, x + 9, floor - 22, x + 17, floor, Mat::Wood);
        for k in 0..8 {
            prop_fill(w, x - 2 + k, floor - 34 - k, x + 28 - k, floor - 33 - k, Mat::RoofTile);
        }
        x += 40 + rng.below(20) as i32;
    }
    prom
}

fn ground_layers(w: &mut World, ground: i32) {
    let (ww, hh) = (w.w as i32, w.h as i32);
    for x in 0..ww {
        for y in ground..hh {
            let d = y - ground;
            let m = if y >= hh - 6 {
                Mat::Bedrock
            } else if d < 5 {
                Mat::Paving
            } else if d < 9 {
                Mat::Concrete
            } else {
                Mat::Dirt
            };
            // Paving slabs: a joint every 24 cells.
            if m == Mat::Paving && (x % 24 == 0) {
                w.set_shade(x, y, m, 60);
            } else {
                w.set(x, y, m);
            }
        }
    }
    // Kerb-side tarmac strips for variety: a side road every so often.
    let mut x = 0;
    while x < ww {
        if (x / 600) % 2 == 1 {
            for y in ground..ground + 5 {
                w.set(x, y, Mat::Asphalt);
            }
        }
        x += 1;
    }
}

fn fill(w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32, m: Mat) {
    for y in y0..y1 {
        for x in x0..x1 {
            w.set(x, y, m);
        }
    }
}

fn fill_bg(w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32, b: u8) {
    for y in y0.max(0)..y1.min(w.h as i32) {
        for x in x0.max(0)..x1.min(w.w as i32) {
            let i = w.idx(x as usize, y as usize);
            w.bg[i] = b;
        }
    }
}

/// Brick with mortar courses (every 3rd row, joints every 8 staggered).
fn bricks(w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..y1 {
        for x in x0..x1 {
            let row = y.rem_euclid(3);
            let off = if (y / 3) % 2 == 0 { 0 } else { 4 };
            if row == 0 || (x + off).rem_euclid(8) == 0 {
                w.set_shade(x, y, Mat::Brick, MORTAR);
            } else {
                // Each brick its own shade.
                let s = 100 + (super::rng::hash2((x + off) / 8, y / 3, 7) % 57) as u8;
                w.set_shade(x, y, Mat::Brick, s);
            }
        }
    }
}

fn wall(w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32, m: Mat) {
    if m == Mat::Brick {
        bricks(w, x0, y0, x1, y1);
    } else {
        fill(w, x0, y0, x1, y1, m);
    }
}

/// A window in a wall: wooden frame, glass.
fn window(w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32, frame: Mat) {
    fill(w, x0, y0, x1, y1, frame);
    fill(w, x0, y0 + 2, x1, y1 - 2, Mat::Glass);
}

fn build(w: &mut World, rng: &mut Rng, x0: i32, bw: i32, storeys: i32, ground: i32, style: Style) -> Building {
    if style == Style::Warehouse {
        let mut b = build(w, rng, x0, bw, storeys, ground, Style::Office);
        b.style = Style::Warehouse;
        return b;
    }
    let x1 = x0 + bw;
    let (wall_m, slab_m, wt, slab) = match style {
        Style::Office | Style::Warehouse => (Mat::Concrete, Mat::Concrete, 8, 7),
        Style::Pub | Style::Terrace | Style::Tenement => (Mat::Brick, Mat::Wood, 9, 5),
        Style::Shop => (Mat::Brick, Mat::Concrete, 8, 6),
    };
    let top = ground - storeys * STOREY;
    // Back wall and wallpaper, per storey.
    for s in 0..storeys {
        let fy1 = ground - s * STOREY;
        let fy0 = fy1 - STOREY;
        let paper = match style {
            Style::Office => [bg::PANEL, bg::CONCRETE, bg::PANEL][rng.below(3) as usize],
            Style::Pub if s == 0 => bg::PAPER_C,
            Style::Shop if s == 0 => bg::SHOP,
            _ => [bg::PAPER_A, bg::PAPER_B, bg::PAPER_C, bg::BRICK][rng.below(4) as usize],
        };
        fill_bg(w, x0, fy0, x1, fy1, paper);
        // Windows in the back wall show the sky through them.
        let n = (bw / 90).max(1);
        for k in 0..n {
            let cx = x0 + (k * 2 + 1) * bw / (n * 2);
            let ww = if style == Style::Office { 60 } else { 28 };
            fill_bg(w, cx - ww / 2, fy0 + 18, cx + ww / 2, fy0 + 52, bg::WINDOW);
        }
        if s == 0 && matches!(style, Style::Pub | Style::Shop) {
            fill_bg(w, x0 + wt, fy1 - 8, x1 - wt, fy1, bg::TILE);
        }
    }
    // Side walls with windows (and glass shopfronts on the ground floor).
    for s in 0..storeys {
        let fy1 = ground - s * STOREY;
        let fy0 = fy1 - STOREY;
        for (a, b) in [(x0, x0 + wt), (x1 - wt, x1)] {
            wall(w, a, fy0, b, fy1, wall_m);
            let shopfront = s == 0 && matches!(style, Style::Pub | Style::Shop | Style::Office);
            if shopfront {
                // Big glass above a doorway (people walk through: the street runs
                // through the ground floors in side view).
                window(w, a, fy0 + 14, b, fy1 - 54, Mat::Wood);
                fill(w, a, fy1 - 52, b, fy1, Mat::Air);
            } else {
                window(w, a, fy0 + 20, b, fy0 + 52, if style == Style::Office { Mat::Steel } else { Mat::Wood });
                if s == 0 {
                    // A front door, open: a frame over a gap.
                    fill(w, a, fy1 - 54, b, fy1 - 52, Mat::Wood);
                    fill(w, a, fy1 - 52, b, fy1, Mat::Air);
                }
            }
        }
        // The floor of this storey (the ground floor stands on the pavement).
        if s > 0 {
            fill(w, x0, fy1 - slab, x1, fy1, slab_m);
            if slab_m == Mat::Wood {
                // Floorboards: a joint every 16.
                for x in (x0..x1).step_by(16) {
                    let i = w.idx(x as usize, (fy1 - slab) as usize);
                    w.shade[i] = 50;
                }
                fill(w, x0, fy1 - 1, x1, fy1, Mat::Plaster); // ceiling below
            }
        }
        // Offices: concrete columns.
        if style == Style::Office {
            let n = (bw / 120).max(1);
            for k in 1..=n {
                let cx = x0 + k * bw / (n + 1);
                if s > 0 || k % 2 == 1 {
                    fill(w, cx - 4, fy0, cx + 4, fy1 - if s > 0 { slab } else { 0 }, Mat::Concrete);
                    inner(w, cx - 4, fy0, cx + 4, fy1 - if s > 0 { slab } else { 0 });
                }
            }
        } else if s > 0 && bw > 200 && rng.chance(0.6) {
            // A plaster partition with a doorway.
            let px = x0 + bw / 3 + rng.below((bw / 3) as u32) as i32;
            fill(w, px, fy0 + slab, px + 4, fy1 - 52 - slab, Mat::Plaster);
            if rng.chance(0.4) {
                fill(w, px, fy1 - 52 - slab, px + 4, fy1 - slab, Mat::Plaster);
                // Door in it.
                fill(w, px, fy1 - 50 - slab, px + 4, fy1 - slab, Mat::Wood);
            }
            inner(w, px, fy0 + slab, px + 4, fy1 - slab);
        }
        let floor = fy1 - if s > 0 { slab } else { 0 };
        // Whatever furnishing adds is a prop (people walk in front of it).
        let (ax, ay, bx, by) = (x0 + wt, fy0 + slab, x1 - wt, floor);
        let before: Vec<u8> = (ay..by).flat_map(|y| (ax..bx).map(move |x| (x, y))).map(|(x, y)| w.get(x, y) as u8).collect();
        furnish(w, rng, x0 + wt + 6, x1 - wt - 6, floor, s, style);
        let mut k = 0;
        for y in ay..by {
            for x in ax..bx {
                if before[k] == 0 && w.get(x, y) != Mat::Air {
                    let i = w.idx(x as usize, y as usize);
                    w.flags[i] |= super::world::F_PROP;
                }
                k += 1;
            }
        }
    }
    // A basement under most homes, pubs and shops (and some offices).
    let deep = match style {
        Style::Office => rng.chance(0.4),
        _ => rng.chance(0.55),
    };
    if deep {
        basement(w, rng, x0, x1, wt, ground, style);
    }
    // Stairwells: each storey's stair rises from one end, alternating sides,
    // through a hole in the floor above (people climb them and drop down them).
    let floor_y = |s: i32| if s == 0 { ground } else { ground - s * STOREY - slab };
    let stair_m = if style == Style::Office { Mat::Concrete } else { Mat::Wood };
    if deep {
        stairs(w, x0 + wt, x1 - wt, ground + STOREY - 6, ground, 9, -1, stair_m);
    }
    for s in 0..storeys - 1 {
        let dir = if s % 2 == 0 { 1 } else { -1 };
        stairs(w, x0 + wt, x1 - wt, floor_y(s), floor_y(s + 1), slab, dir, stair_m);
    }
    // Roof.
    match style {
        Style::Office | Style::Shop => {
            fill(w, x0 - 2, top - 8, x1 + 2, top, Mat::Concrete);
            wall(w, x0 - 2, top - 20, x0 + 6, top - 8, wall_m);
            wall(w, x1 - 6, top - 20, x1 + 2, top - 8, wall_m);
            if style == Style::Office {
                // Plant on the roof.
                let ax = x0 + bw / 3;
                fill(w, ax, top - 34, ax + 40, top - 8, Mat::Steel);
                fill(w, ax + 4, top - 30, ax + 36, top - 12, Mat::Metal);
            }
            rooftop(w, rng, x0, x1, top - 8, style);
        }
        _ => {
            fill(w, x0 - 4, top - slab, x1 + 4, top, Mat::Wood);
            let pitch = (bw / 2).min(90);
            let mid = (x0 + x1) / 2;
            for y in 0..pitch {
                let half = (bw / 2 + 8) * (pitch - y) / pitch;
                let yy = top - slab - y;
                for x in (mid - half)..(mid + half) {
                    // Slate rows.
                    let s = if (yy % 5) == 0 { 70 } else { 100 + (super::rng::hash2(x / 6, yy / 5, 3) % 57) as u8 };
                    w.set_shade(x, yy, Mat::RoofTile, s);
                }
            }
            // A chimney stack.
            let cx = mid + bw / 4;
            let cy = top - slab - pitch * (bw / 2 + 8 - (cx - mid)) / (bw / 2 + 8);
            bricks(w, cx, cy - 34, cx + 18, cy + 6);
            fill(w, cx + 3, cy - 40, cx + 8, cy - 34, Mat::Concrete);
            fill(w, cx + 10, cy - 40, cx + 15, cy - 34, Mat::Concrete);
        }
    }
    let name = sign(w, rng, x0 + wt, x1 - wt, ground, style);
    Building { x0, x1, top, storeys, style, name }
}

/// A storey below the street: concrete walls and floor, lit by a bulb,
/// boxes and shelves; reached by stairs from the ground floor.
fn basement(w: &mut World, rng: &mut Rng, x0: i32, x1: i32, wt: i32, ground: i32, style: Style) {
    let (top, bottom) = (ground + 9, ground + STOREY);
    fill(w, x0, top, x1, bottom, Mat::Concrete);
    fill(w, x0 + wt, top, x1 - wt, bottom - 6, Mat::Air);
    fill_bg(w, x0 + wt, top, x1 - wt, bottom - 6, if style == Style::Office { bg::CONCRETE } else { bg::BRICK });
    let floor = bottom - 6;
    // Boxes, a shelf, a boiler: props.
    let (ax, ay, bx, by) = (x0 + wt, top, x1 - wt, floor);
    let before: Vec<u8> = (ay..by).flat_map(|y| (ax..bx).map(move |x| (x, y))).map(|(x, y)| w.get(x, y) as u8).collect();
    let mut x = x0 + wt + 70;
    while x < x1 - wt - 30 {
        match rng.below(3) {
            0 => {
                fill(w, x, floor - 14, x + 16, floor, Mat::Cloth);
                fill(w, x + 3, floor - 24, x + 15, floor - 14, Mat::Cloth);
            }
            1 => shelf(w, x, floor, rng),
            _ => {
                fill(w, x, floor - 34, x + 18, floor, Mat::PaintSilver);
                fill(w, x + 4, floor - 30, x + 14, floor - 26, Mat::Lamp);
            }
        }
        x += 40 + rng.below(40) as i32;
    }
    let mut k = 0;
    for y in ay..by {
        for x in ax..bx {
            if before[k] == 0 && w.get(x, y) != Mat::Air {
                let i = w.idx(x as usize, y as usize);
                w.flags[i] |= super::world::F_PROP;
            }
            k += 1;
        }
    }
}

/// A flight of steps from `low` (a floor's top) up to `high` (the next floor's
/// top), starting at one end of the room and rising toward the other; the
/// floor slab above (`slab` thick) is cut where heads would hit it. Steps are
/// 4 cells high, so people walk up them.
/// Mark what's solid in a box as inside the building (`F_INNER`).
fn inner(w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..y1 {
        for x in x0..x1 {
            if w.inside(x, y) && w.get(x, y) != Mat::Air {
                let i = w.idx(x as usize, y as usize);
                w.flags[i] |= super::world::F_INNER;
            }
        }
    }
}

fn stairs(w: &mut World, ax: i32, bx: i32, low: i32, high: i32, slab: i32, dir: i32, m: Mat) {
    let rise = low - high;
    if rise <= 8 {
        return;
    }
    let n = (rise + 3) / 4;
    let run = 6;
    let len = n * run;
    if len + 40 > bx - ax {
        return;
    }
    let start = if dir > 0 { ax + 24 } else { bx - 24 };
    let at = |k: i32| if dir > 0 { start + k * run } else { start - (k + 1) * run };
    // Clear the way (furniture in it goes).
    for k in 0..n {
        let x = at(k);
        let top = low - (k + 1) * rise / n;
        for y in (high + slab).min(top - 48)..top {
            for xx in x..x + run {
                if w.inside(xx, y) && w.get(xx, y) != Mat::Air && w.is_prop(xx, y) {
                    w.set(xx, y, Mat::Air);
                    let i = w.idx(xx as usize, y as usize);
                    w.flags[i] = 0;
                }
            }
        }
    }
    for k in 0..n {
        let x = at(k);
        let top = low - (k + 1) * rise / n;
        for y in top..(top + 5).min(low) {
            for xx in x..x + run {
                w.set(xx, y, m);
                let i = w.idx(xx as usize, y as usize);
                w.flags[i] |= super::world::F_INNER;
            }
        }
    }
    // The hole in the floor above, where a head would meet it.
    // Heads (46 cells) meet the slab's underside once the steps have risen
    // past rise - slab - 48: cut it from there on.
    let clear_from = ((rise - slab - 48) as f32 / (rise as f32 / len as f32)).max(0.0) as i32;
    let (h0, h1) = if dir > 0 { (start + clear_from - 4, start + len + 4) } else { (start - len - 4, start - clear_from + 4) };
    for y in high..high + slab {
        for x in h0.max(ax)..h1.min(bx) {
            w.set(x, y, Mat::Air);
            let i = w.idx(x as usize, y as usize);
            w.flags[i] = 0;
        }
    }
    // A handrail over the open edge upstairs (a prop: people pass it).
    let rail_x = if dir > 0 { h0.max(ax) } else { h1.min(bx) - 2 };
    for y in high - 22..high {
        if w.inside(rail_x, y) && w.get(rail_x, y) == Mat::Air {
            w.set(rail_x, y, Mat::Wood);
            let i = w.idx(rail_x as usize, y as usize);
            w.flags[i] |= super::world::F_PROP;
        }
    }
}

/// Flat roofs: a water tank on legs, air conditioners, an aerial, and on some
/// offices a billboard with a neon slogan (made up).
fn rooftop(w: &mut World, rng: &mut Rng, x0: i32, x1: i32, roof: i32, style: Style) {
    let bw = x1 - x0;
    let tx = x0 + 14 + rng.below((bw / 4).max(1) as u32) as i32;
    prop_fill(w, tx, roof - 14, tx + 2, roof, Mat::Steel);
    prop_fill(w, tx + 26, roof - 14, tx + 28, roof, Mat::Steel);
    prop_fill(w, tx - 2, roof - 42, tx + 30, roof - 14, Mat::Wood);
    for y in (roof - 40..roof - 14).step_by(7) {
        prop_fill(w, tx - 2, y, tx + 30, y + 1, Mat::PaintBlack);
    }
    let ac = x1 - 40 - rng.below((bw / 3).max(1) as u32) as i32;
    for k in 0..2 {
        prop_fill(w, ac + k * 18, roof - 11, ac + k * 18 + 14, roof, Mat::PaintSilver);
        prop_fill(w, ac + k * 18 + 3, roof - 8, ac + k * 18 + 11, roof - 3, Mat::Metal);
    }
    let ant = x0 + bw * 2 / 3;
    prop_fill(w, ant, roof - 60, ant + 1, roof, Mat::Steel);
    prop_fill(w, ant - 8, roof - 52, ant + 9, roof - 51, Mat::Steel);
    prop_fill(w, ant - 5, roof - 44, ant + 6, roof - 43, Mat::Steel);
    if style == Style::Office && rng.chance(0.5) {
        const ADS: &[&str] = &["TRUST THE SKY", "BUY GOLD NOW", "VOTE NOBODY", "PEYLEOF GAZETTE", "SLEEP IS A LIE", "WE SEE YOU"];
        let ad = ADS[rng.below(ADS.len() as u32) as usize];
        let tw = text_width(ad, 2);
        let bx0 = x0 + bw / 2 - tw / 2 - 8;
        let (by0, by1) = (roof - 70, roof - 50);
        prop_fill(w, bx0, by0, bx0 + tw + 16, by1, Mat::PaintBlack);
        prop_fill(w, bx0 + 6, by1, bx0 + 8, roof, Mat::Steel);
        prop_fill(w, bx0 + tw + 8, by1, bx0 + tw + 10, roof, Mat::Steel);
        letters(w, ad, bx0 + 8, by0 + 5, 2, Mat::Neon);
    }
}

/// Furniture on a floor between x0 and x1 standing on `floor`.
fn furnish(w: &mut World, rng: &mut Rng, x0: i32, x1: i32, floor: i32, s: i32, style: Style) {
    let mut x = x0 + rng.below(20) as i32;
    if s == 0 && style == Style::Pub {
        // The bar: a counter with pumps, shelves of bottles behind.
        let bx = x0 + (x1 - x0) / 2;
        fill(w, bx, floor - 24, bx + 90, floor, Mat::Wood);
        fill(w, bx - 2, floor - 26, bx + 92, floor - 24, Mat::Wood);
        for k in 0..3 {
            fill(w, bx + 20 + k * 12, floor - 36, bx + 22 + k * 12, floor - 26, Mat::Steel);
        }
        for k in 0..2 {
            let sy = floor - 46 - k * 14;
            fill(w, bx + 100, sy, bx + 150, sy + 2, Mat::Wood);
            let mut gx = bx + 102;
            while gx < bx + 148 {
                fill(w, gx, sy - 8, gx + 3, sy, Mat::Glass);
                gx += 6;
            }
        }
        table(w, x0 + 20, floor, 34);
        table(w, x0 + 70, floor, 34);
        return;
    }
    if s == 0 && style == Style::Shop {
        // A counter and shelves.
        fill(w, x1 - 70, floor - 22, x1 - 10, floor, Mat::Wood);
        fill(w, x1 - 50, floor - 30, x1 - 34, floor - 22, Mat::Steel);
        let mut sx = x0 + 10;
        while sx < x1 - 100 {
            shelf(w, sx, floor, rng);
            sx += 46;
        }
        return;
    }
    while x < x1 - 40 {
        let pick = rng.below(6);
        let used = match (style, pick) {
            (Style::Office, 0..=2) => desk(w, x, floor),
            (Style::Office, _) => {
                fill(w, x, floor - 40, x + 16, floor, Mat::Steel); // filing cabinet
                for k in 1..4 {
                    let i = w.idx((x + 1) as usize, (floor - k * 10) as usize);
                    let _ = i;
                    fill(w, x + 2, floor - k * 10, x + 14, floor - k * 10 + 1, Mat::Metal);
                }
                22
            }
            (_, 0) => table(w, x, floor, 30),
            (_, 1) => sofa(w, x, floor, rng),
            (_, 2) => {
                shelf(w, x, floor, rng);
                40
            }
            (_, 3) => bed(w, x, floor, rng),
            (_, 4) => {
                // A TV on a cabinet.
                fill(w, x, floor - 16, x + 30, floor, Mat::Wood);
                fill(w, x + 3, floor - 36, x + 27, floor - 17, Mat::Steel);
                fill(w, x + 5, floor - 34, x + 25, floor - 19, Mat::Glass);
                36
            }
            _ => 20,
        };
        x += used + 10 + rng.below(30) as i32;
    }
}

fn table(w: &mut World, x: i32, floor: i32, len: i32) -> i32 {
    fill(w, x, floor - 20, x + len, floor - 17, Mat::Wood);
    fill(w, x + 2, floor - 17, x + 4, floor, Mat::Wood);
    fill(w, x + len - 4, floor - 17, x + len - 2, floor, Mat::Wood);
    len
}

fn desk(w: &mut World, x: i32, floor: i32) -> i32 {
    table(w, x, floor, 40);
    // Monitor.
    fill(w, x + 14, floor - 32, x + 30, floor - 21, Mat::Steel);
    fill(w, x + 21, floor - 21, x + 23, floor - 20, Mat::Steel);
    // Chair.
    fill(w, x + 44, floor - 14, x + 54, floor - 12, Mat::Cloth);
    fill(w, x + 52, floor - 28, x + 54, floor - 12, Mat::Cloth);
    fill(w, x + 48, floor - 12, x + 50, floor, Mat::Steel);
    56
}

fn sofa(w: &mut World, x: i32, floor: i32, rng: &mut Rng) -> i32 {
    let s = 100 + rng.below(57) as u8;
    for (a, b, c, d) in [(x, floor - 12, x + 44, floor - 3), (x, floor - 24, x + 5, floor - 3), (x + 39, floor - 24, x + 44, floor - 3), (x + 5, floor - 26, x + 39, floor - 12)] {
        for yy in b..d {
            for xx in a..c {
                w.set_shade(xx, yy, Mat::Cloth, s);
            }
        }
    }
    fill(w, x + 2, floor - 3, x + 5, floor, Mat::Wood);
    fill(w, x + 39, floor - 3, x + 42, floor, Mat::Wood);
    44
}

fn bed(w: &mut World, x: i32, floor: i32, rng: &mut Rng) -> i32 {
    fill(w, x, floor - 12, x + 50, floor, Mat::Wood);
    fill(w, x, floor - 26, x + 4, floor - 12, Mat::Wood);
    let s = 100 + rng.below(57) as u8;
    for yy in floor - 17..floor - 12 {
        for xx in x + 4..x + 50 {
            w.set_shade(xx, yy, Mat::Cloth, s);
        }
    }
    50
}

fn shelf(w: &mut World, x: i32, floor: i32, rng: &mut Rng) {
    fill(w, x, floor - 50, x + 2, floor, Mat::Wood);
    fill(w, x + 30, floor - 50, x + 32, floor, Mat::Wood);
    for k in 0..4 {
        let sy = floor - 2 - k * 13;
        fill(w, x, sy, x + 32, sy + 2, Mat::Wood);
        // Things on it: books (cloth), jars (glass).
        let mut bx = x + 3;
        while bx < x + 28 {
            let hgt = 5 + rng.below(6) as i32;
            let m = if rng.chance(0.3) { Mat::Glass } else { Mat::Cloth };
            let s = 100 + rng.below(57) as u8;
            for yy in sy - hgt..sy {
                for xx in bx..bx + 2 {
                    w.set_shade(xx, yy, m, s);
                }
            }
            bx += 3;
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_whole_town_has_districts_and_landmarks_to_steer_by() {
        for seed in [1u64, 2, 3] {
            let (w, st) = street(seed, crate::sim::persist::TOWN_W, 900);
            assert!(st.zones.len() >= 7, "seed {seed}: a district every ~100 m ({})", st.zones.len());
            assert!(st.zones.windows(2).all(|z| z[0].kind != z[1].kind), "seed {seed}: never the same district twice running");
            let kinds: std::collections::HashSet<_> = st.zones.iter().map(|z| z.kind.name()).collect();
            assert!(kinds.len() >= 4, "seed {seed}: at least four kinds of district ({kinds:?})");
            assert!(st.landmarks.len() >= 6, "seed {seed}: landmarks ({})", st.landmarks.len());
            let names: std::collections::HashSet<_> = st.landmarks.iter().map(|m| m.name).collect();
            assert!(names.len() >= 3, "seed {seed}: varied landmarks ({names:?})");
            assert!(st.landmarks.windows(2).all(|m| m[0].name != m[1].name), "seed {seed}: never the same landmark twice running");
            for m in &st.landmarks {
                // Standing on the street: solid at its foot.
                assert!((-60..60).any(|dx| w.get(m.x + dx, st.ground - 2).kind() == crate::sim::material::Kind::Solid), "{} stands on the street", m.name);
            }
            // Spaced through the town, none far from the next.
            let gaps: Vec<i32> = st.landmarks.windows(2).map(|m| m[1].x - m[0].x).collect();
            assert!(gaps.iter().all(|&g| g < 5200), "seed {seed}: gaps {gaps:?}");
        }
    }
    use super::*;

    #[test]
    fn lamps_stand_in_the_gaps_and_shops_have_names() {
        let (w, st) = street(4, 3200, 900);
        let lamps = w.count(Mat::Lamp);
        assert!(lamps >= 60, "a few lamp heads ({lamps} cells)");
        // Every lamp head is furniture and stands clear of the buildings.
        for y in 0..w.h as i32 {
            for x in 0..w.w as i32 {
                // Lamp heads (pub letters and basement bulbs use the same stuff).
                if w.get(x, y) == Mat::Lamp && y > st.ground - 115 && y < st.ground - 100 {
                    assert!(w.is_prop(x, y));
                    assert!(!st.buildings.iter().any(|b| x >= b.x0 && x < b.x1), "lamp inside a building at {x}");
                }
            }
        }
        let named = st.buildings.iter().filter(|b| b.name.is_some()).count();
        let shops = st.buildings.iter().filter(|b| matches!(b.style, Style::Shop | Style::Pub)).count();
        assert_eq!(named, shops, "every shop and pub has a sign");
        assert!(w.count(Mat::Neon) + w.count(Mat::Lamp) > lamps, "letters were drawn");
    }

    #[test]
    fn streets_vary_by_district_and_the_sea_is_only_at_the_far_end() {
        let mut seen = std::collections::HashSet::new();
        for seed in 1..40 {
            let mut rng = Rng::new(seed ^ 0x5717_EE7);
            let zones = plan(&mut rng, 3200);
            assert_ne!(zones[0].kind, District::Seafront);
            assert_ne!(zones[0].kind, District::Park, "you start in town");
            for (i, z) in zones.iter().enumerate() {
                seen.insert(z.kind as u8);
                if z.kind == District::Seafront {
                    assert_eq!(i + 1, zones.len(), "the sea is at the end");
                }
                assert!(z.x1 > z.x0);
            }
            assert_eq!(zones.last().unwrap().x1, 3200);
        }
        assert_eq!(seen.len(), 5, "every kind of district turns up");
    }

    #[test]
    fn a_seafront_ends_the_road_and_has_the_sea() {
        let found = (1..40).find_map(|seed| {
            let (w, st) = street(seed, 3200, 900);
            (st.land_end < 3200).then_some((w, st))
        });
        let (w, st) = found.expect("a seed with a seafront");
        assert!(w.count(Mat::Water) > 2000, "the sea");
        assert!(st.buildings.iter().all(|b| b.x1 <= st.land_end), "nothing built on the beach");
    }

    #[test]
    fn people_climb_the_stairs_to_the_next_floor() {
        let mut g = crate::sim::game::Game::new(2, 3200, 900);
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        let b = g.street.buildings.iter().find(|b| b.storeys >= 2 && b.style != Style::Office).expect("a house").clone();
        let ground = g.street.ground;
        g.people.list.clear();
        g.player = crate::sim::player::Player::new(b.x0 as f32 - 80.0, ground as f32 - 0.01);
        // Someone on the ground floor, walking toward the stairs (they rise from the left).
        let id = g.people.spawn(b.x0 as f32 + 28.0, ground as f32 - 0.01);
        let p = g.people.list.iter_mut().find(|p| p.id == id).unwrap();
        p.facing = 1.0;
        let mut best = ground as f32;
        for _ in 0..60 * 40 {
            g.step(&crate::sim::player::Input::default());
            if let Some(p) = g.people.get(id) {
                best = best.min(p.y);
            }
        }
        assert!(best < (ground - STOREY + 10) as f32, "reached the floor above: best y {best} vs ground {ground}");
    }

    #[test]
    fn you_walk_past_a_lamp_post() {
        let mut g = crate::sim::game::Game::new(4, 3200, 900);
        let ground = g.street.ground;
        // The first lamp post.
        let x = (0..3200).find(|&x| g.world.get(x, ground - 50) == Mat::Steel && g.world.is_prop(x, ground - 50)).expect("a post");
        g.player = crate::sim::player::Player::new(x as f32 - 40.0, ground as f32 - 0.01);
        let inp = crate::sim::player::Input { move_x: 1.0, ..Default::default() };
        for _ in 0..120 {
            g.step(&inp);
        }
        assert!(g.player.x > x as f32 + 20.0, "walked past it: {} vs post at {x}", g.player.x);
    }

    #[test]
    fn same_seed_same_street() {
        let (a, sa) = street(9, 1600, 600);
        let (b, sb) = street(9, 1600, 600);
        assert_eq!(a.mat, b.mat);
        assert_eq!(sa.buildings.len(), sb.buildings.len());
        assert!(sa.buildings.len() >= 3, "a few buildings ({})", sa.buildings.len());
    }

    #[test]
    fn a_street_stands_still() {
        // Nothing in a fresh street should fall: no floating loose material.
        let (mut w, _) = street(3, 1600, 600);
        let before = w.mat.clone();
        for _ in 0..60 {
            w.step();
        }
        let moved = w.mat.iter().zip(before.iter()).filter(|(a, b)| a != b).count();
        assert_eq!(moved, 0, "{moved} cells moved");
    }
}

/// Made-up names (parody, nothing real) for the signs.
const SHOP_NAMES: &[&str] = &[
    "THE CODFATHER", "BATTER DAYS", "OH MY COD!", "KEBAB KINGDOM", "ABRA KEBABRA", "WOK THIS WAY",
    "GOLDEN DRAGON", "NAAN STOP", "KORMA CHAMELEON", "GREASY SPOON", "CURL UP & DYE", "BARBER STREISAND",
    "SPIN CITY", "BUN INTENDED", "KWIK STOP", "SPARE CHANGE", "CLOUD NINE VAPES", "PATTY WAGON",
    "BUBBLE TROUBLE", "PIZZA HURT", "BIG SLICE", "CASH 4 GOLD", "HAIR TODAY", "SOCK EXCHANGE",
];
const PUB_NAMES: &[&str] = &[
    "THE SWIMMING NUT", "THE HORSEPOWER", "THE MATES MATE", "THE GOTH & BADDIE", "THE RUM SHACK",
    "THE CROOKED HOOK", "THE LAME DUCK", "THE DROWNED RAT",
];

/// A 3x5 pixel font: each glyph is five rows of three bits (high bit left).
pub fn glyph(c: char) -> [u8; 5] {
    match c {
        'A' => [2, 5, 7, 5, 5], 'B' => [6, 5, 6, 5, 6], 'C' => [3, 4, 4, 4, 3], 'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7], 'F' => [7, 4, 6, 4, 4], 'G' => [3, 4, 5, 5, 3], 'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7], 'J' => [1, 1, 1, 5, 2], 'K' => [5, 5, 6, 5, 5], 'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5], 'N' => [6, 5, 5, 5, 5], 'O' => [2, 5, 5, 5, 2], 'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 6, 3], 'R' => [6, 5, 6, 5, 5], 'S' => [3, 4, 2, 1, 6], 'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7], 'V' => [5, 5, 5, 5, 2], 'W' => [5, 5, 7, 7, 5], 'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2], 'Z' => [7, 1, 2, 4, 7], '0' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 2, 4, 7], '3' => [6, 1, 2, 1, 6], '4' => [5, 5, 7, 1, 1], '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 7, 5, 7], '7' => [7, 1, 2, 2, 2], '8' => [7, 5, 7, 5, 7], '9' => [7, 5, 7, 1, 6],
        '&' => [2, 5, 2, 5, 3], '!' => [2, 2, 2, 0, 2], '\'' => [2, 2, 0, 0, 0], '.' => [0, 0, 0, 0, 2],
        _ => [0; 5],
    }
}

/// Text in neon (`m`) at (x, y), each font pixel `k` cells square. Returns the width.
pub fn letters(w: &mut World, text: &str, x: i32, y: i32, k: i32, m: Mat) -> i32 {
    let mut cx = x;
    for c in text.chars() {
        let g = glyph(c);
        for (row, bits) in g.iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) != 0 {
                    for dy in 0..k {
                        for dx in 0..k {
                            let (px, py) = (cx + col * k + dx, y + row as i32 * k + dy);
                            if w.inside(px, py) {
                                w.set_shade(px, py, m, 128);
                                let i = w.idx(px as usize, py as usize);
                                w.flags[i] |= super::world::F_PROP;
                            }
                        }
                    }
                }
            }
        }
        cx += 4 * k;
    }
    cx - x
}

pub fn text_width(text: &str, k: i32) -> i32 {
    text.chars().count() as i32 * 4 * k - k
}

/// A shop's or pub's fascia: a painted board along the top of the ground
/// floor with its name in neon (pubs in warm white). It stands in front, like
/// furniture: people pass it, blows break it.
fn sign(w: &mut World, rng: &mut Rng, x0: i32, x1: i32, ground: i32, style: Style) -> Option<String> {
    let names = match style {
        Style::Shop => SHOP_NAMES,
        Style::Pub => PUB_NAMES,
        _ => return None,
    };
    let name = names[rng.below(names.len() as u32) as usize];
    let y0 = ground - STOREY + 1;
    let h = 14;
    let board = if style == Style::Pub { Mat::PaintGreen } else { [Mat::PaintBlack, Mat::PaintBlue, Mat::PaintRed][rng.below(3) as usize] };
    for y in y0..y0 + h {
        for x in x0..x1 {
            if w.get(x, y) == Mat::Air {
                w.set_shade(x, y, board, if y == y0 || y == y0 + h - 1 { 90 } else { 128 });
                let i = w.idx(x as usize, y as usize);
                w.flags[i] |= super::world::F_PROP;
            }
        }
    }
    let k = if text_width(name, 2) <= x1 - x0 - 8 { 2 } else { 1 };
    let tw = text_width(name, k);
    let m = if style == Style::Pub { Mat::Lamp } else { Mat::Neon };
    letters(w, name, (x0 + x1) / 2 - tw / 2, y0 + (h - 5 * k) / 2, k, m);
    Some(name.to_string())
}

/// Street lamps in the gaps between buildings and along open pavement: a
/// steel post, an arm, a lamp head. All furniture (people pass), all breakable.
fn lamps(w: &mut World, buildings: &[Building], ground: i32, land_end: i32) {
    let mut spots = Vec::new();
    let mut prev = 0;
    for b in buildings.iter().chain(std::iter::once(&Building { x0: land_end, x1: land_end, top: 0, storeys: 0, style: Style::Shop, name: None })) {
        let gap = b.x0 - prev;
        if gap >= 40 {
            let n = (gap / 320).max(1);
            for k in 0..n {
                spots.push(prev + (k * 2 + 1) * gap / (n * 2));
            }
        }
        prev = b.x1;
    }
    for x in spots {
        // Only on paving or grass at street level (not the beach or the sea).
        // The start (x 80) stays open pavement.
        if x < 200 || x > land_end - 10 || !matches!(w.get(x, ground), Mat::Paving | Mat::Asphalt | Mat::Grass | Mat::Concrete) {
            continue;
        }
        let top = ground - 112;
        let put = |w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32, m: Mat| {
            for y in y0..y1 {
                for xx in x0..x1 {
                    w.set(xx, y, m);
                    let i = w.idx(xx as usize, y as usize);
                    w.flags[i] |= super::world::F_PROP;
                }
            }
        };
        put(w, x - 1, top, x + 2, ground, Mat::Steel);
        put(w, x - 2, ground - 6, x + 3, ground, Mat::Steel);
        put(w, x - 1, top, x + 14, top + 2, Mat::Steel);
        put(w, x + 6, top + 2, x + 16, top + 5, Mat::Lamp);
    }
}
