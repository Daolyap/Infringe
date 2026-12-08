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
    /// Where the player starts (cells).
    pub start: (f32, f32),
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
}

pub fn street(seed: u64, w: usize, h: usize) -> (World, Street) {
    let mut world = World::new(w, h, seed);
    let mut rng = Rng::new(seed ^ 0x5717_EE7);
    let ground = h as i32 - 150;
    ground_layers(&mut world, ground);
    let mut buildings = Vec::new();
    let mut x = 160;
    let styles = [Style::Terrace, Style::Office, Style::Pub, Style::Tenement, Style::Shop, Style::Terrace, Style::Office];
    let mut k = rng.below(styles.len() as u32) as usize;
    while x < w as i32 - 300 {
        let style = styles[k % styles.len()];
        k += 1 + rng.below(2) as usize;
        let (bw, storeys) = match style {
            Style::Terrace => (220 + rng.below(60) as i32, 2 + rng.below(2) as i32),
            Style::Office => (300 + rng.below(100) as i32, 4 + rng.below(3) as i32),
            Style::Pub => (260 + rng.below(40) as i32, 2),
            Style::Tenement => (260 + rng.below(60) as i32, 3 + rng.below(2) as i32),
            Style::Shop => (200 + rng.below(40) as i32, 1 + rng.below(2) as i32),
        };
        if x + bw > w as i32 - 160 {
            break;
        }
        let b = build(&mut world, &mut rng, x, bw, storeys, ground, style);
        buildings.push(b);
        x += bw + 50 + rng.below(140) as i32;
    }
    lamps(&mut world, &buildings, ground);
    world.wake_rect(0, 0, w as i32, h as i32);
    let start = (80.0, ground as f32 - 1.0);
    (world, Street { ground, buildings, start })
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
    let x1 = x0 + bw;
    let (wall_m, slab_m, wt, slab) = match style {
        Style::Office => (Mat::Concrete, Mat::Concrete, 8, 7),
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
    use super::*;

    #[test]
    fn lamps_stand_in_the_gaps_and_shops_have_names() {
        let (w, st) = street(4, 3200, 900);
        let lamps = w.count(Mat::Lamp);
        assert!(lamps >= 60, "a few lamp heads ({lamps} cells)");
        // Every lamp head is furniture and stands clear of the buildings.
        for y in 0..w.h as i32 {
            for x in 0..w.w as i32 {
                if w.get(x, y) == Mat::Lamp {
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
fn glyph(c: char) -> [u8; 5] {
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
fn lamps(w: &mut World, buildings: &[Building], ground: i32) {
    let mut spots = Vec::new();
    let mut prev = 0;
    for b in buildings.iter().chain(std::iter::once(&Building { x0: w.w as i32, x1: w.w as i32, top: 0, storeys: 0, style: Style::Shop, name: None })) {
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
        if x < 30 || x > w.w as i32 - 30 {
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
