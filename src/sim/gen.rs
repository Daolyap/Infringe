//! Peyleofshire: a long side-on street per district. Buildings are cutaways (end walls, floors,
//! partitions, furniture, a back wall per room); their fronts are drawn by the renderer from
//! the `Building` record until you get close or blow a hole in them.

use super::mat::*;
use super::world::{Building, World, F_LIT};
use crate::rng::{hash2, Rng};
use macroquad::math::{vec2, Vec2};

pub const WORLD_H: i32 = 512;
pub const GROUND_Y: i32 = 448;
pub const STOREY: i32 = 46;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum District {
    High,
    Estate,
    Docks,
    Seafront,
    Civic,
    /// Industrial: warehouses, works and the gasholder.
    Works,
    /// Greater Peyle: twice as long, running high street, estate, the centre and the docks.
    Sprawl,
    /// Tranquillity Relay: DECON's lunar base. Low gravity, no traffic, black sky.
    Moon,
    /// The Halo: DECON's platform in orbit. One long pressurised deck; break the hull and it vents.
    Orbit,
    /// Peyle Moor: open country (`maps/moor.rs`).
    Moor,
    /// The motorway: a raised road over the town (`maps/motorway.rs`).
    Motorway,
    /// The Underground: stations and tunnels (`maps/metro.rs`).
    Metro,
    /// HMP Dreadnought: a prison (`maps/prison.rs`).
    Prison,
}

impl District {
    pub const ALL: [District; 13] = [District::High, District::Estate, District::Docks, District::Seafront, District::Civic, District::Works, District::Sprawl, District::Moor, District::Motorway, District::Metro, District::Prison, District::Moon, District::Orbit];
    pub fn id(self) -> &'static str {
        match self {
            District::High => "high",
            District::Estate => "estate",
            District::Docks => "docks",
            District::Seafront => "seafront",
            District::Civic => "civic",
            District::Works => "works",
            District::Sprawl => "sprawl",
            District::Moon => "moon",
            District::Orbit => "orbit",
            District::Moor => "moor",
            District::Motorway => "motorway",
            District::Metro => "metro",
            District::Prison => "prison",
        }
    }
    /// Map width in cells.
    pub fn width(self) -> i32 {
        match self {
            District::Sprawl => 15360,
            District::Moon => 6400,
            District::Orbit => 5120,
            District::Prison => 6144,
            _ => 7680,
        }
    }
    pub fn grav(self) -> f32 {
        if self == District::Moon { 0.3 } else { 1.0 }
    }
    pub fn off_world(self) -> bool {
        matches!(self, District::Moon | District::Orbit)
    }
    pub fn name(self) -> &'static str {
        match self {
            District::Works => "Peyle Gasworks",
            District::Sprawl => "Greater Peyle",
            District::Moon => "Tranquillity Relay (Moon)",
            District::Orbit => "The Halo (orbit)",
            District::Moor => "Peyle Moor",
            District::Motorway => "The Peyle Orbital",
            District::Metro => "The Peyle Underground",
            District::Prison => "HMP Dreadnought",
            District::High => "Notting Hell High Street",
            District::Estate => "St Ragnar's Estate",
            District::Docks => "Peyle Docks",
            District::Seafront => "The Front",
            District::Civic => "Canary Dwarf",
        }
    }
    pub fn from_str(s: &str) -> District {
        match s {
            "estate" => District::Estate,
            "docks" => District::Docks,
            "seafront" => District::Seafront,
            "civic" => District::Civic,
            "works" => District::Works,
            "sprawl" => District::Sprawl,
            "moon" => District::Moon,
            "orbit" => District::Orbit,
            "moor" => District::Moor,
            "motorway" => District::Motorway,
            "metro" => District::Metro,
            "prison" => District::Prison,
            _ => District::High,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Terrace = 0,
    Shop = 1,
    Office = 2,
    Tower = 3,
    Warehouse = 4,
    Church = 5,
    Pub = 6,
    Dep = 7,
    /// A pressurised lunar module.
    Module = 8,
}

impl Style {
    pub fn from_u8(v: u8) -> Style {
        match v {
            0 => Style::Terrace,
            1 => Style::Shop,
            2 => Style::Office,
            3 => Style::Tower,
            4 => Style::Warehouse,
            5 => Style::Church,
            6 => Style::Pub,
            8 => Style::Module,
            _ => Style::Dep,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Spawn {
    pub x: f32,
    pub y: f32,
    pub xmin: f32,
    pub xmax: f32,
    pub indoors: bool,
    pub believer: bool,
}

pub struct Town {
    pub world: World,
    pub spawns: Vec<Spawn>,
    pub lamps: Vec<Vec2>,
    pub player_spawn: Vec2,
    pub district: District,
    pub landmarks: Vec<(f32, String)>,
    /// x ranges of the road (where cars drive).
    pub road: (f32, f32),
}

const SHOP_NAMES: &[&str] = &[
    "BAKEWELL'S", "POUND PLANET", "KEBAB KINGDOM", "LUCKY STRIKE BETS", "PHONES 4 THEM", "VAPOUR TRAIL",
    "NAILS BY DESTINEE", "CASH 4 GOLDISH", "PEYLE BUILDING SOC.", "CHIPPY McCHIPFACE", "DISCOUNT TEETH",
    "TANNING HELL", "OFFIE OFFIE OFFIE", "THE LAUNDERETTE", "WIG EMPORIUM", "PAWN STARS-ISH",
];
const PUB_NAMES: &[&str] = &["THE DROWNED CROWN", "THE KING'S HEAD (ONLY)", "THE SPIT & SAWDUST", "THE FALLING STAR"];

fn brick_shade(x: i32, y: i32, seed: u32) -> u8 {
    // Mortar every 4 rows; joints every 8 cells, offset per course.
    let course = y.div_euclid(4);
    let off = if course % 2 == 0 { 0 } else { 4 };
    if y.rem_euclid(4) == 0 || (x + off).rem_euclid(8) == 0 {
        60
    } else {
        110 + (hash2(x.div_euclid(8), course, seed) % 40) as u8
    }
}

pub(crate) struct Gen<'a> {
    pub(crate) w: &'a mut World,
    pub(crate) rng: Rng,
    pub(crate) spawns: Vec<Spawn>,
    pub(crate) lamps: Vec<Vec2>,
    pub(crate) landmarks: Vec<(f32, String)>,
    pub(crate) night_lit: f32,
}

impl<'a> Gen<'a> {
    pub(crate) fn new(w: &'a mut World, seed: u64, hour: f32) -> Gen<'a> {
        let night = !(6.5..19.5).contains(&hour);
        Gen { w, rng: Rng::new(seed ^ 0xC17E), spawns: Vec::new(), lamps: Vec::new(), landmarks: Vec::new(), night_lit: if night { 0.6 } else { 0.25 } }
    }

    /// What it laid out besides the cells: (people, lamps, landmarks).
    pub(crate) fn finish(self) -> (Vec<Spawn>, Vec<Vec2>, Vec<(f32, String)>) {
        (self.spawns, self.lamps, self.landmarks)
    }

    pub(crate) fn put(&mut self, x: i32, y: i32, m: u8) {
        if self.w.inb(x, y) {
            let i = self.w.idx(x, y);
            self.w.mat[i] = m;
            self.w.shade[i] = 100 + (hash2(x, y, m as u32 * 77) % 57) as u8;
        }
    }
    pub(crate) fn put_s(&mut self, x: i32, y: i32, m: u8, s: u8) {
        if self.w.inb(x, y) {
            let i = self.w.idx(x, y);
            self.w.mat[i] = m;
            self.w.shade[i] = s;
        }
    }
    pub(crate) fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, m: u8) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.put(x, y, m);
            }
        }
    }
    pub(crate) fn wall(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, m: u8, seed: u32) {
        for y in y0..y1 {
            for x in x0..x1 {
                match m {
                    BRICK => {
                        let s = brick_shade(x, y, seed);
                        self.put_s(x, y, BRICK, s);
                    }
                    STONE => {
                        let s = if y.rem_euclid(10) == 0 || (x + (y / 10) * 7).rem_euclid(14) == 0 { 70 } else { 112 + (hash2(x / 14, y / 10, seed) % 30) as u8 };
                        self.put_s(x, y, STONE, s);
                    }
                    SHEET => {
                        let s = if x.rem_euclid(4) < 2 { 100 } else { 140 };
                        self.put_s(x, y, SHEET, s);
                    }
                    _ => self.put(x, y, m),
                }
            }
        }
    }
    pub(crate) fn bg_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, b: u8, lit: bool) {
        for y in y0.max(0)..y1.min(self.w.h) {
            for x in x0.max(0)..x1.min(self.w.w) {
                let i = self.w.idx(x, y);
                self.w.bg[i] = b;
                if lit {
                    self.w.flags[i] |= F_LIT;
                }
            }
        }
    }

    pub(crate) fn ground(&mut self, x0: i32, x1: i32, surface: u8) {
        let g = self.w.ground_y;
        let h = self.w.h;
        for x in x0..x1 {
            for y in g..h {
                let m = if y >= h - 4 {
                    BEDROCK
                } else if y < g + 4 {
                    surface
                } else {
                    DIRT
                };
                self.put(x, y, m);
                if y >= g + 4 {
                    let i = self.w.idx(x, y);
                    self.w.bg[i] = 16;
                }
            }
        }
    }

    pub(crate) fn lamp(&mut self, x: i32) {
        let g = self.w.ground_y;
        self.rect(x, g - 64, x + 2, g, POST);
        self.rect(x - 6, g - 64, x + 2, g - 62, POST);
        self.rect(x - 8, g - 62, x - 3, g - 60, LAMP);
        self.lamps.push(vec2(x as f32 - 5.0, g as f32 - 58.0));
    }

    pub(crate) fn tree(&mut self, x: i32) {
        let g = self.w.ground_y;
        let h = self.rng.int(40, 70);
        let r = self.rng.int(14, 22);
        self.rect(x - 2, g - h, x + 2, g, TRUNK);
        let cy = g - h - r / 2;
        for dy in -r..=r {
            for dx in -r - 4..=r + 4 {
                let d = (dx * dx) as f32 / ((r + 4) * (r + 4)) as f32 + (dy * dy) as f32 / (r * r) as f32;
                // Lopped by the council at head height: in your coat you can't walk through leaves.
                if d < 1.0 && cy + dy < g - 41 && hash2(x + dx, cy + dy, 5) % 7 != 0 {
                    self.put(x + dx, cy + dy, FOLIAGE);
                }
            }
        }
    }

    pub(crate) fn bench(&mut self, x: i32) {
        let g = self.w.ground_y;
        self.rect(x, g - 8, x + 18, g - 6, PROP);
        self.rect(x, g - 14, x + 2, g - 6, PROP);
        self.rect(x + 1, g - 6, x + 2, g, POST);
        self.rect(x + 16, g - 6, x + 17, g, POST);
    }

    pub(crate) fn bin(&mut self, x: i32) {
        let g = self.w.ground_y;
        self.rect(x, g - 12, x + 8, g, PROP);
    }

    pub(crate) fn bus_stop(&mut self, x: i32) {
        let g = self.w.ground_y;
        // An open shelter: posts, a roof, a seat, the timetable sign. Nothing to walk into.
        self.rect(x, g - 46, x + 2, g, POST);
        self.rect(x + 38, g - 46, x + 40, g, POST);
        self.rect(x, g - 48, x + 40, g - 46, STEEL);
        self.rect(x + 6, g - 12, x + 34, g - 10, PROP);
        self.rect(x + 39, g - 40, x + 40, g - 20, BOOTH);
    }

    pub(crate) fn phone_box(&mut self, x: i32) {
        let g = self.w.ground_y;
        self.rect(x, g - 44, x + 14, g - 42, BOOTH);
        self.rect(x, g - 42, x + 2, g, BOOTH);
        self.rect(x + 12, g - 42, x + 14, g, BOOTH);
        // (Above head height: your head's at 38.)
        self.rect(x + 2, g - 42, x + 12, g - 39, GLASS);
    }

    pub(crate) fn container(&mut self, x: i32, y: i32) {
        let w = 64;
        let h = 26;
        for yy in y - h..y {
            for xx in x..x + w {
                let edge = yy == y - h || yy == y - 1 || xx == x || xx == x + w - 1;
                if edge || (xx - x) % 6 < 2 {
                    let s = if edge { 90 } else { 140 };
                    self.put_s(xx, yy, SHEET, s);
                } else {
                    self.put_s(xx, yy, SHEET, 120);
                }
            }
        }
    }

    pub(crate) fn furniture(&mut self, style: Style, x0: i32, x1: i32, floor: i32) {
        // floor is the y of the floor surface (first solid row below the room).
        let room = x1 - x0;
        if room < 24 {
            return;
        }
        let n = (room / 46).max(1);
        for k in 0..n {
            let cx = x0 + 6 + self.rng.int(0, (room - 30).max(1)) * (k + 1) / n.max(1);
            let cx = cx.min(x1 - 26);
            match (style, self.rng.int(0, 5)) {
                (Style::Office | Style::Dep | Style::Module, _) => {
                    // Desk and screen.
                    self.rect(cx, floor - 14, cx + 22, floor - 12, PROP);
                    self.rect(cx + 1, floor - 12, cx + 2, floor, PROP);
                    self.rect(cx + 20, floor - 12, cx + 21, floor, PROP);
                    self.rect(cx + 8, floor - 22, cx + 16, floor - 15, SCREEN);
                    self.rect(cx + 11, floor - 15, cx + 13, floor - 14, PROP);
                }
                (Style::Shop, _) => {
                    // Counter and shelves.
                    self.rect(cx, floor - 16, cx + 24, floor, PROP);
                    self.rect(cx + 2, floor - 30, cx + 22, floor - 29, PROP);
                    for i in 0..5 {
                        self.put(cx + 4 + i * 4, floor - 31, FABRIC);
                    }
                }
                (Style::Pub, _) => {
                    self.rect(cx, floor - 16, cx + 26, floor - 14, PROP);
                    self.rect(cx + 2, floor - 14, cx + 24, floor, PROP);
                    self.rect(cx + 4, floor - 20, cx + 6, floor - 16, PINT);
                    self.rect(cx + 14, floor - 20, cx + 16, floor - 16, PINT);
                }
                (Style::Church, _) => {
                    // Pews.
                    self.rect(cx, floor - 10, cx + 20, floor - 8, PROP);
                    self.rect(cx, floor - 18, cx + 2, floor - 8, PROP);
                    self.rect(cx + 2, floor - 8, cx + 3, floor, PROP);
                    self.rect(cx + 17, floor - 8, cx + 18, floor, PROP);
                }
                (Style::Warehouse, _) => {
                    // Crates.
                    let h = self.rng.int(10, 26);
                    self.rect(cx, floor - h, cx + 18, floor, PROP);
                }
                (_, 0) => {
                    // Sofa.
                    self.rect(cx, floor - 10, cx + 24, floor, FABRIC);
                    self.rect(cx, floor - 16, cx + 4, floor - 10, FABRIC);
                    self.rect(cx + 20, floor - 13, cx + 24, floor - 10, FABRIC);
                }
                (_, 1) => {
                    // Bed.
                    self.rect(cx, floor - 8, cx + 26, floor - 4, FABRIC);
                    self.rect(cx, floor - 4, cx + 26, floor, PROP);
                    self.rect(cx, floor - 14, cx + 2, floor - 4, PROP);
                }
                (_, 2) => {
                    // Table.
                    self.rect(cx, floor - 12, cx + 18, floor - 10, PROP);
                    self.rect(cx + 1, floor - 10, cx + 2, floor, PROP);
                    self.rect(cx + 16, floor - 10, cx + 17, floor, PROP);
                }
                (_, 3) => {
                    // Telly on a cabinet.
                    self.rect(cx, floor - 10, cx + 16, floor, PROP);
                    self.rect(cx + 2, floor - 20, cx + 14, floor - 11, SCREEN);
                }
                _ => {
                    // Bookcase.
                    self.rect(cx, floor - 30, cx + 12, floor, PROP);
                    for y in 0..4 {
                        for x in 0..5 {
                            if hash2(cx + x, y, 3) % 3 != 0 {
                                self.put(cx + 1 + x * 2, floor - 28 + y * 7, FABRIC);
                            }
                        }
                    }
                }
            }
        }
    }

    /// One building. Returns its record.
    pub(crate) fn building(&mut self, x0: i32, width: i32, storeys: i32, style: Style) -> Building {
        let g = self.w.ground_y;
        let x1 = x0 + width - 1;
        let seed = self.rng.next_u64() as u32;
        let sh = match style {
            Style::Warehouse => 92,
            Style::Church => 120,
            _ => STOREY,
        };
        let storeys = if matches!(style, Style::Warehouse | Style::Church) { 1 } else { storeys };
        let body_top = g - storeys * sh;
        let (wall_m, floor_m, face) = match style {
            Style::Terrace => (BRICK, WOOD, [150, 72, 54]),
            Style::Shop => (BRICK, WOOD, [128, 84, 66]),
            Style::Pub => (BRICK, WOOD, [70, 46, 40]),
            Style::Office => (CONCRETE, CONCRETE, [150, 156, 160]),
            Style::Dep => (CONCRETE, CONCRETE, [184, 186, 190]),
            Style::Tower => (CONCRETE, CONCRETE, [132, 128, 120]),
            Style::Warehouse => (SHEET, CONCRETE, [70, 96, 104]),
            Style::Church => (STONE, WOOD, [150, 142, 124]),
            Style::Module => (HULL, STEEL, [196, 200, 206]),
        };
        let t = 4; // wall thickness
        // A cellar under some houses, shops and pubs: somewhere for floors and floods to go.
        if matches!(style, Style::Terrace | Style::Shop | Style::Pub) && g == GROUND_Y && self.rng.chance(0.5) {
            let (cy0, cy1) = (g + 4, g + 34);
            self.rect(x0, cy0, x1 + 1, cy1 + 3, CONCRETE);
            for y in cy0..cy1 {
                for x in x0 + t..x1 + 1 - t {
                    let i = self.w.idx(x, y);
                    self.w.mat[i] = AIR;
                    self.w.bg[i] = 15;
                }
            }
            // Crates down there.
            let cx = x0 + t + self.rng.int(6, (width - 30).max(7));
            self.rect(cx, cy1 - 10, cx + 12, cy1, PROP);
        }
        // Back wall per storey.
        for s in 0..storeys {
            let fy = g - s * sh; // floor surface of storey s
            let ry0 = fy - sh + 4;
            let pal = 1 + (hash2(seed as i32, s, 1) % 14) as u8;
            let lit = self.rng.chance(self.night_lit);
            let pal = match style {
                Style::Warehouse => 15,
                Style::Church => 17,
                Style::Module => 11,
                _ => pal,
            };
            self.bg_rect(x0, ry0, x1 + 1, fy, pal, lit);
        }
        // End walls.
        self.wall(x0, body_top, x0 + t, g, wall_m, seed);
        self.wall(x1 + 1 - t, body_top, x1 + 1, g, wall_m, seed);
        // Floor slabs (the ground-floor slab sits on the street).
        for s in 1..=storeys {
            let fy = g - s * sh;
            if floor_m == WOOD {
                for x in x0..=x1 {
                    for y in fy..fy + 4 {
                        let sd = if (x - x0) % 12 == 0 { 80 } else { 120 + (hash2(x / 12, y, seed) % 20) as u8 };
                        self.put_s(x, y, WOOD, sd);
                    }
                }
            } else {
                self.rect(x0, fy, x1 + 1, fy + 4, floor_m);
            }
            // One-way: inside the end walls you can jump up through it and drop down.
            for y in fy..fy + 4 {
                for x in x0 + t..x1 + 1 - t {
                    if self.w.inb(x, y) {
                        let i = self.w.idx(x, y);
                        self.w.flags[i] |= crate::sim::world::F_SLAB;
                    }
                }
            }
        }
        // Rooms: doors in the end walls (walkers pass), windows above, partitions, furniture.
        let mut rooms_spawned = 0;
        for s in 0..storeys {
            let fy = g - s * sh; // floor surface
            let ceil = fy - sh + 4;
            let door_h = 38.min(sh - 6);
            if s == 0 {
                for x in [x0, x1 + 1 - t] {
                    self.rect(x, fy - door_h, x + t, fy, DOOR);
                }
            } else if style != Style::Church {
                for x in [x0, x1 + 1 - t] {
                    self.rect(x, fy - 30, x + t, fy - 12, GLASS);
                }
            }
            if style == Style::Church {
                // Stained glass high up.
                for x in [x0, x1 + 1 - t] {
                    self.rect(x, fy - 100, x + t, fy - 50, GLASS);
                }
            }
            // Partitions.
            let inner0 = x0 + t;
            let inner1 = x1 + 1 - t;
            let mut cuts = vec![inner0];
            if !matches!(style, Style::Warehouse | Style::Church | Style::Pub) && s > 0 || matches!(style, Style::Office | Style::Dep | Style::Tower | Style::Module) {
                let mut x = inner0 + self.rng.int(60, 110);
                while x < inner1 - 50 {
                    cuts.push(x);
                    let pm = if matches!(style, Style::Office | Style::Dep | Style::Tower | Style::Module) { CONCRETE } else { PLASTER };
                    let pw = if pm == CONCRETE { 5 } else { 3 };
                    self.rect(x, ceil, x + pw, fy - 34, pm);
                    if pm == CONCRETE {
                        // A column, not a wall: you walk round it through the door.
                        self.rect(x, fy - 34, x + pw, fy, DOOR);
                    } else {
                        self.rect(x, fy - 34, x + pw, fy, DOOR);
                    }
                    x += self.rng.int(70, 130);
                }
            }
            cuts.push(inner1);
            for k in 0..cuts.len() - 1 {
                let (a, b) = (cuts[k] + 4, cuts[k + 1] - 1);
                self.furniture(style, a, b, fy);
                // People.
                let n = if style == Style::Warehouse { 1 } else { self.rng.int(0, 3) };
                for _ in 0..n {
                    let x = self.rng.range(a as f32 + 4.0, (b as f32 - 4.0).max(a as f32 + 5.0));
                    self.spawns.push(Spawn { x, y: fy as f32, xmin: a as f32 + 2.0, xmax: b as f32 - 2.0, indoors: true, believer: style == Style::Church });
                    rooms_spawned += 1;
                }
            }
            if style == Style::Shop && s == 0 {
                // A shop sign under the first floor's slab.
                let sy = fy - sh + 4;
                self.rect(x0 + t, sy, x1 + 1 - t, sy + 3, SIGN);
            }
        }
        let _ = rooms_spawned;
        // Roof.
        let top;
        match style {
            Style::Terrace | Style::Shop | Style::Pub => {
                let rh = (width / 3).min(40);
                for y in 0..rh {
                    let inset = y * width / (2 * rh).max(1);
                    for x in x0 - 3 + inset..=x1 + 3 - inset {
                        let s = if y % 3 == 0 { 80 } else { 120 };
                        self.put_s(x, body_top - 1 - y, SLATE, s);
                    }
                }
                // Chimney.
                let cx = x0 + width / 4;
                self.wall(cx, body_top - rh + 4, cx + 8, body_top, BRICK, seed);
                top = body_top - rh;
            }
            Style::Office | Style::Dep | Style::Tower => {
                self.rect(x0, body_top - 6, x0 + 3, body_top, CONCRETE);
                self.rect(x1 - 2, body_top - 6, x1 + 1, body_top, CONCRETE);
                // Plant room or aerial.
                let cx = x0 + self.rng.int(10, (width - 40).max(11));
                self.rect(cx, body_top - 16, cx + 26, body_top, SHEET);
                self.rect(cx + 30, body_top - 40, cx + 31, body_top, STEEL);
                if style == Style::Dep {
                    let sx = x0 + width / 2 - 20;
                    self.rect(sx, body_top - 22, sx + 40, body_top - 4, SIGN);
                    self.rect(sx + 18, body_top - 4, sx + 22, body_top, STEEL);
                }
                top = body_top - 40;
            }
            Style::Warehouse => {
                let rh = 20;
                for y in 0..rh {
                    let inset = y * width / (2 * rh * 3);
                    for x in x0 + inset..=x1 - inset {
                        self.put_s(x, body_top - 1 - y, SHEET, if x % 4 < 2 { 100 } else { 130 });
                    }
                }
                // Steel frame columns.
                let mut x = x0 + 60;
                while x < x1 - 30 {
                    self.rect(x, body_top, x + 4, g, STEEL);
                    x += 80;
                }
                top = body_top - rh;
            }
            Style::Module => {
                // A low hull dome with a beacon.
                let rh = (width / 5).min(26);
                for y in 0..rh {
                    let k = y as f32 / rh as f32;
                    let half = ((1.0 - k * k).sqrt() * (width / 2) as f32) as i32;
                    let cx = x0 + width / 2;
                    for x in cx - half..=cx + half {
                        self.put_s(x, body_top - 1 - y, HULL, if (x - cx).rem_euclid(10) == 0 { 90 } else { 130 });
                    }
                }
                let cx = x0 + width / 2;
                self.rect(cx, body_top - rh - 10, cx + 1, body_top - rh, STEEL);
                self.put(cx, body_top - rh - 11, LAMP);
                self.lamps.push(vec2(cx as f32, (body_top - rh - 11) as f32));
                top = body_top - rh - 12;
            }
            Style::Church => {
                // Pitched roof and a spire.
                let rh = 50;
                for y in 0..rh {
                    let inset = y * width / (2 * rh);
                    for x in x0 - 3 + inset..=x1 + 3 - inset {
                        self.put_s(x, body_top - 1 - y, SLATE, if y % 3 == 0 { 80 } else { 120 });
                    }
                }
                let sx = x0 + 6;
                let tw = 34;
                self.wall(sx, body_top - 120, sx + tw, body_top, STONE, seed);
                self.bg_rect(sx + 4, body_top - 110, sx + tw - 4, body_top, 17, false);
                for y in body_top - 116..body_top - 4 {
                    for x in sx + 4..sx + tw - 4 {
                        let i = self.w.idx(x, y);
                        self.w.mat[i] = AIR;
                    }
                }
                self.rect(sx + 10, body_top - 100, sx + tw - 10, body_top - 80, GLASS);
                let spire_h = 120;
                for y in 0..spire_h {
                    let half = (tw / 2) * (spire_h - y) / spire_h;
                    for x in sx + tw / 2 - half..sx + tw / 2 + half {
                        self.put_s(x, body_top - 120 - y, SLATE, 110);
                    }
                }
                self.rect(sx + tw / 2 - 1, body_top - 120 - spire_h - 14, sx + tw / 2 + 1, body_top - 120 - spire_h, STEEL);
                self.rect(sx + tw / 2 - 5, body_top - 120 - spire_h - 10, sx + tw / 2 + 5, body_top - 120 - spire_h - 8, STEEL);
                top = body_top - 120 - spire_h - 14;
                self.landmarks.push(((x0 + width / 2) as f32, "St Ragnar's Church".into()));
            }
        }
        let name = match style {
            Style::Shop => self.rng.pick(SHOP_NAMES).to_string(),
            Style::Pub => self.rng.pick(PUB_NAMES).to_string(),
            Style::Dep => "DEPT. FOR EXCEPTIONAL PERSONS".to_string(),
            Style::Church => "CHURCH OF THE FALLING LIGHT".to_string(),
            Style::Office => format!("{} HOUSE", ["MERIDIAN", "PINNACLE", "SYNERGY", "CROWN", "LEDGER"][(seed % 5) as usize]),
            Style::Tower => format!("{} COURT", ["WILSON", "GIBBET", "ORWELL", "BEVAN", "ATTLEE"][(seed % 5) as usize]),
            Style::Warehouse => format!("UNIT {}", seed % 40 + 1),
            Style::Terrace => String::new(),
            Style::Module => format!("DECON {}", ["HAB", "LAB", "STORES", "COMMS", "MEDICAL", "OPS"][(seed % 6) as usize]),
        };
        Building {
            x0,
            x1,
            top,
            ground: g,
            style: style as u8,
            storeys: storeys as u8,
            storey_h: sh,
            cells0: 0,
            cells: 0,
            toppled: false,
            dirty: true,
            name,
            seed,
            face,
        }
    }

    pub(crate) fn clock_tower(&mut self, x: i32) -> i32 {
        let g = self.w.ground_y;
        let w = 40;
        let h = 300;
        let seed = 99;
        self.wall(x, g - h, x + w, g, STONE, seed);
        // Hollow inside with floors.
        for y in g - h + 6..g {
            for xx in x + 5..x + w - 5 {
                let i = self.w.idx(xx, y);
                self.w.mat[i] = AIR;
                self.w.bg[i] = 17;
            }
        }
        let mut y = g - 60;
        while y > g - h + 20 {
            self.rect(x + 5, y, x + w - 5, y + 4, WOOD);
            y -= 60;
        }
        self.rect(x, g - 38, x + 5, g, DOOR);
        self.rect(x + w - 5, g - 38, x + w, g, DOOR);
        // Clock face.
        let (cx, cy) = (x + w / 2, g - h + 40);
        for dy in -12i32..=12 {
            for dx in -12i32..=12 {
                let d = dx * dx + dy * dy;
                if d <= 144 {
                    self.put_s(cx + dx, cy + dy, if d > 110 { STEEL } else { LAMP }, 120);
                }
            }
        }
        self.rect(cx, cy - 9, cx + 1, cy, STEEL);
        self.rect(cx, cy, cx + 6, cy + 1, STEEL);
        // Pyramid cap.
        for yy in 0..40 {
            let half = (w / 2 + 4) * (40 - yy) / 40;
            for xx in cx - half..cx + half {
                self.put_s(xx, g - h - 1 - yy, SLATE, 110);
            }
        }
        self.landmarks.push((cx as f32, "The Jubilee Clock".into()));
        self.spawns.push(Spawn { x: (x + 20) as f32, y: g as f32, xmin: (x + 7) as f32, xmax: (x + w - 7) as f32, indoors: true, believer: false });
        w
    }

    pub(crate) fn crane(&mut self, x: i32) -> i32 {
        let g = self.w.ground_y;
        let h = 330;
        // Lattice mast.
        for y in g - h..g {
            for dx in 0..14 {
                let edge = dx < 2 || dx >= 12;
                let lat = ((y + dx * 2).rem_euclid(24) < 2) || ((y - dx * 2).rem_euclid(24) < 2);
                if edge || lat {
                    self.put(x + dx, y, STEEL);
                }
            }
        }
        // Jib.
        for xx in x - 80..x + 220 {
            for dy in 0..10 {
                let edge = dy < 2 || dy >= 8;
                let lat = ((xx + dy * 2).rem_euclid(16) < 2) || ((xx - dy * 2).rem_euclid(16) < 2);
                if edge || lat {
                    self.put(xx, g - h + dy, STEEL);
                }
            }
        }
        // Cab and counterweight.
        self.rect(x - 4, g - h + 10, x + 18, g - h + 26, SHEET);
        self.rect(x + 2, g - h + 14, x + 12, g - h + 20, GLASS);
        self.rect(x - 78, g - h + 10, x - 50, g - h + 30, CONCRETE);
        // Hook cable.
        self.rect(x + 180, g - h + 10, x + 181, g - 140, STEEL);
        self.container(x + 150, g - 114);
        self.landmarks.push((x as f32, "The Big Lift".into()));
        14
    }

    pub(crate) fn water_tower(&mut self, x: i32) -> i32 {
        let g = self.w.ground_y;
        let legs = 150;
        for (k, lx) in [0, 36].iter().enumerate() {
            self.rect(x + lx, g - legs, x + lx + 4, g, STEEL);
            let _ = k;
        }
        let mut y = g - 30;
        while y > g - legs {
            for i in 0..40 {
                self.put(x + i, y - i * 30 / 40, STEEL);
            }
            y -= 40;
        }
        // Tank full of water.
        let (tx0, ty0, tx1, ty1) = (x - 12, g - legs - 70, x + 52, g - legs);
        self.rect(tx0, ty0, tx1, ty1, SHEET);
        for yy in ty0 + 3..ty1 - 3 {
            for xx in tx0 + 3..tx1 - 3 {
                self.put(xx, yy, WATER);
            }
        }
        self.landmarks.push(((x + 20) as f32, "The Ragnar Tank".into()));
        40
    }

    pub(crate) fn pier(&mut self, x0: i32, x1: i32, deck: i32) {
        for x in x0..x1 {
            for y in deck..deck + 4 {
                let s = if (x - x0) % 10 == 0 { 80 } else { 125 };
                self.put_s(x, y, WOOD, s);
            }
        }
        let mut x = x0 + 10;
        while x < x1 {
            self.rect(x, deck + 4, x + 3, self.w.h - 4, STEEL);
            x += 50;
        }
        // Railings and the pavilion at the end.
        let mut x = x0;
        while x < x1 {
            self.rect(x, deck - 10, x + 1, deck, STEEL);
            x += 8;
        }
        self.rect(x0, deck - 10, x1, deck - 9, STEEL);
        let px = x1 - 180;
        let b = self.building_at_deck(px, 160, deck);
        self.w.buildings.push(b);
        self.landmarks.push(((px + 80) as f32, "The Pier Pavilion".into()));
    }

    pub(crate) fn building_at_deck(&mut self, x0: i32, width: i32, deck: i32) -> Building {
        // A one-storey pavilion standing on the pier deck.
        let save = self.w.ground_y;
        self.w.ground_y = deck;
        let b = self.building(x0, width, 2, Style::Pub);
        self.w.ground_y = save;
        Building { ground: deck, name: "THE PAVILION".into(), ..b }
    }
}

pub fn town(seed: u64, width: i32, district: District, hour: f32) -> Town {
    let mut world = World::new(width, WORLD_H, GROUND_Y, seed);
    let night = !(6.5..19.5).contains(&hour);
    let mut g = Gen { w: &mut world, rng: Rng::new(seed ^ 0xC17E), spawns: Vec::new(), lamps: Vec::new(), landmarks: Vec::new(), night_lit: if night { 0.6 } else { 0.25 } };
    let gy = GROUND_Y;
    // The sea fills the far end of the seafront.
    if district == District::Moon {
        drop(g);
        return moon(world, seed, width);
    }
    if district == District::Orbit {
        drop(g);
        return orbit(world, seed, width);
    }
    if let Some(build) = super::maps::builder(district) {
        drop(g);
        return build(world, seed, width, hour);
    }
    let sea_x = if matches!(district, District::Seafront | District::Docks | District::Sprawl) { width - 900 } else { width };
    g.ground(0, sea_x, ASPHALT);
    if sea_x < width {
        // Beach slope (seafront) or a quay wall (docks), then water.
        if district == District::Seafront {
            for x in sea_x..width {
                let depth = ((x - sea_x) as f32 * 0.25).min(50.0) as i32;
                for y in gy..g.w.h {
                    let m = if y >= g.w.h - 4 {
                        BEDROCK
                    } else if y < gy + depth {
                        if y < gy + 2 && depth < 2 { SAND } else { WATER }
                    } else if y < gy + depth + 6 {
                        SAND
                    } else {
                        DIRT
                    };
                    g.put(x, y, m);
                }
            }
            // Water above the beach line rises to sea level.
            for x in sea_x + 60..width {
                for y in gy - 6..gy {
                    g.put(x, y, WATER);
                }
            }
            g.pier(sea_x + 80, width - 40, gy - 30);
        } else {
            g.rect(sea_x, gy, sea_x + 12, g.w.h, CONCRETE);
            for x in sea_x + 12..width {
                for y in gy + 10..g.w.h {
                    g.put(x, y, if y >= g.w.h - 4 { BEDROCK } else { WATER });
                }
            }
            // Bollards on the quay.
            g.rect(sea_x - 30, gy - 8, sea_x - 24, gy, STEEL);
        }
    }

    // Lay out the street: the spawn alley first, then buildings with gaps.
    let mut x = 120;
    let player_spawn = vec2(200.0, gy as f32);
    g.lamp(60);
    g.bench(150);
    x += 220;
    // Greater Peyle runs four districts end to end; everywhere else is one.
    let segs: Vec<District> = if district == District::Sprawl { vec![District::High, District::Estate, District::Civic, District::Docks] } else { vec![district] };
    let seg_w = width / segs.len() as i32;
    let seg_at = |x: i32| ((x / seg_w) as usize).min(segs.len() - 1);
    let mut landmark_seg = vec![false; segs.len()];
    let mut landmark_done;
    let mut church_done = false;
    let end = sea_x - 120;
    let mut since_lamp = 0;
    while x < end - 150 {
        // Street furniture in the gap.
        let si = seg_at(x);
        let district = segs[si];
        let styles = district_styles(district);
        let total: i32 = styles.iter().map(|s| s.1).sum();
        landmark_done = landmark_seg[si];
        let gap = g.rng.int(24, 70);
        let fx = x + gap / 2;
        match g.rng.int(0, 7) {
            0 => g.tree(fx),
            1 => g.bench(fx - 9),
            2 => g.bin(fx),
            3 if district != District::Docks => g.bus_stop(fx - 20),
            4 if district == District::High => g.phone_box(fx - 7),
            4 if matches!(district, District::Docks | District::Works) => g.container(fx - 30, gy),
            _ => {}
        }
        since_lamp += gap;
        if since_lamp > 180 {
            g.lamp(x + 4);
            since_lamp = 0;
        }
        // Pavement people.
        for _ in 0..g.rng.int(1, 4) {
            let px = g.rng.range(x as f32 - 40.0, (x + gap) as f32 + 40.0).max(260.0);
            g.spawns.push(Spawn { x: px, y: gy as f32, xmin: 0.0, xmax: width as f32, indoors: false, believer: false });
        }
        x += gap;
        if x >= end - 150 {
            break;
        }
        // A landmark about halfway.
        if !landmark_done && x > si as i32 * seg_w + seg_w / 2 - 400 {
            landmark_seg[si] = true;
            let used = match district {
                District::High | District::Seafront | District::Sprawl | District::Moon | District::Orbit | District::Moor | District::Motorway | District::Metro | District::Prison => g.clock_tower(x),
                District::Docks => g.crane(x),
                District::Works => g.gasholder(x),
                District::Estate => g.water_tower(x),
                District::Civic => {
                    let b = g.building(x, 220, 8, Style::Dep);
                    g.w.buildings.push(b);
                    g.landmarks.push(((x + 110) as f32, "The DEP Tower".into()));
                    220
                }
            };
            x += used + 40;
            continue;
        }
        if !church_done && matches!(district, District::High | District::Estate) && x > seg_w / 4 && g.rng.chance(0.2) {
            church_done = true;
            let b = g.building(x, 170, 1, Style::Church);
            g.w.buildings.push(b);
            x += 170;
            continue;
        }
        let mut r = g.rng.int(0, total);
        let mut style = styles[0].0;
        for (s, wgt) in styles.iter() {
            if r < *wgt {
                style = *s;
                break;
            }
            r -= wgt;
        }
        let (wmin, wmax, smin, smax) = match style {
            Style::Terrace => (90, 150, 2, 4),
            Style::Shop => (90, 140, 2, 4),
            Style::Pub => (110, 150, 2, 3),
            Style::Office => (130, 220, 5, 8),
            Style::Tower => (140, 200, 6, 9),
            Style::Warehouse => (200, 320, 1, 1),
            Style::Dep => (200, 220, 8, 8),
            Style::Module => (120, 200, 1, 3),
            Style::Church => (170, 170, 1, 1),
        };
        let bw = g.rng.int(wmin, wmax + 1).min(end - x);
        if bw < 80 {
            break;
        }
        let st = g.rng.int(smin, smax + 1);
        let b = g.building(x, bw, st, style);
        g.w.buildings.push(b);
        // Terraces run in rows with no gap.
        if style == Style::Terrace && g.rng.chance(0.6) {
            x += bw;
            let bw2 = g.rng.int(90, 130).min(end - x);
            if bw2 >= 80 {
                let b = g.building(x, bw2, st, Style::Terrace);
                g.w.buildings.push(b);
                x += bw2;
            }
        } else {
            x += bw;
        }
    }
    g.utilities(sea_x);
    let lamps = std::mem::take(&mut g.lamps);
    let spawns = std::mem::take(&mut g.spawns);
    let landmarks = std::mem::take(&mut g.landmarks);
    world.seal_buildings();
    Town { world, spawns, lamps, player_spawn, district, landmarks, road: (0.0, sea_x as f32) }
}

fn district_styles(d: District) -> &'static [(Style, i32)] {
    match d {
        District::High | District::Sprawl => &[(Style::Terrace, 5), (Style::Shop, 6), (Style::Pub, 2), (Style::Office, 1)],
        District::Estate => &[(Style::Tower, 5), (Style::Terrace, 3), (Style::Shop, 2)],
        District::Docks => &[(Style::Warehouse, 6), (Style::Office, 1), (Style::Pub, 1)],
        District::Seafront => &[(Style::Shop, 5), (Style::Terrace, 3), (Style::Pub, 2)],
        District::Civic => &[(Style::Office, 6), (Style::Shop, 2), (Style::Tower, 1)],
        District::Works => &[(Style::Warehouse, 7), (Style::Office, 2), (Style::Terrace, 1), (Style::Pub, 1)],
        District::Moon | District::Orbit => &[(Style::Module, 1)],
        // These lay themselves out (`maps/`).
        District::Moor | District::Motorway | District::Metro | District::Prison => &[(Style::Terrace, 1)],
    }
}

/// Tranquillity Relay: grey regolith, craters, a run of pressurised modules and the relay dish.
/// No road: DECON staff indoors, security on foot.
/// The Halo's hull: the skin of the deck (top of the floor) and of the ceiling.
pub const HALO_CEIL: i32 = GROUND_Y - 190;
pub const HALO_SKIN: i32 = 6;

/// The Halo: a pressurised deck between two hull skins, open space above and below. Modules
/// stand on the deck; viewports run along the ceiling. Crew in the corridor, security on foot.
fn orbit(mut world: World, seed: u64, width: i32) -> Town {
    let mut g = Gen { w: &mut world, rng: Rng::new(seed ^ 0x4A10), spawns: Vec::new(), lamps: Vec::new(), landmarks: Vec::new(), night_lit: 0.8 };
    let gy = GROUND_Y;
    let (c0, c1) = (HALO_CEIL, HALO_CEIL + HALO_SKIN);
    // Floor skin, with ribs under it; below that, nothing.
    for x in 0..width {
        for y in gy..gy + HALO_SKIN {
            g.put_s(x, y, HULL, if x % 24 < 2 { 90 } else { 130 });
        }
        if x % 48 < 4 {
            g.rect(x, gy + HALO_SKIN, x + 1, gy + HALO_SKIN + 10, STEEL);
        }
        for y in c0..c1 {
            // Viewports of glass in the ceiling, every so often.
            let port = (x / 160) % 3 == 1 && x % 160 > 30 && x % 160 < 130;
            g.put_s(x, y, if port { GLASS } else { HULL }, if x % 24 < 2 { 90 } else { 130 });
        }
        // The corridor's back wall.
        for y in c1..gy {
            let i = g.w.idx(x, y);
            g.w.bg[i] = if (x / 60 + y / 40) % 2 == 0 { 15 } else { 9 };
        }
    }
    // Bulkheads at the ends.
    g.rect(0, c0, 10, gy + HALO_SKIN, HULL);
    g.rect(width - 10, c0, width, gy + HALO_SKIN, HULL);
    // Lights under the ceiling.
    let mut x = 60;
    while x < width - 60 {
        g.rect(x, c1, x + 8, c1 + 2, LAMP);
        g.lamps.push(vec2(x as f32 + 4.0, c1 as f32 + 2.0));
        x += 140;
    }
    let player_spawn = vec2(160.0, gy as f32);
    // Modules along the deck, gaps of open corridor between them.
    let mut x = 320;
    while x < width - 260 {
        let bw = g.rng.int(130, 220).min(width - 200 - x);
        if bw < 100 {
            break;
        }
        let st = g.rng.int(1, 4);
        let b = g.building(x, bw, st, Style::Module);
        g.w.buildings.push(b);
        x += bw + g.rng.int(50, 140);
        // Crew in the corridor.
        for _ in 0..g.rng.int(1, 3) {
            let px = (x - g.rng.int(10, 40)) as f32;
            g.spawns.push(Spawn { x: px, y: gy as f32, xmin: 20.0, xmax: width as f32 - 20.0, indoors: false, believer: false });
        }
    }
    g.landmarks.push((width as f32 * 0.5, "The Halo".into()));
    let lamps = std::mem::take(&mut g.lamps);
    let spawns = std::mem::take(&mut g.spawns);
    let landmarks = std::mem::take(&mut g.landmarks);
    world.seal_buildings();
    world.space = Some((HALO_CEIL, GROUND_Y + HALO_SKIN));
    Town { world, spawns, lamps, player_spawn, district: District::Orbit, landmarks, road: (0.0, width as f32) }
}

fn moon(mut world: World, seed: u64, width: i32) -> Town {
    let mut g = Gen { w: &mut world, rng: Rng::new(seed ^ 0x300D), spawns: Vec::new(), lamps: Vec::new(), landmarks: Vec::new(), night_lit: 0.7 };
    let gy = GROUND_Y;
    g.ground(0, width, REGOLITH);
    for x in 0..width {
        for y in gy..gy + 4 {
            let i = g.w.idx(x, y);
            g.w.mat[i] = REGOLITH;
        }
        for y in gy + 4..g.w.h - 4 {
            let i = g.w.idx(x, y);
            if g.w.mat[i] == DIRT {
                g.w.mat[i] = REGOLITH;
                g.w.shade[i] = 70 + (hash2(x, y, 3) % 30) as u8;
            }
        }
    }
    let player_spawn = vec2(200.0, gy as f32);
    // Lay out: craters and boulders in the open, a base in the middle.
    let base0 = width / 4;
    let base1 = width * 3 / 4;
    let mut x = 360;
    while x < width - 200 {
        if x >= base0 && x < base1 {
            x = base1;
            continue;
        }
        if g.rng.chance(0.5) {
            // A shallow crater with a raised rim.
            let r = g.rng.int(30, 80);
            let depth = (r / 5).min(14);
            for dx in -r..=r {
                let k = dx as f32 / r as f32;
                let dip = (depth as f32 * (1.0 - k * k)) as i32;
                let rim = if k.abs() > 0.8 { ((1.0 - (k.abs() - 0.9).abs() * 10.0).max(0.0) * 4.0) as i32 } else { 0 };
                for y in gy..gy + dip {
                    let i = g.w.idx(x + dx, y);
                    g.w.mat[i] = AIR;
                }
                for y in gy - rim..gy {
                    g.put(x + dx, y, REGOLITH);
                }
            }
            x += r * 2 + g.rng.int(40, 160);
        } else {
            // A boulder.
            let r = g.rng.int(5, 12);
            for dy in -r..=0 {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r {
                        g.put(x + dx, gy + dy - 1, STONE);
                    }
                }
            }
            x += g.rng.int(80, 220);
        }
    }
    // The base: modules joined end to end, the dish in the middle.
    let mut x = base0;
    let mid = (base0 + base1) / 2;
    let mut dish = false;
    while x < base1 - 120 {
        if !dish && x > mid - 200 {
            dish = true;
            x += g.relay_dish(x) + 30;
            continue;
        }
        let bw = g.rng.int(120, 200).min(base1 - x);
        let st = g.rng.int(1, 4);
        let b = g.building(x, bw, st, Style::Module);
        g.w.buildings.push(b);
        x += bw + if g.rng.chance(0.5) { 0 } else { g.rng.int(30, 60) };
    }
    g.landmarks.push((base0 as f32, "Tranquillity Relay".into()));
    let lamps = std::mem::take(&mut g.lamps);
    let spawns = std::mem::take(&mut g.spawns).into_iter().filter(|s| s.indoors).collect();
    let landmarks = std::mem::take(&mut g.landmarks);
    world.seal_buildings();
    Town { world, spawns, lamps, player_spawn, district: District::Moon, landmarks, road: (0.0, width as f32) }
}

/// Depth of the gas main and the water main below the street surface.
pub const GAS_DEPTH: i32 = 14;
pub const WATER_DEPTH: i32 = 22;

impl<'a> Gen<'a> {
    /// Gas and water mains under the street, in runs with valves (gaps) between them so a
    /// chain of gas explosions stops somewhere. Gas risers climb into houses, shops and pubs.
    pub(crate) fn utilities(&mut self, end: i32) {
        let gy = self.w.ground_y;
        let mut x = 40;
        while x < end - 40 {
            // Short runs between valves: one break takes out a stretch of street, not the town.
            let run = self.rng.int(180, 300);
            let x1 = (x + run).min(end - 40);
            self.rect(x, gy + GAS_DEPTH, x1, gy + GAS_DEPTH + 2, GASPIPE);
            self.rect(x, gy + WATER_DEPTH, x1, gy + WATER_DEPTH + 3, WATERPIPE);
            x = x1 + 24;
        }
        let risers: Vec<(i32, i32)> = self
            .w
            .buildings
            .iter()
            .filter(|b| matches!(Style::from_u8(b.style), Style::Terrace | Style::Shop | Style::Pub) && b.ground == gy)
            .map(|b| (b.x0 + 8, b.ground - b.storey_h + 8))
            .collect();
        for (rx, top) in risers {
            if self.w.get(rx, gy + GAS_DEPTH) == GASPIPE {
                // Up from the main and on up through the room; the street surface stays whole.
                self.rect(rx, gy + 4, rx + 2, gy + GAS_DEPTH, GASPIPE);
                self.rect(rx, top, rx + 2, gy, GASPIPE);
                // A meter box at head height.
                self.rect(rx - 2, gy - 20, rx + 4, gy - 14, GASPIPE);
            }
        }
    }

    /// The gasholder: a steel lattice frame round a tall tank.
    pub(crate) fn gasholder(&mut self, x: i32) -> i32 {
        let gy = self.w.ground_y;
        let w = 160;
        let h = 200;
        // Tank.
        for y in gy - h + 30..gy {
            for xx in x + 14..x + w - 14 {
                let s = if (y - gy).rem_euclid(24) < 2 { 80 } else { 110 + ((xx - x) * 30 / w) as u8 };
                self.put_s(xx, y, GASTANK, s);
            }
        }
        // Frame: columns and rings.
        for k in 0..6 {
            let cx = x + k * (w - 6) / 5;
            self.rect(cx, gy - h, cx + 6, gy, STEEL);
        }
        let mut y = gy - h;
        while y < gy - 20 {
            self.rect(x, y, x + w, y + 3, STEEL);
            // Lattice diagonals.
            for k in 0..5 {
                let cx = x + k * (w - 6) / 5 + 6;
                for d in 0..(w / 5 - 6).min(40) {
                    let yy = y + 3 + d * 40 / (w / 5);
                    if yy < gy {
                        self.put(cx + d, yy, STEEL);
                    }
                }
            }
            y += 40;
        }
        self.landmarks.push(((x + w / 2) as f32, "No. 2 Gasholder".into()));
        w
    }

    /// The relay dish: a lattice mast and a tilted bowl aimed at the Earth.
    pub(crate) fn relay_dish(&mut self, x: i32) -> i32 {
        let gy = self.w.ground_y;
        let h = 150;
        for y in gy - h..gy {
            for dx in 0..12 {
                let edge = dx < 2 || dx >= 10;
                if edge || (y + dx * 3).rem_euclid(12) < 2 {
                    self.put(x + 40 + dx, y, STEEL);
                }
            }
        }
        // Bowl.
        let (cx, cy) = (x + 46, gy - h - 6);
        for k in -48..=48 {
            let fx = k as f32;
            let yy = cy - (fx * fx / 70.0) as i32 + k / 3;
            for t in 0..4 {
                self.put(cx + k, yy - t, HULL);
            }
        }
        self.rect(cx, cy - 40, cx + 2, cy, STEEL);
        self.put(cx, cy - 41, LAMP);
        self.lamps.push(vec2(cx as f32, (cy - 41) as f32));
        self.landmarks.push(((x + 46) as f32, "The Relay Dish".into()));
        100
    }
}
